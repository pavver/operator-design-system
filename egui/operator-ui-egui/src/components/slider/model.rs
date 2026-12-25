//! The arithmetic of a slider: snapping, the value text, ticks, key steps and the glide of a jump.

use crate::core::motion::{durations, standard};
use crate::core::units::secs;

/// The range and step of a slider; a step of `0` is continuous.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Scale {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl Scale {
    /// `value` on the step grid from `min`, within the range.
    pub fn snap(&self, value: f32) -> f32 {
        let value = value.clamp(self.min, self.max.max(self.min));
        if self.step <= 0.0 {
            return value;
        }
        (self.min + ((value - self.min) / self.step).round() * self.step)
            .clamp(self.min, self.max.max(self.min))
    }

    /// The share of the range below `value`, `0` to `1`.
    pub fn fraction(&self, value: f32) -> f32 {
        if self.max > self.min {
            ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The value at a share of the range, snapped.
    pub fn at(&self, fraction: f32) -> f32 {
        self.snap(self.min + fraction.clamp(0.0, 1.0) * (self.max - self.min))
    }

    /// One key step: the step, or 1% of the range for a continuous slider.
    pub fn key_step(&self) -> f32 {
        if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) / 100.0
        }
    }

    /// The shares of the inner tick positions, between the ends.
    pub fn ticks(&self) -> Vec<f32> {
        if self.step <= 0.0 || self.max <= self.min {
            return Vec::new();
        }
        let span = self.max - self.min;
        let count = (span / self.step) as usize;
        (1..count).map(|i| i as f32 * self.step / span).collect()
    }

    /// The tooltip text: an integer or one decimal over a range wider than one unit, two
    /// decimals otherwise.
    pub fn text(&self, value: f32) -> String {
        match (self.max - self.min > 1.0, value.fract() == 0.0) {
            (true, true) => format!("{value:.0}"),
            (true, false) => format!("{value:.1}"),
            (false, _) => format!("{value:.2}"),
        }
    }
}

/// A jump of the thumb from one value to another over `segment_slide`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Glide {
    pub from: f32,
    pub to: f32,
    pub start: f64,
}

impl Glide {
    /// Resting at `value`.
    pub const fn rest(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: f64::NEG_INFINITY,
        }
    }

    /// The shown value at `now`.
    pub fn at(&self, now: f64) -> f32 {
        let t = ((now - self.start) as f32 / secs(durations::SEGMENT_SLIDE_MS)).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * standard(t)
    }

    /// Whether the glide still moves at `now`.
    pub fn moves(&self, now: f64) -> bool {
        self.from != self.to && self.at(now) != self.to
    }

    /// A glide from where this one is at `now` to `to`.
    pub fn toward(&self, to: f32, now: f64) -> Self {
        Self {
            from: self.at(now),
            to,
            start: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPPED: Scale = Scale {
        min: 0.0,
        max: 10.0,
        step: 2.0,
    };

    #[test]
    fn values_snap_to_the_grid_within_the_range() {
        assert_eq!(STEPPED.snap(3.1), 4.0);
        assert_eq!(STEPPED.snap(2.9), 2.0);
        assert_eq!(STEPPED.snap(12.0), 10.0);
        assert_eq!(STEPPED.snap(-1.0), 0.0);
        let smooth = Scale {
            step: 0.0,
            ..STEPPED
        };
        assert_eq!(smooth.snap(3.3), 3.3);
    }

    #[test]
    fn fractions_map_both_ways() {
        assert_eq!(STEPPED.fraction(5.0), 0.5);
        assert_eq!(STEPPED.at(0.55), 6.0);
        assert_eq!(STEPPED.at(2.0), 10.0);
        let empty = Scale {
            max: 0.0,
            ..STEPPED
        };
        assert_eq!(empty.fraction(5.0), 0.0);
    }

    #[test]
    fn a_key_moves_one_step_or_one_percent() {
        assert_eq!(STEPPED.key_step(), 2.0);
        let smooth = Scale {
            step: 0.0,
            ..STEPPED
        };
        assert_eq!(smooth.key_step(), 0.1);
    }

    #[test]
    fn ticks_sit_between_the_ends() {
        assert_eq!(STEPPED.ticks(), vec![0.2, 0.4, 0.6, 0.8]);
        assert!(
            Scale {
                step: 0.0,
                ..STEPPED
            }
            .ticks()
            .is_empty()
        );
        assert!(
            Scale {
                max: 0.0,
                ..STEPPED
            }
            .ticks()
            .is_empty()
        );
    }

    #[test]
    fn the_text_follows_the_range() {
        assert_eq!(STEPPED.text(4.0), "4");
        assert_eq!(STEPPED.text(4.3), "4.3");
        let unit = Scale {
            min: 0.0,
            max: 1.0,
            step: 0.0,
        };
        assert_eq!(unit.text(0.5), "0.50");
    }

    #[test]
    fn a_range_away_from_zero_keeps_its_offset() {
        let offset = Scale {
            min: 10.0,
            max: 20.0,
            step: 2.5,
        };
        assert_eq!(offset.snap(13.4), 12.5);
        assert_eq!(offset.fraction(15.0), 0.5);
        assert_eq!(offset.at(0.5), 15.0);
        assert_eq!(offset.ticks(), vec![0.25, 0.5, 0.75]);
        assert_eq!(
            Scale {
                step: 0.0,
                ..offset
            }
            .key_step(),
            0.1
        );
        let narrow = Scale {
            min: 5.0,
            max: 5.5,
            step: 0.0,
        };
        assert_eq!(narrow.text(5.25), "5.25");
    }

    #[test]
    fn a_glide_starts_from_where_it_was() {
        let glide = Glide::rest(2.0).toward(10.0, 5.0);
        assert_eq!(glide.at(5.0), 2.0);
        assert_eq!(glide.at(6.0), 10.0);
    }

    #[test]
    fn a_glide_eases_to_its_target() {
        let glide = Glide::rest(0.0).toward(10.0, 1.0);
        assert_eq!(glide.at(1.0), 0.0);
        assert!(glide.at(1.075) > 0.0 && glide.at(1.075) < 10.0);
        assert_eq!(glide.at(1.2), 10.0);
        assert!(glide.moves(1.1) && !glide.moves(1.2));
        assert!(!Glide::rest(3.0).moves(0.0));
    }
}
