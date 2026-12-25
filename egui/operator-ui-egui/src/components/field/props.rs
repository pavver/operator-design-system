//! The props every field-based input shares, and the builder methods that set them.

use super::{FieldMetrics, FieldVariant, Slot};
use crate::core::state::ControlState;
use crate::core::theme::Theme;

/// What the field shell and every input built on it take.
pub struct FieldCommon<'a> {
    pub label: Option<String>,
    pub hint: Option<String>,
    pub error: Option<String>,
    pub variant: FieldVariant,
    /// An external state; it replaces the input's own state.
    pub state: Option<ControlState>,
    pub enabled: bool,
    pub metrics: FieldMetrics,
    pub prepend: Option<Slot<'a>>,
    pub append: Option<Slot<'a>>,
    pub before: Option<Slot<'a>>,
    pub after: Option<Slot<'a>>,
    pub label_slot: Option<Slot<'a>>,
    pub hint_slot: Option<Slot<'a>>,
}

impl Default for FieldCommon<'_> {
    fn default() -> Self {
        Self {
            label: None,
            hint: None,
            error: None,
            variant: FieldVariant::Outlined,
            state: None,
            enabled: true,
            metrics: FieldMetrics::default(),
            prepend: None,
            append: None,
            before: None,
            after: None,
            label_slot: None,
            hint_slot: None,
        }
    }
}

impl FieldCommon<'_> {
    /// The state set from outside: disabled wins, then the `state` prop.
    pub fn external(&self) -> Option<ControlState> {
        if self.enabled {
            self.state
        } else {
            Some(ControlState::Disabled)
        }
    }
}

/// The builder methods of the field props.
pub trait FieldProps<'a>: Sized {
    fn common(&mut self) -> &mut FieldCommon<'a>;

    /// Text above the box; inputs also take it as their accessible name.
    fn label(mut self, label: impl Into<String>) -> Self {
        self.common().label = Some(label.into());
        self
    }

    /// Text below the box.
    fn hint(mut self, hint: impl Into<String>) -> Self {
        self.common().hint = Some(hint.into());
        self
    }

    /// Error text below the box; it replaces the hint and outlines the box in `error`.
    fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.common().error = error.map(Into::into);
        self
    }

    fn variant(mut self, variant: FieldVariant) -> Self {
        self.common().variant = variant;
        self
    }

    /// An external state; `None` keeps the input's own.
    fn state(mut self, state: Option<ControlState>) -> Self {
        self.common().state = state;
        self
    }

    fn enabled(mut self, enabled: bool) -> Self {
        self.common().enabled = enabled;
        self
    }

    fn metrics(mut self, metrics: FieldMetrics) -> Self {
        self.common().metrics = metrics;
        self
    }

    /// Inside the box, before the control.
    fn prepend(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().prepend = Some(slot.into());
        self
    }

    /// Inside the box, after the control and before built-in buttons.
    fn append(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().append = Some(slot.into());
        self
    }

    /// Outside the box, before it on the same row.
    fn before(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().before = Some(slot.into());
        self
    }

    /// Outside the box, after it on the same row.
    fn after(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().after = Some(slot.into());
        self
    }

    /// Replaces the label.
    fn label_slot(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().label_slot = Some(slot.into());
        self
    }

    /// Replaces the hint and the error line.
    fn hint_slot(mut self, slot: impl Into<Slot<'a>>) -> Self {
        self.common().hint_slot = Some(slot.into());
        self
    }
}

/// The text props of an input: its placeholder and its accessible name without a label.
#[derive(Clone, Debug, Default)]
pub struct InputText {
    pub placeholder: Option<String>,
    pub aria_label: Option<String>,
}

impl InputText {
    /// The placeholder: the prop, else the `<family>.placeholder` string.
    pub fn placeholder(&self, theme: &Theme, family: &str) -> String {
        theme.text(
            self.placeholder.as_deref(),
            &format!("{family}.placeholder"),
        )
    }

    /// The accessible name: the visible label, else the prop, else the `<family>.label` string.
    pub fn name(&self, theme: &Theme, family: &str, label: Option<&str>) -> String {
        match label {
            Some(label) => label.to_owned(),
            None => theme.text(self.aria_label.as_deref(), &format!("{family}.label")),
        }
    }
}

/// The builder methods of the input text props.
pub trait InputProps<'a>: FieldProps<'a> {
    fn input(&mut self) -> &mut InputText;

    /// Shown while the input is empty.
    fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.input().placeholder = Some(placeholder.into());
        self
    }

    /// The accessible name when there is no label.
    fn aria_label(mut self, name: impl Into<String>) -> Self {
        self.input().aria_label = Some(name.into());
        self
    }
}
