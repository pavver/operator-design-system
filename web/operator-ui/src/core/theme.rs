//! Theme root: injects the stylesheet and exposes the active theme through context.

use leptos::prelude::*;
pub use operator_ui_tokens::Theme;
use std::sync::LazyLock;

const TOKENS_CSS: &str = include_str!("../../style/tokens.css");
const BASE_CSS: &str = include_str!("base.css");
const STATE_CSS: &str = include_str!("state.css");
const HOVER_CSS: &str = include_str!("hover.css");
#[cfg(any(feature = "action-button", feature = "icon-button"))]
const BUTTON_VARIANT_CSS: &str = include_str!("button_variant.css");
const ELEVATION_CSS: &str = include_str!("elevation.css");
#[cfg(any(feature = "code-block", feature = "console-terminal"))]
const STYLED_TEXT_CSS: &str = include_str!("styled_text.css");

fn stylesheet() -> &'static str {
    static CSS: LazyLock<String> = LazyLock::new(|| {
        let parts = [
            TOKENS_CSS,
            BASE_CSS,
            #[cfg(feature = "presence")]
            crate::components::presence::CSS,
            #[cfg(feature = "swap")]
            crate::components::swap::CSS,
            #[cfg(feature = "primitives")]
            crate::components::primitives::CSS,
            STATE_CSS,
            ELEVATION_CSS,
            #[cfg(feature = "action-button")]
            crate::components::action_button::CSS,
            #[cfg(feature = "icon-button")]
            crate::components::icon_button::CSS,
            #[cfg(feature = "switch")]
            crate::components::switch::CSS,
            #[cfg(feature = "checkbox")]
            crate::components::checkbox::CSS,
            #[cfg(feature = "checkbox-group")]
            crate::components::checkbox_group::CSS,
            #[cfg(feature = "field")]
            crate::components::field::CSS,
            #[cfg(feature = "text-field")]
            crate::components::text_field::CSS,
            #[cfg(feature = "slider")]
            crate::components::slider::CSS,
            #[cfg(feature = "stepper")]
            crate::components::stepper::CSS,
            #[cfg(feature = "segmented-control")]
            crate::components::segmented_control::CSS,
            #[cfg(feature = "dropdown-menu")]
            crate::components::dropdown_menu::CSS,
            #[cfg(feature = "list-item")]
            crate::components::list_item::CSS,
            #[cfg(feature = "status-badge")]
            crate::components::status_badge::CSS,
            #[cfg(feature = "avatar")]
            crate::components::avatar::CSS,
            #[cfg(feature = "header")]
            crate::components::header::CSS,
            #[cfg(any(feature = "code-block", feature = "console-terminal"))]
            STYLED_TEXT_CSS,
            #[cfg(feature = "console-terminal")]
            crate::components::console_terminal::CSS,
            #[cfg(feature = "confirm-dialog")]
            crate::components::confirm_dialog::CSS,
            #[cfg(feature = "marquee-text")]
            crate::components::marquee_text::CSS,
            #[cfg(feature = "tooltip")]
            crate::components::tooltip::CSS,
            #[cfg(feature = "theme-toggle")]
            crate::components::theme_toggle::CSS,
            #[cfg(feature = "toast")]
            crate::components::toast::CSS,
            #[cfg(feature = "banner")]
            crate::components::banner::CSS,
            #[cfg(feature = "linear-progress")]
            crate::components::linear_progress::CSS,
            #[cfg(feature = "skeleton")]
            crate::components::skeleton::CSS,
            #[cfg(feature = "empty-state")]
            crate::components::empty_state::CSS,
            #[cfg(feature = "text-area")]
            crate::components::text_area::CSS,
            #[cfg(feature = "search-field")]
            crate::components::search_field::CSS,
            #[cfg(feature = "radio-group")]
            crate::components::radio_group::CSS,
            #[cfg(feature = "combobox")]
            crate::components::combobox::CSS,
            #[cfg(feature = "language-picker")]
            crate::components::language_picker::CSS,
            #[cfg(feature = "chip")]
            crate::components::chip::CSS,
            #[cfg(feature = "menu")]
            crate::components::menu::CSS,
            #[cfg(feature = "dialog")]
            crate::components::dialog::CSS,
            #[cfg(feature = "tabs")]
            crate::components::tabs::CSS,
            #[cfg(feature = "sheet")]
            crate::components::sheet::CSS,
            #[cfg(feature = "pagination")]
            crate::components::pagination::CSS,
            #[cfg(feature = "data-table")]
            crate::components::data_table::CSS,
            #[cfg(feature = "counter")]
            crate::components::counter::CSS,
            #[cfg(feature = "property-list")]
            crate::components::property_list::CSS,
            #[cfg(feature = "accordion")]
            crate::components::accordion::CSS,
            #[cfg(feature = "code-block")]
            crate::components::code_block::CSS,
            #[cfg(feature = "kbd")]
            crate::components::kbd::CSS,
            #[cfg(feature = "toolbar")]
            crate::components::toolbar::CSS,
            #[cfg(feature = "title-bar")]
            crate::components::title_bar::CSS,
            #[cfg(feature = "window")]
            crate::components::window::CSS,
            #[cfg(feature = "split-pane")]
            crate::components::split_pane::CSS,
            #[cfg(feature = "scroll-area")]
            crate::components::scroll_area::CSS,
            #[cfg(feature = "scrollbar")]
            crate::components::scrollbar::CSS,
            #[cfg(feature = "popover")]
            crate::components::popover::CSS,
            #[cfg(feature = "hover-card")]
            crate::components::hover_card::CSS,
            #[cfg(feature = "graph")]
            crate::components::graph::CSS,
            #[cfg(feature = "code-field")]
            crate::components::code_field::CSS,
            #[cfg(feature = "navigation-rail")]
            crate::components::navigation_rail::CSS,
            #[cfg(feature = "side-panel")]
            crate::components::side_panel::CSS,
            #[cfg(feature = "tree")]
            crate::components::tree::CSS,
            #[cfg(any(
                feature = "number-field",
                feature = "duration-field",
                feature = "time-field",
                feature = "date-time-field",
                feature = "date-range-field",
                feature = "color-field"
            ))]
            crate::components::value_field::CSS,
            #[cfg(feature = "virtual-list")]
            crate::components::virtual_list::CSS,
            #[cfg(feature = "aspect-ratio")]
            crate::components::aspect_ratio::CSS,
            #[cfg(feature = "breadcrumbs")]
            crate::components::breadcrumbs::CSS,
            #[cfg(feature = "button-group")]
            crate::components::button_group::CSS,
            #[cfg(feature = "chat-message")]
            crate::components::chat_message::CSS,
            #[cfg(feature = "circular-progress")]
            crate::components::circular_progress::CSS,
            #[cfg(feature = "image")]
            crate::components::image::CSS,
            #[cfg(feature = "loading-bar")]
            crate::components::loading_bar::CSS,
            #[cfg(feature = "loading-overlay")]
            crate::components::loading_overlay::CSS,
            #[cfg(feature = "space")]
            crate::components::space::CSS,
            #[cfg(feature = "timeline")]
            crate::components::timeline::CSS,
            #[cfg(feature = "video")]
            crate::components::video::CSS,
            #[cfg(feature = "editor")]
            crate::components::editor::CSS,
            #[cfg(feature = "action-stack")]
            crate::components::action_stack::CSS,
            #[cfg(feature = "file-field")]
            crate::components::file_field::CSS,
            #[cfg(feature = "form")]
            crate::components::form::CSS,
            #[cfg(feature = "knob")]
            crate::components::knob::CSS,
            #[cfg(feature = "popup-edit")]
            crate::components::popup_edit::CSS,
            #[cfg(feature = "range-slider")]
            crate::components::range_slider::CSS,
            #[cfg(feature = "rating")]
            crate::components::rating::CSS,
            #[cfg(feature = "split-button")]
            crate::components::split_button::CSS,
            #[cfg(feature = "uploader")]
            crate::components::uploader::CSS,
            #[cfg(feature = "gallery")]
            crate::components::gallery::CSS,
            #[cfg(feature = "gallery-viewer")]
            crate::components::gallery_viewer::CSS,
            #[cfg(feature = "launcher-tile")]
            crate::components::launcher_tile::CSS,
            #[cfg(feature = "ptz-pad")]
            crate::components::ptz_pad::CSS,
            #[cfg(feature = "video-stream")]
            crate::components::video_stream::CSS,
            #[cfg(feature = "chat-input")]
            crate::components::chat_input::CSS,
            #[cfg(feature = "emoji-picker")]
            crate::components::emoji_picker::CSS,
            #[cfg(feature = "gif-picker")]
            crate::components::gif_picker::CSS,
            #[cfg(feature = "media-keyboard")]
            crate::components::media_keyboard::CSS,
            #[cfg(feature = "media-record-button")]
            crate::components::media_record_button::CSS,
            #[cfg(feature = "ptt-button")]
            crate::components::ptt_button::CSS,
            #[cfg(feature = "reaction-picker")]
            crate::components::reaction_picker::CSS,
            #[cfg(feature = "sticker-picker")]
            crate::components::sticker_picker::CSS,
            #[cfg(feature = "carousel")]
            crate::components::carousel::CSS,
            #[cfg(feature = "infinite-scroll")]
            crate::components::infinite_scroll::CSS,
            #[cfg(feature = "layout")]
            crate::components::layout::CSS,
            #[cfg(feature = "parallax")]
            crate::components::parallax::CSS,
            #[cfg(feature = "pull-to-refresh")]
            crate::components::pull_to_refresh::CSS,
            #[cfg(feature = "swipe-item")]
            crate::components::swipe_item::CSS,
            #[cfg(feature = "tab-panels")]
            crate::components::tab_panels::CSS,
            #[cfg(feature = "wizard")]
            crate::components::wizard::CSS,
            HOVER_CSS,
            #[cfg(any(feature = "action-button", feature = "icon-button"))]
            BUTTON_VARIANT_CSS,
        ];
        // One cascade layer: unlayered application CSS always wins over component styles,
        // whatever the selector specificity.
        format!("@layer operator {{\n{}\n}}\n", parts.concat())
    });
    &CSS
}

