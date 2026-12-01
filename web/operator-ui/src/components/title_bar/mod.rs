//! Window title bar: TitleBar.

use crate::components::primitives::Icon;
use crate::core::{Metric, Slot, root_class, root_style, ui_icon, ui_text};
use leptos::prelude::*;
use operator_ui_tokens::{Icon as IconData, icons};

pub(crate) const CSS: &str = include_str!("title_bar.css");

/// Kind of a window button, used for its look and its glyph size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowButton {
    Minimize,
    Maximize,
    Close,
}

impl WindowButton {
    fn attr(self) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Maximize => "maximize",
            Self::Close => "close",
        }
    }
}

/// Glyph and label of the maximize button: restore while the window is maximized.
fn maximize_face<T>(maximized: bool, maximize: T, restore: T) -> T {
    if maximized { restore } else { maximize }
}

/// One window button; it only renders when its callback is set.
fn window_button(
    kind: WindowButton,
    callback: Option<Callback<()>>,
    icon: Signal<IconData>,
    label: Signal<String>,
) -> Option<AnyView> {
    let callback = callback?;
    Some(
        view! {
            <button
                type="button"
                class="op-title-bar-button"
                data-kind=kind.attr()
                aria-label=move || label.get()
                on:click=move |_| callback.run(())
                on:dblclick=|ev| ev.stop_propagation()
                on:pointerdown=|ev| ev.stop_propagation()
            >
                {move || view! { <Icon icon=icon.get()/> }}
            </button>
        }
        .into_any(),
    )
}

