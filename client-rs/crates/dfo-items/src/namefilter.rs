//! The name filter (`src/net/nameFilter.js`): a name a player typed held to the word lists, and a text's caught words
//! starred. The JS reads Unicode through the engine (NFKD, `toLowerCase`, `\p{L}\p{M}\p{N}`); here the same answers
//! come from tables the conformance fixture writes from Node (`data/names.json`): each code point's fold and the letter,
//! mark and number ranges. A text's fold is its code points' folds joined (the fixture checks that over its corpus).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::js;

/// The naming tables, as the conformance fixture writes them (`fixtures/itemnames/names.json`).
pub const NAMES_JSON: &str = include_str!("../data/names.json");

#[derive(Debug, Deserialize)]
pub(crate) struct WordGroup {
    pub kind: String,
    pub words: Vec<String>,
}

/// The tables the filter and the names read.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NameData {
    fold: Vec<(u32, String)>,
    cats: Vec<(u32, u32, char)>,
    crude: Vec<String>,
    slurs: Vec<String>,
    impersonation: Vec<String>,
    anywhere: Vec<WordGroup>,
    innocent: Vec<String>,
    pub books: Vec<(f64, String)>,
    pub port_books: Vec<(f64, Option<String>)>,
    pub enemies: Vec<Option<String>>,
    pub cards: Vec<(String, String)>,
    pub wagons: HashMap<String, String>,
    /// Each recipe: its key, its name (the text key), its English name, whether the text core keys it.
    pub potions: Vec<(f64, String, String, bool)>,
    pub maker_max: usize,
    /// NameHelper's banks (`nameGen.json`), Breton to Monster3: each bank's sets, each set's parts.
    pub name_gen: Vec<Vec<Vec<String>>>,
}

impl NameData {
    pub(crate) fn get() -> &'static NameData {
        static DATA: OnceLock<NameData> = OnceLock::new();
        DATA.get_or_init(|| {
            serde_json::from_str(NAMES_JSON).unwrap_or_else(|e| panic!("data/names.json: {e}"))
        })
    }
}

/// `LEET`: the stand-ins a name spells a letter with.
const LEET: [(char, char); 17] = [
    ('0', 'o'),
    ('1', 'i'),
    ('3', 'e'),
    ('4', 'a'),
    ('5', 's'),
    ('6', 'g'),
    ('7', 't'),
    ('8', 'b'),
    ('9', 'g'),
    ('@', 'a'),
    ('$', 's'),
    ('!', 'i'),
    ('|', 'i'),
    ('+', 't'),
    ('(', 'c'),
    ('<', 'c'),
    ('£', 'l'),
];
/// `TAILS`: the endings a word may carry and still stand alone.
const TAILS: [&str; 10] = ["s", "es", "z", "er", "ers", "ed", "ing", "y", "ie", "ies"];
const EDGE_HEAD: [char; 6] = ['!', '|', '(', '<', '+', '@'];
const EDGE_TAIL: [char; 3] = ['!', '|', '+'];
const SPELLED_MAX: usize = 12;

/// `normaliseName(name)`: NFKD, lower case, the leet stand-ins read as their letters, and only a-z kept.
pub fn normalise_name(name: &str) -> String {
    let fold = &NameData::get().fold;
    name.chars()
        .filter_map(|c| {
            fold.binary_search_by_key(&(c as u32), |(cp, _)| *cp)
                .ok()
                .map(|i| fold[i].1.as_str())
        })
        .collect()
}

/// `collapseRuns(flat)`: each run of one letter as one, over a normal form (a-z).
pub fn collapse_runs(flat: &str) -> String {
    let mut out = String::with_capacity(flat.len());
    let mut last = None;
    for c in flat.chars() {
        if last != Some(c) {
            out.push(c);
        }
        last = Some(c);
    }
    out
}

/// `PAD`: what may stand around a word and leave it alone.
fn pad(s: &str) -> bool {
    s.chars().all(|c| matches!(c, 'x' | '_' | '-' | '0'..='9'))
}

