//! The chronicle, ported from `src/ui/enhanced/enhancedChronicle.js` (layout from ENHANCED_CSS's `.cr-shell`,
//! `.px-journal`, `.px-qrail` and `.sb-top` rules): one window over the things written down about you - quests,
//! notes, messages, history, and the people who know you where the host hands their page over. A rail of sections
//! with counts on the left; the chosen one on the right, its entries as cards that fold to their heads.
//!
//! The model (`chronicleModel`) walks the quest machine, the notebook and the living world; the app builds the
//! entries and hands every press back as a request. Departures: the detail column starts at `first` instead of
//! scrolling; the deadlines are words the app rewrites each second; an entry's own presses (Share, Abandon, Show on
//! the map, Track) come in as `EntryAction`s the app words, since their arms and refusals are the systems'.

use std::collections::BTreeSet;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{diamond, ink_of, GOLD, QUIET};
use crate::tones::{c, tokens};

/// `CHRONICLE_SECTIONS`.
pub const CHRONICLE_SECTIONS: [(&str, &str); 4] =
    [("quests", "Quests"), ("notes", "Notes"), ("messages", "Messages"), ("history", "History")];
/// `PEOPLE_SECTION`.
pub const PEOPLE_SECTION: (&str, &str) = ("people", "People");

/// `chronicleSections`: the four, and People where the host hands their page over.
pub fn chronicle_sections(people: bool) -> Vec<(&'static str, &'static str)> {
    let mut v = CHRONICLE_SECTIONS.to_vec();
    if people {
        v.push(PEOPLE_SECTION);
    }
    v
}

/// A notebook text token: its formatting and words.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub formatting: String,
    pub text: String,
}

fn kept(tokens: &[Token]) -> impl Iterator<Item = &Token> {
    tokens.iter().filter(|t| matches!(t.formatting.as_str(), "text" | "newline" | "highlight" | "question" | "answer"))
}

/// `chronicleLines`: the flat lines.
pub fn chronicle_lines(tokens: &[Token]) -> Vec<String> {
    kept(tokens).map(|t| t.text.clone()).collect()
}

/// `chronicleEntry`: a leading highlight is the head, the rest (non-empty) the body.
pub fn chronicle_entry(tokens: &[Token]) -> (Option<String>, Vec<String>) {
    let k: Vec<&Token> = kept(tokens).collect();
    let head = k.first().filter(|t| t.formatting == "highlight").map(|t| t.text.clone());
    let skip = head.is_some() as usize;
    (head, k[skip..].iter().map(|t| t.text.clone()).filter(|l| !l.is_empty()).collect())
}

/// `foldKey`.
pub fn fold_key(sec: &str, index: usize) -> String {
    format!("{sec}:{index}")
}

/// `isFolded`.
pub fn is_folded(store: &BTreeSet<String>, sec: &str, index: usize) -> bool {
    store.contains(&fold_key(sec, index))
}

/// `toggleFold`.
pub fn toggle_fold(store: &mut BTreeSet<String>, sec: &str, index: usize) {
    let k = fold_key(sec, index);
    if !store.remove(&k) {
        store.insert(k);
    }
}

/// `allFolded`: every card shut (an empty section is not).
pub fn all_folded(store: &BTreeSet<String>, sec: &str, count: usize) -> bool {
    count > 0 && (0..count).all(|i| store.contains(&fold_key(sec, i)))
}

/// `setSectionFold`.
pub fn set_section_fold(store: &mut BTreeSet<String>, sec: &str, count: usize, shut: bool) {
    for i in 0..count {
        if shut {
            store.insert(fold_key(sec, i));
        } else {
            store.remove(&fold_key(sec, i));
        }
    }
}

/// A press on one entry the app words (Share, Abandon, Click again, Show on the map, Track).
#[derive(Debug, Clone, PartialEq)]
pub struct EntryAction {
    pub label: String,
    /// What the app does with it, by its own name ("share", "abandon", "show", "track"...).
    pub act: String,
}

