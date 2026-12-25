//! The simulated backend of the gallery: forces the next result and sets the latency.

use std::thread;
use std::time::Duration;

use operator_ui_egui::{ActionResult, Completer};

/// Which result the next request gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Forced {
    Success,
    Error,
    #[default]
    Alternate,
}

/// The backend settings and the alternation counter.
#[derive(Debug)]
pub struct Backend {
    pub forced: Forced,
    pub latency_ms: u64,
    next_fails: bool,
}

impl Default for Backend {
    fn default() -> Self {
        Self {
            forced: Forced::default(),
            latency_ms: 1500,
            next_fails: false,
        }
    }
}

impl Backend {
    /// The result the next request gets.
    pub fn next_result(&mut self) -> ActionResult {
        let fails = match self.forced {
            Forced::Success => false,
            Forced::Error => true,
            Forced::Alternate => {
                self.next_fails = !self.next_fails;
                !self.next_fails
            }
        };
        if fails {
            ActionResult::Error(Some("simulated failure".into()))
        } else {
            ActionResult::Success
        }
    }

    /// Finishes `done` with the next result after the latency, on a worker thread.
    pub fn run(&mut self, done: Completer) {
        let result = self.next_result();
        let latency = Duration::from_millis(self.latency_ms);
        thread::spawn(move || {
            thread::sleep(latency);
            done.finish(result);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternate_starts_with_success_then_fails() {
        let mut backend = Backend::default();
        assert_eq!(backend.next_result(), ActionResult::Success);
        assert!(!backend.next_result().is_success());
        assert_eq!(backend.next_result(), ActionResult::Success);
    }

    #[test]
    fn a_forced_result_repeats() {
        let mut backend = Backend {
            forced: Forced::Error,
            ..Backend::default()
        };
        assert!(!backend.next_result().is_success());
        assert!(!backend.next_result().is_success());
    }
}
