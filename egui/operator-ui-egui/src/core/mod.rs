//! Shared primitives every component is built from (`docs/porting.md`, section 2).

/// The change of `docs/changes/primitives/` the primitives are brought up to.
pub const SYNCED_TO: &str = "2026-12-06-2100-status-palette";

pub mod action;
pub mod border;
#[cfg(any(feature = "action-button", feature = "icon-button"))]
pub mod button;
pub mod elevation;
pub mod group;
pub mod icon;
pub mod keys;
pub mod motion;
pub mod palette;
pub mod press;
pub mod spinner;
pub mod state;
pub mod strings;
pub mod style;
pub mod surface;
#[cfg(test)]
pub(crate) mod test_log;
pub mod text;
pub mod theme;
#[cfg(any(feature = "checkbox", feature = "switch"))]
pub mod toggle;
pub mod typography;
pub mod units;
