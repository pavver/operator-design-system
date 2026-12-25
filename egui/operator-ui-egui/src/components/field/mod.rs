//! `Field` (`docs/components/field.md`): the shell of every text-like input. A label, a
//! state-bordered box with slots around the control, and a hint or error line.
//!
//! The field never owns the value: the control inside the box does.

mod button;
#[cfg(any(feature = "text-field", feature = "value-fields"))]
mod input;
mod paint;
mod props;
mod slot;

use egui::{
    Align, Color32, Id, Layout, Painter, Rect, Response, Role, Sense, Shape, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

pub use button::FieldButton;
#[cfg(any(feature = "text-field", feature = "value-fields"))]
pub(crate) use input::{ERROR_HOLD, leave};
use paint::{fill, outline, resolve};
pub use props::{FieldCommon, FieldProps, InputProps, InputText};
pub use slot::Slot;
#[cfg(test)]
use slot::affix_galley;
use slot::{Edge, at_end, inner_slot, outer_slot};

use crate::core::border::paint_border;
use crate::core::state::{ControlState, StateVisual};
use crate::core::text::galley;
use crate::core::theme::Theme;
use crate::core::typography::{TextStyle, Type};
use crate::core::units::{Metric, dim, du};

/// The change of `docs/changes/field/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1300-pending-segment-inside";

/// The look of the box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FieldVariant {
    /// `surface` with the state outline.
    #[default]
    Outlined,
    /// No background and no resting outline; for table cells, property rows and node rows.
    Borderless,
}

/// Metric props in DU, `font_size` in TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldMetrics {
    pub height: Metric,
    pub padding_x: Metric,
    pub slot_size: Metric,
    pub gap: Metric,
    pub slot_gap: Metric,
    pub font_size: Metric,
}

impl FieldMetrics {
    /// The box height in points.
    pub fn box_height(&self) -> f32 {
        du(self.height.or(dim::ROW_STANDARD))
    }

    /// The side of a square slot cell in points.
    pub fn slot_side(&self) -> f32 {
        du(self.slot_size.or(dim::ROW_STANDARD))
    }

    /// The text style of the control.
    pub fn text_style(&self) -> TextStyle {
        TextStyle::of(Type::Body).metrics(self.font_size, Metric::UNSET)
    }
}

/// The field shell: `label`, then `before` | box (`prepend` | control | `append`) | `after`, then
/// the hint or the error.
#[derive(Default)]
pub struct Field<'a> {
    common: FieldCommon<'a>,
    trailing: bool,
    pending_run: bool,
    controls: Option<Slot<'a>>,
}

/// What a field reports after its frame.
pub struct FieldResponse {
    /// The response of the control inside the box.
    pub control: Response,
    /// The state the box showed.
    pub state: ControlState,
    /// The box.
    pub rect: Rect,
}

impl<'a> FieldProps<'a> for Field<'a> {
    fn common(&mut self) -> &mut FieldCommon<'a> {
        &mut self.common
    }
}

