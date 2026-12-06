//! Live examples for action button.

use crate::kit::{Cell, Example, STATES, VARIANT_STATES, VARIANTS, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn action_button() -> AnyView {
    let b = backend();
    let enabled = RwSignal::new(true);
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <ActionButton text=crate::i18n::t("Actions") height=12.0 padding_x=5.0 gap=3.0
                leading=|| view! { <Icon icon=icons::SETTINGS size=4.0/> }
                on_click=b.action("custom action")/>
            <ActionButton text=crate::i18n::l("Metrics", "Метрики") icon=icons::REFRESH icon_size=6.0 font_size=18.0 line_height=22.0 spinner_stroke=0.5
                trailing=|| view! { <span aria-hidden="true">"⏎"</span> } on_click=b.action("metrics")/>
            <ActionButton text="" content=|| view! { <span>{crate::i18n::l("Content slot replaces the label", "Слот вмісту замінює підпис")}</span> } on_click=b.action("content slot")/>
        </Example>
        <Example title="Interactive" note="Async action with a pending running border, a 500 ms result icon flash and a 300 ms tail. Clicks are blocked while pending.">
            <ActionButton text="Restart stream" on_click=b.action("restart stream") enabled=enabled/>
            <ActionButton text="Sync" icon=icons::REFRESH on_click=b.action("sync presets") enabled=enabled/>
            <ActionButton text="Save" icon=icons::CHECK keep_flash_icon_on_success=true on_click=b.action("save settings") enabled=enabled/>
            <ActionButton text="Delete camera" variant=ButtonVariant::Danger on_click=b.action("delete camera") enabled=enabled/>
            <ActionButton text="No pending border" show_pending_border=false on_click=b.action("silent request") enabled=enabled/>
            <AsyncCheckbox
                checked=enabled
                text=Signal::stored("Enabled".to_string())
                on_change=AsyncAction::new(move |v: bool| async move {
                    enabled.set(v);
                    ActionResult::Success
                })
            />
        </Example>
        <Example title="Pending content" note="The spinner turns in place of the label, then fades into a segment inside the border. pending_content replaces the label from then on: here with a text and with an icon.">
            <ActionButton text="Upload" on_click=b.action("upload")/>
            <ActionButton text="Upload" on_click=b.action("upload with text")
                pending_content=|| view! { <span>{crate::i18n::l("Uploading…", "Завантаження…")}</span> }/>
            <ActionButton text="Upload" on_click=b.action("upload with icon")
                pending_content=|| view! { <Icon icon=icons::DOWNLOAD size=4.0/> }/>
            <ActionButton text="Upload" variant=ButtonVariant::Primary on_click=b.action("primary upload")/>
            <ActionButton text="Spinner only" show_pending_border=false on_click=b.action("spinner only")/>
        </Example>
        <Example title="Variants" block=true note="Each variant changes the idle, hover, pressed and pending colors; focus, selection and disabled look the same. Primary and Danger solid show a result as a solid fill, the others as a tint. The first button in a row runs an action.">
            {VARIANTS.into_iter().map(|(name, v)| view! {
                <div class="demo-row">
                    <Cell label=name><ActionButton text="Apply" variant=v on_click=b.action(name)/></Cell>
                    {VARIANT_STATES.into_iter().map(|(state, s)| view! { <Cell label=state><ActionButton text="Apply" variant=v state=s/></Cell> }).collect_view()}
                    <Cell label="Disabled"><ActionButton text="Apply" variant=v enabled=false/></Cell>
                </div>
            }).collect_view()}
        </Example>
        <Example title="Static states">
            {STATES.into_iter().map(|(name, s)| view! { <Cell label=name><ActionButton text="Apply" state=s/></Cell> }).collect_view()}
            <Cell label="Disabled"><ActionButton text="Apply" enabled=false/></Cell>
        </Example>
        <Example title="Long text">
            <div class="demo-narrow">
                <ActionButton text="Request a full device configuration export" on_click=b.action("export config") style="width: 100%"/>
            </div>
        </Example>
        <Example title="Link mode" note="With href the button renders a real link: crawlers follow it, and middle-click, Ctrl+click, and the context menu work. Only Idle, Pressed, and Disabled apply.">
            <ActionButton text="Open icon button" href="#/components/icon-button"/>
            <ActionButton text="Source code" icon=icons::OPEN_IN_NEW href="https://github.com/pavver/operator-design-system" new_tab=true/>
            <ActionButton text="Disabled link" href="#/components/icon-button" enabled=false/>
        </Example>
    }
    .into_any()
}
