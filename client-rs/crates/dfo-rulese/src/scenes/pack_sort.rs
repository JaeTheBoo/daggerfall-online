//! The order one press of Sort puts a list in (`src/ui/packSort.js` sortedItems, sortInPlace): quest items first in
//! their own order, then the pack's pages, rarity high to low, the row's name, value high to low, the list's order;
//! a hole last; each quickslot kind's records dealt back in their old order into the places the sort gave them.
//!
//! A piece's facts (its page, tier, value, horse, quickslot kind and the row's name) are the readers' of other crates
//! (src/ui/packPages.js pageOf, src/systems/loot/lootRarity.js rarityOf, src/systems/item/itemTemplates.js itemValueOf, src/systems/horse/horseCoats.js isHorseItem,
//! src/systems/quickslots.js quickslotKey), handed in as [`SortFacts`].

use std::cmp::Ordering;

/// `SORT_STORE_KINDS`: the side window's lists a Sort is offered on.
pub const SORT_STORE_KINDS: [&str; 3] = ["wagon", "bag", "storage"];

/// What the sort reads of one piece.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SortFacts {
    pub quest: bool,
    /// `PAGE_IDS.indexOf(pageOf(it))`.
    pub page: f64,
    /// `RARITY_ORDER.indexOf(rarityOf(it))`.
    pub rank: f64,
    pub horse: bool,
    /// The row's own name.
    pub name: String,
    /// `itemValueOf(it)`.
    pub value: f64,
    /// `quickslotKey(it)`.
    pub quickslot: Option<String>,
}

struct Key<'a> {
    hole: bool,
    quest: bool,
    page: f64,
    rank: f64,
    name: &'a str,
    value: f64,
    at: usize,
}

fn key_of(it: Option<&SortFacts>, at: usize) -> Key<'_> {
    match it {
        None => Key { hole: true, quest: false, page: 0.0, rank: 0.0, name: "", value: 0.0, at },
        // the horses tie: their order is which one is ridden
        Some(f) => Key {
            hole: false,
            quest: f.quest,
            page: f.page,
            rank: if f.horse { 0.0 } else { f.rank },
            name: if f.horse { "" } else { &f.name },
            value: if f.horse || !f.value.is_finite() { 0.0 } else { f.value },
            at,
        },
    }
}

/// A character's place in the collation, `Intl.Collator(undefined, { sensitivity: 'base' })`'s primary order:
/// spaces, then punctuation and symbols in the root order, then digits, then letters with case and accents set aside.
fn weight(c: char) -> (u8, u32) {
    const PUNCT: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    if c.is_whitespace() {
        return (0, 0);
    }
    if let Some(i) = PUNCT.find(c) {
        return (1, i as u32);
    }
    let base = match c {
        'à'..='å' | 'À'..='Å' => 'a',
        'æ' | 'Æ' => return (4, u32::from('a') * 4 + 3), // a ligature sorts after a, before b
        'ç' | 'Ç' => 'c',
        'è'..='ë' | 'È'..='Ë' => 'e',
        'ì'..='ï' | 'Ì'..='Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò'..='ö' | 'ø' | 'Ò'..='Ö' | 'Ø' => 'o',
        'ù'..='ü' | 'Ù'..='Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => c.to_lowercase().next().unwrap_or(c),
    };
    if base.is_ascii_lowercase() {
        (4, u32::from(base) * 4)
    } else {
        (2, u32::from(base))
    }
}

/// The collator's compare (`numeric: true`): a run of digits weighs as its number among the digits.
/// shortcut: Latin names only (the game's item names); a script past Latin-1 sorts by code point - upgrade to ICU
/// collation if the names are translated.
pub fn collate(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => {
                if p.is_ascii_digit() && q.is_ascii_digit() {
                    let run = |it: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                        let mut s = String::new();
                        while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                            s.push(c);
                            it.next();
                        }
                        s.trim_start_matches('0').to_string()
                    };
                    let (m, n) = (run(&mut x), run(&mut y));
                    let o = m.len().cmp(&n.len()).then_with(|| m.cmp(&n));
                    if o != Ordering::Equal {
                        return o;
                    }
                    continue;
                }
                let dw = |c: char| if c.is_ascii_digit() { (3, 0) } else { weight(c) };
                let o = dw(p).cmp(&dw(q));
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

fn compare(a: &Key, b: &Key) -> Ordering {
    if a.hole != b.hole {
        return if a.hole { Ordering::Greater } else { Ordering::Less };
    }
    if a.quest != b.quest {
        return if a.quest { Ordering::Less } else { Ordering::Greater };
    }
    if a.quest || a.hole {
        return a.at.cmp(&b.at);
    }
    let num = |p: f64, q: f64| p.partial_cmp(&q).unwrap_or(Ordering::Equal);
    num(a.page, b.page)
        .then_with(|| num(b.rank, a.rank))
        .then_with(|| collate(a.name, b.name))
        .then_with(|| num(b.value, a.value))
        .then_with(|| a.at.cmp(&b.at))
}

/// `sortedItems(items)`: the places of `items` in the sort's order (None a hole).
pub fn sorted_order(items: &[Option<SortFacts>]) -> Vec<usize> {
    let mut keyed: Vec<Key> = items.iter().enumerate().map(|(at, it)| key_of(it.as_ref(), at)).collect();
    keyed.sort_by(compare);
    let mut order: Vec<usize> = keyed.iter().map(|k| k.at).collect();
    // each quickslot kind's records dealt back, in their old order, into the places the sort gave them
    let mut kinds: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, &at) in order.iter().enumerate() {
        if let Some(q) = items[at].as_ref().and_then(|f| f.quickslot.as_deref()) {
            match kinds.iter_mut().find(|(k, _)| *k == q) {
                Some((_, places)) => places.push(i),
                None => kinds.push((q, vec![i])),
            }
        }
    }
    for (_, places) in kinds {
        if places.len() < 2 {
            continue;
        }
        let mut old: Vec<usize> = places.iter().map(|&i| order[i]).collect();
        old.sort_unstable();
        for (n, &i) in places.iter().enumerate() {
            order[i] = old[n];
        }
    }
    order
}

/// `sortInPlace(list)`'s answer: whether the sort moves anything. A list under two never moves.
pub fn sort_moves(items: &[Option<SortFacts>]) -> bool {
    items.len() >= 2 && sorted_order(items).iter().enumerate().any(|(i, &at)| at != i)
}
