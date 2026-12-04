//! Enter and exit transitions shared by every component, see `docs/foundations/motion.md`.
//!
//! A [`Transition`] is a preset ([`TransitionKind`]) with a side and a duration from the motion
//! tokens. A component resolves its transition with [`resolve_transition`]: an instance prop
//! wins over an application override for the component family ([`MotionSettings`]), which wins
//! over the component default; the motion mode and the system reduced-motion preference apply
//! last. [`use_presence`] keeps an element mounted while its exit plays.

use leptos::prelude::*;
use operator_ui_tokens::motion;
use std::time::Duration;

/// The preset of a transition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransitionKind {
    /// Appears and disappears at once.
    None,
    /// Opacity only.
    #[default]
    Fade,
    /// Opacity and a scale from 95%.
    FadeScale,
    /// Opacity and a short move (`2 DU` by default) from a side.
    FadeSlide,
    /// A full move from a side, without opacity.
    Slide,
    /// Opacity and a scale from 90% out of the anchor (or the side it comes from); for layers
    /// that open from a control, such as menus and pickers.
    Grow,
    /// Height from zero, or width from zero for the `Start` and `End` sides; only [`Presence`](crate::components::presence::Presence) and
    /// [`Collapsible`](crate::components::accordion::Collapsible) support it, other components
    /// play it as [`TransitionKind::Fade`].
    Expand,
}

impl TransitionKind {
    /// Name used in the `data-op-tr-kind` attribute.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Fade => "fade",
            Self::FadeScale => "fade-scale",
            Self::FadeSlide => "fade-slide",
            Self::Slide => "slide",
            Self::Grow => "grow",
            Self::Expand => "expand",
        }
    }
}

/// The side a sliding transition comes from (enter) or leaves to (exit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransitionSide {
    /// Chosen by the component: away from the anchor, from the nearest edge, or in the direction
    /// of a tab switch. Without a component choice it is [`TransitionSide::Bottom`].
    #[default]
    Auto,
    Top,
    Bottom,
    Start,
    End,
}

/// An enter or exit transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Transition {
    pub kind: TransitionKind,
    pub side: TransitionSide,
    /// Duration in milliseconds; use a value from [`operator_ui_tokens::motion`].
    pub duration_ms: u32,
    /// Wait before the transition starts, in milliseconds; staggers items of a group.
    pub delay_ms: u32,
}

impl Default for Transition {
    fn default() -> Self {
        Self::fade(motion::FADE_MS)
    }
}

impl Transition {
    /// No transition.
    pub const NONE: Self = Self::new(TransitionKind::None, TransitionSide::Auto, 0);

    pub const fn new(kind: TransitionKind, side: TransitionSide, duration_ms: u32) -> Self {
        Self {
            kind,
            side,
            duration_ms,
            delay_ms: 0,
        }
    }

    pub const fn fade(duration_ms: u32) -> Self {
        Self::new(TransitionKind::Fade, TransitionSide::Auto, duration_ms)
    }

    pub const fn fade_scale(duration_ms: u32) -> Self {
        Self::new(TransitionKind::FadeScale, TransitionSide::Auto, duration_ms)
    }

    pub const fn fade_slide(side: TransitionSide, duration_ms: u32) -> Self {
        Self::new(TransitionKind::FadeSlide, side, duration_ms)
    }

    pub const fn slide(side: TransitionSide, duration_ms: u32) -> Self {
        Self::new(TransitionKind::Slide, side, duration_ms)
    }

    pub const fn grow(duration_ms: u32) -> Self {
        Self::new(TransitionKind::Grow, TransitionSide::Auto, duration_ms)
    }

    pub const fn expand(duration_ms: u32) -> Self {
        Self::new(TransitionKind::Expand, TransitionSide::Auto, duration_ms)
    }

    /// The same transition from another side.
    pub const fn with_side(self, side: TransitionSide) -> Self {
        Self { side, ..self }
    }

