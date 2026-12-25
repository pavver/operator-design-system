//! Per-layer state, enter/exit clock, dismiss rules and parent-child layer tree tracking.

use egui::{Context, Id, Key, Pos2, Rect, Vec2};

use crate::core::motion::{MotionMode, Preset, standard};
use crate::core::units::secs;

use super::placement::{PopoverAnchor, Transition};

/// Maximum ancestor hops when checking whether a layer belongs to another layer's tree.
const MAX_DEPTH: usize = 16;

#[derive(Clone, Copy, Debug)]
struct LayerEntry {
    id: Id,
    parent: Option<Id>,
    rect: Rect,
    pass: u64,
}

/// Active floating layers stored in `ctx.data`, used so presses inside child layers count as
/// inside their parent layer.
#[derive(Clone, Debug, Default)]
pub(super) struct LayerRegistry {
    entries: Vec<LayerEntry>,
}

impl LayerRegistry {
    fn storage_id() -> Id {
        Id::unique("operator-popover-layers")
    }

    /// Registers or updates `id` for the current pass.
    pub(super) fn record(ctx: &Context, id: Id, parent: Option<Id>, rect: Rect) {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|data| {
            let reg = data.get_temp_mut_or_default::<Self>(Self::storage_id());
            reg.entries.retain(|e| e.pass + 2 >= pass && e.id != id);
            reg.entries.push(LayerEntry {
                id,
                parent,
                rect,
                pass,
            });
        });
    }

    /// True when `pos` lies inside `own` or any active descendant of `own`.
    pub(super) fn contains_in_tree(ctx: &Context, own: Id, pos: Pos2) -> bool {
        let pass = ctx.cumulative_pass_nr();
        ctx.data(|data| {
            let Some(reg) = data.get_temp::<Self>(Self::storage_id()) else {
                return false;
            };
            reg.contains_point(own, pos, pass)
        })
    }

    fn contains_point(&self, own: Id, pos: Pos2, pass: u64) -> bool {
        self.entries
            .iter()
            .filter(|e| e.pass + 1 >= pass && e.rect.contains(pos))
            .any(|e| self.is_in_subtree(e.id, own))
    }

    fn is_in_subtree(&self, start: Id, ancestor: Id) -> bool {
        let mut current = Some(start);
        for _ in 0..MAX_DEPTH {
            let Some(id) = current else { return false };
            if id == ancestor {
                return true;
            }
            current = self
                .entries
                .iter()
                .find(|e| e.id == id)
                .and_then(|e| e.parent);
        }
        false
    }
}

/// What one [`Popover`](super::Popover) remembers between frames.
#[derive(Clone, Debug, Default)]
pub(super) struct Memory {
    pub(super) opened: Option<f64>,
    pub(super) closing: Option<f64>,
    pub(super) last_size: Option<Vec2>,
    pub(super) last_rect: Option<Rect>,
    pub(super) last_screen: Option<Rect>,
    pub(super) previous_focus: Option<Id>,
    pub(super) placed_once: bool,
}

impl Memory {
    /// True while the popover was open and not yet closing.
    pub(super) fn is_open(&self) -> bool {
        self.opened.is_some() && self.closing.is_none()
    }

    /// Updates the enter/exit clock when `open` changes.
    pub(super) fn follow(self, open: bool, now: f64, previous_focus: Option<Id>) -> Self {
        match (open, self.opened, self.closing) {
            (true, None, _) | (true, Some(_), Some(_)) => Self {
                opened: Some(now),
                previous_focus,
                ..Self::default()
            },
            (false, Some(_), None) => Self {
                closing: Some(now),
                ..self
            },
            _ => self,
        }
    }

    /// Progress `0..=1`, or `None` when closed and finished exiting.
    pub(super) fn progress(
        &self,
        now: f64,
        enter: Transition,
        exit: Transition,
        mode: MotionMode,
    ) -> Option<f32> {
        let opened = self.opened?;
        let enter_p = phase_progress(now - opened, enter, mode);
        let Some(closed) = self.closing else {
            return Some(enter_p);
        };
        let exit_p = phase_progress(now - closed, exit, mode);
        (exit_p < 1.0).then_some(enter_p * (1.0 - exit_p))
    }
}

fn phase_progress(elapsed: f64, transition: Transition, mode: MotionMode) -> f32 {
    let preset = transition.preset.under(mode);
    if matches!(preset, Preset::None) || transition.duration_ms == 0 {
        return 1.0;
    }
    standard((elapsed as f32 / secs(transition.duration_ms)).clamp(0.0, 1.0))
}

/// Configuration for automatic dismissal of an open popover.
#[derive(Clone, Copy, Debug)]
pub(super) struct DismissRules {
    pub(super) outside: bool,
    pub(super) escape: bool,
    pub(super) resize: bool,
    pub(super) scroll: bool,
    pub(super) hold_open: bool,
}

/// Evaluates whether an open popover should close this frame.
pub(super) fn should_dismiss(
    ctx: &Context,
    layer_id: Id,
    anchor: PopoverAnchor,
    last_screen: Option<Rect>,
    screen: Rect,
    rules: DismissRules,
) -> bool {
    if rules.hold_open {
        return false;
    }
    let resized = rules.resize && last_screen.is_some_and(|prev| prev != screen);
    let escaped = rules.escape && ctx.input(|i| i.key_pressed(Key::Escape));
    resized || escaped || dismissed_by_pointer(ctx, layer_id, anchor, rules)
}

fn dismissed_by_pointer(
    ctx: &Context,
    layer_id: Id,
    anchor: PopoverAnchor,
    rules: DismissRules,
) -> bool {
    let outside = rules.outside && pressed_outside(ctx, layer_id, anchor);
    let scrolled = rules.scroll && scrolled_outside(ctx, layer_id, anchor);
    outside || scrolled
}

fn pressed_outside(ctx: &Context, layer_id: Id, anchor: PopoverAnchor) -> bool {
    let press_pos = ctx.input(|i| {
        i.pointer
            .any_pressed()
            .then(|| {
                i.pointer
                    .press_origin()
                    .or_else(|| i.pointer.interact_pos())
            })
            .flatten()
    });
    press_pos.is_some_and(|pos| {
        !anchor.contains(pos) && !LayerRegistry::contains_in_tree(ctx, layer_id, pos)
    })
}

fn scrolled_outside(ctx: &Context, layer_id: Id, anchor: PopoverAnchor) -> bool {
    let (scrolled, pos) =
        ctx.input(|i| (i.smooth_scroll_delta != Vec2::ZERO, i.pointer.hover_pos()));
    if !scrolled {
        return false;
    }
    pos.is_none_or(|p| !anchor.contains(p) && !LayerRegistry::contains_in_tree(ctx, layer_id, p))
}

/// Restores focus to `previous` when the layer closes, unless focus moved elsewhere.
pub(super) fn restore_focus(ctx: &Context, previous: Option<Id>) {
    let Some(prev) = previous else {
        return;
    };
    let current = ctx.memory(|m| m.focused());
    if current.is_none() || current == Some(prev) {
        ctx.memory_mut(|m| m.request_focus(prev));
    }
}
