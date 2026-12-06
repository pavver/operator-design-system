//! Site translations and the language context shared with examples.

mod example_notes;
mod example_titles;

use leptos::prelude::*;
use operator_ui::prelude::*;

/// The site language is the library's locale, so components follow it with no extra lookup.
pub use operator_ui::prelude::Locale as Lang;

fn language_option(lang: Lang) -> LanguageOption {
    Language::from_code(lang.code()).map_or_else(
        || LanguageOption::new(lang.code(), lang.code(), lang.code()),
        LanguageOption::from,
    )
}

/// Returns the site's supported languages mapped to Operator UI LanguageOptions.
pub fn supported_languages() -> Vec<LanguageOption> {
    Lang::ALL.iter().map(|&l| language_option(l)).collect()
}

pub fn lang() -> Lang {
    use_context::<RwSignal<Lang>>().map_or(Lang::En, |language| language.get())
}

/// Reactive captions for examples: `l("Search cameras", "Пошук камер")`.
pub fn l(en: &'static str, uk: &'static str) -> Signal<String> {
    Signal::derive(move || match lang() {
        Lang::En => en.to_string(),
        Lang::Uk => uk.to_string(),
    })
}

pub fn t(key: &'static str) -> Signal<String> {
    Signal::derive(move || tr(lang(), key).to_string())
}

/// English strings double as stable lookup keys.
pub fn tr(language: Lang, key: &'static str) -> &'static str {
    if language == Lang::En {
        return key;
    }
    match key {
        "Getting started" => "Початок роботи",
        "Foundations" => "Основи",
        "Actions" => "Дії",
        "Selection" => "Вибір",
        "Text input" => "Введення тексту",
        "Feedback" => "Зворотний зв’язок",
        "Overlays" => "Накладні елементи",
        "Navigation" => "Навігація",
        "Data display" => "Відображення даних",
        "Layout" => "Компонування",
        "Media extension" => "Розширення медіа",
        "Media" => "Медіа",
        "Project extensions" => "Розширення для проєктів",
        "draft" => "чернетка",
        "changes" => "зміни",
        "approved" => "затверджено",
        "has unreviewed changes" => "є неперевірені зміни",
        "Documentation" => "Документація",
        "Sections" => "Розділи",
        "Docs" => "Документація",
        "Components" => "Компоненти",
        "Open navigation" => "Відкрити навігацію",
        "Language" => "Мова",
        "Dark mode" => "Темний режим",
        "Releases" => "Випуски",
        "Examples" => "Приклади",
        "On this page" => "На цій сторінці",
        "Previous" => "Попередня",
        "Next" => "Наступна",
        "View Markdown source" => "Переглянути джерело Markdown",
        "The same file is the specification for AI agents." => {
            "Цей самий файл є специфікацією для ШІ-агентів."
        }
        "This page has not been translated yet" => "Цю сторінку ще не перекладено",
        "A design system for operator consoles: dense, rectangular, monospaced. Every control shows the life of an asynchronous request — pending, success, error — with one visual language on every platform." => {
            "Дизайн-система для операторських консолей: щільна, прямокутна, моноширинна. Кожен елемент показує перебіг асинхронного запиту — очікування, успіх, помилку — єдиною візуальною мовою на всіх платформах."
        }
        "Get started" => "Почати роботу",
        "Read the principles" => "Прочитати принципи",
        "reviewed components" => "перевірених компонентів",
        "drafts" => "чернеток",
        "tokens for web, Rust and Kotlin" => "токени для вебу, Rust і Kotlin",
        "Night mode" => "Нічний режим",
        "Commits after the camera confirms" => "Зберігається після підтвердження камери",
        "Restart stream" => "Перезапустити потік",
        "Delete" => "Видалити",
        "Async states" => "Асинхронні стани",
        "Pending, success and error are part of every control, not an afterthought." => {
            "Очікування, успіх і помилка закладені в кожен елемент керування від початку."
        }
        "Design Units" => "Одиниці дизайну",
        "Geometry in DU, text in TU. One grid for web, desktop and Android." => {
            "Геометрія в DU, текст у TU. Єдина сітка для вебу, настільних застосунків і Android."
        }
        "Generated tokens" => "Згенеровані токени",
        "One TOML file produces CSS variables, a Rust crate and Kotlin constants." => {
            "Один файл TOML породжує змінні CSS, крейт Rust і константи Kotlin."
        }
        "Specs for agents" => "Специфікації для агентів",
        "Every page here is a Markdown spec an AI agent can implement on a new platform." => {
            "Кожна сторінка — це специфікація Markdown, за якою ШІ-агент може створити реалізацію для нової платформи."
        }
        "Page not found" => "Сторінку не знайдено",
        "There is no page named" => "Немає сторінки з назвою",
        "Back to the start" => "На головну",
        "Change history" => "Історія змін",
        "Changes to review" => "Зміни для перевірки",
        "No changes awaiting review." => "Немає змін, що очікують перевірки.",
        "New component" => "Новий компонент",
        "Feature" => "Нова можливість",
        "Fix" => "Виправлення",
        "Breaking change" => "Несумісна зміна",
        "Refactor" => "Рефакторинг",
        "Change" => "Зміна",
        "What to check" => "Що перевірити",
        "Migration" => "Перехід на нову версію",
        "last change" => "остання зміна",
        "just now" => "щойно",
        "Simulated backend" => "Симулятор сервера",
        "Success" => "Успіх",
        "Error" => "Помилка",
        "Alternate" => "Почергово",
        _ => example_titles::ukrainian(key)
            .or_else(|| example_notes::ukrainian(key))
            .unwrap_or(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lang_code_and_from_code() {
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(Lang::Uk.code(), "uk");
        assert_eq!(Lang::from_code("en"), Some(Lang::En));
        assert_eq!(Lang::from_code("UK"), Some(Lang::Uk));
        assert_eq!(Lang::from_code("de"), None);
    }

    #[test]
    fn test_supported_languages() {
        let langs = supported_languages();
        assert_eq!(langs.len(), Lang::ALL.len());
        assert_eq!(langs[0].code, "en");
        assert_eq!(langs[1].code, "uk");
        assert!(langs[0].flag.is_some());
        assert!(langs[1].flag.is_some());
    }
}
