//! Options of a [`DropdownMenu`](super::DropdownMenu).

use leptos::prelude::*;

/// One choice: the committed value and the text shown for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownOption {
    /// Committed value.
    pub value: String,
    /// Text shown in the list and in the field; the value when empty.
    pub label: String,
}

impl DropdownOption {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The text shown for the option.
    pub fn text(&self) -> &str {
        if self.label.is_empty() {
            &self.value
        } else {
            &self.label
        }
    }
}

impl From<String> for DropdownOption {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for DropdownOption {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// Options of a dropdown: a fixed list or a signal, for example one that follows the language.
#[derive(Clone, Copy)]
pub struct DropdownOptions(pub Signal<Vec<DropdownOption>>);

impl From<Signal<Vec<DropdownOption>>> for DropdownOptions {
    fn from(s: Signal<Vec<DropdownOption>>) -> Self {
        Self(s)
    }
}

impl From<Memo<Vec<DropdownOption>>> for DropdownOptions {
    fn from(s: Memo<Vec<DropdownOption>>) -> Self {
        Self(s.into())
    }
}

impl From<RwSignal<Vec<DropdownOption>>> for DropdownOptions {
    fn from(s: RwSignal<Vec<DropdownOption>>) -> Self {
        Self(s.into())
    }
}

impl From<Vec<DropdownOption>> for DropdownOptions {
    fn from(v: Vec<DropdownOption>) -> Self {
        Self(Signal::stored(v))
    }
}

impl From<Vec<String>> for DropdownOptions {
    fn from(v: Vec<String>) -> Self {
        Self(Signal::stored(v.into_iter().map(Into::into).collect()))
    }
}

impl From<Vec<&str>> for DropdownOptions {
    fn from(v: Vec<&str>) -> Self {
        Self(Signal::stored(v.into_iter().map(Into::into).collect()))
    }
}

/// The text shown in the field for `value`: the option's text, or the value itself.
pub(super) fn shown_text(options: &[DropdownOption], value: &str) -> String {
    options
        .iter()
        .find(|o| o.value == value)
        .map_or(value, DropdownOption::text)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shown_text_uses_label_then_value() {
        let options = [
            DropdownOption::new("sig").label("Significant digits"),
            DropdownOption::new("plain"),
        ];
        assert_eq!(shown_text(&options, "sig"), "Significant digits");
        assert_eq!(shown_text(&options, "plain"), "plain");
        assert_eq!(shown_text(&options, "unknown"), "unknown");
    }
}
