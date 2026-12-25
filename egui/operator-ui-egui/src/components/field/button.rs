//! [`FieldButton`]: the square icon button an input puts in its box, such as the password reveal
//! toggle, the number steppers or a picker arrow.

use egui::{Response, Role, Sense, Ui, WidgetInfo, vec2};

use crate::core::icon::{Icon, paint_icon};
use crate::core::palette::mix;
use crate::core::press::{hover_amount, paint_ripple};
use crate::core::surface::Surface;
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

/// A full-height square button inside a field box: `text_secondary`, `accent` under the pointer
/// or while selected, `text_disabled` when off; a press ripples.
pub struct FieldButton<'a> {
    icon: Icon,
    label: &'a str,
    enabled: bool,
    selected: Option<bool>,
    side: f32,
    icon_size: f32,
}

impl<'a> FieldButton<'a> {
    /// A button showing `icon`, named `label`.
    pub fn new(icon: Icon, label: &'a str) -> Self {
        Self {
            icon,
            label,
            enabled: true,
            selected: None,
            side: du(dim::ROW_STANDARD),
            icon_size: du(dim::ICON_SMALL),
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A toggle button: reports its pressed state and stays `accent` while selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// The width in points, `row_standard` by default.
    pub fn side(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    /// The icon size in points, `icon_small` by default.
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    /// Shows the button at the full height of `ui`.
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let size = vec2(self.side, ui.available_height());
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let (enabled, label) = (self.enabled, self.label);
        match self.selected {
            Some(on) => {
                response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, label))
            }
            None => response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label)),
        }
        let palette = &theme.palette;
        let painter = ui.painter().clone();
        let surface = Surface {
            ui,
            painter: &painter,
            rect,
            response: &response,
            palette,
        };
        paint_ripple(surface, enabled);
        let color = if enabled {
            let lit = if self.selected == Some(true) {
                1.0
            } else {
                hover_amount(ui, &response)
            };
            mix(palette.text_secondary, palette.accent, lit)
        } else {
            palette.text_disabled
        };
        paint_icon(ui, self.icon, rect.center(), self.icon_size, color);
        response
    }
}
