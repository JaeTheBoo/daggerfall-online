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

/// `localeCompare` in English for names: case and accents ignored first, then lower case before upper.
// shortcut: a primary-strength fold, not ICU's full collation; upgrade if names with punctuation sort differently
fn name_order(a: &str, b: &str) -> Ordering {
    let fold = |s: &str| s.chars().flat_map(char::to_lowercase).collect::<String>();
    fold(a).cmp(&fold(b)).then_with(|| b.cmp(a))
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
