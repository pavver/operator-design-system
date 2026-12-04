//! TabPanels: animated panels synchronized with a Tabs selection signal.

use crate::core::{
    Metric, Transition, TransitionPhase, TransitionSide, resolve_transition, root_class, root_style,
};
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
    /// enters from the end, an earlier one from the start. Panels have no exit: the previous
    /// panel hides at once.
    #[prop(optional, into)]
    enter: MaybeProp<Transition>,
    /// Padding in DU (`--op-tab-panels-padding`).
    #[prop(optional, into)]
    padding: MaybeProp<f32>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let direction = RwSignal::new(TransitionSide::End);
    Effect::new(move |previous: Option<usize>| {
        let current = value.get();
        if let Some(previous) = previous {
            direction.set(if current >= previous {
                TransitionSide::End
            } else {
                TransitionSide::Start
            });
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
    provide_context(TabPanelsContext {
        value,
        animated,
        transition,
    });

    let metrics = vec![Metric::du("--op-tab-panels-padding", padding)];
    let class_fn = root_class("op-tab-panels", class);
    let style_fn = root_style(metrics, style);

    view! {
        <div
            class=class_fn
            style=style_fn
            data-animated=move || animated.get().then_some("")
        >
            {children()}
        </div>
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
    let transition = move || ctx.map_or(Transition::NONE, |c| c.transition.get());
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
            data-op-tr=move || (is_active() && !transition().is_none()).then_some("in")
            role="tabpanel"
            tabindex="0"
            data-hidden=move || (!is_active()).then_some("")
        >
            {children()}
        </div>
    }
}
