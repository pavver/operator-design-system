use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::paint::tall_after;
use super::*;

#[test]
fn the_tall_layout_has_hysteresis() {
    assert!(!tall_after(false, 3));
    assert!(tall_after(false, 4));
    assert!(
        tall_after(true, 3),
        "a tall toast stays tall at three lines"
    );
    assert!(!tall_after(true, 2));
}

#[test]
fn at_most_three_toasts_stay_and_the_oldest_goes_first() {
    let mut toasts = Toasts::default();
    let ids: Vec<u64> = (0..4)
        .map(|n| toasts.message(Tone::Info, format!("n{n}")))
        .collect();
    assert_eq!(toasts.open(), ids[1..].to_vec());
}

#[test]
fn report_shows_only_failures() {
    let ctx = Context::default();
    let mut toasts = Toasts::default();
    assert_eq!(toasts.report(&ctx, &ActionResult::Success, "Save"), None);
    toasts.report(&ctx, &ActionResult::Error(Some("offline".into())), "Save");
    assert_eq!(
        toasts.items.first().map(|toast| toast.spec.text.as_str()),
        Some("Save failed: offline")
    );
}

#[test]
fn a_toast_waits_while_hovered_and_closes_when_its_time_is_up() {
    let mut toast = Toast {
        id: 0,
        spec: ToastSpec {
            tone: Tone::Success,
            text: String::new(),
            action: None,
            duration: None,
        },
        left: 1.0,
        born: Some(0.0),
        closing: None,
        tall: false,
    };
    toast.tick(true, 2.0, 3.0);
    assert_eq!(
        (toast.left, toast.closing),
        (1.0, None),
        "hovered, it keeps its time"
    );
    toast.tick(false, 1.0, 4.0);
    assert_eq!(toast.closing, Some(Some(4.0)));
}

#[test]
fn the_close_button_and_the_action_close_the_toast() {
    let mut harness = Harness::new_ui_state(
        |ui, toasts: &mut Toasts| {
            let acted = toasts.show(&ui.ctx().clone());
            if !acted.is_empty() {
                toasts.message(Tone::Info, "acted");
            }
        },
        Toasts::default(),
    );
    harness.state_mut().show_spec(ToastSpec {
        tone: Tone::Warning,
        text: "Deleted".into(),
        action: Some("Undo".into()),
        duration: None,
    });
    harness.run_steps(2);
    harness.get_by_label("UNDO").click();
    // A new toast needs a sizing frame and a first frame at zero opacity before it is seen.
    harness.run_steps(4);
    assert!(harness.query_by_label("acted").is_some());
    assert_eq!(harness.state().open().len(), 1);
    harness.get_by_label_contains("Dismiss").click();
    harness.run_steps(1);
    assert!(harness.state().open().is_empty());
}

#[test]
fn each_position_anchors_at_its_edge_and_grows_inward() {
    let area = Rect::from_min_max(pos2(10.0, 20.0), pos2(110.0, 220.0));
    let cases = [
        (ToastPosition::TopStart, pos2(10.0, 20.0), 1.0),
        (ToastPosition::TopCenter, pos2(60.0, 20.0), 1.0),
        (ToastPosition::TopEnd, pos2(110.0, 20.0), 1.0),
        (ToastPosition::BottomStart, pos2(10.0, 220.0), -1.0),
        (ToastPosition::BottomCenter, pos2(60.0, 220.0), -1.0),
        (ToastPosition::BottomEnd, pos2(110.0, 220.0), -1.0),
    ];
    for (position, point, down) in cases {
        assert_eq!(position.anchor(area), (point, down), "{position:?}");
    }
}
