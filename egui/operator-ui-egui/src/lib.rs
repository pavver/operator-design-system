//! Operator UI for egui: the design system of `docs/` with the values of `operator-ui-tokens`.
//!
//! Call [`install_fonts`] once and [`apply`] with a [`Theme`] whenever the theme changes; every
//! component then reads the theme from the egui context. Each component sits behind its own cargo
//! feature and records the change of its history it implements in `SYNCED_TO`.

pub mod components;
pub mod core;

pub use core::action::{Action, ActionResult, Completer, JobToken, Outcome};
pub use core::icon::{Icon, IconError, icons};
pub use core::motion::MotionMode;
pub use core::palette::{DARK, LIGHT, Palette};
pub use core::state::{ControlState, Look};
pub use core::strings::Locale;
pub use core::style::apply;
pub use core::theme::Theme;
pub use core::typography::install_fonts;
pub use core::units::{Metric, du};
