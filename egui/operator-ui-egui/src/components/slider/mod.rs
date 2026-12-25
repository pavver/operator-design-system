//! `Slider` (`docs/components/slider.md`): a track and a thumb with optional steps, a value
//! tooltip and an async commit after release.

mod drive;
mod model;
mod paint;

use egui::{CursorIcon, Rect, Response, Sense, Ui, WidgetInfo, vec2};

use crate::core::action::{Action, Completer, Outcome};
use crate::core::icon::Icon;
use crate::core::state::{Activity, ControlState, Look, StateVisual, result_hold};
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du};
use model::{Glide, Scale};
use paint::Painted;

/// The change of `docs/changes/slider/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1300-pending-hand-off";

/// Metric props in DU, `font_size` and `line_height` in TU; unset keeps the design value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SliderMetrics {
    pub height: Metric,
    pub rail_inset: Metric,
    pub track_height: Metric,
    pub thumb_size: Metric,
    pub tick_size: Metric,
    pub dot_size: Metric,
    pub icon_size: Metric,
    pub spinner_size: Metric,
    pub tooltip_offset: Metric,
    pub tooltip_padding_x: Metric,
    pub tooltip_padding_y: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
    pub focus_width: Metric,
    pub focus_offset: Metric,
    pub spinner_stroke: Metric,
    pub width: Metric,
}

/// Paints the idle content of the thumb into its rectangle, in the content colour.
pub type ThumbSlot<'a> = Box<dyn FnOnce(&Ui, Rect, egui::Color32) + 'a>;

/// The texts and icons of the states; unset resolves through the theme.
#[derive(Clone, Debug, Default)]
struct Strings {
    label: Option<String>,
    loading: Option<String>,
    success: Option<String>,
    error: Option<String>,
    success_icon: Option<Icon>,
    error_icon: Option<Icon>,
}

pub struct Slider<'a> {
    value: &'a mut f32,
    scale: Scale,
    state: Option<ControlState>,
    enabled: bool,
    on_commit: Option<Action<'a, f32>>,
    on_change_finished: Option<Box<dyn FnOnce(f32) + 'a>>,
    thumb: Option<ThumbSlot<'a>>,
    strings: Strings,
    metrics: SliderMetrics,
}

/// What a slider keeps between frames.
#[derive(Clone, Debug)]
struct Memory {
    committed: f32,
    /// The value at the end of the frame before, to notice changes from outside.
    last: f32,
    dragging: bool,
    activity: Activity,
    requested: Option<f32>,
    glide: Glide,
    tooltip_until: f64,
}

impl Memory {
    fn new(value: f32) -> Self {
        Self {
            committed: value,
            last: value,
            dragging: false,
            activity: Activity::default(),
            requested: None,
            glide: Glide::rest(value),
            tooltip_until: f64::NEG_INFINITY,
        }
    }
}

impl<'a> Slider<'a> {
    /// A slider over `0` to `1`.
    pub fn new(value: &'a mut f32) -> Self {
        Self {
            value,
            scale: Scale {
                min: 0.0,
                max: 1.0,
                step: 0.0,
            },
            state: None,
            enabled: true,
            on_commit: None,
            on_change_finished: None,
            thumb: None,
            strings: Strings::default(),
            metrics: SliderMetrics::default(),
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.scale.min = min;
        self.scale.max = max;
        self
    }

    /// The step size; `0` is continuous.
    pub fn step(mut self, step: f32) -> Self {
        self.scale.step = step;
        self
    }

    /// An external state; it replaces the slider's own.
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The async commit after a release or a key step; an error rolls the value back.
    pub fn on_commit(mut self, action: impl FnOnce(f32, Completer) + 'a) -> Self {
        self.on_commit = Some(Box::new(action));
        self
    }

    /// Called on every commit attempt.
    pub fn on_change_finished(mut self, finished: impl FnOnce(f32) + 'a) -> Self {
        self.on_change_finished = Some(Box::new(finished));
        self
    }

    /// Replaces the idle dot of the thumb; status feedback keeps priority.
    pub fn thumb(mut self, paint: impl FnOnce(&Ui, Rect, egui::Color32) + 'a) -> Self {
        self.thumb = Some(Box::new(paint));
        self
    }

    /// The accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.strings.label = Some(label.into());
        self
    }