    /// The same transition with another duration.
    pub const fn with_duration(self, duration_ms: u32) -> Self {
        Self {
            duration_ms,
            ..self
        }
    }

    /// The same transition starting after `delay_ms`.
    pub const fn with_delay(self, delay_ms: u32) -> Self {
        Self { delay_ms, ..self }
    }

    /// The transition of item `index` in a group whose items start `motion::STAGGER_MS` apart.
    pub const fn staggered(self, index: usize) -> Self {
        self.with_delay(index as u32 * motion::STAGGER_MS)
    }

    /// Time from the start until the transition ends.
    pub const fn total_ms(self) -> u32 {
        self.duration_ms + self.delay_ms
    }

    /// True when nothing is played.
    pub fn is_none(self) -> bool {
        self.kind == TransitionKind::None || self.duration_ms == 0
    }

    /// The transition for reduced motion: movement and delays are removed, a fade stays.
    pub fn reduced(self) -> Self {
        match self.kind {
            TransitionKind::FadeScale
            | TransitionKind::FadeSlide
            | TransitionKind::Slide
            | TransitionKind::Grow => Self::fade(self.duration_ms),
            TransitionKind::Expand => Self::NONE,
            TransitionKind::None | TransitionKind::Fade => self.with_delay(0),
        }
    }

    /// Replaces [`TransitionSide::Auto`] with `side`.
    pub fn resolve_side(self, side: TransitionSide) -> Self {
        if self.side == TransitionSide::Auto {
            self.with_side(side)
        } else {
            self
        }
    }

    /// CSS variables read by the shared `op-tr-in` and `op-tr-out` keyframes.
    pub fn css_vars(self) -> String {
        let (opacity, scale, distance) = match self.kind {
            TransitionKind::None | TransitionKind::Expand => ("1", "1", None),
            TransitionKind::Fade => ("0", "1", None),
            TransitionKind::FadeScale => ("0", "0.95", None),
            TransitionKind::Grow => ("0", "0.9", None),
            TransitionKind::FadeSlide => (
                "0",
                "1",
                Some("var(--op-tr-distance, calc(var(--op-du) * 2))"),
            ),
            TransitionKind::Slide => ("1", "1", Some("100%")),
        };
        let (x, y) = match (distance, self.side) {
            (None, _) => ("0px".to_string(), "0px".to_string()),
            (Some(d), TransitionSide::Top) => ("0px".to_string(), format!("calc({d} * -1)")),
            (Some(d), TransitionSide::Bottom | TransitionSide::Auto) => {
                ("0px".to_string(), d.to_string())
            }
            (Some(d), TransitionSide::Start) => (format!("calc({d} * -1)"), "0px".to_string()),
            (Some(d), TransitionSide::End) => (d.to_string(), "0px".to_string()),
        };
        // Grow scales out of the side it comes from; a layer replaces it with its anchor point.
        let origin = match self.side {
            TransitionSide::Auto => "center",
            TransitionSide::Top => "top",
            TransitionSide::Bottom => "bottom",
            TransitionSide::Start => "left",
            TransitionSide::End => "right",
        };
        let justify = if self.side == TransitionSide::End {
            "flex-end"
        } else {
            "flex-start"
        };
        format!(
            "--op-tr-duration:{}ms;--op-tr-delay:{}ms;--op-tr-opacity:{opacity};--op-tr-scale:{scale};--op-tr-x:{x};--op-tr-y:{y};--op-tr-origin:{origin};--op-tr-justify:{justify};",
            self.duration_ms, self.delay_ms
        )
    }

    /// Value of the `data-op-tr-kind` attribute for wrappers that support `expand`: `expand`
    /// for height, `expand-x` for width (`Start` and `End` sides).
    pub fn kind_attr(self) -> Option<&'static str> {
        match (self.kind, self.side) {
            (TransitionKind::Expand, TransitionSide::Start | TransitionSide::End) => {
                Some("expand-x")
            }
            (TransitionKind::Expand, _) => Some("expand"),
            _ => None,
        }
    }
}

