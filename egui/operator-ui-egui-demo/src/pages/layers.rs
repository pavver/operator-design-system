//! Tooltip, Toast, Dialog and Kbd examples.

use eframe::egui::Ui;
use operator_ui_egui::components::action_button::{ActionButton, ButtonVariant};
use operator_ui_egui::components::dialog::Dialog;
use operator_ui_egui::components::icon_button::IconButton;
use operator_ui_egui::components::kbd::{Kbd, KbdMetrics};
use operator_ui_egui::components::toast::{ToastPosition, ToastSpec, Toasts, Tone};
use operator_ui_egui::components::tooltip::{Tooltip, TooltipMetrics};
use operator_ui_egui::core::button::ButtonProps;
use operator_ui_egui::{ActionResult, Metric, icons};

use super::{Values, example};
use crate::backend::Backend;

pub fn tooltips(ui: &mut Ui) {
    example(ui, "On icon buttons: hover for 500 ms or focus with Tab");
    ui.horizontal_wrapped(|ui| {
        IconButton::new(&icons::EDIT, "Edit").show(ui);
        IconButton::new(&icons::DELETE, "Delete the selected rows").show(ui);
    });
    example(ui, "On text");
    let text = ui.label("RTT 42 ms");
    Tooltip::new("Round-trip time of the last request").show(ui, &text);
    example(ui, "Customization");
    let custom = ui.label("Customized hint");
    let metrics = TooltipMetrics {
        padding_y: Metric::set(2.0),
        padding_x: Metric::set(4.0),
        shadow_blur: Metric::set(6.0),
        font_size: Metric::set(16.0),
        line_height: Metric::set(20.0),
        offset: Metric::set(4.0),
        max_width: Metric::set(40.0),
    };
    Tooltip::new("A wider padding, a larger font and a narrow bubble that wraps its text")
        .metrics(metrics)
        .show(ui, &custom);
}

pub fn toasts(ui: &mut Ui, toasts: &mut Toasts, backend: &mut Backend) {
    example(ui, "Tones");
    ui.horizontal_wrapped(|ui| {
        for (tone, name) in [
            (Tone::Info, "Info"),
            (Tone::Success, "Success"),
            (Tone::Warning, "Warning"),
            (Tone::Error, "Error"),
        ] {
            if ActionButton::new(name).show(ui).clicked() {
                toasts.message(tone, format!("{name}: something just happened"));
            }
        }
    });
    example(ui, "Position");
    ui.horizontal_wrapped(|ui| {
        for (position, name) in [
            (ToastPosition::TopStart, "Top start"),
            (ToastPosition::TopCenter, "Top center"),
            (ToastPosition::BottomEnd, "Bottom end"),
            (ToastPosition::BottomCenter, "Bottom center"),
        ] {
            if ActionButton::new(name).show(ui).clicked() {
                toasts.set_position(position);
                toasts.message(Tone::Info, name);
            }
        }
    });
    example(ui, "Long text and an action");
    ui.horizontal_wrapped(|ui| {
        if ActionButton::new("Long text").show(ui).clicked() {
            let text = "The export finished, but three files could not be written because the target folder is read-only. Check the permissions of the folder and run the export again to write the remaining files.";
            toasts.message(Tone::Warning, text);
        }
        if ActionButton::new("With an action").show(ui).clicked() {
            toasts.show_spec(ToastSpec { tone: Tone::Success, text: "Item deleted".into(), action: Some("Undo".into()), duration: None });
        }
    });
    example(ui, "Reporting an async result");
    if ActionButton::new("Save")
        .on_click(|(), done| backend.run(done))
        .show(ui)
        .clicked()
    {
        let result = backend.next_result();
        toasts.report(ui.ctx(), &result, "Save");
        if result == ActionResult::Success {
            toasts.message(Tone::Success, "Saved");
        }
    }
}

pub fn dialogs(ui: &mut Ui, values: &mut Values, backend: &mut Backend) {
    example(ui, "Form dialog: success closes it, error keeps it open");
    ui.horizontal_wrapped(|ui| {
        if ActionButton::new("Open").show(ui).clicked() {
            values.dialog_open = true;
            values.dialog_destructive = false;
        }
        if ActionButton::new("Open destructive")
            .variant(ButtonVariant::Danger)
            .show(ui)
            .clicked()
        {
            values.dialog_open = true;
            values.dialog_destructive = true;
        }
    });
    let ctx = ui.ctx().clone();
    let title = if values.dialog_destructive {
        "Delete the camera"
    } else {
        "Rename the camera"
    };
    Dialog::new("gallery", title)
        .destructive(values.dialog_destructive)
        .on_confirm(|(), done| backend.run(done))
        .show(
            &ctx,
            &mut values.dialog_open,
            |ui| {
                ui.label("The body scrolls when it is taller than the window.");
            },
            |_| {},
        );
}

pub fn kbd(ui: &mut Ui) {
    example(ui, "Keys and shortcuts");
    ui.horizontal_wrapped(|ui| {
        for keys in ["Esc", "Ctrl+K", "Ctrl+Shift+P", "Ctrl++"] {
            Kbd::new(keys).show(ui);
        }
    });
    example(ui, "Wide keys and arrows");
    ui.horizontal_wrapped(|ui| {
        for keys in [
            "Shift", "Enter", "Tab", "Space", "Up", "Down", "Left", "Right",
        ] {
            Kbd::new(keys).show(ui);
        }
    });
    example(ui, "In text");
    ui.horizontal_wrapped(|ui| {
        ui.label("Press");
        Kbd::new("PrtSc").show(ui);
        ui.label("to capture the screen.");
    });
    example(ui, "Customization: every metric prop set");
    let metrics = KbdMetrics {
        height: Metric::set(9.0),
        wide_min_width: Metric::set(16.0),
        space_min_width: Metric::set(34.0),
        padding_x: Metric::set(2.0),
        gap: Metric::set(1.5),
        font_size: Metric::set(16.0),
    };
    ui.horizontal_wrapped(|ui| {
        Kbd::new("Ctrl+Space").metrics(metrics).show(ui);
        Kbd::new("Shift+A").metrics(metrics).show(ui);
    });
}
