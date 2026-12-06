//! Operator UI core component library for Leptos (CSR).
//!
//! Wrap the application in [`ThemeRoot`] to inject the generated tokens and component styles.

pub mod components;
pub mod core;

pub use operator_ui_tokens as tokens;

/// Convenient glob import of every public component and type.
pub mod prelude {
    #[cfg(feature = "accordion")]
    pub use crate::components::accordion::*;
    #[cfg(feature = "action-button")]
    pub use crate::components::action_button::*;
    #[cfg(feature = "action-stack")]
    pub use crate::components::action_stack::*;
    #[cfg(feature = "aspect-ratio")]
    pub use crate::components::aspect_ratio::*;
    #[cfg(feature = "avatar")]
    pub use crate::components::avatar::*;
    #[cfg(feature = "banner")]
    pub use crate::components::banner::*;
    #[cfg(feature = "breadcrumbs")]
    pub use crate::components::breadcrumbs::*;
    #[cfg(feature = "button-group")]
    pub use crate::components::button_group::*;
    #[cfg(feature = "carousel")]
    pub use crate::components::carousel::*;
    #[cfg(feature = "chat-input")]
    pub use crate::components::chat_input::*;
    #[cfg(feature = "chat-message")]
    pub use crate::components::chat_message::*;
    #[cfg(feature = "checkbox")]
    pub use crate::components::checkbox::*;
    #[cfg(feature = "checkbox-group")]
    pub use crate::components::checkbox_group::*;
    #[cfg(feature = "chip")]
    pub use crate::components::chip::*;
    #[cfg(feature = "circular-progress")]
    pub use crate::components::circular_progress::*;
    #[cfg(feature = "code-block")]
    pub use crate::components::code_block::*;
    #[cfg(feature = "code-field")]
    pub use crate::components::code_field::{CodeCompletion, CodeField, CodeSpan, CodeToken};
    #[cfg(feature = "combobox")]
    pub use crate::components::combobox::*;
    #[cfg(feature = "confirm-dialog")]
    pub use crate::components::confirm_dialog::*;
    #[cfg(feature = "console-terminal")]
    pub use crate::components::console_terminal::*;
    #[cfg(feature = "counter")]
    pub use crate::components::counter::*;
    #[cfg(feature = "data-table")]
    pub use crate::components::data_table::*;
    #[cfg(feature = "dialog")]
    pub use crate::components::dialog::*;
    #[cfg(feature = "dropdown-menu")]
    pub use crate::components::dropdown_menu::*;
    #[cfg(feature = "editor")]
    pub use crate::components::editor::*;
    #[cfg(feature = "emoji-picker")]
    pub use crate::components::emoji_picker::*;
    #[cfg(feature = "empty-state")]
    pub use crate::components::empty_state::*;
    #[cfg(feature = "field")]
    pub use crate::components::field::*;
    #[cfg(feature = "file-field")]
    pub use crate::components::file_field::*;
    #[cfg(feature = "form")]
    pub use crate::components::form::*;
    #[cfg(feature = "gallery")]
    pub use crate::components::gallery::*;
    #[cfg(feature = "gallery-viewer")]
    pub use crate::components::gallery_viewer::*;
    #[cfg(feature = "gif-picker")]
    pub use crate::components::gif_picker::*;
    #[cfg(feature = "graph")]
    pub use crate::components::graph::*;
    #[cfg(feature = "header")]
    pub use crate::components::header::*;
    #[cfg(feature = "hover-card")]
    pub use crate::components::hover_card::*;
    #[cfg(feature = "icon-button")]
    pub use crate::components::icon_button::*;
    #[cfg(feature = "image")]
    pub use crate::components::image::*;
    #[cfg(feature = "infinite-scroll")]
    pub use crate::components::infinite_scroll::*;
    #[cfg(feature = "kbd")]
    pub use crate::components::kbd::*;
    #[cfg(feature = "knob")]
    pub use crate::components::knob::*;
    #[cfg(feature = "language-picker")]
    pub use crate::components::language_picker::*;
    #[cfg(feature = "launcher-tile")]
    pub use crate::components::launcher_tile::*;
    #[cfg(feature = "layout")]
    pub use crate::components::layout::*;
    #[cfg(feature = "linear-progress")]
    pub use crate::components::linear_progress::*;
    #[cfg(feature = "list-item")]
    pub use crate::components::list_item::*;
    #[cfg(feature = "loading-bar")]
    pub use crate::components::loading_bar::*;
    #[cfg(feature = "loading-overlay")]
    pub use crate::components::loading_overlay::*;
    #[cfg(feature = "marquee-text")]
    pub use crate::components::marquee_text::*;
    #[cfg(feature = "media-keyboard")]
    pub use crate::components::media_keyboard::*;
    #[cfg(feature = "media-record-button")]
    pub use crate::components::media_record_button::*;
    #[cfg(feature = "menu")]
    pub use crate::components::menu::*;
    #[cfg(feature = "navigation-rail")]
    pub use crate::components::navigation_rail::*;
    #[cfg(feature = "pagination")]
    pub use crate::components::pagination::*;
    #[cfg(feature = "parallax")]
    pub use crate::components::parallax::*;
    #[cfg(feature = "popover")]
    pub use crate::components::popover::*;
    #[cfg(feature = "popup-edit")]
    pub use crate::components::popup_edit::*;
    #[cfg(feature = "presence")]
    pub use crate::components::presence::*;
    #[cfg(feature = "primitives")]
    pub use crate::components::primitives::*;
    #[cfg(feature = "property-list")]
    pub use crate::components::property_list::*;
    #[cfg(feature = "ptt-button")]
    pub use crate::components::ptt_button::*;
    #[cfg(feature = "ptz-pad")]
    pub use crate::components::ptz_pad::*;
    #[cfg(feature = "pull-to-refresh")]
    pub use crate::components::pull_to_refresh::*;
    #[cfg(feature = "radio-group")]
    pub use crate::components::radio_group::*;
    #[cfg(feature = "range-slider")]
    pub use crate::components::range_slider::*;
    #[cfg(feature = "rating")]
    pub use crate::components::rating::*;
    #[cfg(feature = "reaction-picker")]
    pub use crate::components::reaction_picker::*;
    #[cfg(feature = "scroll-area")]
    pub use crate::components::scroll_area::*;
    #[cfg(feature = "scrollbar")]
    pub use crate::components::scrollbar::*;
    #[cfg(feature = "search-field")]
    pub use crate::components::search_field::*;
    #[cfg(feature = "segmented-control")]
    pub use crate::components::segmented_control::*;
    #[cfg(feature = "sheet")]
    pub use crate::components::sheet::*;
    #[cfg(feature = "side-panel")]
    pub use crate::components::side_panel::*;
    #[cfg(feature = "skeleton")]
    pub use crate::components::skeleton::*;
    #[cfg(feature = "slider")]
    pub use crate::components::slider::*;
    #[cfg(feature = "space")]
    pub use crate::components::space::*;
    #[cfg(feature = "split-button")]
    pub use crate::components::split_button::*;
    #[cfg(feature = "split-pane")]
    pub use crate::components::split_pane::*;
    #[cfg(feature = "status-badge")]
    pub use crate::components::status_badge::*;
    #[cfg(feature = "stepper")]
    pub use crate::components::stepper::*;
    #[cfg(feature = "sticker-picker")]
    pub use crate::components::sticker_picker::*;
    #[cfg(feature = "swap")]
    pub use crate::components::swap::*;
    #[cfg(feature = "swipe-item")]
    pub use crate::components::swipe_item::*;
    #[cfg(feature = "switch")]
    pub use crate::components::switch::*;
    #[cfg(feature = "tab-panels")]
    pub use crate::components::tab_panels::*;
    #[cfg(feature = "tabs")]
    pub use crate::components::tabs::*;
    #[cfg(feature = "text-area")]
    pub use crate::components::text_area::*;
    #[cfg(feature = "text-field")]
    pub use crate::components::text_field::*;
    #[cfg(feature = "theme-toggle")]
    pub use crate::components::theme_toggle::*;
    #[cfg(feature = "timeline")]
    pub use crate::components::timeline::*;
    #[cfg(feature = "title-bar")]
    pub use crate::components::title_bar::*;
    #[cfg(feature = "toast")]
    pub use crate::components::toast::*;
    #[cfg(feature = "toolbar")]
    pub use crate::components::toolbar::*;
    #[cfg(feature = "tooltip")]
    pub use crate::components::tooltip::*;
    #[cfg(feature = "tree")]
    pub use crate::components::tree::*;
    #[cfg(feature = "uploader")]
    pub use crate::components::uploader::*;
    #[cfg(any(feature = "date-time-field", feature = "date-range-field"))]
    pub use crate::components::value_field::Calendar;
    #[cfg(feature = "date-time-field")]
    pub use crate::components::value_field::DateTimeField;
    #[cfg(feature = "number-field")]
    pub use crate::components::value_field::NumberField;
    #[cfg(feature = "time-field")]
    pub use crate::components::value_field::{ClockHand, ClockPicker, TimeField};
    #[cfg(feature = "color-field")]
    pub use crate::components::value_field::{ColorField, ColorMode, ColorPicker};
    #[cfg(feature = "date-range-field")]
    pub use crate::components::value_field::{
        DateRangeField,
        parse::{DateRange, DateRangePreset, LocalDate},
    };
    #[cfg(feature = "duration-field")]
    pub use crate::components::value_field::{DurationField, DurationPicker};
    #[cfg(any(
        feature = "number-field",
        feature = "duration-field",
        feature = "time-field",
        feature = "date-time-field",
        feature = "date-range-field",
        feature = "color-field"
    ))]
    pub use crate::components::value_field::{ParsedField, parse::LocalDateTime};
    #[cfg(feature = "video")]
    pub use crate::components::video::*;
    #[cfg(feature = "video-stream")]
    pub use crate::components::video_stream::*;
    #[cfg(feature = "virtual-list")]
    pub use crate::components::virtual_list::*;
    #[cfg(feature = "window")]
    pub use crate::components::window::*;
    #[cfg(feature = "wizard")]
    pub use crate::components::wizard::*;
    #[cfg(feature = "observers")]
    pub use crate::core::observers::*;
    pub use crate::core::theme::{OperatorTheme, Theme, ThemeRoot};
    pub use crate::core::transition::{
        FamilyTransitions, GROW_FROM_ANCHOR, MotionMode, MotionSettings, PresenceOptions,
        PresenceState, Transition, TransitionKind, TransitionPhase, TransitionSide,
        provide_motion_settings, resolve_transition, use_presence,
    };
    pub use crate::core::{
        ActionResult, AsyncAction, ButtonVariant, ControlState, Locale, Metric, ScopedSlot, Slot,
        UiIcons, UiLocale, UiPreferences, UiStrings, du, root_class, root_style, sleep_ms, tu,
        ui_icon, ui_text, use_locale, use_pending_indicator, use_ui_preferences,
    };
    pub use operator_ui_tokens::{dim, icons, motion};
}