/// `standsAlone(flat, word)`: an occurrence of the word with only padding (or "the") before it and padding or a tail
/// after it.
pub fn stands_alone(flat: &str, word: &str) -> bool {
    let strip = |s: &str| -> String {
        let s = s.strip_prefix("the").unwrap_or(s);
        s.strip_suffix("the").unwrap_or(s).to_string()
    };
    let tail_ok = |s: &str| pad(s) || TAILS.iter().any(|t| s.strip_prefix(t).is_some_and(pad));
    if word.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(at) = flat.get(from..).and_then(|rest| rest.find(word)) {
        let i = from + at;
        let before = strip(&flat[..i]);
        let after = strip(&flat[i + word.len()..]);
        if pad(&before) && tail_ok(&after) {
            return true;
        }
        from = i + flat[i..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// `anywhereIn(flat)`: a word caught wherever it stands, unless only an innocent word holds it.
fn anywhere_in(flat: &str) -> Option<(&'static str, &'static str)> {
    let d = NameData::get();
    let holds = |plain: &str| {
        let stretched = collapse_runs(plain);
        d.anywhere.iter().find_map(|g| {
            g.words
                .iter()
                .find(|w| plain.contains(w.as_str()) || stretched.contains(w.as_str()))
                .map(|w| (g.kind.as_str(), w.as_str()))
        })
    };
    holds(flat)?;
    let cleared = d
        .innocent
        .iter()
        .fold(flat.to_string(), |s, w| s.replace(w.as_str(), " "));
    holds(&cleared)
}

/// Why a name is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// `empty`, `slur`, `crude` or `impersonation`.
    pub kind: String,
    pub word: String,
    pub reason: String,
}

/// A name's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameVerdict {
    Ok,
    /// `entryVerdict` with nothing typed: the caller's own fallback name stands.
    Fallback,
    Refused(Refusal),
}

fn refused(kind: &str, word: &str, reason: String) -> NameVerdict {
    NameVerdict::Refused(Refusal {
        kind: kind.into(),
        word: word.into(),
        reason,
    })
}

/// `checkName(name)`.
pub fn check_name(name: &str) -> NameVerdict {
    let d = NameData::get();
    let flat = normalise_name(js::trim(name));
    if flat.is_empty() {
        return refused("empty", "", "A name needs some letters in it.".into());
    }
    let stretched = collapse_runs(&flat);
    if let Some((kind, word)) = anywhere_in(&flat) {
        return refused(
            kind,
            word,
            format!("That name reads as \"{word}\". Please pick another."),
        );
    }
    let lists = [
        ("slur", &d.slurs),
        ("crude", &d.crude),
        ("impersonation", &d.impersonation),
    ];
    for (kind, words) in lists {
        for word in words {
            if !stands_alone(&flat, word) && !stands_alone(&stretched, word) {
                continue;
            }
            let reason = if kind == "impersonation" {
                format!("\"{word}\" is reserved. Please pick another name.")
            } else {
                format!("That name reads as \"{word}\". Please pick another.")
            };
            return refused(kind, word, reason);
        }
    }
    NameVerdict::Ok
}

/// `entryVerdict(...candidates)`: the first name typed, checked; `Fallback` where none was.
pub fn entry_verdict(candidates: &[&str]) -> NameVerdict {
    match candidates
        .iter()
        .map(|c| js::trim(c))
        .find(|c| !c.is_empty())
    {
        Some(name) => check_name(name),
        None => NameVerdict::Fallback,
    }
}

/// The code point's class: `L`, `M`, `N`, or none.
fn cat(c: char) -> Option<char> {
    let cats = &NameData::get().cats;
    let cp = c as u32;
    let i = cats.partition_point(|(lo, _, _)| *lo <= cp);
    let (lo, hi, k) = cats.get(i.checked_sub(1)?)?;
    (*lo <= cp && cp <= *hi).then_some(*k)
}

/// `isWordChar(ch)`: a letter, mark or number, or a leet stand-in.
fn is_word_char(c: char) -> bool {
    cat(c).is_some() || LEET.iter().any(|(k, _)| *k == c)
}

/// `wordCaught(word)`: the listed word one written word reads as, or none.
fn word_caught(word: &str) -> Option<&'static str> {
    let d = NameData::get();
    if !word.is_empty() && word.chars().all(|c| cat(c) == Some('N')) {
        return None;
    }
    let flat = normalise_name(word);
    if flat.is_empty() || d.innocent.contains(&flat) {
        return None;
    }
    if let Some((_, w)) = anywhere_in(&flat) {
        return Some(w);
    }
    let stretched = collapse_runs(&flat);
    [&d.slurs, &d.crude]
        .into_iter()
        .flatten()
        .find(|w| stands_alone(&flat, w) || stands_alone(&stretched, w))
        .map(String::as_str)
}

