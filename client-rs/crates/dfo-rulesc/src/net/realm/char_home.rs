//! A character's home (`src/net/realm/charHome.js`), the page's half: its path and fields, its socket's close codes,
//! and a save cut into frames and put back together.

use serde_json::{json, Map, Value};

use crate::net::v::{is_safe, n};

/// `CHAR_HOME_PREFIX`: the home's path.
pub const CHAR_HOME_PREFIX: &str = "/char/";
/// `HOME_LEND_MS`: how long the home lends a character to a seat.
pub const HOME_LEND_MS: f64 = 60_000.0;
/// `HOME_STAMP_FIELD`: the save field the home stamps.
pub const HOME_STAMP_FIELD: &str = "realmCk";
/// `HOME_LAW_V`: the home's law; a page naming an older one is closed with `reload`.
pub const HOME_LAW_V: f64 = 2.0;
/// `HOME_CLOSE.refused`: a hello the home cannot take.
pub const HOME_CLOSE_REFUSED: u16 = 4400;
/// `HOME_CLOSE.replaced`: a newer socket took the character.
pub const HOME_CLOSE_REPLACED: u16 = 4409;
/// `HOME_CLOSE.lost`: the home lost the character.
pub const HOME_CLOSE_LOST: u16 = 4410;
/// `HOME_PART_CHARS`: the most characters (UTF-16 units) a frame's part carries.
pub const HOME_PART_CHARS: usize = 256 * 1024;

/// `framesOf`: `{ ...head, i, of, d }`, `d` a part of `text` (one part for a short save).
// shortcut: a part boundary through an astral character splits its pair, which a Rust string cannot hold, so each half
// becomes U+FFFD; the JS joins the halves back. Upgrade by cutting on a pair's edge on both sides if saves carry them.
pub fn frames_of(head: &Map<String, Value>, text: &str) -> Vec<Value> {
    let u: Vec<u16> = text.encode_utf16().collect();
    let of = u.len().div_ceil(HOME_PART_CHARS).max(1);
    (0..of)
        .map(|i| {
            let mut f = head.clone();
            let part = &u[(i * HOME_PART_CHARS).min(u.len())..((i + 1) * HOME_PART_CHARS).min(u.len())];
            f.insert("i".into(), json!(i));
            f.insert("of".into(), json!(of));
            f.insert("d".into(), json!(String::from_utf16_lossy(part)));
            Value::Object(f)
        })
        .collect()
}

/// Why `PartsReader::take` refused a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartsWhy {
    /// A part out of order or of another count.
    Parts,
    /// Past the bound.
    TooLarge,
}

/// `partsReader`: a save's parts as they come, put back together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartsReader {
    max: usize,
    parts: Vec<String>,
    size: usize,
    count: f64,
    /// After a None from `take`: whether the stream was refused.
    pub why: Option<PartsWhy>,
}

impl PartsReader {
    /// A reader that refuses past `max` characters.
    pub fn new(max: usize) -> Self {
        PartsReader { max, ..Default::default() }
    }

    fn refuse(&mut self, why: PartsWhy) -> Option<String> {
        self.parts.clear();
        self.size = 0;
        self.why = Some(why);
        None
    }

    /// `take`: the whole text once its last part is in, None before (and `why` says if it was refused).
    pub fn take(&mut self, f: &Value) -> Option<String> {
        self.why = None;
        let (i, of) = (f.get("i"), f.get("of"));
        let Some(d) = f.get("d").and_then(Value::as_str).filter(|_| is_safe(i) && is_safe(of)) else {
            return self.refuse(PartsWhy::Parts);
        };
        let (i, all) = (n(i).unwrap_or(0.0), n(of).unwrap_or(0.0));
        if i == 0.0 {
            self.parts.clear();
            self.size = 0;
            self.count = all;
        }
        if i != self.parts.len() as f64 || all < 1.0 || i >= all || all != self.count {
            return self.refuse(PartsWhy::Parts);
        }
        self.size += crate::net::v::len16(d);
        if self.size > self.max {
            return self.refuse(PartsWhy::TooLarge);
        }
        self.parts.push(d.to_owned());
        if (self.parts.len() as f64) < all {
            return None;
        }
        self.size = 0;
        Some(std::mem::take(&mut self.parts).concat())
    }
}
