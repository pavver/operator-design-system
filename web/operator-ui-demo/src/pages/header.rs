//! Live examples for header.

use crate::kit::{Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn header() -> AnyView {
    let b = backend();
    view! {
        <Example title="Variants" block=true>
            <div class="demo-stack">
                <Header title="Settings" on_back=Callback::new(move |()| b.log("[UI] back"))/>
                <Header
                    title="Gate camera"
                    subtitle="online · 12 ms"
                    on_back=Callback::new(move |()| b.log("[UI] back"))
                    avatar=HeaderAvatar { id: "cam-3".into(), name: "Gate".into(), group: false, status: Some(PresenceStatus::Online) }
                    actions=ViewFn::from(move || {
                        view! {
                            <IconButton icon=icons::VIDEOCAM label="Live" on_click=Callback::new(move |()| b.log("[UI] live"))/>
                            <IconButton icon=icons::MORE_VERT label="More" on_click=Callback::new(move |()| b.log("[UI] more"))/>
                        }
                    })
                />
            </div>
        </Example>
        <Example title="Customization" note="Custom metrics, colors via CSS variables, translated strings and replaceable icons." block=true>
            <div class="demo-stack">
                <Header
                    title="Custom Header"
                    subtitle="Custom height and back label"
                    height=16.0
                    back_width=18.0 gap_back=2.0 gap_avatar=4.0 title_size=25.0 title_line_height=32.0 title_small_size=19.0 title_small_line_height=25.0
                    subtitle_size=15.0 subtitle_line_height=19.0 actions_gap=1.5 actions_padding_end=3.0
                    back_label="Go back"
                    on_back=Callback::new(move |()| b.log("[UI] custom back"))
                    actions=Slot::from(move || {
                        view! {
                            <IconButton icon=icons::REFRESH label="Refresh" on_click=Callback::new(move |()| b.log("[UI] refresh"))/>
                        }
                    })
                />
            </div>
        </Example>
        <Example title="Without a back button" note="Start padding applies when there is no back button." block=true>
            <Header title="Machines" padding_start=6.0/>
        </Example>
    }
    .into_any()
}
