use std::cell::RefCell;
use std::rc::Rc;

use egui::accesskit::Role as AkRole;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::{ActionResult, Completer};

/// The value, the commits the slider asked for and the completer of the running one.
#[derive(Default)]
struct Probe {
    value: f32,
    commits: Vec<f32>,
    finished: Vec<f32>,
    pending: Rc<RefCell<Option<Completer>>>,
    enabled: bool,
}

fn slider(value: f32) -> Harness<'static, Probe> {
    Harness::new_ui_state(
        |ui, probe: &mut Probe| {
            let slot = Rc::clone(&probe.pending);
            let commits = RefCell::new(Vec::new());
            let finished = RefCell::new(Vec::new());
            Slider::new(&mut probe.value)
                .range(0.0, 10.0)
                .step(1.0)
                .label("Volume")
                .enabled(probe.enabled)
                .on_commit(|value, done| {
                    commits.borrow_mut().push(value);
                    *slot.borrow_mut() = Some(done);
                })
                .on_change_finished(|value| finished.borrow_mut().push(value))
                .show(ui);
            probe.commits.extend(commits.take());
            probe.finished.extend(finished.take());
        },
        Probe {
            value,
            enabled: true,
            ..Probe::default()
        },
    )
}

/// Clicks the middle of the slider and lets the frames settle.
fn click(harness: &mut Harness<'_, Probe>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(2);
}

fn finish(harness: &mut Harness<'_, Probe>, result: ActionResult) {
    if let Some(done) = harness.state().pending.borrow_mut().take() {
        done.finish(result);
    }
    harness.run_steps(2);
}

#[test]
fn a_click_jumps_to_the_pointer_and_commits_on_release() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    click(&mut harness, "Volume");
    assert_eq!(harness.state().value, 5.0);
    assert_eq!(harness.state().commits, vec![5.0]);
    assert_eq!(harness.state().finished, vec![5.0]);
    finish(&mut harness, ActionResult::Success);
    assert_eq!(harness.state().value, 5.0);
}

#[test]
fn an_error_rolls_the_value_back() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    click(&mut harness, "Volume");
    finish(&mut harness, ActionResult::Error(None));
    assert_eq!(harness.state().value, 2.0);
    assert!(
        harness.query_by_label("Error").is_some(),
        "the name reports the error"
    );
}

#[test]
fn a_success_names_the_slider_after_it() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    click(&mut harness, "Volume");
    finish(&mut harness, ActionResult::Success);
    assert!(harness.query_by_label("Success").is_some());
}

#[test]
fn pending_ignores_input() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    click(&mut harness, "Volume");
    harness.get_by_label("Loading").click();
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().commits, vec![5.0], "no second request");
}

#[test]
fn arrow_keys_step_and_commit() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    harness.get_by_label("Volume").focus();
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(1);
    assert_eq!(harness.state().value, 3.0);
    assert_eq!(harness.state().commits, vec![3.0]);
}

#[test]
fn a_disabled_slider_ignores_the_pointer() {
    let mut harness = slider(2.0);
    harness.state_mut().enabled = false;
    harness.run_steps(1);
    click(&mut harness, "Volume");
    assert_eq!(harness.state().value, 2.0);
    assert!(
        harness
            .get_by_label("Volume")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn an_outside_change_becomes_the_committed_value() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    harness.state_mut().value = 7.0;
    harness.run_steps(1);
    click(&mut harness, "Volume");
    finish(&mut harness, ActionResult::Error(None));
    assert_eq!(
        harness.state().value,
        7.0,
        "rolls back to the outside value"
    );
}

#[test]
fn the_slider_reports_its_range_and_value() {
    let mut harness = slider(4.0);
    harness.run_steps(1);
    let node = harness.get_by_label("Volume");
    let node = node.accesskit_node();
    assert_eq!(node.role(), AkRole::Slider);
    assert_eq!(node.numeric_value(), Some(4.0));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(10.0));
}

#[test]
fn a_block_during_a_drag_restores_the_committed_value() {
    let mut harness = slider(2.0);
    harness.run_steps(1);
    let rect = harness
        .get_by_label("Volume")
        .accesskit_node()
        .bounding_box()
        .unwrap_or_default();
    let center = egui::pos2(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    );
    harness.event(egui::Event::PointerMoved(center));
    harness.event(egui::Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(2);
    assert_eq!(harness.state().value, 5.0, "the press moves the thumb");
    harness.state_mut().enabled = false;
    harness.run_steps(2);
    assert_eq!(harness.state().value, 2.0);
    assert!(
        harness.state().commits.is_empty(),
        "a cancelled drag commits nothing"
    );
}

#[test]
fn arrow_keys_keep_the_focus_on_the_slider() {
    let mut harness = Harness::new_ui_state(
        |ui, values: &mut [f32; 2]| {
            let [first, second] = values;
            Slider::new(first)
                .range(0.0, 10.0)
                .step(1.0)
                .label("First")
                .show(ui);
            Slider::new(second)
                .range(0.0, 10.0)
                .step(1.0)
                .label("Second")
                .show(ui);
        },
        [2.0, 2.0],
    );
    harness.run_steps(1);
    harness.get_by_label("First").focus();
    harness.run_steps(2);
    for _ in 0..2 {
        harness.key_press(egui::Key::ArrowDown);
        harness.run_steps(1);
    }
    assert_eq!(
        *harness.state(),
        [0.0, 2.0],
        "Down steps the first, not the one below"
    );
}
