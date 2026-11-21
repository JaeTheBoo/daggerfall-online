//! The player's language (Settings > Interface > Language): the chosen locale's words, read from the install's
//! locales/<tag>/Port_Strings.csv (textManager.js loadLocale) and handed to the enhanced screens. English, or a
//! locale with no folder, reads no table: every word stays its English.

use std::collections::HashMap;
use std::path::Path;

/// The store key the Language row writes.
pub const LANGUAGE_PREF: &str = "Prefs/language";

/// The table of `tag` under `root`, along its chain (`pt-BR` then `pt`), the longer tag's word first.
pub fn table(root: &Path, tag: &str) -> HashMap<String, String> {
    let parts: Vec<&str> = tag.split('-').collect();
    let mut out = HashMap::new();
    for n in 1..=parts.len() {
        let t = parts[..n].join("-");
        if t == "en" {
            continue;
        }
        let Ok(csv) = std::fs::read_to_string(root.join("locales").join(&t).join("Port_Strings.csv")) else { continue };
        out.extend(dfo_items::locale::load_string_table_csv(&csv).unwrap_or_default());
    }
    out
}

/// The screens read `tag`'s words from now on.
pub fn apply(tag: &str) {
    let exe = std::env::current_exe().ok();
    let root = crate::world::sites::data_root(exe.as_deref().and_then(Path::parent));
    let en = std::fs::read_to_string(root.join("locales/en/Port_Strings.csv")).ok();
    let en: HashMap<String, String> =
        en.and_then(|c| dfo_items::locale::load_string_table_csv(&c)).unwrap_or_default().into_iter().collect();
    dfo_ui_enhanced::i18n::set_with_english(table(&root, tag), &en);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_reads_its_folders_words_and_english_reads_none() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let de = table(&root, "de");
        assert_eq!(de.get("pause.tab.stats").map(String::as_str), Some("Werte"));
        assert!(table(&root, "en").is_empty());
        dfo_ui_enhanced::i18n::set(de);
        assert_eq!(dfo_ui_enhanced::i18n::t("pause.tab.stats", "Stats"), "Werte");
        let en = HashMap::from([("pause.tab.stats".to_string(), "Stats".to_string())]);
        dfo_ui_enhanced::i18n::set_with_english(table(&root, "de"), &en);
        assert_eq!(dfo_ui_enhanced::i18n::word("STATS".into()), "WERTE", "English laid in place is read too");
        dfo_ui_enhanced::i18n::set(HashMap::new());
        assert_eq!(dfo_ui_enhanced::i18n::t("pause.tab.stats", "Stats"), "Stats");
    }
}