/// Active theme and mode, provided to every descendant component.
#[derive(Clone, Copy)]
pub struct OperatorTheme {
    pub theme: RwSignal<Theme>,
    pub dark: RwSignal<bool>,
    pub locale: RwSignal<crate::core::Locale>,
}

impl OperatorTheme {
    /// Returns the nearest theme context, or the default dark Operator theme.
    pub fn current() -> Self {
        use_context::<Self>().unwrap_or_else(|| Self {
            theme: RwSignal::new(Theme::Operator),
            dark: RwSignal::new(true),
            locale: RwSignal::new(crate::core::Locale::En),
        })
    }
}

/// Root container that applies `data-op-theme` / `data-op-mode` and injects the CSS once.
///
/// Nested roots are allowed (e.g. side-by-side dark and light previews);
/// only the outermost root injects the stylesheet.
#[component]
pub fn ThemeRoot(
    #[prop(optional)] theme: Option<RwSignal<Theme>>,
    #[prop(optional)] dark: Option<RwSignal<bool>>,
    /// Language of built-in component strings; nested roots inherit the outer one when unset.
    /// Use [`use_ui_preferences`](crate::core::use_ui_preferences) to keep it across reloads.
    #[prop(optional)]
    locale: Option<RwSignal<crate::core::Locale>>,
    #[prop(optional, into)] class: String,
    /// Translations of component strings; nested roots inherit the outer lookup when unset.
    #[prop(optional, into)]
    strings: Option<Callback<&'static str, Option<String>>>,
    /// Replacements of semantic icons; nested roots inherit the outer lookup when unset.
    #[prop(optional, into)]
    icons: Option<Callback<&'static str, Option<operator_ui_tokens::Icon>>>,
    children: Children,
) -> impl IntoView {
    let parent = use_context::<OperatorTheme>();
    if let Some(strings) = strings {
        provide_context(crate::core::UiStrings(strings));
    }
    if let Some(icons) = icons {
        provide_context(crate::core::UiIcons(icons));
    }
    let ctx = OperatorTheme {
        theme: theme.unwrap_or_else(|| {
            parent
                .map(|p| p.theme)
                .unwrap_or_else(|| RwSignal::new(Theme::Operator))
        }),
        dark: dark.unwrap_or_else(|| {
            parent
                .map(|p| p.dark)
                .unwrap_or_else(|| RwSignal::new(true))
        }),
        locale: locale.unwrap_or_else(|| {
            parent
                .map(|p| p.locale)
                .unwrap_or_else(|| RwSignal::new(crate::core::Locale::En))
        }),
    };
    provide_context(crate::core::UiLocale(ctx.locale.into()));
    provide_context(ctx);
    let host = NodeRef::<leptos::html::Div>::new();
    provide_context(crate::core::overlay::OverlayHost(host));
    let inject = parent.is_none();
    view! {
        <div
            class=format!("op-root {class}")
            data-op-theme=move || ctx.theme.get().id()
            data-op-mode=move || if ctx.dark.get() { "dark" } else { "light" }
            lang=move || ctx.locale.get().code()
        >
            {inject.then(|| view! { <style>{stylesheet()}</style> })}
            {children()}
            <div node_ref=host class="op-overlay-host"></div>
        </div>
    }
}
