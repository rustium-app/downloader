//! The language picker in Settings > General, and which language the app shows.
//!
//! The picker lists every language in `LANGUAGES` that has a catalog built in
//! (locales/<code>/main.ftl, see `crate::i18n`), each in its own name. The choice is
//! saved as `general.language`; "system" follows the computer's language when the
//! app has it, else English.

/// A language the app can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    /// BCP 47 code, the catalog's folder name: "en", "zh-Hans", "ta".
    pub code: &'static str,
    /// The language's own name for itself: "English", "简体中文", "தமிழ்".
    pub name: &'static str,
}

const fn lang(code: &'static str, name: &'static str) -> Language {
    Language { code, name }
}

/// Every language planned, in the picker's order. Arabic, Persian and Urdu wait for
/// right-to-left text in GPUI (zed#31102), on the phone and the PC together.
pub const LANGUAGES: &[Language] = &[
    lang("en", "English"),
    lang("hi", "हिन्दी"),
    lang("id", "Bahasa Indonesia"),
    lang("pt-BR", "Português (Brasil)"),
    lang("tr", "Türkçe"),
    lang("vi", "Tiếng Việt"),
    lang("ru", "Русский"),
    lang("es", "Español"),
    lang("bn", "বাংলা"),
    lang("zh-Hans", "简体中文"),
    lang("ta", "தமிழ்"),
    lang("te", "తెలుగు"),
    lang("fr", "Français"),
    lang("de", "Deutsch"),
    lang("ja", "日本語"),
];

/// The saved choice that follows the computer's language.
pub const SYSTEM: &str = "system";

/// The languages the app has a catalog for, in the picker's order.
pub fn available() -> Vec<Language> {
    let built: Vec<&str> = crate::i18n::codes().collect();
    LANGUAGES.iter().copied().filter(|l| built.iter().any(|c| c.eq_ignore_ascii_case(l.code))).collect()
}

/// The language to show: the chosen one, or for "system" the computer's own
/// language when the app has it, else English.
pub fn current(choice: &str) -> Language {
    let have = available();
    let pick = |wanted: &str| best_match(wanted, &have);
    let found = if choice == SYSTEM { system_locales().iter().find_map(|l| pick(l)) } else { pick(choice) };
    found.unwrap_or(LANGUAGES[0])
}

/// Shows the app in the language `choice` stands for. Returns whether it changed.
pub fn apply(choice: &str) -> bool {
    crate::i18n::set_language(current(choice).code)
}

/// The app's language for a locale such as "pt-BR", "zh-CN", "ta-IN" or "en_US": the same
/// code, else Simplified Chinese for mainland and Singapore Chinese, else the same language.
fn best_match(wanted: &str, have: &[Language]) -> Option<Language> {
    let wanted = wanted.replace('_', "-");
    let wanted = wanted.split('.').next().unwrap_or("");
    let base = wanted.split('-').next().unwrap_or("").to_ascii_lowercase();
    if base.is_empty() {
        return None;
    }
    let lower = wanted.to_ascii_lowercase();
    let exact = have.iter().find(|l| l.code.eq_ignore_ascii_case(wanted));
    let chinese = (base == "zh" && !(lower.contains("hant") || lower.ends_with("-tw") || lower.ends_with("-hk") || lower.ends_with("-mo")))
        .then(|| have.iter().find(|l| l.code == "zh-Hans"))
        .flatten();
    let same_language = (base != "zh").then(|| have.iter().find(|l| l.code.split('-').next().is_some_and(|c| c.eq_ignore_ascii_case(&base)))).flatten();
    exact.or(chinese).or(same_language).copied()
}

/// The label of the picker's current choice.
pub fn label(choice: &str) -> String {
    if choice == SYSTEM {
        t!("settings-language-system", name = current(choice).name)
    } else {
        current(choice).name.to_string()
    }
}

/// The computer's languages, most preferred first ("ta-IN", "en-US").
fn system_locales() -> Vec<String> {
    let mut found: Vec<String> = sys_locale::get_locales().collect();
    // Test runs and Linux-like setups may say it in the environment instead.
    found.extend(["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).filter(|v| !v.is_empty()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> Vec<Language> {
        LANGUAGES.to_vec()
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(current("xx").code, "en");
        assert_eq!(current("en").name, "English");
    }

    #[test]
    fn computer_locales_find_their_language() {
        let all = every();
        let code = |w: &str| best_match(w, &all).map(|l| l.code);
        assert_eq!(code("pt-BR"), Some("pt-BR"));
        assert_eq!(code("pt-PT"), Some("pt-BR"));
        assert_eq!(code("zh-CN"), Some("zh-Hans"));
        assert_eq!(code("zh-Hans-SG"), Some("zh-Hans"));
        assert_eq!(code("zh-TW"), None, "Traditional Chinese is not Simplified");
        assert_eq!(code("ta-IN"), Some("ta"));
        assert_eq!(code("en_US.UTF-8"), Some("en"));
        assert_eq!(code("ja-JP"), Some("ja"));
        assert_eq!(code("ar-EG"), None);
    }

    #[test]
    fn fifteen_languages_each_in_its_own_name() {
        assert_eq!(LANGUAGES.len(), 15);
        assert_eq!(LANGUAGES[0].code, "en");
        for l in LANGUAGES {
            assert!(!l.name.is_empty());
        }
    }
}