/// `mayHold(letters)`: whether a run of letters holds any listed word at all.
fn may_hold(letters: &str) -> bool {
    let d = NameData::get();
    let flat = normalise_name(letters);
    let stretched = collapse_runs(&flat);
    d.anywhere
        .iter()
        .flat_map(|g| &g.words)
        .chain(&d.slurs)
        .chain(&d.crude)
        .any(|w| flat.contains(w.as_str()) || stretched.contains(w.as_str()))
}

/// A caught span of code points and the word it reads as.
struct Caught {
    from: usize,
    to: usize,
    word: &'static str,
}

/// `caughtWords(text)`: the text's code points and its caught spans - each written word on its own (its edge stand-ins
/// tried off first), then runs of single letters spelled out.
fn caught_words(text: &str) -> (Vec<char>, Vec<Caught>) {
    let cps: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < cps.len() {
        if !is_word_char(cps[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < cps.len() && is_word_char(cps[j]) {
            j += 1;
        }
        words.push((i, j));
        i = j;
    }
    let text_of = |from: usize, to: usize| cps[from..to].iter().collect::<String>();
    let mut out = Vec::new();
    let mut taken = vec![false; words.len()];
    for (k, &(wf, wt)) in words.iter().enumerate() {
        let (mut from, mut to) = (wf, wt);
        while from < to && EDGE_HEAD.contains(&cps[from]) {
            from += 1;
        }
        while to > from && EDGE_TAIL.contains(&cps[to - 1]) {
            to -= 1;
        }
        let mut word = if from < to {
            word_caught(&text_of(from, to))
        } else {
            None
        };
        if word.is_none() && (from != wf || to != wt) {
            (from, to) = (wf, wt);
            word = word_caught(&text_of(from, to));
        }
        if let Some(word) = word {
            out.push(Caught { from, to, word });
            taken[k] = true;
        }
    }
    let single = |k: usize| {
        k < words.len() && !taken[k] && {
            let mut cs = cps[words[k].0..words[k].1].iter();
            cs.next().is_some_and(|c| cat(*c) == Some('L')) && cs.all(|c| cat(*c) == Some('M'))
        }
    };
    let letters = |a: usize, b: usize| {
        words[a..b]
            .iter()
            .map(|&(f, t)| text_of(f, t))
            .collect::<String>()
    };
    let mut k = 0;
    while k < words.len() {
        if !single(k) {
            k += 1;
            continue;
        }
        let mut end = k;
        while single(end) {
            end += 1;
        }
        let mut i = k;
        while i < end {
            let mut hit = 0;
            let last = end.min(i + SPELLED_MAX);
            if may_hold(&letters(i, last)) {
                for j in i + 3..=last {
                    if let Some(word) = word_caught(&letters(i, j)) {
                        for &(from, to) in &words[i..j] {
                            out.push(Caught { from, to, word });
                        }
                        hit = j;
                        break;
                    }
                }
            }
            i = if hit > 0 { hit } else { i + 1 };
        }
        k = end;
    }
    (cps, out)
}

/// `textCaught(text)`: the first listed word the text holds, or none.
pub fn text_caught(text: &str) -> Option<&'static str> {
    let (_, out) = caught_words(text);
    let mut first: Option<&Caught> = None;
    for c in &out {
        if first.is_none_or(|a| c.from < a.from) {
            first = Some(c);
        }
    }
    first.map(|c| c.word)
}

/// `maskText(text)`: the text with each caught word's letters starred.
pub fn mask_text(text: &str) -> String {
    let (mut cps, out) = caught_words(text);
    if out.is_empty() {
        return text.to_string();
    }
    for c in &out {
        for ch in &mut cps[c.from..c.to] {
            if is_word_char(*ch) {
                *ch = '*';
            }
        }
    }
    cps.into_iter().collect()
}
