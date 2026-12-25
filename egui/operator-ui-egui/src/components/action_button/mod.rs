//! `ActionButton` (`docs/components/action-button.md`): a rectangular button that runs an async
//! action and shows its outcome.

use std::sync::Arc;

use egui::{Align, Color32, Galley, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::core::action::Outcome;
use crate::core::border::paint_focus_ring;
use crate::core::button::{
    Body, ButtonCommon, ButtonProps, Driven, accessible_name, drive, flash_icon, hover_cursor,
    paint_body, paint_button_border,
};
use crate::core::group::GroupScope;
use crate::core::icon::{Icon, paint_icon};
use crate::core::palette::tint;
use crate::core::spinner::paint_pending_indicator;
use crate::core::state::Look;
use crate::core::surface::Surface;
use crate::core::text::{galley, paint_aligned};
use crate::core::theme::Theme;
use crate::core::typography::{MEDIUM, TextStyle, Type};
use crate::core::units::{Metric, dim, du};

pub use crate::core::button::ButtonVariant;

/// The change of `docs/changes/action-button/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-2100-solid-results";

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonMetrics {
    pub height: Metric,
    pub padding_x: Metric,
    pub gap: Metric,
    pub icon_size: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
}

/// What replaces the label while pending, from the hand-off on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PendingContent<'a> {
    Text(&'a str),
    Icon(Icon),
}

pub struct ActionButton<'a> {
    text: &'a str,
    icon: Option<Icon>,
    common: ButtonCommon<'a>,
    show_pending_border: bool,
    pending_content: Option<PendingContent<'a>>,
    metrics: ButtonMetrics,
    success_icon: Option<Icon>,
    error_icon: Option<Icon>,
    width_range: Option<(f32, f32)>,
}

impl<'a> ButtonProps<'a> for ActionButton<'a> {
    fn common(&mut self) -> &mut ButtonCommon<'a> {
        &mut self.common
    }
}

