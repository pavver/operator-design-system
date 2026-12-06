//! Live examples for value fields.

use crate::i18n::l;
use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn value_fields() -> AnyView {
    let temp = RwSignal::new(Some(21.5));
    let limit = RwSignal::new(None::<f64>);
    let delay = RwSignal::new(90_000_i64);
    let offset = RwSignal::new(-900_000_i64);
    let alarm = RwSignal::new(7 * 3600 + 30 * 60_u32);
    let when = RwSignal::new(
        LocalDateTime::new(2026, 11, 17, 7 * 3600).unwrap_or(LocalDateTime {
            year: 2026,
            month: 1,
            day: 1,
            second_of_day: 0,
        }),
    );
    let color = RwSignal::new("#2ec4b6".to_string());
    let overlay = RwSignal::new("#e6394699".to_string());
    let lamp = RwSignal::new("#ffb46b".to_string());
    let lamp_kelvin = RwSignal::new(Some(3000_u32));
    let picked = RwSignal::new("#457b9d".to_string());
    let people = RwSignal::new(Some(4.0));
    let cook = RwSignal::new(45 * 60_000_i64);
    let shift_by = RwSignal::new(-(26 * 3_600_000_i64));
    let trip = RwSignal::new(Some(DateRange::new((2026, 7, 12), (2026, 11, 5))));
    let report = RwSignal::new(None::<DateRange>);
    let wake = RwSignal::new(6 * 3600 + 45 * 60_u32);
    let meeting = RwSignal::new(14 * 3600 + 30 * 60_u32);
    let lap = RwSignal::new(10 * 3600 + 5 * 60 + 42_u32);
    let dial = RwSignal::new(21 * 3600 + 15 * 60_u32);
    let swatches: Vec<String> = [
        "#e63946", "#f4a261", "#e9c46a", "#2a9d8f", "#2ec4b6", "#457b9d", "#6d597a", "#f1faee",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    let swatches = StoredValue::new(swatches);
    view! {
        <Example title="Number with a unit" note="Arrow Up/Down steps; invalid or out-of-range text rolls back with the error pulse." block=true>
            <div class="demo-grid-2">
                <NumberField label=l("Target", "Цільова") value=temp unit=Signal::stored("°C".to_string()) step=0.5 min=5.0 max=30.0/>
                <NumberField label=l("Limit (optional)", "Ліміт (необов'язково)") value=limit unit=Signal::stored("kWh".to_string()) allow_empty=true placeholder=l("No limit", "Без обмеження")/>
            </div>
        </Example>
        <Example title="Duration and time" note="Durations accept 1h 30m, 90s, 1:30 and a sign; times accept 07:30 or 0730." block=true>
            <div class="demo-grid-2">
                <DurationField label=l("Delay", "Затримка") value=delay/>
                <DurationField label=l("Offset", "Зсув") value=offset step_ms=60_000/>
                <TimeField label=l("Alarm", "Будильник") value=alarm/>
            </div>
        </Example>
        <Example title="Date, time and colour" note="The arrow opens a calendar or the swatches; text input works too." block=true>
            <div class="demo-grid-2">
                <DateTimeField label=l("Start", "Початок") value=when/>
                <ColorField label=l("Colour", "Колір") value=color swatches=swatches.get_value()/>
            </div>
        </Example>
        <Example title="Steppers" note="The − and + buttons step within min and max and turn off at the bounds." block=true>
            <div class="demo-grid-2">
                <NumberField label=l("Guests", "Гості") value=people min=1.0 max=12.0 steppers=true decimals=0/>
            </div>
        </Example>
        <Example title="Duration picker" note="The arrow opens one column per unit; the buttons carry minutes into hours, and a signed field adds a sign switch." block=true>
            <div class="demo-grid-2">
                <DurationField label=l("Cooking time", "Час готування") value=cook picker_seconds=false/>
                <DurationField label=l("Clock shift", "Зсув годинника") value=shift_by picker_days=true/>
            </div>
            <span class="op-t-caption demo-muted">{move || format!("cook={}ms shift={}ms", cook.get(), shift_by.get())}</span>
        </Example>
        <Example title="Date range" note="Press the first day, move to preview, press the last day; or pick a quick range. Text such as 12 Jul – 5 Nov or 2026-07-12..2026-11-05 works too." block=true>
            <div class="demo-grid-2">
                <DateRangeField label=l("Trip", "Подорож") value=trip/>
                <DateRangeField label=l("Report period (optional)", "Звітний період (необов'язково)") value=report allow_empty=true
                    presets=vec![DateRangePreset::LastDays(7), DateRangePreset::LastMonth, DateRangePreset::LastYear]/>
            </div>
            <span class="op-t-caption demo-muted">
                {move || format!("trip={:?} report={:?}", trip.get(), report.get())}
            </span>
        </Example>
        <Example title="Clock dial" note="The arrow opens a dial on the part the caret is in: drag the hand to the hour, then the minute (and the second). The inner ring holds 00 and 13–23. OK keeps the time; Cancel, Escape or the arrow drop it." block=true>
            <div class="demo-grid-2">
                <TimeField label=l("Wake up", "Підйом") value=wake/>
                <TimeField label=l("Meeting (12-hour, 5-minute step)", "Зустріч (12 годин, крок 5 хвилин)") value=meeting hour12=true minute_step=5/>
                <TimeField label=l("Lap (with seconds)", "Коло (із секундами)") value=lap seconds=true/>
            </div>
        </Example>
        <Example title="Inline ClockPicker" note="The dial alone, for panels and dialogs; the second one has a seconds hand." block=true>
            <div class="demo-stack">
                <ClockPicker value=dial/>
                <ClockPicker value=dial seconds=true/>
                <span class="op-t-caption demo-muted">{move || format!("{:02}:{:02}:{:02}", dial.get() / 3600, dial.get() / 60 % 60, dial.get() % 60)}</span>
            </div>
        </Example>
        <Example title="Colour picker modes" note="Spectrum, RGB, HSL and temperature editors; the code updates live while dragging. Opacity adds an alpha byte." block=true>
            <div class="demo-grid-2">
                <ColorField label=l("Overlay (with opacity)", "Накладання (з прозорістю)") value=overlay alpha=true swatches=swatches.get_value()/>
                <ColorField label=l("Lamp (temperature)", "Лампа (температура)") value=lamp temperature=lamp_kelvin
                    modes=vec![ColorMode::Temperature, ColorMode::Spectrum] min_kelvin=2200.0 max_kelvin=6500.0/>
            </div>
            <span class="op-t-caption demo-muted">
                {move || format!("overlay={} lamp={} kelvin={:?}", overlay.get(), lamp.get(), lamp_kelvin.get())}
            </span>
        </Example>
        <Example title="Inline ColorPicker" note="The editor alone, for panels and dialogs." block=true>
            <div class="demo-stack">
                <ColorPicker value=picked alpha=true swatches=swatches.get_value()/>
                <span class="op-t-caption demo-muted">{move || picked.get()}</span>
            </div>
        </Example>
        <span class="op-t-caption demo-muted">
            {move || format!(
                "temp={:?} limit={:?} delay={}ms offset={}ms alarm={}s when={:?} color={}",
                temp.get(), limit.get(), delay.get(), offset.get(), alarm.get(), when.get(), color.get()
            )}
        </span>
        <Example title="Customization" block=true>
            <div class="demo-grid-2">
                <NumberField value=RwSignal::new(Some(12.0)) label=l("Amount", "Кількість")
                    height=12.0 padding_x=4.0 unit_gap=2.0 unit=Signal::stored("kg".to_string())
                    prepend=|| view! { <Icon icon=icons::EDIT/> }/>
                <DurationField value=RwSignal::new(90_000_i64) label=l("Duration", "Тривалість")
                    height=12.0 gap=2.0 minute_unit=l("m", "хв") second_unit=l("s", "с")
                    after=|| view! { <span>{l("elapsed", "минуло")}</span> }/>
                <TimeField value=RwSignal::new(27_000_u32) label=l("Time", "Час") height=12.0 font_size=16.0
                    before=|| view! { <Icon icon=icons::SETTINGS/> }/>
                <DateTimeField value=when label=l("Start date", "Дата початку") height=12.0 icon_size=6.0 calendar_cell_size=10.0
                    picker_label=l("Open calendar", "Відкрити календар") append=|| view! { <span class="op-field-affix">"local"</span> }/>
                <ColorField value=color label=l("Colour", "Колір") height=12.0 preview_size=6.0 swatch_size=10.0
                    plane_height=32.0 bar_height=8.0 before=|| view! { <Icon icon=icons::COLORIZE/> }/>
                <ParsedField value=RwSignal::new(42_i32) format=Callback::new(|v: i32| v.to_string())
                    parse=Callback::new(|text: String| text.parse::<i32>().ok())
                    label=l("Custom parser", "Власний парсер") height=12.0 padding_x=4.0
                    append=|| view! { <span class="op-field-affix">{l("items", "елементів")}</span> }/>
                <Calendar selected=Signal::stored(Some((2026, 11, 17))) on_pick=Callback::new(|_| {})
                    cell_size=8.0 padding=3.0 next_label=l("Next month", "Наступний місяць")
                    footer=|| view! { <span>{l("Choose a day", "Виберіть день")}</span> }/>
            </div>
        </Example>
        <Example title="Hints, errors and slots" note="A hint, an error, custom label and hint slots, and inner icon and text slots." block=true>
            <div class="demo-grid-2">
                <NumberField label=l("Spindle", "Шпиндель") value=RwSignal::new(Some(12000.0)) unit=Signal::stored("rpm".to_string())
                    hint=l("8 000 – 24 000", "8 000 – 24 000") prepend=|| view! { <Icon icon=icons::SETTINGS/> }/>
                <NumberField label=l("Feed", "Подача") value=RwSignal::new(Some(-5.0)) unit=Signal::stored("mm/min".to_string())
                    error=l("Must be positive", "Має бути додатною")/>
                <TimeField value=RwSignal::new(27_000_u32)
                    label_slot=|| view! { <span class="op-t-caption">{l("Start (label slot)", "Початок (слот підпису)")}</span> }
                    hint_slot=|| view! { <span class="op-t-caption demo-muted">{l("Hint slot", "Слот підказки")}</span> }/>
                <DateTimeField value=when label=l("Inner slots", "Внутрішні слоти")
                    prepend=|| view! { <Icon icon=icons::SETTINGS/> } append=|| view! { <span class="op-field-affix">"UTC"</span> }/>
            </div>
        </Example>
        <Example title="Inline DurationPicker and Calendar" note="The pickers alone, with header and footer slots and every metric at a non-default value." block=true>
            <div class="demo-grid-2">
                <DurationPicker value=RwSignal::new(5_400_000_i64) padding=2.0 gap=2.0 column_width=14.0 button_height=12.0 number_height=18.0 icon_size=6.0 font_size=18.0
                    header=|| view! { <span class="op-t-caption">{l("Header slot", "Слот заголовка")}</span> }
                    footer=|| view! { <span class="op-t-caption">{l("Footer slot", "Слот підвалу")}</span> }/>
                <Calendar selected=Signal::stored(Some((2026, 11, 17))) on_pick=Callback::new(|_| {})
                    cell_size=8.0 padding=2.0 header_height=12.0 weekday_height=9.0 font_size=16.0 caption_font_size=15.0 line_height=22.0 caption_line_height=19.0
                    header=|| view! { <span class="op-t-caption">{l("Header slot", "Слот заголовка")}</span> }/>
            </div>
        </Example>
        <Example title="Picker metrics" note="Popup, picker and dial metrics at non-default values; open each picker." block=true>
            <div class="demo-grid-2">
                <NumberField label=l("Unit padding", "Відступ одиниці") value=RwSignal::new(Some(3.0)) unit=Signal::stored("mm".to_string()) unit_padding_x=4.5 slot_size=12.0 steppers=true/>
                <DateTimeField value=when label=l("Calendar popup", "Спливний календар") popup_shadow_y=1.0 popup_shadow_blur=27.0
                    calendar_padding=2.0 calendar_cell_size=10.0 calendar_header_height=12.0 calendar_weekday_height=9.0/>
                <ColorField value=color label=l("Colour popup", "Спливний колір") picker_gap=2.0 picker_padding_x=2.0 swatch_size=10.0 swatches=swatches.get_value()/>
                <DateRangeField label=l("Range presets", "Швидкі діапазони") value=RwSignal::new(None::<DateRange>) allow_empty=true presets_width=54.0 preset_height=12.0
                    presets=vec![DateRangePreset::LastDays(7), DateRangePreset::LastMonth]/>
                <ClockPicker value=RwSignal::new(9 * 3600_u32) size=72.0 number_size=10.0 hand_width=1.0 readout_font_size=26.0 font_size=16.0/>
                <ColorPicker value=RwSignal::new("#2a9d8f".to_string()) thumb_size=6.0 tab_height=12.0 number_width=21.0 font_size=16.0 plane_height=32.0 bar_height=8.0 swatch_size=10.0 swatches=swatches.get_value()/>
            </div>
        </Example>
    }
    .into_any()
}
