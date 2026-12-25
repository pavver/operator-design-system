//! The text input inside a text field: a frameless single-line edit, masked for passwords.

use egui::{
    Color32, FontId, Frame, Id, Margin, Response, RichText, Role, TextEdit, Ui, WidgetInfo,
};

use crate::core::theme::Theme;

/// The input of one frame, with its texts resolved.
pub(super) struct Input {
    pub id: Id,
    pub name: String,
    pub placeholder: String,
    pub font: FontId,
    /// Whether the text shows as dots.
    pub masked: bool,
}

impl Input {
    /// Shows the input over `value`; `keep_focus` says whether a held button must keep it focused.
    pub fn show(
        self,
        ui: &mut Ui,
        theme: &Theme,
        value: &mut String,
        keep_focus: impl FnOnce() -> bool,
    ) -> Response {
        let enabled = ui.is_enabled();
        let color = if enabled {
            theme.palette.text_primary
        } else {
            theme.palette.text_disabled
        };
        let hint = RichText::new(self.placeholder.clone()).color(theme.palette.text_disabled);
        let edit = TextEdit::singleline(value)
            .id(self.id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .align(egui::Align2::LEFT_CENTER)
            .background_color(Color32::TRANSPARENT)
            .desired_width(f32::INFINITY)
            .font(self.font)
            .text_color(color)
            .password(self.masked)
            .hint_text(hint);
        let response = ui.add(edit);
        // A masked value is never reported to accessibility.
        let text = if self.masked {
            String::new()
        } else {
            value.clone()
        };
        response.widget_info(|| {
            let mut info =
                WidgetInfo::text_edit(enabled, text.clone(), text.clone(), &self.placeholder);
            info.label = Some(self.name.clone());
            if self.masked {
                info.role = Role::PasswordInput;
            }
            info
        });
        if keep_focus() {
            response.request_focus();
        }
        response
    }
}
