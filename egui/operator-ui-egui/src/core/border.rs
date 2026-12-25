//! The state border of `docs/foundations/states.md`: base outline, result background, result
//! pulse and pending segment, plus the focus ring. Every stroke lies inside the bounds.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind};

use super::action::Outcome;
use super::motion::{durations, standard};
use super::palette::{Palette, tint};
use super::state::{ControlState, Look};
use super::units::{BORDER, BORDER_THICK, SPINNER_STROKE, dim, du, secs};

/// The base outline of a state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub color: Color32,
    pub width: f32,
}

impl Outline {
    pub fn of(state: ControlState, palette: &Palette) -> Self {
        let (color, width) = match state {
            ControlState::Pressed => (palette.border_strong, BORDER),
            ControlState::Focused | ControlState::Selected => (palette.accent, BORDER * 1.5),
            ControlState::Disabled => (palette.disabled_border, BORDER),
            _ => (palette.border, BORDER),
        };
        Self { color, width }
    }

    pub const fn none() -> Self {
        Self {
            color: Color32::TRANSPARENT,
            width: 0.0,
        }
    }
}

pub fn result_color(outcome: Outcome, palette: &Palette) -> Color32 {
    match outcome {
        Outcome::Success => palette.success,
        Outcome::Error => palette.error,
    }
}

/// The result color at 15% on its own layer, for components that tint their background.
pub fn paint_result_background(painter: &Painter, rect: Rect, look: &Look, palette: &Palette) {
    if let Some(outcome) = look.result {
        let color = tint(result_color(outcome, palette), 0.15 * look.result_alpha);
        painter.rect_filled(rect, 0.0, color);
    }
}

/// Alpha of the result pulse `age` seconds into the result: `0.55` to `1.0`, `400 ms` each way.
pub fn pulse_alpha(age: f32) -> f32 {
    let phase = age.max(0.0) / secs(durations::RESULT_PULSE_HALF_MS);
    let swing = if (phase as u32).is_multiple_of(2) {
        1.0 - phase.fract()
    } else {
        phase.fract()
    };
    0.55 + 0.45 * standard(swing)
}

/// The outline a border follows: a rectangle, or a capsule for the round exceptions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bounds {
    Rect(Rect),
    /// Fully rounded along its shorter side.
    Capsule(Rect),
}

impl Bounds {
    pub const fn rect(self) -> Rect {
        match self {
            Bounds::Rect(rect) | Bounds::Capsule(rect) => rect,
        }
    }

    fn radius(self) -> f32 {
        match self {
            Bounds::Rect(_) => 0.0,
            Bounds::Capsule(rect) => rect.height().min(rect.width()) / 2.0,
        }
    }

    fn stroke(self, painter: &Painter, stroke: Stroke) {
        painter.rect_stroke(self.rect(), self.radius(), stroke, StrokeKind::Inside);
    }
}

/// The state border over the content. `segment` is the opacity of the pending segment, which
/// controls with their own element fade in at the hand-off and others show at once.
pub fn paint_border(
    painter: &Painter,
    bounds: impl Into<Bounds>,
    base: Outline,
    look: &Look,
    segment: f32,
    palette: &Palette,
) {
    let bounds = bounds.into();
    if base.width > 0.0 {
        bounds.stroke(painter, Stroke::new(base.width, base.color));
    }
    if let Some(outcome) = look.result {
        let alpha = pulse_alpha(look.result_age) * look.result_alpha;
        bounds.stroke(
            painter,
            Stroke::new(BORDER * 2.0, tint(result_color(outcome, palette), alpha)),
        );
    }
    if let Some(elapsed) = look.pending {
        paint_segment(painter, bounds, elapsed, tint(palette.pending, segment));
    }
}

impl From<Rect> for Bounds {
    fn from(rect: Rect) -> Self {
        Bounds::Rect(rect)
    }
}

/// The pending segment: 25% of the perimeter, one clockwise lap per `pending_lap`.
pub fn paint_segment(painter: &Painter, bounds: impl Into<Bounds>, elapsed: f32, color: Color32) {
    if color.a() == 0 {
        return;
    }
    let lap = (elapsed / secs(durations::PENDING_LAP_MS)).fract();
    let points = match bounds.into() {
        Bounds::Rect(rect) => {
            let inset = rect.shrink(SPINNER_STROKE / 2.0);
            let perimeter = 2.0 * (inset.width() + inset.height());
            along_outline(inset, lap * perimeter, perimeter * 0.25)
        }
        Bounds::Capsule(rect) => along_capsule(rect.shrink(SPINNER_STROKE / 2.0), lap, 0.25),
    };
    painter.add(egui::Shape::line(
        points,
        Stroke::new(SPINNER_STROKE, color),
    ));
}

