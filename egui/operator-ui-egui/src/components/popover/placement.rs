//! Pure viewport-aware placement math for [`Popover`](super::Popover).

use egui::{Pos2, Rect, Vec2, pos2, vec2};

pub use super::types::{
    FloatLimit, LayerAlign, LayerSide, Placed, Placement, PopoverAnchor, Transition, TransitionSide,
};

/// Cross-axis coordinate for `align`, clamped inside `min..=(max - size)`.
fn cross(start: f32, len: f32, size: f32, min: f32, max: f32, align: LayerAlign) -> f32 {
    let pos = match align {
        LayerAlign::Start => start,
        LayerAlign::Center => start + (len - size) / 2.0,
        LayerAlign::End => start + len - size,
    };
    pos.clamp(min, (max - size).max(min))
}

/// Available room from `anchor` to the edges of `screen`, minus `gap`.
fn room_on(anchor: Rect, screen: Rect, gap: f32, side: LayerSide) -> f32 {
    match side {
        LayerSide::Above => anchor.top() - screen.top() - gap,
        LayerSide::Below => screen.bottom() - anchor.bottom() - gap,
        LayerSide::Left => anchor.left() - screen.left() - gap,
        LayerSide::Right => screen.right() - anchor.right() - gap,
    }
    .max(0.0)
}

/// Clamps `size` to `screen` and reports any axis that exceeded the viewport.
fn viewport_clamp(size: Vec2, screen: Rect) -> (Vec2, FloatLimit) {
    let vw = screen.width().max(0.0);
    let vh = screen.height().max(0.0);
    let limit = FloatLimit {
        max_width: (size.x > vw).then_some(vw),
        max_height: (size.y > vh).then_some(vh),
    };
    (vec2(size.x.min(vw), size.y.min(vh)), limit)
}

/// Picks the first side where `size` fits, else the roomier of `Above` and `Below`.
fn pick_side(anchor: Rect, size: Vec2, screen: Rect, gap: f32, side: LayerSide) -> LayerSide {
    let fits = |s: LayerSide| {
        let room = room_on(anchor, screen, gap, s);
        if s.vertical() {
            size.y <= room
        } else {
            size.x <= room
        }
    };
    side.fallback_order()
        .iter()
        .copied()
        .find(|&s| fits(s))
        .unwrap_or_else(|| {
            if room_on(anchor, screen, gap, LayerSide::Above)
                > room_on(anchor, screen, gap, LayerSide::Below)
            {
                LayerSide::Above
            } else {
                LayerSide::Below
            }
        })
}

/// Top-left corner for a layer of `shown` size placed on `chosen` side with `align`.
fn side_origin(
    anchor: Rect,
    shown: Vec2,
    screen: Rect,
    gap: f32,
    chosen: LayerSide,
    align: LayerAlign,
) -> Pos2 {
    match chosen {
        LayerSide::Above => pos2(
            cross(
                anchor.left(),
                anchor.width(),
                shown.x,
                screen.left(),
                screen.right(),
                align,
            ),
            anchor.top() - gap - shown.y,
        ),
        LayerSide::Below => pos2(
            cross(
                anchor.left(),
                anchor.width(),
                shown.x,
                screen.left(),
                screen.right(),
                align,
            ),
            anchor.bottom() + gap,
        ),
        LayerSide::Left => pos2(
            anchor.left() - gap - shown.x,
            cross(
                anchor.top(),
                anchor.height(),
                shown.y,
                screen.top(),
                screen.bottom(),
                align,
            ),
        ),
        LayerSide::Right => pos2(
            anchor.right() + gap,
            cross(
                anchor.top(),
                anchor.height(),
                shown.y,
                screen.top(),
                screen.bottom(),
                align,
            ),
        ),
    }
}

/// Places a layer on a preferred `side` and `align`, flipping and clamping to `screen`.
fn fit_layer(
    anchor: Rect,
    size: Vec2,
    screen: Rect,
    gap: f32,
    side: LayerSide,
    align: LayerAlign,
) -> (Rect, FloatLimit) {
    let vw = screen.width().max(0.0);
    let vh = screen.height().max(0.0);
    let max_width = (size.x > vw).then_some(vw);
    let w = size.x.min(vw);
    let chosen = pick_side(anchor, vec2(w, size.y), screen, gap, side);
    let limit_h = if chosen.vertical() {
        room_on(anchor, screen, gap, chosen)
    } else {
        vh
    };
    let max_height = (size.y > limit_h).then_some(limit_h);
    let shown = vec2(w, size.y.min(limit_h));
    let origin = side_origin(anchor, shown, screen, gap, chosen, align);
    (
        Rect::from_min_size(origin, shown),
        FloatLimit {
            max_width,
            max_height,
        },
    )
}

