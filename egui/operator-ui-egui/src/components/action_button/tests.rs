use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::{ActionResult, Completer};

/// A harness with one button whose completers land in the returned receiver.
fn harness(variant: ButtonVariant) -> (Harness<'static>, Receiver<Completer>) {
    let (sender, receiver) = channel();
    let harness = Harness::builder()
        .with_size(vec2(300.0, 100.0))
        .build_ui(move |ui| {
            let sender = sender.clone();
            ActionButton::new("Save")
                .variant(variant)
                .on_click(move |(), done| {
                    assert!(sender.send(done).is_ok());
                })
                .show(ui);
        });
    (harness, receiver)
}

#[test]
fn a_click_runs_the_action_and_pending_ignores_more_clicks() {
    let (mut harness, completers) = harness(ButtonVariant::Standard);
    harness.run_steps(1);
    harness.get_by_label("Save").click();
    harness.run_steps(1);
    // Held, not dropped: a dropped completer reports an error and ends the request.
    let running: Vec<Completer> = completers.try_iter().collect();
    assert_eq!(running.len(), 1);
    harness.get_by_label("Loading").click();
    harness.run_steps(1);
    assert_eq!(completers.try_iter().count(), 0, "pending blocks input");
    drop(running);
}

#[test]
fn the_result_shows_then_the_label_returns() {
    let (mut harness, completers) = harness(ButtonVariant::Standard);
    harness.run_steps(1);
    harness.get_by_label("Save").click();
    harness.run_steps(1);
    let done = completers.try_recv();
    assert!(done.is_ok());
    if let Ok(done) = done {
        done.finish(ActionResult::Error(Some("offline".into())));
    }
    harness.run_steps(1);
    assert!(harness.query_by_label("Error").is_some());
    harness.run_steps(8);
    assert!(
        harness.query_by_label("Save").is_some(),
        "after hold and fade"
    );
}

#[test]
fn a_danger_button_ignores_clicks_during_its_result() {
    let (mut harness, completers) = harness(ButtonVariant::Danger);
    harness.run_steps(1);
    harness.get_by_label("Save").click();
    harness.run_steps(1);
    if let Ok(done) = completers.try_recv() {
        done.finish(ActionResult::Success);
    }
    harness.run_steps(1);
    harness.get_by_label("Success").click();
    harness.run_steps(1);
    assert_eq!(completers.try_iter().count(), 0);
}

#[test]
fn a_disabled_button_does_not_run() {
    let ran = Rc::new(RefCell::new(0));
    let counter = Rc::clone(&ran);
    let mut harness = Harness::new_ui(move |ui| {
        let counter = Rc::clone(&counter);
        ActionButton::new("Off")
            .enabled(false)
            .on_click(move |(), done| {
                *counter.borrow_mut() += 1;
                done.finish(ActionResult::Success);
            })
            .show(ui);
    });
    harness.run_steps(1);
    let node = harness.get_by_label("Off");
    assert!(node.accesskit_node().is_disabled());
    node.click();
    harness.run_steps(1);
    assert_eq!(*ran.borrow(), 0);
}

#[test]
fn a_link_opens_its_url_instead_of_running() {
    let mut harness = Harness::new_ui(|ui| {
        ActionButton::new("Docs")
            .href("https://example.org", true)
            .show(ui);
    });
    harness.run_steps(1);
    harness.get_by_label("Docs").click();
    harness.step();
    let opened = harness.output().platform_output.commands.iter().any(|command| {
        matches!(command, egui::OutputCommand::OpenUrl(url) if url.url == "https://example.org" && url.new_tab)
    });
    assert!(opened);
}

#[test]
fn a_disabled_link_opens_nothing() {
    let mut harness = Harness::new_ui(|ui| {
        ActionButton::new("Docs")
            .href("https://example.org", true)
            .enabled(false)
            .show(ui);
    });
    harness.run_steps(1);
    harness.get_by_label("Docs").click();
    harness.step();
    let commands = &harness.output().platform_output.commands;
    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, egui::OutputCommand::OpenUrl(_)))
    );
}

#[test]
fn only_a_button_that_takes_a_click_shows_the_pointing_hand() {
    for (enabled, loading, hand) in [
        (true, false, true),
        (false, false, false),
        (true, true, false),
    ] {
        let mut harness = Harness::new_ui(move |ui| {
            ActionButton::new("Save")
                .enabled(enabled)
                .state(if loading {
                    crate::ControlState::Pending
                } else {
                    crate::ControlState::Idle
                })
                .show(ui);
        });
        harness.run_steps(1);
        harness
            .get_by_label_contains(if loading { "Loading" } else { "Save" })
            .hover();
        harness.run_steps(1);
        let cursor = harness.output().platform_output.cursor_icon;
        assert_eq!(
            cursor == egui::CursorIcon::PointingHand,
            hand,
            "{enabled} {loading}"
        );
    }
}
