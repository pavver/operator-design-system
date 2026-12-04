//! Live examples for window.

use crate::i18n::l;
use crate::kit::{Example, backend, instant};
use leptos::prelude::*;
use operator_ui::prelude::*;
use wasm_bindgen::JsCast;

/// One window of the demo desktop.
#[derive(Clone, Copy)]
struct DemoWindow {
    rect: RwSignal<WindowRect>,
    open: RwSignal<bool>,
    maximized: RwSignal<bool>,
}

impl DemoWindow {
    fn new(x: f64, y: f64) -> Self {
        Self {
            rect: RwSignal::new(WindowRect {
                x,
                y,
                width: 360.0,
                height: 200.0,
            }),
            open: RwSignal::new(true),
            maximized: RwSignal::new(false),
        }
    }
}

/// Pointer gesture on a window: where it started and the window geometry at that moment.
#[derive(Clone, Copy)]
struct Gesture {
    window: usize,
    edge: Option<ResizeEdge>,
    pointer: (f64, f64),
    start: WindowRect,
    min: (f64, f64),
}

/// Captures the pointer on the element under it, so the gesture continues outside it.
fn capture(ev: &web_sys::PointerEvent) {
    if let Some(target) = ev
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    {
        let _ = target.set_pointer_capture(ev.pointer_id());
    }
}

pub fn window() -> AnyView {
    let b = backend();
    let windows = [DemoWindow::new(24.0, 24.0), DemoWindow::new(200.0, 110.0)];
    // Last entry is the active window and is drawn on top.
    let order = RwSignal::new(vec![0usize, 1]);
    let gesture = RwSignal::new(None::<Gesture>);
    let begin = move |i: usize, edge: Option<ResizeEdge>, ev: &web_sys::PointerEvent| {
        if windows[i].maximized.get_untracked() || ev.button() != 0 {
            return;
        }
        capture(ev);
        let min = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .map_or((0.0, 0.0), |el| window_min_size(&el));
        gesture.set(Some(Gesture {
            window: i,
            edge,
            pointer: (f64::from(ev.client_x()), f64::from(ev.client_y())),
            start: windows[i].rect.get_untracked(),
            min,
        }));
    };

    let focus = move |i: usize| {
        order.update(|o| {
            o.retain(|&w| w != i);
            o.push(i);
        });
    };

    let titles = [
        l("Camera control", "Керування камерами"),
        l("Event log", "Журнал подій"),
    ];
    let icons_of = [icons::VIDEOCAM, icons::INBOX];

    let desktop_window = move |i: usize| {
        let w = windows[i];
        let active = Signal::derive(move || order.with(|o| o.last() == Some(&i)));
        let z = move || order.with(|o| o.iter().position(|&w| w == i).unwrap_or(0) + 1);
        let place = move || {
            if w.maximized.get() {
                format!("z-index:{};", z())
            } else {
                let r = w.rect.get();
                format!(
                    "left:{}px;top:{}px;width:{}px;height:{}px;z-index:{};",
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    z()
                )
            }
        };
        view! {
            <Show when=move || w.open.get()>
                <div
                    class="demo-desktop-slot"
                    data-maximized=move || w.maximized.get().then_some("")
                    style=place
                    on:pointerdown=move |_| focus(i)
                >
                    <Window
                        title=titles[i]
                        icon=icons_of[i]
                        active=active
                        maximized=w.maximized
                        on_minimize=Callback::new(move |()| {
                            w.open.set(false);
                            b.log(format!("[UI] minimize window {}", i + 1));
                        })
                        on_maximize=Callback::new(move |()| w.maximized.update(|m| *m = !*m))
                        on_close=Callback::new(move |()| {
                            w.open.set(false);
                            b.log(format!("[UI] close window {}", i + 1));
                        })
                        on_drag_start=Callback::new(move |ev: web_sys::PointerEvent| begin(i, None, &ev))
                        on_resize_start=Callback::new(move |(edge, ev): (ResizeEdge, web_sys::PointerEvent)| begin(i, Some(edge), &ev))
                    >
                        <div class="demo-window-body">
                            {move || if active.get() {
                                l("Active: accent outline and the stronger shadow. Drag the title to move the window, or an edge or a corner to resize it.", "Активне: контур accent і сильніша тінь. Перетягніть заголовок, щоб посунути вікно, або край чи кут, щоб змінити його розмір.").get()
                            } else {
                                l("Inactive: border_strong outline and a weaker shadow. Click to activate.", "Неактивне: контур border_strong і слабша тінь. Клацніть, щоб активувати.").get()
                            }}
                        </div>
                    </Window>
                </div>
            </Show>
        }
    };

    let on_move = move |ev: web_sys::PointerEvent| {
        let Some(g) = gesture.get_untracked() else {
            return;
        };
        let dx = f64::from(ev.client_x()) - g.pointer.0;
        let dy = f64::from(ev.client_y()) - g.pointer.1;
        let rect = match g.edge {
            Some(edge) => edge.resize(g.start, dx, dy, g.min.0, g.min.1),
            None => WindowRect {
                x: g.start.x + dx,
                y: g.start.y + dy,
                ..g.start
            },
        };
        windows[g.window].rect.set(rect);
    };
    let any_closed = move || windows.iter().any(|w| !w.open.get());

    view! {
        <Example title="Overlapping windows" note="Two overlapping windows: the active one has the accent outline and the stronger shadow. A maximized window has neither. Drag an edge or a corner to resize a window." block=true>
            <div
                class="demo-desktop"
                on:pointermove=on_move
                on:pointerup=move |_| gesture.set(None)
                on:pointercancel=move |_| gesture.set(None)
            >
                {desktop_window(0)}
                {desktop_window(1)}
            </div>
            <Show when=any_closed>
                <ActionButton
                    text=l("Reopen windows", "Відкрити вікна знову")
                    on_click=instant(move || windows.iter().for_each(|w| w.open.set(true)))
                />
            </Show>
        </Example>
        <Example title="Customization" note="Custom outline width, shadow blur and colors via CSS variables." block=true>
            <div class="demo-desktop" data-static="">
                <div class="demo-desktop-slot" style="left:24px;top:24px;">
                    <Window
                        title=l("Custom window", "Власне вікно")
                        outline_width=0.5
                        shadow_blur=8.0
                        min_width=72.0
                        min_height=36.0
                        resize_zone=2.0
                        leading=|| view! { <Icon icon=icons::SETTINGS/> }
                        actions=|| view! { <span class="op-t-caption">"Actions slot"</span> }
                        style="--op-window-outline: var(--op-success); --op-window-background: var(--op-surface-alt);"
                        on_close=Callback::new(move |()| b.log("[UI] close custom window"))
                    >
                        <div class="demo-window-body">{l("Body content", "Вміст вікна")}</div>
                    </Window>
                </div>
            </div>
        </Example>
    }
    .into_any()
}