/// Default of layers that open from a control, such as menus and pickers: `grow` over `fade`.
pub const GROW_FROM_ANCHOR: Transition = Transition::grow(motion::FADE_MS);

/// How much motion the application plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionMode {
    /// Every transition as specified.
    #[default]
    Full,
    /// Movement removed, fades kept ([`Transition::reduced`]).
    Reduced,
    /// No enter and exit transitions.
    Off,
}

/// Whether a transition is played when an element appears or disappears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransitionPhase {
    Enter,
    Exit,
}

/// Application-wide transition settings, provided with [`provide_motion_settings`].
#[derive(Clone, Debug, PartialEq)]
pub struct MotionSettings {
    pub mode: MotionMode,
    /// Applies [`MotionMode::Reduced`] while the system asks for reduced motion.
    pub follow_system: bool,
    /// Transitions of a component family (the component name in kebab case, such as `tooltip`
    /// or `dialog`) that replace the component defaults; `None` keeps the default.
    pub overrides: Vec<FamilyTransitions>,
}

impl Default for MotionSettings {
    fn default() -> Self {
        Self {
            mode: MotionMode::Full,
            follow_system: true,
            overrides: Vec::new(),
        }
    }
}

/// Enter and exit transitions of one component family.
#[derive(Clone, Debug, PartialEq)]
pub struct FamilyTransitions {
    pub family: &'static str,
    pub enter: Option<Transition>,
    pub exit: Option<Transition>,
}

impl FamilyTransitions {
    pub fn new(family: &'static str) -> Self {
        Self {
            family,
            enter: None,
            exit: None,
        }
    }

    pub fn enter(mut self, transition: Transition) -> Self {
        self.enter = Some(transition);
        self
    }

    pub fn exit(mut self, transition: Transition) -> Self {
        self.exit = Some(transition);
        self
    }

    /// The same transition for both phases.
    pub fn both(self, transition: Transition) -> Self {
        self.enter(transition).exit(transition)
    }
}

#[derive(Clone, Copy)]
struct MotionContext(Signal<MotionSettings>);

/// Provides transition settings to the components below; settings may change at runtime.
pub fn provide_motion_settings(settings: impl Into<Signal<MotionSettings>>) {
    provide_context(MotionContext(settings.into()));
}

/// True while the system asks for reduced motion.
pub fn system_prefers_reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// The transition a component plays now: the instance prop, else the family override, else
/// `default`; then the motion mode and the system preference.
pub fn resolve_transition(
    family: &'static str,
    phase: TransitionPhase,
    instance: Option<Transition>,
    default: Transition,
) -> Transition {
    // A component closing while its page is torn down may outlive the settings it was given.
    let settings = use_context::<MotionContext>().and_then(|c| c.0.try_get_untracked());
    let settings = settings.unwrap_or_default();
    resolve_with(
        &settings,
        system_prefers_reduced_motion(),
        family,
        phase,
        instance,
        default,
    )
}

/// [`resolve_transition`] with explicit settings and system preference.
pub fn resolve_with(
    settings: &MotionSettings,
    system_reduced: bool,
    family: &'static str,
    phase: TransitionPhase,
    instance: Option<Transition>,
    default: Transition,
) -> Transition {
    let family_override = settings
        .overrides
        .iter()
        .rev()
        .find(|o| o.family == family)
        .and_then(|o| match phase {
            TransitionPhase::Enter => o.enter,
            TransitionPhase::Exit => o.exit,
        });
    let chosen = instance.or(family_override).unwrap_or(default);
    let mode = if settings.mode == MotionMode::Full && settings.follow_system && system_reduced {
        MotionMode::Reduced
    } else {
        settings.mode
    };
    match mode {
        MotionMode::Full => chosen,
        MotionMode::Reduced => chosen.reduced(),
        MotionMode::Off => Transition::NONE,
    }
}

