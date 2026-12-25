//! The pure looks of a field box: its state, its outline and its background.

use egui::Color32;

use super::FieldVariant;
use crate::core::border::Outline;
use crate::core::palette::Palette;
use crate::core::state::ControlState;
use crate::core::units::BORDER;

/// The state of the box: the given state, else focused while the control has focus.
pub(crate) fn resolve(state: Option<ControlState>, focused: bool) -> ControlState {
    match (state, focused) {
        (Some(state), _) => state,
        (None, true) => ControlState::Focused,
        (None, false) => ControlState::Idle,
    }
}

/// The base outline: focus wins over an explicit error, which outlines every other state; a
/// borderless box has none while idle or disabled.
pub(crate) fn outline(
    state: ControlState,
    error: bool,
    variant: FieldVariant,
    palette: &Palette,
) -> Outline {
    if error && state != ControlState::Focused {
        return Outline {
            color: palette.error,
            width: BORDER,
        };
    }
    let resting = matches!(state, ControlState::Idle | ControlState::Disabled);
    if variant == FieldVariant::Borderless && resting {
        return Outline::none();
    }
    Outline::of(state, palette)
}

/// The box background.
pub(crate) fn fill(variant: FieldVariant, state: ControlState, palette: &Palette) -> Color32 {
    match (variant, state) {
        (FieldVariant::Borderless, _) => Color32::TRANSPARENT,
        (FieldVariant::Outlined, ControlState::Disabled) => palette.disabled_surface,
        (FieldVariant::Outlined, _) => palette.surface,
    }
}
