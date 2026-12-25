//! The async toggle flow Checkbox and Switch share: a click requests the opposite value, the
//! value commits only on success and stays on error.

use egui::{Context, Id};

use super::action::Action;
use super::state::{Activity, ControlState, Look, StateVisual, result_hold};

/// How a toggle came out of its frame's input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toggled {
    pub look: Look,
    /// The value the user asked for while it is pending.
    pub requested: Option<bool>,
    /// The confirmed value changed this frame.
    pub changed: bool,
}

/// Runs the frame of the toggle behind `response`: disabled, then `state`, overrides the
/// request cycle, and a disabled toggle ignores clicks.
pub fn drive_toggle(
    response: &egui::Response,
    checked: &mut bool,
    enabled: bool,
    state: Option<ControlState>,
    action: Option<Action<'_, bool>>,
) -> Toggled {
    let external = if enabled {
        state
    } else {
        Some(ControlState::Disabled)
    };
    let clicked = response.clicked() && enabled;
    run_toggle(
        &response.ctx,
        response.id,
        checked,
        clicked,
        external,
        action,
    )
}

/// Runs one toggle frame. Without an action a click flips `checked` at once.
fn run_toggle(
    ctx: &Context,
    id: Id,
    checked: &mut bool,
    clicked: bool,
    external: Option<ControlState>,
    action: Option<Action<'_, bool>>,
) -> Toggled {
    let now = ctx.input(|input| input.time);
    if let Some(state) = external {
        return Toggled {
            look: StateVisual::track(ctx, id, state, now),
            requested: None,
            changed: false,
        };
    }
    let Some(action) = action else {
        if clicked {
            *checked = !*checked;
        }
        return Toggled {
            look: Look::IDLE,
            requested: None,
            changed: clicked,
        };
    };
    let key = id.with("toggle");
    let (mut activity, mut requested) = ctx
        .data(|data| data.get_temp::<(Activity, Option<bool>)>(key))
        .unwrap_or_default();
    if clicked && !activity.is_pending() {
        let wanted = !*checked;
        requested = Some(wanted);
        action(wanted, activity.start(ctx, now));
    }
    let mut changed = false;
    if let Some(result) = activity.poll(now) {
        if let (true, Some(wanted)) = (result.is_success(), requested) {
            changed = *checked != wanted;
            *checked = wanted;
        }
        requested = None;
    }
    let look = activity.look(now, result_hold());
    ctx.data_mut(|data| data.insert_temp(key, (activity, requested)));
    Toggled {
        look,
        requested,
        changed,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::{ActionResult, Completer};

    fn click(ctx: &Context, checked: &mut bool, slot: &RefCell<Option<Completer>>) -> Toggled {
        run_toggle(
            ctx,
            Id::unique("t"),
            checked,
            true,
            None,
            Some(Box::new(|_, done| *slot.borrow_mut() = Some(done))),
        )
    }

    fn frame(ctx: &Context, checked: &mut bool) -> Toggled {
        run_toggle(
            ctx,
            Id::unique("t"),
            checked,
            false,
            None,
            Some(Box::new(|_, _| {})),
        )
    }

    #[test]
    fn the_value_commits_only_on_success() {
        let ctx = Context::default();
        let slot = RefCell::new(None);
        let mut checked = false;
        let pending = click(&ctx, &mut checked, &slot);
        assert_eq!(
            (pending.requested, checked),
            (Some(true), false),
            "no optimistic update"
        );
        if let Some(done) = slot.borrow_mut().take() {
            done.finish(ActionResult::Success);
        }
        let after = frame(&ctx, &mut checked);
        assert!(checked && after.changed);
    }

    #[test]
    fn an_error_keeps_the_previous_value() {
        let ctx = Context::default();
        let slot = RefCell::new(None);
        let mut checked = true;
        click(&ctx, &mut checked, &slot);
        if let Some(done) = slot.borrow_mut().take() {
            done.finish(ActionResult::Error(None));
        }
        let after = frame(&ctx, &mut checked);
        assert!(checked && !after.changed);
        assert_eq!(after.look.state(), ControlState::Error);
    }

    #[test]
    fn without_an_action_a_click_flips_at_once() {
        let ctx = Context::default();
        let mut checked = false;
        let toggled = run_toggle(&ctx, Id::unique("s"), &mut checked, true, None, None);
        assert!(checked && toggled.changed);
    }
}
