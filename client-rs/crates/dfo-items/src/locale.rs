//! The text core's lookups the item names make (`src/systems/textManager.js`): a locale's string tables read along
//! its chain (`pt-BR`, `pt`, `en`), the CSV a table is loaded from (DFU's StringTableCSVParser format, as
//! `locales/<tag>/*.csv` and a translation pack's files are written), and `formatText`. English loads no table, so every
//! lookup answers its English fallback. A mod's runtime collection names and the pseudo-locale are not ported.

use std::collections::HashMap;

use serde_json::Value;

use crate::js;

/// A MAGIC.DEF template as the name lookup reads it (`getMagicItemTemplates()`): its name, its type (0 a regular
/// magic item, else an artifact) and its index (its record's place in the file). dfo-assets reads MAGIC.DEF.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicItemTemplate {
    pub name: String,
    pub kind: f64,
    pub index: f64,
}

/// The tables the default collections name (`DEFAULT_COLLECTION_NAMES`).
pub const INTERNAL_STRINGS: &str = "Internal_Strings";
pub const INTERNAL_ITEMS: &str = "Internal_Items";
pub const INTERNAL_MAGIC_ITEMS: &str = "Internal_MagicItems";

/// The player's language and every table loaded for any locale, with MAGIC.DEF's names once read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocaleText {
    /// The locale's tag; empty is English.
    pub locale: String,
    tables: HashMap<String, HashMap<String, HashMap<String, String>>>,
    pub magic_items: Vec<MagicItemTemplate>,
}

impl LocaleText {
    /// `localeChain()`: the tag, each shorter tag, then English.
    pub fn chain(&self) -> Vec<String> {
        let code = if self.locale.is_empty() {
            "en"
        } else {
            &self.locale
        };
        let parts: Vec<&str> = code.split('-').collect();
        let mut out: Vec<String> = (1..=parts.len())
            .rev()
            .map(|n| parts[..n].join("-"))
            .collect();
        if !out.iter().any(|t| t == "en") {
            out.push("en".into());
        }
        out
    }

    /// `patchLocaleTable(locale, name, rows)`: each row overwrites the table's entry or is added.
    pub fn patch(
        &mut self,
        locale: &str,
        table: &str,
        rows: impl IntoIterator<Item = (String, String)>,
    ) {
        let t = self
            .tables
            .entry(locale.to_string())
            .or_default()
            .entry(table.to_string())
            .or_default();
        t.extend(rows);
    }

    /// Loads a CSV file's rows into `locale`'s `table`; `None` (nothing loaded) for an empty file.
    pub fn load_csv(&mut self, locale: &str, table: &str, csv: &str) -> Option<usize> {
        let rows = load_string_table_csv(csv)?;
        let n = rows.len();
        self.patch(locale, table, rows);
        Some(n)
    }

    /// `readTable(name, key)`: the first locale on the chain whose table holds the key.
    pub fn read_table(&self, table: &str, key: &str) -> Option<&str> {
        self.chain().iter().find_map(|loc| {
            self.tables
                .get(loc)?
                .get(table)?
                .get(key)
                .map(String::as_str)
        })
    }

    /// `localizedText(key, en)`: Internal_Strings' word, else the English.
    pub fn localized_text(&self, key: &str, en: &str) -> String {
        self.read_table(INTERNAL_STRINGS, key)
            .unwrap_or(en)
            .to_string()
    }

    /// `getLocalizedItemName(index, fallback)`.
    pub fn item_name(&self, index: f64, fallback: &str) -> String {
        self.read_table(INTERNAL_ITEMS, &js::number_to_string(index))
            .unwrap_or(fallback)
            .to_string()
    }

    /// `getLocalizedMagicItemName(index, fallback)`.
    pub fn magic_item_name(&self, index: f64, fallback: &str) -> String {
        self.read_table(INTERNAL_MAGIC_ITEMS, &js::number_to_string(index))
            .unwrap_or(fallback)
            .to_string()
    }

    /// `getLocalizedTextList(key, Internal, false)`: the entry's lines, trailing line breaks dropped.
    pub fn text_list(&self, key: &str) -> Option<Vec<String>> {
        let v = self.read_table(INTERNAL_STRINGS, key)?;
        let v = v.trim_end_matches(['\n', '\r']);
        Some(
            v.replace("\r\n", "\n")
                .split(['\n', '\r'])
                .map(str::to_string)
                .collect(),
        )
    }

