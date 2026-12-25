//! The save cycle of a text field: the request, how long its result shows, and when the save
//! button is shown (`docs/components/text-field.md`, Save cycle).

use egui::Context;

use crate::components::field::ERROR_HOLD;
use crate::core::action::{Completer, Outcome};
use crate::core::motion::durations;
use crate::core::state::{Activity, ControlState, Look};
use crate::core::units::secs;

/// How long before the field leaves a success the save button hides, so its label never
/// flashes back. The specification gives `100 ms`, which has no motion token of its own.
const HIDE_LEAD: f32 = 0.1;

/// One field's save requests and the visibility of its save button.
#[derive(Clone, Debug, Default)]
pub(super) struct SaveCycle {
    activity: Activity,
    /// The value sent with the running request.
    requested: Option<String>,
    visible: bool,
    /// The success of the last request has hidden the button already.
    hidden: bool,
    /// The value and the baseline the visibility was last decided for.
    seen: Option<(String, String)>,
    /// Counts the appearances of the button, so each one starts with a fresh visual.
    generation: u32,
}

impl SaveCycle {
    /// Starts saving `value`, superseding a running save.
    pub fn start(&mut self, ctx: &Context, now: f64, value: String) -> Completer {
        self.requested = Some(value);
        self.hidden = false;
        self.activity.start(ctx, now)
    }

    /// Collects the result; returns the saved value once, after a success.
    pub fn poll(&mut self, now: f64) -> Option<String> {
        let result = self.activity.poll(now)?;
        let saved = self.requested.take();
        result.is_success().then_some(saved).flatten()
    }

    /// The look at `now`: a success holds for `result_hold`, an error for `ERROR_HOLD`.
    pub fn look(&self, now: f64) -> Look {
        let long = self.activity.look(now, ERROR_HOLD);
        match long.result {
            Some(Outcome::Success) => self.activity.look(now, success_hold()),
            _ => long,
        }
    }

    pub fn is_pending(&self) -> bool {
        self.activity.is_pending()
    }

    /// Decides whether the save button shows: it appears when `value` leaves `baseline` and
    /// hides when it returns there while no save runs, or once a success has been held.
    pub fn update(&mut self, value: &str, baseline: &str, has_save: bool, look: &Look) -> bool {
        let was = self.visible;
        let seen = Some((value.to_owned(), baseline.to_owned()));
        if self.seen != seen {
            self.seen = seen;
            self.visible = shown_after_edit(value != baseline, has_save, look, self.visible);
        }
        let held =
            look.result == Some(Outcome::Success) && look.result_age >= success_hold() - HIDE_LEAD;
        if held && !self.hidden {
            self.hidden = true;
            self.visible = false;
        }
        self.generation += u32::from(self.visible && !was);
        self.visible && has_save
    }

    /// Which appearance of the save button this is.
    pub fn generation(&self) -> u32 {
        self.generation
    }
}

fn success_hold() -> f32 {
    secs(durations::RESULT_HOLD_MS)
}

/// Whether SAVE shows after the value or the baseline changed: it appears on a modified value,
/// hides on an unmodified one once no result shows, and otherwise keeps `visible`.
fn shown_after_edit(modified: bool, has_save: bool, look: &Look, visible: bool) -> bool {
    match (modified, has_save) {
        (true, true) => true,
        (false, _) => visible && look.state() != ControlState::Idle,
        (true, false) => visible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ActionResult;

    fn saved(cycle: &mut SaveCycle, result: ActionResult) -> Option<String> {
        let ctx = Context::default();
        cycle.start(&ctx, 0.0, "new".into()).finish(result);
        cycle.poll(0.5)
    }

    #[test]
    fn the_button_shows_while_the_value_differs_from_the_baseline() {
        let mut cycle = SaveCycle::default();
        assert!(!cycle.update("a", "a", true, &Look::IDLE));
        assert!(cycle.update("ab", "a", true, &Look::IDLE));
        assert!(!cycle.update("a", "a", true, &Look::IDLE));
        assert!(
            !cycle.update("ab", "a", false, &Look::IDLE),
            "no handler, no button"
        );
    }

    #[test]
    fn each_appearance_of_the_button_counts() {
        let mut cycle = SaveCycle::default();
        cycle.update("ab", "a", true, &Look::IDLE);
        cycle.update("abc", "a", true, &Look::IDLE);
        assert_eq!(cycle.generation(), 1, "staying shown is one appearance");
        cycle.update("a", "a", true, &Look::IDLE);
        cycle.update("ab", "a", true, &Look::IDLE);
        assert_eq!(cycle.generation(), 2);
    }

    #[test]
    fn returning_to_the_baseline_keeps_the_button_while_saving() {
        let mut cycle = SaveCycle::default();
        cycle.update("ab", "a", true, &Look::IDLE);
        assert!(cycle.update("a", "a", true, &Look::pending(0.1)));
    }

    #[test]
    fn a_success_returns_the_value_and_hides_the_button_before_the_field_settles() {
        let mut cycle = SaveCycle::default();
        cycle.update("new", "old", true, &Look::IDLE);
        assert_eq!(saved(&mut cycle, ActionResult::Success), Some("new".into()));
        assert_eq!(cycle.look(0.6).state(), ControlState::Success);
        assert!(
            cycle.update("new", "old", true, &cycle.look(1.1)),
            "still shown at 600 ms"
        );
        assert!(
            !cycle.update("new", "old", true, &cycle.look(1.25)),
            "hidden at 700 ms"
        );
        assert_eq!(cycle.look(1.25).state(), ControlState::Success);
        assert_eq!(cycle.look(1.35).state(), ControlState::Idle);
    }

    #[test]
    fn an_error_holds_for_a_second_and_keeps_the_button() {
        let mut cycle = SaveCycle::default();
        cycle.update("new", "old", true, &Look::IDLE);
        assert_eq!(saved(&mut cycle, ActionResult::Error(None)), None);
        assert_eq!(cycle.look(1.45).state(), ControlState::Error);
        assert_eq!(cycle.look(1.55).state(), ControlState::Idle);
        assert!(cycle.update("new", "old", true, &cycle.look(1.6)));
    }

    #[test]
    fn a_save_is_pending_until_its_result() {
        let ctx = Context::default();
        let mut cycle = SaveCycle::default();
        let done = cycle.start(&ctx, 0.0, "v".into());
        assert!(cycle.is_pending());
        done.finish(ActionResult::Success);
        cycle.poll(0.1);
        assert!(!cycle.is_pending());
    }
}
