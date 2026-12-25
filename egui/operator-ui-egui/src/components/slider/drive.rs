//! The input of a slider: changes from outside, the result of a commit, the pointer and the keys.

use egui::{Context, EventFilter, Rect, Response};

use super::model::Glide;
use super::{Memory, Slider};
use crate::core::action::Outcome;
use crate::core::keys::{Arrows, arrow_steps};
use crate::core::motion::durations;
use crate::core::state::ControlState;
use crate::core::units::secs;

impl Slider<'_> {
    /// Takes the input of this frame unless the slider is blocked; reports whether it takes input.
    pub(super) fn input(
        &mut self,
        ctx: &Context,
        response: &Response,
        rail: Rect,
        memory: &mut Memory,
        now: f64,
    ) -> bool {
        let interactive = !self.external().is_some_and(ControlState::blocks_input)
            && !memory.activity.is_pending();
        if interactive {
            self.drive(ctx, response, rail, memory, now);
        } else if memory.dragging {
            // A block mid-drag cancels the gesture: the committed value comes back.
            memory.dragging = false;
            memory.glide = memory.glide.toward(memory.committed, now);
            *self.value = memory.committed;
        }
        interactive
    }

    /// Takes changes from outside while idle and the result of the running commit.
    pub(super) fn collect(&mut self, memory: &mut Memory, now: f64) {
        let changed = *self.value != memory.last;
        if changed && !memory.dragging && !memory.activity.is_pending() {
            memory.committed = *self.value;
            memory.glide = Glide::rest(*self.value);
        }
        let Some(result) = memory.activity.poll(now) else {
            return;
        };
        let requested = memory.requested.take();
        match (result.outcome(), requested) {
            (Outcome::Success, Some(value)) => memory.committed = value,
            (Outcome::Success, None) => {}
            (Outcome::Error, _) => {
                memory.glide = memory.glide.toward(memory.committed, now);
                *self.value = memory.committed;
            }
        }
    }

    /// Pointer and keys: a press jumps the thumb, a drag follows the pointer, a release or a key
    /// step commits.
    fn drive(
        &mut self,
        ctx: &Context,
        response: &Response,
        rail: Rect,
        memory: &mut Memory,
        now: f64,
    ) {
        let held = response.is_pointer_button_down_on();
        // A click pressed and released within one frame is a press and a release too.
        let pointer = (held || response.clicked())
            .then(|| response.interact_pointer_pos())
            .flatten();
        if let Some(pointer) = pointer {
            let next = self
                .scale
                .at((pointer.x - rail.left()) / rail.width().max(1.0));
            memory.glide = if memory.dragging {
                Glide::rest(next)
            } else {
                response.request_focus();
                memory.glide.toward(next, now)
            };
            memory.dragging = true;
            *self.value = next;
        }
        if memory.dragging && !held {
            memory.dragging = false;
            memory.tooltip_until = now + f64::from(secs(durations::TOOLTIP_HIDE_DELAY_MS));
            self.commit(ctx, memory, now);
        }
        if response.has_focus() {
            self.keys(ctx, response, memory, now);
        }
    }

    /// The arrow keys of the focused slider step and commit; they do not move the focus away.
    fn keys(&mut self, ctx: &Context, response: &Response, memory: &mut Memory, now: f64) {
        let arrows = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ctx.memory_mut(|mem| mem.set_focus_lock_filter(response.id, arrows));
        // egui takes the filter only from a widget that had focus the frame before: one more
        // frame right after focus arrives sets it before the next key.
        if response.gained_focus() {
            ctx.request_repaint();
        }
        let delta = arrow_steps(ctx, Arrows::Both) as f32;
        let next = self.scale.snap(*self.value + delta * self.scale.key_step());
        if delta != 0.0 && next != *self.value {
            memory.glide = memory.glide.toward(next, now);
            *self.value = next;
            self.commit(ctx, memory, now);
        }
    }

    /// Commits the current value when it differs from the committed one.
    fn commit(&mut self, ctx: &Context, memory: &mut Memory, now: f64) {
        let next = *self.value;
        if let Some(finished) = self.on_change_finished.take() {
            finished(next);
        }
        let Some(action) = self.on_commit.take() else {
            memory.committed = next;
            return;
        };
        if next == memory.committed {
            return;
        }
        memory.requested = Some(next);
        action(next, memory.activity.start(ctx, now));
    }
}
