//! Surface painting and transition transforms for [`Popover`](super::Popover).

use egui::emath::TSTransform;
use egui::{Context, LayerId, Painter, Rect, Shape, Vec2, vec2};

use crate::core::elevation::{paint_raised_outline, raised_shadow_shape};
use crate::core::motion::{Frame, Preset};
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

use super::PopoverMetrics;
use super::placement::{PopoverAnchor, TransitionSide, origin_from_anchor, side_from_anchor};

/// Paints the raised shadow, surface fill and `0.25 DU` `accent` frame of a popover.
pub(super) fn paint_surface(
    painter: &Painter,
    slot: egui::layers::ShapeIdx,
    rect: Rect,
    metrics: PopoverMetrics,
    theme: &Theme,
) {
    let shadow_rect = rect.translate(vec2(0.0, du(metrics.shadow_y.or(0.0))));
    let blur = metrics.shadow_blur.or(dim::RAISED_SHADOW);
    let shadow = raised_shadow_shape(shadow_rect, blur, &theme.palette);
    let fill = Shape::rect_filled(rect, 0.0, theme.palette.surface);
    painter.set(slot, Shape::Vec(vec![shadow, fill]));
    paint_raised_outline(painter, rect, &theme.palette);
}

/// Computes the scale and slide transform of `frame`, or `None` when the layer is at rest.
pub(super) fn layer_transform(
    preset: Preset,
    frame: Frame,
    anchor: PopoverAnchor,
    rect: Rect,
) -> Option<TSTransform> {
    let shift = slide_shift(preset, frame.offset, anchor, rect);
    let scale = frame.scale;
    if shift == Vec2::ZERO && (scale - 1.0).abs() < 1e-4 {
        return None;
    }
    let origin = match preset {
        Preset::Grow => origin_from_anchor(anchor, rect).to_vec2(),
        _ => rect.center().to_vec2(),
    };
    Some(
        TSTransform::from_translation(origin + shift)
            * TSTransform::from_scaling(scale)
            * TSTransform::from_translation(-origin),
    )
}

/// Applies the scale and slide transform of `frame` to the popover's egui layer.
pub(super) fn apply_transform(
    ctx: &Context,
    layer_id: LayerId,
    preset: Preset,
    frame: Frame,
    anchor: PopoverAnchor,
    rect: Rect,
) {
    if let Some(transform) = layer_transform(preset, frame, anchor, rect) {
        ctx.set_transform_layer(layer_id, transform);
    }
}

fn slide_distance(preset: Preset, offset: f32, rect: Rect) -> f32 {
    if offset <= 0.0 {
        return 0.0;
    }
    match preset {
        Preset::FadeSlide => du(2.0) * offset,
        Preset::Slide => rect.width().max(rect.height()) * offset,
        _ => 0.0,
    }
}

fn side_vector(side: TransitionSide, distance: f32) -> Vec2 {
    match side {
        TransitionSide::Top => vec2(0.0, -distance),
        TransitionSide::Bottom => vec2(0.0, distance),
        TransitionSide::Start => vec2(-distance, 0.0),
        TransitionSide::End => vec2(distance, 0.0),
    }
}

/// Translation offset for a sliding transition moving away from `anchor`.
pub(super) fn slide_shift(preset: Preset, offset: f32, anchor: PopoverAnchor, rect: Rect) -> Vec2 {
    let distance = slide_distance(preset, offset, rect);
    if distance == 0.0 {
        return Vec2::ZERO;
    }
    side_vector(side_from_anchor(anchor, rect), distance)
}
