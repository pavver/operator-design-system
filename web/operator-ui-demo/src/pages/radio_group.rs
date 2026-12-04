//! Live examples for radio group.

use crate::kit::{Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn radio_group() -> AnyView {
    let b = backend();
    let mode = RwSignal::new("auto".to_string());
    let codec = RwSignal::new("h265".to_string());
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <RadioGroup items=vec![GroupItem::new("a", "Option A"), GroupItem::new("b", "Option B")]
                selected=RwSignal::new("a".to_string()) label=crate::i18n::t("Selection")
                height=12.0 size=6.0 gap=3.0
                option=Callback::new(|item: GroupItem| view! { <strong>{item.name}</strong> }.into_any())/>
            <RadioGroup items=vec![GroupItem::new("a", "Option A"), GroupItem::new("b", "Option B"), GroupItem::new("c", "Option C")]
                selected=RwSignal::new("a".to_string()) label=crate::i18n::t("Selection") horizontal=true
                column_gap=6.0 padding_x=1.5 dot_size=4.0 spinner_size=4.5 font_size=18.0 line_height=22.0 spinner_stroke=0.5
                on_change=AsyncAction::new(move |id: String| crate::kit::backend().call(format!("radio {id}")))
                before_options=|| view! { <span class="op-t-caption">"Before"</span> }
                after_options=|| view! { <span class="op-t-caption">"After"</span> }/>
        </Example>
        <Example title="Async commit" note="The mark moves only after the request succeeds; the target shows a spinner while pending.">
            <RadioGroup
                label="Day/night mode"
                items=vec![GroupItem::new("auto", "Automatic"), GroupItem::new("day", "Always day"), GroupItem::new("night", "Always night")]
                selected=mode
                on_change=AsyncAction::new(move |v: String| b.call(format!("mode={v}")))
            />
        </Example>
        <Example title="Local, horizontal">
            <RadioGroup
                label="Codec"
                horizontal=true
                items=vec![GroupItem::new("h264", "H.264"), GroupItem::new("h265", "H.265"), GroupItem::new("mjpeg", "MJPEG")]
                selected=codec
            />
        </Example>
        <Example title="Disabled">
            <RadioGroup
                items=vec![GroupItem::new("a", "Option A"), GroupItem::new("b", "Option B")]
                selected=RwSignal::new("a".to_string())
                enabled=false
            />
        </Example>
    }
    .into_any()
}
