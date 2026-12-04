//! Live examples for switch.

use crate::kit::{Cell, Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

fn async_switch(label: &'static str, value: RwSignal<bool>) -> impl IntoView {
    let b = backend();
    view! {
        <AsyncSwitch
            checked=value
            label=label
            on_toggle=AsyncAction::new(move |v: bool| async move {
                let r = b.call(format!("{label}={v}")).await;
                if r.is_success() {
                    value.set(v);
                }
                r
            })
        />
    }
}

pub fn switch() -> AnyView {
    let custom_value = RwSignal::new(false);
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <AsyncSwitch checked=custom_value label=crate::i18n::t("Dark mode") width=16.0 height=9.0 thumb_size=7.0
                content=|| view! { <span aria-hidden="true">"+"</span> }
                on_toggle=AsyncAction::new(move |next: bool| async move { custom_value.set(next); ActionResult::Success })/>
            <AsyncSwitch checked=true thumb_inset=1.5 icon_size=4.5 spinner_size=5.0 spinner_stroke=0.5 state=ControlState::Pending/>
            <AsyncSwitch checked=true thumb_inset=1.5 icon_size=4.5 checked_icon=icons::CHECK unchecked_icon=icons::CLOSE/>
        </Example>
        <Example title="Interactive" note="The value commits only after success; the thumb parks in the center with a spinner while pending.">
            <Cell label="Night mode">{async_switch("night_mode", RwSignal::new(true))}</Cell>
            <Cell label="IR light">{async_switch("ir_light", RwSignal::new(false))}</Cell>
        </Example>
        <Example title="Static states">
            <Cell label="On"><AsyncSwitch checked=true/></Cell>
            <Cell label="Off"><AsyncSwitch checked=false/></Cell>
            <Cell label="Pressed"><AsyncSwitch checked=true state=ControlState::Pressed/></Cell>
            <Cell label="Pending"><AsyncSwitch checked=true state=ControlState::Pending/></Cell>
            <Cell label="Success"><AsyncSwitch checked=true state=ControlState::Success/></Cell>
            <Cell label="Error"><AsyncSwitch checked=false state=ControlState::Error/></Cell>
            <Cell label="Disabled on"><AsyncSwitch checked=true enabled=false/></Cell>
            <Cell label="Disabled off"><AsyncSwitch checked=false enabled=false/></Cell>
        </Example>
    }
    .into_any()
}