/// Top bar of a window, top-level or a sub-window, with the application icon, the title and the window buttons.
///
/// Each window button appears only when its callback is set.
#[component]
pub fn TitleBar(
    /// Window title and accessible name of the bar.
    #[prop(into)]
    title: Signal<String>,
    /// Application icon drawn in the `icon` color; the `leading` slot replaces it.
    #[prop(optional_no_strip, into)]
    icon: Option<IconData>,
    /// Whether the window has focus.
    #[prop(optional, into)]
    active: MaybeProp<bool>,
    /// Shows restore instead of maximize.
    #[prop(optional, into)]
    maximized: MaybeProp<bool>,
    /// Shows the minimize button.
    #[prop(optional_no_strip, into)]
    on_minimize: Option<Callback<()>>,
    /// Shows the maximize or restore button; also runs on a title double click.
    #[prop(optional_no_strip, into)]
    on_maximize: Option<Callback<()>>,
    /// Shows the close button.
    #[prop(optional_no_strip, into)]
    on_close: Option<Callback<()>>,
    /// Pointer-down on the title area, outside the buttons.
    #[prop(optional_no_strip, into)]
    on_drag_start: Option<Callback<web_sys::PointerEvent>>,
    /// Bar height in DU (`--op-title-bar-height`).
    #[prop(optional, into)]
    height: MaybeProp<f32>,
    /// Window button width in DU (`--op-title-bar-button-width`).
    #[prop(optional, into)]
    button_width: MaybeProp<f32>,
    /// Application icon size in DU (`--op-title-bar-icon-size`).
    #[prop(optional, into)]
    icon_size: MaybeProp<f32>,
    /// Space before the icon or the title in DU (`--op-title-bar-padding-start`).
    #[prop(optional, into)]
    padding_start: MaybeProp<f32>,
    /// Gap between the icon and the title in DU (`--op-title-bar-gap`).
    #[prop(optional, into)]
    gap: MaybeProp<f32>,
    /// Close and minimize glyph size in DU (`--op-title-bar-glyph-size`).
    #[prop(optional, into)]
    glyph_size: MaybeProp<f32>,
    /// Maximize and restore glyph size in DU (`--op-title-bar-square-glyph-size`).
    #[prop(optional, into)]
    square_glyph_size: MaybeProp<f32>,
    /// Downward shift of the minimize glyph in DU (`--op-title-bar-minimize-offset`).
    #[prop(optional, into)]
    minimize_offset: MaybeProp<f32>,
    /// Title font size in TU (`--op-title-bar-font-size`).
    #[prop(optional, into)]
    font_size: MaybeProp<f32>,
    /// Title line height in TU (`--op-title-bar-line-height`).
    #[prop(optional, into)]
    line_height: MaybeProp<f32>,
    /// Replaces the application icon.
    #[prop(optional, into)]
    leading: Slot,
    /// Content between the title and the window buttons.
    #[prop(optional, into)]
    actions: Slot,
    /// Minimize button accessible name; defaults to the `title-bar.minimize` string.
    #[prop(optional, into)]
    minimize_label: MaybeProp<String>,
    /// Maximize button accessible name; defaults to the `title-bar.maximize` string.
    #[prop(optional, into)]
    maximize_label: MaybeProp<String>,
    /// Restore button accessible name; defaults to the `title-bar.restore` string.
    #[prop(optional, into)]
    restore_label: MaybeProp<String>,
    /// Close button accessible name; defaults to the `title-bar.close` string.
    #[prop(optional, into)]
    close_label: MaybeProp<String>,
    /// Minimize glyph; defaults to the `title-bar.minimize` icon.
    #[prop(optional)]
    minimize_icon: Option<IconData>,
    /// Maximize glyph; defaults to the `title-bar.maximize` icon.
    #[prop(optional)]
    maximize_icon: Option<IconData>,
    /// Restore glyph; defaults to the `title-bar.restore` icon.
    #[prop(optional)]
    restore_icon: Option<IconData>,
    /// Close glyph; defaults to the `title-bar.close` icon.
    #[prop(optional)]
    close_icon: Option<IconData>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
) -> impl IntoView {
    let active = Signal::derive(move || active.get().unwrap_or(true));
    let maximized = Signal::derive(move || maximized.get().unwrap_or(false));

    let minimize_label = ui_text(minimize_label, "title-bar.minimize", "Minimize");
    let maximize_label = ui_text(maximize_label, "title-bar.maximize", "Maximize");
    let restore_label = ui_text(restore_label, "title-bar.restore", "Restore");
    let close_label = ui_text(close_label, "title-bar.close", "Close");
    let minimize_icon = ui_icon(minimize_icon, "title-bar.minimize", icons::REMOVE);
    let maximize_icon = ui_icon(maximize_icon, "title-bar.maximize", icons::CROP_SQUARE);
    let restore_icon = ui_icon(restore_icon, "title-bar.restore", icons::FILTER_NONE);
    let close_icon = ui_icon(close_icon, "title-bar.close", icons::CLOSE);

    let toggle_icon =
        Signal::derive(move || maximize_face(maximized.get(), maximize_icon, restore_icon).get());
    let toggle_label =
        Signal::derive(move || maximize_face(maximized.get(), maximize_label, restore_label).get());

    let root_metrics = vec![
        Metric::du("--op-title-bar-height", height),
        Metric::du("--op-title-bar-button-width", button_width),
        Metric::du("--op-title-bar-icon-size", icon_size),
        Metric::du("--op-title-bar-padding-start", padding_start),
        Metric::du("--op-title-bar-gap", gap),
        Metric::du("--op-title-bar-glyph-size", glyph_size),
        Metric::du("--op-title-bar-square-glyph-size", square_glyph_size),
        Metric::du("--op-title-bar-minimize-offset", minimize_offset),
        Metric::tu("--op-title-bar-font-size", font_size),
        Metric::tu("--op-title-bar-line-height", line_height),
    ];

    let leading = leading
        .or(move || icon.map(|icon| view! { <Icon icon=icon class="op-title-bar-app-icon"/> }));

    view! {
        <div
            class=root_class("op-title-bar", class)
            style=root_style(root_metrics, style)
            role="group"
            aria-label=move || title.get()
            data-inactive=move || (!active.get()).then_some("")
        >
            <div
                class="op-title-bar-drag"
                on:pointerdown=move |ev: web_sys::PointerEvent| {
                    if let Some(cb) = on_drag_start {
                        cb.run(ev);
                    }
                }
                on:dblclick=move |_| {
                    if let Some(cb) = on_maximize {
                        cb.run(());
                    }
                }
            >
                {leading.is_set().then(|| view! { <span class="op-title-bar-leading">{leading.run()}</span> })}
                <span class="op-title-bar-title">{move || title.get()}</span>
                {actions.is_set().then(|| view! { <span class="op-title-bar-actions">{actions.run()}</span> })}
            </div>
            {window_button(WindowButton::Minimize, on_minimize, minimize_icon, minimize_label)}
            {window_button(WindowButton::Maximize, on_maximize, toggle_icon, toggle_label)}
            {window_button(WindowButton::Close, on_close, close_icon, close_label)}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{WindowButton, maximize_face};

    #[test]
    fn maximize_button_turns_into_restore() {
        assert_eq!(maximize_face(false, "maximize", "restore"), "maximize");
        assert_eq!(maximize_face(true, "maximize", "restore"), "restore");
    }

    #[test]
    fn buttons_expose_their_kind() {
        assert_eq!(WindowButton::Minimize.attr(), "minimize");
        assert_eq!(WindowButton::Maximize.attr(), "maximize");
        assert_eq!(WindowButton::Close.attr(), "close");
    }
}
