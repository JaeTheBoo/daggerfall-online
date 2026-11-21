//! The player's language for the enhanced screens (src/systems/textManager.js `t(key, en)`): the chosen locale's
//! Port_Strings table (locales/<tag>/Port_Strings.csv), read along its chain to English. English loads no table, so
//! every word answers its English fallback.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

static TABLE: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(Default::default);

/// The words the screens read from now on, replacing any before.
pub fn set(rows: HashMap<String, String>) {
    *TABLE.write().unwrap_or_else(|e| e.into_inner()) = rows;
}

/// `t(key, en)`: the locale's word for `key`, else the English.
pub fn t(key: &str, en: &str) -> String {
    let table = TABLE.read().unwrap_or_else(|e| e.into_inner());
    table.get(key).filter(|w| !w.is_empty()).cloned().unwrap_or_else(|| en.to_string())
}
