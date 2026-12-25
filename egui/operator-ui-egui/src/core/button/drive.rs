//! The input of a button: the group scope, link mode, an external state or the request cycle.

use egui::{Context, Id};

use super::ButtonCommon;
use crate::core::action::{Action, Outcome};
use crate::core::group::GroupScope;
use crate::core::motion::durations;
use crate::core::state::{Activity, ControlState, Look, StateVisual, result_hold};
use crate::core::units::secs;

/// How a button came out of its frame's input.
pub struct Driven {
    pub look: Look,
    pub enabled: bool,
    /// A resting state held from outside: `Pressed`, `Focused` or `Selected`.
    pub held: Option<ControlState>,
}

/// Runs the input of one button: the group scope, link mode, the action and its result.
pub fn drive(ui: &egui::Ui, response: &egui::Response, common: ButtonCommon<'_>) -> Driven {
    let ctx = ui.ctx();
    let id = response.id;
    let scope = GroupScope::current(ctx);
    if let Some(scope) = scope {
        GroupScope::report_member(ctx, scope.group);
    }
    let enabled = common.enabled && scope.is_none_or(|scope| scope.allows(id));
    if let Some(href) = common.href {
        return follow_link(response, enabled, href);
    }
    let now = ctx.input(|input| input.time);
    let external = external_state(enabled, common.loading, common.state);
    let look = match external {
        Some(ControlState::Disabled) => Look::IDLE,
        Some(state) => StateVisual::track(ctx, id, state, now),
        None => run(
            ctx,
            id,
            response.clicked(),
            common.variant.locks_on_result(),
            common.action,
            now,
        ),
    };
    if look.is_pending()
        && let Some(scope) = scope
    {
        GroupScope::report_busy(ctx, scope.group, id);
    }
    Driven {
        look,
        enabled,
        held: held_state(external, common.selected),
    }
}

/// Link mode: a click opens the URL; a link shows no request.
fn follow_link(response: &egui::Response, enabled: bool, (url, new_tab): (String, bool)) -> Driven {
    if enabled && response.clicked() {
        response.ctx.open_url(egui::OpenUrl { url, new_tab });
    }
    Driven {
        look: Look::IDLE,
        enabled,
        held: None,
    }
}

/// The state set from outside: disabled, then the `loading` prop, then the `state` prop.
fn external_state(
    enabled: bool,
    loading: bool,
    state: Option<ControlState>,
) -> Option<ControlState> {
    match (enabled, loading) {
        (false, _) => Some(ControlState::Disabled),
        (true, true) => Some(ControlState::Pending),
        (true, false) => state,
    }
}

/// The resting state held from outside: a pressed, focused or selected `state`, else `selected`.
fn held_state(external: Option<ControlState>, selected: bool) -> Option<ControlState> {
    match external {
        Some(state @ (ControlState::Pressed | ControlState::Focused | ControlState::Selected)) => {
            Some(state)
        }
        _ => selected.then_some(ControlState::Selected),
    }
}

/// The button's own request cycle.
fn run(
    ctx: &Context,
    id: Id,
    clicked: bool,
    locks: bool,
    action: Option<Action<'_, ()>>,
    now: f64,
) -> Look {
    let key = id.with("activity");
    let mut activity = Activity::load(ctx, key);
    let locked =
        activity.is_pending() || (locks && activity.look(now, result_hold()).result.is_some());
    if clicked
        && !locked
        && let Some(action) = action
    {
        action((), activity.start(ctx, now));
    }
    // The result itself belongs to the action's owner; the button shows only its outcome.
    activity.poll(now);
    let look = activity.look(now, result_hold());
    activity.store(ctx, key);
    look
}

/// The result icon stands in place of the content for the first `local_flash_icon` of a result,
/// or for the whole hold of a success with `keep_on_success`.
pub fn flash_icon(look: &Look, keep_on_success: bool) -> Option<Outcome> {
    let outcome = look.result?;
    let kept = keep_on_success && outcome == Outcome::Success && look.result_alpha >= 1.0;
    (kept || look.result_age < secs(durations::LOCAL_FLASH_ICON_MS)).then_some(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_wins_over_loading_and_loading_over_state() {
        let error = Some(ControlState::Error);
        assert_eq!(
            external_state(false, true, error),
            Some(ControlState::Disabled)
        );
        assert_eq!(
            external_state(true, true, error),
            Some(ControlState::Pending)
        );
        assert_eq!(external_state(true, false, error), error);
        assert_eq!(external_state(true, false, None), None);
    }

    #[test]
    fn a_resting_state_is_held_and_selected_is_the_fallback() {
        let pressed = Some(ControlState::Pressed);
        assert_eq!(held_state(pressed, false), pressed);
        assert_eq!(
            held_state(Some(ControlState::Error), true),
            Some(ControlState::Selected)
        );
        assert_eq!(held_state(None, false), None);
    }

    #[test]
    fn the_result_icon_shows_for_the_first_500_ms() {
        assert_eq!(
            flash_icon(&Look::result(Outcome::Success, 0.4), false),
            Some(Outcome::Success)
        );
        assert_eq!(flash_icon(&Look::result(Outcome::Error, 0.6), false), None);
        assert_eq!(flash_icon(&Look::result(Outcome::Error, 0.7), true), None);
        assert_eq!(
            flash_icon(&Look::result(Outcome::Success, 0.5), false),
            None
        );
        assert_eq!(
            flash_icon(&Look::result(Outcome::Success, 0.7), true),
            Some(Outcome::Success)
        );
    }
}
