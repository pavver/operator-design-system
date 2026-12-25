use std::sync::mpsc::channel;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::{ActionResult, Completer, icons};

#[test]
fn an_async_click_is_pending_until_its_result() {
    let (sender, completers) = channel::<Completer>();
    let mut harness = Harness::new_ui(move |ui| {
        let sender = sender.clone();
        IconButton::new(&icons::REFRESH, "Reload")
            .on_click(move |(), done| assert!(sender.send(done).is_ok()))
            .show(ui);
    });
    harness.run_steps(1);
    harness.get_by_label("Reload").click();
    harness.run_steps(1);
    assert!(harness.query_by_label("Loading").is_some());
    if let Ok(done) = completers.try_recv() {
        done.finish(ActionResult::Success);
    }
    harness.run_steps(1);
    assert!(harness.query_by_label("Success").is_some());
}

#[test]
fn loading_forces_pending_and_selected_is_reported() {
    let mut harness = Harness::new_ui(|ui| {
        IconButton::new(&icons::SAVE, "Save").loading(true).show(ui);
        IconButton::new(&icons::EDIT, "Edit")
            .selected(true)
            .show(ui);
    });
    harness.run_steps(1);
    assert!(harness.query_by_label("Loading").is_some());
    let edit = harness.get_by_label("Edit").accesskit_node().toggled();
    assert_eq!(edit, Some(egui::accesskit::Toggled::True));
}

#[test]
fn the_label_follows_the_locale_when_not_given() {
    let mut harness = Harness::new_ui(|ui| {
        let theme = Theme {
            locale: crate::Locale::Uk,
            ..Theme::default()
        };
        crate::apply(ui.ctx(), &theme);
        IconButton {
            label: None,
            ..IconButton::new(&icons::ADD, "")
        }
        .show(ui);
    });
    harness.run_steps(1);
    assert!(harness.query_by_label("Дія").is_some());
}
