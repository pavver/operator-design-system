//! The color palette of `docs/foundations/color.md` with egui colors.
//!
//! Values come from `operator-ui-tokens`; nothing here defines a color of its own.

use egui::Color32;
use operator_ui_tokens as tokens;

const fn color(value: tokens::Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied_const(value.r, value.g, value.b, value.a)
}

macro_rules! palette {
    ($($name:ident),* $(,)?) => {
        /// One palette of a theme and mode, with egui colors.
        ///
        /// The fields are public, so an application can derive its own palette from one of the
        /// built-in ones; every component reads its colors from here.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette {
            /// Whether this is a dark palette; the ripple strength and egui's own visuals follow it.
            pub dark: bool,
            $(pub $name: Color32,)*
        }

        impl Palette {
            /// The palette of a token theme in one mode.
            pub const fn of(theme: tokens::Theme, dark: bool) -> Self {
                let source = theme.palette(dark);
                Self { dark, $($name: color(source.$name),)* }
            }
        }

        #[cfg(test)]
        const KEYS: usize = [$(stringify!($name)),*].len();
    };
}

palette!(
    background,
    surface,
    surface_alt,
    border,
    border_strong,
    divider,
    text_primary,
    text_secondary,
    text_disabled,
    icon,
    icon_secondary,
    icon_disabled,
    accent,
    accent_muted,
    on_accent,
    on_media,
    overlay_scrim,
    success,
    warning,
    error,
    info,
    solid_primary,
    solid_danger,
    on_solid,
    success_fill,
    error_fill,
    on_result,
    pending,
    hover,
    pressed,
    selection,
    ripple,
    disabled_surface,
    disabled_border,
    shadow,
    status_online,
    status_offline,
    status_alarm,
    status_error,
    status_activity,
    status_live,
    status_border,
    status_fallback,
    switch_checked_track,
    switch_unchecked_track,
    switch_checked_thumb,
    switch_unchecked_thumb,
    toggle_day_sky,
    toggle_night_sky,
    toggle_sun,
    toggle_moon,
    toggle_crater,
    toggle_cloud,
    toggle_cloud_back,
    toggle_star,
    term_background,
    term_foreground,
    term_black,
    term_red,
    term_green,
    term_yellow,
    term_blue,
    term_magenta,
    term_cyan,
    term_white,
    term_bright_black,
    term_bright_red,
    term_bright_green,
    term_bright_yellow,
    term_bright_blue,
    term_bright_magenta,
    term_bright_cyan,
    term_bright_white,
    syntax_keyword,
    syntax_string,
    syntax_number,
    syntax_comment,
    syntax_type,
    syntax_function,
    syntax_constant,
    syntax_property,
    syntax_meta,
    syntax_punctuation,
);

/// The dark palette of the Operator theme.
pub const DARK: Palette = Palette::of(tokens::Theme::Operator, true);
/// The light palette of the Operator theme.
pub const LIGHT: Palette = Palette::of(tokens::Theme::Operator, false);

impl Default for Palette {
    fn default() -> Self {
        DARK
    }
}

/// A color at a share of its opacity, composited over whatever lies below: the tinted backgrounds.
pub fn tint(color: Color32, alpha: f32) -> Color32 {
    color.gamma_multiply(alpha.clamp(0.0, 1.0))
}

/// `mix(<from> (1 - amount), <to>)` in sRGB, as CSS `color-mix` does: `amount` 0 gives `from`.
pub fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    from.lerp_to_gamma(to, amount.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_has_every_token_color() {
        // A new color in tokens.toml grows the token palette; this fails until it is listed here.
        assert_eq!(
            core::mem::size_of::<tokens::Palette>(),
            KEYS * core::mem::size_of::<tokens::Rgba>()
        );
    }

    #[test]
    fn colors_match_the_tokens() {
        let source = tokens::palettes::OPERATOR_DARK.accent;
        assert_eq!(DARK.accent, Color32::from_rgb(source.r, source.g, source.b));
        const { assert!(DARK.dark && !LIGHT.dark) };
    }
}
