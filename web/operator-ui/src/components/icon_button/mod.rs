//! Square icon button with state border feedback; supports sync and async clicks.

use crate::components::tooltip::{InsideTooltip, Tooltip};
use crate::core::{
    ActionResult, AsyncAction, ButtonVariant, ControlState, JobToken, Metric, PendingPhase,
    PendingRun, Press, Slot, link_state, root_class, root_style, sleep_ms, spawn_ripple, ui_icon,
    ui_text, use_pending_phase, use_state_visual,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use operator_ui_tokens::{Icon as IconData, icons, motion};

use crate::core::glyph::{Shown, pending_spinner, pending_swap, symbol};

const ICON_SIZE: &str = "var(--op-button-icon-size, var(--op-dim-icon-small))";

pub(crate) const CSS: &str = include_str!("icon_button.css");

/// Square icon button with state border feedback; supports sync and async clicks.
///
/// With `href`, it renders a real link styled as an icon button and ignores the action props.
#[component]
pub fn IconButton(
    icon: IconData,
    #[prop(optional, into)] label: MaybeProp<String>,
    #[prop(optional, into)] state: Signal<Option<ControlState>>,
    #[prop(default = true.into(), into)] enabled: Signal<bool>,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional, into)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] on_async_click: Option<AsyncAction>,
    /// Fill and icon colors; danger variants also ignore clicks during the result phase.
    #[prop(optional)]
    variant: ButtonVariant,
    /// Navigation target; switches the button to link mode.
    #[prop(optional, into)]
    href: Option<Signal<String>>,
    /// Opens the link in a new tab (link mode only).
    #[prop(optional)]
    new_tab: bool,
    #[prop(optional, into)] size: MaybeProp<f32>,
    #[prop(optional, into)] icon_size: MaybeProp<f32>,
    #[prop(optional, into)] spinner_stroke: MaybeProp<f32>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    #[prop(optional, into)] content: Slot,
    /// Replaces the icon while pending, once the spinner has handed over to the border segment.
    #[prop(optional, into)]
    pending_content: Slot,
    #[prop(optional, into)] loading_label: MaybeProp<String>,
    #[prop(optional, into)] success_label: MaybeProp<String>,
    #[prop(optional)] success_icon: Option<IconData>,
    #[prop(optional, into)] error_label: MaybeProp<String>,
    #[prop(optional)] error_icon: Option<IconData>,
) -> impl IntoView {
    // Inside a ButtonGroup the group can switch the button off and block it while another runs.
    let (enabled, on_async_click) = crate::core::join_action_scope(enabled, on_async_click);
    let has_label = label.get_untracked().is_some();
    let loading_label = ui_text(loading_label, "icon-button.loading", "Loading");
    let success_label = ui_text(success_label, "icon-button.success", "Success");
    let success_icon = ui_icon(success_icon, "icon-button.success", icons::CHECK);
    let error_label = ui_text(error_label, "icon-button.error", "Error");
    let error_icon = ui_icon(error_icon, "icon-button.error", icons::CLOSE);
    let label = ui_text(label, "icon-button.label", "Action");

    let root_metrics = vec![
        Metric::du("--op-button-spinner-stroke", spinner_stroke),
        Metric::du("--op-button-size", size),
        Metric::du("--op-button-icon-size", icon_size),
    ];

    // The label doubles as the tooltip; an explicit parent Tooltip takes over instead.
    let with_tooltip = move |control: AnyView| {
        if has_label && use_context::<InsideTooltip>().is_none() {
            view! { <Tooltip text=label>{control}</Tooltip> }.into_any()
        } else {
            control
        }
    };
    let label_content = move || {
        view! {
            <span class="op-icon-btn-content">
                {if content.is_set() { content.run() } else { Some(symbol(Signal::stored(icon), ICON_SIZE, None)) }}
            </span>
        }
    };

    if let Some(href) = href {
        let press = Press::new();
        let current = link_state(enabled, press);
        let link = view! {
            <a
                class=root_class("op-sb op-sb-bg op-rippled op-icon-btn", class)
                data-variant=variant.as_attr()
                style=root_style(root_metrics, style)
                aria-label=move || label.get()
                href=move || enabled.get().then(|| href.get())
                target=new_tab.then_some("_blank")
                rel=new_tab.then_some("noopener noreferrer")
                role="link"
                data-state=move || current.get().as_str()
                aria-disabled=move || (!enabled.get()).then_some("true")
                on:pointerdown=move |ev| {
                    if enabled.get_untracked() {
                        press.down();
                        spawn_ripple(&ev);
                    }
                }
                on:pointerup=move |_| press.up()
                on:pointerleave=move |_| press.up()
                on:pointercancel=move |_| press.up()
            >
                {label_content()}
            </a>
        };
        return with_tooltip(link.into_any());
    }

    let local = RwSignal::new(ControlState::Idle);
    let show_flash = RwSignal::new(false);
    let job = JobToken::new();
    let press = Press::new();
    let has_action = on_click.is_some() || on_async_click.is_some();

    let current = Signal::derive(move || {
        if !enabled.get() {
            ControlState::Disabled
        } else if loading.get() {
            ControlState::Pending
        } else if let Some(s) = state.get() {
            s
        } else if press.pressed.get() {
            ControlState::Pressed
        } else {
            local.get()
        }
    });
    let phase = use_pending_phase(move || current.get() == ControlState::Pending, true);
    // What the content shows; pressing or hovering must not rebuild it, or the press would
    // end on a new element and the browser would drop the click.
    let has_pending_content = pending_content.is_set();
    let shown = Memo::new(move |_| {
        let s = current.get();
        if phase.get() == Some(PendingPhase::Run) && has_pending_content {
            Shown::PendingContent
        } else if s.is_result() && show_flash.get() {
            if s == ControlState::Success {
                Shown::Success
            } else {
                Shown::Error
            }
        } else {
            Shown::Label
        }
    });
    let visual = use_state_visual(current);
    let clickable = move || has_action && enabled.get() && current.get() != ControlState::Pending;

    let run = move || {
        if variant.is_danger() && current.get_untracked().is_result() {
            return;
        }
        if let Some(action) = on_async_click.clone() {
            let id = job.next();
            spawn_local(async move {
                local.set(ControlState::Pending);
                let result: ActionResult = action.call(()).await;
                if !job.is_current(id) {
                    return;
                }
                local.set(result.into());
                show_flash.set(true);
                sleep_ms(motion::LOCAL_FLASH_ICON_MS).await;
                if !job.is_current(id) {
                    return;
                }
                show_flash.set(false);
                sleep_ms(motion::LOCAL_FLASH_TAIL_MS).await;
                if job.is_current(id) {
                    local.set(ControlState::Idle);
                }
            });
        } else if let Some(cb) = on_click {
            cb.run(());
        }
    };

    let button = view! {
        <button
            type="button"
            class=root_class("op-sb op-sb-bg op-rippled op-icon-btn", class)
            data-variant=variant.as_attr()
            style=root_style(root_metrics, style)
            aria-label=move || label.get()
            data-state=move || visual.state.get()
            data-result=move || visual.result.get()
            data-fading=move || visual.fading.get().then_some("")
            aria-busy=move || (current.get() == ControlState::Pending).then_some("true")
            aria-disabled=move || (!clickable()).then_some("true")
            on:pointerdown=move |ev| {
                if clickable() {
                    press.down();
                    spawn_ripple(&ev);
                }
            }
            on:pointerup=move |_| press.up()
            on:pointerleave=move |_| press.up()
            on:pointercancel=move |_| press.up()
            on:click=move |_| {
                if clickable() {
                    run();
                }
            }
        >
            {pending_swap(
                phase,
                move || pending_spinner("button", ICON_SIZE, loading_label),
                move || match shown.get() {
                    Shown::PendingContent => pending_content.run().into_any(),
                    Shown::Success => symbol(success_icon, ICON_SIZE, Some(success_label)),
                    Shown::Error => symbol(error_icon, ICON_SIZE, Some(error_label)),
                    Shown::Label => label_content().into_any(),
                },
            )}
            <PendingRun phase=phase/>
        </button>
    };
    with_tooltip(button.into_any())
}
