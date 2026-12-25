//! The gallery pages: one per component, each showing its variants and states.

mod buttons;
mod fields;
mod layers;
mod menus;
mod sliders;
mod toggles;

use eframe::egui::{RichText, Ui};
use operator_ui_egui::components::toast::Toasts;

use crate::backend::Backend;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Buttons,
    IconButtons,
    ButtonGroup,
    Tooltip,
    SegmentedControl,
    Switch,
    Checkbox,
    Toast,
    Dialog,
    Popover,
    Menu,
    Kbd,
    ThemeToggle,
    Field,
    TextField,
    NumberField,
    Slider,
}

impl Page {
    pub const ALL: [Page; 17] = [
        Page::Buttons,
        Page::IconButtons,
        Page::ButtonGroup,
        Page::Tooltip,
        Page::SegmentedControl,
        Page::Switch,
        Page::Checkbox,
        Page::Toast,
        Page::Dialog,
        Page::Popover,
        Page::Menu,
        Page::Kbd,
        Page::ThemeToggle,
        Page::Field,
        Page::TextField,
        Page::NumberField,
        Page::Slider,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Page::Buttons => "ActionButton",
            Page::IconButtons => "IconButton",
            Page::ButtonGroup => "ButtonGroup",
            Page::Tooltip => "Tooltip",
            Page::SegmentedControl => "SegmentedControl",
            Page::Switch => "AsyncSwitch",
            Page::Checkbox => "AsyncCheckbox",
            Page::Toast => "Toast",
            Page::Dialog => "Dialog",
            Page::Popover => "Popover",
            Page::Menu => "Menu",
            Page::Kbd => "Kbd",
            Page::ThemeToggle => "ThemeToggle",
            Page::Field => "Field",
            Page::TextField => "TextField",
            Page::NumberField => "NumberField",
            Page::Slider => "Slider",
        }
    }
}

/// The values the examples edit, kept between frames.
#[derive(Debug, Default)]
pub struct Values {
    pub checks: [bool; 4],
    pub switches: [bool; 3],
    pub segments: [usize; 4],
    pub dialog_open: bool,
    pub dialog_destructive: bool,
    pub dark_toggle: bool,
    pub forms: fields::FormValues,
    pub menus: menus::MenuValues,
    pub sliders: sliders::SliderValues,
}

/// An example heading.
pub fn example(ui: &mut Ui, title: &str) {
    ui.add_space(operator_ui_egui::du(2.0));
    ui.label(RichText::new(title).strong());
}

pub fn show(
    ui: &mut Ui,
    page: Page,
    values: &mut Values,
    backend: &mut Backend,
    toasts: &mut Toasts,
) {
    ui.heading(page.title());
    match page {
        Page::Buttons => buttons::action_buttons(ui, backend),
        Page::IconButtons => buttons::icon_buttons(ui, backend),
        Page::ButtonGroup => buttons::button_groups(ui, backend),
        Page::Tooltip => layers::tooltips(ui),
        Page::SegmentedControl => toggles::segmented(ui, values, backend),
        Page::Switch => toggles::switches(ui, values, backend),
        Page::Checkbox => toggles::checkboxes(ui, values, backend),
        Page::Toast => layers::toasts(ui, toasts, backend),
        Page::Dialog => layers::dialogs(ui, values, backend),
        Page::Popover => menus::popovers(ui, &mut values.menus),
        Page::Menu => menus::menus(ui, &mut values.menus),
        Page::Kbd => layers::kbd(ui),
        Page::ThemeToggle => toggles::theme_toggle(ui, values),
        Page::Field => fields::field(ui, &mut values.forms),
        Page::TextField => fields::text_field(ui, &mut values.forms, backend),
        Page::NumberField => fields::number_field(ui, &mut values.forms),
        Page::Slider => sliders::sliders(ui, &mut values.sliders, backend),
    }
}
