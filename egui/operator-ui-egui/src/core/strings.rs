//! Built-in component strings, see `docs/foundations/customization.md#4-strings`.
//!
//! Resolution order: the component prop, then the application's lookup, then the built-in text of
//! the active locale, then the English default.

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
            .find(|locale| locale.code().eq_ignore_ascii_case(primary))
    }

    /// The built-in text for `key`, or `None` for an unknown key.
    pub fn text(self, key: &str) -> Option<&'static str> {
        let table = match self {
            Self::En => ENGLISH,
            Self::Uk => UKRAINIAN,
        };
        table
            .iter()
            .find_map(|(k, text)| (*k == key).then_some(*text))
    }
}

/// English defaults of every key the ported components use.
pub const ENGLISH: &[(&str, &str)] = &[
    ("action-button.loading", "Loading"),
    ("action-button.success", "Success"),
    ("action-button.error", "Error"),
    ("action-button.text", ""),
    ("button-group.label", "Button group"),
    ("checkbox.loading", "Loading"),
    ("checkbox.label", "Checkbox"),
    ("dialog.confirm", "OK"),
    ("dialog.cancel", "Cancel"),
    ("dialog.close", "Close"),
    ("icon-button.loading", "Loading"),
    ("icon-button.success", "Success"),
    ("icon-button.error", "Error"),
    ("icon-button.label", "Action"),
    ("kbd.plus", "+"),
    ("menu.label", "Menu"),
    ("menu.more-actions", "More actions"),
    ("menu.context", "Context menu"),
    ("number-field.increase", "Increase"),
    ("number-field.decrease", "Decrease"),
    ("number-field.placeholder", ""),
    ("number-field.label", "Number"),
    ("parsed-field.placeholder", ""),
    ("parsed-field.label", "Value"),
    ("popover.label", ""),
    ("progress-indicator.loading", "Loading"),
    ("segmented-control.loading", "Loading"),
    ("segmented-control.label", "Options"),
    ("slider.loading", "Loading"),
    ("slider.success", "Success"),
    ("slider.error", "Error"),
    ("slider.label", "Value"),
    ("switch.loading", "Loading"),
    ("switch.label", "Switch"),
    ("text-field.placeholder", ""),
    ("text-field.label", "Text"),
    ("text-field.save", "SAVE"),
    ("text-field.show-password", "Show password"),
    ("text-field.hide-password", "Hide password"),
    ("theme-toggle.label", "Dark mode"),
    ("toast.notifications", "Notifications"),
    ("toast.failed", "{what} failed"),
    ("toast.failed-reason", "{what} failed: {reason}"),
    ("toast.dismiss", "Dismiss"),
    ("toast.info", "Info"),
    ("toast.success", "Success"),
    ("toast.warning", "Warning"),
    ("toast.error", "Error"),
    ("tooltip.text", ""),
];

/// Ukrainian texts, the same as the web library's.
pub const UKRAINIAN: &[(&str, &str)] = &[
    ("action-button.loading", "Завантаження"),
    ("action-button.success", "Успішно"),
    ("action-button.error", "Помилка"),
    ("action-button.text", ""),
    ("button-group.label", "Група кнопок"),
    ("checkbox.loading", "Завантаження"),
    ("checkbox.label", "Прапорець"),
    ("dialog.confirm", "Гаразд"),
    ("dialog.cancel", "Скасувати"),
    ("dialog.close", "Закрити"),
    ("icon-button.loading", "Завантаження"),
    ("icon-button.success", "Успішно"),
    ("icon-button.error", "Помилка"),
    ("icon-button.label", "Дія"),
    ("kbd.plus", "+"),
    ("menu.label", "Меню"),
    ("menu.more-actions", "Інші дії"),
    ("menu.context", "Контекстне меню"),
    ("number-field.increase", "Збільшити"),
    ("number-field.decrease", "Зменшити"),
    ("number-field.placeholder", ""),
    ("number-field.label", "Число"),
    ("parsed-field.placeholder", ""),
    ("parsed-field.label", "Значення"),
    ("popover.label", ""),
    ("progress-indicator.loading", "Завантаження"),
    ("segmented-control.loading", "Завантаження"),
    ("segmented-control.label", "Варіанти"),
    ("slider.loading", "Завантаження"),
    ("slider.success", "Успішно"),
    ("slider.error", "Помилка"),
    ("slider.label", "Значення"),
    ("switch.loading", "Завантаження"),
    ("switch.label", "Перемикач"),
    ("text-field.placeholder", ""),
    ("text-field.label", "Текст"),
    ("text-field.save", "ЗБЕРЕГТИ"),
    ("text-field.show-password", "Показати пароль"),
    ("text-field.hide-password", "Приховати пароль"),
    ("theme-toggle.label", "Темний режим"),
    ("toast.notifications", "Сповіщення"),
    ("toast.failed", "Не вдалося виконати: {what}"),
    (
        "toast.failed-reason",
        "Не вдалося виконати: {what}. Причина: {reason}",
    ),
    ("toast.dismiss", "Закрити"),
    ("toast.info", "Інформація"),
    ("toast.success", "Успішно"),
    ("toast.warning", "Попередження"),
    ("toast.error", "Помилка"),
    ("tooltip.text", ""),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_a_text_in_every_built_in_locale() {
        for (key, _) in ENGLISH {
            for locale in Locale::ALL {
                assert!(
                    locale.text(key).is_some(),
                    "{key} has no {} text",
                    locale.code()
                );
            }
        }
        assert_eq!(
            ENGLISH.len(),
            UKRAINIAN.len(),
            "no Ukrainian key without an English one"
        );
    }

    #[test]
    fn a_locale_matches_its_code() {
        assert_eq!(Locale::from_code("uk-UA"), Some(Locale::Uk));
        assert_eq!(Locale::from_code("fr"), None);
    }
}
