//! `SegmentedControl` (`docs/components/segmented-control.md`): mutually exclusive options with a
//! sliding indicator; the async variant confirms each selection and slides back on error.

use egui::{Response, Role, Sense, Ui, WidgetInfo, vec2};

mod paint;

use paint::{View, cell};

use crate::core::action::{Action, Completer, Outcome};
use crate::core::icon::Icon;
use crate::core::motion::durations;
use crate::core::state::{Activity, Look};
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du, secs};

/// The change of `docs/changes/segmented-control/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1300-pending-hand-off";

/// How long a success stays on the indicator before it fades.
const SUCCESS_HOLD: f32 = 0.5;
/// How long an error stays on the indicator before it fades.
const ERROR_HOLD: f32 = 0.6;

/// One option: a text, an icon, or both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentItem<'a> {
    pub text: Option<&'a str>,
    pub icon: Option<Icon>,
}

impl<'a> SegmentItem<'a> {
    pub const fn text(text: &'a str) -> Self {
        Self {
            text: Some(text),
            icon: None,
        }
    }

    pub const fn icon(icon: Icon) -> Self {
        Self {
            text: None,
            icon: Some(icon),
        }
    }

    pub const fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The accessible name: the text, or the icon's name for an icon-only segment.
    fn name(&self) -> &'a str {
        match (self.text, self.icon) {
            (Some(text), _) => text,
            (None, Some(icon)) => icon.name(),
            (None, None) => "",
        }
    }
}

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct SegmentedMetrics {
    pub height: Metric,
    pub padding: Metric,
    pub gap: Metric,
    pub icon_size: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
    /// Width in DU; unset fills the parent.
    pub width: Metric,
}

pub struct SegmentedControl<'a> {
    items: &'a [SegmentItem<'a>],
    selected: &'a mut usize,
    enabled: bool,
    label: Option<&'a str>,
    action: Option<Action<'a, usize>>,
    metrics: SegmentedMetrics,
}

/// The async state between frames: the request and the item it asked for.
#[derive(Clone, Debug, Default)]
struct Request {
    activity: Activity,
    target: Option<usize>,
    /// The item that flashes the result: the new one on success, the previous one on error.
    flashed: usize,
}

impl Request {
    /// Ends the request: a success commits the target, an error keeps the old selection; the
    /// segment that ends up selected flashes the result.
    fn settle(&mut self, success: bool, selected: &mut usize) {
        if let (true, Some(target)) = (success, self.target) {
            *selected = target;
        }
        self.flashed = *selected;
        self.target = None;
    }
}

/// The look of a request, held `500 ms` after a success and `600 ms` after an error.
fn request_look(activity: &Activity, now: f64) -> Look {
    let look = activity.look(now, ERROR_HOLD);
    if look.result == Some(Outcome::Success) {
        activity.look(now, SUCCESS_HOLD)
    } else {
        look
    }
}

impl<'a> SegmentedControl<'a> {
    pub fn new(items: &'a [SegmentItem<'a>], selected: &'a mut usize) -> Self {
        Self {
            items,
            selected,
            enabled: true,
            label: None,
            action: None,
            metrics: SegmentedMetrics::default(),
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Enables the async variant: the selection commits only after success.
    pub fn on_select(mut self, action: impl FnOnce(usize, Completer) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn metrics(mut self, metrics: SegmentedMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let m = self.metrics;
        let width = if m.width.is_set() {
            du(m.width.or(0.0))
        } else {
            ui.available_width()
        };
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, du(m.height.or(9.0))), Sense::hover());
        let label = theme.text(self.label, "segmented-control.label");
        response.widget_info(|| WidgetInfo::labeled(Role::TabList, self.enabled, &label));
        let id = response.id;
        let ctx = ui.ctx().clone();
        let now = ctx.input(|input| input.time);
        let mut request: Request = ctx
            .data(|data| data.get_temp(id.with("request")))
            .unwrap_or_default();
        let count = self.items.len().max(1);
        let track = rect.shrink(du(m.padding.or(dim::GAP_MICRO)));
        let asynchronous = self.action.is_some();
        let pending = request.activity.is_pending();
        let (responses, clicked) = self.segments(ui, id, track, pending);
        if let Some(index) = clicked {
            match self.action.take() {
                Some(action) => {
                    request.target = Some(index);
                    action(index, request.activity.start(&ctx, now));
                }
                None => *self.selected = index,
            }
        }
        if let Some(result) = request.activity.poll(now) {
            request.settle(result.is_success(), self.selected);
        }
        let look = request_look(&request.activity, now);
        let shown = request.target.unwrap_or(*self.selected).min(count - 1);
        let position = ctx.animate_value_with_time(
            id.with("indicator"),
            shown as f32,
            secs(durations::SEGMENT_SLIDE_MS),
        );
        let flashed = request.flashed;
        ctx.data_mut(|data| data.insert_temp(id.with("request"), request));
        if ui.is_rect_visible(rect) {
            let view = View {
                id,
                rect,
                track,
                count,
                position,
                shown,
                flashed,
                asynchronous,
                look,
            };
            self.paint(ui, &view, &responses, &theme);
        }
        response
    }

    /// One clickable cell per item with its tab node; returns them and the item clicked to
    /// change the selection, if any.
    fn segments(
        &self,
        ui: &Ui,
        id: egui::Id,
        track: egui::Rect,
        pending: bool,
    ) -> (Vec<Response>, Option<usize>) {
        let count = self.items.len().max(1);
        let mut clicked = None;
        let responses = (0..self.items.len())
            .map(|index| {
                let response =
                    ui.interact(cell(track, count, index), id.with(index), Sense::click());
                let chosen = index == *self.selected;
                let name = self.items[index].name();
                response.widget_info(|| WidgetInfo::labeled(Role::Tab, self.enabled, name));
                // A tab reports `selected`, not the `toggled` egui gives selected widgets.
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_selected(chosen));
                if response.clicked() && self.enabled && !pending && !chosen {
                    clicked = Some(index);
                }
                response
            })
            .collect();
        (responses, clicked)
    }
}

#[cfg(test)]
mod tests;
