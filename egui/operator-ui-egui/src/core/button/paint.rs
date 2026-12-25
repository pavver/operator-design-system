//! The painting of a button: fill, ripple, result background and the state border.

use egui::Color32;

use super::ButtonVariant;
use crate::core::action::Outcome;
use crate::core::border::{
    Outline, paint_border, paint_result_background, paint_segment, result_color,
};
use crate::core::palette::{mix, tint};
use crate::core::press::{hover_amount, paint_ripple, press_amount};
use crate::core::state::{ControlState, Look};
use crate::core::surface::Surface;

/// What the body paint decided: the state of the border and the content colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub state: ControlState,
    pub content: Color32,
    /// Color of the spinner and the pending segment.
    pub loader: Color32,
}

/// Paints fill, ripple and result background of a button, and returns its border state and
/// content colors. `base` is the component's own content color.
pub fn paint_body(
    surface: Surface<'_>,
    variant: ButtonVariant,
    look: &Look,
    held: Option<ControlState>,
    base: Color32,
    enabled: bool,
) -> Body {
    let Surface {
        painter,
        rect,
        palette,
        ..
    } = surface;
    if !enabled {
        painter.rect_filled(rect, 0.0, palette.disabled_surface);
        return Body {
            state: ControlState::Disabled,
            content: palette.text_disabled,
            loader: palette.pending,
        };
    }
    let colors = variant.colors(palette);
    let content = colors.content.unwrap_or(base);
    let loader = if variant.is_solid() {
        content
    } else {
        palette.pending
    };
    let (hover, press) = amounts(surface, look, held);
    painter.rect_filled(
        rect,
        0.0,
        fill(surface, variant, look, held, [hover, press]),
    );
    let content = match look.result {
        Some(outcome) => paint_result(surface, variant.is_solid(), look, outcome, content),
        None => content,
    };
    paint_ripple(surface, !look.is_pending());
    let state = match (look.moves(), press > 0.5 || hover > 0.5) {
        (true, _) => look.state(),
        (false, true) => ControlState::Pressed,
        (false, false) => held.unwrap_or(ControlState::Idle),
    };
    Body {
        state,
        content,
        loader,
    }
}

/// How hovered and how pressed the button looks: no hover while a request moves, no press while
/// it runs, full press while `Pressed` is held from outside.
fn amounts(surface: Surface<'_>, look: &Look, held: Option<ControlState>) -> (f32, f32) {
    let Surface { ui, response, .. } = surface;
    let hover = if look.moves() {
        0.0
    } else {
        hover_amount(ui, response)
    };
    let press = match (look.is_pending(), held) {
        (true, _) => 0.0,
        (false, Some(ControlState::Pressed)) => 1.0,
        (false, _) => press_amount(ui, response),
    };
    (hover, press)
}

/// The body fill: the variant's rest color, or the selection, toward hover and press. Under a
/// result a tinted variant rests on the plain surface, so every result looks the same.
fn fill(
    surface: Surface<'_>,
    variant: ButtonVariant,
    look: &Look,
    held: Option<ControlState>,
    [hover, press]: [f32; 2],
) -> Color32 {
    let palette = surface.palette;
    let colors = variant.colors(palette);
    let rest = match held {
        Some(ControlState::Selected) => palette.selection,
        _ => colors.rest,
    };
    let rest = match look.result {
        Some(_) if !variant.is_solid() => mix(rest, palette.surface, look.result_alpha),
        _ => rest,
    };
    mix(mix(rest, colors.hover, hover), colors.pressed, press)
}

/// Paints the result over the body and returns the content color: a solid button takes the
/// result fill with `on_result` content, the others the tinted background and result content.
fn paint_result(
    surface: Surface<'_>,
    solid: bool,
    look: &Look,
    outcome: Outcome,
    content: Color32,
) -> Color32 {
    let Surface {
        painter,
        rect,
        palette,
        ..
    } = surface;
    if !solid {
        paint_result_background(painter, rect, look, palette);
        return mix(content, result_color(outcome, palette), look.result_alpha);
    }
    let fill = match outcome {
        Outcome::Success => palette.success_fill,
        Outcome::Error => palette.error_fill,
    };
    painter.rect_filled(rect, 0.0, tint(fill, look.result_alpha));
    mix(content, palette.on_result, look.result_alpha)
}

/// Paints the state border of a button in its variant's outline colors. `segment` is the
/// opacity of the pending segment.
pub fn paint_button_border(
    surface: Surface<'_>,
    variant: ButtonVariant,
    body: &Body,
    look: &Look,
    segment: f32,
) {
    let Surface {
        painter,
        rect,
        palette,
        ..
    } = surface;
    let colors = variant.colors(palette);
    let outline = match body.state {
        ControlState::Idle => Outline {
            color: colors.outline,
            ..Outline::of(ControlState::Idle, palette)
        },
        ControlState::Pressed => Outline {
            color: colors.outline_active,
            ..Outline::of(ControlState::Pressed, palette)
        },
        // Under the running segment a solid button shows a surface ring, since `pending` can
        // match its fill.
        ControlState::Pending if variant.is_solid() => Outline {
            color: palette.surface,
            ..Outline::of(ControlState::Idle, palette)
        },
        ControlState::Pending => Outline {
            color: colors.outline,
            ..Outline::of(ControlState::Idle, palette)
        },
        state => Outline::of(state, palette),
    };
    let solid_result = variant.is_solid() && look.result.is_some();
    let outline = if solid_result {
        Outline::none()
    } else {
        outline
    };
    let mut shown = *look;
    shown.pending = None;
    paint_border(painter, rect, outline, &shown, 0.0, palette);
    if let Some(elapsed) = look.pending {
        paint_segment(painter, rect, elapsed, tint(body.loader, segment));
    }
}
