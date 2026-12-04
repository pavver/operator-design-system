//! Live examples for Presence and the transition subsystem.

use crate::i18n::l;
use crate::kit::{Example, instant};
use leptos::prelude::*;
use operator_ui::prelude::*;

const KINDS: [TransitionKind; 7] = [
    TransitionKind::None,
    TransitionKind::Fade,
    TransitionKind::FadeScale,
    TransitionKind::FadeSlide,
    TransitionKind::Slide,
    TransitionKind::Grow,
    TransitionKind::Expand,
];
const SIDES: [TransitionSide; 4] = [
    TransitionSide::Top,
    TransitionSide::Bottom,
    TransitionSide::Start,
    TransitionSide::End,
];
const MODES: [MotionMode; 3] = [MotionMode::Full, MotionMode::Reduced, MotionMode::Off];

/// Provides motion settings to the examples inside it only.
#[component]
fn MotionScope(mode: RwSignal<usize>, children: Children) -> impl IntoView {
    provide_motion_settings(Signal::derive(move || MotionSettings {
        mode: MODES[mode.get().min(MODES.len() - 1)],
        ..MotionSettings::default()
    }));
    children()
}

pub fn presence() -> AnyView {
    let kind = RwSignal::new(1usize);
    let side = RwSignal::new(1usize);
    let shown = RwSignal::new(true);
    let transition = Signal::derive(move || {
        let kind = KINDS[kind.get().min(KINDS.len() - 1)];
        let duration = match kind {
            TransitionKind::Slide => motion::SHEET_SLIDE_MS,
            TransitionKind::Expand => motion::EXPAND_MS,
            _ => motion::FADE_MS,
        };
        Transition::new(kind, SIDES[side.get().min(SIDES.len() - 1)], duration)
    });

    let chips = RwSignal::new([true, true, true]);
    let rows = RwSignal::new(true);
    let mode = RwSignal::new(0usize);
    let dialog = RwSignal::new(false);
    let sheet = RwSignal::new(false);
    let panel = RwSignal::new(true);

    view! {
        <Example title="Presets" note="Pick a preset and a side, then hide and show the card. Grow scales out of the side; expand with start or end reveals the width." block=true>
            <div class="demo-stack">
                <SegmentedControl
                    items=vec![
                        SegmentItem::text("none"), SegmentItem::text("fade"), SegmentItem::text("fade-scale"),
                        SegmentItem::text("fade-slide"), SegmentItem::text("slide"), SegmentItem::text("grow"),
                        SegmentItem::text("expand"),
                    ]
                    selected=kind
                />
                <SegmentedControl
                    items=vec![SegmentItem::text("top"), SegmentItem::text("bottom"), SegmentItem::text("start"), SegmentItem::text("end")]
                    selected=side
                />
                <div class="demo-row">
                    <ActionButton text=l("Hide / show", "Сховати / показати") on_click=instant(move || shown.update(|s| *s = !*s))/>
                </div>
                <div class="demo-presence-stage">
                    {move || {
                        let t = transition.get();
                        view! {
                            <Presence show=shown enter=t>
                                <Card>
                                    <div class="op-t-row-title">{l("Spindle", "Шпиндель")}</div>
                                    <div class="op-t-body-small">{l("12 000 rpm, coolant on", "12 000 об/хв, охолодження увімкнено")}</div>
                                </Card>
                            </Presence>
                        }
                    }}
                </div>
            </div>
        </Example>
        <Example title="Around any component" note="Each chip is wrapped in its own Presence with the default fade." block=true>
            <div class="demo-stack">
                <div class="demo-row">
                    {(0..3).map(|i| view! {
                        <ActionButton
                            text=format!("{} {}", if i == 0 { "X" } else if i == 1 { "Y" } else { "Z" }, "±")
                            on_click=instant(move || chips.update(|c| c[i] = !c[i]))
                        />
                    }).collect_view()}
                </div>
                <div class="demo-row">
                    {(0..3).map(|i| view! {
                        <Presence show=Signal::derive(move || chips.get()[i])>
                            <Chip text=if i == 0 { "X" } else if i == 1 { "Y" } else { "Z" }/>
                        </Presence>
                    }).collect_view()}
                </div>
            </div>
        </Example>
        <Example title="Stagger" note="Each row enters `stagger` (30 ms) after the previous one." block=true>
            <div class="demo-stack">
                <div class="demo-row">
                    <ActionButton text=l("Hide / show", "Сховати / показати") on_click=instant(move || rows.update(|r| *r = !*r))/>
                </div>
                <div class="demo-presence-stage">
                    {["X  120.000", "Y   45.500", "Z  −2.000", "A    0.000"].into_iter().enumerate().map(|(i, text)| view! {
                        <Presence show=rows enter=Transition::fade_slide(TransitionSide::Start, motion::FADE_MS).staggered(i) exit=Transition::fade(motion::FADE_MS)>
                            <ListItem title=text/>
                        </Presence>
                    }).collect_view()}
                </div>
            </div>
        </Example>
        <Example title="Motion settings" note="The mode applies to the examples inside this box: full, reduced (fades only) or off." block=true>
            <div class="demo-stack">
                <SegmentedControl
                    items=vec![SegmentItem::text("Full"), SegmentItem::text("Reduced"), SegmentItem::text("Off")]
                    selected=mode
                />
                <MotionScope mode=mode>
                    <div class="demo-row">
                        <Tooltip text="Feed override">
                            <IconButton icon=icons::SETTINGS label="Settings"/>
                        </Tooltip>
                        <ActionButton text=l("Dialog", "Діалог") on_click=instant(move || dialog.set(true))/>
                        <ActionButton text=l("Sheet", "Шторка") on_click=instant(move || sheet.set(true))/>
                        <ActionButton text=l("Panel", "Панель") on_click=instant(move || panel.update(|p| *p = !*p))/>
                    </div>
                    <Presence show=panel enter=Transition::fade_slide(TransitionSide::Top, motion::FADE_MS)>
                        <Card>
                            <div class="op-t-body-small">{l("A panel with a fade-slide from the top.", "Панель із fade-slide зверху.")}</div>
                        </Card>
                    </Presence>
                    <Dialog open=dialog title=l("Transition", "Перехід")>
                        <span class="op-t-body">{l("Fade with a scale from 95%.", "Прозорість і масштаб від 95%.")}</span>
                    </Dialog>
                    <Sheet open=sheet side=SheetSide::Right title="Sheet">
                        <div class="demo-sheet-pad">
                            <span class="op-t-body">{l("Slides in from its edge.", "Виїжджає зі свого краю.")}</span>
                        </div>
                    </Sheet>
                </MotionScope>
            </div>
        </Example>
    }
    .into_any()
}
