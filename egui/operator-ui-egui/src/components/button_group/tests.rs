use std::sync::mpsc::channel;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::Completer;
use crate::components::action_button::ActionButton;
use crate::components::icon_button::IconButton;
use crate::core::button::ButtonProps;
use crate::icons;

#[test]
fn while_one_button_runs_the_others_wait() {
    let (sender, completers) = channel::<Completer>();
    let mut harness = Harness::new_ui(move |ui| {
        ButtonGroup::new("edit").show(ui, |ui| {
            let sender = sender.clone();
            ActionButton::new("Save")
                .on_click(move |(), done| assert!(sender.send(done).is_ok()))
                .show(ui);
            ActionButton::new("Undo").show(ui);
        });
    });
    harness.run_steps(1);
    harness.get_by_label("Save").click();
    harness.run_steps(2);
    let running: Vec<Completer> = completers.try_iter().collect();
    assert_eq!(running.len(), 1);
    assert!(harness.get_by_label("Undo").accesskit_node().is_disabled());
    drop(running);
    harness.run_steps(2);
    assert!(!harness.get_by_label("Undo").accesskit_node().is_disabled());
}

#[test]
fn enabled_switches_every_button() {
    let mut harness = Harness::new_ui(|ui| {
        ButtonGroup::new("off").enabled(false).show(ui, |ui| {
            ActionButton::new("One").show(ui);
            IconButton::new(&icons::ADD, "Two").show(ui);
        });
    });
    harness.run_steps(1);
    assert!(harness.get_by_label("One").accesskit_node().is_disabled());
    assert!(harness.get_by_label("Two").accesskit_node().is_disabled());
}

#[test]
fn an_icon_button_takes_the_text_button_height() {
    let mut harness = Harness::new_ui(|ui| {
        ButtonGroup::new("row").show(ui, |ui| {
            ActionButton::new("Text").show(ui);
            IconButton::new(&icons::ADD, "Icon").show(ui);
        });
    });
    harness.run_steps(3);
    let text = harness.get_by_label("Text").rect();
    let icon = harness.get_by_label("Icon").rect();
    assert_eq!(text.height(), icon.height());
    assert_eq!(icon.width(), icon.height(), "it stays square");
}
