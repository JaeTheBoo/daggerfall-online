//! The notices' work bar (`src/ui/workSift.js`): which writs, contracts and commissions a search, a kind and "Only
//! what I can fill" keep, in which order, and the kinds' counts. The cards themselves are the drawing thread's.

use std::cmp::Ordering;

use dfo_economy::market::{search_words, words_in};
use serde_json::Value;

use crate::js::t;

/// `WORK_KINDS`.
pub const WORK_KINDS: [&str; 5] = ["court", "chapter", "guild", "contract", "commission"];
/// `WORK_SORTS`: the first is the default.
pub const WORK_SORTS: [&str; 3] = ["ending", "pay", "name"];
/// `WORK_SHOWN`: the cards drawn at once, and how many "Show more" adds.
pub const WORK_SHOWN: f64 = 40.0;
/// `WORK_FIND_MS`: the search's wait after the last key.
pub const WORK_FIND_MS: f64 = 150.0;

/// One piece of work as the bar reads it (`WorkEntry` without its card).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkEntry {
    pub kind: String,
    pub open: bool,
    pub fill: bool,
    pub pay: f64,
    pub ends: f64,
    pub name: String,
    pub words: String,
}

/// The bar's state (`WorkSift`); `freshSift` is `WorkSift::default()`.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkSift {
    pub kind: String,
    pub find: String,
    pub fill: bool,
    pub sort: String,
    pub shown: f64,
}

impl Default for WorkSift {
    fn default() -> Self {
        WorkSift { kind: "all".into(), find: String::new(), fill: false, sort: WORK_SORTS[0].into(), shown: WORK_SHOWN }
    }
}

/// `wordsOf(...names)`: an entry's searchable words, lower-cased, missing names skipped.
pub fn words_of(names: &[Option<&str>]) -> String {
    names.iter().flatten().filter(|n| !n.is_empty()).copied().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// `kindWord(k)`: a kind's name on the bar.
pub fn kind_word(k: &str) -> String {
    let (key, en) = match k {
        "court" => ("notice.sift.court", "Court writs"),
        "chapter" => ("notice.sift.chapter", "Chapter writs"),
        "guild" => ("notice.sift.guild", "Guild writs"),
        "contract" => ("notice.sift.contract", "Guild contracts"),
        "commission" => ("notice.sift.commission", "Commissions"),
        _ => ("notice.sift.all", "All work"),
    };
    t(key, en, &Value::Null)
}

/// `sortWord(k)`: an order's name on the bar.
pub fn sort_word(k: &str) -> String {
    let (key, en) = match k {
        "pay" => ("notice.sift.pay", "Most silver"),
        "name" => ("notice.sift.name", "A to Z"),
        _ => ("notice.sift.ending", "Ending soonest"),
    };
    t(key, en, &Value::Null)
}

/// `othersOf(sift)`: whether an entry stands under the search and the fill switch, its kind aside.
fn stands(sift: &WorkSift) -> impl Fn(&WorkEntry) -> bool + '_ {
    let words = search_words(Some(&sift.find));
    move |e| {
        let named = if WORK_KINDS.contains(&e.kind.as_str()) { kind_word(&e.kind) } else { String::new() };
        (!sift.fill || e.fill) && words_in(&words, &format!("{} {named}", e.words))
    }
}

/// A letter's base and whether it carried an accent (the Latin-1 and Latin Extended-A letters names use).
fn base_of(c: char) -> (char, bool) {
    const FROM: &str = "àáâãäåçèéêëìíîïñòóôõöøùúûüýÿāăąćčďēėęěğīįłńňōőœřśşšťūůűųźżž";
    const TO: &str = "aaaaaaceeeeiiiinoooooouuuuyyaaaccdeeeegiilnnooorsssstuuuuzzz";
    let l = c.to_lowercase().next().unwrap_or(c);
    match FROM.chars().position(|x| x == l) {
        Some(i) => (TO.chars().nth(i).unwrap_or(l), true),
        None => (l, false),
    }
}

/// `localeCompare` in English for names, as ICU's root collation orders them: punctuation and symbols before
/// digits before letters, accents and case ignored first; then unaccented before accented; then lower case before
/// upper.
// shortcut: Latin letters only, no contractions or expansions (æ, ß); upgrade if names in other scripts appear
pub(crate) fn name_order(a: &str, b: &str) -> Ordering {
    // the root order of ASCII spaces, punctuation and symbols (CLDR root, non-ignorable)
    const MARKS: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    let key = |c: char| match MARKS.find(c) {
        Some(i) => (0, i, c),
        None if c.is_numeric() => (1, 0, c),
        None if c.is_alphabetic() => (2, 0, base_of(c).0),
        None => (0, MARKS.len(), c),
    };
    let primary = |s: &str| s.chars().map(key).collect::<Vec<_>>();
    let accents = |s: &str| s.chars().map(|c| base_of(c).1).collect::<Vec<_>>();
    let cases = |s: &str| s.chars().map(char::is_uppercase).collect::<Vec<_>>();
    primary(a).cmp(&primary(b)).then_with(|| accents(a).cmp(&accents(b))).then_with(|| cases(a).cmp(&cases(b)))
}

/// `siftWork(entries, sift)`: the rows shown (open work first, then the order, the list's order last) and how many
/// matched.
pub fn sift_work<'e>(entries: &'e [WorkEntry], sift: &WorkSift) -> (Vec<&'e WorkEntry>, usize) {
    let kind = if WORK_KINDS.contains(&sift.kind.as_str()) { sift.kind.as_str() } else { "all" };
    let ok = stands(sift);
    let mut rows: Vec<&WorkEntry> = entries.iter().filter(|e| (kind == "all" || e.kind == kind) && ok(e)).collect();
    let ends = |e: &WorkEntry| if e.ends.is_finite() && e.ends > 0.0 { e.ends } else { f64::INFINITY };
    let pay = |e: &WorkEntry| if e.pay.is_nan() { 0.0 } else { e.pay };
    // a stable sort keeps the list's order on a tie, as the JS's index tiebreak does
    rows.sort_by(|a, b| {
        b.open.cmp(&a.open).then_with(|| match sift.sort.as_str() {
            "pay" => pay(b).partial_cmp(&pay(a)).unwrap_or(Ordering::Equal),
            "name" => name_order(&a.name, &b.name),
            _ => ends(a).partial_cmp(&ends(b)).unwrap_or(Ordering::Equal),
        })
    });
    let matched = rows.len();
    let shown = if sift.shown.is_finite() && sift.shown.fract() == 0.0 && sift.shown > 0.0 && sift.shown < 9e15 {
        sift.shown as usize
    } else {
        WORK_SHOWN as usize
    };
    rows.truncate(shown);
    (rows, matched)
}

/// `kindCounts(entries, sift)`: how many entries of each kind (and "all") stand under the search and fill switch.
pub fn kind_counts(entries: &[WorkEntry], sift: &WorkSift) -> Vec<(&'static str, usize)> {
    let ok = stands(sift);
    let mut n: Vec<(&'static str, usize)> = std::iter::once("all").chain(WORK_KINDS).map(|k| (k, 0)).collect();
    for e in entries {
        let Some(i) = n.iter().position(|(k, _)| *k == e.kind) else { continue };
        if !ok(e) {
            continue;
        }
        n[i].1 += 1;
        n[0].1 += 1;
    }
    n
}
