//! Components, one module per specification in `docs/components/`, each behind its own feature.
//! Every module declares `SYNCED_TO`, the change of its history it implements.

#[cfg(feature = "tooltip")]
pub mod tooltip;

#[cfg(feature = "action-button")]
pub mod action_button;

#[cfg(feature = "icon-button")]
pub mod icon_button;

#[cfg(feature = "button-group")]
pub mod button_group;

#[cfg(feature = "checkbox")]
pub mod checkbox;

#[cfg(feature = "switch")]
pub mod switch;

#[cfg(feature = "segmented-control")]
pub mod segmented_control;

#[cfg(feature = "toast")]
pub mod toast;

#[cfg(feature = "dialog")]
pub mod dialog;

#[cfg(feature = "field")]
pub mod field;

#[cfg(feature = "text-field")]
pub mod text_field;

#[cfg(feature = "value-fields")]
pub mod value_fields;

#[cfg(feature = "slider")]
pub mod slider;

#[cfg(feature = "kbd")]
pub mod kbd;

#[cfg(feature = "popover")]
pub mod popover;

#[cfg(feature = "menu")]
pub mod menu;

#[cfg(feature = "theme-toggle")]
pub mod theme_toggle;
