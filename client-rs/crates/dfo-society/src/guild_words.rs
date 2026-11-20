//! The text core's lookups the guild windows make (`src/systems/textManager.js`): a word in the player's language
//! (`localizedText`, `localizedTextList`, `t`) and the ICU MessageFormat subset `t` speaks (`formatMessage`).
//! The tables come through [`Words`], which the caller fills from the locale files; [`English`] holds none, so every
//! lookup answers the English the code carries. The pseudo-locale is not ported.

use dfo_sheet::js::{intl_number, number_to_string, round};

/// The player's language: each lookup answers the table's entry, or `None` where the table has none.
pub trait Words {
    /// `Internal_Strings[key]` (runtime collection, then the default one).
    fn internal(&self, _key: &str) -> Option<String> {
        None
    }
    /// `Port_Strings[key]`: the pattern `t(key, ...)` formats.
    fn port(&self, _key: &str) -> Option<String> {
        None
    }
    /// `getLocalizedFactionName(id, fallback)` before its fallback: the Factions collection's name, else the port's.
    fn faction_name(&self, _id: i64) -> Option<String> {
        None
    }
    /// `SKILL_NAMES[id]`: a skill's name in the player's language.
    fn skill_name(&self, id: i64) -> String {
        usize::try_from(id)
            .ok()
            .and_then(|i| dfo_sheet::skills::SKILL_NAMES_EN.get(i))
            .map_or_else(|| "undefined".to_string(), |s| s.to_string())
    }
}

/// English: no table, so the code's own words.
#[derive(Clone, Copy, Debug, Default)]
pub struct English;
impl Words for English {}

/// `localizedText(key, en)`.
pub fn localized_text(w: &dyn Words, key: &str, en: &str) -> String {
    w.internal(key).unwrap_or_else(|| en.to_string())
}

/// `splitTextList(text)`: trailing line breaks dropped, then one entry a line.
pub fn split_text_list(text: &str) -> Vec<String> {
    let t = text.trim_end_matches(['\n', '\r']);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\r' {
            if it.peek() == Some(&'\n') {
                it.next();
            }
            out.push(std::mem::take(&mut cur));
        } else if c == '\n' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

/// `localizedTextList(key, en)`: the table's entry split into lines, else the English list.
pub fn localized_text_list(w: &dyn Words, key: &str, en: &[&str]) -> Vec<String> {
    match w.internal(key) {
        Some(v) => split_text_list(&v),
        None => en.iter().map(|s| s.to_string()).collect(),
    }
}

/// One argument of a message: a number, or a string.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Num(f64),
    Str(String),
}

impl Arg {
    /// `String(value)`.
    pub fn to_js_string(&self) -> String {
        match self {
            Arg::Num(n) => number_to_string(*n),
            Arg::Str(s) => s.clone(),
        }
    }
    /// `Number(value)`.
    fn number(&self) -> f64 {
        match self {
            Arg::Num(n) => *n,
            Arg::Str(s) => dfo_sheet::js::string_to_number(s),
        }
    }
}

impl From<f64> for Arg {
    fn from(n: f64) -> Arg {
        Arg::Num(n)
    }
}
impl From<i64> for Arg {
    fn from(n: i64) -> Arg {
        Arg::Num(n as f64)
    }
}
impl From<i32> for Arg {
    fn from(n: i32) -> Arg {
        Arg::Num(f64::from(n))
    }
}
impl From<&str> for Arg {
    fn from(s: &str) -> Arg {
        Arg::Str(s.to_string())
    }
}
impl From<String> for Arg {
    fn from(s: String) -> Arg {
        Arg::Str(s)
    }
}

/// `t(key, en, args)`: the player's pattern for `key`, else `en`, formatted.
pub fn t(w: &dyn Words, key: &str, en: &str, args: &[(&str, Arg)]) -> String {
    let pattern = w.port(key);
    format_message(pattern.as_deref().unwrap_or(en), args)
}

