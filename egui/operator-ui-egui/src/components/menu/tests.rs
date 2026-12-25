use egui::{Key, Pos2, Rect, Role, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::components::popover::Transition;
use crate::core::icon::icons;

fn sample_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("copy", "Copy")
            .icon(&icons::CONTENT_COPY)
            .shortcut("Ctrl+C"),
        MenuItem::new("disabled", "Disabled").disabled(),
        MenuItem::new("export", "Export").submenu(vec![
            MenuItem::new("csv", "CSV"),
            MenuItem::new("json", "JSON"),
        ]),
        MenuItem::new("delete", "Delete")
            .icon(&icons::DELETE)
            .danger()
            .separated(),
    ]
}

struct MenuState {
    open: bool,
    picked: Option<String>,
    items: Vec<MenuItem>,
}

fn menu_harness(id: &'static str) -> Harness<'static, MenuState> {
    Harness::builder()
        .with_size(vec2(600.0, 400.0))
        .build_ui_state(
            move |ui, state: &mut MenuState| {
                let anchor =
                    MenuAnchor::Below(Rect::from_min_size(pos2(200.0, 20.0), vec2(32.0, 32.0)));
                if let Some(picked) = Menu::new(id, &state.items)
                    .anchor(anchor)
                    .enter(Transition::NONE)
                    .show(&ui.ctx().clone(), &mut state.open)
                {
                    state.picked = Some(picked);
                }
            },
            MenuState {
                open: true,
                picked: None,
                items: sample_items(),
            },
        )
}

fn send_secondary_click<S>(harness: &mut Harness<'_, S>, pos: Pos2) {
    for pressed in [true, false] {
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(1);
    }
}

#[test]
fn keyboard_navigates_skips_disabled_and_activates() {
    let mut harness = menu_harness("kbd");
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::Menu, "Menu")
            .is_some()
    );
    assert!(
        harness
            .get_by_role_and_label(Role::MenuItem, "Disabled")
            .accesskit_node()
            .is_disabled()
    );

    // Focus starts on "Copy"; Down skips "Disabled" to "Export"; Down goes to "Delete".
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked.as_deref(), Some("delete"));
    assert!(!harness.state().open);
}

#[test]
fn space_key_activates_the_focused_item() {
    let mut harness = menu_harness("space");
    harness.run_steps(3);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().picked.as_deref(), Some("copy"));
    assert!(!harness.state().open);
}

#[test]
fn submenu_opens_with_arrow_right_closes_with_arrow_left_and_picks() {
    let mut harness = menu_harness("sub");
    harness.run_steps(3);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::MenuItem, "CSV")
            .is_some()
    );

    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    assert!(
        harness
            .query_by_role_and_label(Role::MenuItem, "CSV")
            .is_none()
    );
    assert!(harness.state().open);

    harness.key_press(Key::ArrowRight);
    harness.run_steps(3);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked.as_deref(), Some("json"));
    assert!(!harness.state().open);
}

#[test]
fn menu_button_toggles_and_marks_selected() {
    let mut harness = Harness::builder()
        .with_size(vec2(500.0, 400.0))
        .build_ui_state(
            |ui, state: &mut MenuState| {
                if let Some(id) = MenuButton::new("overflow", &state.items).show(ui) {
                    state.picked = Some(id);
                }
            },
            MenuState {
                open: false,
                picked: None,
                items: sample_items(),
            },
        );
    harness.run_steps(2);
    harness.get_by_label("More actions").click();
    harness.run_steps(4);
    assert!(
        harness
            .query_by_role_and_label(Role::MenuItem, "Copy")
            .is_some()
    );
    harness
        .get_by_role_and_label(Role::MenuItem, "Copy")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().picked.as_deref(), Some("copy"));
}

#[test]
fn context_menu_opens_on_secondary_click() {
    let mut harness = Harness::builder()
        .with_size(vec2(500.0, 400.0))
        .build_ui_state(
            |ui, state: &mut MenuState| {
                if let Some(id) = ContextMenu::new("ctx", &state.items).show(ui, |ui| {
                    ui.label("Right-click target");
                }) {
                    state.picked = Some(id);
                }
            },
            MenuState {
                open: false,
                picked: None,
                items: sample_items(),
            },
        );
    harness.run_steps(2);
    let pos = harness.get_by_label("Right-click target").rect().center();
    send_secondary_click(&mut harness, pos);
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::MenuItem, "Copy")
            .is_some()
    );
}

#[test]
fn empty_menu_shows_its_empty_slot() {
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, open: &mut bool| {
                let empty_slot = |ui: &mut Ui| {
                    ui.label("No actions");
                };
                Menu::new("empty", &[])
                    .anchor(MenuAnchor::Point(pos2(20.0, 20.0)))
                    .enter(Transition::NONE)
                    .empty(&empty_slot)
                    .show(&ui.ctx().clone(), open);
            },
            true,
        );
    harness.run_steps(3);
    assert!(harness.query_by_label("No actions").is_some());
}