    /// `getLocalizedEnemyName(enemyId, fallback)`: a classic enemy's row of the `enemyNames` list, else the fallback.
    /// The id is read as `Number()` reads it. The host's names for an enemy past the classic ids are not ported.
    pub fn enemy_name(&self, id: &Value, fallback: Option<String>) -> Option<String> {
        let x = js::to_number(Some(id));
        if !(x.is_finite() && x.fract() == 0.0) {
            return fallback;
        }
        let at = match x as i64 {
            id @ 0..=42 => id,
            id @ 128..=146 => 43 + id - 128,
            _ => return fallback,
        };
        self.text_list("enemyNames")
            .and_then(|l| l.get(at as usize).cloned())
            .or(fallback)
    }
}

/// `parseStringTableCsv(text)`: DFU's ParseCSVRows - each line's `key,value` (a value either one or more quoted runs or
/// bare text), the value unquoted, both trimmed of line breaks, a first `Key,Value` row dropped.
pub fn parse_string_table_csv(text: &str) -> Vec<(String, String)> {
    let b = text.as_bytes();
    let bare = |mut i: usize| {
        while i < b.len() && !matches!(b[i], b'"' | b',' | b'\n') {
            i += 1;
        }
        i
    };
    // the rest of a match from `at`: the key's end and the value's [start, end)
    let row_at = |at: usize| -> Option<(usize, usize, usize)> {
        let k = bare(at);
        if b.get(k) != Some(&b',') {
            return None;
        }
        let v = k + 1;
        let mut e = v;
        while b.get(e) == Some(&b'"') {
            match b[e + 1..].iter().position(|c| *c == b'"') {
                Some(q) => e = e + 1 + q + 1,
                None => break,
            }
        }
        if e == v {
            e = bare(v);
        }
        Some((k, v, e))
    };
    let trim = |s: &str| s.trim_matches(['\r', '\n']).to_string();
    let unquote = |s: &str| match s.strip_prefix('"') {
        Some(inner) => inner
            .get(..inner.len().saturating_sub(1))
            .unwrap_or("")
            .replace("\"\"", "\""),
        None => s.to_string(),
    };
    // the regex at each place from `from`: a line break then a row, or the text's own start then a row
    let next = |from: usize| {
        (from..=b.len()).find_map(|i| {
            let after_break = (b.get(i) == Some(&b'\n'))
                .then(|| row_at(i + 1).map(|r| (i + 1, r)))
                .flatten();
            after_break.or_else(|| (i == 0).then(|| row_at(0).map(|r| (0, r))).flatten())
        })
    };
    let mut rows = Vec::new();
    let mut pos = 0;
    while let Some((at, (k, v, e))) = next(pos) {
        rows.push((trim(&text[at..k]), trim(&unquote(&text[v..e]))));
        pos = e;
    }
    if rows
        .first()
        .is_some_and(|(k, v)| k == "Key" && v == "Value")
    {
        rows.remove(0);
    }
    rows
}

/// `loadStringTableCsv(text)`: a byte-order mark dropped; `None` for an empty file.
pub fn load_string_table_csv(text: &str) -> Option<Vec<(String, String)>> {
    let s = text.strip_prefix('\u{feff}').unwrap_or(text);
    (!s.is_empty()).then(|| parse_string_table_csv(s))
}

/// `formatText(pattern, ...args)`: `{n}` the n-th argument, `{n:000}` a number padded to the zeros; a placeholder with
/// no argument stands as written.
pub fn format_text(pattern: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        let after = &tail[digits..];
        let zeros = after
            .strip_prefix(':')
            .map(|z| z.bytes().take_while(|c| *c == b'0').count())
            .filter(|n| *n > 0);
        let close = match zeros {
            Some(z) => 1 + z,
            None => 0,
        };
        if digits == 0 || !after[close..].starts_with('}') {
            out.push('{');
            rest = tail;
            continue;
        }
        let whole = &rest[open..open + 1 + digits + close + 1];
        rest = &tail[digits + close + 1..];
        let arg = tail[..digits]
            .parse::<usize>()
            .ok()
            .and_then(|i| args.get(i));
        let Some(v) = arg else {
            out.push_str(whole);
            continue;
        };
        let n = js::string_to_number(v);
        match zeros {
            Some(z) if n.is_finite() => {
                let body = js::number_to_string(js::round(n).abs());
                let sign = if n < 0.0 { "-" } else { "" };
                out.push_str(&format!(
                    "{sign}{}{body}",
                    "0".repeat(z.saturating_sub(js::utf16_len(&body)))
                ));
            }
            _ => out.push_str(v),
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_text_reads_as_the_js() {
        assert_eq!(format_text("{0} {1}", &["Iron", "Sword"]), "Iron Sword");
        assert_eq!(format_text("{1} ({0}) {2}", &["a", "b"]), "b (a) {2}");
        assert_eq!(format_text("{0:000}|{0:0}|{x}|{", &["7"]), "007|7|{x}|{");
        assert_eq!(format_text("{0:00}", &["-3.5"]), "-03");
        assert_eq!(format_text("{0:00}", &["Iron"]), "Iron");
    }
}
