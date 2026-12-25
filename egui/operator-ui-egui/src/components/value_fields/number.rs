//! `NumberField`: a number with an optional unit, stepped by the arrows and the optional − and +
//! buttons within its bounds.

use egui::Ui;

use super::number_text::{format_number, parse_number, step_number};
use super::parsed::{ParsedField, UnitMetrics, ValueResponse};
use super::steppers::{Stepper, Steppers};
use crate::components::field::{FieldCommon, FieldProps, InputProps, InputText};
use crate::core::icon::{Icon, icons};
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

/// The texts and icons of the steppers; unset resolves through the theme.
#[derive(Clone, Debug, Default)]
struct StepperProps {
    increase_label: Option<String>,
    decrease_label: Option<String>,
    increase_icon: Option<Icon>,
    decrease_icon: Option<Icon>,
}

/// A number input; the value is `None` when the field is empty and `allow_empty` is set.
pub struct NumberField<'a> {
    value: &'a mut Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    decimals: u8,
    unit: Option<String>,
    allow_empty: bool,
    steppers: bool,
    stepper_props: StepperProps,
    common: FieldCommon<'a>,
    input: InputText,
    units: UnitMetrics,
}

impl<'a> FieldProps<'a> for NumberField<'a> {
    fn common(&mut self) -> &mut FieldCommon<'a> {
        &mut self.common
    }
}

impl<'a> InputProps<'a> for NumberField<'a> {
    fn input(&mut self) -> &mut InputText {
        &mut self.input
    }
}

impl<'a> NumberField<'a> {
    pub fn new(value: &'a mut Option<f64>) -> Self {
        Self {
            value,
            min: None,
            max: None,
            step: 1.0,
            decimals: 3,
            unit: None,
            allow_empty: false,
            steppers: false,
            stepper_props: StepperProps::default(),
            common: FieldCommon::default(),
            input: InputText::default(),
            units: UnitMetrics::default(),
        }
    }

    /// The smallest value accepted and stepped to.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// The largest value accepted and stepped to.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// The step of the arrows and the steppers, `1` by default.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Fraction digits shown at most, `3` by default.
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// The unit after the value, such as `°C`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Accepts an empty field as no value.
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.allow_empty = allow;
        self
    }

    /// Shows − and + buttons after the value.
    pub fn steppers(mut self, steppers: bool) -> Self {
        self.steppers = steppers;
        self
    }

    pub fn increase_label(mut self, text: impl Into<String>) -> Self {
        self.stepper_props.increase_label = Some(text.into());
        self
    }

    pub fn decrease_label(mut self, text: impl Into<String>) -> Self {
        self.stepper_props.decrease_label = Some(text.into());
        self
    }

    pub fn increase_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.stepper_props.increase_icon = Some(icon.into());
        self
    }

    pub fn decrease_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.stepper_props.decrease_icon = Some(icon.into());
        self
    }

    pub fn unit_metrics(mut self, metrics: UnitMetrics) -> Self {
        self.units = metrics;
        self
    }

    /// Shows the field and reports whether a new value was committed.
    pub fn show(self, ui: &mut Ui) -> ValueResponse {
        let theme = Theme::get(ui.ctx());
        let Self {
            value,
            min,
            max,
            step,
            decimals,
            allow_empty,
            ..
        } = self;
        let steppers = self
            .steppers
            .then(|| stepper_buttons(&theme, &self.stepper_props, *value, (min, max)));
        let mut field = ParsedField::new(
            value,
            move |v: &Option<f64>| v.map(|v| format_number(v, decimals)).unwrap_or_default(),
            move |text| parse_bounded(text, min, max, allow_empty),
        )
        .on_step(move |v, delta| {
            let from = v.unwrap_or_else(|| min.unwrap_or(0.0));
            Some(step_number(from, delta, step, min, max))
        })
        .family("number-field")
        .props(self.common, self.input)
        .unit_metrics(self.units);
        if let Some(unit) = self.unit {
            field = field.suffix(unit);
        }
        if let Some(steppers) = steppers {
            field = field.steppers(steppers);
        }
        field.show(ui)
    }
}

/// The value of `text`: empty is no value when allowed; a number outside the bounds is invalid.
pub(super) fn parse_bounded(
    text: &str,
    min: Option<f64>,
    max: Option<f64>,
    allow_empty: bool,
) -> Option<Option<f64>> {
    if text.trim().is_empty() {
        return allow_empty.then_some(None);
    }
    let value = parse_number(text)?;
    let inside = min.is_none_or(|m| value >= m) && max.is_none_or(|m| value <= m);
    inside.then_some(Some(value))
}

/// The − and + buttons; a button at its bound is off.
fn stepper_buttons(
    theme: &Theme,
    props: &StepperProps,
    value: Option<f64>,
    (min, max): (Option<f64>, Option<f64>),
) -> Steppers {
    let at_min = matches!((value, min), (Some(v), Some(m)) if v <= m);
    let at_max = matches!((value, max), (Some(v), Some(m)) if v >= m);
    Steppers {
        decrease: Stepper {
            icon: theme.icon(
                props.decrease_icon,
                "number-field.decrease",
                Icon::system(&icons::REMOVE),
            ),
            label: theme.text(props.decrease_label.as_deref(), "number-field.decrease"),
            enabled: !at_min,
        },
        increase: Stepper {
            icon: theme.icon(
                props.increase_icon,
                "number-field.increase",
                Icon::system(&icons::ADD),
            ),
            label: theme.text(props.increase_label.as_deref(), "number-field.increase"),
            enabled: !at_max,
        },
        icon_size: du(dim::ICON_FIELD),
    }
}
