//! The built-in buttons of a text field after the `append` slot: the reveal toggle and SAVE.

use std::cell::Cell;

use egui::Ui;

use crate::components::action_button::{ActionButton, ButtonMetrics};
use crate::components::field::FieldButton;
use crate::core::button::ButtonProps;
use crate::core::icon::Icon;
use crate::core::state::ControlState;
use crate::core::units::Metric;

/// The reveal toggle of one frame, with its texts resolved.
pub(super) struct RevealProps {
    pub side: f32,
    pub icon_size: f32,
    pub show_label: String,
    pub hide_label: String,
    pub reveal_icon: Icon,
    pub conceal_icon: Icon,
}

/// The save button of one frame.
pub(super) struct SaveProps {
    /// The appearance of the button; a new one starts with a fresh visual.
    pub generation: u32,
    pub text: String,
    pub icon: Icon,
    pub state: ControlState,
    /// Height in DU.
    pub height: f32,
    /// Narrowest and widest width in points.
    pub width: (f32, f32),
}

/// The built-in buttons after the `append` slot.
pub(super) struct Controls {
    pub reveal: Option<RevealProps>,
    pub save: Option<SaveProps>,
    pub enabled: bool,
}

impl Controls {
    /// Shows the buttons; `held` reports a press that must keep the input focused.
    pub fn show(self, ui: &mut Ui, revealed: &Cell<bool>, held: &Cell<bool>, clicked: &Cell<bool>) {
        if let Some(r) = self.reveal {
            let on = revealed.get();
            let (icon, name) = if on {
                (r.conceal_icon, &r.hide_label)
            } else {
                (r.reveal_icon, &r.show_label)
            };
            let toggle = FieldButton::new(icon, name)
                .selected(on)
                .enabled(self.enabled)
                .side(r.side)
                .icon_size(r.icon_size)
                .show(ui);
            if toggle.clicked() {
                revealed.set(!on);
            }
            held.set(held.get() || toggle.is_pointer_button_down_on() || toggle.clicked());
        }
        if let Some(s) = self.save {
            let button = ui
                .push_id(s.generation, |ui| {
                    ActionButton::new(&s.text)
                        .icon(s.icon)
                        .show_pending_border(false)
                        .keep_flash_icon_on_success(true)
                        .state(s.state)
                        .enabled(self.enabled)
                        .metrics(ButtonMetrics {
                            height: Metric::set(s.height),
                            ..Default::default()
                        })
                        .width_range(s.width.0, s.width.1)
                        .show(ui)
                })
                .inner;
            held.set(held.get() || button.is_pointer_button_down_on() || button.clicked());
            clicked.set(button.clicked());
        }
    }
}
