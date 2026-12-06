//! DateTimeField and its month Calendar.

use super::calendar::Calendar;
use super::clock::{ClockHand, ClockPicker};
use super::parse::{LocalDateTime, format_date_time, parse_date_time};
use super::parsed::ParsedField;
use super::picker_popup::{PickerActions, PickerPopup, caret, hand_at};
use crate::components::field::FieldMetrics;
use crate::components::field::FieldVariant;
use crate::components::popover::{Placement, Popover};
use crate::core::{ControlState, Metric, Slot, root_class, root_style, ui_icon, ui_text};
use leptos::prelude::*;
use operator_ui_tokens::{Icon as IconData, icons};

/// Local date and time input (`2026-11-17 07:30`) with a calendar for the date and a clock dial
/// for the time.
#[component]
pub fn DateTimeField(
    value: RwSignal<LocalDateTime>,
    /// Always shows seconds; the dial gets a seconds hand.
    #[prop(optional)]
    seconds: bool,
    /// Hides the clock dial; the popup holds the calendar alone.
    #[prop(optional)]
    no_clock: bool,
    /// The dial shows 12 hours with AM and PM.
    #[prop(optional)]
    hour12: bool,
    /// Minutes snap to this step on the dial.
    #[prop(default = 1)]
    minute_step: u32,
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
    #[prop(optional, into)] picker_label: MaybeProp<String>,
    #[prop(optional, into)] popup_label: MaybeProp<String>,
    #[prop(optional, into)] ok_label: MaybeProp<String>,
    #[prop(optional, into)] cancel_label: MaybeProp<String>,
    #[prop(optional)] icon: Option<IconData>,
    #[prop(optional, into)] icon_size: MaybeProp<f32>,
    #[prop(optional, into)] popup_shadow_y: MaybeProp<f32>,
    #[prop(optional, into)] popup_shadow_blur: MaybeProp<f32>,
    #[prop(optional, into)] calendar_padding: MaybeProp<f32>,
    #[prop(optional, into)] calendar_cell_size: MaybeProp<f32>,
    #[prop(optional, into)] calendar_header_height: MaybeProp<f32>,
    #[prop(optional, into)] calendar_weekday_height: MaybeProp<f32>,

    #[prop(default = true.into(), into)] enabled: Signal<bool>,
    #[prop(optional, into)] state: Signal<Option<ControlState>>,
    #[prop(optional)] on_commit: Option<Callback<LocalDateTime>>,
    #[prop(optional)] month_names: Option<Vec<String>>,
    #[prop(optional)] weekday_names: Option<Vec<String>>,
) -> impl IntoView {
    let placeholder = ui_text(placeholder, "date-time-field.placeholder", "");
    let aria_label = ui_text(aria_label, "date-time-field.label", "Date and time");
    let picker_label = ui_text(picker_label, "date-time-field.pick", "Pick a date");
    let popup_label = ui_text(popup_label, "date-time-field.popup", "Calendar");
    let icon = ui_icon(icon, "date-time-field.expand", icons::ARROW_DROP_DOWN);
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
    metrics.push(Metric::du("--op-field-calendar-padding", calendar_padding));
    metrics.push(Metric::du(
        "--op-field-calendar-cell-size",
        calendar_cell_size,
    ));
    metrics.push(Metric::du(
        "--op-field-calendar-header-height",
        calendar_header_height,
    ));
    metrics.push(Metric::du(
        "--op-field-calendar-weekday-height",
        calendar_weekday_height,
    ));
    let custom_style = Signal::derive(root_style(metrics, style));
    let format = Callback::new(move |v: LocalDateTime| format_date_time(v, seconds));
    let parse = Callback::new(move |t: String| parse_date_time(&t));
    let popup = PickerPopup::new(custom_style, popup_label, blocked);
    // The calendar and the dial edit a draft; OK commits it. The dial starts on the hand of the
    // time part the caret is in.
    let draft = RwSignal::new(value.get_untracked());
    let hand = RwSignal::new(ClockHand::Hours);
    let host = popup.host;
    let on_open = Callback::new(move |()| {
        draft.set(value.get_untracked());
        let at = caret(host).and_then(|(text, at)| {
            let space = text.find(' ')?;
            (at > space).then(|| hand_at(&text[space + 1..], at - space - 1))
        });
        hand.set(at.unwrap_or(ClockHand::Hours));
    });
    let trailing = popup.button(picker_label, icon, blocked, on_open, None, "");
    let selected = Signal::derive(move || {
        let v = draft.get();
        Some((v.year, v.month, v.day))
    });
    let pick = Callback::new(move |(y, m, d): (i32, u32, u32)| {
        let current = draft.get_untracked();
        if let Some(next) = LocalDateTime::new(y, m, d, current.second_of_day) {
            draft.set(next);
        }
    });
    // The dial edits the time of day of the draft.
    let time = RwSignal::new(draft.get_untracked().second_of_day);
    Effect::new(move |_| {
        let t = draft.get().second_of_day;
        if time.get_untracked() != t {
            time.set(t);
        }
    });
    Effect::new(move |_| {
        let t = time.get();
        let current = draft.get_untracked();
        if current.second_of_day != t {
            draft.set(LocalDateTime {
                second_of_day: t,
                ..current
            });
        }
    });
    let ok = Callback::new(move |()| {
        let next = draft.get_untracked();
        if next != value.get_untracked() {
            value.set(next);
            if let Some(cb) = on_commit {
                cb.run(next);
            }
        }
    });
    let months = StoredValue::new(month_names);
    let weekdays = StoredValue::new(weekday_names);
    view! {
        <div class=root_class("op-value-anchor op-date-time-field", class) style=move || custom_style.get() node_ref=popup.host>
            <ParsedField
                value=value
                format=format
                parse=parse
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
                on_commit=on_commit
                trailing=Some(trailing)
            />
        </div>
        <Popover family="value-fields" default_transition=crate::core::GROW_FROM_ANCHOR dismiss_on_scroll=true node_ref=popup.popup_ref open=popup.open anchor=popup.anchor placement=Placement::BelowStart gap=0.0 class="op-value-popup" role="dialog" label=popup_label.get()>
            <div class="op-picker-popup" style=move || popup.style.get()>
                <div class="op-date-time-popup">
                    <Calendar
                        selected=selected
                        on_pick=pick
                        month_names=months.get_value().unwrap_or_default()
                        weekday_names=weekdays.get_value().unwrap_or_default()
                    />
                    {(!no_clock).then(|| view! {
                        <ClockPicker
                            value=time
                            hour12=hour12
                            minute_step=minute_step
                            seconds=seconds
                            hand=hand
                            enabled=Signal::derive(move || !blocked())
                            size=56.0
                        />
                    })}
                </div>
                <PickerActions open=popup.open on_ok=ok ok_label=ok_label cancel_label=cancel_label enabled=Signal::derive(move || !blocked())/>
            </div>
        </Popover>
    }
}
