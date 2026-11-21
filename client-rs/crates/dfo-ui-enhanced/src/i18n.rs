//! The player's language for the enhanced screens (src/systems/textManager.js `t(key, en)`): the chosen locale's
//! Port_Strings table (locales/<tag>/Port_Strings.csv), read along its chain to English. English loads no table, so
//! every word answers its English fallback.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

static TABLE: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(Default::default);
/// The same words by their English (locales/en's word for each key), and in capitals, for the screens that write
/// their English in place: a sheet's words are looked up as they are laid.
static BY_EN: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(Default::default);

/// The words the screens read from now on, replacing any before.
pub fn set(rows: HashMap<String, String>) {
    set_with_english(rows, &HashMap::new());
}

/// The words, with the English each key stands for (locales/en/Port_Strings.csv), so English laid in place is read too.
pub fn set_with_english(rows: HashMap<String, String>, en: &HashMap<String, String>) {
    let mut by_en = HashMap::new();
    for (k, word) in &rows {
        let Some(e) = en.get(k).filter(|e| !e.is_empty() && !word.is_empty() && *e != word) else { continue };
        by_en.entry(e.clone()).or_insert_with(|| word.clone());
        by_en.entry(e.to_uppercase()).or_insert_with(|| word.to_uppercase());
    }
    *BY_EN.write().unwrap_or_else(|e| e.into_inner()) = by_en;
    *TABLE.write().unwrap_or_else(|e| e.into_inner()) = rows;
}

/// English laid in place, in the player's language where a key's English is exactly it.
pub fn word(en: String) -> String {
    let by_en = BY_EN.read().unwrap_or_else(|e| e.into_inner());
    if by_en.is_empty() {
        return en;
    }
    by_en.get(&en).cloned().unwrap_or(en)
}

/// `t(key, en)`: the locale's word for `key`, else the English.
pub fn t(key: &str, en: &str) -> String {
    let table = TABLE.read().unwrap_or_else(|e| e.into_inner());
    table.get(key).filter(|w| !w.is_empty()).cloned().unwrap_or_else(|| en.to_string())
}
