//! Translations (BUILD_PLAN §9 "i18n"): Colorazo's own strings in `assets/i18n/{en,es,de}.json`, on top
//! of the shared strings of `azo_ui::i18n` (the texts of the shared widgets). English is the default and
//! the fallback for a missing key; a key missing everywhere is shown as is.

/// Colorazo's string files.
pub const STRINGS: azo_ui::i18n::Strings = azo_ui::i18n::Strings {
    en: include_str!("../../../assets/i18n/en.json"),
    es: include_str!("../../../assets/i18n/es.json"),
    de: include_str!("../../../assets/i18n/de.json"),
};

/// Selects the language (`en`, `es`, `de`). Call once at start; later calls are ignored.
pub fn init(code: &str) {
    azo_ui::i18n::init(code, STRINGS);
}

/// The text for `key` in the current language. Before [`init`] (tests): English.
pub fn tr(key: &str) -> &str {
    azo_ui::i18n::init("en", STRINGS);
    azo_ui::i18n::tr(key)
}

/// `tr(key)` with `{0}`, `{1}`, … replaced by `args`.
pub fn trf(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    azo_ui::i18n::init("en", STRINGS);
    azo_ui::i18n::trf(key, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `tr("…")` / `trf("…"` key used in the source exists (in Colorazo's or the shared files),
    /// and the language files have the same keys.
    #[test]
    fn all_keys_are_translated() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
        let problems = azo_ui::i18n::check_strings(STRINGS, dir);
        assert!(problems.is_empty(), "{problems:#?}");
    }

    /// Keys kept in lists (`("left.builtin", …)`) and keys built at run time (`cat.<slug>`, `fcat.<id>`)
    /// are not seen by the check above: every quoted string that looks like one of Colorazo's keys must
    /// exist in all three files.
    #[test]
    fn keys_outside_tr_calls_are_translated() {
        use std::collections::BTreeSet;
        let files = [STRINGS.en, STRINGS.es, STRINGS.de].map(|j| {
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(j).unwrap()
        });
        let shared: serde_json::Map<String, serde_json::Value> = serde_json::from_str(
            include_str!("../../../../Silverazo/crates/azo-ui/assets/i18n/en.json"),
        )
        .unwrap();
        let prefixes = [
            "left.", "save.", "button.", "toast.", "cat.", "fcat.", "panel.", "menu.", "history.",
            "status.", "view.", "dialog.",
        ];
        let mut keys = BTreeSet::new();
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
        for e in std::fs::read_dir(dir).unwrap() {
            let src = std::fs::read_to_string(e.unwrap().path()).unwrap();
            for part in src.split('"').skip(1).step_by(2) {
                let is_key = prefixes.iter().any(|p| part.starts_with(p))
                    && part.len() > 5
                    && part
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c == '.' || c == '_')
                    && !part.ends_with('.');
                if is_key {
                    keys.insert(part.to_string());
                }
            }
        }
        for c in colorazo_core::presets::builtin::CATEGORIES {
            keys.insert(format!("cat.{}", crate::library::category_slug(c)));
        }
        for c in colorazo_core::presets::filter_categories::FilterCategory::ALL {
            keys.insert(format!("fcat.{}", c.id()));
        }
        let missing: Vec<String> = keys
            .iter()
            .filter(|k| !shared.contains_key(*k))
            .flat_map(|k| {
                ["en", "es", "de"]
                    .iter()
                    .zip(&files)
                    .filter(|(_, f)| !f.contains_key(k))
                    .map(move |(code, _)| format!("{code}: {k}"))
            })
            .collect();
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn placeholders() {
        init("en");
        assert_eq!(trf("toast.opened", &[&"a.tif"]), "Opened a.tif");
    }
}
