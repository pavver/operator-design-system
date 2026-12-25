//! What ActionButton and IconButton share: the variants of `docs/components/action-button.md`,
//! their props, the request cycle and the body (fill, ripple, result background, border).

mod content;
mod drive;
mod paint;

pub use content::{accessible_name, hover_cursor, result_icon};
pub use drive::{Driven, drive, flash_icon};
pub use paint::{Body, paint_body, paint_button_border};

use egui::Color32;

use super::action::Action;
use super::palette::{Palette, mix, tint};
use super::state::ControlState;

/// The color scheme of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    #[default]
    Standard,
    Primary,
    Ghost,
    Danger,
    DangerSolid,
    Success,
    Warning,
}

/// The colors a variant gives a button at rest, under the pointer and pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariantColors {
    pub rest: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    /// Content color; `None` keeps the component's own (`text_primary` or `icon`).
    pub content: Option<Color32>,
    pub outline: Color32,
    pub outline_active: Color32,
}

impl ButtonVariant {
    /// Primary and DangerSolid: a solid fill, solid results, the loader in the content color.
    pub const fn is_solid(self) -> bool {
        matches!(self, Self::Primary | Self::DangerSolid)
    }

    pub fn colors(self, palette: &Palette) -> VariantColors {
        let solid = |fill: Color32| VariantColors {
            rest: fill,
            hover: mix(fill, palette.text_primary, 0.12),
            pressed: mix(fill, palette.text_primary, 0.24),
            content: Some(palette.on_solid),
            outline: fill,
            outline_active: fill,
        };
        let toned = |tone: Color32| VariantColors {
            rest: tint(tone, 0.15),
            hover: tint(tone, 0.22),
            pressed: tint(tone, 0.30),
            content: Some(tone),
            outline: palette.border,
            outline_active: palette.border_strong,
        };
        match self {
            Self::Standard => VariantColors {
                rest: palette.surface,
                hover: palette.hover,
                pressed: palette.pressed,
                content: None,
                outline: palette.border,
                outline_active: palette.border_strong,
            },
            Self::Primary => solid(palette.solid_primary),
            Self::DangerSolid => solid(palette.solid_danger),
            Self::Ghost => VariantColors {
                rest: Color32::TRANSPARENT,
                hover: palette.hover,
                pressed: palette.pressed,
                content: None,
                outline: Color32::TRANSPARENT,
                outline_active: Color32::TRANSPARENT,
            },
            Self::Danger => toned(palette.error),
            Self::Success => toned(palette.success),
            Self::Warning => toned(palette.warning),
        }
    }

    /// Danger buttons ignore clicks during their result phase.
    pub const fn locks_on_result(self) -> bool {
        matches!(self, Self::Danger | Self::DangerSolid)
    }
}

/// What ActionButton and IconButton both take.
#[derive(Default)]
pub struct ButtonCommon<'a> {
    pub variant: ButtonVariant,
    pub state: Option<ControlState>,
    pub enabled: bool,
    /// Forces `Pending` from outside.
    pub loading: bool,
    pub selected: bool,
    pub keep_flash_icon_on_success: bool,
    /// Navigation target and whether it opens in a new tab: link mode.
    pub href: Option<(String, bool)>,
    pub action: Option<Action<'a, ()>>,
}

impl ButtonCommon<'_> {
    pub fn new() -> Self {
        Self {
            enabled: true,
            ..Self::default()
        }
    }
}

/// The builder methods ActionButton and IconButton share.
pub trait ButtonProps<'a>: Sized {
    fn common(&mut self) -> &mut ButtonCommon<'a>;

    fn variant(mut self, variant: ButtonVariant) -> Self {
        self.common().variant = variant;
        self
    }

    /// An external state; it replaces the button's own async state.
    fn state(mut self, state: ControlState) -> Self {
        self.common().state = Some(state);
        self
    }

    fn enabled(mut self, enabled: bool) -> Self {
        self.common().enabled = enabled;
        self
    }

    fn selected(mut self, selected: bool) -> Self {
        self.common().selected = selected;
        self
    }

    /// Keeps the check icon for the whole result hold after a success.
    fn keep_flash_icon_on_success(mut self, keep: bool) -> Self {
        self.common().keep_flash_icon_on_success = keep;
        self
    }

    /// Link mode: a press opens `url` through the platform URL handler.
    fn href(mut self, url: impl Into<String>, new_tab: bool) -> Self {
        self.common().href = Some((url.into(), new_tab));
        self
    }

    /// The async action. It receives a [`Completer`](super::action::Completer) to finish from
    /// any thread; the button is `Pending` until then.
    fn on_click(mut self, action: impl FnOnce((), super::action::Completer) + 'a) -> Self {
        self.common().action = Some(Box::new(action));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DARK;

    #[test]
    fn variants_follow_the_spec_table() {
        let p = DARK;
        assert_eq!(ButtonVariant::Standard.colors(&p).rest, p.surface);
        assert_eq!(
            ButtonVariant::Ghost.colors(&p).outline,
            Color32::TRANSPARENT
        );
        assert_eq!(
            ButtonVariant::Danger.colors(&p).pressed,
            tint(p.error, 0.30)
        );
        assert_eq!(ButtonVariant::Primary.colors(&p).content, Some(p.on_solid));
        assert_eq!(
            ButtonVariant::DangerSolid.colors(&p).hover,
            mix(p.solid_danger, p.text_primary, 0.12)
        );
        assert!(
            ButtonVariant::DangerSolid.locks_on_result()
                && !ButtonVariant::Success.locks_on_result()
        );
    }
}
