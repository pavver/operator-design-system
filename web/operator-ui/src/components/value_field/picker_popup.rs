//! The popup plumbing shared by value fields with a picker button.
//!
//! A field popup edits a draft of the value: OK commits the draft and closes the popup; Cancel,
//! Escape, the picker button, a press outside and scrolling outside close it and drop the draft.
//! Picking a value never closes it.

use super::portal_style::{field_popup_label, field_popup_style};
use crate::components::action_button::ActionButton;
use crate::components::popover::PopoverAnchor;
use crate::components::primitives::Icon;
use crate::core::{ActionResult, ButtonVariant, ui_text};
use leptos::html::Div;
use leptos::prelude::*;
use operator_ui_tokens::{Icon as IconData, dim};
use std::sync::Arc;
#[cfg(any(feature = "time-field", feature = "date-time-field"))]
use wasm_bindgen::JsCast;

/// Signals and refs for a field popup anchored under the field box.
#[derive(Clone, Copy)]
pub(super) struct PickerPopup {
    pub open: RwSignal<bool>,
    /// The field wrapper; the anchor is its `.op-field` box.
    pub host: NodeRef<Div>,
    pub popup_ref: NodeRef<Div>,
    pub anchor: Signal<PopoverAnchor>,
    /// Root metric overrides carried into the portalled popup.
    pub style: Signal<Option<String>>,
}

impl PickerPopup {
    /// Creates the popup state; it closes while `blocked` is true.
    pub fn new(
        custom_style: Signal<Option<String>>,
        label: Signal<String>,
        blocked: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        let open = RwSignal::new(false);
        let popup_ref = NodeRef::<Div>::new();
        field_popup_label(popup_ref, label);
        Effect::new(move |_| {
            if blocked() {
                open.set(false);
            }
        });
        let host = NodeRef::<Div>::new();
        let style = field_popup_style(host, open, custom_style);
        let anchor = Signal::derive(move || {
            host.get()
                .map(|el| {
                    el.query_selector(".op-field")
                        .ok()
                        .flatten()
                        .map(|field| PopoverAnchor::of(&field))
                        .unwrap_or_else(|| PopoverAnchor::of(&el))
                })
                .unwrap_or(PopoverAnchor::Point { x: 0.0, y: 0.0 })
        });
        Self {
            open,
            host,
            popup_ref,
            anchor,
            style,
        }
    }

    /// The trailing button that toggles the popup; `on_open` runs right before it opens (to take
    /// the draft from the value), `lead` is drawn before the icon and `class` is added to it.
    pub fn button(
        self,
        label: Signal<String>,
        icon: Signal<IconData>,
        blocked: impl Fn() -> bool + Copy + Send + Sync + 'static,
        on_open: Callback<()>,
        lead: Option<ChildrenFn>,
        class: &'static str,
    ) -> ChildrenFn {
        let open = self.open;
        let lead = StoredValue::new(lead);
        Arc::new(move || {
            view! {
                <button
                    type="button"
                    class=format!("op-rippled op-field-reveal {class}")
                    aria-label=move || label.get()
                    aria-expanded=move || open.get().to_string()
                    disabled=blocked
                    on:mousedown=|ev| ev.prevent_default()
                    on:click=move |_| {
                        if !open.get_untracked() {
                            on_open.run(());
                        }
                        open.update(|o| *o = !*o);
                    }
                >
                    {lead.with_value(|l| l.as_ref().map(|l| l()))}
                    {move || view! { <Icon icon=icon.get() size=dim::ICON_FIELD attr:style="width:var(--op-field-icon-size, var(--op-dim-icon-field));height:var(--op-field-icon-size, var(--op-dim-icon-field));"/> }}
                </button>
            }
            .into_any()
        })
    }
}

/// The field text and the caret offset in it, while the input inside `host` has focus.
#[cfg(any(feature = "time-field", feature = "date-time-field"))]
pub(super) fn caret(host: NodeRef<Div>) -> Option<(String, usize)> {
    let el = host.get_untracked()?;
    let input = el
        .query_selector("input")
        .ok()??
        .dyn_into::<web_sys::HtmlInputElement>()
        .ok()?;
    let active = web_sys::window()?.document()?.active_element()?;
    if !active.is_same_node(Some(&input)) {
        return None;
    }
    let pos = input.selection_start().ok()??;
    let text = input.value();
    // `selectionStart` counts UTF-16 units; the time text is ASCII, but stay on a char boundary.
    let byte = text
        .char_indices()
        .nth(usize::try_from(pos).ok()?)
        .map_or(text.len(), |(i, _)| i);
    Some((text, byte))
}

/// The clock hand of the time part the caret is in: before the first colon the hours, before
/// the second the minutes, after it the seconds.
#[cfg(any(feature = "time-field", feature = "date-time-field"))]
pub(super) fn hand_at(time: &str, caret: usize) -> super::clock::ClockHand {
    use super::clock::ClockHand;
    let before = time.get(..caret.min(time.len())).unwrap_or(time);
    match before.matches(':').count() {
        0 => ClockHand::Hours,
        1 => ClockHand::Minutes,
        _ => ClockHand::Seconds,
    }
}

/// OK and Cancel under a field picker. OK runs `on_ok` and closes; Cancel closes.
#[component]
pub(super) fn PickerActions(
    open: RwSignal<bool>,
    on_ok: Callback<()>,
    ok_label: MaybeProp<String>,
    cancel_label: MaybeProp<String>,
    #[prop(into)] enabled: Signal<bool>,
) -> impl IntoView {
    let ok_label = ui_text(ok_label, "value-fields.ok", "OK");
    let cancel_label = ui_text(cancel_label, "value-fields.cancel", "Cancel");
    view! {
        <div class="op-picker-actions">
            <ActionButton
                variant=ButtonVariant::Primary
                text=ok_label
                enabled=enabled
                on_click=move |()| async move {
                    on_ok.run(());
                    open.set(false);
                    ActionResult::Success
                }
            />
            <ActionButton
                text=cancel_label
                on_click=move |()| async move {
                    open.set(false);
                    ActionResult::Success
                }
            />
        </div>
    }
}
