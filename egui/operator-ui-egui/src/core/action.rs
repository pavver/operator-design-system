//! Async actions without an async runtime: a component hands its action a [`Completer`], the
//! action finishes it from any thread, and the component reads the result on a later frame.
//! A [`JobToken`] drops the results of superseded requests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use egui::Context;

/// Outcome of an asynchronous control action; an error may carry a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionResult {
    Success,
    Error(Option<String>),
}

impl ActionResult {
    pub const fn is_success(&self) -> bool {
        matches!(self, Self::Success)
    }

    pub const fn outcome(&self) -> Outcome {
        match self {
            Self::Success => Outcome::Success,
            Self::Error(_) => Outcome::Error,
        }
    }
}

/// Which way a request ended, without its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Success,
    Error,
}

/// Monotonic token: starting a job makes every earlier job stale.
#[derive(Clone, Debug, Default)]
pub struct JobToken(Arc<AtomicU64>);

impl JobToken {
    /// Starts a new job and returns its id.
    pub fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn is_current(&self, id: u64) -> bool {
        self.0.load(Ordering::SeqCst) == id
    }
}

/// Where a completer leaves the result of its job for the component.
type Mailbox = Arc<Mutex<Option<(u64, ActionResult)>>>;

/// The handle an action finishes. Dropping it unfinished reports an error, so a control can never
/// stay pending because an action forgot its result.
pub struct Completer {
    job: JobToken,
    id: u64,
    mailbox: Mailbox,
    ctx: Context,
    sent: bool,
}

impl Completer {
    /// Reports the result; a result of a superseded job is dropped.
    pub fn finish(mut self, result: ActionResult) {
        self.send(result);
    }

    fn send(&mut self, result: ActionResult) {
        self.sent = true;
        // A poisoned lock still holds a valid slot: the writer only ever replaces the whole value.
        let mut slot = self.mailbox.lock().unwrap_or_else(PoisonError::into_inner);
        // Checked under the lock, so a stale job can never overwrite a newer job's result.
        if !self.job.is_current(self.id) {
            return;
        }
        *slot = Some((self.id, result));
        drop(slot);
        self.ctx.request_repaint();
    }
}

impl Drop for Completer {
    fn drop(&mut self) {
        if !self.sent {
            self.send(ActionResult::Error(None));
        }
    }
}

/// The requests of one control: starts jobs and collects the result of the current one.
#[derive(Clone, Debug, Default)]
pub struct Requests {
    job: JobToken,
    mailbox: Mailbox,
}

impl Requests {
    /// Starts a request, superseding any running one.
    pub fn start(&self, ctx: &Context) -> Completer {
        Completer {
            id: self.job.next(),
            job: self.job.clone(),
            mailbox: Arc::clone(&self.mailbox),
            ctx: ctx.clone(),
            sent: false,
        }
    }

    /// The result of the current request, once, when it has arrived.
    pub fn take(&self) -> Option<ActionResult> {
        let mut slot = self.mailbox.lock().unwrap_or_else(PoisonError::into_inner);
        match slot.take() {
            Some((id, result)) if self.job.is_current(id) => Some(result),
            _ => None,
        }
    }
}

/// An action a component runs with the value the user requested.
pub type Action<'a, T> = Box<dyn FnOnce(T, Completer) + 'a>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_job_makes_the_older_stale() {
        let token = JobToken::default();
        let first = token.next();
        let second = token.next();
        assert!(!token.is_current(first) && token.is_current(second));
    }

    #[test]
    fn a_result_arrives_once() {
        let ctx = Context::default();
        let requests = Requests::default();
        requests.start(&ctx).finish(ActionResult::Success);
        assert_eq!(requests.take(), Some(ActionResult::Success));
        assert_eq!(requests.take(), None);
    }

    #[test]
    fn a_superseded_result_is_ignored() {
        let ctx = Context::default();
        let requests = Requests::default();
        let old = requests.start(&ctx);
        let new = requests.start(&ctx);
        old.finish(ActionResult::Error(Some("late".into())));
        assert_eq!(requests.take(), None);
        new.finish(ActionResult::Success);
        assert_eq!(requests.take(), Some(ActionResult::Success));
    }

    #[test]
    fn a_dropped_completer_reports_an_error() {
        let ctx = Context::default();
        let requests = Requests::default();
        drop(requests.start(&ctx));
        assert_eq!(requests.take(), Some(ActionResult::Error(None)));
    }

    #[test]
    fn a_result_can_come_from_another_thread() {
        let ctx = Context::default();
        let requests = Requests::default();
        let done = requests.start(&ctx);
        let worker = std::thread::spawn(move || done.finish(ActionResult::Success));
        assert!(worker.join().is_ok());
        assert_eq!(requests.take(), Some(ActionResult::Success));
    }

    #[test]
    fn a_result_left_before_a_newer_start_is_dropped() {
        let ctx = Context::default();
        let requests = Requests::default();
        requests.start(&ctx).finish(ActionResult::Success);
        let _newer = requests.start(&ctx);
        assert_eq!(requests.take(), None);
    }
}
