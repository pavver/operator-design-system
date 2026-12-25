//! ActionButton, IconButton and ButtonGroup examples.

use eframe::egui::Ui;
use operator_ui_egui::components::action_button::{
    ActionButton, ButtonMetrics, ButtonVariant, PendingContent,
};
use operator_ui_egui::components::button_group::ButtonGroup;
use operator_ui_egui::components::icon_button::{IconButton, IconButtonMetrics};
use operator_ui_egui::core::button::ButtonProps;
use operator_ui_egui::{ControlState, Icon, Metric, icons};

use super::example;
use crate::backend::Backend;

const VARIANTS: [(ButtonVariant, &str); 7] = [
    (ButtonVariant::Standard, "Standard"),
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Danger, "Danger"),
    (ButtonVariant::DangerSolid, "Danger solid"),
    (ButtonVariant::Success, "Success"),
    (ButtonVariant::Warning, "Warning"),
];

const STATES: [(ControlState, &str); 6] = [
    (ControlState::Idle, "Idle"),
    (ControlState::Pressed, "Pressed"),
    (ControlState::Pending, "Pending"),
    (ControlState::Success, "Success"),
    (ControlState::Error, "Error"),
    (ControlState::Disabled, "Disabled"),
];

pub fn action_buttons(ui: &mut Ui, backend: &mut Backend) {
    example(
        ui,
        "Interactive: pending hand-off, 500 ms result icon, 300 ms tail",
    );
    ui.horizontal_wrapped(|ui| {
        ActionButton::new("Save")
            .icon(&icons::SAVE)
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Upload")
            .pending_content(PendingContent::Text("Uploading…"))
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Sync")
            .pending_content(PendingContent::Icon(Icon::system(&icons::REFRESH)))
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Spinner only")
            .show_pending_border(false)
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Keep check")
            .keep_flash_icon_on_success(true)
            .on_click(|(), done| backend.run(done))
            .show(ui);
    });
    example(ui, "Variants: the first button of a row runs an action");
    for (variant, name) in VARIANTS {
        ui.horizontal_wrapped(|ui| {
            ActionButton::new(name)
                .variant(variant)
                .on_click(|(), done| backend.run(done))
                .show(ui);
            for (state, label) in STATES {
                let button = ActionButton::new(label).variant(variant);
                let button = if state == ControlState::Disabled {
                    button.enabled(false)
                } else {
                    button.state(state)
                };
                button.show(ui);
            }
        });
    }
    example(ui, "Long text");
    ActionButton::new("A considerably longer label that keeps its padding").show(ui);
    example(ui, "Link mode");
    ui.horizontal_wrapped(|ui| {
        ActionButton::new("Open the specification")
            .href("https://pavver.github.io/operator-design-system/", true)
            .show(ui);
        ActionButton::new("Disabled link")
            .href("https://example.org", false)
            .enabled(false)
            .show(ui);
    });
    example(ui, "Customization: every metric prop set");
    let metrics = ButtonMetrics {
        height: Metric::set(14.0),
        padding_x: Metric::set(8.0),
        gap: Metric::set(4.0),
        icon_size: Metric::set(6.0),
        font_size: Metric::set(18.0),
        line_height: Metric::set(24.0),
    };
    ActionButton::new("Custom")
        .icon(&icons::EDIT)
        .metrics(metrics)
        .on_click(|(), done| backend.run(done))
        .show(ui);
}

pub fn icon_buttons(ui: &mut Ui, backend: &mut Backend) {
    example(ui, "Interactive");
    ui.horizontal_wrapped(|ui| {
        IconButton::new(&icons::REFRESH, "Reload")
            .on_click(|(), done| backend.run(done))
            .show(ui);
        IconButton::new(&icons::DOWNLOAD, "Download")
            .pending_content(Icon::system(&icons::INBOX))
            .on_click(|(), done| backend.run(done))
            .show(ui);
        IconButton::new(&icons::SETTINGS, "Selected")
            .selected(true)
            .show(ui);
        IconButton::new(&icons::SAVE, "Loading")
            .loading(true)
            .show(ui);
    });
    example(ui, "Variants and static states");
    for (variant, name) in VARIANTS {
        ui.horizontal_wrapped(|ui| {
            IconButton::new(&icons::DELETE, name)
                .variant(variant)
                .on_click(|(), done| backend.run(done))
                .show(ui);
            for (state, label) in STATES {
                let button = IconButton::new(&icons::EDIT, label).variant(variant);
                let button = if state == ControlState::Disabled {
                    button.enabled(false)
                } else {
                    button.state(state)
                };
                button.show(ui);
            }
        });
    }
    example(ui, "Sizes 7, 8, 9 and 11 DU, and customization");
    ui.horizontal_wrapped(|ui| {
        for size in [7.0, 8.0, 9.0, 11.0] {
            IconButton::new(&icons::ADD, "Add")
                .metrics(IconButtonMetrics {
                    size: Metric::set(size),
                    icon_size: Metric::UNSET,
                })
                .show(ui);
        }
        IconButton::new(&icons::ADD, "Custom")
            .metrics(IconButtonMetrics {
                size: Metric::set(14.0),
                icon_size: Metric::set(8.0),
            })
            .show(ui);
    });
    example(ui, "Link mode");
    IconButton::new(&icons::OPEN_IN_NEW, "Open the site")
        .href("https://pavver.github.io/operator-design-system/", true)
        .show(ui);
}

pub fn button_groups(ui: &mut Ui, backend: &mut Backend) {
    example(ui, "Joined buttons: while one action runs, the others wait");
    ButtonGroup::new("joined").show(ui, |ui| {
        ActionButton::new("Left")
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Center")
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("Right")
            .on_click(|(), done| backend.run(done))
            .show(ui);
    });
    example(ui, "Icon buttons next to a text button take its height");
    ButtonGroup::new("icons").show(ui, |ui| {
        IconButton::new(&icons::REMOVE, "Zoom out")
            .on_click(|(), done| backend.run(done))
            .show(ui);
        ActionButton::new("100%").show(ui);
        IconButton::new(&icons::ADD, "Zoom in")
            .on_click(|(), done| backend.run(done))
            .show(ui);
    });
    example(ui, "Whole group switched off");
    ButtonGroup::new("off").enabled(false).show(ui, |ui| {
        ActionButton::new("One").show(ui);
        ActionButton::new("Two").show(ui);
    });
    example(ui, "Parallel actions (exclusive off)");
    ButtonGroup::new("parallel")
        .exclusive(false)
        .show(ui, |ui| {
            ActionButton::new("First")
                .on_click(|(), done| backend.run(done))
                .show(ui);
            ActionButton::new("Second")
                .on_click(|(), done| backend.run(done))
                .show(ui);
        });
    example(ui, "Spread");
    ButtonGroup::new("spread").spread(true).show(ui, |ui| {
        ActionButton::new("Day").show(ui);
        ActionButton::new("Week").show(ui);
        ActionButton::new("Month").show(ui);
    });
    example(ui, "Vertical");
    ui.scope(|ui| {
        ui.set_max_width(operator_ui_egui::du(50.0));
        ButtonGroup::new("vertical").vertical(true).show(ui, |ui| {
            ActionButton::new("Top").show(ui);
            ActionButton::new("Middle").show(ui);
            IconButton::new(&icons::MORE_VERT, "More").show(ui);
        });
    });
    example(ui, "Customization: a gap instead of shared borders");
    ButtonGroup::new("gap").gap(2.0).show(ui, |ui| {
        ActionButton::new("Apart").show(ui);
        ActionButton::new("Again").show(ui);
    });
}
