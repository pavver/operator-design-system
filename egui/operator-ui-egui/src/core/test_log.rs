//! A logger for tests: it keeps every message, so a test can count the warnings it caused.

use std::sync::{Mutex, Once};

static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static INSTALL: Once = Once::new();

struct Recorder;

impl log::Log for Recorder {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(record.args().to_string());
        }
    }

    fn flush(&self) {}
}

/// Installs the recorder once for the test process.
pub fn install() {
    INSTALL.call_once(|| {
        let installed = log::set_logger(&Recorder);
        assert!(
            installed.is_ok(),
            "the recorder is the only logger of the test process"
        );
        log::set_max_level(log::LevelFilter::Warn);
    });
}

/// How many recorded messages contain `text`.
pub fn count(text: &str) -> usize {
    MESSAGES
        .lock()
        .map(|messages| messages.iter().filter(|m| m.contains(text)).count())
        .unwrap_or_default()
}
