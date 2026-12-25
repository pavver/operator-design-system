//! `ProgressIndicator` and `PendingIndicator` (`docs/components/primitives.md`).

use std::f32::consts::TAU;

use egui::{Color32, Painter, Pos2, Stroke, Ui, pos2};

use super::motion::durations;
use super::palette::tint;
use super::units::{SPINNER_STROKE, secs};

/// A 270° arc turning once per `spinner_lap`, with round caps.
pub fn paint_spinner(
    ui: &Ui,
    painter: &Painter,
    center: Pos2,
    diameter: f32,
    width: f32,
    color: Color32,
) {
    if color.a() == 0 {
        return;
    }
    let time = ui.input(|input| input.time) as f32;
    let turn = (time / secs(durations::SPINNER_LAP_MS)).fract() * TAU;
    let radius = (diameter - width) / 2.0;
    let steps = 36;
    let points: Vec<Pos2> = (0..=steps)
        .map(|step| {
            let angle = turn + 0.75 * TAU * step as f32 / steps as f32;
            pos2(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect();
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        painter.circle_filled(*first, width / 2.0, color);
        painter.circle_filled(*last, width / 2.0, color);
    }
    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
    ui.ctx().request_repaint();
}

/// The spinner inside an async control: `spinner_stroke`, in `color` (`pending`, or the content
/// color on solid fills), at `alpha`.
pub fn paint_pending_indicator(
    ui: &Ui,
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    alpha: f32,
) {
    paint_spinner(
        ui,
        painter,
        center,
        size,
        SPINNER_STROKE,
        tint(color, alpha),
    );
}
