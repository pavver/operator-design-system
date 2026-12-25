use egui::accesskit::Role as AkRole;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::number::parse_bounded;
use super::*;
use crate::components::field::{FieldProps, InputProps};

/// The value and how many commits the field reported.
#[derive(Default)]
struct Probe {
    value: Option<f64>,
    commits: usize,
}

fn number(value: Option<f64>, steppers: bool) -> Harness<'static, Probe> {
    Harness::new_ui_state(
        move |ui, probe: &mut Probe| {
            let response = NumberField::new(&mut probe.value)
                .label("Speed")
                .min(0.0)
                .max(10.0)
                .step(0.5)
                .unit("m/s")
                .steppers(steppers)
                .show(ui);
            probe.commits += usize::from(response.committed);
        },
        Probe { value, commits: 0 },
    )
}

fn input_text(harness: &Harness<'_, Probe>) -> Option<String> {
    harness
        .get_by_role_and_label(AkRole::TextInput, "Speed")
        .accesskit_node()
        .value()
}

fn type_in(harness: &mut Harness<'_, Probe>, text: &str) {
    harness
        .get_by_role_and_label(AkRole::TextInput, "Speed")
        .click();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(1);
    harness
        .get_by_role_and_label(AkRole::TextInput, "Speed")
        .type_text(text);
    harness.run_steps(1);
}

#[test]
fn enter_commits_a_parsed_value_and_reformats_it() {
    let mut harness = number(Some(1.0), false);
    harness.run_steps(1);
    type_in(&mut harness, "2,50");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().value, Some(2.5));
    assert_eq!(harness.state().commits, 1);
    assert_eq!(input_text(&harness).as_deref(), Some("2.5"));
}

#[test]
fn invalid_text_rolls_back_and_pulses_the_error() {
    let mut harness = number(Some(1.0), false);
    harness.run_steps(1);
    type_in(&mut harness, "42");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().value, Some(1.0), "out of bounds is invalid");
    assert_eq!(input_text(&harness).as_deref(), Some("1"));
    let node = harness.get_by_role_and_label(AkRole::TextInput, "Speed");
    assert!(node.accesskit_node().data().invalid().is_some());
    harness.run_steps(6);
    let node = harness.get_by_role_and_label(AkRole::TextInput, "Speed");
    assert!(
        !node.accesskit_node().data().invalid().is_some(),
        "the pulse ends"
    );
}

#[test]
fn escape_restores_the_text_without_committing() {
    let mut harness = number(Some(1.0), false);
    harness.run_steps(1);
    type_in(&mut harness, "3");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().value, Some(1.0));
    assert_eq!(harness.state().commits, 0);
    assert_eq!(input_text(&harness).as_deref(), Some("1"));
}

#[test]
fn arrows_step_within_the_bounds() {
    let mut harness = number(Some(9.6), false);
    harness.run_steps(1);
    harness
        .get_by_role_and_label(AkRole::TextInput, "Speed")
        .click();
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(1);
    assert_eq!(harness.state().value, Some(10.0));
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(1);
    assert_eq!(harness.state().value, Some(10.0), "the bound holds");
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    assert_eq!(harness.state().value, Some(9.5));
}

#[test]
fn steppers_step_and_turn_off_at_their_bound() {
    let mut harness = number(Some(9.5), true);
    harness.run_steps(1);
    harness.get_by_label("Increase").click();
    harness.run_steps(2);
    assert_eq!(harness.state().value, Some(10.0));
    assert_eq!(harness.state().commits, 1);
    assert!(
        harness
            .get_by_label("Increase")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        !harness
            .get_by_label("Decrease")
            .accesskit_node()
            .is_disabled()
    );
    harness.get_by_label("Decrease").click();
    harness.run_steps(2);
    assert_eq!(harness.state().value, Some(9.5));
}

#[test]
fn the_input_texts_and_props_reach_the_field() {
    let mut harness = Harness::new_ui(|ui| {
        let mut value = None;
        NumberField::new(&mut value)
            .allow_empty(true)
            .aria_label("Rate")
            .placeholder("Any rate")
            .show(ui);
        let mut parsed = 3;
        ParsedField::new(&mut parsed, |v: &i32| v.to_string(), |t| t.parse().ok())
            .label("Count")
            .show(ui);
    });
    harness.run_steps(1);
    let rate = harness.get_by_role_and_label(AkRole::TextInput, "Rate");
    assert_eq!(rate.accesskit_node().placeholder(), Some("Any rate"));
    harness.get_by_role_and_label(AkRole::TextInput, "Count");
}

#[test]
fn an_external_value_shows_while_the_field_is_unfocused() {
    let mut harness = number(Some(1.0), false);
    harness.run_steps(1);
    harness.state_mut().value = Some(4.0);
    harness.run_steps(1);
    assert_eq!(input_text(&harness).as_deref(), Some("4"));
}

#[test]
fn a_parsed_field_steps_its_own_type() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut i32| {
            ParsedField::new(value, |v| v.to_string(), |t| t.trim().parse().ok())
                .on_step(|v, delta| v + 10 * delta)
                .show(ui);
        },
        5,
    );
    harness.run_steps(1);
    harness.get_by_label("Value").click();
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    assert_eq!(*harness.state(), -5);
}

#[test]
fn bounded_parsing_accepts_empty_only_when_allowed() {
    assert_eq!(parse_bounded(" ", None, None, true), Some(None));
    assert_eq!(parse_bounded("", None, None, false), None);
    assert_eq!(parse_bounded("5", Some(0.0), Some(4.0), false), None);
    assert_eq!(parse_bounded("-1", Some(0.0), None, false), None);
    assert_eq!(
        parse_bounded("4", Some(0.0), Some(4.0), false),
        Some(Some(4.0))
    );
}

#[test]
fn an_error_marks_the_input_invalid() {
    let mut harness = Harness::new_ui(|ui| {
        let mut value = Some(1.0);
        NumberField::new(&mut value)
            .label("Speed")
            .error(Some("Too fast"))
            .show(ui);
    });
    harness.run_steps(1);
    let input = harness.get_by_role_and_label(AkRole::TextInput, "Speed");
    assert!(input.accesskit_node().data().invalid().is_some());
}
