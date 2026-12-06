//! Built-in languages of component strings and the saved user preferences.
//!
//! Every component string has an English default; [`Locale`] adds the built-in translations.
//! [`ThemeRoot`](crate::core::ThemeRoot) takes the active locale, and [`use_ui_preferences`]
//! keeps the theme, the mode and the locale across page loads.

use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::{JsCast, closure::Closure};

use super::Theme;

/// A language with built-in component strings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Locale {
    #[default]
    En,
    Uk,
}

impl Locale {
    pub const ALL: &'static [Locale] = &[Self::En, Self::Uk];

    /// BCP 47 language code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Uk => "uk",
        }
    }

    /// Matches a code such as `"uk"` or `"uk-UA"`, ignoring case.
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code.trim().split(['-', '_']).next()?;
        Self::ALL
            .iter()
            .copied()
            .find(|l| l.code().eq_ignore_ascii_case(primary))
    }

    /// The built-in text for `key`, or `None` to keep the English default.
    pub fn text(self, key: &str) -> Option<&'static str> {
        match self {
            Self::En => None,
            Self::Uk => super::strings_uk::ukrainian(key),
        }
    }

    /// The first of the browser's preferred languages that has built-in strings, else English.
    pub fn from_system() -> Self {
        let Some(nav) = web_sys::window().map(|w| w.navigator()) else {
            return Self::En;
        };
        nav.languages()
            .iter()
            .filter_map(|v| v.as_string())
            .chain(nav.language())
            .find_map(|code| Self::from_code(&code))
            .unwrap_or_default()
    }
}

/// The active locale, provided by [`ThemeRoot`](crate::core::ThemeRoot).
#[derive(Clone, Copy)]
pub struct UiLocale(pub Signal<Locale>);

/// The current locale of the nearest theme root, or English outside one.
pub fn use_locale() -> Signal<Locale> {
    use_context::<UiLocale>().map_or_else(|| Signal::stored(Locale::En), |l| l.0)
}

/// Theme, mode and locale that survive a page reload.
#[derive(Clone, Copy)]
pub struct UiPreferences {
    pub theme: RwSignal<Theme>,
    pub dark: RwSignal<bool>,
    pub locale: RwSignal<Locale>,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn load(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn save(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

const DARK_QUERY: &str = "(prefers-color-scheme: dark)";

/// Signals for the theme root, read from `localStorage` under `<prefix>.theme`, `<prefix>.mode`
/// and `<prefix>.locale` and written back whenever they change.
///
/// With nothing saved yet, the mode follows the operating system (and keeps following it until
/// the user picks one) and the locale is the first preferred browser language with built-in
/// strings. Storage may be unavailable (private browsing); the values then last for the session.
pub fn use_ui_preferences(prefix: &'static str) -> UiPreferences {
    let theme_key = format!("{prefix}.theme");
    let mode_key = format!("{prefix}.mode");
    let locale_key = format!("{prefix}.locale");

    let theme = load(&theme_key)
        .and_then(|id| Theme::ALL.iter().copied().find(|t| t.id() == id))
        .unwrap_or(Theme::ALL[0]);
    let locale = load(&locale_key)
        .and_then(|c| Locale::from_code(&c))
        .unwrap_or_else(Locale::from_system);
    let saved_mode = load(&mode_key).map(|m| m == "dark");
    let media = web_sys::window().and_then(|w| w.match_media(DARK_QUERY).ok().flatten());
    let system_dark = media.as_ref().is_none_or(web_sys::MediaQueryList::matches);

    let prefs = UiPreferences {
        theme: RwSignal::new(theme),
        dark: RwSignal::new(saved_mode.unwrap_or(system_dark)),
        locale: RwSignal::new(locale),
    };

    // Until the user picks a mode, it follows the system; the value last set by the system is
    // remembered so the save effect can tell a user choice from a system change.
    let follows_system = StoredValue::new(saved_mode.is_none());
    let system_value = StoredValue::new(system_dark);
    if let (Some(media), true) = (media, saved_mode.is_none()) {
        let dark = prefs.dark;
        let on_change = Closure::<dyn FnMut(web_sys::MediaQueryListEvent)>::new(
            move |ev: web_sys::MediaQueryListEvent| {
                if follows_system.get_value() {
                    system_value.set_value(ev.matches());
                    dark.set(ev.matches());
                }
            },
        );
        let _ =
            media.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
        let keep = SendWrapper::new((media, on_change));
        on_cleanup(move || {
            let (media, on_change) = keep.take();
            let _ = media
                .remove_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
        });
    }

    Effect::new(move |prev: Option<()>| {
        let id = prefs.theme.get().id();
        if prev.is_some() {
            save(&theme_key, id);
        }
    });
    Effect::new(move |prev: Option<()>| {
        let dark = prefs.dark.get();
        if prev.is_none() || (follows_system.get_value() && dark == system_value.get_value()) {
            return;
        }
        follows_system.set_value(false);
        save(&mode_key, if dark { "dark" } else { "light" });
    });
    Effect::new(move |prev: Option<()>| {
        let code = prefs.locale.get().code();
        if prev.is_some() {
            save(&locale_key, code);
        }
    });
    prefs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_code_matches_region_and_case() {
        assert_eq!(Locale::from_code("uk-UA"), Some(Locale::Uk));
        assert_eq!(Locale::from_code("EN_us"), Some(Locale::En));
        assert_eq!(Locale::from_code("de"), None);
    }

    /// Every key a component passes to `ui_text` has a Ukrainian translation.
    #[test]
    fn test_every_ui_text_key_has_ukrainian() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut files,
        );
        let mut missing = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            for (at, _) in text.match_indices("ui_text(") {
                // The key is the first string literal after the prop argument.
                let call = &text[at..text.len().min(at + 400)];
                let Some(start) = call.find('"') else {
                    continue;
                };
                let rest = &call[start + 1..];
                let key = &rest[..rest.find('"').unwrap()];
                if key.contains('.') && !key.contains(' ') && Locale::Uk.text(key).is_none() {
                    missing.push(format!("{key} ({})", file.display()));
                }
            }
        }
        assert!(
            missing.is_empty(),
            "keys without Ukrainian text:\n{}",
            missing.join("\n")
        );
    }
}
