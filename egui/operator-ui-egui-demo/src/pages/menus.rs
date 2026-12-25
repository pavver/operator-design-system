//! Popover and Menu gallery examples.

use eframe::egui::{
    Align2, FontId, Frame, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, vec2,
};
use operator_ui_egui::components::action_button::ActionButton;
use operator_ui_egui::components::menu::{
    ContextMenu, Menu, MenuAnchor, MenuButton, MenuItem, MenuMetrics,
};
use operator_ui_egui::components::popover::{
    LayerAlign, LayerSide, Placement, Popover, PopoverAnchor, PopoverMetrics, Transition,
};
use operator_ui_egui::core::units::{BORDER, dim, du};
use operator_ui_egui::{Metric, Theme, icons};

use super::example;

/// State kept between frames for the Popover and Menu gallery pages.
#[derive(Debug)]
pub struct MenuValues {
    pub popover_open: bool,
    pub popover_placement: Placement,
    pub popover_point: Pos2,
    pub popover_passive_open: bool,
    pub popover_custom_open: bool,
    pub last_command: String,
    pub custom_menu_open: bool,
    pub empty_menu_open: bool,
}

impl Default for MenuValues {
    fn default() -> Self {
        Self {
            popover_open: false,
            popover_placement: Placement::BelowStart,
            popover_point: Pos2::new(160.0, 160.0),
            popover_passive_open: false,
            popover_custom_open: false,
            last_command: String::from("None"),
            custom_menu_open: false,
            empty_menu_open: false,
        }
    }
}

fn padded(ui: &mut Ui, pad_du: f32, content: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .inner_margin(Margin::same(du(pad_du).round() as i8))
        .show(ui, content);
}

fn demo_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", "Edit")
            .icon(&icons::EDIT)
            .shortcut("Ctrl+E"),
        MenuItem::new("copy", "Copy")
            .icon(&icons::CONTENT_COPY)
            .shortcut("Ctrl+C"),
        MenuItem::new("locked", "Archive (disabled)").disabled(),
        MenuItem::new("export", "Export")
            .icon(&icons::DOWNLOAD)
            .submenu(vec![
                MenuItem::new("export-csv", "CSV").shortcut("Shift+C"),
                MenuItem::new("export-json", "JSON").shortcut("Shift+J"),
                MenuItem::new("export-more", "More formats").submenu(vec![
                    MenuItem::new("export-toml", "TOML"),
                    MenuItem::new("export-yaml", "YAML"),
                ]),
            ]),
        MenuItem::new("delete", "Delete")
            .icon(&icons::DELETE)
            .shortcut("Del")
            .danger()
            .separated(),
    ]
}

const PLACEMENTS: &[(&str, Placement)] = &[
    ("BelowStart", Placement::BelowStart),
    ("BelowEnd", Placement::BelowEnd),
    ("BelowStretch", Placement::BelowStretch),
    ("Above", Placement::Above),
    ("Below", Placement::Below),
    (
        "Side(Right, Center)",
        Placement::Side(LayerSide::Right, LayerAlign::Center),
    ),
    ("AtPoint", Placement::AtPoint),
    ("SideStart", Placement::SideStart),
];

pub fn popovers(ui: &mut Ui, values: &mut MenuValues) {
    let ctx = ui.ctx().clone();
    example(ui, "Placements");
    let mut anchor_rect = Rect::NOTHING;
    ui.horizontal_wrapped(|ui| {
        for &(name, placement) in PLACEMENTS {
            let res = ActionButton::new(name).show(ui);
            if res.clicked() {
                values.popover_placement = placement;
                values.popover_point = res
                    .interact_pointer_pos()
                    .unwrap_or_else(|| res.rect.center());
                values.popover_open = true;
            }
            if values.popover_placement == placement {
                anchor_rect = res.rect;
            }
        }
    });
    let anchor = if values.popover_placement == Placement::AtPoint {
        PopoverAnchor::Point(values.popover_point)
    } else {
        PopoverAnchor::Rect(anchor_rect)
    };
    Popover::new("gallery-placement", anchor)
        .placement(values.popover_placement)
        .label("Placement preview")
        .show(&ctx, &mut values.popover_open, |ui, _| {
            padded(ui, dim::PAD_CARD, |ui| {
                ui.label(format!("Placement: {:?}", values.popover_placement));
                ui.label("Click outside or press Escape to close.");
            });
        });

    example(ui, "Passive layer");
    let passive_btn = ActionButton::new("Toggle passive popover").show(ui);
    if passive_btn.clicked() {
        values.popover_passive_open = !values.popover_passive_open;
    }
    Popover::new("gallery-passive", PopoverAnchor::Rect(passive_btn.rect))
        .placement(Placement::Above)
        .passive(true)
        .dismiss_on_outside(false)
        .show(&ctx, &mut values.popover_passive_open, |ui, _| {
            padded(ui, dim::GUTTER, |ui| {
                ui.label("Passive layer: pointer events pass through");
            });
        });

    example(ui, "Customization: every metric prop and slots");
    let custom_btn = ActionButton::new("Open customized popover").show(ui);
    if custom_btn.clicked() {
        values.popover_custom_open = !values.popover_custom_open;
    }
    let metrics = PopoverMetrics {
        offset_x: Metric::set(3.0),
        offset_y: Metric::set(2.0),
        gap: Metric::set(2.0),
        shadow_y: Metric::set(1.5),
        shadow_blur: Metric::set(10.0),
    };
    Popover::new(
        "gallery-custom-popover",
        PopoverAnchor::Rect(custom_btn.rect),
    )
    .placement(Placement::BelowStart)
    .label("Customized popover")
    .metrics(metrics)
    .header(|ui| {
        padded(ui, dim::GUTTER, |ui| {
            ui.strong("Popover header");
        })
    })
    .actions(|ui| {
        padded(ui, dim::GUTTER, |ui| {
            ui.label("Actions slot");
        })
    })
    .footer(|ui| {
        padded(ui, dim::GUTTER, |ui| {
            ui.small("Popover footer");
        })
    })
    .show(&ctx, &mut values.popover_custom_open, |ui, _| {
        padded(ui, dim::GUTTER, |ui| {
            ui.label("Body content");
        });
    });

    example(ui, "Always open (static preview)");
    let (stage, _) = ui.allocate_exact_size(vec2(du(70.0), du(28.0)), Sense::hover());
    let anchor = Rect::from_min_size(stage.left_top(), vec2(du(24.0), du(6.0)));
    let mut always_open = true;
    Popover::new("gallery-static-popover", PopoverAnchor::Rect(anchor))
        .placement(Placement::BelowStart)
        .hold_open(true)
        .enter(Transition::NONE)
        .label("Static popover preview")
        .header(|ui| {
            padded(ui, dim::GUTTER, |ui| {
                ui.strong("Floating layer");
            })
        })
        .show(&ctx, &mut always_open, |ui, _| {
            padded(ui, dim::GUTTER, |ui| {
                ui.label("Surface fill, 0.25 DU accent frame and raised shadow.");
            });
        });
}

