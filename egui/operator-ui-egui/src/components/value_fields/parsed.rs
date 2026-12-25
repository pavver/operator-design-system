//! `ParsedField`: the shared base of the value fields, a text field over a typed value.
//!
//! Typing edits only the text; Enter or leaving the field parses it. A parsed value is stored and
//! the text re-formatted; invalid text rolls back and the field pulses the error state. Escape
//! restores the text of the current value.

use std::cell::Cell;

use egui::{FontId, Id, Response, Ui};

use super::input::Input;
use super::steppers::Steppers;
use crate::components::field::{
    ERROR_HOLD, Field, FieldCommon, FieldProps, InputProps, InputText, Slot, leave,
};
use crate::core::keys::{Arrows, arrow_steps};
use crate::core::state::ControlState;
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du};

/// Formats a value as text.
pub type Format<'a, T> = Box<dyn Fn(&T) -> String + 'a>;
/// Parses text into a value, `None` when the text is invalid.
pub type Parse<'a, T> = Box<dyn Fn(&str) -> Option<T> + 'a>;
/// The value one step up (`1`) or down (`-1`) from a value.
pub type Step<'a, T> = Box<dyn Fn(&T, i32) -> T + 'a>;

/// Views after the input inside the box.
pub type Trailing<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// The metric props of the unit after the value, in DU.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitMetrics {
    /// Free space kept after the unit before built-in buttons.
    pub unit_padding_x: Metric,
    /// Space between the value and the unit.
    pub unit_gap: Metric,
}

/// What a value field reports after its frame.
pub struct ValueResponse {
    /// The response of the text input; its `changed` follows the text, not the value.
    pub response: Response,
    /// A new value was committed this frame: on Enter, on leaving the field or by a step.
    pub committed: bool,
}

pub struct ParsedField<'a, T> {
    value: &'a mut T,
    format: Format<'a, T>,
    parse: Parse<'a, T>,
    step: Option<Step<'a, T>>,
    common: FieldCommon<'a>,
    input: InputText,
    family: &'static str,
    suffix: Option<String>,
    trailing: Option<Trailing<'a>>,
    steppers: Option<Steppers>,
    units: UnitMetrics,
}

impl<'a, T> FieldProps<'a> for ParsedField<'a, T> {
    fn common(&mut self) -> &mut FieldCommon<'a> {
        &mut self.common
    }
}

impl<'a, T> InputProps<'a> for ParsedField<'a, T> {
    fn input(&mut self) -> &mut InputText {
        &mut self.input
    }
}

/// What a parsed field keeps between frames: the text being edited and the end of an error pulse.
#[derive(Clone, Debug, Default)]
struct Memory {
    text: String,
    flash_until: Option<f64>,
}

impl<'a, T: Clone + PartialEq> ParsedField<'a, T> {
    pub fn new(
        value: &'a mut T,
        format: impl Fn(&T) -> String + 'a,
        parse: impl Fn(&str) -> Option<T> + 'a,
    ) -> Self {
        Self {
            value,
            format: Box::new(format),
            parse: Box::new(parse),
            step: None,
            common: FieldCommon::default(),
            input: InputText::default(),
            family: "parsed-field",
            suffix: None,
            trailing: None,
            steppers: None,
            units: UnitMetrics::default(),
        }
    }

    /// Arrow Up and Down step the value.
    pub fn on_step(mut self, step: impl Fn(&T, i32) -> T + 'a) -> Self {
        self.step = Some(Box::new(step));
        self
    }

    /// Text right after the value, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Views after the input inside the box, after the `append` slot.
    pub fn trailing(mut self, trailing: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.trailing = Some(Box::new(trailing));
        self
    }

    pub fn unit_metrics(mut self, metrics: UnitMetrics) -> Self {
        self.units = metrics;
        self
    }

    /// The field and input props of an input built on this one.
    pub(super) fn props(mut self, common: FieldCommon<'a>, input: InputText) -> Self {
        self.common = common;
        self.input = input;
        self
    }

    /// The string family of the placeholder and the accessible name, such as `number-field`.
    pub(super) fn family(mut self, family: &'static str) -> Self {
        self.family = family;
        self
    }

    /// The − and + buttons after the trailing views.
    pub(super) fn steppers(mut self, steppers: Steppers) -> Self {
        self.steppers = Some(steppers);
        self
    }

    /// The input of this frame, with its texts resolved.
    fn input_props(&mut self, theme: &Theme, id: Id, pending: bool, has_controls: bool) -> Input {
        Input {
            id,
            name: self
                .input
                .name(theme, self.family, self.common.label.as_deref()),
            placeholder: self.input.placeholder(theme, self.family),
            font: FontId::monospace(theme.tu(field_font(&self.common))),
            suffix: self.suffix.take(),
            invalid: false,
            pending,
            keep: has_controls.then(|| du(self.units.unit_padding_x.or(dim::PAD_CARD))),
            unit_gap: du(self.units.unit_gap.or(dim::PAD_TIGHT)),
        }
    }