    pub fn loading_label(mut self, text: impl Into<String>) -> Self {
        self.strings.loading = Some(text.into());
        self
    }

    pub fn success_label(mut self, text: impl Into<String>) -> Self {
        self.strings.success = Some(text.into());
        self
    }

    pub fn error_label(mut self, text: impl Into<String>) -> Self {
        self.strings.error = Some(text.into());
        self
    }

    pub fn success_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.strings.success_icon = Some(icon.into());
        self
    }

    pub fn error_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.strings.error_icon = Some(icon.into());
        self
    }

    pub fn metrics(mut self, metrics: SliderMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let m = self.metrics;
        let (rect, response) = ui.allocate_exact_size(self.size(ui), Sense::click_and_drag());
        let rail = rect.shrink2(vec2(du(m.rail_inset.or(3.0)), 0.0));
        let ctx = ui.ctx().clone();
        let now = ctx.input(|input| input.time);
        let id = response.id;
        let mut memory: Memory = ctx
            .data(|data| data.get_temp(id))
            .unwrap_or_else(|| Memory::new(*self.value));
        self.collect(&mut memory, now);
        let external = self.external();
        let interactive = self.input(&ctx, &response, rail, &mut memory, now);
        let look = match external {
            Some(state) => StateVisual::track(&ctx, id, state, now),
            None => memory.activity.look(now, result_hold()),
        };
        self.describe(&response, &theme, &look, external);
        let tooltip = memory.dragging || now < memory.tooltip_until;
        if ui.is_rect_visible(rect) {
            let painted = Painted {
                theme: &theme,
                metrics: m,
                scale: self.scale,
                rail,
                look: &look,
                disabled: external == Some(ControlState::Disabled),
                hovered: response.hovered() || memory.dragging,
                focused: response.has_focus(),
                icons: self.result_icons(&theme),
            };
            let shown = memory.glide.at(now);
            painted.paint(ui, shown, self.thumb.take(), tooltip.then_some(id));
        }
        if look.moves() || memory.glide.moves(now) || tooltip {
            ctx.request_repaint();
        }
        memory.last = *self.value;
        ctx.data_mut(|data| data.insert_temp(id, memory));
        cursor(response, interactive)
    }

    /// The external state; disabled wins.
    fn external(&self) -> Option<ControlState> {
        if self.enabled {
            self.state
        } else {
            Some(ControlState::Disabled)
        }
    }

    /// The width from the metric or the parent, and the height of the control.
    fn size(&self, ui: &Ui) -> egui::Vec2 {
        let m = self.metrics;
        let width = if m.width.is_set() {
            du(m.width.or(0.0))
        } else {
            ui.available_width()
        };
        vec2(width, du(m.height.or(dim::ROW_COMPACT)))
    }

    /// The accessible slider: name, value and range, or the state while it shows one.
    fn describe(
        &self,
        response: &Response,
        theme: &Theme,
        look: &Look,
        external: Option<ControlState>,
    ) {
        let s = &self.strings;
        let name = match (look.is_pending(), look.state()) {
            (true, _) => theme.text(s.loading.as_deref(), "slider.loading"),
            (_, ControlState::Success) => theme.text(s.success.as_deref(), "slider.success"),
            (_, ControlState::Error) => theme.text(s.error.as_deref(), "slider.error"),
            _ => theme.text(s.label.as_deref(), "slider.label"),
        };
        let enabled = external != Some(ControlState::Disabled);
        let value = f64::from(*self.value);
        response.widget_info(|| WidgetInfo::slider(enabled, value, &name));
        let (min, max) = (f64::from(self.scale.min), f64::from(self.scale.max));
        response.ctx.accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(min);
            node.set_max_numeric_value(max);
        });
    }

    fn result_icons(&self, theme: &Theme) -> (Icon, Icon) {
        let s = &self.strings;
        (
            theme.result_icon("slider", Outcome::Success, s.success_icon),
            theme.result_icon("slider", Outcome::Error, s.error_icon),
        )
    }
}

/// The pointing hand over a slider that takes input.
fn cursor(response: Response, interactive: bool) -> Response {
    if interactive {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

#[cfg(test)]
mod tests;