/// Points of a horizontal capsule's outline, clockwise from the start of its top edge, from
/// share `start` of the perimeter for share `length`.
pub fn along_capsule(rect: Rect, start: f32, length: f32) -> Vec<Pos2> {
    let r = rect.height() / 2.0;
    let straight = (rect.width() - 2.0 * r).max(0.0);
    let arc = std::f32::consts::PI * r;
    let perimeter = 2.0 * (straight + arc);
    let at = |share: f32| {
        let d = share.rem_euclid(1.0) * perimeter;
        let (top, right) = (rect.top() + r, rect.right() - r);
        let left = rect.left() + r;
        if d < straight {
            egui::pos2(left + d, rect.top())
        } else if d < straight + arc {
            let angle = -std::f32::consts::FRAC_PI_2 + (d - straight) / r;
            egui::pos2(right + r * angle.cos(), top + r * angle.sin())
        } else if d < 2.0 * straight + arc {
            egui::pos2(right - (d - straight - arc), rect.bottom())
        } else {
            let angle = std::f32::consts::FRAC_PI_2 + (d - 2.0 * straight - arc) / r;
            egui::pos2(left + r * angle.cos(), top + r * angle.sin())
        }
    };
    let steps = ((length * perimeter / 2.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|i| at(start + length * i as f32 / steps as f32))
        .collect()
}

/// Points of the outline of `rect`, clockwise from the top left corner, from `start` for `length`.
pub fn along_outline(rect: Rect, start: f32, length: f32) -> Vec<Pos2> {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let perimeter = 2.0 * (rect.width() + rect.height());
    if perimeter <= 0.0 {
        return Vec::new();
    }
    let at = |distance: f32| {
        let mut left = distance.rem_euclid(perimeter);
        for i in 0..4 {
            let (from, to) = (corners[i], corners[(i + 1) % 4]);
            let span = from.distance(to);
            if left <= span {
                return from + (to - from) * (left / span.max(f32::EPSILON));
            }
            left -= span;
        }
        corners[0]
    };
    let begin = start.rem_euclid(perimeter);
    let distances = [
        0.0,
        rect.width(),
        rect.width() + rect.height(),
        2.0 * rect.width() + rect.height(),
    ];
    let mut turns: Vec<f32> = distances
        .iter()
        .map(|&d| if d <= begin { d + perimeter } else { d })
        .filter(|&d| d - begin < length)
        .collect();
    turns.sort_by(f32::total_cmp);
    std::iter::once(begin)
        .chain(turns)
        .chain(std::iter::once(begin + length))
        .map(at)
        .collect()
}

/// The `0.5 DU` accent ring `0.5 DU` outside a control that has keyboard focus.
pub fn paint_focus_ring(painter: &Painter, rect: Rect, palette: &Palette) {
    let ring = Ring {
        width: BORDER_THICK,
        gap: du(dim::GAP_MICRO),
        color: palette.accent,
    };
    ring.paint(painter, Bounds::Rect(rect));
}

/// A focus ring of a given width, gap and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub width: f32,
    /// Space between the control and the ring.
    pub gap: f32,
    pub color: Color32,
}

impl Ring {
    /// Paints the ring outside `bounds`; a capsule keeps its rounding.
    pub fn paint(self, painter: &Painter, bounds: impl Into<Bounds>) {
        let bounds = bounds.into();
        let radius = match bounds {
            Bounds::Rect(_) => 0.0,
            Bounds::Capsule(_) => bounds.radius() + self.gap,
        };
        let ring = bounds.rect().expand(self.gap);
        let stroke = Stroke::new(self.width, self.color);
        painter.rect_stroke(ring, radius, stroke, StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn the_pending_segment_turns_the_corner() {
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 10.0));
        let points = along_outline(rect, 5.0, 10.0);
        assert_eq!(
            points,
            vec![pos2(5.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 5.0)]
        );
    }

    #[test]
    fn the_segment_wraps_past_the_start_corner() {
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 10.0));
        let points = along_outline(rect, 35.0, 10.0);
        assert_eq!(points, vec![pos2(0.0, 5.0), pos2(0.0, 0.0), pos2(5.0, 0.0)]);
    }

    #[test]
    fn the_capsule_segment_follows_the_round_ends() {
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 10.0));
        let points = along_capsule(rect, 0.0, 0.5);
        assert_eq!(points.first(), Some(&pos2(5.0, 0.0)));
        let last = points.last().copied().unwrap_or_default();
        assert!(
            (last - pos2(15.0, 10.0)).length() < 1e-3,
            "half a lap ends on the bottom edge"
        );
        assert!(points.iter().all(|p| p.x <= 20.0 + 1e-3));
    }

    #[test]
    fn the_pulse_swings_between_its_bounds() {
        assert!((pulse_alpha(0.0) - 1.0).abs() < 1e-3);
        assert!((pulse_alpha(0.4) - 0.55).abs() < 1e-3);
        assert!((pulse_alpha(0.8) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn states_pick_their_outline() {
        let palette = crate::DARK;
        assert_eq!(
            Outline::of(ControlState::Selected, &palette).width,
            BORDER * 1.5
        );
        assert_eq!(
            Outline::of(ControlState::Disabled, &palette).color,
            palette.disabled_border
        );
    }
}
