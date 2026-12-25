//! Curves, motion modes and transition presets of `docs/foundations/motion.md`.

pub use operator_ui_tokens::motion as durations;

/// `cubic-bezier(x1, y1, x2, y2)` at progress `t`, as CSS computes it.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |a: f32, b: f32, s: f32| {
        let inverse = 1.0 - s;
        3.0 * inverse * inverse * s * a + 3.0 * inverse * s * s * b + s * s * s
    };
    let slope = |a: f32, b: f32, s: f32| {
        let inverse = 1.0 - s;
        3.0 * inverse * inverse * a + 6.0 * inverse * s * (b - a) + 3.0 * s * s * (1.0 - b)
    };
    let mut s = t;
    for _ in 0..8 {
        let error = curve(x1, x2, s) - t;
        let gradient = slope(x1, x2, s);
        if error.abs() < 1e-5 || gradient.abs() < 1e-6 {
            break;
        }
        s = (s - error / gradient).clamp(0.0, 1.0);
    }
    curve(y1, y2, s)
}

/// Standard: ordinary state colors, value jumps, transitions.
pub fn standard(t: f32) -> f32 {
    cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
}

/// Smooth: result exit fades.
pub fn smooth(t: f32) -> f32 {
    cubic_bezier(0.45, 0.0, 0.55, 1.0, t)
}

/// Linear: indicator slides, spinners, pending laps.
pub fn linear(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

/// How much movement the application allows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionMode {
    /// Transitions as resolved.
    #[default]
    Full,
    /// Movement and delays removed: every moving preset becomes `Fade`, `Expand` becomes `None`.
    Reduced,
    /// Every transition is `None`.
    Off,
}

/// A transition preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    None,
    Fade,
    /// Opacity and a scale from 95%.
    FadeScale,
    /// Opacity and a short move from a side.
    FadeSlide,
    /// A full move from a side, opacity unchanged.
    Slide,
    /// Opacity and a scale from 90% out of the anchor.
    Grow,
    Expand,
}

impl Preset {
    /// The preset after the motion mode.
    pub fn under(self, mode: MotionMode) -> Self {
        match (mode, self) {
            (MotionMode::Full, preset) => preset,
            (MotionMode::Off, _) | (MotionMode::Reduced, Preset::None | Preset::Expand) => {
                Preset::None
            }
            (MotionMode::Reduced, _) => Preset::Fade,
        }
    }
}

/// What a transition does to a layer at one progress, `0` hidden to `1` shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub opacity: f32,
    pub scale: f32,
    /// Share of the slide distance still left, `1` at the start.
    pub offset: f32,
}

impl Preset {
    /// The look at `progress` (already eased).
    pub fn frame(self, progress: f32) -> Frame {
        let p = progress.clamp(0.0, 1.0);
        let rest = 1.0 - p;
        match self {
            Preset::None => Frame {
                opacity: if p > 0.0 { 1.0 } else { 0.0 },
                scale: 1.0,
                offset: 0.0,
            },
            Preset::Fade | Preset::Expand => Frame {
                opacity: p,
                scale: 1.0,
                offset: 0.0,
            },
            Preset::FadeScale => Frame {
                opacity: p,
                scale: 0.95 + 0.05 * p,
                offset: 0.0,
            },
            Preset::Grow => Frame {
                opacity: p,
                scale: 0.9 + 0.1 * p,
                offset: 0.0,
            },
            Preset::FadeSlide => Frame {
                opacity: p,
                scale: 1.0,
                offset: rest,
            },
            Preset::Slide => Frame {
                opacity: 1.0,
                scale: 1.0,
                offset: rest,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curves_start_at_zero_and_end_at_one() {
        for curve in [standard, smooth, linear] {
            assert!(curve(0.0).abs() < 1e-3);
            assert!((curve(1.0) - 1.0).abs() < 1e-3);
        }
        assert!(
            standard(0.5) > 0.7,
            "standard is ahead of linear in its middle"
        );
    }

    #[test]
    fn reduced_motion_keeps_only_fades() {
        assert_eq!(Preset::FadeScale.under(MotionMode::Reduced), Preset::Fade);
        assert_eq!(Preset::Expand.under(MotionMode::Reduced), Preset::None);
        assert_eq!(Preset::Fade.under(MotionMode::Off), Preset::None);
        assert_eq!(Preset::Grow.under(MotionMode::Full), Preset::Grow);
    }

    #[test]
    fn a_frame_ends_at_rest() {
        let presets = [
            Preset::None,
            Preset::Fade,
            Preset::FadeScale,
            Preset::FadeSlide,
            Preset::Slide,
            Preset::Grow,
            Preset::Expand,
        ];
        for preset in presets {
            let end = preset.frame(1.0);
            assert_eq!(
                (end.opacity, end.scale, end.offset),
                (1.0, 1.0, 0.0),
                "{preset:?}"
            );
        }
        let start = |preset: Preset| {
            let frame = preset.frame(0.0);
            (frame.opacity, frame.scale, frame.offset)
        };
        assert_eq!(start(Preset::None), (0.0, 1.0, 0.0));
        assert_eq!(start(Preset::Grow), (0.0, 0.9, 0.0));
        assert_eq!(start(Preset::Slide), (1.0, 1.0, 1.0));
        assert_eq!(Preset::FadeScale.frame(0.0).scale, 0.95);
    }
}
