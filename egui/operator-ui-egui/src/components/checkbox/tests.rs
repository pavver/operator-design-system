use std::cell::RefCell;
use std::rc::Rc;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::ActionResult;

fn toggled(harness: &Harness<'_, bool>) -> Option<egui::accesskit::Toggled> {
    harness.get_by_label("Notify").accesskit_node().toggled()
}

#[test]
fn a_plain_checkbox_flips_on_click() {
    let mut harness = Harness::new_ui_state(
        |ui, checked: &mut bool| {
            Checkbox::new(checked).text("Notify").show(ui);
        },
        false,
    );
    harness.run_steps(1);
    harness.get_by_label("Notify").click();
    harness.run_steps(1);
    assert!(*harness.state());
    assert_eq!(toggled(&harness), Some(egui::accesskit::Toggled::True));
}

#[test]
fn an_async_checkbox_commits_on_success_only() {
    let result = Rc::new(RefCell::new(ActionResult::Error(None)));
    let answer = Rc::clone(&result);
    let mut harness = Harness::new_ui_state(
        move |ui, checked: &mut bool| {
            let answer = answer.borrow().clone();
            Checkbox::new(checked)
                .text("Notify")
                .on_change(move |_, done| done.finish(answer))
                .show(ui);
        },
        false,
    );
    harness.run_steps(1);
    harness.get_by_label("Notify").click();
    harness.run_steps(2);
    assert!(!*harness.state(), "an error keeps the value");
    *result.borrow_mut() = ActionResult::Success;
    harness.run_steps(10);
    harness.get_by_label("Notify").click();
    harness.run_steps(2);
    assert!(*harness.state(), "a success commits it");
}

#[test]
fn a_disabled_checkbox_ignores_clicks() {
    let mut harness = Harness::new_ui_state(
        |ui, checked: &mut bool| {
            Checkbox::new(checked)
                .text("Notify")
                .enabled(false)
                .show(ui);
        },
        false,
    );
    harness.run_steps(1);
    harness.get_by_label("Notify").click();
    harness.run_steps(1);
    assert!(!*harness.state());
}
