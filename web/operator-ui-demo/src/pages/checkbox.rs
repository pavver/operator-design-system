//! Live examples for checkbox.

use crate::kit::{Cell, Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn checkbox() -> AnyView {
    let b = backend();
    let autofocus = RwSignal::new(true);
    let custom_value = RwSignal::new(false);
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <AsyncCheckbox checked=custom_value size=6.0 gap=3.0 padding_x=2.0
                label_slot=|| view! { <strong>{crate::i18n::t("Selection")}</strong> }
                on_change=AsyncAction::new(move |next: bool| async move { custom_value.set(next); ActionResult::Success })/>
            <AsyncCheckbox checked=true text=Signal::stored("Metrics".to_string()) padding_y=2.0 icon_size=5.0 font_size=18.0 line_height=22.0/>
            <AsyncCheckbox checked=false text=Signal::stored("Pending".to_string()) spinner_size=4.5 spinner_stroke=0.5 state=ControlState::Pending/>
        </Example>
        <Example title="Interactive">
            <AsyncCheckbox
                checked=autofocus
                text=Signal::stored("Autofocus".to_string())
                on_change=AsyncAction::new(move |v: bool| async move {
                    let r = b.call(format!("autofocus={v}")).await;
                    if r.is_success() {
                        autofocus.set(v);
                    }
                    r
                })
            />
        </Example>
        <Example title="Static states">
            <Cell label="Unchecked"><AsyncCheckbox checked=false/></Cell>
            <Cell label="Checked"><AsyncCheckbox checked=true/></Cell>
            <Cell label="Pressed"><AsyncCheckbox checked=false state=ControlState::Pressed/></Cell>
            <Cell label="Pending"><AsyncCheckbox checked=false state=ControlState::Pending/></Cell>
            <Cell label="Success"><AsyncCheckbox checked=true state=ControlState::Success/></Cell>
            <Cell label="Error"><AsyncCheckbox checked=false state=ControlState::Error/></Cell>
            <Cell label="Disabled"><AsyncCheckbox checked=true enabled=false/></Cell>
        </Example>
    }
    .into_any()
}
