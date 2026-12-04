//! TabPanels: animated panels synchronized with a Tabs selection signal.

use crate::core::{
    Metric, Transition, TransitionPhase, TransitionSide, resolve_transition, root_class, root_style,
};
use leptos::context::Provider;
use leptos::prelude::*;
use operator_ui_tokens::motion;

pub(crate) const CSS: &str = include_str!("tab_panels.css");

/// Context shared between [`TabPanels`] and child [`TabPanel`] items.
#[derive(Clone, Copy)]
pub struct TabPanelsContext {
    pub value: Signal<usize>,
    pub animated: Signal<bool>,
    /// Enter transition of the panel that becomes active, with its side resolved.
    pub transition: Signal<Transition>,
    /// The panel playing its exit, if any.
    pub leaving: Signal<Option<usize>>,
    /// Exit transition of the leaving panel, with its side resolved.
    pub exit_transition: Signal<Transition>,
}

/// Default enter of a panel: a fade with a short move from below.
const PANEL_TRANSITION: Transition =
    Transition::fade_slide(TransitionSide::Bottom, motion::PANEL_SWITCH_MS);

/// Container for animated tab panels driven by a selected tab index.
#[component]
pub fn TabPanels(
    #[prop(into)] value: Signal<usize>,
    /// Plays the enter transition of a panel that becomes active.
    #[prop(default = true.into(), into)]
    animated: Signal<bool>,
    /// Enter transition of the active panel; the default is a fade with a `1 DU` move from
    /// below over `panel_switch` (`150 ms`). `Auto` follows the switch direction: a later tab
    /// enters from the end, an earlier one from the start.
    #[prop(optional, into)]
    enter: MaybeProp<Transition>,
    /// Exit transition of the previous panel, played over the entering one; the default is
    /// none: the previous panel hides at once. `Auto` leaves opposite to the entering side.
    #[prop(optional, into)]
    exit: MaybeProp<Transition>,
    /// Padding in DU (`--op-tab-panels-padding`).
    #[prop(optional, into)]
    padding: MaybeProp<f32>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let direction = RwSignal::new(TransitionSide::End);
    let leaving = RwSignal::new(None::<usize>);
    let exit_transition = RwSignal::new(Transition::NONE);
    let generation = StoredValue::new(0_u64);
    Effect::new(move |previous: Option<usize>| {
        let current = value.get();
        if let Some(previous) = previous
            && previous != current
        {
            let forward = current >= previous;
            direction.set(if forward {
                TransitionSide::End
            } else {
                TransitionSide::Start
            });
            generation.update_value(|g| *g += 1);
            let t = if animated.get_untracked() {
                resolve_transition(
                    "tab-panels",
                    TransitionPhase::Exit,
                    exit.get_untracked(),
                    Transition::NONE,
                )
                .resolve_side(if forward {
                    TransitionSide::Start
                } else {
                    TransitionSide::End
                })
            } else {
                Transition::NONE
            };
            if t.is_none() {
                leaving.set(None);
            } else {
                exit_transition.set(t);
                leaving.set(Some(previous));
                let started = generation.get_value();
                set_timeout(
                    move || {
                        if generation.try_get_value() == Some(started) {
                            let _ = leaving.try_set(None);
                        }
                    },
                    std::time::Duration::from_millis(u64::from(t.total_ms())),
                );
            }
        }
        current
    });
    let transition = Signal::derive(move || {
        if !animated.get() {
            return Transition::NONE;
        }
        let _ = value.get();
        resolve_transition(
            "tab-panels",
            TransitionPhase::Enter,
            enter.get(),
            PANEL_TRANSITION,
        )
        .resolve_side(direction.get())
    });
    // `Provider` below scopes it to this component's content; a bare `provide_context` would
    // also reach later siblings, which then keep a handle to a disposed context.
    let scoped_context = TabPanelsContext {
        value,
        animated,
        transition,
        leaving: leaving.into(),
        exit_transition: exit_transition.into(),
    };

    let metrics = vec![Metric::du("--op-tab-panels-padding", padding)];
    let class_fn = root_class("op-tab-panels", class);
    let style_fn = root_style(metrics, style);

    view! {
        <Provider value=scoped_context>
        <div
            class=class_fn
            style=style_fn
            data-animated=move || animated.get().then_some("")
        >
            {children()}
        </div>
        </Provider>
    }
}

/// A single panel inside [`TabPanels`], visible when its index matches the selected tab.
#[component]
pub fn TabPanel(
    index: usize,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_context::<TabPanelsContext>();
    let class_fn = root_class("op-tab-panel", class);
    let style_fn = root_style(vec![], style);

    let is_active = move || ctx.map(|c| c.value.get() == index).unwrap_or(false);
    let is_leaving = move || ctx.is_some_and(|c| c.leaving.get() == Some(index));
    let transition = move || {
        ctx.map_or(Transition::NONE, |c| {
            if is_leaving() {
                c.exit_transition.get()
            } else {
                c.transition.get()
            }
        })
    };
    let full_style = move || {
        format!(
            "{}{}",
            transition().css_vars(),
            style_fn().unwrap_or_default()
        )
    };

    view! {
        <div
            class=class_fn
            style=full_style
            data-op-tr=move || {
                if transition().is_none() {
                    None
                } else if is_active() {
                    Some("in")
                } else if is_leaving() {
                    Some("out")
                } else {
                    None
                }
            }
            role="tabpanel"
            tabindex=move || if is_active() { "0" } else { "-1" }
            aria-hidden=move || is_leaving().then_some("true")
            data-hidden=move || (!is_active() && !is_leaving()).then_some("")
        >
            {children()}
        </div>
    }
}
