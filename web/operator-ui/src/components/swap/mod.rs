//! Content replaced with a crossfade: Swap.

use crate::core::{
    Transition, TransitionPhase, TransitionSide, resolve_transition, root_class, root_style,
};
use leptos::prelude::*;
use operator_ui_tokens::motion;
use std::time::Duration;

pub(crate) const CSS: &str = include_str!("swap.css");

#[derive(Clone)]
struct SwapItem<K> {
    id: u64,
    key: K,
    /// `in`, `out`, or none for the content shown at mount.
    phase: RwSignal<Option<&'static str>>,
    transition: RwSignal<Transition>,
}

/// Shows the content of the current `value`; when it changes, the old content plays its exit
/// while the new content plays its enter in the same place.
///
/// The content shown when the component mounts appears without a transition. Transitions
/// resolve as described in `docs/foundations/motion.md`; the family is `swap` by default.
#[component]
pub fn Swap<K, F, V>(
    /// The value the content is built from; a different value replaces the content.
    #[prop(into)]
    value: Signal<K>,
    /// Builds the content for a value.
    content: F,
    /// Enter transition of the new content; the default is a fade over `fade` (`150 ms`).
    #[prop(optional, into)]
    enter: MaybeProp<Transition>,
    /// Exit transition of the old content; the default mirrors the enter.
    #[prop(optional, into)]
    exit: MaybeProp<Transition>,
    /// Family name for application transition overrides.
    #[prop(default = "swap")]
    family: &'static str,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
) -> impl IntoView
where
    K: Clone + PartialEq + Send + Sync + 'static,
    F: Fn(K) -> V + Clone + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let next_id = StoredValue::new(0_u64);
    let items = RwSignal::new(vec![SwapItem {
        id: 0,
        key: value.get_untracked(),
        phase: RwSignal::new(None),
        transition: RwSignal::new(Transition::NONE),
    }]);

    Effect::new(move |previous: Option<K>| {
        let key = value.get();
        if let Some(previous) = previous
            && previous != key
        {
            let default = Transition::fade(motion::FADE_MS);
            let t_in = resolve_transition(
                family,
                TransitionPhase::Enter,
                enter.get_untracked(),
                default,
            )
            .resolve_side(TransitionSide::Bottom);
            let t_out = resolve_transition(
                family,
                TransitionPhase::Exit,
                exit.get_untracked().or_else(|| enter.get_untracked()),
                default,
            )
            .resolve_side(TransitionSide::Top);
            next_id.update_value(|n| *n += 1);
            let id = next_id.get_value();
            items.update(|list| {
                if t_out.is_none() {
                    list.clear();
                } else {
                    for item in list.iter() {
                        item.transition.set(t_out);
                        item.phase.set(Some("out"));
                    }
                }
                list.push(SwapItem {
                    id,
                    key,
                    phase: RwSignal::new((!t_in.is_none()).then_some("in")),
                    transition: RwSignal::new(t_in),
                });
            });
            if !t_out.is_none() {
                set_timeout(
                    move || {
                        let _ = items.try_update(|list| list.retain(|i| i.id >= id));
                    },
                    Duration::from_millis(u64::from(t_out.total_ms())),
                );
            }
        }
        value.get_untracked()
    });

    view! {
        <div class=root_class("op-swap", class) style=root_style(vec![], style)>
            <For
                each=move || items.get()
                key=|item| item.id
                children=move |item| {
                    let content = content.clone();
                    let phase = item.phase;
                    let transition = item.transition;
                    view! {
                        <div
                            class="op-swap-item"
                            data-op-tr=move || phase.get()
                            aria-hidden=move || (phase.get() == Some("out")).then_some("true")
                            style=move || transition.get().css_vars()
                        >
                            {content(item.key)}
                        </div>
                    }
                }
            />
        </div>
    }
}
