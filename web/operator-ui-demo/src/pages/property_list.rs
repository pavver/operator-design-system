//! Live examples for property list.

use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn property_list() -> AnyView {
    view! {
        <Example title="Device details" note="Narrow containers stack the label above the value." block=true>
            <div class="demo-grid-2">
                <PropertyList>
                    <Property label="Model" value="DS-2CD2143G2-I"/>
                    <Property label="Firmware" value="V5.7.3 build 220112"/>
                    <Property label="Address" value="192.168.1.40" copyable=true/>
                    <Property label="Serial" value="DS2CD2143-20220112AAWRJ3" copyable=true/>
                    <Property label="Status">
                        <StatusBadge status=PresenceStatus::Online text=Signal::stored("Online".to_string())/>
                    </Property>
                </PropertyList>
                <div style:max-width=du(55.0)>
                    <PropertyList>
                        <Property label="Uptime" value="12 d 4 h"/>
                        <Property label="Storage" value="1.2 / 2 TB"/>
                    </PropertyList>
                </div>
            </div>
        </Example>

        <Example title="Customization" note="A scoped value slot retains the original value for copying." block=true>
            <ThemeRoot strings=Callback::new(|key| (key == "property-list.copy").then(|| "Copy property".to_string()))>
                <PropertyList gap=5.0 padding_y=3.0 row_height=14.0
                    value_slot=Callback::new(|data: PropertyValue| view! { <strong>{data.value.unwrap_or_default()}</strong> }.into_any())>
                    <Property label="Address" value="192.168.1.40" copyable=true/>
                </PropertyList>
                <PropertyList value_gap=1.5 copy_size=9.0 icon_size=5.0 stack_width=90.0 font_size=16.0 line_height=20.0 label_font_size=15.0 label_line_height=19.0
                    header=|| view! { <strong>"Header slot"</strong> }
                    footer=|| view! { <small class="demo-muted">"Footer slot"</small> }
                    before_options=|| view! { <small class="demo-muted">"Before options"</small> }
                    after_options=|| view! { <small class="demo-muted">"After options"</small> }
                    option=Callback::new(|data: PropertyValue| view! { <em>{data.value.unwrap_or_default()}</em> }.into_any())>
                    <Property label="Firmware" value="1.1h" copyable=true/>
                    <Property label="Buffer" value="128 bytes"/>
                </PropertyList>
                <PropertyList empty=|| view! { <small class="demo-muted">"Empty slot: no properties"</small> }/>
            </ThemeRoot>
        </Example>
    }
    .into_any()
}
