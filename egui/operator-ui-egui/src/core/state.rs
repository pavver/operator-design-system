//! The state machine of `docs/foundations/states.md`: control states, the life of a request as a
//! [`Look`], the local result cycle ([`Activity`]) and the visual of an external state
//! ([`StateVisual`]).

use egui::{Context, Id};

use super::action::{ActionResult, Completer, Outcome, Requests};
use super::motion::{durations, smooth};
use super::units::secs;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlState {
    Idle,
    Pressed,
    Focused,
    Selected,
    Pending,
    Success,
    Error,
    Disabled,
}

impl ControlState {
    /// Whether a control in this state ignores input: disabled, or waiting on its request.
    pub const fn blocks_input(self) -> bool {
        matches!(self, Self::Pending | Self::Disabled)
    }
}

/// What a control shows of its request at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Seconds the request has been running.
    pub pending: Option<f32>,
    /// How the last request ended, while it is still on screen.
    pub result: Option<Outcome>,
    /// Seconds since the result arrived.
    pub result_age: f32,
    /// `1` while the result is held, then down to `0` over the exit fade.
    pub result_alpha: f32,
}

impl Look {
    pub const IDLE: Look = Look {
        pending: None,
        result: None,
        result_age: 0.0,
        result_alpha: 0.0,
    };

    /// A request running for `elapsed` seconds.
    pub const fn pending(elapsed: f32) -> Self {
        Self {
            pending: Some(elapsed),
            ..Self::IDLE
        }
    }

    /// A result `age` seconds old, fully shown.
    pub const fn result(outcome: Outcome, age: f32) -> Self {
        Self {
            pending: None,
            result: Some(outcome),
            result_age: age,
            result_alpha: 1.0,
        }
    }

    pub const fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Something moves, so the control needs another frame.
    pub const fn moves(&self) -> bool {
        self.pending.is_some() || self.result.is_some()
    }

    /// Progress of the pending hand-off: `0` while the spinner turns alone, then up to `1` over
    /// `pending_handoff` once `pending_handoff_delay` has passed. The spinner fades by
    /// `1 - handoff`; the pending segment and the control's own element fade in by `handoff`.
    pub fn handoff(&self) -> f32 {
        let delay = secs(durations::PENDING_HANDOFF_DELAY_MS);
        let fade = secs(durations::PENDING_HANDOFF_MS);
        self.pending
            .map_or(0.0, |elapsed| ((elapsed - delay) / fade).clamp(0.0, 1.0))
    }

    /// The state this look stands for, before hover, press and focus.
    pub fn state(&self) -> ControlState {
        match (self.pending, self.result) {
            (Some(_), _) => ControlState::Pending,
            (None, Some(Outcome::Success)) if self.result_alpha >= 1.0 => ControlState::Success,
            (None, Some(Outcome::Error)) if self.result_alpha >= 1.0 => ControlState::Error,
            _ => ControlState::Idle,
        }
    }
}

/// The opacity of a result `age` seconds old that is held for `hold` seconds and then fades.
fn exit_alpha(age: f32, hold: f32) -> f32 {
    1.0 - smooth((age - hold) / secs(durations::RESULT_FADE_MS))
}

/// The local result cycle of a control that runs its own requests.
#[derive(Clone, Debug, Default)]
pub struct Activity {
    requests: Requests,
    pending_since: Option<f64>,
    result: Option<(Outcome, f64)>,
}

impl Activity {
    pub fn load(ctx: &Context, id: Id) -> Self {
        ctx.data(|data| data.get_temp(id)).unwrap_or_default()
    }

    pub fn store(self, ctx: &Context, id: Id) {
        ctx.data_mut(|data| data.insert_temp(id, self));
    }

    /// Starts a request. A repeated start while pending keeps the hand-off clock.
    pub fn start(&mut self, ctx: &Context, now: f64) -> Completer {
        self.pending_since.get_or_insert(now);
        self.result = None;
        self.requests.start(ctx)
    }

