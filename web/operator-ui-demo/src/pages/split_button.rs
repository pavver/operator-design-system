//! Live examples for split button.
use crate::i18n::l;
use crate::kit::backend;
use crate::kit::{Cell, Example, VARIANTS};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn split_button() -> AnyView {
    let b = backend();
    let save_actions = move || {
        vec![
            ActionStackItem::new("Save a copy", b.action("save a copy")).icon(icons::CONTENT_COPY),
            ActionStackItem::new("Export", b.action("export")).icon(icons::DOWNLOAD),
        ]
    };
    view! {
        <Example title="Interactive" block=true>
            <SplitButton text="Save" actions=save_actions() on_click=b.action("save")/>
        </Example>
        <Example title="Variants" block=true note="The variant colors both the main action and the toggle.">
            <div class="demo-row">
                {VARIANTS.into_iter().map(|(name, v)| view! { <Cell label=name><SplitButton text="Save" variant=v actions=save_actions() on_click=b.action(name)/></Cell> }).collect_view()}
            </div>
        </Example>
        <Example title="Custom toggle icon" block=true>
            <SplitButton text="Share" toggle_icon=icons::MORE_VERT side=LayerSide::Above align=LayerAlign::End actions=save_actions() on_click=b.action("share")/>
        </Example>
        <Example title="States" block=true>
            <SplitButton text="Unavailable" enabled=false actions=vec![]/>
            <SplitButton text="Pending" state=Some(ControlState::Pending) actions=vec![]/>
        </Example>
        <Example title="Customization" block=true>
            <SplitButton text=l("Publish", "Опублікувати") height=12.0 toggle_size=12.0 icon_size=6.0 actions=vec![ActionStackItem::new("Save draft", b.action("save draft"))] on_click=b.action("publish")/>
            <SplitButton text=l("Slots", "Слоти") actions=save_actions() on_click=b.action("slots")
                leading=|| view! { <Icon icon=icons::DOWNLOAD/> } trailing=|| view! { <span aria-hidden="true">"⌘S"</span> }/>
            <SplitButton text="" actions=save_actions() on_click=b.action("content")
                content=|| view! { <span>{l("Content slot", "Слот вмісту")}</span> }/>
        </Example>
    }.into_any()
}
