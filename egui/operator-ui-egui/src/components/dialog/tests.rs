use std::sync::mpsc::channel;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::ActionResult;

#[test]
fn the_width_follows_the_clamp_model() {
    assert_eq!(dialog_width(1000.0, 300.0, 560.0), 560.0);
    assert_eq!(dialog_width(400.0, 300.0, 560.0), 360.0);
    assert_eq!(
        dialog_width(250.0, 300.0, 560.0),
        250.0,
        "never wider than the viewport"
    );
}

#[test]
fn buttons_stay_locked_until_300_ms_after_an_error_hold() {
    assert!(locked(&Look::pending(0.1)));
    assert!(locked(&Look::result(Outcome::Error, 0.7)));
    assert!(!locked(&Look::result(Outcome::Error, 0.9)));
    assert!(locked(&Look::result(Outcome::Success, 0.1)));
}

fn dialog_harness(sender: std::sync::mpsc::Sender<Completer>) -> Harness<'static, bool> {
    Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .build_ui_state(
            move |ui, open: &mut bool| {
                let sender = sender.clone();
                Dialog::new("rename", "Rename")
                    .on_confirm(move |(), done| assert!(sender.send(done).is_ok()))
                    .show(
                        &ui.ctx().clone(),
                        open,
                        |ui| {
                            ui.label("Body");
                        },
                        |_| {},
                    );
            },
            true,
        )
}

#[test]
fn a_success_closes_the_dialog_after_its_hold() {
    let (sender, completers) = channel();
    let mut harness = dialog_harness(sender);
    harness.run_steps(2);
    harness.get_by_label("OK").click();
    harness.run_steps(2);
    let running: Vec<Completer> = completers.try_iter().collect();
    assert!(
        harness
            .get_by_label("Cancel")
            .accesskit_node()
            .is_disabled(),
        "cancel waits while pending"
    );
    harness.key_press(egui::Key::Escape);
    harness.run_steps(1);
    assert!(*harness.state(), "Escape waits while pending");
    for done in running {
        done.finish(ActionResult::Success);
    }
    harness.run_steps(1);
    assert!(*harness.state(), "the success shows before it closes");
    harness.run_steps(3);
    assert!(!*harness.state());
}

#[test]
fn an_error_keeps_it_open_and_cancel_closes_it() {
    let (sender, completers) = channel();
    let mut harness = dialog_harness(sender);
    harness.run_steps(2);
    harness.get_by_label("OK").click();
    harness.run_steps(1);
    for done in completers.try_iter() {
        done.finish(ActionResult::Error(None));
    }
    harness.run_steps(6);
    assert!(*harness.state(), "an error keeps the dialog open");
    harness.get_by_label("Cancel").click();
    harness.run_steps(1);
    assert!(!*harness.state());
}

#[test]
fn the_open_flag_drives_the_entrance_and_the_exit() {
    let enter = f64::from(secs(durations::DIALOG_ENTER_MS));
    assert_eq!(Memory::default().follow(false, 1.0).progress(1.0), None);
    let opened = Memory::default().follow(true, 1.0);
    assert_eq!(opened.progress(1.0), Some(0.0));
    let half = opened.progress(1.0 + enter / 2.0).unwrap_or_default();
    assert!(half > 0.1 && half < 0.9, "{half}");
    assert_eq!(
        opened.clone().follow(true, 2.0).progress(1.0 + enter),
        Some(1.0)
    );
    let closing = opened.follow(false, 2.0);
    assert_eq!(closing.progress(2.0), Some(1.0));
    let leaving = closing.progress(2.0 + enter / 2.0).unwrap_or_default();
    assert!(leaving > 0.1 && leaving < 0.9, "{leaving}");
    assert_eq!(closing.progress(2.0 + enter), None);
    let reopened = closing.follow(true, 2.1);
    assert_eq!(reopened.progress(2.1), Some(0.0));
}
