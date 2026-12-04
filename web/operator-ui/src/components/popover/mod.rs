//! Floating layer: Popover, the shared base of menus, lists, tooltips and hover cards.

use crate::core::overlay::{
    FloatLimit, FloatPos, OverlayHost, place_at, place_below_start, place_on_side, viewport,
};
use crate::core::{
    Metric, PresenceOptions, Slot, Transition, TransitionSide, root_class, root_style, ui_text,
    use_presence,
};
use leptos::portal::Portal;
use leptos::prelude::*;
use operator_ui_tokens::motion;
use send_wrapper::SendWrapper;
use std::sync::atomic::{AtomicU64, Ordering};
use wasm_bindgen::JsCast;

pub use crate::core::overlay::{LayerAlign, LayerSide};

pub(crate) const CSS: &str = include_str!("popover.css");

/// What a [`Popover`] is attached to, in viewport (CSS pixel) coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PopoverAnchor {
    /// An element's bounding box.
    Rect {
        left: f64,
        top: f64,
        width: f64,
        height: f64,
    },
    /// A pointer position.
    Point { x: f64, y: f64 },
}

impl PopoverAnchor {
    /// The current bounding box of `el`.
    pub fn of(el: &web_sys::Element) -> Self {
        let r = el.get_bounding_client_rect();
        Self::Rect {
            left: r.left(),
            top: r.top(),
            width: r.width(),
            height: r.height(),
        }
    }

    fn rect(self) -> Option<web_sys::DomRect> {
        let (x, y, w, h) = match self {
            Self::Rect {
                left,
                top,
                width,
                height,
            } => (left, top, width, height),
            Self::Point { x, y } => (x, y, 0.0, 0.0),
        };
        web_sys::DomRect::new_with_x_and_y_and_width_and_height(x, y, w, h).ok()
    }

    /// True when the viewport point lies inside the anchor box.
    pub fn contains(self, x: f64, y: f64) -> bool {
        match self {
            Self::Rect {
                left,
                top,
                width,
                height,
            } => x >= left && x <= left + width && y >= top && y <= top + height,
            Self::Point { .. } => false,
        }
    }
}

/// Where a [`Popover`] opens relative to its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// Below, aligned to the start edge; flips above without room.
    #[default]
    BelowStart,
    /// Below, aligned to the end edge; flips above without room.
    BelowEnd,
    /// Below with the anchor's width (lists of a field); flips above without room.
    BelowStretch,
    /// Centered above; flips below without room.
    Above,
    /// Centered below; flips above without room.
    Below,
    /// On a preferred side with a preferred alignment; both bend to keep the layer on screen
    /// (see [`fit_layer`](crate::core::overlay::fit_layer)).
    Side(LayerSide, LayerAlign),
    /// At the anchor point (context menus); shifted inside the viewport.
    AtPoint,
    /// Beside the anchor, top edges aligned, to the right or else to the left (submenus).
    SideStart,
}

/// A new unique layer id, for linking a layer to the layer it opens from (`parent_layer`).
pub fn new_layer_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The overlay host of the nearest theme root, or the document body outside one.
fn mount_point(host: Option<OverlayHost>) -> web_sys::Element {
    host.and_then(|h| h.0.get_untracked())
        .map(|el| el.unchecked_into::<web_sys::Element>())
        .or_else(|| document().body().map(Into::into))
        .unwrap_or_else(|| {
            document()
                .create_element("div")
                .unwrap_or_else(|_| unreachable_host())
        })
}

#[cold]
fn unreachable_host() -> web_sys::Element {
    // Without a document there is nothing to render into; a detached JS object keeps types happy.
    wasm_bindgen::JsValue::NULL.unchecked_into()
}

/// Computes the layer position for a measured size.
pub fn place(anchor: PopoverAnchor, placement: Placement, w: f64, h: f64, gap: f32) -> FloatPos {
    place_limited(anchor, placement, w, h, gap).0
}

