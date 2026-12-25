//! Field, TextField and NumberField examples.

use eframe::egui::{self, Response, Role, TextEdit, Ui, WidgetInfo};
use operator_ui_egui::components::field::{
    Field, FieldMetrics, FieldProps, FieldVariant, InputProps, Slot,
};
use operator_ui_egui::components::icon_button::IconButton;
use operator_ui_egui::components::text_field::{TextField, TextFieldMetrics};
use operator_ui_egui::components::value_fields::{NumberField, UnitMetrics};
use operator_ui_egui::{ControlState, Icon, Metric, du, icons};

use super::example;
use crate::backend::Backend;

const STATES: [ControlState; 4] = [
    ControlState::Pending,
    ControlState::Success,
    ControlState::Error,
    ControlState::Disabled,
];

/// The values the field examples edit.
#[derive(Debug)]
pub struct FormValues {
    field_texts: [String; 6],
    texts: [String; 5],
    /// Price, modified, borderless, wrong URL, empty and API key examples.
    more: [String; 6],
    numbers: [Option<f64>; 5],
    volume: f64,
}

impl Default for FormValues {
    fn default() -> Self {
        Self {
            field_texts: ["Pump 2", "10.0.0.300", "120.5", "999", "0", "1200"].map(String::from),
            texts: ["Pump 2", "secret", "Plain", "250", "Custom"].map(String::from),
            more: [
                "12.5",
                "Changed",
                "Borderless",
                "http//example",
                "",
                "token",
            ]
            .map(String::from),
            numbers: [Some(21.5), Some(1200.0), Some(4.0), None, Some(3.0)],
            volume: 40.0,
        }
    }
}

/// A plain egui text input with an accessible name, the control of the Field examples.
fn plain(ui: &mut Ui, text: &mut String, name: &str) -> Response {
    let input = ui.add(
        TextEdit::singleline(text)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .align(egui::Align2::LEFT_CENTER)
            .desired_width(f32::INFINITY),
    );
    input.widget_info(|| WidgetInfo::labeled(Role::TextInput, ui.is_enabled(), name));
    input
}

pub fn field(ui: &mut Ui, values: &mut FormValues) {
    ui.set_max_width(du(110.0));
    let [a, b, c, d, e, f] = &mut values.field_texts;
    example(ui, "Label and hint");
    Field::new()
        .label("Device name")
        .hint("Shown in the device list")
        .show(ui, |ui| plain(ui, a, "Device name"));
    example(ui, "Error: focus shows the accent outline, the text stays");
    Field::new()
        .label("Address")
        .error(Some("Unreachable host"))
        .show(ui, |ui| plain(ui, b, "Address"));
    example(ui, "Borderless in a table: focus, an error, a disabled row");
    for (axis, row, error, enabled) in [
        ("X", &mut *c, None, true),
        ("Z", &mut *d, Some("Out of range"), true),
        ("B", &mut *e, None, false),
    ] {
        Field::new()
            .variant(FieldVariant::Borderless)
            .before(axis)
            .error(error)
            .enabled(enabled)
            .show(ui, |ui| plain(ui, row, axis));
    }
    example(ui, "All four surrounding slots");
    Field::new()
        .prepend(Icon::system(&icons::SEARCH))
        .append("mm/min")
        .before(Icon::system(&icons::SETTINGS))
        .after("net")
        .show(ui, |ui| plain(ui, f, "Feed"));
    example(ui, "Inner slots: text and icons");
    let text = &mut values.more[0];
    Field::new()
        .prepend("$")
        .append("USD")
        .show(ui, |ui| plain(ui, text, "Price"));
    Field::new()
        .prepend(Icon::system(&icons::LOCK))
        .append(Icon::system(&icons::INFO))
        .show(ui, |ui| plain(ui, text, "Locked"));
    example(ui, "Borderless with an outer button");
    Field::new()
        .variant(FieldVariant::Borderless)
        .after(Slot::ui(|ui| {
            IconButton::new(&icons::REFRESH, "Reload").show(ui);
        }))
        .show(ui, |ui| plain(ui, text, "Value"));
    example(ui, "Custom control: an egui slider");
    Field::new().label("Volume").show(ui, |ui| {
        ui.add(egui::Slider::new(&mut values.volume, 0.0..=100.0))
    });
    example(ui, "States from outside: pending, success, error, disabled");
    for state in STATES {
        Field::new()
            .state(Some(state))
            .pending_run(true)
            .show(ui, |ui| plain(ui, text, "State"));
    }
    example(ui, "Customization: every metric prop set");
    Field::new()
        .label("Custom")
        .hint("Taller, wider padding, bigger text")
        .prepend(Icon::system(&icons::EDIT))
        .after("unit")
        .metrics(custom_metrics())
        .show(ui, |ui| plain(ui, text, "Custom"));
}

