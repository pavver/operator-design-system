//! Live examples for slider.

use crate::kit::{Cell, Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn slider() -> AnyView {
    let b = backend();
    view! {
        <Example title="Customization" note="Metric props and slots customize this instance; its translated string follows the language selector.">
            <Slider value=RwSignal::new(0.5f32) label=crate::i18n::t("Selection") height=12.0 thumb_size=8.0 rail_inset=4.0
                thumb=|| view! { <span aria-hidden="true">"+"</span> }/>
            <Slider value=RwSignal::new(0.4f32) step=0.1 width=80.0 track_height=3.0 tick_size=1.5 dot_size=2.0 icon_size=4.5 spinner_size=4.5 spinner_stroke=0.5
                tooltip_offset=12.0 tooltip_padding_x=2.0 tooltip_padding_y=1.0 font_size=15.0 line_height=19.0 focus_width=1.0 focus_offset=1.0/>
        </Example>
        <Example title="Interactive" note="Drag or click the track; arrow keys work when focused. The commit after release runs async; on error the value rolls back." block=true>
            <div class="demo-stack demo-narrow">
                <div class="demo-labelled">
                    <span class="op-t-caption demo-muted">"Continuous 0..1"</span>
                    <Slider value=RwSignal::new(0.64f32) label="Brightness"/>
                </div>
                <div class="demo-labelled">
                    <span class="op-t-caption demo-muted">"Stepped 0..10, async commit"</span>
                    <Slider value=RwSignal::new(4.0f32) max=10.0 step=1.0 label="Zoom" on_commit=move |v: f32| b.call(format!("zoom={v}"))/>
                </div>
            </div>
        </Example>
        <Example title="Static states">
            {[("Pending", ControlState::Pending), ("Success", ControlState::Success), ("Error", ControlState::Error)]
                .into_iter()
                .map(|(n, s)| view! {
                    <Cell label=n><div class="demo-slider-cell"><Slider value=RwSignal::new(0.4) state=s/></div></Cell>
                })
                .collect_view()}
            <Cell label="Disabled">
                <div class="demo-slider-cell"><Slider value=RwSignal::new(5.0) max=10.0 step=1.0 enabled=false/></div>
            </Cell>
        </Example>
    }
    .into_any()
}
