//! Live examples for dropdown menu.

use crate::i18n::l;
use crate::kit::{Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn dropdown() -> AnyView {
    let b = backend();
    let zones: Vec<String> = (1..=24).map(|i| format!("Zone {i:02}")).collect();
    let no_tools: Vec<DropdownOption> = Vec::new();
    let mode = RwSignal::new("significant".to_string());
    let (significant, decimals) = (
        l("Significant digits", "Значущі цифри"),
        l("Decimal places", "Знаки після коми"),
    );
    let rounding = Signal::derive(move || {
        vec![
            DropdownOption::new("significant").label(significant.get()),
            DropdownOption::new("decimals").label(decimals.get()),
        ]
    });
    view! {
        <Example title="Variants" block=true>
            <div class="demo-grid-2">
                <DropdownMenu
                    label="Codec"
                    options=vec!["H.264", "H.265", "MJPEG"]
                    selected=RwSignal::new("H.265".to_string())
                    on_select=Callback::new(move |v: String| b.log(format!("[UI] codec={v}")))
                />
                <DropdownMenu label="Zone (scrolls)" options=zones selected=RwSignal::new("Zone 07".to_string())/>
                <DropdownMenu label="Pending" options=vec!["One"] selected=RwSignal::new("Loading…".to_string()) state=ControlState::Pending/>
                <DropdownMenu label="Disabled" options=vec!["One"] selected=RwSignal::new("Unavailable".to_string()) enabled=false/>
            </div>
        </Example>
        <Example title="Values with labels" note="The list and the field show the label, the value is a stable id; the labels follow the language." block=true>
            <DropdownMenu label=l("Rounding", "Округлення") options=rounding selected=mode/>
            <span class="op-t-caption demo-muted">{move || format!("Value: {}", mode.get())}</span>
        </Example>
        <Example title="Customization" block=true>
            <DropdownMenu options=vec!["Low", "Medium", "High"] selected=RwSignal::new("Medium".to_string())
                label=l("Quality", "Якість") aria_label=l("Select quality", "Виберіть якість")
                height=12.0 padding_x=4.0 row_height=10.0 max_height=30.0
                prepend=|| view! { <Icon icon=icons::SETTINGS/> }
                option=Callback::new(|item: DropdownOption| view! { <strong>{item.text().to_string()}</strong> }.into_any())
                footer=|| view! { <span>{l("Select one option", "Виберіть один варіант")}</span> }/>
        </Example>
        <Example title="Field slots, hint and error" note="Inner icon and text slots, outer slots, label and hint slots, borderless, a hint and an error." block=true>
            <div class="demo-grid-2">
                <DropdownMenu options=vec!["G54", "G55", "G56"] selected=RwSignal::new("G54".to_string())
                    label=l("Work offset", "Робоча система") hint=l("Applies to the next job", "Діє для наступного завдання")
                    prepend=|| view! { <Icon icon=icons::SETTINGS/> } append=|| view! { <span class="op-field-affix">"WCS"</span> }
                    before=|| view! { <Icon icon=icons::FILTER_LIST/> } after=|| view! { <IconButton size=10.0 icon_size=6.0 icon=icons::REFRESH label="Refresh"/> }/>
                <DropdownMenu options=vec!["Metric", "Imperial"] selected=RwSignal::new("Metric".to_string())
                    variant=FieldVariant::Borderless error=l("Units differ from the job", "Одиниці не збігаються із завданням")
                    label_slot=|| view! { <span class="op-t-caption">{l("Units (label slot)", "Одиниці (слот підпису)")}</span> }/>
                <DropdownMenu options=vec!["A", "B"] selected=RwSignal::new("A".to_string()) label=l("Hint slot", "Слот підказки")
                    hint_slot=|| view! { <span class="op-t-caption demo-muted">{l("Custom hint content", "Власний вміст підказки")}</span> }/>
            </div>
        </Example>
        <Example title="List slots and metrics" note="Open the lists: header, before and after options, the empty slot, and every metric at a non-default value." block=true>
            <div class="demo-grid-2">
                <DropdownMenu options=vec!["Tool 1", "Tool 2", "Tool 3"] selected=RwSignal::new("Tool 2".to_string()) label=l("Tool", "Інструмент")
                    slot_size=12.0 gap=1.0 font_size=18.0 icon_size=6.0 option_padding_x=4.5 trigger_gap=3.0
                    header=|| view! { <span class="op-t-caption">{l("Header slot", "Слот заголовка")}</span> }
                    before_options=|| view! { <span class="op-t-caption demo-muted">{l("Before options", "Перед варіантами")}</span> }
                    after_options=|| view! { <span class="op-t-caption demo-muted">{l("After options", "Після варіантів")}</span> }/>
                <DropdownMenu options=no_tools selected=RwSignal::new(String::new()) label=l("Empty list", "Порожній список")
                    empty=|| view! { <span class="op-t-caption demo-muted">{l("No tools in the table", "У таблиці немає інструментів")}</span> }/>
                <DropdownMenu label=l("Pending spinner", "Спінер очікування") options=vec!["One"] selected=RwSignal::new("Loading…".to_string())
                    state=ControlState::Pending spinner_size=6.0 spinner_stroke=0.5/>
            </div>
        </Example>
    }
    .into_any()
}
