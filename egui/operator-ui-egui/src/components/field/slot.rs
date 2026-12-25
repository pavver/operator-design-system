//! The slots of a field: what goes inside the box before and after the control, and outside it.

use std::sync::Arc;

use egui::{Color32, Galley, Id, Rect, Sense, Ui, UiBuilder, vec2};

use super::FieldMetrics;
use crate::core::icon::{Icon, paint_icon};
use crate::core::text::galley;
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

/// Content of a field slot.
///
/// Inside the box an icon gets a square `slot_size` cell, a text keeps the box padding towards
/// the edge and `pad_tight` towards the control, and a custom view sits flush against the edge.
pub enum Slot<'a> {
    Icon(Icon),
    Text(String),
    Ui(Box<dyn FnOnce(&mut Ui) + 'a>),
}

impl<'a> Slot<'a> {
    /// A custom view; it lays itself out left to right at the full height of the row.
    pub fn ui(add: impl FnOnce(&mut Ui) + 'a) -> Self {
        Self::Ui(Box::new(add))
    }
}

impl From<Icon> for Slot<'_> {
    fn from(icon: Icon) -> Self {
        Self::Icon(icon)
    }
}

impl From<&str> for Slot<'_> {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Slot<'_> {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// Which edge of the box a slot sits against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Start,
    End,
}

/// Text of a slot in the field's font size.
pub(super) fn affix_galley(
    ui: &Ui,
    theme: &Theme,
    text: &str,
    metrics: FieldMetrics,
) -> Arc<Galley> {
    galley(
        ui,
        theme.rich(text, metrics.text_style(), Color32::PLACEHOLDER),
    )
}

/// The colour of slot icons and texts.
pub(super) fn slot_color(theme: &Theme, enabled: bool) -> Color32 {
    if enabled {
        theme.palette.text_secondary
    } else {
        theme.palette.text_disabled
    }
}

/// Lays out `slot` inside the box from the cursor of `ui`, full `height`, against `edge`.
pub(super) fn inner_slot(ui: &mut Ui, slot: Slot<'_>, edge: Edge, metrics: FieldMetrics) {
    let theme = Theme::get(ui.ctx());
    let height = ui.available_height();
    let color = slot_color(&theme, ui.is_enabled());
    match slot {
        Slot::Icon(icon) => {
            let side = metrics.slot_side();
            let (rect, _) = ui.allocate_exact_size(vec2(side, height), Sense::hover());
            paint_icon(ui, icon, rect.center(), du(dim::ICON_SMALL), color);
        }
        Slot::Text(text) => {
            let shown = affix_galley(ui, &theme, &text, metrics);
            let (edge_pad, inner_pad) =
                (du(metrics.padding_x.or(dim::PAD_CARD)), du(dim::PAD_TIGHT));
            let (left, right) = match edge {
                Edge::Start => (edge_pad, inner_pad),
                Edge::End => (inner_pad, edge_pad),
            };
            let size = vec2(left + shown.size().x + right, height);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let top = rect.center().y - shown.size().y / 2.0;
            ui.painter()
                .galley(egui::pos2(rect.left() + left, top).round(), shown, color);
        }
        Slot::Ui(add) => add(ui),
    }
}

/// Lays out an outer slot from the cursor of `ui`.
pub(super) fn outer_slot(ui: &mut Ui, slot: Slot<'_>, metrics: FieldMetrics) {
    let theme = Theme::get(ui.ctx());
    let color = slot_color(&theme, ui.is_enabled());
    match slot {
        Slot::Icon(icon) => {
            let side = du(dim::ICON_SMALL);
            let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
            paint_icon(ui, icon, rect.center(), side, color);
        }
        Slot::Text(text) => {
            let shown = affix_galley(ui, &theme, &text, metrics);
            let (rect, _) = ui.allocate_exact_size(shown.size(), Sense::hover());
            ui.painter().galley(rect.min, shown, color);
        }
        Slot::Ui(add) => add(ui),
    }
}

/// Lays out `add` in a left-to-right child of `ui` that ends at the right edge of `area`.
///
/// The width is only known after the content ran, so it is taken from the frame before; when it
/// changed the frame is discarded and laid out again. Returns the width the content took.
pub(super) fn at_end(ui: &mut Ui, id: Id, area: Rect, add: impl FnOnce(&mut Ui)) -> f32 {
    let known: f32 = ui.data(|data| data.get_temp(id)).unwrap_or(0.0);
    let start = egui::pos2(area.right() - known, area.top());
    let rect = Rect::from_min_max(start, area.max);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    add(&mut child);
    let width = child.min_rect().width();
    if (width - known).abs() > 0.01 {
        ui.data_mut(|data| data.insert_temp(id, width));
        ui.ctx().request_discard("a field slot changed its width");
    }
    known
}
