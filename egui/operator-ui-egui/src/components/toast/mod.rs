//! `Toast` (`docs/components/toast.md`): brief messages at an edge of the window that close by
//! themselves. The application owns a [`Toasts`] host and shows it once per frame.

mod paint;

use egui::{Align, Align2, Context, Id, Order, Pos2, Rect, pos2};

use crate::core::action::ActionResult;
use crate::core::icon::{Icon, icons};
use crate::core::motion::{Preset, durations, standard};
use crate::core::theme::Theme;
use crate::core::units::{dim, du, secs};

/// The change of `docs/changes/toast/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-02-1849-transition-subsystem";

/// At most this many toasts are on screen; the oldest goes first.
const LIMIT: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPosition {
    TopStart,
    TopCenter,
    TopEnd,
    BottomStart,
    #[default]
    BottomCenter,
    BottomEnd,
}

impl ToastPosition {
    /// Where the first toast sits inside `area`, and the direction the stack grows in:
    /// `1` down from the top, `-1` up from the bottom.
    fn anchor(self, area: Rect) -> (Pos2, f32) {
        let pivot = self.pivot();
        let point = pivot.pos_in_rect(&area);
        let down = if pivot.y() == Align::Min { 1.0 } else { -1.0 };
        (point, down)
    }

    const fn pivot(self) -> Align2 {
        match self {
            Self::TopStart => Align2::LEFT_TOP,
            Self::TopCenter => Align2::CENTER_TOP,
            Self::TopEnd => Align2::RIGHT_TOP,
            Self::BottomStart => Align2::LEFT_BOTTOM,
            Self::BottomCenter => Align2::CENTER_BOTTOM,
            Self::BottomEnd => Align2::RIGHT_BOTTOM,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

impl Tone {
    const fn key(self) -> &'static str {
        match self {
            Self::Info => "toast.info",
            Self::Success => "toast.success",
            Self::Warning => "toast.warning",
            Self::Error => "toast.error",
        }
    }

    fn icon(self) -> Icon {
        Icon::system(match self {
            Self::Info => &icons::INFO,
            Self::Success => &icons::CHECK_CIRCLE,
            Self::Warning => &icons::WARNING,
            Self::Error => &icons::ERROR,
        })
    }

    fn duration(self) -> f32 {
        secs(match self {
            Self::Error => durations::TOAST_ERROR_DURATION_MS,
            _ => durations::TOAST_DURATION_MS,
        })
    }
}

/// What a toast says, and its optional action and duration.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastSpec {
    pub tone: Tone,
    pub text: String,
    /// The label of the one quick follow-up, such as Undo.
    pub action: Option<String>,
    /// Seconds on screen; unset uses the tone's duration.
    pub duration: Option<f32>,
}

/// One toast on screen and its clocks. Times are `None` until the first frame that shows it.
#[derive(Clone, Debug, PartialEq)]
struct Toast {
    id: u64,
    spec: ToastSpec,
    left: f32,
    born: Option<f64>,
    closing: Option<Option<f64>>,
    tall: bool,
}

impl Toast {
    /// How much of the toast is there, `0` to `1`: in after birth, out on closing.
    fn presence(&self, now: f64) -> f32 {
        let eased = |since: f64| {
            standard(((now - since) as f32 / secs(durations::DIALOG_ENTER_MS)).min(1.0))
        };
        let shown = self.born.map_or(0.0, eased);
        let gone = match self.closing {
            Some(Some(at)) => eased(at),
            Some(None) => 0.0,
            None => 0.0,
        };
        shown * (1.0 - gone)
    }

    /// Counts the time of a toast nobody hovers, and closes it when its time is up.
    fn tick(&mut self, hovered: bool, step: f32, now: f64) {
        if !hovered {
            self.left -= step;
        }
        if self.left <= 0.0 && !hovered {
            self.close(now);
        }
    }

    fn close(&mut self, now: f64) {
        if !matches!(self.closing, Some(Some(_))) {
            self.closing = Some(Some(now));
        }
    }

    fn gone(&self, now: f64) -> bool {
        matches!(self.closing, Some(Some(at)) if now - at >= f64::from(secs(durations::DIALOG_ENTER_MS)))
    }
}

/// `ToastHost`: the stack of toasts. Keep it in the application state.
#[derive(Debug, Default)]
pub struct Toasts {
    items: Vec<Toast>,
    next: u64,
    last_frame: Option<f64>,
    position: ToastPosition,
}

impl Toasts {
    pub fn new(position: ToastPosition) -> Self {
        Self {
            position,
            ..Self::default()
        }
    }

