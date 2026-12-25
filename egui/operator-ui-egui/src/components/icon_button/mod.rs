//! `IconButton` (`docs/components/icon-button.md`): a square button with one icon; its label is
//! the accessible name and the tooltip.

use egui::{Response, Role, Sense, Ui, WidgetInfo, vec2};

use crate::components::tooltip::Tooltip;
use crate::core::border::paint_focus_ring;
use crate::core::button::{
    Body, ButtonCommon, ButtonProps, Driven, accessible_name, drive, flash_icon, hover_cursor,
    paint_body, paint_button_border, result_icon,
};
use crate::core::group::GroupScope;
use crate::core::icon::{Icon, paint_icon};
use crate::core::palette::tint;
use crate::core::spinner::paint_pending_indicator;
use crate::core::state::Look;
use crate::core::surface::Surface;
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du};

pub use crate::core::button::ButtonVariant;

/// The change of `docs/changes/icon-button/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-2100-solid-results";

/// Metric props in DU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct IconButtonMetrics {
    pub size: Metric,
    pub icon_size: Metric,
}

pub struct IconButton<'a> {
    icon: Icon,
    label: Option<&'a str>,
    common: ButtonCommon<'a>,
    pending_icon: Option<Icon>,
    metrics: IconButtonMetrics,
}

impl<'a> ButtonProps<'a> for IconButton<'a> {
    fn common(&mut self) -> &mut ButtonCommon<'a> {
        &mut self.common
    }
}

impl<'a> IconButton<'a> {
    pub fn new(icon: impl Into<Icon>, label: &'a str) -> Self {
        Self {
            icon: icon.into(),
            label: Some(label),
            common: ButtonCommon::new(),
            pending_icon: None,
            metrics: IconButtonMetrics::default(),
        }
    }

    /// Forces `Pending` from outside, for example while a parent loads data.
    pub fn loading(mut self, loading: bool) -> Self {
        self.common.loading = loading;
        self
    }

    /// Replaces the icon while pending, from the hand-off on.
    pub fn pending_content(mut self, icon: Icon) -> Self {
        self.pending_icon = Some(icon);
        self
    }

    pub fn metrics(mut self, metrics: IconButtonMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let label = theme.text(self.label, "icon-button.label");
        let scope = GroupScope::current(ui.ctx());
        let side = scope
            .and_then(|scope| scope.height)
            .unwrap_or(du(self.metrics.size.or(dim::ROW_COMPACT)));
        let width = scope.and_then(|scope| scope.width).unwrap_or(side);
        let (rect, response) = ui.allocate_exact_size(vec2(width, side), Sense::click());
        let selected = self.common.selected;
        let variant = self.common.variant;
        let link = self.common.href.is_some();
        let keep = self.common.keep_flash_icon_on_success;
        let Driven {
            look,
            enabled,
            held,
        } = drive(
            ui,
            &response,
            std::mem::replace(&mut self.common, ButtonCommon::new()),
        );
        let name = accessible_name(&theme, "icon-button", &look, label.clone());
        response.widget_info(|| {
            WidgetInfo::selected(
                if link { Role::Link } else { Role::Button },
                enabled,
                selected,
                &name,
            )
        });
        if ui.is_rect_visible(rect) {
            let painter = ui.painter().clone();
            let surface = Surface {
                ui,
                painter: &painter,
                rect,
                response: &response,
                palette: &theme.palette,
            };
            let base = if enabled {
                theme.palette.icon
            } else {
                theme.palette.icon_disabled
            };
            let mut body = paint_body(surface, variant, &look, held, base, enabled);
            if !enabled {
                body.content = theme.palette.icon_disabled;
            }
            let icon_size = du(self.metrics.icon_size.or(dim::ICON_SMALL));
            let handoff = look.handoff();
            if let Some(outcome) = flash_icon(&look, keep) {
                let icon = result_icon(&theme, "icon-button", outcome, None);
                paint_icon(ui, icon, rect.center(), icon_size, body.content);
            } else {
                self.paint_icon(surface, &look, &body, icon_size);
            }
            paint_button_border(surface, variant, &body, &look, handoff);
            if response.has_focus() {
                paint_focus_ring(&painter, rect, &theme.palette);
            }
        }
        Tooltip::new(&label).show(ui, &response);
        hover_cursor(response, enabled, &look)
    }

    /// The icon, or the spinner handing off to the pending icon.
    fn paint_icon(&self, surface: Surface<'_>, look: &Look, body: &Body, size: f32) {
        let Surface {
            ui, painter, rect, ..
        } = surface;
        if !look.is_pending() {
            paint_icon(ui, self.icon, rect.center(), size, body.content);
            return;
        }
        let handoff = look.handoff();
        paint_pending_indicator(ui, painter, rect.center(), size, body.loader, 1.0 - handoff);
        let icon = self.pending_icon.unwrap_or(self.icon);
        paint_icon(ui, icon, rect.center(), size, tint(body.content, handoff));
    }
}

#[cfg(test)]
mod tests;