fn custom_metrics() -> FieldMetrics {
    FieldMetrics {
        height: Metric::set(13.0),
        padding_x: Metric::set(5.0),
        slot_size: Metric::set(13.0),
        gap: Metric::set(2.0),
        slot_gap: Metric::set(4.0),
        font_size: Metric::set(18.0),
    }
}

pub fn text_field(ui: &mut Ui, values: &mut FormValues, backend: &mut Backend) {
    ui.set_max_width(du(110.0));
    let [name, secret, plain_text, slots, custom] = &mut values.texts;
    example(
        ui,
        "Interactive: edit the value to reveal SAVE; it hides after a success",
    );
    TextField::new(name)
        .label("Device name")
        .on_save(|_, done| backend.run(done))
        .show(ui);
    TextField::new(secret)
        .label("Password")
        .password(true)
        .on_save(|_, done| backend.run(done))
        .show(ui);
    example(
        ui,
        "Static states: modified, pending, success, error, disabled",
    );
    let [_, modified, borderless, wrong, empty, key] = &mut values.more;
    TextField::new(modified)
        .initial_value("Original")
        .on_save(|_, done| backend.run(done))
        .show(ui);
    for state in STATES {
        let mut text = format!("{state:?}");
        TextField::new(&mut text).state(Some(state)).show(ui);
    }
    example(
        ui,
        "Variants and errors: outlined, borderless, a hint and an error",
    );
    TextField::new(plain_text)
        .label("Outlined")
        .hint("A hint")
        .show(ui);
    TextField::new(borderless)
        .variant(FieldVariant::Borderless)
        .show(ui);
    TextField::new(wrong)
        .label("URL")
        .error(Some("Not a URL"))
        .show(ui);
    TextField::new(empty)
        .placeholder("Type here")
        .aria_label("Empty")
        .show(ui);
    example(
        ui,
        "Slots: inner icon and text, outer, custom label and hint, next to built-ins",
    );
    TextField::new(slots)
        .prepend(Icon::system(&icons::SEARCH))
        .append("ms")
        .before(Icon::system(&icons::SETTINGS))
        .after("net")
        .on_save(|_, done| backend.run(done))
        .show(ui);
    TextField::new(key)
        .password(true)
        .prepend(Icon::system(&icons::LOCK))
        .append("API")
        .label_slot(Slot::ui(|ui| {
            ui.label(egui::RichText::new("Custom label").italics());
        }))
        .hint_slot(Slot::ui(|ui| {
            ui.label(egui::RichText::new("Custom hint").italics());
        }))
        .show(ui);
    example(ui, "Customization: every metric prop set");
    TextField::new(custom)
        .label("Custom")
        .password(true)
        .on_save(|_, done| backend.run(done))
        .metrics(custom_metrics())
        .text_metrics(TextFieldMetrics {
            icon_size: Metric::set(6.0),
            save_min_width: Metric::set(20.0),
            save_max_width: Metric::set(40.0),
        })
        .show(ui);
}

pub fn number_field(ui: &mut Ui, values: &mut FormValues) {
    ui.set_max_width(du(110.0));
    let [temperature, energy, steps, empty, custom] = &mut values.numbers;
    example(
        ui,
        "Interactive: a unit, arrows step, invalid text rolls back",
    );
    NumberField::new(temperature)
        .label("Temperature")
        .unit("°C")
        .min(-20.0)
        .max(40.0)
        .step(0.5)
        .decimals(1)
        .show(ui);
    NumberField::new(energy)
        .label("Energy")
        .unit("kWh")
        .show(ui);
    example(ui, "Steppers: a button at its bound turns off");
    NumberField::new(steps)
        .label("Copies")
        .min(0.0)
        .max(5.0)
        .steppers(true)
        .show(ui);
    example(ui, "Empty allowed, with a placeholder");
    NumberField::new(empty)
        .allow_empty(true)
        .placeholder("auto")
        .unit("px")
        .steppers(true)
        .aria_label("Width")
        .show(ui);
    example(ui, "States from outside: pending, success, error, disabled");
    for state in STATES {
        let mut value = Some(12.0);
        NumberField::new(&mut value)
            .unit("%")
            .steppers(true)
            .state(Some(state))
            .show(ui);
    }
    example(ui, "Customization: every metric prop set");
    NumberField::new(custom)
        .label("Custom")
        .unit("mm")
        .steppers(true)
        .metrics(custom_metrics())
        .unit_metrics(UnitMetrics {
            unit_padding_x: Metric::set(6.0),
            unit_gap: Metric::set(3.0),
        })
        .show(ui);
}