/// One card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChronEntry {
    pub head: Option<String>,
    pub body: Vec<String>,
    /// The notebook index (a note's remove acts on it).
    pub index: usize,
    /// Where a quest points now, and its note.
    pub place: Option<String>,
    pub place_note: Option<String>,
    /// A running deadline, in words.
    pub clock: Option<String>,
    pub actions: Vec<EntryAction>,
    /// Chips beside the head (a person's town and company).
    pub chips: Vec<String>,
}

/// One group of cards under a chip (the People section: friends, enemies, known, companies).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChronGroup {
    pub chip: Option<String>,
    pub entries: Vec<ChronEntry>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChronicleData {
    /// The character's name, under the window's.
    pub name: Option<String>,
    pub people: bool,
    pub section: String,
    /// The count beside each section, in `chronicle_sections` order.
    pub counts: Vec<usize>,
    /// The chosen section's cards.
    pub groups: Vec<ChronGroup>,
    /// History's chips (race and class, level) and its prose.
    pub history_chips: Vec<String>,
    /// The section's own empty words, when it has nothing.
    pub empty: Option<String>,
    /// The note being written (Notes only; None hides the compose line).
    pub draft: Option<String>,
    /// The last Abandon's word, above the quests.
    pub word: String,
    pub folded: BTreeSet<String>,
    /// The first card shown.
    pub first: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChronicleRequest {
    Close,
    Section(&'static str),
    Fold(usize),
    /// Fold or open every card of the section.
    FoldAll(bool),
    /// Add the draft as a note.
    Add,
    /// The compose line pressed: the field takes the keys.
    FocusDraft,
    /// Remove the note at this notebook index.
    Remove(usize),
    /// An entry's own press: the entry's card position and the action's name.
    Entry(usize, String),
}

/// The window's keys: up and down walk the sections; Escape (back) and the LogBook key close it.
pub fn key(code: &str, d: &ChronicleData, log_book: bool) -> Option<ChronicleRequest> {
    let list = chronicle_sections(d.people);
    match code {
        "ArrowUp" | "ArrowDown" => {
            let n = list.len();
            let i = list.iter().position(|(id, _)| *id == d.section).unwrap_or(0);
            let j = if code == "ArrowDown" { (i + 1) % n } else { (i + n - 1) % n };
            Some(ChronicleRequest::Section(list[j].0))
        }
        "Escape" => Some(ChronicleRequest::Close),
        _ if log_book => Some(ChronicleRequest::Close),
        _ => None,
    }
}

pub fn sheet(v: &View, d: &ChronicleData) -> Sheet<ChronicleRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let w = 920f64.min(v.w * 0.94).floor();
    let h = 620f64.min(v.h * 0.86).floor();
    s.fill(v.screen(), c("rgba(5,6,8,0.5)"));
    let win = v.screen().centre(w, h);
    s.boxed(win, Role::Window, Look::REST);
    // ── the head: the name centred, Close at the right
    let head_h = 16.0 + lb + if d.name.is_some() { 6.0 + ls } else { 0.0 } + 12.0;
    let (head, body) = win.cut_top(head_h);
    s.boxed(head, Role::Header, Look::REST);
    let cx = head.x + head.w / 2.0;
    s.text(cx, head.y + 14.0, "CHRONICLE", Face::Body, k.brass(), Align::Centre);
    if let Some(n) = &d.name {
        s.text(cx, head.y + 14.0 + lb + 6.0, n.clone(), Face::Small, ink_of(v, QUIET), Align::Centre);
    }
    let cw = v.measure.width(Face::Body, "CLOSE") + 32.0;
    s.button(
        v,
        Rect::new(head.right() - 14.0 - cw, head.y + (head_h - 36.0) / 2.0, cw, 36.0),
        "CLOSE",
        Role::Button,
        Look::REST,
        ChronicleRequest::Close,
    );
    // ── the rail and the detail (stacked on a phone)
    let body = body.inset(14.0);
    let phone = v.w <= 720.0;
    let sections = chronicle_sections(d.people);
    let (rail, detail) = if phone {
        let rh = (sections.len() as f64 * 34.0).min(body.h * 0.32);
        let (r, rest) = body.cut_top(rh);
        (r, Rect::new(rest.x, rest.y + 10.0, rest.w, rest.h - 10.0))
    } else {
        let (r, rest) = body.cut_left(240.0);
        s.fill(Rect::new(r.right() - 2.0, r.y, 2.0, r.h), c("rgba(125,116,96,0.45)"));
        (r, Rect::new(rest.x + 22.0, rest.y + 4.0, rest.w - 28.0, rest.h - 8.0))
    };
    let row_h = if phone { rail.h / sections.len() as f64 } else { 40.0 };
    for (i, (id, label)) in sections.iter().enumerate() {
        let r = Rect::new(rail.x, rail.y + i as f64 * row_h, rail.w - if phone { 0.0 } else { 12.0 }, row_h);
        let on = *id == d.section;
        let lit = on || r.contains(v.pointer.x, v.pointer.y);
        if lit {
            diamond(&mut s, r.x + 10.0, r.y + row_h / 2.0, 8.0, c(GOLD));
        }
        let ty = (r.y + (row_h - lb) / 2.0 + 2.0).floor();
        s.text(r.x + 24.0, ty, label.to_uppercase(), Face::Body, if lit { k.gold() } else { k.body() }, Align::Left);
        let n = d.counts.get(i).copied().unwrap_or(0);
        s.text(r.right() - 6.0, ty, n.to_string(), Face::Body, ink_of(v, tokens::BRASS), Align::Right);
        s.hit(r, ChronicleRequest::Section(id));
    }
    // ── the detail: the wing title, then the cards
    let label = sections.iter().find(|(id, _)| *id == d.section).map_or("", |(_, l)| *l);
    let mut y = detail.y;
    let tw = v.measure.width(Face::Body, &label.to_uppercase());
    let tcx = detail.x + detail.w / 2.0;
    s.text(tcx, y, label.to_uppercase(), Face::Body, k.brass(), Align::Centre);
    let wing = c("rgba(192,138,62,0.45)");
    s.fill(Rect::new(detail.x, y + lb / 2.0, (detail.w - tw) / 2.0 - 12.0, 1.0), wing);
    s.fill(Rect::new(tcx + tw / 2.0 + 12.0, y + lb / 2.0, (detail.w - tw) / 2.0 - 12.0, 1.0), wing);
    y += lb + 12.0;
    if !d.history_chips.is_empty() {
        let mut x = detail.x;
        for chip in &d.history_chips {
            let cw = v.measure.width(Face::Small, chip) + 24.0;
            let r = Rect::new(x, y, cw, ls + 10.0);
            s.boxed(r, Role::Chip, Look::REST);
            s.label(v, r, chip, Face::Small, k.dim());
            x += cw + 8.0;
        }
        y += ls + 20.0;
    }
    if let Some(draft) = &d.draft {
        let aw = v.measure.width(Face::Body, "ADD") + 32.0;
        let field = Rect::new(detail.x, y, detail.w - aw - 8.0, 36.0);
        s.boxed(field, Role::Input, Look { focus: true, ..Look::REST });
        let shown = if draft.is_empty() { ("Write a note...", ink_of(v, QUIET)) } else { (draft.as_str(), k.body()) };
        s.text(field.x + 10.0, field.y + (36.0 - lb) / 2.0 + 2.0, shown.0, Face::Body, shown.1, Align::Left);
        s.hit(field, ChronicleRequest::FocusDraft);
        s.button(
            v,
            Rect::new(field.right() + 8.0, y, aw, 36.0),
            "ADD",
            Role::Primary,
            Look::disabled(draft.trim().is_empty()),
            ChronicleRequest::Add,
        );
        y += 48.0;
    }
    if !d.word.is_empty() {
        y += s.para(v, Rect::new(detail.x, y, detail.w, 0.0), &d.word, Face::Small, k.dim()) + 8.0;
    }
    let total: usize = d.groups.iter().map(|g| g.entries.len()).sum();
    if total == 0 {
        if let Some(e) = &d.empty {
            s.text(detail.x, y, e.clone(), Face::Body, k.dim(), Align::Left);
        }
        return s;
    }
    if d.section != "history" && d.section != "people" && total > 1 {
        let shut = all_folded(&d.folded, &d.section, total);
        let word = if shut { "Expand all" } else { "Collapse all" };
        let r = Rect::new(detail.x, y, detail.w, 28.0);
        let ink = if r.contains(v.pointer.x, v.pointer.y) { k.gold() } else { k.dim() };
        s.text(detail.x, y + 6.0, word.to_uppercase(), Face::Small, ink, Align::Left);
        s.hit(
            Rect::new(detail.x, y, v.measure.width(Face::Small, word) + 40.0, 28.0),
            ChronicleRequest::FoldAll(!shut),
        );
        y += 32.0;
    }
    let card_w = detail.w.min(66.0 * v.measure.width(Face::Body, "n"));
    let mut at = 0usize;
    'groups: for g in &d.groups {
        if let Some(chip) = &g.chip {
            let cw = v.measure.width(Face::Small, chip) + 24.0;
            let r = Rect::new(detail.x, y, cw, ls + 10.0);
            if r.bottom() > detail.bottom() {
                break;
            }
            s.boxed(r, Role::Chip, Look::REST);
            s.label(v, r, chip, Face::Small, k.dim());
            y += ls + 20.0;
        }
        for e in &g.entries {
            let i = at;
            at += 1;
            if i < d.first {
                continue;
            }
            let shut = is_folded(&d.folded, &d.section, i);
            let inner = card_w - 32.0;
            let body_lines: Vec<String> =
                if shut { vec![] } else { e.body.iter().flat_map(|l| v.measure.wrap(Face::Body, l, inner)).collect() };
            let extra = (e.place.is_some() || e.clock.is_some()) as usize as f64 * (lb + 6.0);
            let h = 12.0 + lb.max(28.0) + 8.0 + if shut { 0.0 } else { extra + body_lines.len() as f64 * lb } + 10.0;
            let card = Rect::new(detail.x, y, card_w, h);
            if card.bottom() > detail.bottom() {
                break 'groups;
            }
            s.boxed(card, Role::Panel, Look::REST);
            let hy = card.y + 12.0;
            let mut ax = card.right() - 16.0;
            for a in e.actions.iter().rev() {
                let aw = v.measure.width(Face::Small, &a.label.to_uppercase()) + 16.0;
                ax -= aw;
                let r = Rect::new(ax, hy, aw, 28.0);
                s.boxed(r, Role::Button, v.look_at(r));
                s.label(v, r, &a.label.to_uppercase(), Face::Small, k.ink(Role::Button, v.look_at(r)));
                s.hit(r, ChronicleRequest::Entry(i, a.act.clone()));
                ax -= 6.0;
            }
            if d.section == "notes" && d.draft.is_some() {
                let r = Rect::new(ax - 28.0, hy, 28.0, 28.0);
                s.button(v, r, "\u{00d7}", Role::Button, Look::REST, ChronicleRequest::Remove(e.index));
                ax = r.x - 6.0;
            }
            let fold = Rect::new(card.x + 16.0, hy, (ax - card.x - 22.0).max(0.0), 28.0);
            let caret = if shut { ">" } else { "v" };
            s.text(fold.x, hy + 6.0, caret, Face::Small, ink_of(v, QUIET), Align::Left);
            let when = e.head.clone().unwrap_or_default();
            let over = fold.contains(v.pointer.x, v.pointer.y);
            s.text(
                fold.x + 16.0,
                hy + 6.0,
                when.to_uppercase(),
                Face::Small,
                if over { k.gold() } else { ink_of(v, tokens::BRASS) },
                Align::Left,
            );
            let mut cx = fold.x + 16.0 + v.measure.width(Face::Small, &when.to_uppercase()) + 12.0;
            for chip in &e.chips {
                let cw = v.measure.width(Face::Small, chip) + 16.0;
                let r = Rect::new(cx, hy + 2.0, cw, ls + 8.0);
                s.boxed(r, Role::Chip, Look::REST);
                s.label(v, r, chip, Face::Small, k.dim());
                cx += cw + 6.0;
            }
            if d.section != "people" {
                s.hit(fold, ChronicleRequest::Fold(i));
            }
            let mut by = hy + lb.max(28.0) + 8.0;
            s.fill(Rect::new(card.x + 16.0, by - 4.0, inner, 1.0), c("rgba(125,116,96,0.3)"));
            if !shut {
                if let Some(p) = &e.place {
                    let note = e.place_note.as_deref().map_or(String::new(), |n| format!("  {n}"));
                    s.text(card.x + 16.0, by, format!("{p}{note}"), Face::Body, ink_of(v, "#e8c170"), Align::Left);
                }
                if let Some(t) = &e.clock {
                    s.text(card.right() - 16.0, by, t.clone(), Face::Body, ink_of(v, "#e9a06a"), Align::Right);
                }
                by += extra;
                for l in body_lines {
                    s.text(card.x + 16.0, by, l, Face::Body, ink_of(v, "#d8cfae"), Align::Left);
                    by += lb;
                }
            }
            y += h + 14.0;
        }
    }
    s
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn sample() -> ChronicleData {
        let entry = |i: usize, head: &str| ChronEntry {
            head: Some(head.into()),
            body: vec!["Lady Brisienna asks you to meet her at the Rusty Relic.".into()],
            index: i,
            place: (i == 0).then(|| "Daggerfall".into()),
            clock: (i == 0).then(|| "2 days left".into()),
            actions: vec![EntryAction { label: "Share".into(), act: "share".into() }],
            ..ChronEntry::default()
        };
        let mut folded = BTreeSet::new();
        folded.insert(fold_key("quests", 1));
        ChronicleData {
            name: Some("Ysolde".into()),
            people: true,
            section: "quests".into(),
            counts: vec![3, 1, 4, 6, 2],
            groups: vec![ChronGroup {
                chip: None,
                entries: vec![entry(0, "The Lady's Letter"), entry(1, "A Courier"), entry(2, "Old Debts")],
            }],
            folded,
            ..ChronicleData::default()
        }
    }

    #[test]
    fn folds() {
        let mut st = BTreeSet::new();
        toggle_fold(&mut st, "notes", 2);
        assert!(is_folded(&st, "notes", 2));
        assert!(!all_folded(&st, "notes", 3));
        set_section_fold(&mut st, "notes", 3, true);
        assert!(all_folded(&st, "notes", 3));
        assert!(!all_folded(&st, "notes", 0));
        toggle_fold(&mut st, "notes", 2);
        assert!(!is_folded(&st, "notes", 2));
        let tok = |f: &str, t: &str| Token { formatting: f.into(), text: t.into() };
        let (h, b) = chronicle_entry(&[
            tok("highlight", "4 Morning Star"),
            tok("center", ""),
            tok("text", "Met a guard."),
            tok("newline", ""),
        ]);
        assert_eq!(h.as_deref(), Some("4 Morning Star"));
        assert_eq!(b, ["Met a guard."]);
        assert_eq!(chronicle_entry(&[tok("center", ""), tok("text", "A message.")]).0, None);
    }

    #[test]
    fn rail_cards_and_keys() {
        let d = sample();
        for v in views() {
            let s = sheet(&v, &d);
            assert!(inside(&v, &s));
            let hits = s.hits();
            assert!(hits.iter().any(|(_, r)| *r == ChronicleRequest::Section("people")));
            assert!(hits.iter().any(|(_, r)| *r == ChronicleRequest::Fold(0)));
            assert!(hits.iter().any(|(_, r)| *r == ChronicleRequest::Close));
        }
        assert_eq!(key("ArrowUp", &d, false), Some(ChronicleRequest::Section("people")));
        assert_eq!(key("KeyL", &d, true), Some(ChronicleRequest::Close));
    }
}
