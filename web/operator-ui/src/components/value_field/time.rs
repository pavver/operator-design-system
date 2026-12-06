//! TimeField: a time of day with a clock dial popup.

use super::clock::{ClockHand, ClockPicker};
use super::parse::{format_time, parse_time};
use super::parsed::ParsedField;
use super::picker_popup::{PickerActions, PickerPopup, caret, hand_at};
use crate::components::field::{FieldMetrics, FieldVariant};
use crate::components::popover::{Placement, Popover};
use crate::core::{ControlState, Metric, Slot, root_class, root_style, ui_icon, ui_text};
use leptos::prelude::*;
use operator_ui_tokens::{Icon as IconData, icons};

/// Time-of-day input (`07:30`, `0730`, `7:30:15`) with a [`ClockPicker`] popup; the value is
/// seconds since midnight.
#[component]
pub fn TimeField(
    value: RwSignal<u32>,
    /// Always shows seconds; the dial gets a seconds hand.
    #[prop(optional)]
    seconds: bool,
    /// Arrow Up/Down step in seconds; wraps around midnight.
    #[prop(default = 60)]
    step_s: u32,
    /// The dial shows 12 hours with AM and PM.
    #[prop(optional)]
    hour12: bool,
    /// Minutes snap to this step on the dial.
    #[prop(default = 1)]
    minute_step: u32,
    /// Hides the dial button; the field takes text only.
    #[prop(optional)]
    no_picker: bool,
    #[prop(optional, into)] picker_label: MaybeProp<String>,
    #[prop(optional, into)] popup_label: MaybeProp<String>,
    #[prop(optional, into)] ok_label: MaybeProp<String>,
    #[prop(optional, into)] cancel_label: MaybeProp<String>,
    #[prop(optional)] icon: Option<IconData>,
    #[prop(optional, into)] icon_size: MaybeProp<f32>,
    #[prop(optional, into)] popup_shadow_y: MaybeProp<f32>,
    #[prop(optional, into)] popup_shadow_blur: MaybeProp<f32>,
    #[prop(optional, into)] clock_size: MaybeProp<f32>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional, into)] label: MaybeProp<String>,
    #[prop(optional, into)] hint: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] variant: Signal<FieldVariant>,
    #[prop(optional, into)] aria_label: MaybeProp<String>,
    #[prop(optional, into)] prepend: Slot,
    #[prop(optional, into)] append: Slot,
    #[prop(optional, into)] before: Slot,
    #[prop(optional, into)] after: Slot,
    #[prop(optional, into)] label_slot: Slot,
    #[prop(optional, into)] hint_slot: Slot,
    #[prop(optional, into)] height: MaybeProp<f32>,
    #[prop(optional, into)] padding_x: MaybeProp<f32>,
    #[prop(optional, into)] slot_size: MaybeProp<f32>,
    #[prop(optional, into)] gap: MaybeProp<f32>,
    #[prop(optional, into)] font_size: MaybeProp<f32>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,

    #[prop(default = true.into(), into)] enabled: Signal<bool>,
    #[prop(optional, into)] state: Signal<Option<ControlState>>,
    #[prop(optional)] on_commit: Option<Callback<u32>>,
) -> impl IntoView {
    let placeholder = ui_text(placeholder, "time-field.placeholder", "");
    let aria_label = ui_text(aria_label, "time-field.label", "Time");
    let picker_label = ui_text(picker_label, "time-field.pick", "Pick a time");
    let popup_label = ui_text(popup_label, "time-field.popup", "Clock");
    let icon = ui_icon(icon, "time-field.expand", icons::ARROW_DROP_DOWN);
    let blocked = move || {
        !enabled.get()
            || matches!(
                state.get(),
                Some(ControlState::Disabled | ControlState::Pending)
            )
    };
    let mut metrics = FieldMetrics {
        height,
        padding_x,
        slot_size,
        gap,
        slot_gap: MaybeProp::default(),
        font_size,
    }
    .vars();
    metrics.push(Metric::du("--op-field-icon-size", icon_size));
    metrics.push(Metric::du("--op-field-popup-shadow-y", popup_shadow_y));
    metrics.push(Metric::du(
        "--op-field-popup-shadow-blur",
        popup_shadow_blur,
    ));
    metrics.push(Metric::du("--op-field-clock-size", clock_size));
    let custom_style = Signal::derive(root_style(metrics, style));
    let popup = PickerPopup::new(custom_style, popup_label, blocked);
    // The dial edits a draft; OK commits it. It starts on the hand of the part the caret is in.
    let draft = RwSignal::new(value.get_untracked());
    let hand = RwSignal::new(ClockHand::Hours);
    let host = popup.host;
    let on_open = Callback::new(move |()| {
        draft.set(value.get_untracked());
        hand.set(caret(host).map_or(ClockHand::Hours, |(text, at)| hand_at(&text, at)));
    });
    let trailing =
        (!no_picker).then(|| popup.button(picker_label, icon, blocked, on_open, None, ""));
    let ok = Callback::new(move |()| {
        let next = draft.get_untracked();
        if next != value.get_untracked() {
            value.set(next);
            if let Some(cb) = on_commit {
                cb.run(next);
            }
        }
    });
    let format = Callback::new(move |v: u32| format_time(v, seconds));
    let parse = Callback::new(move |t: String| parse_time(&t));
    let on_step = Callback::new(move |(v, delta): (u32, i32)| {
        let day = 86_400_i64;
        let next = i64::from(v) + i64::from(step_s) * i64::from(delta);
        u32::try_from(next.rem_euclid(day)).unwrap_or(0)
    });
    view! {
        <div class=root_class("op-value-anchor op-time-field", class) style=move || custom_style.get() node_ref=popup.host>
        <ParsedField
            value=value
            format=format
            parse=parse
            on_step=Some(on_step)
            placeholder=placeholder
            label=label
            hint=hint
            error=error
            variant=variant
            aria_label=aria_label
            prepend=prepend
            append=append
            before=before
            after=after
            label_slot=label_slot
            hint_slot=hint_slot
            enabled=enabled
            state=state
            input_mode="numeric"
            on_commit=on_commit
            trailing=trailing
        />
        </div>
        <Popover family="value-fields" default_transition=crate::core::GROW_FROM_ANCHOR dismiss_on_scroll=true node_ref=popup.popup_ref open=popup.open anchor=popup.anchor placement=Placement::BelowStart class="op-value-popup" role="dialog" label=popup_label.get()>
            <div class="op-picker-popup" style=move || popup.style.get()>
                <ClockPicker
                    value=draft
                    hour12=hour12
                    minute_step=minute_step
                    seconds=seconds
                    hand=hand
                    enabled=Signal::derive(move || !blocked())
                />
                <PickerActions open=popup.open on_ok=ok ok_label=ok_label cancel_label=cancel_label enabled=Signal::derive(move || !blocked())/>
            </div>
        </Popover>
    }
}
