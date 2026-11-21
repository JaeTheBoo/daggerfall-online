//! DFU's text databases read from a translation pack: src/systems/textDatabases.js (`hasDatabase`, `hasText`,
//! `getText`, `databaseText`, `gameSettingsText`).
//!
//! A database is the pack's `Text/<name>.txt` in the Table format. The host reads the document for the current
//! language (the text core's `localeDocument(PACK_KIND.TEXT_TABLE, name)`) and hands it in; English has none, so it
//! reads the English it is handed.

use dfo_quest::table::Table;

/// TextManager.GetText's answer for a database or key it does not hold.
pub const TEXT_NOT_FOUND: &str = "<TextError-NotFound>";
/// The column GetText reads.
pub const TEXT_COLUMN: &str = "text";

/// `textDatabase`: the document parsed as a Table, or None (no document, or a file that will not parse).
pub fn text_database(doc: Option<&str>) -> Option<Table> {
    Table::parse(doc?).ok()
}

/// `hasDatabase`.
pub fn has_database(doc: Option<&str>) -> bool {
    text_database(doc).is_some()
}

/// The row's text, when the database has a `text` column and the key.
fn row_text(doc: Option<&str>, key: &str) -> Option<String> {
    let t = text_database(doc)?;
    if !t.column_names().any(|c| c == TEXT_COLUMN) || !t.has_value(key) {
        return None;
    }
    t.value(TEXT_COLUMN, key).ok().map(str::to_string)
}

/// `hasText`: the database and its key (a database without a `text` column holds no text).
pub fn has_text(doc: Option<&str>, key: &str) -> bool {
    row_text(doc, key).is_some()
}

/// `getText`: the row's text, or TEXT_NOT_FOUND.
pub fn get_text(doc: Option<&str>, key: &str) -> String {
    row_text(doc, key).unwrap_or_else(|| TEXT_NOT_FOUND.to_string())
}

/// `databaseText` (and `gameSettingsText` with the GameSettings document): the pack's row, else `en`.
pub fn database_text(doc: Option<&str>, key: &str, en: &str) -> String {
    row_text(doc, key).unwrap_or_else(|| en.to_string())
}
