//! Laying out text for painting: one line, cut with an ellipsis, or wrapped to a width.

use std::sync::Arc;

use egui::{
    Align, Color32, FontSelection, Galley, Painter, Rect, RichText, TextWrapMode, Ui, WidgetText,
    pos2,
};

/// Text on one line at its natural width.
pub fn galley(ui: &Ui, text: RichText) -> Arc<Galley> {
    laid_out(ui, text, TextWrapMode::Extend, f32::INFINITY)
}

/// Text on one line, cut with an ellipsis at `width`.
pub fn truncated(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    laid_out(ui, text, TextWrapMode::Truncate, width)
}

/// Text wrapped at `width`.
pub fn wrapped(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    laid_out(ui, text, TextWrapMode::Wrap, width)
}

/// Text wrapped at `width` to at most `rows` lines, the last one cut with an ellipsis.
pub fn limited(ui: &Ui, text: RichText, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = Arc::unwrap_or_clone(WidgetText::from(text).into_layout_job(
        ui.style(),
        FontSelection::Default,
        Align::Min,
    ));
    job.wrap.max_width = width.max(0.0);
    job.wrap.max_rows = rows;
    job.wrap.overflow_character = Some('…');
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn laid_out(ui: &Ui, text: RichText, mode: TextWrapMode, width: f32) -> Arc<Galley> {
    WidgetText::from(text).into_galley(ui, Some(mode), width.max(0.0), FontSelection::Default)
}

/// Paints text in `rect`, centered vertically and placed by `align` horizontally, on whole points.
pub fn paint_aligned(
    painter: &Painter,
    rect: Rect,
    galley: Arc<Galley>,
    align: Align,
    color: Color32,
) {
    let x = match align {
        Align::Min => rect.left(),
        Align::Center => rect.center().x - galley.size().x / 2.0,
        Align::Max => rect.right() - galley.size().x,
    };
    let y = rect.center().y - galley.size().y / 2.0;
    painter.galley(pos2(x, y).round(), galley, color);
}