/// Places a layer at a pointer position, shifting inside `screen`.
fn place_at_point(point: Pos2, size: Vec2, screen: Rect) -> (Rect, FloatLimit) {
    let (clamped, limit) = viewport_clamp(size, screen);
    let left = if point.x + clamped.x <= screen.right() {
        point.x.max(screen.left())
    } else {
        (point.x - clamped.x).clamp(
            screen.left(),
            (screen.right() - clamped.x).max(screen.left()),
        )
    };
    let top = if point.y + clamped.y <= screen.bottom() {
        point.y.max(screen.top())
    } else {
        (point.y - clamped.y).clamp(
            screen.top(),
            (screen.bottom() - clamped.y).max(screen.top()),
        )
    };
    (Rect::from_min_size(pos2(left, top), clamped), limit)
}

/// Places a submenu beside `anchor`, top-aligned, to the right or else to the left.
fn place_side_start(anchor: Rect, size: Vec2, screen: Rect, gap: f32) -> (Rect, FloatLimit) {
    let (clamped, limit) = viewport_clamp(size, screen);
    let left = if anchor.right() + gap + clamped.x <= screen.right() {
        anchor.right() + gap
    } else {
        (anchor.left() - gap - clamped.x).clamp(
            screen.left(),
            (screen.right() - clamped.x).max(screen.left()),
        )
    };
    let top = anchor.top().clamp(
        screen.top(),
        (screen.bottom() - clamped.y).max(screen.top()),
    );
    (Rect::from_min_size(pos2(left, top), clamped), limit)
}

/// Computes the layer rectangle, viewport limits and optional forced width.
///
/// `offset` translates the placed layer after clamping to `screen`.
pub fn place(
    anchor: PopoverAnchor,
    placement: Placement,
    size: Vec2,
    screen: Rect,
    gap: f32,
    offset: Vec2,
) -> Placed {
    let rect = anchor.rect();
    let forced_width = match (placement, anchor) {
        (Placement::BelowStretch, PopoverAnchor::Rect(r)) => Some(r.width().min(screen.width())),
        _ => None,
    };
    let effective = vec2(forced_width.unwrap_or(size.x), size.y);
    let (placed, limit) = match placement {
        Placement::BelowStart | Placement::BelowStretch => fit_layer(
            rect,
            effective,
            screen,
            gap,
            LayerSide::Below,
            LayerAlign::Start,
        ),
        Placement::BelowEnd => fit_layer(
            rect,
            effective,
            screen,
            gap,
            LayerSide::Below,
            LayerAlign::End,
        ),
        Placement::Above => fit_layer(
            rect,
            effective,
            screen,
            gap,
            LayerSide::Above,
            LayerAlign::Center,
        ),
        Placement::Below => fit_layer(
            rect,
            effective,
            screen,
            gap,
            LayerSide::Below,
            LayerAlign::Center,
        ),
        Placement::Side(side, align) => fit_layer(rect, effective, screen, gap, side, align),
        Placement::AtPoint => place_at_point(rect.left_top(), effective, screen),
        Placement::SideStart => place_side_start(rect, effective, screen, gap),
    };
    Placed {
        rect: placed.translate(offset),
        limit,
        forced_width,
    }
}

/// The side a sliding transition of a placed layer comes from: away from the anchor.
pub fn side_from_anchor(anchor: PopoverAnchor, layer: Rect) -> TransitionSide {
    let a = anchor.rect();
    if layer.top() >= a.bottom() - 1.0 {
        TransitionSide::Top
    } else if layer.bottom() <= a.top() + 1.0 {
        TransitionSide::Bottom
    } else if layer.left() >= a.right() - 1.0 {
        TransitionSide::Start
    } else if layer.right() <= a.left() + 1.0 {
        TransitionSide::End
    } else {
        TransitionSide::Top
    }
}

/// The point on `layer` nearest to the anchor center, used as the scale origin for `Grow`.
pub fn origin_from_anchor(anchor: PopoverAnchor, layer: Rect) -> Pos2 {
    let center = anchor.rect().center();
    pos2(
        center.x.clamp(layer.left(), layer.right()),
        center.y.clamp(layer.top(), layer.bottom()),
    )
}
