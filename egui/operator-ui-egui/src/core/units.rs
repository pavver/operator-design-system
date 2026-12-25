//! Design Units and Type Units, see `docs/foundations/units.md`.
//!
//! `1 DU = 4.0` points and never scales; `1 TU = 1.0 * text_scale` points.

use operator_ui_tokens::{DU_POINTS, TU_POINTS};

pub use operator_ui_tokens::dim;

/// Design Units to logical points.
pub const fn du(units: f32) -> f32 {
    units * DU_POINTS
}

/// Type Units to logical points at a text scale (`1.0` is 100%).
pub const fn tu(units: f32, text_scale: f32) -> f32 {
    units * TU_POINTS * text_scale
}

/// Milliseconds of a motion token in seconds.
pub fn secs(ms: u32) -> f32 {
    ms as f32 / 1000.0
}

/// The standard outline, `border` (`0.25 DU`), in points.
pub const BORDER: f32 = du(dim::BORDER);
/// The emphasis outline and focus ring, `border_thick` (`0.5 DU`), in points.
pub const BORDER_THICK: f32 = du(dim::BORDER_THICK);
/// The stroke of spinners and of the pending segment, `spinner_stroke`, in points.
pub const SPINNER_STROKE: f32 = du(dim::SPINNER_STROKE);

/// A metric prop: unset keeps the design-system value, set replaces it for one instance.
///
/// The value is in the unit of the prop, DU or TU, never in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metric(Option<f32>);

impl Metric {
    pub const UNSET: Metric = Metric(None);

    pub const fn set(value: f32) -> Self {
        Self(Some(value))
    }

    /// The value, or `default` when unset.
    pub fn or(self, default: f32) -> f32 {
        self.0.unwrap_or(default)
    }

    pub const fn is_set(self) -> bool {
        self.0.is_some()
    }
}

impl From<f32> for Metric {
    fn from(value: f32) -> Self {
        Self::set(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_map_to_points() {
        assert_eq!(du(2.5), 10.0);
        assert_eq!(tu(14.0, 1.0), 14.0);
        assert_eq!(tu(14.0, 1.5), 21.0);
    }

    #[test]
    fn an_unset_metric_keeps_the_default() {
        assert_eq!(Metric::UNSET.or(10.0), 10.0);
        assert_eq!(Metric::from(8.0).or(10.0), 8.0);
    }

    #[test]
    fn a_metric_knows_whether_it_is_set() {
        assert!(Metric::set(2.0).is_set());
        assert!(!Metric::UNSET.is_set());
    }
}
