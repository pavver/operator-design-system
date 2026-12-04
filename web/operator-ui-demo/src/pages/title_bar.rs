//! Live examples for title bar.

use crate::i18n::l;
use crate::kit::{Example, backend};
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn title_bar() -> AnyView {
    let b = backend();
    let maximized = RwSignal::new(false);
    view! {
        <Example title="Variants" note="Hover the buttons: close tints with error, the others with hover. Double-click the title to maximize." block=true>
            <div class="demo-stack">
                <TitleBar
                    title=l("Camera control — active", "Керування камерами — активне")
                    icon=icons::VIDEOCAM
                    maximized=maximized
                    on_minimize=Callback::new(move |()| b.log("[UI] minimize"))
                    on_maximize=Callback::new(move |()| {
                        maximized.update(|m| *m = !*m);
                        b.log("[UI] maximize");
                    })
                    on_close=Callback::new(move |()| b.log("[UI] close"))
                />
                <TitleBar
                    title=l("Camera control — inactive", "Керування камерами — неактивне")
                    icon=icons::VIDEOCAM
                    active=false
                    on_minimize=Callback::new(move |()| b.log("[UI] minimize"))
                    on_maximize=Callback::new(move |()| b.log("[UI] maximize"))
                    on_close=Callback::new(move |()| b.log("[UI] close"))
                />
                <TitleBar
                    title=l("Settings — close only", "Налаштування — лише закриття")
                    on_close=Callback::new(move |()| b.log("[UI] close"))
                />
            </div>
        </Example>
        <Example title="Customization" note="Custom metrics, colors via CSS variables, translated strings and replaceable icons." block=true>
            <TitleBar
                title=l("Custom title bar", "Власна смуга заголовка")
                height=10.0
                button_width=10.0
                icon_size=9.0 padding_start=3.0 gap=3.0 glyph_size=9.0 square_glyph_size=6.0 minimize_offset=2.0 font_size=18.0 line_height=22.0
                close_label=l("Close window", "Закрити вікно")
                close_icon=icons::DELETE
                style="--op-title-bar-background: var(--op-surface-alt);"
                leading=|| view! { <Icon icon=icons::SETTINGS size=5.0/> }
                actions=move || view! { <IconButton icon=icons::MORE_VERT label="More" on_click=Callback::new(move |()| b.log("[UI] more"))/> }
                on_minimize=Callback::new(move |()| b.log("[UI] minimize"))
                on_close=Callback::new(move |()| b.log("[UI] close"))
            />
        </Example>
    }
    .into_any()
}