/// Computes the layer position and, for centered placements, the size limits that keep the
/// layer inside the viewport (it scrolls when it fits on neither side).
pub fn place_limited(
    anchor: PopoverAnchor,
    placement: Placement,
    w: f64,
    h: f64,
    gap: f32,
) -> (FloatPos, FloatLimit) {
    let Some(rect) = anchor.rect() else {
        return (
            FloatPos {
                left: 0.0,
                top: 0.0,
            },
            FloatLimit::default(),
        );
    };
    let unlimited = |pos| (pos, FloatLimit::default());
    match placement {
        Placement::BelowStart | Placement::BelowStretch => {
            unlimited(place_below_start(&rect, w, h, gap))
        }
        Placement::BelowEnd => unlimited(place_end(&rect, w, h, gap)),
        Placement::Above => place_on_side(&rect, w, h, gap, LayerSide::Above, LayerAlign::Center),
        Placement::Below => place_on_side(&rect, w, h, gap, LayerSide::Below, LayerAlign::Center),
        Placement::Side(side, align) => place_on_side(&rect, w, h, gap, side, align),
        Placement::AtPoint => unlimited(place_at(rect.left(), rect.top(), w, h)),
        Placement::SideStart => unlimited(place_side(&rect, w, h, gap)),
    }
}

// Keep the shared core unchanged while extending gap support to both aligned placements.
fn place_end(rect: &web_sys::DomRect, w: f64, h: f64, gap: f32) -> FloatPos {
    let (vw, vh) = viewport();
    let gap = f64::from(gap * operator_ui_tokens::DU_POINTS);
    let left = (rect.right() - w).clamp(0.0, (vw - w).max(0.0));
    let top = if rect.bottom() + gap + h <= vh || rect.top() - gap < h {
        (rect.bottom() + gap).min((vh - h).max(0.0))
    } else {
        rect.top() - gap - h
    };
    FloatPos { left, top }
}

fn place_side(rect: &web_sys::DomRect, w: f64, h: f64, gap: f32) -> FloatPos {
    let (vw, vh) = viewport();
    let gap = f64::from(gap * operator_ui_tokens::DU_POINTS);
    let left = if rect.right() + gap + w <= vw {
        rect.right() + gap
    } else {
        (rect.left() - gap - w).max(0.0)
    };
    let top = rect.top().clamp(0.0, (vh - h).max(0.0));
    FloatPos { left, top }
}

/// The side a sliding transition of a placed layer comes from: away from the anchor.
fn side_from_anchor(anchor: PopoverAnchor, layer: FloatPos, w: f64, h: f64) -> TransitionSide {
    let (left, top, right, bottom) = match anchor {
        PopoverAnchor::Rect {
            left,
            top,
            width,
            height,
        } => (left, top, left + width, top + height),
        PopoverAnchor::Point { x, y } => (x, y, x, y),
    };
    if layer.top >= bottom - 1.0 {
        TransitionSide::Top
    } else if layer.top + h <= top + 1.0 {
        TransitionSide::Bottom
    } else if layer.left >= right - 1.0 {
        TransitionSide::Start
    } else if layer.left + w <= left + 1.0 {
        TransitionSide::End
    } else {
        TransitionSide::Top
    }
}

/// `--op-tr-origin` at the anchor point nearest to the layer, so a scaling layer grows out of
/// the control it opens from.
fn origin_from_anchor(anchor: PopoverAnchor, layer: FloatPos, w: f64, h: f64) -> String {
    let (cx, cy) = match anchor {
        PopoverAnchor::Rect {
            left,
            top,
            width,
            height,
        } => (left + width / 2.0, top + height / 2.0),
        PopoverAnchor::Point { x, y } => (x, y),
    };
    let x = (cx - layer.left).clamp(0.0, w);
    let y = (cy - layer.top).clamp(0.0, h);
    format!("--op-tr-origin:{x:.1}px {y:.1}px;")
}