#[derive(Debug)]
enum Node {
    Text(String),
    Pound,
    Arg(String),
    Number(String, bool),
    Choice { arg: String, kind: Kind, offset: f64, options: Vec<(String, Vec<Node>)> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Plural,
    Ordinal,
    Select,
}

struct Parser<'a> {
    src: &'a [char],
    i: usize,
}

impl Parser<'_> {
    fn at(&self) -> Option<char> {
        self.src.get(self.i).copied()
    }
    fn ws(&mut self) {
        while self.at().is_some_and(crate::jstext::is_js_space) {
            self.i += 1;
        }
    }
    fn message(&mut self, in_plural: bool) -> Option<Vec<Node>> {
        let mut nodes = Vec::new();
        let mut text = String::new();
        let flush = |text: &mut String, nodes: &mut Vec<Node>| {
            if !text.is_empty() {
                nodes.push(Node::Text(std::mem::take(text)));
            }
        };
        while let Some(c) = self.at() {
            if c == '}' {
                break;
            }
            if c == '{' {
                flush(&mut text, &mut nodes);
                nodes.push(self.argument(in_plural)?);
                continue;
            }
            if c == '#' && in_plural {
                flush(&mut text, &mut nodes);
                nodes.push(Node::Pound);
                self.i += 1;
                continue;
            }
            if c == '\'' {
                let next = self.src.get(self.i + 1).copied();
                if next == Some('\'') {
                    text.push('\'');
                    self.i += 2;
                    continue;
                }
                if next == Some('{') || next == Some('}') || (in_plural && next == Some('#')) {
                    self.i += 1;
                    while let Some(q) = self.at() {
                        if q == '\'' {
                            if self.src.get(self.i + 1) == Some(&'\'') {
                                text.push('\'');
                                self.i += 2;
                                continue;
                            }
                            self.i += 1;
                            break;
                        }
                        text.push(q);
                        self.i += 1;
                    }
                    continue;
                }
            }
            text.push(c);
            self.i += 1;
        }
        flush(&mut text, &mut nodes);
        Some(nodes)
    }
    fn word(&mut self, stop: impl Fn(char) -> bool) -> String {
        let start = self.i;
        while self.at().is_some_and(|c| !stop(c)) {
            self.i += 1;
        }
        self.src[start..self.i].iter().collect()
    }
    fn argument(&mut self, in_plural: bool) -> Option<Node> {
        self.i += 1;
        self.ws();
        let name = self.word(|c| crate::jstext::is_js_space(c) || c == ',' || c == '}' || c == '{');
        if name.is_empty() {
            return None;
        }
        self.ws();
        if self.at() == Some('}') {
            self.i += 1;
            return Some(Node::Arg(name));
        }
        if self.at() != Some(',') {
            return None;
        }
        self.i += 1;
        self.ws();
        let kind = self.word(|c| !c.is_ascii_alphabetic());
        self.ws();
        if kind == "number" {
            let mut style = String::new();
            if self.at() == Some(',') {
                self.i += 1;
                self.ws();
                style = self.word(|c| c == '}');
            }
            if self.at() != Some('}') {
                return None;
            }
            self.i += 1;
            return Some(Node::Number(name, crate::jstext::trim(&style) == "integer"));
        }
        let kind = match kind.as_str() {
            "plural" => Kind::Plural,
            "selectordinal" => Kind::Ordinal,
            "select" => Kind::Select,
            _ => return None,
        };
        if self.at() != Some(',') {
            return None;
        }
        self.i += 1;
        self.ws();
        let mut offset = 0.0;
        let rest: String = self.src[self.i..].iter().take(7).collect();
        if kind != Kind::Select && rest == "offset:" {
            self.i += 7;
            self.ws();
            let digits = self.word(|c| !c.is_ascii_digit());
            offset = dfo_sheet::js::string_to_number(&digits);
            self.ws();
        }
        let mut options: Vec<(String, Vec<Node>)> = Vec::new();
        while self.at().is_some_and(|c| c != '}') {
            let sel = self.word(|c| crate::jstext::is_js_space(c) || c == '{' || c == '}');
            if sel.is_empty() {
                return None;
            }
            self.ws();
            if self.at() != Some('{') {
                return None;
            }
            self.i += 1;
            let branch = self.message(if kind == Kind::Select { in_plural } else { true })?;
            if self.at() != Some('}') {
                return None;
            }
            self.i += 1;
            self.ws();
            // a Map's set: a repeated selector keeps its first place and takes the last branch
            match options.iter_mut().find(|(k, _)| *k == sel) {
                Some(slot) => slot.1 = branch,
                None => options.push((sel, branch)),
            }
        }
        if self.at() != Some('}') {
            return None;
        }
        self.i += 1;
        if !options.iter().any(|(k, _)| k == "other") {
            return None;
        }
        Some(Node::Choice { arg: name, kind, offset, options })
    }
}

