use std::cell::Cell;
use std::rc::Rc;

use super::*;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

#[test]
fn the_bubble_sits_above_and_flips_below_without_room() {
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
    let anchor = Rect::from_min_size(pos2(90.0, 100.0), vec2(20.0, 10.0));
    let above = place(anchor, vec2(40.0, 20.0), 6.0, screen);
    assert_eq!(above.min, pos2(80.0, 74.0));
    let high = anchor.translate(vec2(0.0, -95.0));
    assert_eq!(
        place(high, vec2(40.0, 20.0), 6.0, screen).top(),
        high.bottom() + 6.0
    );
}

#[test]
fn the_bubble_is_clamped_to_the_screen() {
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
    let anchor = Rect::from_min_size(pos2(190.0, 100.0), vec2(10.0, 10.0));
    assert_eq!(place(anchor, vec2(40.0, 20.0), 6.0, screen).right(), 200.0);
}

fn harness(anchor_id: Rc<Cell<Option<Id>>>) -> Harness<'static> {
    Harness::builder()
        .with_size(vec2(300.0, 200.0))
        .build_ui(move |ui| {
            ui.add_space(80.0);
            let anchor = ui.button("anchor");
            anchor_id.set(Some(anchor.id));
            Tooltip::new("A hint").show(ui, &anchor);
        })
}

fn shown(harness: &Harness<'_>, anchor_id: &Rc<Cell<Option<Id>>>) -> bool {
    let id = anchor_id.get().map(|id| id.with("tooltip"));
    id.and_then(|id| harness.ctx.data(|data| data.get_temp::<Memory>(id)))
        .is_some_and(|memory| memory.rect.is_some())
}

#[test]
fn hover_opens_after_the_delay_and_a_press_closes_it() {
    let anchor_id = Rc::new(Cell::new(None));
    let mut harness = harness(Rc::clone(&anchor_id));
    harness.run_steps(1);
    let center = harness.get_by_label("anchor").rect().center();
    harness.hover_at(pos2(center.x, center.y));
    harness.run_steps(1);
    assert!(!shown(&harness, &anchor_id), "not before the delay");
    harness.run_steps(3);
    assert!(shown(&harness, &anchor_id), "open after the delay");
    harness.get_by_label("anchor").click();
    harness.run_steps(2);
    assert!(!shown(&harness, &anchor_id), "a click closes it");
}

#[test]
fn escape_dismisses_until_the_focus_leaves() {
    let mut memory = Memory::default();
    memory.track_focus(true, true);
    assert!(memory.dismissed);
    memory.track_focus(true, false);
    assert!(memory.dismissed);
    memory.track_focus(false, false);
    assert!(!memory.dismissed);
}
