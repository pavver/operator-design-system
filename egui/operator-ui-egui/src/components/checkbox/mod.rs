//! `AsyncCheckbox` (`docs/components/checkbox.md`): a square checkbox with an optional label
//! whose value changes only after the backend confirms it.

use egui::{Align, Color32, CursorIcon, Rect, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::core::action::{Action, Completer};
use crate::core::border::{Outline, paint_border, paint_focus_ring, result_color};
use crate::core::icon::{Icon, icons, paint_icon};
use crate::core::palette::{Palette, mix, tint};
use crate::core::press::hover_amount;
use crate::core::spinner::paint_pending_indicator;
use crate::core::state::{ControlState, Look};
use crate::core::surface::Surface;
use crate::core::text::{galley, paint_aligned};
use crate::core::theme::Theme;
use crate::core::toggle::{Toggled, drive_toggle};
use crate::core::typography::{MEDIUM, TextStyle, Type};
use crate::core::units::{Metric, dim, du};

/// The change of `docs/changes/checkbox/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1300-pending-hand-off";

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct CheckboxMetrics {
    pub size: Metric,
    pub gap: Metric,
    pub padding_x: Metric,
    pub padding_y: Metric,
    pub icon_size: Metric,
    pub spinner_size: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
}

pub struct Checkbox<'a> {
    checked: &'a mut bool,
    text: Option<&'a str>,
    state: Option<ControlState>,
    enabled: bool,
    action: Option<Action<'a, bool>>,
    metrics: CheckboxMetrics,
    checked_icon: Option<Icon>,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            text: None,
            state: None,
            enabled: true,
            action: None,
            metrics: CheckboxMetrics::default(),
            checked_icon: None,
        }
    }

    /// The label next to the box; the whole row is clickable.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = Some(text);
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
    pub fn on_change(mut self, action: impl FnOnce(bool, Completer) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn metrics(mut self, metrics: CheckboxMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn checked_icon(mut self, icon: Icon) -> Self {
        self.checked_icon = Some(icon);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let palette = theme.palette;
        let m = self.metrics;
        let style = TextStyle::of(Type::Body)
            .weight(MEDIUM)
            .metrics(m.font_size, m.line_height);
        let label_color = if self.enabled {
            palette.text_primary
        } else {
            palette.text_disabled
        };
        let words = self
            .text
            .map(|text| galley(ui, theme.rich(text, style, label_color)));
        let side = du(m.size.or(5.0));
        let gap = du(m.gap.or(dim::GUTTER));
        let pad = vec2(
            du(m.padding_x.or(dim::PAD_TIGHT)),
            du(m.padding_y.or(dim::PAD_SMALL)),
        );
        let words_size = words
            .as_ref()
            .map_or(vec2(0.0, 0.0), |w| w.size() + vec2(gap, 0.0));
        let size = vec2(side + words_size.x, side.max(words_size.y)) + 2.0 * pad;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let Toggled { look, .. } = drive_toggle(
            &response,
            self.checked,
            self.enabled,
            self.state,
            self.action,
        );
        let checked = *self.checked;
        let name = theme.text(self.text, "checkbox.label");
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, self.enabled, checked, &name));
        if ui.is_rect_visible(rect) {
            let inner = rect.shrink2(pad);
            let boxed = Rect::from_min_size(
                pos2(inner.left(), inner.center().y - side / 2.0),
                vec2(side, side),
            );
            let icon = theme.icon(
                self.checked_icon,
                "checkbox.checked",
                Icon::system(&icons::CHECK),
            );
            let painter = ui.painter().clone();
            let surface = Surface {
                ui,
                painter: &painter,
                rect: boxed,
                response: &response,
                palette: &palette,
            };
            paint_box(surface, checked, &look, self.enabled, icon, &m);
            if let Some(words) = words {
                let text_rect =
                    Rect::from_min_max(pos2(boxed.right() + gap, inner.top()), inner.max);
                paint_aligned(ui.painter(), text_rect, words, Align::Min, label_color);
            }
            if response.has_focus() {
                paint_focus_ring(ui.painter(), rect, &palette);
            }
        }
        if self.enabled && !look.is_pending() {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
    }
}

/// The box: fill, check or spinner, and the state border.
fn paint_box(
    surface: Surface<'_>,
    checked: bool,
    look: &Look,
    enabled: bool,
    icon: Icon,
    m: &CheckboxMetrics,
) {
    let Surface {
        ui,
        painter,
        rect: boxed,
        response,
        palette,
    } = surface;
    let palette = *palette;
    let hover = if enabled && !look.moves() {
        hover_amount(ui, response)
    } else {
        0.0
    };
    let (fill, state) = box_fill(enabled, checked, hover, &palette);
    painter.rect_filled(boxed, 0.0, fill);
    paint_check(surface, checked, look, enabled, icon, m);
    let handoff = look.handoff();
    let state = match (look.moves(), checked && enabled && look.is_pending()) {
        (true, true) => ControlState::Selected,
        (true, false) => look.state(),
        (false, _) => state,
    };
    paint_border(
        painter,
        boxed,
        Outline::of(state, &palette),
        look,
        handoff,
        &palette,
    );
}

/// The check of a checked box, and the spinner that hands off to it while a request runs.
fn paint_check(
    surface: Surface<'_>,
    checked: bool,
    look: &Look,
    enabled: bool,
    icon: Icon,
    m: &CheckboxMetrics,
) {
    let Surface {
        ui,
        painter,
        rect,
        palette,
        ..
    } = surface;
    let mut alpha = 1.0;
    if look.is_pending() {
        let size = du(m.spinner_size.or(3.0));
        let handoff = look.handoff();
        paint_pending_indicator(
            ui,
            painter,
            rect.center(),
            size,
            palette.pending,
            1.0 - handoff,
        );
        alpha = handoff;
    }
    if checked {
        let color = tint(check_color(enabled, look, palette), alpha);
        paint_icon(
            ui,
            icon,
            rect.center(),
            du(m.icon_size.or(dim::ICON_XSMALL)),
            color,
        );
    }
}

/// The fill of the box and the state its border shows at rest.
fn box_fill(
    enabled: bool,
    checked: bool,
    hover: f32,
    palette: &Palette,
) -> (Color32, ControlState) {
    match (enabled, checked) {
        (false, _) => (palette.disabled_surface, ControlState::Disabled),
        (true, true) => (
            tint(palette.accent, 0.15 + 0.07 * hover),
            ControlState::Selected,
        ),
        (true, false) => {
            let state = if hover > 0.5 {
                ControlState::Pressed
            } else {
                ControlState::Idle
            };
            (mix(palette.surface, palette.hover, hover), state)
        }
    }
}

/// The color of the check: accent, tinted toward the result while one shows.
fn check_color(enabled: bool, look: &Look, palette: &Palette) -> Color32 {
    match (enabled, look.result) {
        (false, _) => palette.icon_disabled,
        (true, Some(outcome)) => mix(
            palette.accent,
            result_color(outcome, palette),
            look.result_alpha,
        ),
        (true, None) => palette.accent,
    }
}

#[cfg(test)]
mod tests;