fn compute_popover_style(
    position: Option<FloatPos>,
    width: Option<f64>,
    limit: FloatLimit,
    custom_style: Option<String>,
) -> String {
    let visibility = if position.is_some() {
        "visible"
    } else {
        "hidden"
    };
    let coordinates = position
        .map(|p| {
            format!(
                "--op-popover-left:{}px;--op-popover-top:{}px;",
                p.left, p.top
            )
        })
        .unwrap_or_default();
    let width = width.map(|w| format!("width:{w}px;")).unwrap_or_default();
    // A limited layer clips; its content scrolls in a ScrollView that fills the column, so the
    // library Scrollbar is used instead of the native one.
    let clip = if limit.max_width.is_some() || limit.max_height.is_some() {
        "display:flex;flex-direction:column;overflow:hidden;"
    } else {
        ""
    };
    let max_width = limit
        .max_width
        .map(|w| format!("max-width:{w}px;{clip}"))
        .unwrap_or_default();
    let max_height = limit
        .max_height
        .map(|h| {
            format!(
                "max-height:{h}px;{}",
                if max_width.is_empty() { clip } else { "" }
            )
        })
        .unwrap_or_default();
    // The viewport limits come last: they must win over a caller's sizes.
    format!(
        "visibility:{visibility};{coordinates}{width}{}{max_width}{max_height}",
        custom_style.unwrap_or_default()
    )
}

/// Layer size without the viewport limits of the previous placement.
fn natural_size(el: &web_sys::HtmlDivElement) -> (f64, f64) {
    let saved = el.get_attribute("style");
    // Lifting the limits lets scroll views grow, which resets their scroll offset; keep it.
    let scrolled: Vec<(web_sys::Element, i32)> = el
        .query_selector_all(".op-scrollview-viewport")
        .ok()
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.item(i))
                .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
                .map(|e| {
                    let top = e.scroll_top();
                    (e, top)
                })
                .filter(|(_, top)| *top != 0)
                .collect()
        })
        .unwrap_or_default();
    let style = web_sys::HtmlElement::style(el);
    for property in [
        "max-width",
        "max-height",
        "overflow",
        "display",
        "flex-direction",
    ] {
        let _ = style.remove_property(property);
    }
    let size = (f64::from(el.offset_width()), f64::from(el.offset_height()));
    match saved {
        Some(s) => {
            let _ = el.set_attribute("style", &s);
        }
        None => {
            let _ = el.remove_attribute("style");
        }
    }
    for (e, top) in scrolled {
        e.set_scroll_top(top);
    }
    size
}

fn restore_popover_focus(
    layer_el: Option<web_sys::HtmlDivElement>,
    previous: Option<&web_sys::HtmlElement>,
) {
    let active = document().active_element();
    let on_body = match (&active, document().body()) {
        (None, _) => true,
        (Some(a), Some(body)) => a.is_same_node(Some(body.as_ref())),
        (Some(_), None) => false,
    };
    let in_layer = layer_el
        .zip(active.as_ref())
        .is_some_and(|(el, a)| el.contains(Some(a.as_ref())));
    if (on_body || in_layer)
        && let Some(prev) = previous
    {
        let _ = prev.focus();
    }
}

/// Which outside events close an open layer.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
struct Dismiss {
    outside: bool,
    escape: bool,
    resize: bool,
    scroll: bool,
    /// While true, nothing closes the layer; scroll and resize re-place it instead.
    hold: Signal<bool>,
}

