//! The script reader's small helpers (`src/systems/quest/parseUtils.js`, `symbol.js`) and the engine's error type.

use std::fmt;

use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;

/// Why a quest could not be read or could not run on: the JS engine's thrown message, word for word where it has one.
/// A quest whose parse fails is not offered; a quest whose update fails is ended (`Machine::tick`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestError(pub String);

impl fmt::Display for QuestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for QuestError {}

/// Shorthand for an engine result.
pub type QResult<T> = Result<T, QuestError>;

/// Makes a [`QuestError`] from anything printable.
pub fn err<T>(message: impl Into<String>) -> QResult<T> {
    Err(QuestError(message.into()))
}

/// A name in a quest script: `original` is the text as written (`_letter_`, `=letter_`), `name` the inner name the
/// engine keys on. The inner name is the original with `_` trimmed from both ends and nothing else (`symbol.js`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Symbol {
    /// The text as the script wrote it.
    pub original: String,
    /// The inner name: `original` with `_` trimmed from both ends.
    pub name: String,
}

impl Symbol {
    /// A symbol from its written text.
    pub fn new(original: &str) -> Self {
        Symbol {
            original: original.to_string(),
            name: original.trim_matches('_').to_string(),
        }
    }
}

/// A save keeps a symbol as `{ "original": ... }` (symbol.js `symbolToSaveData`).
impl Serialize for Symbol {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(1))?;
        map.serialize_entry("original", &self.original)?;
        map.end()
    }
}

/// A save's `{ "original": ... }` back to a symbol (`symbolFromSaveData`).
impl<'de> serde::Deserialize<'de> for Symbol {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Raw {
            original: Option<String>,
        }
        let raw = Raw::deserialize(d)?;
        Ok(Symbol::new(raw.original.as_deref().unwrap_or("")))
    }
}

/// The JS `\s` class: the whitespace `String.prototype.trim` and `/\s+/` know.
pub fn is_js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// `String.prototype.trim`.
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

/// `String.prototype.trimEnd`.
pub fn js_trim_end(s: &str) -> &str {
    s.trim_end_matches(is_js_space)
}

/// `splitLine`: the whitespace-separated words of a line.
pub fn split_line(text: &str) -> Vec<&str> {
    text.split(is_js_space).filter(|s| !s.is_empty()).collect()
}

/// `splitField`: `Name: value` split on every `:` and trimmed; `expected` of `None` takes any count.
pub fn split_field(text: &str, expected: Option<usize>) -> QResult<Vec<String>> {
    let parts: Vec<String> = text.split(':').map(|s| js_trim(s).to_string()).collect();
    match expected {
        Some(n) if parts.len() != n => err("SplitField() encountered invalid number of results."),
        _ => Ok(parts),
    }
}

/// `getFieldStringValue`: the value of a `Name: value` line.
pub fn field_string_value(text: &str) -> QResult<String> {
    Ok(split_field(text, Some(2))?.swap_remove(1))
}

/// `intTryParse`: C#'s `int.TryParse` surface (spaces around, one sign, digits, inside int32).
pub fn int_try_parse(text: &str) -> Option<i32> {
    let t = js_trim(text);
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // a number too long for i64 is past int32 as well
    t.parse::<i64>().ok().and_then(|n| i32::try_from(n).ok())
}

/// `parseInt` (Parser.ParseInt): empty reads 0, anything off `int.Parse`'s surface is an error.
pub fn parse_int(text: Option<&str>) -> QResult<i32> {
    match text {
        None | Some("") => Ok(0),
        Some(t) => int_try_parse(t).map_or_else(|| err(format!("int.Parse failed on '{t}'")), Ok),
    }
}

/// `customParseInt` (place.js): a `0x` hex number (the prefix's case is ignored, its removal is not - C#'s quirk) or
/// a decimal `int.Parse`.
pub fn custom_parse_int(value: &str) -> QResult<i64> {
    if value.get(..2).is_some_and(|h| h.eq_ignore_ascii_case("0x")) {
        let hex = value.replacen("0x", "", 1);
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return err(format!("int.Parse failed on '{value}'"));
        }
        return i64::from_str_radix(&hex, 16)
            .map_err(|_| QuestError(format!("int.Parse failed on '{value}'")));
    }
    parse_int(Some(value)).map(i64::from)
}

/// `startsWithCI`: the line's first characters, lower-cased, are `prefix` (already lower case).
pub fn starts_with_ci(text: &str, prefix: &str) -> bool {
    text.len() >= prefix.len()
        && text.is_char_boundary(prefix.len())
        && text[..prefix.len()].to_lowercase() == prefix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_trim_underscores_only() {
        assert_eq!(Symbol::new("_one_day_").name, "one_day");
        assert_eq!(Symbol::new("=sym_").name, "=sym");
    }

    #[test]
    fn ints_follow_int_parse() {
        assert_eq!(parse_int(Some(" +12 ")), Ok(12));
        assert_eq!(parse_int(None), Ok(0));
        assert!(parse_int(Some("12a")).is_err());
        assert!(parse_int(Some("2147483648")).is_err());
        assert_eq!(custom_parse_int("0xfa01"), Ok(0xfa01));
        assert!(custom_parse_int("0X1A").is_err());
    }
}
