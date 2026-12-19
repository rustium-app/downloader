//! The app's words in every language it has, with Project Fluent.
//!
//! Each language is one catalog, `locales/<code>/main.ftl`, built into the binary (build.rs
//! lists whatever folders exist). Code asks for a message by its id with `t!`:
//!
//! ```ignore
//! t!("dash-title")
//! t!("list-count", count = 3)
//! ```
//!
//! A message missing from the chosen language comes from English; one missing from English
//! shows its id (a test checks that every id used in the code is in English). Counts go in as
//! numbers, so each language picks its own plural form (Russian has one, few and many).
//! Changing the language bumps `epoch`, so windows can redraw the words they keep.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

// `CATALOGS: &[(&str, &str)]`: each language's code and its main.ftl, English first.
include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

/// Looks a message up in the language shown now. With arguments, each is
/// `name = value`: a number (for counts and plurals) or text.
macro_rules! t {
    ($id:literal) => {
        $crate::i18n::text($id, None)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = fluent_bundle::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::i18n::text($id, Some(&args))
    }};
}

struct Catalog {
    code: &'static str,
    bundle: FluentBundle<FluentResource>,
}

fn catalogs() -> &'static [Catalog] {
    static ALL: OnceLock<Vec<Catalog>> = OnceLock::new();
    ALL.get_or_init(|| CATALOGS.iter().map(|(code, text)| load(code, text)).collect())
}

fn load(code: &'static str, text: &str) -> Catalog {
    // A catalog with a mistake still gives every message it could read.
    let resource = FluentResource::try_new(text.to_string()).unwrap_or_else(|(partial, errors)| {
        eprintln!("rustium-downloader: {code}/main.ftl has {} mistakes; the rest is used", errors.len());
        partial
    });
    let lang: LanguageIdentifier = code.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    // No invisible direction marks around values: none of these languages runs right to left.
    bundle.set_use_isolating(false);
    if let Err(errors) = bundle.add_resource(resource) {
        eprintln!("rustium-downloader: {code}/main.ftl repeats {} message ids", errors.len());
    }
    Catalog { code, bundle }
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static EPOCH: AtomicU64 = AtomicU64::new(0);

/// The codes of every language built in, English first.
pub fn codes() -> impl Iterator<Item = &'static str> {
    CATALOGS.iter().map(|(code, _)| *code)
}

/// Shows the app in `code` (one of `codes()`; anything else is English). Returns whether
/// the language changed.
pub fn set_language(code: &str) -> bool {
    let index = catalogs().iter().position(|c| c.code.eq_ignore_ascii_case(code)).unwrap_or(0);
    let changed = CURRENT.swap(index, Ordering::Relaxed) != index;
    if changed {
        EPOCH.fetch_add(1, Ordering::Relaxed);
    }
    changed
}

/// The code of the language shown now.
pub fn current() -> &'static str {
    catalogs()[CURRENT.load(Ordering::Relaxed)].code
}

/// Goes up each time the language changes.
pub fn epoch() -> u64 {
    EPOCH.load(Ordering::Relaxed)
}

/// The message `id` in the language shown now (English when that language lacks it).
pub fn text(id: &str, args: Option<&FluentArgs>) -> String {
    let all = catalogs();
    let chosen = &all[CURRENT.load(Ordering::Relaxed)];
    for catalog in [chosen, &all[0]] {
        if let Some(pattern) = catalog.bundle.get_message(id).and_then(|m| m.value()) {
            let mut errors = Vec::new();
            return catalog.bundle.format_pattern(pattern, args, &mut errors).into_owned();
        }
    }
    id.to_string()
}

/// Whether English has a message `id` (for the tests that check every id the code uses).
#[cfg(test)]
pub fn english_has(id: &str) -> bool {
    catalogs()[0].bundle.has_message(id)
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
