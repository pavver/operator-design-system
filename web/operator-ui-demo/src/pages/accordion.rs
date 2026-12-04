//! Live examples for accordion.

use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn accordion() -> AnyView {
    view! {
        <Example title="Accordion" note="Only one section is open at a time." block=true>
            <div class="demo-narrow">
                <Accordion>
                    <Collapsible title="Network" subtitle="DHCP · 192.168.1.40" initially_open=true>
                        <PropertyList>
                            <Property label="Mode" value="DHCP"/>
                            <Property label="Gateway" value="192.168.1.1"/>
                        </PropertyList>
                    </Collapsible>
                    <Collapsible title="Video" subtitle="H.265 · 4K · 25 fps">
                        <p class="demo-p">"Main stream settings."</p>
                    </Collapsible>
                    <Collapsible title="Alarms" trailing=ViewFn::from(|| view! { <Counter count=2u32 tone=CounterTone::Error/> })>
                        <p class="demo-p">"Two zones report motion."</p>
                    </Collapsible>
                </Accordion>
            </div>
        </Example>
        <Example title="Standalone collapsible" block=true>
            <div class="demo-narrow">
                <Collapsible title="Advanced options">
                    <AsyncCheckbox checked=false text=Signal::stored("Verbose logging".to_string())/>
                </Collapsible>
            </div>
        </Example>

        <Example title="Customization" note="Shared metrics, header content and application expansion strings." block=true>
            <ThemeRoot strings=Callback::new(|key| match key {
                "accordion.expand" => Some("Show details".to_string()),
                "accordion.collapse" => Some("Hide details".to_string()),
                _ => None,
            })>
                <Accordion header_height=14.0 gap=4.0 content_padding_bottom=5.0
                    padding_start=3.0 padding_end=4.5 padding_y=1.5 icon_size=6.0 content_padding_top=1.5 content_padding_end=4.5 content_padding_start=6.0
                    font_size=16.0 line_height=22.0 subtitle_font_size=15.0 subtitle_line_height=19.0
                    actions=|| view! { <small class="demo-muted">"Actions slot"</small> }
                    footer=|| view! { <small class="demo-muted">"Footer slot"</small> }>
                    <Collapsible title="Details" header=|| view! { <strong>"Device details"</strong> }>
                        <p class="demo-p">"Application content."</p>
                    </Collapsible>
                </Accordion>
            </ThemeRoot>
        </Example>
    }
    .into_any()
}
