//! The theme root: palette, locale, text scale, motion mode and the application's string and icon
//! lookups, kept in the egui context so every component reads the same values.

use std::sync::Arc;

use egui::{Context, Id, RichText};

use super::action::Outcome;
use super::icon::{Icon, icons};
use super::motion::MotionMode;
use super::palette::{DARK, LIGHT, Palette};
use super::strings::Locale;
use super::typography::TextStyle;
use super::units::tu;

/// The application's text for a string key, or `None` to keep the built-in text.
pub type StringLookup = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;
/// The application's icon for a semantic icon key, or `None` to keep the default.
pub type IconLookup = Arc<dyn Fn(&str) -> Option<Icon> + Send + Sync>;

/// What [`apply`](crate::apply) installs and every component reads.
#[derive(Clone)]
pub struct Theme {
    pub palette: Palette,
    pub locale: Locale,
    /// The Type Unit scale, `1.0` for 100%.
    pub text_scale: f32,
    pub motion: MotionMode,
    pub strings: Option<StringLookup>,
    pub icons: Option<IconLookup>,
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(DARK)
    }
}

impl Theme {
    pub fn new(palette: Palette) -> Self {
        Self {
            palette,
            locale: Locale::En,
            text_scale: 1.0,
            motion: MotionMode::Full,
            strings: None,
            icons: None,
        }
    }

    /// The Operator theme in dark or light mode.
    pub fn operator(dark: bool) -> Self {
        Self::new(if dark { DARK } else { LIGHT })
    }

    fn id() -> Id {
        Id::unique("operator-ui-egui theme")
    }

    /// The theme installed in `ctx`, or the dark default before [`apply`](crate::apply).
    pub fn get(ctx: &Context) -> Arc<Theme> {
        ctx.data(|data| data.get_temp::<Arc<Theme>>(Self::id()))
            .unwrap_or_default()
    }

    pub(crate) fn store(self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Self::id(), Arc::new(self)));
    }

    /// Type Units to points at this theme's text scale.
    pub fn tu(&self, units: f32) -> f32 {
        tu(units, self.text_scale)
    }

    /// A component string: the prop, else the application's lookup, else the locale's text,
    /// else the English text.
    pub fn text(&self, prop: Option<&str>, key: &str) -> String {
        if let Some(prop) = prop {
            return prop.to_owned();
        }
        self.strings
            .as_ref()
            .and_then(|lookup| lookup(key))
            .or_else(|| self.locale.text(key).map(str::to_owned))
            .or_else(|| Locale::En.text(key).map(str::to_owned))
            // A key with no text shows itself, so the gap is visible instead of an empty label.
            .unwrap_or_else(|| key.to_owned())
    }

    /// A component icon: the prop, else the application's lookup, else `default`.
    pub fn icon(&self, prop: Option<Icon>, key: &str, default: Icon) -> Icon {
        prop.or_else(|| self.icons.as_ref().and_then(|lookup| lookup(key)))
            .unwrap_or(default)
    }

    /// The icon of `outcome` for the component whose keys start with `prefix`: the prop, then
    /// the icon lookup, then a check or a cross.
    pub fn result_icon(&self, prefix: &str, outcome: Outcome, prop: Option<Icon>) -> Icon {
        let (key, default) = match outcome {
            Outcome::Success => ("success", &icons::CHECK),
            Outcome::Error => ("error", &icons::CLOSE),
        };
        self.icon(prop, &format!("{prefix}.{key}"), Icon::system(default))
    }

    /// Text in `style` and `color` at this theme's text scale.
    pub fn rich(
        &self,
        content: impl Into<String>,
        style: TextStyle,
        color: egui::Color32,
    ) -> RichText {
        style.rich(content, color, self.text_scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_resolves_prop_then_lookup_then_locale_then_english() {
        let mut theme = Theme {
            locale: Locale::Uk,
            ..Theme::default()
        };
        assert_eq!(theme.text(None, "dialog.close"), "Закрити");
        assert_eq!(theme.text(Some("Shut"), "dialog.close"), "Shut");
        theme.strings = Some(Arc::new(|key| {
            (key == "dialog.close").then(|| "X".to_owned())
        }));
        assert_eq!(theme.text(None, "dialog.close"), "X");
        assert_eq!(theme.text(None, "dialog.cancel"), "Скасувати");
    }

    #[test]
    fn an_icon_resolves_prop_then_lookup_then_default() {
        let close = Icon::system(&icons::CLOSE);
        let mut theme = Theme::default();
        assert_eq!(theme.icon(None, "dialog.close", close), close);
        theme.icons = Some(Arc::new(|_| Some(Icon::system(&icons::REMOVE))));
        assert_eq!(theme.icon(None, "dialog.close", close).name(), "remove");
        assert_eq!(theme.icon(Some(close), "dialog.close", close), close);
    }

    #[test]
    fn a_result_icon_is_a_check_or_a_cross_unless_replaced() {
        let theme = Theme::default();
        assert_eq!(
            theme.result_icon("x", Outcome::Success, None).name(),
            "check"
        );
        assert_eq!(theme.result_icon("x", Outcome::Error, None).name(), "close");
        let own = Icon::system(&icons::INFO);
        assert_eq!(theme.result_icon("x", Outcome::Error, Some(own)), own);
    }

    #[test]
    fn the_theme_lives_in_the_context() {
        let ctx = Context::default();
        assert!(Theme::get(&ctx).palette.dark);
        Theme::operator(false).store(&ctx);
        assert!(!Theme::get(&ctx).palette.dark);
    }

    #[test]
    fn a_key_without_text_shows_itself() {
        assert_eq!(Theme::default().text(None, "nowhere.key"), "nowhere.key");
    }

    #[test]
    fn type_units_follow_the_text_scale() {
        let theme = Theme {
            text_scale: 1.5,
            ..Theme::default()
        };
        assert_eq!(theme.tu(10.0), tu(10.0, 1.5));
        assert!(theme.tu(10.0) > Theme::default().tu(10.0));
    }
}