impl<'a> Field<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The shell of an input built on the field, with the input's props.
    pub fn from_common(common: FieldCommon<'a>) -> Self {
        Self {
            common,
            ..Self::default()
        }
    }

    /// The box ends with a full-height button, so it keeps no end padding.
    pub fn trailing(mut self, trailing: bool) -> Self {
        self.trailing = trailing;
        self
    }

    /// The built-in buttons of an input built on the field (reveal, save, steppers, picker
    /// arrow): after the `append` slot, flush against the end of the box.
    pub fn controls(mut self, controls: Slot<'a>) -> Self {
        self.controls = Some(controls);
        self
    }

    /// Runs the pending segment on the box outline while the state is `Pending`.
    pub fn pending_run(mut self, run: bool) -> Self {
        self.pending_run = run;
        self
    }

    /// Shows the field with `control` in the box; the control fills the space between the
    /// inner slots and returns its response.
    pub fn show(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> Response) -> FieldResponse {
        ui.vertical(|ui| self.show_inside(ui, control)).inner
    }

    fn show_inside(
        mut self,
        ui: &mut Ui,
        control: impl FnOnce(&mut Ui) -> Response,
    ) -> FieldResponse {
        let theme = Theme::get(ui.ctx());
        let m = self.common.metrics;
        ui.spacing_mut().item_spacing.y = du(m.gap.or(dim::GAP_MICRO));
        let label = self.show_label(ui, &theme);
        let (rect, id, control) = self.show_row(ui, control);
        let state = resolve(self.common.external(), control.has_focus());
        let now = ui.input(|input| input.time);
        let look = StateVisual::track(ui.ctx(), id, state, now);
        let palette = &theme.palette;
        let painter = ui.painter();
        painter.set(
            label.background,
            Shape::rect_filled(rect, 0.0, fill(self.common.variant, state, palette)),
        );
        let base = outline(
            state,
            self.common.error.is_some(),
            self.common.variant,
            palette,
        );
        let segment = if self.pending_run { 1.0 } else { 0.0 };
        paint_border(painter, rect, base, &look, segment, palette);
        if look.moves() {
            ui.ctx().request_repaint();
        }
        if let Some((shape, pos, text)) = label.text {
            let color = if state == ControlState::Focused {
                palette.accent
            } else {
                palette.text_secondary
            };
            painter.set(shape, Shape::galley(pos, text, color));
        }
        self.show_bottom(ui, &theme);
        FieldResponse {
            control,
            state,
            rect,
        }
    }

    /// The label, or its slot; a plain label is painted once the state is known.
    fn show_label(&mut self, ui: &mut Ui, theme: &Theme) -> Label {
        if let Some(slot) = self.common.label_slot.take() {
            line_slot(ui, slot, self.common.metrics);
        } else if let Some(text) = &self.common.label {
            let shown = galley(
                ui,
                theme.rich(text, TextStyle::of(Type::Caption), Color32::PLACEHOLDER),
            );
            let (rect, response) = ui.allocate_exact_size(shown.size(), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
            let shape = ui.painter().add(Shape::Noop);
            return Label {
                text: Some((shape, rect.min, shown)),
                background: Label::reserve(ui.painter()),
            };
        }
        Label {
            text: None,
            background: Label::reserve(ui.painter()),
        }
    }

    /// The row: the outer slots and the box with the control; returns the box, its id and the
    /// control's response.
    fn show_row(
        &mut self,
        ui: &mut Ui,
        control: impl FnOnce(&mut Ui) -> Response,
    ) -> (Rect, Id, Response) {
        let m = self.common.metrics;
        let height = m.box_height();
        let width = ui.available_width();
        let (row, row_response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let id = row_response.id;
        let gap = du(m.slot_gap.or(dim::GUTTER));
        let mut left = row.left();
        if let Some(before) = self.common.before.take() {
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(row)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            outer_slot(&mut child, before, m);
            left = child.min_rect().right() + gap;
        }
        let mut right = row.right();
        if let Some(after) = self.common.after.take() {
            let taken = at_end(ui, id.with("after"), row, |ui| outer_slot(ui, after, m));
            right -= taken + gap;
        }
        let rect = Rect::from_x_y_ranges(left..=right.max(left), row.y_range());
        let response = self.show_box(ui, id, rect, control);
        (rect, id, response)
    }

    /// The box contents: the inner slots and the control between them.
    fn show_box(
        &mut self,
        ui: &mut Ui,
        id: Id,
        rect: Rect,
        control: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        let m = self.common.metrics;
        let pad = du(m.padding_x.or(dim::PAD_CARD));
        let mut inner = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("box"))
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        inner.shrink_clip_rect(rect);
        inner.spacing_mut().item_spacing.x = 0.0;
        if self.common.external() == Some(ControlState::Disabled) {
            inner.disable();
        }
        let start = match self.common.prepend.take() {
            Some(slot) => {
                inner_slot(&mut inner, slot, Edge::Start, m);
                inner.min_rect().right()
            }
            None => rect.left() + pad,
        };
        let append = self.common.append.take();
        let controls = self.controls.take();
        let end = if append.is_none() && controls.is_none() {
            rect.right() - if self.trailing { 0.0 } else { pad }
        } else {
            let taken = at_end(&mut inner, id.with("append"), rect, |ui| {
                for slot in [append, controls].into_iter().flatten() {
                    inner_slot(ui, slot, Edge::End, m);
                }
            });
            rect.right() - taken
        };
        let area = Rect::from_x_y_ranges(start..=end.max(start), rect.y_range());
        inner
            .scope_builder(
                UiBuilder::new()
                    .max_rect(area)
                    .layout(Layout::left_to_right(Align::Center)),
                control,
            )
            .inner
    }

    /// The hint, the error or their slot.
    fn show_bottom(&mut self, ui: &mut Ui, theme: &Theme) {
        if let Some(slot) = self.common.hint_slot.take() {
            line_slot(ui, slot, self.common.metrics);
            return;
        }
        let (text, color, role) = match (&self.common.error, &self.common.hint) {
            (Some(error), _) => (error, theme.palette.error, Role::Alert),
            (None, Some(hint)) => (hint, theme.palette.text_secondary, Role::Label),
            (None, None) => return,
        };
        let width = ui.available_width();
        let shown = crate::core::text::wrapped(
            ui,
            theme.rich(text, TextStyle::of(Type::Caption), color),
            width,
        );
        let (rect, response) = ui.allocate_exact_size(shown.size(), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(role, true, text));
        ui.painter()
            .galley(pos2(rect.left(), rect.top()), shown, color);
    }
}

/// A slot on its own line, as tall as its content.
fn line_slot(ui: &mut Ui, slot: Slot<'_>, metrics: FieldMetrics) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::left_to_right(Align::Min), |ui| {
        outer_slot(ui, slot, metrics);
    });
}

/// The label shapes painted after the state is known.
struct Label {
    text: Option<(
        egui::layers::ShapeIdx,
        egui::Pos2,
        std::sync::Arc<egui::Galley>,
    )>,
    /// The box background, reserved under the control.
    background: egui::layers::ShapeIdx,
}

impl Label {
    fn reserve(painter: &Painter) -> egui::layers::ShapeIdx {
        painter.add(Shape::Noop)
    }
}

#[cfg(test)]
mod tests;
