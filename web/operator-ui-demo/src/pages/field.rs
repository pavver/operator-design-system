//! Live examples for the public Field shell.

use crate::i18n::l;
use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn field() -> AnyView {
    let focus = [(); 7].map(|_| RwSignal::new(false));
    let state = move |i: usize| focus_state(focus[i]);
    let device_label = l("Device name", "Назва пристрою");
    let address_label = l("Address", "Адреса");
    let amount_label = l("Amount", "Сума");
    let level_label = l("Level", "Рівень");
    view! {
        <Example title="Label and hint" block=true>
            <Field state=state(0) label=device_label hint=l("Use a descriptive name", "Використайте зрозумілу назву")>
                <input class="op-field-input" aria-label=move || device_label.get() on:focus=move |_| focus[0].set(true) on:blur=move |_| focus[0].set(false) value="North gate"/>
            </Field>
        </Example>
        <Example title="Error" block=true>
            <Field state=state(1) label=address_label hint="This hint is replaced" error=l("Enter a valid address", "Введіть правильну адресу")>
                <input class="op-field-input" aria-label=move || address_label.get() on:focus=move |_| focus[1].set(true) on:blur=move |_| focus[1].set(false) aria-invalid="true" value="invalid"/>
            </Field>
        </Example>
        <Example title="Borderless in a table" note="Work offsets G54: each value is a borderless field that reads as table text until it is focused. Z holds an invalid value; B is locked." block=true>
            <div class="demo-offsets">
                <div class="demo-offsets-row demo-offsets-head op-t-caption">
                    <span>{l("Axis", "Вісь")}</span>
                    <span class="demo-offsets-value">{l("Offset", "Зміщення")}</span>
                    <span>{l("Unit", "Одиниці")}</span>
                </div>
                <OffsetRow axis="X" value="120.000"/>
                <OffsetRow axis="Y" value="45.500"/>
                <OffsetRow axis="Z" value="-2..0"/>
                <OffsetRow axis="B" value="0.000" unit="deg" locked=true/>
            </div>
        </Example>
        <Example title="Slots" note="Outer slots, inner text slots, and inner icon slots; inner slots sit flush against the edge, an icon gets a square cell and text uses `op-field-affix`." block=true>
            <div class="demo-stack">
                <Field state=state(2) label=amount_label
                    prepend=|| view! { <span class="op-field-affix">"$"</span> }
                    append=|| view! { <span class="op-field-affix">"USD"</span> }
                    before=|| view! { <Icon icon=icons::EDIT/> }
                    after=|| view! { <span>{l("net", "нетто")}</span> }
                    metrics=FieldMetrics { height: 12.0.into(), padding_x: 4.0.into(), slot_size: 12.0.into(), gap: 2.0.into(), slot_gap: 3.0.into(), font_size: 16.0.into() }
                >
                    <input class="op-field-input" inputmode="decimal" aria-label=move || amount_label.get() on:focus=move |_| focus[2].set(true) on:blur=move |_| focus[2].set(false) value="125.00"/>
                </Field>
                <Field state=state(3) label=l("Search", "Пошук")
                    prepend=|| view! { <Icon icon=icons::SEARCH/> }
                    append=|| view! { <Icon icon=icons::FILTER_LIST/> }
                >
                    <input class="op-field-input" aria-label="Search" on:focus=move |_| focus[3].set(true) on:blur=move |_| focus[3].set(false) placeholder="bracket.nc"/>
                </Field>
                <Field state=state(4) variant=FieldVariant::Borderless
                    label_slot=|| view! { <span class="op-t-caption">{l("Feed (label slot)", "Подача (слот підпису)")}</span> }
                    hint_slot=|| view! { <span class="op-t-caption demo-muted">{l("Hint slot", "Слот підказки")}</span> }
                    prepend=|| view! { <span class="op-field-affix">"F"</span> }
                    append=|| view! { <span class="op-field-affix">"mm/min"</span> }
                    after=|| view! { <IconButton size=10.0 icon_size=6.0 icon=icons::SETTINGS label="Settings"/> }
                >
                    <input class="op-field-input" inputmode="decimal" aria-label="Feed" on:focus=move |_| focus[4].set(true) on:blur=move |_| focus[4].set(false) value="1200"/>
                </Field>
            </div>
        </Example>
        <Example title="Info with a hint" note="An explanation icon is an info IconButton inside a HoverCard: hover, a click, a tap or Tab opens the help. A plain Icon in a slot is decoration only." block=true>
            <Field state=state(6) label=l("Spindle limit", "Обмеження шпинделя")
                append=|| view! { <span class="op-field-affix">"rpm"</span> }
                after=|| view! {
                    <HoverCard placement=Placement::Above aria_label=l("About the spindle limit", "Про обмеження шпинделя") card=|| view! {
                        <span class="op-t-body">{l("Highest speed the job may request; higher S words are clamped.", "Найвища швидкість, яку може запросити програма; більші значення S обмежуються.")}</span>
                    }>
                        <IconButton size=10.0 icon_size=6.0 icon=icons::INFO label=l("About the spindle limit", "Про обмеження шпинделя") on_click=Callback::new(|()| {})/>
                    </HoverCard>
                }
            >
                <input class="op-field-input" inputmode="numeric" aria-label="Spindle limit" value="18000"
                    on:focus=move |_| focus[6].set(true) on:blur=move |_| focus[6].set(false)/>
            </Field>
        </Example>
        <Example title="Custom control" note="Field owns the shell; the caller owns the control and its state." block=true>
            <Field state=state(5) label=level_label hint=l("A native slider inside Field", "Звичайний повзунок усередині Field")>
                <input class="op-field-input" type="range" min="0" max="100" aria-label=move || level_label.get()
                    on:focus=move |_| focus[5].set(true) on:blur=move |_| focus[5].set(false)/>
            </Field>
        </Example>
    }.into_any()
}

/// One work-offset row: an axis name, a borderless field with its own focus and validation, and a unit.
#[component]
fn OffsetRow(
    axis: &'static str,
    value: &'static str,
    #[prop(default = "mm")] unit: &'static str,
    #[prop(optional)] locked: bool,
) -> impl IntoView {
    let text = RwSignal::new(value.to_string());
    let focused = RwSignal::new(false);
    let focused_state = focus_state(focused);
    let state = Signal::derive(move || {
        if locked {
            ControlState::Disabled
        } else {
            focused_state.get()
        }
    });
    let error = Signal::derive(move || {
        text.with(|t| t.trim().parse::<f64>().is_err())
            .then(|| l("Not a number", "Не число").get())
    });
    view! {
        <div class="demo-offsets-row">
            <span class="op-t-row-title">{axis}</span>
            <Field state=state variant=FieldVariant::Borderless error=error>
                <input class="op-field-input" inputmode="decimal" aria-label=format!("{axis} offset") disabled=locked
                    prop:value=move || text.get() on:input=move |ev| text.set(event_target_value(&ev))
                    on:focus=move |_| focused.set(true) on:blur=move |_| focused.set(false)/>
            </Field>
            <span class="demo-muted">{unit}</span>
        </div>
    }
}

/// Field leaves state to the caller: each example tracks its control's focus to show the focus outline.
fn focus_state(focused: RwSignal<bool>) -> Signal<ControlState> {
    Signal::derive(move || {
        if focused.get() {
            ControlState::Focused
        } else {
            ControlState::Idle
        }
    })
}
