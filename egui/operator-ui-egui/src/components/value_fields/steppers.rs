//! The − and + buttons of a NumberField: square field buttons that step the value.

use egui::Ui;

use crate::components::field::FieldButton;
use crate::core::icon::Icon;

/// One stepper button.
pub(super) struct Stepper {
    pub icon: Icon,
    pub label: String,
    /// Off at its bound.
    pub enabled: bool,
}

/// The decrease and increase buttons.
pub(super) struct Steppers {
    pub decrease: Stepper,
    pub increase: Stepper,
    /// Icon size in points.
    pub icon_size: f32,
}

impl Steppers {
    /// Shows both buttons `side` wide; returns the step pressed this frame: `-1`, `1` or `0`.
    pub fn show(self, ui: &mut Ui, side: f32, blocked: bool) -> i32 {
        [(self.decrease, -1), (self.increase, 1)]
            .into_iter()
            .map(|(stepper, delta)| {
                let response = FieldButton::new(stepper.icon, &stepper.label)
                    .enabled(stepper.enabled && !blocked)
                    .side(side)
                    .icon_size(self.icon_size)
                    .show(ui);
                if response.clicked() { delta } else { 0 }
            })
            .sum()
    }
}