pub fn menus(ui: &mut Ui, values: &mut MenuValues) {
    let ctx = ui.ctx().clone();
    let items = demo_items();
    let theme = Theme::get(&ctx);

    example(
        ui,
        "Overflow menu: icons, shortcuts, disabled, nested submenus, danger",
    );
    ui.horizontal_wrapped(|ui| {
        if let Some(cmd) = MenuButton::new("gallery-overflow", &items).show(ui) {
            values.last_command = cmd;
        }
        ui.label(format!("Last command: {}", values.last_command));
    });

    example(ui, "Context menu: right-click inside the box");
    if let Some(cmd) = ContextMenu::new("gallery-context", &items).show(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(du(64.0), du(18.0)), Sense::hover());
        ui.painter()
            .rect_filled(rect, 0.0, theme.palette.surface_alt);
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(BORDER, theme.palette.border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Right-click here",
            FontId::proportional(theme.tu(13.0)),
            theme.palette.text_secondary,
        );
    }) {
        values.last_command = cmd;
    }

    example(
        ui,
        "Customization: every metric prop, slots and submenu propagation",
    );
    let custom_btn = ActionButton::new("Open customized menu").show(ui);
    if custom_btn.clicked() {
        values.custom_menu_open = !values.custom_menu_open;
    }
    let custom_metrics = MenuMetrics {
        min_width: Metric::set(52.0),
        max_width: Metric::set(90.0),
        viewport_margin: Metric::set(6.0),
        shadow_y: Metric::set(1.5),
        shadow_blur: Metric::set(10.0),
        gap: Metric::set(3.0),
        item_height: Metric::set(10.0),
        padding_end: Metric::set(4.0),
        padding_start: Metric::set(3.0),
        icon_size: Metric::set(5.0),
        shortcut_font_size: Metric::set(12.0),
        padding_y: Metric::set(1.5),
        header_padding_y: Metric::set(2.5),
        font_size: Metric::set(15.0),
        line_height: Metric::set(20.0),
        max_height: Metric::set(60.0),
    };
    let before = |ui: &mut Ui| {
        ui.label("Before options");
    };
    let after = |ui: &mut Ui| {
        ui.label("After options");
    };
    if let Some(cmd) = Menu::new("gallery-custom-menu", &items)
        .anchor(MenuAnchor::Below(custom_btn.rect))
        .label("Customized menu")
        .submenu_icon(&icons::ARROW_DROP_DOWN)
        .metrics(custom_metrics)
        .header(|ui| {
            ui.strong("Commands");
        })
        .footer(|ui| {
            ui.small("Arrows move, Enter runs, Esc closes");
        })
        .before_options(&before)
        .after_options(&after)
        .show(&ctx, &mut values.custom_menu_open)
    {
        values.last_command = cmd;
    }

    example(ui, "Empty menu");
    let empty_btn = ActionButton::new("Open empty menu").show(ui);
    if empty_btn.clicked() {
        values.empty_menu_open = !values.empty_menu_open;
    }
    let empty_slot = |ui: &mut Ui| {
        padded(ui, dim::GUTTER, |ui| {
            ui.label("No commands available");
        });
    };
    Menu::new("gallery-empty-menu", &[])
        .anchor(MenuAnchor::Below(empty_btn.rect))
        .empty(&empty_slot)
        .show(&ctx, &mut values.empty_menu_open);

    example(ui, "Always open (static preview)");
    let (stage, _) = ui.allocate_exact_size(vec2(du(64.0), du(52.0)), Sense::hover());
    let mut always_open = true;
    if let Some(cmd) = Menu::new("gallery-static-menu", &items)
        .anchor(MenuAnchor::Point(stage.left_top()))
        .hold_open(true)
        .enter(Transition::NONE)
        .label("Static menu preview")
        .show(&ctx, &mut always_open)
    {
        values.last_command = cmd;
    }
}