    /// The arrow keys as steps while the field takes them: focused, not blocked, and stepping.
    fn arrows(&self, ui: &mut Ui, taking: bool) -> i32 {
        if taking && self.step.is_some() {
            arrow_steps(ui.ctx(), Arrows::Vertical)
        } else {
            0
        }
    }

    /// The value `delta` steps from the typed text, or from the value when the text does not parse.
    fn stepped(&self, text: &str, delta: i32) -> Option<T> {
        let base = (self.parse)(text).unwrap_or_else(|| self.value.clone());
        self.step.as_ref().map(|step| step(&base, delta))
    }

    /// The value of edited text when focus leaves; invalid text rolls back and starts the pulse.
    fn typed(&self, memory: &mut Memory, formatted: String, now: f64) -> Option<T> {
        if memory.text == formatted {
            return None;
        }
        let parsed = (self.parse)(&memory.text);
        if parsed.is_none() {
            memory.text = formatted;
            memory.flash_until = Some(now + f64::from(ERROR_HOLD));
        }
        parsed
    }

    /// Shows `value` in the text and stores it; reports whether it changed.
    fn apply(&mut self, memory: &mut Memory, value: T) -> bool {
        memory.text = (self.format)(&value);
        let changed = value != *self.value;
        if changed {
            *self.value = value;
        }
        changed
    }

    /// Shows the field and reports whether a new value was committed.
    pub fn show(mut self, ui: &mut Ui) -> ValueResponse {
        let theme = Theme::get(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.next_auto_id().with(self.family);
        let input_id = id.with("input");
        let now = ctx.input(|input| input.time);
        let mut memory: Memory = ctx.data(|data| data.get_temp(id)).unwrap_or_default();
        let focused = ctx.memory(|mem| mem.has_focus(input_id));
        let formatted = (self.format)(self.value);
        if !focused {
            memory.text = formatted.clone();
        }
        let flash = memory.flash_until.filter(|until| now < *until);
        let external = self.common.external();
        let (blocked, state) = field_state(external, flash.is_some());
        let mut delta = self.arrows(ui, focused && !blocked);
        let pressed = Cell::new(0);
        let controls = self.controls(&pressed, blocked);
        let has_controls = controls.is_some();
        let pending = external == Some(ControlState::Pending);
        let input = Input {
            invalid: flash.is_some() || self.common.error.is_some(),
            ..self.input_props(&theme, input_id, pending, has_controls)
        };
        let field = Field::input(std::mem::take(&mut self.common), state, controls);
        let response = field
            .show(ui, |ui| input.show(ui, &theme, &mut memory.text))
            .control;
        delta += pressed.get();
        let lost = leave(ui, &response).lost;
        let commit = match (blocked, delta != 0, lost) {
            (true, _, _) | (false, false, false) => None,
            (false, true, _) => self.stepped(&memory.text, delta),
            (false, false, true) => self.typed(&mut memory, formatted, now),
        };
        let committed = commit.is_some_and(|value| self.apply(&mut memory, value));
        if flash.is_some() {
            ctx.request_repaint();
        }
        ctx.data_mut(|data| data.insert_temp(id, memory));
        ValueResponse {
            response,
            committed,
        }
    }

    /// The trailing views and the steppers; a stepper press leaves its step in `pressed`.
    fn controls<'p>(&mut self, pressed: &'p Cell<i32>, blocked: bool) -> Option<Slot<'p>>
    where
        'a: 'p,
    {
        let trailing = self.trailing.take();
        let steppers = self.steppers.take();
        if trailing.is_none() && steppers.is_none() {
            return None;
        }
        let side = self.common.metrics.slot_side();
        Some(Slot::ui(move |ui| {
            if let Some(add) = trailing {
                add(ui);
            }
            if let Some(steppers) = steppers {
                pressed.set(steppers.show(ui, side, blocked));
            }
        }))
    }
}

/// Whether input is blocked, and the state of the box: disabled wins, then the error pulse,
/// then the external state.
fn field_state(external: Option<ControlState>, flashing: bool) -> (bool, Option<ControlState>) {
    let blocked = external.is_some_and(ControlState::blocks_input);
    let state = match (external, flashing) {
        (Some(ControlState::Disabled), _) => external,
        (_, true) => Some(ControlState::Error),
        (_, false) => external,
    };
    (blocked, state)
}

fn field_font(common: &FieldCommon<'_>) -> f32 {
    common.metrics.text_style().size
}
