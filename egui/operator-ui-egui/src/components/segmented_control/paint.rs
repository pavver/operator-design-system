//! The painting of the segmented control: track, hover, indicator, items and focus.

use egui::{
    Align, Color32, CursorIcon, Id, Painter, Rect, Response, Stroke, StrokeKind, Ui, pos2, vec2,
};

use super::{SegmentItem, SegmentedControl, SegmentedMetrics};
use crate::core::border::{Outline, paint_border, paint_focus_ring, result_color};
use crate::core::icon::paint_icon;
use crate::core::motion::durations;
use crate::core::palette::{Palette, mix, tint};
use crate::core::press::hover_amount;
use crate::core::spinner::paint_pending_indicator;
use crate::core::state::{ControlState, Look};
use crate::core::text::{galley, paint_aligned};
use crate::core::theme::Theme;
use crate::core::typography::{BOLD, MEDIUM, TextStyle, Type};
use crate::core::units::{BORDER, dim, du, secs};

/// The cell of item `index` of `count` across `track`.
pub(super) fn cell(track: Rect, count: usize, index: usize) -> Rect {
    let width = track.width() / count as f32;
    Rect::from_min_size(
        pos2(track.left() + width * index as f32, track.top()),
        vec2(width, track.height()),
    )
}

impl SegmentedControl<'_> {
    pub(super) fn paint(&self, ui: &Ui, view: &View, responses: &[Response], theme: &Theme) {
        let palette = &theme.palette;
        let painter = ui.painter();
        if self.enabled {
            painter.rect_filled(view.rect, 0.0, palette.surface_alt);
            paint_hover(ui, view, responses, palette);
            paint_indicator(painter, view, palette);
        } else {
            painter.rect_filled(view.rect, 0.0, palette.disabled_surface);
        }
        for (index, item) in self.items.iter().enumerate() {
            let cell = cell(view.track, view.count, index);
            self.paint_segment(ui, view, index, item, theme);
            if responses.get(index).is_some_and(Response::has_focus) {
                paint_focus_ring(painter, cell, palette);
            }
        }
        let outline = if self.enabled {
            palette.border
        } else {
            palette.disabled_border
        };
        painter.rect_stroke(
            view.rect,
            0.0,
            Stroke::new(BORDER, outline),
            StrokeKind::Inside,
        );
    }

    /// One segment's content: lit when shown, tinted by a result, under the spinner while its
    /// request runs.
    fn paint_segment(
        &self,
        ui: &Ui,
        view: &View,
        index: usize,
        item: &SegmentItem<'_>,
        theme: &Theme,
    ) {
        let palette = &theme.palette;
        let m = self.metrics;
        let look = view.look;
        let cell = cell(view.track, view.count, index);
        let shown = index == view.shown;
        let lit = ui.ctx().animate_bool_with_time(
            view.id.with(("lit", index)),
            shown,
            secs(durations::SEGMENT_SLIDE_MS),
        );
        let mut color = if self.enabled {
            mix(palette.text_secondary, palette.accent, lit)
        } else {
            palette.text_disabled
        };
        if let (Some(outcome), true) = (look.result, index == view.flashed) {
            color = mix(color, result_color(outcome, palette), look.result_alpha);
        }
        if look.is_pending() && shown {
            let size = du(m.icon_size.or(dim::ICON_SMALL));
            let spinner = 1.0 - look.handoff();
            paint_pending_indicator(
                ui,
                ui.painter(),
                cell.center(),
                size,
                palette.pending,
                spinner,
            );
            color = tint(color, look.handoff());
        }
        let style = TextStyle::of(Type::BodySmall)
            .weight(if shown { BOLD } else { MEDIUM })
            .metrics(m.font_size, m.line_height);
        let text = theme.rich(item.text.unwrap_or_default(), style, color);
        paint_item(ui, cell, item, text, color, &m);
    }
}

/// The hover tint of the segments that are not shown, while nothing runs.
fn paint_hover(ui: &Ui, view: &View, responses: &[Response], palette: &Palette) {
    if view.look.is_pending() {
        return;
    }
    for (index, response) in responses.iter().enumerate() {
        if index == view.shown {
            continue;
        }
        let cell = cell(view.track, view.count, index);
        ui.painter()
            .rect_filled(cell, 0.0, tint(palette.hover, hover_amount(ui, response)));
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }
}

/// The sliding indicator: an accent outline, or the state border in the async variant.
fn paint_indicator(painter: &Painter, view: &View, palette: &Palette) {
    let track = view.track;
    let width = track.width() / view.count as f32;
    let indicator = Rect::from_min_size(
        pos2(track.left() + width * view.position, track.top()),
        vec2(width, track.height()),
    );
    painter.rect_filled(indicator, 0.0, tint(palette.accent, 0.15));
    if view.asynchronous {
        let rest = Outline::of(ControlState::Idle, palette);
        paint_border(
            painter,
            indicator,
            rest,
            &view.look,
            view.look.handoff(),
            palette,
        );
    } else {
        let stroke = Stroke::new(BORDER, palette.accent);
        painter.rect_stroke(indicator, 0.0, stroke, StrokeKind::Inside);
    }
}

/// What one frame of the control paints.
#[derive(Clone, Copy)]
pub(super) struct View {
    pub(super) id: Id,
    pub(super) rect: Rect,
    pub(super) track: Rect,
    pub(super) count: usize,
    pub(super) position: f32,
    pub(super) shown: usize,
    pub(super) flashed: usize,
    pub(super) asynchronous: bool,
    pub(super) look: Look,
}

/// An item's icon and text, centered in its cell.
fn paint_item(
    ui: &Ui,
    cell: Rect,
    item: &SegmentItem<'_>,
    text: egui::RichText,
    color: Color32,
    m: &SegmentedMetrics,
) {
    let icon_size = du(m.icon_size.or(dim::ICON_SMALL));
    let words = item.text.map(|_| galley(ui, text));
    let gap = if item.icon.is_some() && words.is_some() {
        du(m.gap.or(dim::PAD_SMALL))
    } else {
        0.0
    };
    let icon_width = item.icon.map_or(0.0, |_| icon_size);
    let total = icon_width + gap + words.as_ref().map_or(0.0, |w| w.size().x);
    let left = cell.center().x - total / 2.0;
    if let Some(icon) = item.icon {
        paint_icon(
            ui,
            icon,
            pos2(left + icon_size / 2.0, cell.center().y),
            icon_size,
            color,
        );
    }
    if let Some(words) = words {
        let rect = Rect::from_min_max(pos2(left + icon_width + gap, cell.top()), cell.max);
        paint_aligned(ui.painter(), rect, words, Align::Min, color);
    }
}