#[cfg(target_arch = "wasm32")]
fn setup_popover_window_listeners(
    open: RwSignal<bool>,
    anchor: Signal<PopoverAnchor>,
    layer_id: u64,
    dismiss: Dismiss,
    measure: impl Fn() + Copy + 'static,
) {
    use crate::core::overlay::event_in_layer_tree;
    use leptos::ev;
    let Dismiss {
        outside: dismiss_on_outside,
        escape: dismiss_on_escape,
        resize: dismiss_on_resize,
        scroll: dismiss_on_scroll,
        hold,
    } = dismiss;
    let held = move || hold.get_untracked();
    let down = window_event_listener(ev::pointerdown, move |e| {
        if !dismiss_on_outside || !open.get_untracked() || held() {
            return;
        }
        let in_layer = event_in_layer_tree(&e, layer_id);
        let in_anchor = anchor
            .get_untracked()
            .contains(f64::from(e.client_x()), f64::from(e.client_y()));
        if !in_layer && !in_anchor {
            open.set(false);
        }
    });
    let key = window_event_listener(ev::keydown, move |e| {
        if dismiss_on_escape && open.get_untracked() && !held() && e.key() == "Escape" {
            open.set(false);
        }
    });
    let resize = window_event_listener(ev::resize, move |_| {
        if !open.get_untracked() {
            return;
        }
        if dismiss_on_resize && !held() {
            open.set(false);
        } else {
            measure();
        }
    });
    // Scrolling inside the layer (its own ScrollView) never moves the anchor; re-placing then
    // would rewrite the scroll offset and cut the smooth wheel scroll short.
    let on_scroll = wasm_bindgen::prelude::Closure::<dyn FnMut(web_sys::Event)>::new(
        move |e: web_sys::Event| {
            // Scrolling inside the anchor (a text field moving its caret) moves nothing either.
            let in_anchor = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|el| {
                    // The whole scrolled box lies within the anchor; ancestors are larger.
                    let r = el.get_bounding_client_rect();
                    let a = anchor.get_untracked();
                    a.contains(r.left() + 1.0, r.top() + 1.0)
                        && a.contains(r.right() - 1.0, r.bottom() - 1.0)
                });
            if !open.get_untracked() || in_anchor || event_in_layer_tree(&e, layer_id) {
                return;
            }
            if dismiss_on_scroll && !held() {
                open.set(false);
            } else {
                measure();
            }
        },
    );
    if let Some(w) = web_sys::window() {
        let _ = w.add_event_listener_with_callback_and_bool(
            "scroll",
            on_scroll.as_ref().unchecked_ref(),
            true,
        );
    }
    let scroll = SendWrapper::new(on_scroll);
    on_cleanup(move || {
        down.remove();
        key.remove();
        resize.remove();
        if let Some(w) = web_sys::window() {
            let _ = w.remove_event_listener_with_callback_and_bool(
                "scroll",
                scroll.as_ref().unchecked_ref(),
                true,
            );
        }
    });
}

