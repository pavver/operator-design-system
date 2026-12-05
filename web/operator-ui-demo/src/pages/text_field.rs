//! Live examples for text field.

use crate::i18n::l;
use crate::kit::{Cell, Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn text_field() -> AnyView {
    let b = backend();
    let name = RwSignal::new("Gate-North".to_string());
    let saved = RwSignal::new("Gate-North".to_string());
    view! {
        <Example title="Interactive" note="Edit the first value to reveal the async SAVE button. It hides after a successful save." block=true>
            <div class="demo-stack demo-narrow">
                <TextField
                    value=name
                    initial_value=saved
                    placeholder="Device name"
                    label="Device name"
                    on_save=AsyncAction::new(move |v: String| async move {
                        let r = b.call(format!("rename to {v}")).await;
                        if r.is_success() {
                            saved.set(v);
                        }
                        r
                    })
                />
                <TextField value=RwSignal::new(String::new()) placeholder="rtsp://host:554/stream" label="Stream URL"/>
                <TextField value=RwSignal::new("hunter2".to_string()) placeholder="Password" password=true label="Password"/>
                <TextField value=RwSignal::new("Read-only value".to_string()) placeholder="" enabled=false/>
            </div>
        </Example>
        <Example title="Static states">
            {[("Focused", ControlState::Focused), ("Pending", ControlState::Pending), ("Success", ControlState::Success), ("Error", ControlState::Error)]
                .into_iter()
                .map(|(n, s)| view! {
                    <Cell label=n>
                        <div class="demo-field-cell"><TextField value=RwSignal::new("value".to_string()) placeholder="" state=s/></div>
                    </Cell>
                })
                .collect_view()}
        </Example>
        <Example title="Variants and errors" note="Outlined and borderless fields, a hint and an error." block=true>
            <div class="demo-stack demo-narrow">
                <TextField value=RwSignal::new("X 120.000".to_string()) placeholder="" label=l("Outlined", "З рамкою") hint=l("Hint below the box", "Підказка під полем")/>
                <TextField value=RwSignal::new("X 120.000".to_string()) placeholder="" label=l("Borderless", "Без рамки") variant=FieldVariant::Borderless/>
                <TextField value=RwSignal::new("12x".to_string()) placeholder="" label=l("Feed", "Подача") error=l("Not a number", "Не число")/>
            </div>
        </Example>
        <Example title="Slots" note="Inner icon and text slots, outer slots, custom label and hint, and inner slots next to the reveal and save buttons." block=true>
            <div class="demo-stack demo-narrow">
                <TextField value=RwSignal::new(String::new()) placeholder="bracket.nc" label=l("Search", "Пошук")
                    prepend=|| view! { <Icon icon=icons::SEARCH/> }
                    append=|| view! { <span class="op-field-affix">".nc"</span> }
                    before=|| view! { <Icon icon=icons::FILTER_LIST/> }
                    after=|| view! { <IconButton size=10.0 icon_size=6.0 icon=icons::SETTINGS label="Settings"/> }/>
                <TextField value=RwSignal::new("1200".to_string()) placeholder=""
                    prepend=|| view! { <span class="op-field-affix">"F"</span> }
                    append=|| view! { <span class="op-field-affix">"mm/min"</span> }
                    label_slot=|| view! { <span class="op-t-caption">{l("Feed (custom label slot)", "Подача (власний слот підпису)")}</span> }
                    hint_slot=|| view! { <span class="op-t-caption demo-muted">{l("Custom hint slot", "Власний слот підказки")}</span> }/>
                <TextField value=RwSignal::new("hunter2".to_string()) placeholder="" password=true label=l("Password", "Пароль")
                    prepend=|| view! { <Icon icon=icons::LOCK/> }
                    append=|| view! { <span class="op-field-affix">"8+"</span> }/>
                <TextField value=RwSignal::new("Gate-South".to_string()) initial_value=RwSignal::new("Gate-North".to_string()) placeholder="" label=l("Modified value", "Змінене значення")
                    on_save=AsyncAction::new(|_v: String| async move { ActionResult::Success })
                    append=|| view! { <Icon icon=icons::EDIT/> }/>
            </div>
        </Example>
        <Example title="Customization" note="Every metric prop at a non-default value." block=true>
            <div class="demo-stack demo-narrow">
                <TextField value=RwSignal::new(String::new()) label=l("Account", "Обліковий запис")
                    placeholder=l("Enter a name", "Введіть ім’я") height=12.0 padding_x=4.0 gap=2.0 font_size=16.0 slot_size=12.0 icon_size=6.0
                    hint=l("Shown below the input", "Показано під полем")
                    prepend=|| view! { <Icon icon=icons::EDIT/> }/>
                <TextField value=RwSignal::new("Gate-South".to_string()) initial_value=RwSignal::new("Gate-North".to_string()) placeholder="" password=true
                    label=l("Save button sizes", "Розміри кнопки збереження") height=12.0 slot_size=12.0 icon_size=6.0 save_min_width=18.0 save_max_width=45.0
                    on_save=AsyncAction::new(|_v: String| async move { ActionResult::Success })/>
            </div>
        </Example>
    }
    .into_any()
}