impl<'a> ActionButton<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            icon: None,
            common: ButtonCommon::new(),
            show_pending_border: true,
            pending_content: None,
            metrics: ButtonMetrics::default(),
            success_icon: None,
            error_icon: None,
            width_range: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// With `false` the spinner stays in the center until the result.
    pub fn show_pending_border(mut self, show: bool) -> Self {
        self.show_pending_border = show;
        self
    }

    pub fn pending_content(mut self, content: PendingContent<'a>) -> Self {
        self.pending_content = Some(content);
        self
    }

    pub fn metrics(mut self, metrics: ButtonMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn result_icons(mut self, success: Icon, error: Icon) -> Self {
        self.success_icon = Some(success);
        self.error_icon = Some(error);
        self
    }

    /// Keeps the width between `min` and `max` points, as the save button of a text field does.
    #[cfg(feature = "text-field")]
    pub(crate) fn width_range(mut self, min: f32, max: f32) -> Self {
        self.width_range = Some((min, max.max(min)));
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let layout = self.layout(ui, &theme);
        let (rect, response) = ui.allocate_exact_size(layout.size, Sense::click());
        let keep = self.common.keep_flash_icon_on_success;
        let variant = self.common.variant;
        let link = self.common.href.is_some();
        let Driven {
            look,
            enabled,
            held,
        } = drive(
            ui,
            &response,
            std::mem::replace(&mut self.common, ButtonCommon::new()),
        );
        let idle = theme.text(Some(self.text), "action-button.text");
        let name = accessible_name(&theme, "action-button", &look, idle);
        response.widget_info(|| {
            WidgetInfo::labeled(if link { Role::Link } else { Role::Button }, enabled, &name)
        });
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let painter = ui.painter().clone();
        let surface = Surface {
            ui,
            painter: &painter,
            rect,
            response: &response,
            palette: &theme.palette,
        };
        let body = paint_body(
            surface,
            variant,
            &look,
            held,
            theme.palette.text_primary,
            enabled,
        );
        let handoff = if self.show_pending_border {
            look.handoff()
        } else {
            0.0
        };
        if let Some(outcome) = flash_icon(&look, keep) {
            let custom = match outcome {
                Outcome::Success => self.success_icon,
                Outcome::Error => self.error_icon,
            };
            let icon = theme.result_icon("action-button", outcome, custom);
            paint_icon(ui, icon, rect.center(), layout.icon_size, body.content);
        } else {
            self.paint_content(surface, &layout, &look, &body, handoff);
        }
        paint_button_border(surface, variant, &body, &look, handoff);
        if response.has_focus() {
            paint_focus_ring(&painter, rect, &theme.palette);
        }
        hover_cursor(response, enabled, &look)
    }

    /// Measures the label and the pending content; the size follows the group, if any.
    fn layout(&self, ui: &Ui, theme: &Arc<Theme>) -> Layout {
        let m = self.metrics;
        let style = TextStyle::of(Type::Body)
            .weight(MEDIUM)
            .metrics(m.font_size, m.line_height);
        let label = galley(ui, theme.rich(self.text, style, Color32::PLACEHOLDER));
        let icon_size = du(m.icon_size.or(dim::ICON_SMALL));
        let icon_width = self
            .icon
            .map_or(0.0, |_| icon_size + du(m.gap.or(dim::GUTTER)));
        let pending_width = match self.pending_content {
            Some(PendingContent::Text(text)) => {
                galley(ui, theme.rich(text, style, Color32::PLACEHOLDER))
                    .size()
                    .x
            }
            Some(PendingContent::Icon(_)) => icon_size,
            None => 0.0,
        };
        // The ghost label keeps the width of the wider of the label and the pending content.
        let content = (icon_width + label.size().x).max(pending_width);
        let scope = GroupScope::current(ui.ctx());
        let width = scope
            .and_then(|scope| scope.width)
            .unwrap_or((content + 2.0 * du(m.padding_x.or(dim::MARGIN_SCREEN))).ceil());
        let width = self
            .width_range
            .map_or(width, |(min, max)| width.clamp(min, max));
        let height = scope
            .and_then(|scope| scope.height)
            .unwrap_or(du(m.height.or(dim::ROW_STANDARD)))
            .max(label.size().y);
        Layout {
            theme: Arc::clone(theme),
            style,
            label,
            icon_size,
            icon_width,
            size: vec2(width, height),
        }
    }

    /// The label with its icon, or the pending content with the spinner handing off to it.
    fn paint_content(
        &self,
        surface: Surface<'_>,
        layout: &Layout,
        look: &Look,
        body: &Body,
        handoff: f32,
    ) {
        let Surface {
            ui, painter, rect, ..
        } = surface;
        if !look.is_pending() {
            self.paint_label(surface, layout, body.content);
            return;
        }
        paint_pending_indicator(
            ui,
            painter,
            rect.center(),
            layout.icon_size,
            body.loader,
            1.0 - handoff,
        );
        let color = tint(body.content, handoff);
        match self.pending_content {
            Some(PendingContent::Icon(icon)) => {
                paint_icon(ui, icon, rect.center(), layout.icon_size, color)
            }
            Some(PendingContent::Text(text)) => {
                let shown = galley(ui, layout.theme.rich(text, layout.style, color));
                paint_aligned(painter, rect, shown, Align::Center, color);
            }
            None => self.paint_label(surface, layout, color),
        }
    }

    /// The icon and the label, centered together.
    fn paint_label(&self, surface: Surface<'_>, layout: &Layout, color: Color32) {
        let Surface {
            ui, painter, rect, ..
        } = surface;
        let label = Arc::clone(&layout.label);
        let left = rect.center().x - (layout.icon_width + label.size().x) / 2.0;
        if let Some(icon) = self.icon {
            let center = pos2(left + layout.icon_size / 2.0, rect.center().y);
            paint_icon(ui, icon, center, layout.icon_size, color);
        }
        let text_rect = Rect::from_min_size(
            pos2(left + layout.icon_width, rect.top()),
            vec2(label.size().x, rect.height()),
        );
        paint_aligned(painter, text_rect, label, Align::Min, color);
    }
}

/// What the button measured for this frame.
struct Layout {
    theme: Arc<Theme>,
    style: TextStyle,
    label: Arc<Galley>,
    icon_size: f32,
    /// Width of the leading icon and its gap, `0` without an icon.
    icon_width: f32,
    size: Vec2,
}

#[cfg(test)]
mod tests;