/// Floating layer mounted in the [`ThemeRoot`](crate::core::ThemeRoot) overlay host.
///
/// It measures itself, places itself next to `anchor`, follows the anchor while the page
/// scrolls or resizes, and closes on a press outside or Escape. Focus returns to the element
/// that had it before opening when the focus was inside the layer.
#[component]
pub fn Popover(
    open: RwSignal<bool>,
    #[prop(into)] anchor: Signal<PopoverAnchor>,
    #[prop(into, default = Placement::BelowStart.into())] placement: Signal<Placement>,
    /// Gap to the anchor in DU.
    #[prop(optional, into)]
    gap: MaybeProp<f32>,
    /// Closes on a press outside the layer and the anchor.
    #[prop(default = true)]
    dismiss_on_outside: bool,
    /// Closes on Escape.
    #[prop(default = true)]
    dismiss_on_escape: bool,
    /// Closes when the window is resized instead of following the anchor.
    #[prop(optional)]
    dismiss_on_resize: bool,
    /// Closes when the page or any container outside the layer scrolls, instead of following
    /// the anchor; scrolling inside the layer keeps it open.
    #[prop(optional)]
    dismiss_on_scroll: bool,
    /// While true, presses outside, Escape, scroll and resize never close the layer (an
    /// action inside it is running); scroll and resize re-place it instead.
    #[prop(default = false.into(), into)]
    hold_open: Signal<bool>,
    /// Returns focus to the previously focused element when the layer closes.
    #[prop(default = true)]
    restore_focus: bool,
    /// Lets pointer events pass through the layer (tooltips).
    #[prop(optional)]
    passive: bool,
    /// Classes of the layer element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    #[prop(optional, into)] style: MaybeProp<String>,
    #[prop(optional, into)] offset_x: MaybeProp<f32>,
    #[prop(optional, into)] offset_y: MaybeProp<f32>,
    #[prop(optional, into)] header: Slot,
    #[prop(optional, into)] actions: Slot,
    #[prop(optional, into)] footer: Slot,
    #[prop(optional, into)] role: Option<String>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] aria_label: MaybeProp<String>,
    /// Reference to the layer element.
    #[prop(optional)]
    node_ref: Option<NodeRef<leptos::html::Div>>,
    /// Id of this layer (from [`new_layer_id`]); a fresh one when not given.
    #[prop(default = None)]
    layer_id: Option<u64>,
    /// The layer this one opens from: presses inside this layer do not close the parent.
    #[prop(default = None)]
    parent_layer: Option<u64>,
    /// Called once per opening, after the first placement, with the layer visible.
    #[prop(optional)]
    on_placed: Option<Callback<()>>,
    /// Enter transition; the default is a fade over `fade` (`150 ms`).
    #[prop(optional, into)]
    enter: MaybeProp<Transition>,
    /// Exit transition; the default mirrors the enter.
    #[prop(optional, into)]
    exit: MaybeProp<Transition>,
    /// Component family for application transition overrides.
    #[prop(default = "popover")]
    family: &'static str,
    /// Default transition of the component that builds on this layer, used when neither
    /// `enter` nor an application override is set; a fade over `fade` (`150 ms`) when absent.
    #[prop(optional)]
    default_transition: Option<Transition>,
    children: ChildrenFn,
) -> impl IntoView {
    let legacy_label = label;
    let label = ui_text(
        Signal::derive(move || aria_label.get().or_else(|| legacy_label.clone())).into(),
        "popover.label",
        "",
    );
    let header = StoredValue::new(header);
    let actions = StoredValue::new(actions);
    let footer = StoredValue::new(footer);
    let layer = node_ref.unwrap_or_default();
    let layer_id = layer_id.unwrap_or_else(new_layer_id);
    let pos = RwSignal::new(None::<FloatPos>);
    let width = RwSignal::new(None::<f64>);
    let limit = RwSignal::new(FloatLimit::default());
    let enter_side = RwSignal::new(TransitionSide::Top);
    let origin = RwSignal::new(String::new());
    let default_transition = default_transition.unwrap_or(Transition::fade(motion::FADE_MS));
    let previous_focus = StoredValue::new(None::<SendWrapper<web_sys::HtmlElement>>);
    let host = use_context::<OverlayHost>();
    let presence = use_presence(
        open.into(),
        PresenceOptions {
            family,
            enter: Signal::derive(move || enter.get()),
            exit: Signal::derive(move || exit.get()),
            default_enter: default_transition,
            default_exit: default_transition,
        },
    );
    let tr_attr = presence.attr();

    let measure = move || {
        let Some(el) = layer.try_get_untracked().flatten() else {
            return;
        };
        let a = anchor.get_untracked();
        let placement = placement.get_untracked();
        if placement == Placement::BelowStretch
            && let PopoverAnchor::Rect { width: w, .. } = a
        {
            width.set(Some(w));
        }
        // Natural size: the limits of the previous pass are lifted for this one read, so a
        // layer that scrolls its content is measured at full size and the limit never locks in.
        let (w, h) = natural_size(&el);
        let first = pos.get_untracked().is_none();
        let gap = window()
            .get_computed_style(&el)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("scroll-margin-top").ok())
            .and_then(|s| s.trim_end_matches("px").parse::<f32>().ok())
            .unwrap_or(0.0)
            / operator_ui_tokens::DU_POINTS;
        let (placed, limits) = place_limited(a, placement, w, h, gap);
        enter_side.set(side_from_anchor(a, placed, w, h));
        origin.set(origin_from_anchor(a, placed, w, h));
        limit.set(limits);
        pos.set(Some(placed));
        // The layer becomes visible on the next render; focusing a hidden element fails.
        if first && let Some(cb) = on_placed {
            request_animation_frame(move || cb.run(()));
        }
    };

    Effect::new(move |was_open: Option<bool>| {
        let is_open = open.get();
        if is_open && was_open != Some(true) {
            previous_focus.set_value(
                document()
                    .active_element()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                    .map(SendWrapper::new),
            );
            pos.set(None);
            width.set(None);
            limit.set(FloatLimit::default());
            request_animation_frame(measure);
        } else if !is_open && was_open == Some(true) && restore_focus {
            restore_popover_focus(
                layer.try_get_untracked().flatten(),
                previous_focus.get_value().as_deref(),
            );
        }
        is_open
    });
    // A reactive anchor (a new pointer position) re-places an open layer.
    Effect::new(move |_| {
        let _ = (
            anchor.get(),
            placement.get(),
            gap.get(),
            class.get(),
            style.get(),
        );
        if open.get_untracked() {
            request_animation_frame(measure);
        }
    });

    // Slot content, translated strings and metric variables can change the layer size.
    Effect::new(move |_| {
        let Some(el) = layer.get() else {
            return;
        };
        let callback = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(measure);
        let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) else {
            return;
        };
        observer.observe(&el);
        let keep = SendWrapper::new((observer, callback));
        on_cleanup(move || keep.0.disconnect());
    });

    // Window listeners exist only in a browser: rendering on a server has no window.
    #[cfg(target_arch = "wasm32")]
    setup_popover_window_listeners(
        open,
        anchor,
        layer_id,
        Dismiss {
            outside: dismiss_on_outside,
            escape: dismiss_on_escape,
            resize: dismiss_on_resize,
            scroll: dismiss_on_scroll,
            hold: hold_open,
        },
        measure,
    );
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        measure,
        dismiss_on_outside,
        dismiss_on_escape,
        dismiss_on_resize,
        dismiss_on_scroll,
        hold_open,
        layer_id,
    );

    let children = StoredValue::new(children);
    let custom_style = root_style(
        vec![
            Metric::du("--op-popover-offset-x", offset_x),
            Metric::du("--op-popover-offset-y", offset_y),
            Metric::du("--op-popover-gap", gap),
        ],
        style,
    );
    let full_style = Signal::derive(move || {
        let p = pos.get();
        let vars = presence
            .transition
            .get()
            .resolve_side(enter_side.get())
            .css_vars();
        compute_popover_style(p, width.get(), limit.get(), custom_style()) + &vars + &origin.get()
    });
    let role = StoredValue::new(role);

    view! {
        <Show when=move || presence.mounted.get()>
            <Portal mount=mount_point(host)>
                <div
                    node_ref=layer
                    class=root_class("op-popover op-raised", class)
                    data-op-tr=move || pos.get().and(tr_attr.get())
                    data-passive=passive.then_some("")
                    data-op-layer=layer_id.to_string()
                    data-op-parent=parent_layer.map(|p| p.to_string())
                    role=role.get_value()
                    aria-label=move || { let value = label.get(); (!value.is_empty()).then_some(value) }
                    style=move || full_style.get()
                >
                    {header.with_value(Slot::run)}
                    {children.with_value(|c| c())}
                    {actions.with_value(Slot::run)}
                    {footer.with_value(Slot::run)}
                </div>
            </Portal>
        </Show>
    }
}
