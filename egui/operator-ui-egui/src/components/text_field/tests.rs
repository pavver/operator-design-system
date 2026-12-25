use std::cell::RefCell;
use std::rc::Rc;

use egui::accesskit::Role as AkRole;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::ActionResult;

/// The value, the results the handler hands out and the values it saved.
#[derive(Default)]
struct Backend {
    value: String,
    fails: bool,
    saved: Vec<String>,
}

fn field(backend: Backend) -> Harness<'static, Backend> {
    Harness::new_ui_state(
        |ui, backend: &mut Backend| {
            let fails = backend.fails;
            let saved = Rc::new(RefCell::new(None));
            let sink = Rc::clone(&saved);
            TextField::new(&mut backend.value)
                .label("Name")
                .on_save(move |value, done| {
                    *sink.borrow_mut() = Some(value);
                    done.finish(if fails {
                        ActionResult::Error(None)
                    } else {
                        ActionResult::Success
                    });
                })
                .show(ui);
            backend.saved.extend(saved.borrow_mut().take());
        },
        backend,
    )
}

/// Focuses the input, types `text` and lets the frames settle.
fn type_into(harness: &mut Harness<'_, Backend>, text: &str) {
    harness
        .get_by_role_and_label(AkRole::TextInput, "Name")
        .click();
    harness.run_steps(1);
    harness
        .get_by_role_and_label(AkRole::TextInput, "Name")
        .type_text(text);
    harness.run_steps(2);
}

fn save_shown(harness: &Harness<'_, Backend>) -> bool {
    harness.query_by_label("SAVE").is_some()
}

#[test]
fn editing_shows_the_save_button_and_a_success_hides_it() {
    let mut harness = field(Backend {
        value: "Pump".into(),
        ..Backend::default()
    });
    harness.run_steps(2);
    assert!(!save_shown(&harness));
    type_into(&mut harness, " 2");
    assert!(save_shown(&harness));
    harness.get_by_label("SAVE").click();
    harness.run_steps(2);
    assert_eq!(harness.state().saved, vec!["Pump 2".to_owned()]);
    harness.run_steps(4);
    assert!(!save_shown(&harness), "the button hides after the success");
    harness
        .get_by_role_and_label(AkRole::TextInput, "Name")
        .type_text("x");
    harness.run_steps(2);
    assert_eq!(harness.state().value, "Pump 2x");
    assert!(save_shown(&harness), "the saved value is the new baseline");
}

#[test]
fn enter_saves_and_an_error_keeps_the_button() {
    let mut harness = field(Backend {
        value: "A".into(),
        fails: true,
        ..Backend::default()
    });
    harness.run_steps(1);
    type_into(&mut harness, "B");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().saved, vec!["AB".to_owned()]);
    harness.run_steps(8);
    assert!(save_shown(&harness));
}

#[test]
fn pressing_save_keeps_the_input_focused() {
    let mut harness = field(Backend {
        value: "A".into(),
        ..Backend::default()
    });
    harness.run_steps(1);
    type_into(&mut harness, "B");
    harness.get_by_label("SAVE").click();
    harness.run_steps(2);
    assert!(
        harness
            .get_by_role_and_label(AkRole::TextInput, "Name")
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn the_reveal_toggle_unmasks_a_password() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut String| {
            TextField::new(value).password(true).show(ui);
        },
        "secret".to_owned(),
    );
    harness.run_steps(1);
    assert_eq!(
        harness.get_by_label("Text").accesskit_node().role(),
        AkRole::PasswordInput
    );
    harness.get_by_label("Show password").click();
    harness.run_steps(2);
    assert_eq!(
        harness.get_by_label("Text").accesskit_node().role(),
        AkRole::TextInput
    );
    assert!(harness.query_by_label("Hide password").is_some());
}

#[test]
fn an_external_pending_state_blocks_saving() {
    let mut harness = Harness::new_ui_state(
        |ui, (value, saves): &mut (String, usize)| {
            TextField::new(value)
                .initial_value("A")
                .state(Some(ControlState::Pending))
                .on_save(|_, done| done.finish(ActionResult::Success))
                .show(ui);
            *saves += 0;
        },
        ("AB".to_owned(), 0),
    );
    harness.run_steps(2);
    assert!(harness.query_by_label("SAVE").is_some());
    let disabled = harness.get_by_label("SAVE").accesskit_node().is_disabled();
    assert!(
        disabled,
        "the save button is off while pending from outside"
    );
}

/// The height of the painted value of a text field whose font size is `font_size` TU.
fn value_height(font_size: Option<f32>) -> f32 {
    let mut harness = Harness::new_ui(move |ui| {
        let mut value = "Pump".to_owned();
        let mut metrics = crate::components::field::FieldMetrics::default();
        if let Some(size) = font_size {
            metrics.font_size = Metric::set(size);
        }
        TextField::new(&mut value)
            .label("Name")
            .metrics(metrics)
            .show(ui);
    });
    harness.run_steps(1);
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == "Pump" => Some(text.galley.size().y),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn the_font_size_metric_sizes_the_input_text() {
    let (big, normal) = (value_height(Some(32.0)), value_height(None));
    assert!(normal > 0.0, "the value is painted");
    assert!(big > normal * 1.5, "{big} vs {normal}");
}

#[test]
fn an_aria_label_and_a_placeholder_reach_the_input() {
    let mut harness = Harness::new_ui(|ui| {
        let mut value = String::new();
        TextField::new(&mut value)
            .aria_label("Key")
            .placeholder("Paste the key")
            .show(ui);
    });
    harness.run_steps(1);
    let input = harness.get_by_role_and_label(AkRole::TextInput, "Key");
    assert_eq!(input.accesskit_node().placeholder(), Some("Paste the key"));
}
