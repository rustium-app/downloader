//! Checks on the catalogs: every id the code asks for is in English, every catalog reads
//! cleanly, translations only use the values English gives them, and the English words follow
//! the house rules.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{english_has, CATALOGS};

/// Every message id the app's source asks for with `t!`.
fn ids_in_code() -> BTreeSet<String> {
    fn walk(dir: &Path, found: &mut BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for (at, _) in text.match_indices("t!(\"") {
                    // format!(" and the like end the same way.
                    if text[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let rest = &text[at + 4..];
                    if let Some(end) = rest.find('"') {
                        found.insert(rest[..end].to_string());
                    }
                }
            }
        }
    }
    let mut found = BTreeSet::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut found);
    // The doc example in i18n.rs.
    found.remove("dash-title");
    found.remove("list-count");
    found
}

/// Each message in a catalog with the `$values` it uses: message id to value names.
fn messages(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let starts_message = line.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && line.contains('=');
        if starts_message {
            let id = line.split('=').next().unwrap().trim().to_string();
            out.entry(id.clone()).or_default();
            current = Some(id);
        } else if line.starts_with('#') || line.trim().is_empty() {
            if line.trim().is_empty() {
                continue;
            }
            current = None;
            continue;
        }
        if let Some(id) = &current {
            let mut rest = line;
            while let Some(at) = rest.find('$') {
                let name: String = rest[at + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
                if !name.is_empty() {
                    out.get_mut(id).unwrap().insert(name.clone());
                }
                rest = &rest[at + 1 + name.len()..];
            }
        }
    }
    out
}

#[test]
fn every_id_in_the_code_is_in_english() {
    let missing: Vec<String> = ids_in_code().into_iter().filter(|id| !english_has(id)).collect();
    assert!(missing.is_empty(), "missing from locales/en/main.ftl: {missing:?}");
}

#[test]
fn every_catalog_reads_cleanly() {
    for (code, text) in CATALOGS {
        if let Err((_, errors)) = fluent_bundle::FluentResource::try_new(text.to_string()) {
            panic!("{code}/main.ftl: {errors:?}");
        }
    }
}

#[test]
fn translations_use_only_the_values_english_gives() {
    let english = messages(CATALOGS[0].1);
    for (code, text) in &CATALOGS[1..] {
        for (id, names) in messages(text) {
            let Some(known) = english.get(&id) else { continue };
            let extra: Vec<&String> = names.difference(known).collect();
            assert!(extra.is_empty(), "{code}: {id} uses {extra:?}, which English does not give");
        }
    }
}

#[test]
fn english_follows_the_house_rules() {
    let english = CATALOGS[0].1;
    for (n, line) in english.lines().enumerate() {
        assert!(!line.contains('\u{2014}') && !line.contains('\u{2013}'), "line {}: no em or en dashes", n + 1);
        if !line.starts_with('#') {
            let words: Vec<&str> = line.split(|c: char| !c.is_alphanumeric()).collect();
            assert!(!words.contains(&"AI"), "line {}: never mention AI", n + 1);
        }
    }
}

#[test]
fn every_catalog_has_a_name_in_the_picker() {
    for (code, _) in CATALOGS {
        assert!(
            crate::settings::language::LANGUAGES.iter().any(|l| l.code == *code),
            "{code} has a catalog but no name in settings/language.rs"
        );
    }
}

#[test]
fn counts_pick_each_languages_plural_form() {
    // Russian has one, few and many; English only one and other.
    let ftl = "files = { $count ->\n    [one] { $count } one\n    [few] { $count } few\n   *[many] { $count } many\n}\n";
    let mut bundle = fluent_bundle::FluentBundle::new(vec!["ru".parse().unwrap()]);
    bundle.set_use_isolating(false);
    bundle.add_resource(fluent_bundle::FluentResource::try_new(ftl.to_string()).unwrap()).unwrap();
    let say = |n: u64| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("count", n);
        let mut errors = Vec::new();
        bundle.format_pattern(bundle.get_message("files").unwrap().value().unwrap(), Some(&args), &mut errors).into_owned()
    };
    assert_eq!(say(1), "1 one");
    assert_eq!(say(3), "3 few");
    assert_eq!(say(5), "5 many");
    assert_eq!(say(21), "21 one");
}
