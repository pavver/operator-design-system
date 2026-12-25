//! `Dialog` (`docs/components/dialog.md`): the modal shell for a focused task, with an optional
//! confirm action that runs inside the dialog.

mod parts;

use std::hash::Hash;

use egui::emath::TSTransform;
use egui::{Context, Frame, Id, IdSalt, Modal, Rect, Sense, Ui, pos2, vec2};

use crate::core::action::{Action, Completer, Outcome};
use crate::core::motion::{Preset, durations, standard};
use crate::core::palette::tint;
use crate::core::state::{Activity, Look};
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du, secs};

/// The change of `docs/changes/dialog/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1100-primary-confirm";

/// How long a result stays on the dialog: a success then closes, an error fades.
const RESULT_HOLD: f32 = 0.5;
/// Confirm and Cancel unlock this long after an error starts fading.
const UNLOCK_AFTER: f32 = 0.3;

/// Metric props in DU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct DialogMetrics {
    pub padding: Metric,
    pub header_padding: Metric,
    pub gap: Metric,
    pub min_width: Metric,
    pub max_width: Metric,
    pub close_size: Metric,
}

pub struct Dialog<'a> {
    id_salt: IdSalt,
    title: &'a str,
    dismissible: bool,
    destructive: bool,
    alert: bool,
    confirm_text: Option<&'a str>,
    cancel_text: Option<&'a str>,
    action: Option<Action<'a, ()>>,
    metrics: DialogMetrics,
}

/// The dialog between frames: its request and its own entry and exit clock.
#[derive(Clone, Debug, Default)]
struct Memory {
    activity: Activity,
    opened: Option<f64>,
    closing: Option<f64>,
}

impl Memory {
    /// Starts the entrance when `open` turns on and the exit when it turns off.
    fn follow(self, open: bool, now: f64) -> Self {
        match (open, self.opened, self.closing) {
            (true, None, _) | (true, Some(_), Some(_)) => Self {
                opened: Some(now),
                ..Self::default()
            },
            (false, Some(_), None) => Self {
                closing: Some(now),
                ..self
            },
            _ => self,
        }
    }

    /// How far the dialog is shown, `0..=1`; `None` while closed or once the exit has ended.
    fn progress(&self, now: f64) -> Option<f32> {
        let enter = secs(durations::DIALOG_ENTER_MS);
        let eased = |since: f64| standard(((now - since) as f32 / enter).min(1.0));
        let shown = eased(self.opened?);
        let gone = self.closing.map_or(0.0, eased);
        (gone < 1.0).then_some(shown * (1.0 - gone))
    }
}

/// The width of the clamp model: `clamp(min, 90% of the viewport, max)`, never wider than it.
pub fn dialog_width(viewport: f32, min: f32, max: f32) -> f32 {
    (viewport * 0.9).clamp(min, max).min(viewport)
}

/// Whether Confirm and Cancel are locked: while pending, during a success, and during an error
/// until `300 ms` after its hold.
pub fn locked(look: &Look) -> bool {
    look.is_pending()
        || look.result == Some(Outcome::Success)
        || (look.result == Some(Outcome::Error) && look.result_age < RESULT_HOLD + UNLOCK_AFTER)
}

impl<'a> Dialog<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug, title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            dismissible: true,
            destructive: false,
            alert: false,
            confirm_text: None,
            cancel_text: None,
            action: None,
            metrics: DialogMetrics::default(),
        }
    }

    /// Escape, a scrim click and the close button close a dismissible dialog.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// The confirm button is `Danger` instead of `Primary`.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// The `alertdialog` role.
    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    pub fn confirm_text(mut self, text: &'a str) -> Self {
        self.confirm_text = Some(text);
        self
    }

    pub fn cancel_text(mut self, text: &'a str) -> Self {
        self.cancel_text = Some(text);
        self
    }

    /// Adds Cancel and a confirm button; confirm runs the action inside the dialog.
    pub fn on_confirm(mut self, action: impl FnOnce((), Completer) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn metrics(mut self, metrics: DialogMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Draws the dialog while `open` is set or its exit plays. Clears `open` when the dialog
    /// closes itself.
    pub fn show(
        mut self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui),
        actions: impl FnOnce(&mut Ui),
    ) {
        let id = Id::unique(("operator-dialog", self.id_salt));
        let now = ctx.input(|input| input.time);
        let mut memory = ctx
            .data(|data| data.get_temp::<Memory>(id))
            .unwrap_or_default()
            .follow(*open, now);
        let Some(progress) = memory.progress(now) else {
            ctx.data_mut(|data| data.remove::<Memory>(id));
            return;
        };
        let theme = Theme::get(ctx);
        // The result itself belongs to the action's owner; the dialog shows only its outcome.
        memory.activity.poll(now);
        let look = memory.activity.look(now, RESULT_HOLD);
        if look.result == Some(Outcome::Success) && look.result_age >= RESULT_HOLD {
            // A success closes at once, without the exit fade.
            *open = false;
            ctx.data_mut(|data| data.remove::<Memory>(id));
            return;
        }
        let frame = Preset::FadeScale.under(theme.motion).frame(progress);
        let screen = ctx.content_rect();
        let m = self.metrics;
        let width = dialog_width(
            screen.width(),
            du(m.min_width.or(75.0)),
            du(m.max_width.or(140.0)),
        );
        let scrim = tint(theme.palette.overlay_scrim, frame.opacity);
        let mut asked = parts::Asked::None;
        let action = self.action.take();
        let has_confirm = action.is_some();
        let modal = Modal::new(id.with("modal"))
            .frame(Frame::NONE)
            .backdrop_color(scrim)
            .show(ctx, |ui| {
                ui.set_opacity(frame.opacity);
                let role = [egui::Role::Dialog, egui::Role::AlertDialog][usize::from(self.alert)];
                let (rect, response) = ui.allocate_exact_size(vec2(width, 0.0), Sense::hover());
                response.widget_info(|| egui::WidgetInfo::labeled(role, true, self.title));
                let background = ui.painter().add(egui::Shape::Noop);
                asked = parts::header(ui, &self, width, has_confirm, &theme);
                let used = ui.min_rect().bottom() - rect.top();
                let actions_height = du(dim::ROW_STANDARD) + 2.0 * du(dim::PAD_CARD);
                let limit = (screen.height() - du(8.0) - used - actions_height).max(du(20.0));
                parts::body(ui, id.with("body"), vec2(width, limit), &m, body);
                let footer = parts::Footer {
                    action,
                    activity: &mut memory.activity,
                    look: &look,
                };
                let footer = parts::actions(ui, &self, width, footer, actions, &theme);
                asked = asked.or(footer);
                let whole =
                    Rect::from_min_max(rect.min, pos2(rect.left() + width, ui.min_rect().bottom()));
                parts::panel(ui.painter(), background, whole, &look, &theme.palette);
                whole
            });
        let whole = modal.inner;
        let center = whole.center().to_vec2();
        ctx.set_transform_layer(
            modal.response.layer_id,
            TSTransform::from_translation(center)
                * TSTransform::from_scaling(frame.scale)
                * TSTransform::from_translation(-center),
        );
        let dismiss = self.dismissible && !locked(&look) && modal.should_close();
        if matches!(asked, parts::Asked::Close) || dismiss {
            *open = false;
            memory.closing = Some(now);
        }
        ctx.data_mut(|data| data.insert_temp(id, memory));
        if progress < 1.0 || look.moves() {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests;
