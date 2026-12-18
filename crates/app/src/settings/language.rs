//! The language picker in Settings > General.
//!
//! SLOT FOR THE LANGUAGES PASS: add each translated language to `LANGUAGES`
//! (its code and its own name, as its speakers write it) and look the words
//! up through `current`. The picker lists whatever is here; the choice is
//! saved as `general.language` ("system" follows the computer).

/// A language the app can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    /// BCP 47 code: "en", "zh-Hans", "ta".
    pub code: &'static str,
    /// The language's own name for itself: "English", "简体中文", "தமிழ்".
    pub name: &'static str,
}

pub const LANGUAGES: &[Language] = &[Language { code: "en", name: "English" }];

/// The saved choice that follows the computer's language.
pub const SYSTEM: &str = "system";

/// The language to show: the chosen one, or for "system" the computer's own
/// language when the app has it, else English.
pub fn current(choice: &str) -> &'static Language {
    let wanted = if choice == SYSTEM { system_code() } else { choice.to_string() };
    LANGUAGES
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(&wanted))
        .or_else(|| LANGUAGES.iter().find(|l| wanted.split('-').next().is_some_and(|base| l.code.eq_ignore_ascii_case(base))))
        .unwrap_or(&LANGUAGES[0])
}

/// The label of the picker's current choice.
pub fn label(choice: &str) -> String {
    if choice == SYSTEM {
        format!("Same as the computer ({})", current(choice).name)
    } else {
        current(choice).name.to_string()
    }
}

/// The computer's language, read from the environment's usual places.
fn system_code() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .map(|v| v.split(['.', '_']).next().unwrap_or("en").to_string())
        .unwrap_or_else(|| "en".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_english() {
        assert_eq!(current("xx").code, "en");
        assert_eq!(current("en").name, "English");
        assert!(label(SYSTEM).contains("English"));
    }
}