    /// Collects the result of the current request when it has arrived, and returns it once.
    pub fn poll(&mut self, now: f64) -> Option<ActionResult> {
        let result = self.requests.take()?;
        self.pending_since = None;
        self.result = Some((result.outcome(), now));
        Some(result)
    }

    pub const fn is_pending(&self) -> bool {
        self.pending_since.is_some()
    }

    /// The look at `now`, holding a result for `hold` seconds before it fades.
    pub fn look(&self, now: f64, hold: f32) -> Look {
        if let Some(since) = self.pending_since {
            return Look::pending((now - since) as f32);
        }
        let Some((outcome, at)) = self.result else {
            return Look::IDLE;
        };
        let age = (now - at) as f32;
        let alpha = exit_alpha(age, hold);
        if alpha <= 0.0 {
            return Look::IDLE;
        }
        Look {
            result_alpha: alpha,
            ..Look::result(outcome, age)
        }
    }
}

/// How long a component keeps its own result: `result_hold`.
pub fn result_hold() -> f32 {
    secs(durations::RESULT_HOLD_MS)
}

/// The visual of a state set from outside: when it entered `Pending`, which result it showed
/// last, and when that result ended, so the exit fade runs with no neutral frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateVisual {
    state: ControlState,
    since: f64,
    last_result: Option<(Outcome, f64, f64)>,
}

impl StateVisual {
    pub const fn new(state: ControlState, now: f64) -> Self {
        Self {
            state,
            since: now,
            last_result: None,
        }
    }

    const fn outcome(state: ControlState) -> Option<Outcome> {
        match state {
            ControlState::Success => Some(Outcome::Success),
            ControlState::Error => Some(Outcome::Error),
            _ => None,
        }
    }

    /// The visual after the state is `state` at `now`.
    pub fn advance(self, state: ControlState, now: f64) -> Self {
        if state == self.state {
            return self;
        }
        let last_result = match Self::outcome(self.state) {
            Some(outcome) => Some((outcome, self.since, now)),
            None => self.last_result,
        };
        Self {
            state,
            since: now,
            last_result,
        }
    }

    pub fn look(&self, now: f64) -> Look {
        let age = (now - self.since) as f32;
        if self.state == ControlState::Pending {
            return Look::pending(age);
        }
        if let Some(outcome) = Self::outcome(self.state) {
            return Look::result(outcome, age);
        }
        let Some((outcome, started, ended)) = self.last_result else {
            return Look::IDLE;
        };
        let alpha = exit_alpha((now - ended) as f32, 0.0);
        if alpha <= 0.0 {
            return Look::IDLE;
        }
        Look {
            result_alpha: alpha,
            ..Look::result(outcome, (now - started) as f32)
        }
    }

