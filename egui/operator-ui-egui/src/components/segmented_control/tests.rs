use std::sync::mpsc::channel;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::ActionResult;

const ITEMS: [SegmentItem<'static>; 3] = [
    SegmentItem::text("Auto"),
    SegmentItem::text("Day"),
    SegmentItem::text("Night"),
];

fn selected_tab(harness: &Harness<'_, usize>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_selected() == Some(true)
}

#[test]
fn a_click_selects_at_once_without_an_action() {
    let mut harness = Harness::new_ui_state(
        |ui, selected: &mut usize| {
            SegmentedControl::new(&ITEMS, selected).show(ui);
        },
        0,
    );
    harness.run_steps(1);
    harness.get_by_label("Night").click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), 2);
    assert!(selected_tab(&harness, "Night"));
}

#[test]
fn the_async_variant_commits_on_success_and_rolls_back_on_error() {
    let (sender, completers) = channel();
    let mut harness = Harness::new_ui_state(
        move |ui, selected: &mut usize| {
            let sender = sender.clone();
            SegmentedControl::new(&ITEMS, selected)
                .on_select(move |_, done| assert!(sender.send(done).is_ok()))
                .show(ui);
        },
        0,
    );
    harness.run_steps(1);
    harness.get_by_label("Day").click();
    harness.run_steps(1);
    assert_eq!(*harness.state(), 0, "no optimistic update");
    harness.get_by_label("Night").click();
    harness.run_steps(1);
    let running: Vec<_> = completers.try_iter().collect();
    assert_eq!(running.len(), 1, "pending blocks input");
    for done in running {
        done.finish(ActionResult::Error(None));
    }
    harness.run_steps(1);
    assert_eq!(*harness.state(), 0, "an error keeps the previous item");
    harness.run_steps(8);
    harness.get_by_label("Day").click();
    harness.run_steps(1);
    for done in completers.try_iter() {
        done.finish(ActionResult::Success);
    }
    harness.run_steps(1);
    assert_eq!(*harness.state(), 1);
}

#[test]
fn a_disabled_control_ignores_clicks() {
    let mut harness = Harness::new_ui_state(
        |ui, selected: &mut usize| {
            SegmentedControl::new(&ITEMS, selected)
                .enabled(false)
                .show(ui);
        },
        0,
    );
    harness.run_steps(1);
    harness.get_by_label("Day").click();
    harness.run_steps(1);
    assert_eq!(*harness.state(), 0);
}

#[test]
fn an_icon_only_segment_is_named_after_its_icon() {
    let mut harness = Harness::new_ui_state(
        |ui, selected: &mut usize| {
            let items = [
                SegmentItem::icon(Icon::system(&crate::icons::LIGHT_MODE)),
                SegmentItem::icon(Icon::system(&crate::icons::DARK_MODE)),
            ];
            SegmentedControl::new(&items, selected).show(ui);
        },
        0,
    );
    harness.run_steps(2);
    harness.get_by_label(crate::icons::DARK_MODE.name).click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), 1);
}

#[test]
fn an_error_fades_out_over_its_own_longer_hold() {
    let ctx = egui::Context::default();
    let mut activity = Activity::default();
    activity.start(&ctx, 0.0).finish(ActionResult::Error(None));
    assert!(activity.poll(0.0).is_some());
    let late = request_look(&activity, f64::from(ERROR_HOLD) + 0.45);
    assert_eq!(
        late.result,
        Some(Outcome::Error),
        "still fading after the success hold ends"
    );
}