/// English's plural category (`Intl.PluralRules('en')`), cardinal or ordinal.
fn plural_category(n: f64, ordinal: bool) -> &'static str {
    let a = n.abs();
    if !ordinal {
        return if a == 1.0 { "one" } else { "other" };
    }
    if a.fract() != 0.0 {
        return "other";
    }
    let (m10, m100) = (a % 10.0, a % 100.0);
    if m10 == 1.0 && m100 != 11.0 {
        "one"
    } else if m10 == 2.0 && m100 != 12.0 {
        "two"
    } else if m10 == 3.0 && m100 != 13.0 {
        "few"
    } else {
        "other"
    }
}

/// `formatMessage(pattern, args)` in English. A malformed pattern is answered as it stands.
pub fn format_message(pattern: &str, args: &[(&str, Arg)]) -> String {
    let src: Vec<char> = pattern.chars().collect();
    let mut p = Parser { src: &src, i: 0 };
    let tree = match p.message(false) {
        Some(t) if p.i >= src.len() => t,
        _ => return pattern.to_string(),
    };
    fn out(nodes: &[Node], pound: Option<&str>, args: &[(&str, Arg)]) -> String {
        let get = |name: &str| args.iter().find(|(k, _)| *k == name).map(|(_, v)| v);
        let mut s = String::new();
        for node in nodes {
            match node {
                Node::Text(t) => s.push_str(t),
                Node::Pound => s.push_str(pound.unwrap_or("#")),
                Node::Arg(name) => match get(name) {
                    Some(v) => s.push_str(&v.to_js_string()),
                    None => s.push_str(&format!("{{{name}}}")),
                },
                Node::Number(name, integer) => {
                    let v = get(name);
                    let n = v.map_or(f64::NAN, Arg::number);
                    if n.is_finite() {
                        // maximumFractionDigits 0 rounds half away from zero
                        let n = if *integer { round(n.abs()) * n.signum() } else { n };
                        s.push_str(&intl_number(n));
                    } else {
                        s.push_str(&v.map_or("undefined".to_string(), Arg::to_js_string));
                    }
                }
                Node::Choice { arg, kind, offset, options } => {
                    let v = get(arg);
                    let pick = |key: &str| options.iter().find(|(k, _)| k == key).map(|(_, b)| b);
                    let other = pick("other").map(Vec::as_slice).unwrap_or(&[]);
                    if *kind == Kind::Select {
                        let key = v.map_or("undefined".to_string(), Arg::to_js_string);
                        s.push_str(&out(pick(&key).map_or(other, Vec::as_slice), pound, args));
                        continue;
                    }
                    let n = v.map_or(f64::NAN, Arg::number);
                    let shown = number_to_string(n - offset);
                    if let Some(exact) = pick(&format!("={}", number_to_string(n))) {
                        s.push_str(&out(exact, Some(&shown), args));
                        continue;
                    }
                    let cat = if (n - offset).is_finite() {
                        plural_category(n - offset, *kind == Kind::Ordinal)
                    } else {
                        "other"
                    };
                    s.push_str(&out(pick(cat).map_or(other, Vec::as_slice), Some(&shown), args));
                }
            }
        }
        s
    }
    out(&tree, None, args)
}
