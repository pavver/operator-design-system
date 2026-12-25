//! The text input of a value field: a frameless single-line edit with the unit after it.

use egui::{
    Color32, FontId, Frame, Id, Margin, Response, Role, Sense, TextEdit, Ui, WidgetInfo, accesskit,
    vec2,
};

use crate::core::text::galley;
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

/// The text input of one frame, with the unit after it.
pub(super) struct Input {
    pub id: Id,
    pub name: String,
    pub placeholder: String,
    pub font: FontId,
    pub suffix: Option<String>,
    pub invalid: bool,
    pub pending: bool,
    /// Free space kept after the unit before built-in buttons.
    pub keep: Option<f32>,
    pub unit_gap: f32,
}

impl Input {
    pub fn show(self, ui: &mut Ui, theme: &Theme, text: &mut String) -> Response {
        let enabled = ui.is_enabled();
        let palette = &theme.palette;
        let color = if enabled {
            palette.text_primary
        } else {
            palette.text_disabled
        };
        let unit = self.suffix.as_ref().map(|suffix| {
            let style = egui::RichText::new(suffix.clone()).font(self.font.clone());
            galley(ui, style.color(Color32::PLACEHOLDER))
        });
        let width = match &unit {
            None => f32::INFINITY,
            Some(unit) => {
                let shown = if text.is_empty() {
                    &self.placeholder
                } else {
                    &*text
                };
                let measured = galley(
                    ui,
                    egui::RichText::new(shown.clone()).font(self.font.clone()),
                );
                let room = ui.available_width() - self.unit_gap - unit.size().x;
                (measured.size().x + du(dim::GAP_MICRO))
                    .min(room - self.keep.unwrap_or(0.0))
                    .max(0.0)
            }
        };
        let edit = TextEdit::singleline(text)
            .id(self.id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .align(egui::Align2::LEFT_CENTER)
            .background_color(Color32::TRANSPARENT)
            .desired_width(width)
            .font(self.font.clone())
            .text_color(color)
            .interactive(!self.pending)
            .hint_text(egui::RichText::new(self.placeholder.clone()).color(palette.text_disabled));
        let response = ui.add(edit);
        let value = text.clone();
        response.widget_info(|| {
            let mut info =
                WidgetInfo::text_edit(enabled, value.clone(), value.clone(), &self.placeholder);
            info.label = Some(self.name.clone());
            info.role = Role::TextInput;
            info
        });
        if self.invalid {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_invalid(accesskit::Invalid::True);
            });
        }
        if let Some(unit) = unit {
            ui.add_space(self.unit_gap);
            let (rect, _) = ui.allocate_exact_size(unit.size(), Sense::hover());
            ui.painter().galley(rect.min, unit, palette.text_secondary);
            let rest = vec2(ui.available_width(), ui.available_height());
            let (_, fill) = ui.allocate_exact_size(rest, Sense::click());
            if fill.clicked() {
                response.request_focus();
            }
        }
        response
    }
}
