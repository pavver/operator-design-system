//! Live examples for Swap.

use crate::i18n::l;
use crate::kit::{Example, instant};
use leptos::prelude::*;
use operator_ui::prelude::*;

const STATES: [(&str, &str); 3] = [
    ("Idle", "Ready for a job; spindle stopped."),
    ("Run", "Streaming bracket.nc, line 4 120 of 12 480."),
    ("Hold", "Feed hold: resume with Cycle start."),
];

fn state_card(index: usize) -> impl IntoView {
    let (title, body) = STATES[index.min(STATES.len() - 1)];
    view! {
        <Card>
            <div class="op-t-row-title">{title}</div>
            <div class="op-t-body-small">{body}</div>
        </Card>
    }
}

pub fn swap() -> AnyView {
    let state = RwSignal::new(0usize);
    let count = RwSignal::new(0u32);
    view! {
        <Example title="Crossfade" note="The old card fades out while the new one fades in at the same place." block=true>
            <div class="demo-stack">
                <SegmentedControl
                    items=vec![SegmentItem::text("Idle"), SegmentItem::text("Run"), SegmentItem::text("Hold")]
                    selected=state
                />
                <Swap value=state content=state_card/>
            </div>
        </Example>
        <Example title="Rolling value" note="A fade-slide: the old value leaves to the top, the new one comes from the bottom.">
            <div class="demo-row">
                <ActionButton text=l("Next tool", "Наступний інструмент") on_click=instant(move || count.update(|c| *c = (*c + 1) % 12))/>
                <Swap
                    value=count
                    enter=Transition::fade_slide(TransitionSide::Bottom, motion::FADE_MS)
                    exit=Transition::fade_slide(TransitionSide::Top, motion::FADE_MS)
                    content=|n: u32| view! { <span class="op-t-row-title">{format!("T{}", n + 1)}</span> }
                />
            </div>
        </Example>
    }
    .into_any()
}
