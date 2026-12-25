//! SegmentedControl, AsyncSwitch, AsyncCheckbox and ThemeToggle examples.

use eframe::egui::Ui;
use operator_ui_egui::components::checkbox::{Checkbox, CheckboxMetrics};
use operator_ui_egui::components::segmented_control::{
    SegmentItem, SegmentedControl, SegmentedMetrics,
};
use operator_ui_egui::components::switch::{Switch, SwitchMetrics};
use operator_ui_egui::components::theme_toggle::{ThemeToggle, ThemeToggleMetrics};
use operator_ui_egui::{ControlState, Icon, Metric, du, icons};

use super::{Values, example};
use crate::backend::Backend;

const STATES: [ControlState; 4] = [
    ControlState::Pending,
    ControlState::Success,
    ControlState::Error,
    ControlState::Disabled,
];

pub fn segmented(ui: &mut Ui, values: &mut Values, backend: &mut Backend) {
    let texts = [
        SegmentItem::text("Auto"),
        SegmentItem::text("Day"),
        SegmentItem::text("Night"),
    ];
    let icons_only = [
        SegmentItem::icon(Icon::system(&icons::LIGHT_MODE)),
        SegmentItem::icon(Icon::system(&icons::DARK_MODE)),
    ];
    let mixed = [
        SegmentItem::text("Light").with_icon(Icon::system(&icons::LIGHT_MODE)),
        SegmentItem::text("Dark").with_icon(Icon::system(&icons::DARK_MODE)),
    ];
    ui.set_max_width(du(110.0));
    example(ui, "Synchronous: text, icons, icon and text");
    SegmentedControl::new(&texts, &mut values.segments[0]).show(ui);
    SegmentedControl::new(&icons_only, &mut values.segments[1]).show(ui);
    SegmentedControl::new(&mixed, &mut values.segments[2]).show(ui);
    example(
        ui,
        "Async: a spinner in the target segment, slides back on error",
    );
    SegmentedControl::new(&texts, &mut values.segments[3])
        .on_select(|_, done| backend.run(done))
        .show(ui);
    example(ui, "Disabled");
    let mut fixed = 1;
    SegmentedControl::new(&texts, &mut fixed)
        .enabled(false)
        .show(ui);
    example(ui, "Customization: every metric prop set");
    let metrics = SegmentedMetrics {
        height: Metric::set(12.0),
        padding: Metric::set(1.0),
        gap: Metric::set(3.0),
        icon_size: Metric::set(6.0),
        font_size: Metric::set(16.0),
        line_height: Metric::set(20.0),
        width: Metric::set(90.0),
    };
    SegmentedControl::new(&mixed, &mut values.segments[2])
        .metrics(metrics)
        .show(ui);
}

pub fn switches(ui: &mut Ui, values: &mut Values, backend: &mut Backend) {
    example(
        ui,
        "Interactive: commits only after success; parks in the center while pending",
    );
    ui.horizontal_wrapped(|ui| {
        Switch::new(&mut values.switches[0])
            .label("Wi-Fi")
            .on_toggle(|_, done| backend.run(done))
            .show(ui);
        Switch::new(&mut values.switches[1]).label("Plain").show(ui);
    });
    example(ui, "Static states: off and on");
    for checked in [false, true] {
        ui.horizontal_wrapped(|ui| {
            let mut value = checked;
            Switch::new(&mut value).label("Idle").show(ui);
            for state in STATES {
                let mut value = checked;
                let switch = Switch::new(&mut value).label("State");
                if state == ControlState::Disabled {
                    switch.enabled(false).show(ui)
                } else {
                    switch.state(state).show(ui)
                };
            }
        });
    }
    example(ui, "Customization: every metric prop set");
    let metrics = SwitchMetrics {
        width: Metric::set(18.0),
        height: Metric::set(10.0),
        thumb_size: Metric::set(8.0),
        thumb_inset: Metric::set(1.0),
        icon_size: Metric::set(4.0),
        spinner_size: Metric::set(5.0),
    };
    Switch::new(&mut values.switches[2])
        .label("Custom")
        .metrics(metrics)
        .on_toggle(|_, done| backend.run(done))
        .show(ui);
}

pub fn checkboxes(ui: &mut Ui, values: &mut Values, backend: &mut Backend) {
    example(ui, "Interactive");
    Checkbox::new(&mut values.checks[0])
        .text("Send notifications")
        .on_change(|_, done| backend.run(done))
        .show(ui);
    Checkbox::new(&mut values.checks[1])
        .text("Synchronous, without a handler")
        .show(ui);
    Checkbox::new(&mut values.checks[2]).show(ui);
    example(ui, "Static states: unchecked and checked");
    for checked in [false, true] {
        ui.horizontal_wrapped(|ui| {
            let mut value = checked;
            Checkbox::new(&mut value).text("Idle").show(ui);
            for state in STATES {
                let mut value = checked;
                let label = format!("{state:?}");
                let checkbox = Checkbox::new(&mut value).text(&label);
                if state == ControlState::Disabled {
                    checkbox.enabled(false).show(ui)
                } else {
                    checkbox.state(state).show(ui)
                };
            }
        });
    }
    example(ui, "Customization: every metric prop set");
    let metrics = CheckboxMetrics {
        size: Metric::set(7.0),
        gap: Metric::set(3.0),
        padding_x: Metric::set(2.0),
        padding_y: Metric::set(2.0),
        icon_size: Metric::set(5.0),
        spinner_size: Metric::set(4.5),
        font_size: Metric::set(18.0),
        line_height: Metric::set(24.0),
    };
    Checkbox::new(&mut values.checks[3])
        .text("Custom")
        .metrics(metrics)
        .on_change(|_, done| backend.run(done))
        .show(ui);
}

pub fn theme_toggle(ui: &mut Ui, values: &mut Values) {
    example(ui, "Default (this one does not change the gallery theme)");
    ThemeToggle::new(&mut values.dark_toggle).show(ui);
    example(ui, "Customization: width and height");
    ThemeToggle::new(&mut values.dark_toggle)
        .metrics(ThemeToggleMetrics {
            width: Metric::set(26.0),
            height: Metric::set(11.0),
        })
        .show(ui);
}
