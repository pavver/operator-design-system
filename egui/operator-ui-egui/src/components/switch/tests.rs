use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::ActionResult;

#[test]
fn the_thumb_parks_in_the_center_while_pending() {
    assert_eq!(thumb_target(false, true), 0.5);
    assert_eq!(thumb_target(true, false), 1.0);
    assert_eq!(thumb_target(false, false), 0.0);
}

#[test]
fn the_value_follows_the_backend() {
    let mut harness = Harness::new_ui_state(
        |ui, checked: &mut bool| {
            Switch::new(checked)
                .label("Wi-Fi")
                .on_toggle(|_, done| done.finish(ActionResult::Success))
                .show(ui);
        },
        false,
    );
    harness.run_steps(1);
    harness.get_by_label("Wi-Fi").click();
    harness.run_steps(2);
    assert!(*harness.state());
    let toggled = harness.get_by_label("Wi-Fi").accesskit_node().toggled();
    assert_eq!(toggled, Some(egui::accesskit::Toggled::True));
}

#[test]
fn an_external_state_replaces_the_own_one() {
    let mut harness = Harness::new_ui_state(
        |ui, checked: &mut bool| {
            Switch::new(checked)
                .label("Wi-Fi")
                .state(ControlState::Pending)
                .show(ui);
        },
        false,
    );
    harness.run_steps(1);
    harness.get_by_label("Wi-Fi").click();
    harness.run_steps(1);
    assert!(
        !*harness.state(),
        "an external state does not run the toggle"
    );
}
