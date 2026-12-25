//! `AsyncSwitch` (`docs/components/switch.md`): a capsule on/off switch whose value changes only
//! after the backend confirms it.

use egui::{Color32, CursorIcon, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

use crate::core::action::{Action, Completer};
use crate::core::border::{Bounds, Outline, paint_border, paint_focus_ring};
use crate::core::icon::{Icon, icons, paint_icon};
use crate::core::motion::durations;
use crate::core::palette::{Palette, tint};
use crate::core::spinner::paint_pending_indicator;
use crate::core::state::{ControlState, Look};
use crate::core::theme::Theme;
use crate::core::toggle::{Toggled, drive_toggle};
use crate::core::units::{BORDER, Metric, dim, du, secs};

/// The change of `docs/changes/switch/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1300-pending-hand-off";

/// Metric props in DU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct SwitchMetrics {
    pub width: Metric,
    pub height: Metric,
    pub thumb_size: Metric,
    pub thumb_inset: Metric,
    pub icon_size: Metric,
    pub spinner_size: Metric,
}

pub struct Switch<'a> {
    checked: &'a mut bool,
    label: Option<&'a str>,
    state: Option<ControlState>,
    enabled: bool,
    action: Option<Action<'a, bool>>,
    metrics: SwitchMetrics,
}

/// Where the thumb rests: `0` off, `1` on, `0.5` in the center while pending.
pub fn thumb_target(checked: bool, pending: bool) -> f32 {
    match (pending, checked) {
        (true, _) => 0.5,
        (false, true) => 1.0,
        (false, false) => 0.0,
    }
}

impl<'a> Switch<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            label: None,
            state: None,
            enabled: true,
            action: None,
            metrics: SwitchMetrics::default(),
        }
    }

    /// The accessible name.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The async action, called with the requested value. Without it a click flips at once.
    pub fn on_toggle(mut self, action: impl FnOnce(bool, Completer) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn metrics(mut self, metrics: SwitchMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let m = self.metrics;
        let size = vec2(du(m.width.or(13.0)), du(m.height.or(dim::ROW_COMPACT)));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let Toggled { look, .. } = drive_toggle(
            &response,
            self.checked,
            self.enabled,
            self.state,
            self.action.take(),
        );
        let checked = *self.checked;
        let name = theme.text(self.label, "switch.label");
        response.widget_info(|| WidgetInfo::selected(Role::Switch, self.enabled, checked, &name));
        let travel = ui.ctx().animate_value_with_time(
            response.id.with("thumb"),
            thumb_target(checked, look.is_pending()),
            secs(durations::SEGMENT_SLIDE_MS),
        );
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, checked, travel, &look, &theme);
            if response.has_focus() {
                paint_focus_ring(ui.painter(), rect, &theme.palette);
            }
        }
        if self.enabled && !look.is_pending() {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect, checked: bool, travel: f32, look: &Look, theme: &Theme) {
        let m = self.metrics;
        let palette = &theme.palette;
        let painter = ui.painter();
        let handoff = look.handoff();
        let radius = rect.height() / 2.0;
        let (track, thumb) = colors(self.enabled, checked, look.is_pending(), palette);
        painter.rect_filled(rect, radius, track);
        let side = du(m.thumb_size.or(dim::ROW_DENSE));
        let inset = du(m.thumb_inset.or(dim::PAD_TIGHT));
        let span = rect.width() - 2.0 * inset - side;
        let center = pos2(
            rect.left() + inset + side / 2.0 + span * travel,
            rect.center().y,
        );
        let shown = if look.is_pending() { handoff } else { 1.0 };
        painter.circle(
            center,
            side / 2.0,
            tint(thumb, shown),
            Stroke::new(BORDER, tint(palette.border_strong, shown)),
        );
        if look.is_pending() {
            paint_pending_indicator(
                ui,
                painter,
                center,
                du(m.spinner_size.or(3.5)),
                palette.pending,
                1.0 - handoff,
            );
        }
        let icon = if checked {
            theme.icon(None, "switch.checked", Icon::system(&icons::CHECK))
        } else {
            theme.icon(None, "switch.unchecked", Icon::system(&icons::CLOSE))
        };
        let icon_color = if self.enabled {
            track
        } else {
            palette.disabled_surface
        };
        paint_icon(
            ui,
            icon,
            center,
            du(m.icon_size.or(3.0)),
            tint(icon_color, shown),
        );
        let outline = if self.enabled {
            Outline {
                width: du(dim::SPINNER_STROKE),
                ..Outline::of(look.state(), palette)
            }
        } else {
            Outline::of(ControlState::Disabled, palette)
        };
        paint_border(
            painter,
            Bounds::Capsule(rect),
            outline,
            look,
            handoff,
            palette,
        );
    }
}

/// The track and thumb colors; a running request clears the track to the plain surface.
fn colors(enabled: bool, checked: bool, pending: bool, palette: &Palette) -> (Color32, Color32) {
    let (track, thumb) = match (enabled, checked) {
        (false, _) => (palette.disabled_surface, palette.text_disabled),
        (true, true) => (palette.switch_checked_track, palette.switch_checked_thumb),
        (true, false) => (
            palette.switch_unchecked_track,
            palette.switch_unchecked_thumb,
        ),
    };
    (if pending { palette.surface_alt } else { track }, thumb)
}

#[cfg(test)]
mod tests;