    pub fn set_position(&mut self, position: ToastPosition) {
        self.position = position;
    }

    /// Shows a toast and returns its id.
    pub fn show_spec(&mut self, spec: ToastSpec) -> u64 {
        let id = self.next;
        self.next += 1;
        let left = spec.duration.unwrap_or(spec.tone.duration());
        self.items.push(Toast {
            id,
            spec,
            left,
            born: None,
            closing: None,
            tall: false,
        });
        let open = self
            .items
            .iter()
            .filter(|toast| toast.closing.is_none())
            .count();
        for toast in self
            .items
            .iter_mut()
            .filter(|toast| toast.closing.is_none())
            .take(open.saturating_sub(LIMIT))
        {
            toast.closing = Some(None);
        }
        id
    }

    pub fn message(&mut self, tone: Tone, text: impl Into<String>) -> u64 {
        self.show_spec(ToastSpec {
            tone,
            text: text.into(),
            action: None,
            duration: None,
        })
    }

    /// An error toast "`what` failed: reason" for a failed result; nothing on success.
    pub fn report(&mut self, ctx: &Context, result: &ActionResult, what: &str) -> Option<u64> {
        let ActionResult::Error(reason) = result else {
            return None;
        };
        let theme = Theme::get(ctx);
        let text = match reason {
            Some(reason) => theme
                .text(None, "toast.failed-reason")
                .replace("{reason}", reason),
            None => theme.text(None, "toast.failed"),
        };
        Some(self.message(Tone::Error, text.replace("{what}", what)))
    }

    pub fn dismiss(&mut self, id: u64) {
        let now = self.last_frame;
        if let Some(toast) = self.items.iter_mut().find(|toast| toast.id == id) {
            toast.closing = Some(now);
        }
    }

    /// Ids of the toasts on screen that are not closing, oldest first.
    pub fn open(&self) -> Vec<u64> {
        self.items
            .iter()
            .filter(|toast| toast.closing.is_none())
            .map(|toast| toast.id)
            .collect()
    }

    /// Draws the stack. Returns the ids of toasts whose action was pressed this frame; the toast
    /// closes itself.
    pub fn show(&mut self, ctx: &Context) -> Vec<u64> {
        let now = ctx.input(|input| input.time);
        let step = self.last_frame.map_or(0.0, |last| (now - last) as f32);
        self.last_frame = Some(now);
        self.items.retain(|toast| !toast.gone(now));
        if self.items.is_empty() {
            return Vec::new();
        }
        let theme = Theme::get(ctx);
        let screen = ctx.content_rect();
        let margin = du(dim::MARGIN_SCREEN);
        let width = du(105.0).min(screen.width() - 2.0 * margin);
        let pivot = self.position.pivot();
        let (start, down) = self.position.anchor(screen.shrink(margin));
        let (x, mut edge) = (start.x, start.y);
        let preset = Preset::FadeSlide.under(theme.motion);
        let mut acted = Vec::new();
        for toast in self.items.iter_mut().rev() {
            toast.born.get_or_insert(now);
            if toast.closing == Some(None) {
                toast.closing = Some(Some(now));
            }
            let frame = preset.frame(toast.presence(now));
            let shift = -du(2.0) * frame.offset * down;
            let area = egui::Area::new(Id::unique(("operator-toast", toast.id)))
                .order(Order::Foreground)
                .pivot(pivot)
                .fixed_pos(pos2(x, edge + shift))
                .interactable(toast.closing.is_none())
                .show(ctx, |ui| {
                    ui.set_opacity(frame.opacity);
                    paint::toast(ui, toast, width, &theme)
                });
            let pressed = area.inner;
            if pressed.dismissed {
                toast.close(now);
            }
            if pressed.acted {
                acted.push(toast.id);
                toast.close(now);
            }
            toast.tick(area.response.contains_pointer(), step, now);
            let height = area.response.rect.height() + du(dim::GUTTER);
            edge += height * down;
        }
        ctx.request_repaint();
        acted
    }
}

#[cfg(test)]
mod tests;
