//! Window, top-level or a sub-window inside an application: Window.

use crate::components::title_bar::TitleBar;
use crate::core::{Metric, Slot, root_class, root_style};
use leptos::prelude::*;
use operator_ui_tokens::Icon as IconData;

pub(crate) const CSS: &str = include_str!("window.css");

/// Window of any kind, top-level or a sub-window inside an application: a [`TitleBar`] above the
/// body, a large even shadow and an outline outside the bounds; a maximized window has neither.
///
/// Window does not move or resize itself; the platform or the application does, for example from
/// `on_drag_start`.
#[component]
pub fn Window(
    /// Window title and accessible name.
    #[prop(into)]
    title: Signal<String>,
    /// Application icon in the title bar.
    #[prop(optional)]
    icon: Option<IconData>,
    /// Whether the window has focus.
    #[prop(optional, into)]
    active: MaybeProp<bool>,
    /// Fills the container without outline and shadow; the title bar shows restore.
    #[prop(optional, into)]
    maximized: MaybeProp<bool>,
    /// Shows the minimize button.
    #[prop(optional, into)]
    on_minimize: Option<Callback<()>>,
    /// Shows the maximize or restore button.
    #[prop(optional, into)]
    on_maximize: Option<Callback<()>>,
    /// Shows the close button.
    #[prop(optional, into)]
    on_close: Option<Callback<()>>,
    /// Pointer-down on the title area, outside the buttons.
    #[prop(optional, into)]
    on_drag_start: Option<Callback<web_sys::PointerEvent>>,
    /// Outline width in DU (`--op-window-outline-width`).
    #[prop(optional, into)]
    outline_width: MaybeProp<f32>,
    /// Shadow width in DU (`--op-window-shadow-blur`).
    #[prop(optional, into)]
    shadow_blur: MaybeProp<f32>,
    /// Replaces the application icon in the title bar.
    #[prop(optional, into)]
    leading: Slot,
    /// Title bar content before the window buttons.
    #[prop(optional, into)]
    actions: Slot,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let active_now = Signal::derive(move || active.get().unwrap_or(true));
    let maximized_now = Signal::derive(move || maximized.get().unwrap_or(false));
    let metrics = vec![
        Metric::du("--op-window-outline-width", outline_width),
        Metric::du("--op-window-shadow-blur", shadow_blur),
    ];

    view! {
        <div
            class=root_class("op-window op-raised", class)
            style=root_style(metrics, style)
            role="group"
            aria-label=move || title.get()
            data-inactive=move || (!active_now.get()).then_some("")
            data-maximized=move || maximized_now.get().then_some("")
        >
            <TitleBar
                title=title
                icon=icon
                active=active_now
                maximized=maximized_now
                on_minimize=on_minimize
                on_maximize=on_maximize
                on_close=on_close
                on_drag_start=on_drag_start
                leading=leading
                actions=actions
            />
            <div class="op-window-body">{children()}</div>
        </div>
    }
}
