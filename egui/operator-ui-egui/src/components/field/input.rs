//! What the built-in inputs on the field share: the shell they build, the error hold and how
//! their input leaves focus.

use egui::{Response, Ui};

use super::{Field, FieldCommon, Slot};
use crate::core::state::ControlState;

/// How long an input built on the field shows a failed save or a rejected text. The
/// specifications give `1000 ms`, which has no motion token of its own.
pub(crate) const ERROR_HOLD: f32 = 1.0;

/// How an input left its focus this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Leave {
    /// The input lost focus.
    pub lost: bool,
    /// Enter made it lose focus.
    pub entered: bool,
}

/// How `input` left its focus; after Enter the input takes the focus back, so typing goes on.
pub(crate) fn leave(ui: &Ui, input: &Response) -> Leave {
    let lost = input.lost_focus();
    let entered = lost && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if entered {
        input.request_focus();
    }
    Leave { lost, entered }
}

impl<'a> Field<'a> {
    /// The shell of a built-in input: `state` replaces the given one, `controls` follow the
    /// `append` slot with no end padding, and a pending state runs its segment.
    pub(crate) fn input(
        mut common: FieldCommon<'a>,
        state: Option<ControlState>,
        controls: Option<Slot<'a>>,
    ) -> Self {
        common.state = state;
        Self {
            common,
            trailing: controls.is_some(),
            pending_run: true,
            controls,
        }
    }
}
