use std::cell::Cell;
use std::rc::Rc;

use egui::accesskit::Role as AkRole;
use egui::{TextEdit, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::DARK;
use crate::core::icon::{Icon, icons};
use crate::core::units::BORDER;

/// What one frame of a test field reported.
#[derive(Clone, Copy, Default)]
struct Seen {
    state: Option<ControlState>,
    control: Option<Rect>,
    field: Option<Rect>,
}

fn harness(
    seen: Rc<Cell<Seen>>,
    make: impl Fn() -> Field<'static> + 'static,
) -> Harness<'static, String> {
    Harness::builder()
        .with_size(vec2(400.0, 200.0))
        .build_ui_state(
            move |ui, text: &mut String| {
                let shown = make().show(ui, |ui| {
                    let input = ui.add(TextEdit::singleline(text).desired_width(f32::INFINITY));
                    input.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Value"));
                    input
                });
                seen.set(Seen {
                    state: Some(shown.state),
                    control: Some(shown.control.rect),
                    field: Some(shown.rect),
                });
            },
            String::new(),
        )
}

#[test]
fn focusing_the_control_focuses_the_field() {
    let seen = Rc::new(Cell::new(Seen::default()));
    let mut harness = harness(Rc::clone(&seen), || Field::new().label("Name"));
    harness.run_steps(2);
    assert_eq!(seen.get().state, Some(ControlState::Idle));
    harness.get_by_role(AkRole::TextInput).click();
    harness.run_steps(2);
    assert_eq!(seen.get().state, Some(ControlState::Focused));
}

#[test]
fn an_external_state_wins_over_focus() {
    let seen = Rc::new(Cell::new(Seen::default()));
    let mut harness = harness(Rc::clone(&seen), || {
        Field::new().state(Some(ControlState::Pending))
    });
    harness.get_by_role(AkRole::TextInput).click();
    harness.run_steps(2);
    assert_eq!(seen.get().state, Some(ControlState::Pending));
}

#[test]
fn the_error_replaces_the_hint_and_is_an_alert() {
    let seen = Rc::new(Cell::new(Seen::default()));
    let harness = harness(seen, || {
        Field::new().hint("Optional").error(Some("Required"))
    });
    let error = harness.get_by_label("Required");
    assert_eq!(error.accesskit_node().role(), AkRole::Alert);
    assert!(harness.query_by_label("Optional").is_none());
}

#[test]
fn focus_shows_the_accent_outline_over_an_error() {
    let palette = DARK;
    let focused = outline(
        ControlState::Focused,
        true,
        FieldVariant::Outlined,
        &palette,
    );
    assert_eq!(focused.color, palette.accent);
    let idle = outline(ControlState::Idle, true, FieldVariant::Outlined, &palette);
    assert_eq!((idle.color, idle.width), (palette.error, BORDER));
}

#[test]
fn borderless_hides_the_resting_outline_but_keeps_an_error() {
    let palette = DARK;
    for state in [ControlState::Idle, ControlState::Disabled] {
        let plain = outline(state, false, FieldVariant::Borderless, &palette);
        assert_eq!(plain.width, 0.0);
        let error = outline(state, true, FieldVariant::Borderless, &palette);
        assert_eq!(error.color, palette.error);
    }
    let focused = outline(
        ControlState::Focused,
        false,
        FieldVariant::Borderless,
        &palette,
    );
    assert_eq!(focused.color, palette.accent);
}

#[test]
fn the_fill_follows_the_variant_and_disabled() {
    let palette = DARK;
    assert_eq!(
        fill(FieldVariant::Outlined, ControlState::Idle, &palette),
        palette.surface
    );
    assert_eq!(
        fill(FieldVariant::Outlined, ControlState::Disabled, &palette),
        palette.disabled_surface
    );
    assert_eq!(
        fill(FieldVariant::Borderless, ControlState::Disabled, &palette),
        Color32::TRANSPARENT
    );
}

fn control_offsets(make: impl Fn() -> Field<'static> + 'static) -> (f32, f32) {
    let seen = Rc::new(Cell::new(Seen::default()));
    let mut harness = harness(Rc::clone(&seen), make);
    harness.run_steps(3);
    let seen = seen.get();
    let (Some(control), Some(field)) = (seen.control, seen.field) else {
        return (f32::NAN, f32::NAN);
    };
    (
        control.left() - field.left(),
        field.right() - control.right(),
    )
}

#[test]
fn the_control_keeps_the_box_padding_without_slots() {
    let (left, right) = control_offsets(Field::new);
    assert_eq!((left, right), (du(dim::PAD_CARD), du(dim::PAD_CARD)));
    let (_, trailing) = control_offsets(|| Field::new().trailing(true));
    assert_eq!(trailing, 0.0);
}

#[test]
fn an_icon_slot_is_a_square_cell_and_a_custom_slot_is_flush() {
    let (left, right) = control_offsets(|| {
        Field::new()
            .prepend(Icon::system(&icons::SEARCH))
            .append(Slot::ui(|ui| {
                ui.allocate_exact_size(vec2(12.0, 4.0), Sense::hover());
            }))
    });
    assert_eq!(left, du(dim::ROW_STANDARD));
    assert_eq!(right, 12.0);
}

#[test]
fn a_text_affix_keeps_the_padding_towards_the_edge() {
    let (left, _) = control_offsets(|| Field::new().prepend("$"));
    let seen = Rc::new(Cell::new(0.0));
    let width = Rc::clone(&seen);
    let mut probe = Harness::new_ui(move |ui| {
        let theme = Theme::get(ui.ctx());
        width.set(
            affix_galley(ui, &theme, "$", FieldMetrics::default())
                .size()
                .x,
        );
    });
    probe.run();
    assert_eq!(left, du(dim::PAD_CARD) + seen.get() + du(dim::PAD_TIGHT));
}

#[test]
fn outer_slots_sit_a_gutter_away_from_the_box() {
    let after = Rc::new(Cell::new(Rect::NOTHING));
    let place = Rc::clone(&after);
    let seen = Rc::new(Cell::new(Seen::default()));
    let mut harness = harness(Rc::clone(&seen), move || {
        let place = Rc::clone(&place);
        Field::new().after(Slot::ui(move |ui| {
            place.set(ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover()).0);
        }))
    });
    harness.run_steps(3);
    let field = seen.get().field.unwrap_or(Rect::NOTHING);
    assert_eq!(after.get().left() - field.right(), du(dim::GUTTER));
    assert_eq!(
        after.get().right(),
        400.0 - 8.0,
        "the slot ends at the right edge"
    );
}
