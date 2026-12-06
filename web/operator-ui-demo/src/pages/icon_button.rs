//! Live examples for icon button.

use crate::kit::{Cell, Example, STATES, VARIANT_STATES, VARIANTS, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn icon_button() -> AnyView {
    let b = backend();
    let clicks = RwSignal::new(0u32);
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <IconButton icon=icons::SETTINGS label=crate::i18n::t("Actions") size=12.0 icon_size=5.0
                on_click=Callback::new(|()| {})/>
            <IconButton icon=icons::REFRESH label="Pending content" spinner_stroke=0.5
                pending_content=|| view! { <span aria-hidden="true">"…"</span> } on_async_click=crate::kit::backend().action("pending content")/>
            <IconButton icon=icons::REFRESH label="Content slot" content=|| view! { <span aria-hidden="true">"T1"</span> } on_click=Callback::new(|()| {})/>
        </Example>
        <Example title="Interactive">
            <IconButton
                icon=icons::SETTINGS
                label="Settings"
                on_click=Callback::new(move |()| {
                    clicks.update(|c| *c += 1);
                    b.log(format!("[UI] settings clicked ({})", clicks.get_untracked()));
                })
            />
            <IconButton icon=icons::REFRESH label="Refresh" on_async_click=b.action("refresh")/>
            <IconButton icon=icons::DELETE label="Delete" on_async_click=b.action("delete item")/>
            <IconButton icon=icons::VIDEOCAM label="Camera" size=10.0 icon_size=5.0 on_async_click=b.action("open camera")/>
            <IconButton icon=icons::MORE_VERT label="More" size=6.0 icon_size=4.0 on_click=Callback::new(|()| {})/>
        </Example>
        <Example title="Variants" block=true note="Each variant changes the idle, hover, pressed and pending colors; focus, selection and disabled look the same. Primary and Danger solid show a result as a solid fill, the others as a tint. The first button in a row runs an action.">
            {VARIANTS.into_iter().map(|(name, v)| view! {
                <div class="demo-row">
                    <Cell label=name><IconButton icon=icons::SEARCH label="Search" variant=v on_async_click=b.action(name)/></Cell>
                    {VARIANT_STATES.into_iter().map(|(state, s)| view! { <Cell label=state><IconButton icon=icons::SEARCH label="Search" variant=v state=s/></Cell> }).collect_view()}
                    <Cell label="Disabled"><IconButton icon=icons::SEARCH label="Search" variant=v enabled=false/></Cell>
                </div>
            }).collect_view()}
        </Example>
        <Example title="Static states">
            {STATES.into_iter().map(|(name, s)| view! { <Cell label=name><IconButton icon=icons::SEARCH label="Search" state=s/></Cell> }).collect_view()}
            <Cell label="Disabled"><IconButton icon=icons::SEARCH label="Search" enabled=false/></Cell>
            <Cell label="Loading"><IconButton icon=icons::SEARCH label="Search" loading=true/></Cell>
        </Example>
        <Example title="Link mode" note="With href the button renders a real link styled as an icon button.">
            <IconButton icon=icons::OPEN_IN_NEW label="Source code" href="https://github.com/pavver/operator-design-system" new_tab=true/>
            <IconButton icon=icons::SETTINGS label="Action button page" href="#/components/action-button"/>
            <IconButton icon=icons::SETTINGS label="Disabled link" href="#/components/action-button" enabled=false/>
        </Example>
    }
    .into_any()
}
