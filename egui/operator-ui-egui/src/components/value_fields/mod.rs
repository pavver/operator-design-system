//! The value fields of `docs/components/value-fields.md`: typed text fields on the
//! [`Field`](crate::components::field::Field) shell.
//!
//! Ported so far: `ParsedField`, the shared base, and `NumberField`.

mod input;
mod number;
mod number_text;
mod parsed;
mod steppers;

pub use number::NumberField;
pub use number_text::{clamp, format_number, parse_number, step_number};
pub use parsed::{Format, Parse, ParsedField, Step, Trailing, UnitMetrics, ValueResponse};

/// The change of `docs/changes/value-fields/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-1030-range-one-calendar";

#[cfg(test)]
mod tests;