/// Mount state of an element with enter and exit transitions, from [`use_presence`].
#[derive(Clone, Copy)]
pub struct PresenceState {
    /// True while the element is open or its exit is playing; render the element only then.
    pub mounted: Signal<bool>,
    /// The playing phase: `Some(Enter)` after opening, `Some(Exit)` while leaving, `None` when
    /// no transition applies.
    pub phase: Signal<Option<TransitionPhase>>,
    /// The resolved transition of the current phase.
    pub transition: Signal<Transition>,
}

impl PresenceState {
    /// Value of the `data-op-tr` attribute: `in` or `out`, absent without a transition.
    pub fn attr(self) -> Signal<Option<&'static str>> {
        let phase = self.phase;
        let transition = self.transition;
        Signal::derive(move || {
            if transition.get().is_none() {
                return None;
            }
            phase.get().map(|p| match p {
                TransitionPhase::Enter => "in",
                TransitionPhase::Exit => "out",
            })
        })
    }

    /// True while the exit plays.
    pub fn leaving(self) -> Signal<bool> {
        let phase = self.phase;
        Signal::derive(move || phase.get() == Some(TransitionPhase::Exit))
    }
}

/// Inputs of [`use_presence`].
pub struct PresenceOptions {
    /// Family name for application overrides, such as `tooltip`.
    pub family: &'static str,
    /// Instance enter transition (a component prop).
    pub enter: Signal<Option<Transition>>,
    /// Instance exit transition (a component prop).
    pub exit: Signal<Option<Transition>>,
    pub default_enter: Transition,
    pub default_exit: Transition,
}

