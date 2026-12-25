//! What a button says and shows in place of its content while it reports a result.

use egui::{CursorIcon, Response};

use crate::core::action::Outcome;
use crate::core::icon::{Icon, icons};
use crate::core::state::{ControlState, Look};
use crate::core::theme::Theme;

/// The icon of `outcome` for the component whose strings start with `prefix`: the prop, then
/// the icon lookup, then a check or a cross.
pub fn result_icon(theme: &Theme, prefix: &str, outcome: Outcome, prop: Option<Icon>) -> Icon {
    match outcome {
        Outcome::Success => theme.icon(
            prop,
            &format!("{prefix}.success"),
            Icon::system(&icons::CHECK),
        ),
        Outcome::Error => theme.icon(
            prop,
            &format!("{prefix}.error"),
            Icon::system(&icons::CLOSE),
        ),
    }
}

/// The accessible name: `idle`, or the loading, success or error string while the button
/// shows that state.
pub fn accessible_name(theme: &Theme, prefix: &str, look: &Look, idle: String) -> String {
    match (look.is_pending(), look.state()) {
        (true, _) => theme.text(None, &format!("{prefix}.loading")),
        (_, ControlState::Success) => theme.text(None, &format!("{prefix}.success")),
        (_, ControlState::Error) => theme.text(None, &format!("{prefix}.error")),
        _ => idle,
    }
}

/// The pointing hand over a button that takes a click now.
pub fn hover_cursor(response: Response, enabled: bool, look: &Look) -> Response {
    if enabled && !look.is_pending() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_follows_the_state() {
        let theme = Theme::default();
        let idle = || "Save".to_owned();
        assert_eq!(
            accessible_name(&theme, "action-button", &Look::IDLE, idle()),
            "Save"
        );
        assert_eq!(
            accessible_name(&theme, "action-button", &Look::pending(0.1), idle()),
            theme.text(None, "action-button.loading")
        );
        assert_eq!(
            accessible_name(
                &theme,
                "icon-button",
                &Look::result(Outcome::Error, 0.1),
                idle()
            ),
            theme.text(None, "icon-button.error")
        );
    }
}
