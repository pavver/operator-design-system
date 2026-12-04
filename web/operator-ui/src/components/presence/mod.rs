//! Enter and exit transitions around any content: Presence.

use crate::core::{
    PresenceOptions, Transition, TransitionKind, TransitionSide, root_class, use_presence,
};
use leptos::prelude::*;
use operator_ui_tokens::motion;

pub(crate) const CSS: &str = include_str!("presence.css");

/// Shows its children with an enter transition and keeps them mounted while the exit plays.
///
/// With the default `show`, the children appear with the enter transition when the component
/// mounts. Transitions resolve as described in `docs/foundations/motion.md`.
#[component]
pub fn Presence(
    /// Shows or hides the children.
    #[prop(default = true.into(), into)]
    show: Signal<bool>,
    /// Enter transition; the default is a fade over `fade` (`150 ms`).
    #[prop(optional, into)]
    enter: MaybeProp<Transition>,
    /// Exit transition; the default mirrors the enter.
    #[prop(optional, into)]
    exit: MaybeProp<Transition>,
    /// Family name for application transition overrides.
    #[prop(default = "presence")]
    family: &'static str,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let presence = use_presence(
        show,
        PresenceOptions {
            family,
            enter: Signal::derive(move || enter.get()),
            exit: Signal::derive(move || exit.get().or_else(|| enter.get())),
            default_enter: Transition::fade(motion::FADE_MS),
            default_exit: Transition::fade(motion::FADE_MS),
        },
    );
    let attr = presence.attr();
    let full_style = move || {
        let vars = presence
            .transition
            .get()
            .resolve_side(TransitionSide::Bottom)
            .css_vars();
        match style.get() {
            Some(s) if !s.is_empty() => format!("{vars}{s}"),
            _ => vars,
        }
    };
    let children = StoredValue::new(children);
    view! {
        <Show when=move || presence.mounted.get()>
            <div
                class=root_class("op-presence", class)
                data-op-tr=move || attr.get()
                data-op-tr-kind=move || {
                    (presence.transition.get().kind == TransitionKind::Expand).then_some("expand")
                }
                style=full_style
            >
                <div class="op-presence-content">{children.with_value(|c| c())}</div>
            </div>
        </Show>
    }
}