/// Keeps an element mounted while its exit transition plays.
///
/// Opening mounts the element and starts the enter phase; closing starts the exit phase and
/// unmounts after its duration. Opening again during the exit cancels it.
pub fn use_presence(open: Signal<bool>, options: PresenceOptions) -> PresenceState {
    let PresenceOptions {
        family,
        enter,
        exit,
        default_enter,
        default_exit,
    } = options;
    let mounted = RwSignal::new(false);
    let phase = RwSignal::new(None::<TransitionPhase>);
    let transition = RwSignal::new(Transition::NONE);
    let generation = StoredValue::new(0_u64);

    Effect::new(move |_| {
        let is_open = open.get();
        generation.update_value(|g| *g += 1);
        if is_open {
            let t = resolve_transition(
                family,
                TransitionPhase::Enter,
                enter.get_untracked(),
                default_enter,
            );
            transition.set(t);
            phase.set((!t.is_none()).then_some(TransitionPhase::Enter));
            mounted.set(true);
        } else if mounted.get_untracked() {
            let t = resolve_transition(
                family,
                TransitionPhase::Exit,
                exit.get_untracked(),
                default_exit,
            );
            if t.is_none() {
                phase.set(None);
                mounted.set(false);
                return;
            }
            transition.set(t);
            phase.set(Some(TransitionPhase::Exit));
            let started = generation.get_value();
            set_timeout(
                move || {
                    if generation.try_get_value() == Some(started) {
                        let _ = phase.try_set(None);
                        let _ = mounted.try_set(false);
                    }
                },
                Duration::from_millis(u64::from(t.total_ms())),
            );
        }
    });

    PresenceState {
        mounted: mounted.into(),
        phase: phase.into(),
        transition: transition.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stagger_and_reduced_grow() {
        let t = Transition::grow(150).staggered(3);
        assert_eq!(t.delay_ms, 3 * motion::STAGGER_MS);
        assert_eq!(t.total_ms(), 150 + 3 * motion::STAGGER_MS);
        assert_eq!(t.reduced(), Transition::fade(150));
        assert_eq!(
            Transition::expand(200)
                .with_side(TransitionSide::End)
                .kind_attr(),
            Some("expand-x")
        );
        assert_eq!(Transition::expand(200).kind_attr(), Some("expand"));
        assert_eq!(Transition::fade(150).kind_attr(), None);
    }

    fn settings(mode: MotionMode) -> MotionSettings {
        MotionSettings {
            mode,
            ..MotionSettings::default()
        }
    }

    #[test]
    fn instance_wins_over_family_and_default() {
        let mut s = settings(MotionMode::Full);
        s.overrides
            .push(FamilyTransitions::new("tooltip").both(Transition::fade_scale(200)));
        let instance = Some(Transition::slide(TransitionSide::Start, 300));
        let t = resolve_with(
            &s,
            false,
            "tooltip",
            TransitionPhase::Enter,
            instance,
            Transition::fade(150),
        );
        assert_eq!(t, Transition::slide(TransitionSide::Start, 300));
        let t = resolve_with(
            &s,
            false,
            "tooltip",
            TransitionPhase::Exit,
            None,
            Transition::fade(150),
        );
        assert_eq!(t, Transition::fade_scale(200));
        let t = resolve_with(
            &s,
            false,
            "menu",
            TransitionPhase::Exit,
            None,
            Transition::fade(150),
        );
        assert_eq!(t, Transition::fade(150));
    }

    #[test]
    fn later_override_of_a_family_wins() {
        let mut s = settings(MotionMode::Full);
        s.overrides
            .push(FamilyTransitions::new("dialog").enter(Transition::fade(100)));
        s.overrides
            .push(FamilyTransitions::new("dialog").enter(Transition::fade(300)));
        let t = resolve_with(
            &s,
            false,
            "dialog",
            TransitionPhase::Enter,
            None,
            Transition::NONE,
        );
        assert_eq!(t, Transition::fade(300));
    }

    #[test]
    fn modes_and_system_preference() {
        let slide = Transition::slide(TransitionSide::End, 200);
        let off = settings(MotionMode::Off);
        assert!(
            resolve_with(
                &off,
                false,
                "sheet",
                TransitionPhase::Enter,
                Some(slide),
                slide
            )
            .is_none()
        );
        let reduced = settings(MotionMode::Reduced);
        assert_eq!(
            resolve_with(
                &reduced,
                false,
                "sheet",
                TransitionPhase::Enter,
                None,
                slide
            ),
            Transition::fade(200)
        );
        let full = settings(MotionMode::Full);
        assert_eq!(
            resolve_with(&full, true, "sheet", TransitionPhase::Enter, None, slide),
            Transition::fade(200)
        );
        let ignore = MotionSettings {
            follow_system: false,
            ..settings(MotionMode::Full)
        };
        assert_eq!(
            resolve_with(&ignore, true, "sheet", TransitionPhase::Enter, None, slide),
            slide
        );
    }

    #[test]
    fn reduced_removes_movement() {
        assert_eq!(Transition::fade_scale(150).reduced(), Transition::fade(150));
        assert_eq!(
            Transition::fade_slide(TransitionSide::Top, 150).reduced(),
            Transition::fade(150)
        );
        assert!(Transition::expand(200).reduced().is_none());
        assert_eq!(Transition::fade(150).reduced(), Transition::fade(150));
    }

    #[test]
    fn css_vars_follow_the_side() {
        let v = Transition::slide(TransitionSide::Start, 200).css_vars();
        assert!(v.contains("--op-tr-x:calc(100% * -1)"));
        assert!(v.contains("--op-tr-opacity:1"));
        let v = Transition::fade_slide(TransitionSide::Top, 150).css_vars();
        assert!(v.contains("--op-tr-y:calc(var(--op-tr-distance, calc(var(--op-du) * 2)) * -1)"));
        assert!(v.contains("--op-tr-duration:150ms"));
        let v = Transition::fade_scale(150).css_vars();
        assert!(v.contains("--op-tr-scale:0.95"));
    }

    #[test]
    fn auto_side_is_resolved_only_when_auto() {
        let t = Transition::fade_slide(TransitionSide::Auto, 150).resolve_side(TransitionSide::End);
        assert_eq!(t.side, TransitionSide::End);
        let t = Transition::fade_slide(TransitionSide::Top, 150).resolve_side(TransitionSide::End);
        assert_eq!(t.side, TransitionSide::Top);
    }
}
