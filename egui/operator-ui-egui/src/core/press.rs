//! Press and hover feedback of `docs/foundations/states.md`: the bounded ripple and the eased
//! hover and press amounts.

use egui::{Pos2, Response, Ui};

use super::motion::{durations, standard};
use super::palette::tint;
use super::surface::Surface;
use super::units::secs;

/// Growth time of the ripple.
const GROW: f32 = 0.33;
/// Fade time of the ripple after release.
const FADE: f32 = 0.22;

/// One ripple: where and when the press started, and when it was released.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ripple {
    pub origin: Pos2,
    pub start: f64,
    pub released: Option<f64>,
}

impl Ripple {
    /// Share of the reach covered at `now`; the ripple holds its last frame while held.
    pub fn growth(&self, now: f64) -> f32 {
        standard(((now - self.start) as f32 / GROW).min(1.0))
    }

    /// Opacity at `now`: `24%` dark, `16%` light, fading only after release and full growth.
    pub fn alpha(&self, now: f64, dark: bool) -> f32 {
        let strength = if dark { 0.24 } else { 0.16 };
        let Some(released) = self.released else {
            return strength;
        };
        let fade_from = released.max(self.start + f64::from(GROW));
        strength * (1.0 - ((now - fade_from) as f32 / FADE).clamp(0.0, 1.0))
    }
}

/// Paints the press ripple of `response` inside `rect`. `enabled` is false while pending or
/// disabled, which suppresses new ripples.
pub fn paint_ripple(surface: Surface<'_>, enabled: bool) {
    let Surface {
        ui,
        painter,
        rect,
        response,
        palette,
    } = surface;
    let id = response.id.with("ripple");
    let ctx = ui.ctx();
    let now = ui.input(|input| input.time);
    let down = response.is_pointer_button_down_on();
    let mut ripple: Option<Ripple> = ctx.data(|data| data.get_temp(id));
    let pressed_now = ui.input(|input| input.pointer.any_pressed());
    if enabled
        && down
        && pressed_now
        && let Some(origin) = ui.input(|input| input.pointer.press_origin())
    {
        ripple = Some(Ripple {
            origin,
            start: now,
            released: None,
        });
    }
    let Some(mut current) = ripple else {
        return;
    };
    if current.released.is_none() && !down {
        current.released = Some(now);
    }
    let alpha = current.alpha(now, palette.dark);
    if alpha <= 0.0 {
        ctx.data_mut(|data| data.remove::<Ripple>(id));
        return;
    }
    let reach = [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ]
    .iter()
    .map(|corner| corner.distance(current.origin))
    .fold(0.0, f32::max);
    painter
        .with_clip_rect(rect.intersect(painter.clip_rect()))
        .circle_filled(
            current.origin,
            reach * current.growth(now),
            tint(palette.ripple, alpha),
        );
    ctx.data_mut(|data| data.insert_temp(id, current));
    ctx.request_repaint();
}

/// How far the pointer has come over an enabled control, `0` to `1`, over `state_color`.
pub fn hover_amount(ui: &Ui, response: &Response) -> f32 {
    ui.ctx().animate_bool_with_time_and_easing(
        response.id.with("hover"),
        response.hovered() && response.enabled(),
        secs(durations::STATE_COLOR_MS),
        standard,
    )
}

/// How far a press has come, `0` to `1`.
pub fn press_amount(ui: &Ui, response: &Response) -> f32 {
    ui.ctx().animate_bool_with_time_and_easing(
        response.id.with("press"),
        response.is_pointer_button_down_on() && response.enabled(),
        secs(durations::STATE_COLOR_MS) / 2.0,
        standard,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn the_ripple_holds_while_pressed_and_fades_after_growth() {
        let held = Ripple {
            origin: pos2(0.0, 0.0),
            start: 0.0,
            released: None,
        };
        assert_eq!(held.alpha(5.0, true), 0.24);
        assert!((held.growth(5.0) - 1.0).abs() < 1e-3);
        let quick = Ripple {
            released: Some(0.1),
            ..held
        };
        assert_eq!(
            quick.alpha(0.33, false),
            0.16,
            "the fade waits for full growth"
        );
        assert!(quick.alpha(0.33 + 0.22, false) < 1e-6);
    }
}
