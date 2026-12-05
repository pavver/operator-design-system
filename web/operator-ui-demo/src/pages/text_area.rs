//! Live examples for text area.

use crate::i18n::l;
use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn text_area() -> AnyView {
    view! {
        <Example title="Auto-growing" note="Grows from 3 to 8 lines, then scrolls." block=true>
            <div class="demo-stack demo-narrow">
                <TextArea value=RwSignal::new(String::new()) placeholder="Describe the incident" label="Incident notes"/>
                <TextArea
                    value=RwSignal::new("Motion at the north gate after 22:00.".to_string())
                    placeholder="Message"
                    label="Message"
                    max_length=120
                    min_rows=2
                />
            </div>
        </Example>
        <Example title="States" block=true>
            <div class="demo-grid-2">
                <TextArea value=RwSignal::new("Saved".to_string()) state=ControlState::Success min_rows=2/>
                <TextArea value=RwSignal::new("Rejected".to_string()) state=ControlState::Error min_rows=2/>
                <TextArea value=RwSignal::new("Sending…".to_string()) state=ControlState::Pending min_rows=2/>
                <TextArea value=RwSignal::new("Read only".to_string()) enabled=false min_rows=2/>
            </div>
        </Example>
        <Example title="Customization" block=true>
            <TextArea value=RwSignal::new(String::new()) label=l("Notes", "Нотатки")
                placeholder=l("Write a note", "Напишіть нотатку") padding_x=4.0 padding_y=3.0 line_height=24.0
                min_rows=2 max_length=240 resize_label=l("Drag to resize", "Потягніть, щоб змінити розмір")
                before=|| view! { <Icon icon=icons::EDIT/> }
                height=30.0 slot_size=12.0 gap=1.0 font_size=18.0 grip_size=3.0 counter_gap=1.5 caption_font_size=15.0 caption_line_height=19.0
                prepend=|| view! { <Icon icon=icons::SETTINGS/> } append=|| view! { <span class="op-field-affix">"txt"</span> }
                after=|| view! { <IconButton icon=icons::DELETE label="Clear"/> }
                label_slot=|| view! { <span class="op-t-caption">"Label slot"</span> }
                hint_slot=|| view! { <span class="op-t-caption demo-muted">"Hint slot"</span> }/>
        </Example>
    }
    .into_any()
}