    /// The look of `state` for the control `id`, kept between frames.
    pub fn track(ctx: &Context, id: Id, state: ControlState, now: f64) -> Look {
        let id = id.with("state-visual");
        let visual = ctx
            .data(|data| data.get_temp::<StateVisual>(id))
            .unwrap_or(StateVisual::new(state, now))
            .advance(state, now);
        ctx.data_mut(|data| data.insert_temp(id, visual));
        visual.look(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pending_and_disabled_block_input() {
        let blocking = [ControlState::Pending, ControlState::Disabled];
        for state in [
            ControlState::Idle,
            ControlState::Pressed,
            ControlState::Focused,
            ControlState::Selected,
            ControlState::Pending,
            ControlState::Success,
            ControlState::Error,
            ControlState::Disabled,
        ] {
            assert_eq!(state.blocks_input(), blocking.contains(&state), "{state:?}");
        }
    }

    #[test]
    fn a_result_is_held_then_fades_and_is_gone() {
        let ctx = Context::default();
        let mut activity = Activity::default();
        let done = activity.start(&ctx, 0.0);
        assert_eq!(activity.look(0.3, 0.8).state(), ControlState::Pending);
        done.finish(ActionResult::Error(None));
        assert_eq!(activity.poll(1.0), Some(ActionResult::Error(None)));
        assert_eq!(activity.look(1.5, 0.8).state(), ControlState::Error);
        let fading = activity.look(2.0, 0.8);
        assert!(fading.result_alpha > 0.0 && fading.result_alpha < 1.0);
        assert_eq!(activity.look(2.4, 0.8), Look::IDLE);
    }

    #[test]
    fn the_spinner_hands_over_to_the_segment() {
        assert_eq!(Look::pending(0.4).handoff(), 0.0);
        assert_eq!(Look::pending(0.8).handoff(), 0.5);
        assert_eq!(Look::pending(1.2).handoff(), 1.0);
        assert_eq!(Look::IDLE.handoff(), 0.0);
    }

    #[test]
    fn a_repeated_start_keeps_the_hand_off_clock() {
        let ctx = Context::default();
        let mut activity = Activity::default();
        let _first = activity.start(&ctx, 0.0);
        let _second = activity.start(&ctx, 0.9);
        assert_eq!(activity.look(1.0, 0.8).pending, Some(1.0));
    }

    #[test]
    fn an_external_result_fades_after_it_ends_with_no_neutral_frame() {
        let visual = StateVisual::new(ControlState::Idle, 0.0)
            .advance(ControlState::Pending, 1.0)
            .advance(ControlState::Success, 2.0);
        assert_eq!(visual.look(2.5).state(), ControlState::Success);
        let after = visual.advance(ControlState::Idle, 3.0);
        let fading = after.look(3.0);
        assert_eq!(
            (fading.result, fading.result_alpha),
            (Some(Outcome::Success), 1.0)
        );
        assert!(after.look(3.25).result_alpha < 1.0);
        assert_eq!(after.look(3.6), Look::IDLE);
    }

    #[test]
    fn switching_between_results_changes_the_color_at_once() {
        let visual = StateVisual::new(ControlState::Success, 0.0).advance(ControlState::Error, 1.0);
        assert_eq!(visual.look(1.0).result, Some(Outcome::Error));
    }

    #[test]
    fn external_pending_counts_from_its_start() {
        let visual = StateVisual::new(ControlState::Idle, 0.0).advance(ControlState::Pending, 5.0);
        assert_eq!(visual.look(5.5).pending, Some(0.5));
    }

    #[test]
    fn only_a_request_or_a_result_moves() {
        assert!(!Look::IDLE.moves());
        assert!(Look::pending(0.0).moves());
        assert!(Look::result(Outcome::Error, 0.0).moves());
    }

    #[test]
    fn a_fading_result_no_longer_counts_as_its_state() {
        let fading = Look {
            result_alpha: 0.5,
            ..Look::result(Outcome::Success, 1.0)
        };
        assert_eq!(fading.state(), ControlState::Idle);
        let fading = Look {
            result_alpha: 0.5,
            ..Look::result(Outcome::Error, 1.0)
        };
        assert_eq!(fading.state(), ControlState::Idle);
    }

    #[test]
    fn pending_counts_seconds_since_the_start() {
        let ctx = Context::default();
        let mut activity = Activity::default();
        let _done = activity.start(&ctx, 1.0);
        assert_eq!(activity.look(1.5, result_hold()).pending, Some(0.5));
        let visual = StateVisual::new(ControlState::Pending, 2.0);
        assert_eq!(visual.look(2.25).pending, Some(0.25));
        let ended = StateVisual::new(ControlState::Success, 0.0).advance(ControlState::Idle, 1.0);
        let fading = ended.look(1.1);
        assert_eq!(fading.result, Some(Outcome::Success));
        assert!((fading.result_age - 1.1).abs() < 1e-6);
        assert!(fading.result_alpha > 0.0 && fading.result_alpha < 1.0);
    }

    #[test]
    fn a_component_holds_its_result_for_the_token() {
        assert_eq!(result_hold(), secs(durations::RESULT_HOLD_MS));
        assert!(result_hold() > 0.5);
    }
}
