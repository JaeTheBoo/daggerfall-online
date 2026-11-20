//! The board's news (`src/systems/eventBoard.js` eventAnnouncements, createEventToasts): which rows make a card, and
//! the cards themselves, one event's each.

use serde::Serialize;

use super::kinds::is_single;

/// `EVENT_TOAST_MS`: a card stands this long once shown.
pub const EVENT_TOAST_MS: f64 = 9000.0;
/// `EVENT_NOTE_MIN_MS`: a line joining a card already shown is given at least this long.
pub const EVENT_NOTE_MIN_MS: f64 = 5000.0;
/// `EVENT_TOASTS_SHOWN`: the cards shown at once.
pub const EVENT_TOASTS_SHOWN: usize = 1;
/// `EVENT_TOASTS_KEPT`: the cards kept waiting at most.
pub const EVENT_TOASTS_KEPT: usize = 6;
/// `EVENT_TOAST_NOTES`: a card's notes at most.
pub const EVENT_TOAST_NOTES: usize = 3;
/// `EVENT_NOTE_SAME_MS`: a note said again within this long is the same note.
pub const EVENT_NOTE_SAME_MS: f64 = 60_000.0;
/// `EVENT_SEED_GRACE_MS`: a row that came onto the board this long before the board first read the world is news.
pub const EVENT_SEED_GRACE_MS: f64 = 5000.0;

/// What `eventAnnouncements` reads of a board row.
#[derive(Debug, Clone, PartialEq)]
pub struct AnnounceRow {
    pub id: String,
    pub kind: String,
    pub live: bool,
    /// When it came onto the board by its own law; NaN where unknown.
    pub since: f64,
    pub announce: bool,
}

/// A card's ask: an event come onto the board (`soon`) or begun (`begun`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Announcement {
    pub id: String,
    pub kind: String,
    pub phase: &'static str,
}

/// `eventAnnouncements(rows, seen, watchFrom, shown)`. `seen` is the caller's row id -> live, kept across reads, in
/// the order ids were first seen (a `Vec` keeps the JS Map's order for the let-go pass).
pub fn event_announcements(
    rows: &[AnnounceRow],
    seen: &mut Vec<(String, bool)>,
    watch_from: Option<f64>,
    shown: &dyn Fn(&str) -> bool,
) -> Vec<Announcement> {
    let mut out = Vec::new();
    let watching = watch_from.is_some_and(f64::is_finite);
    let from = watch_from.unwrap_or(f64::NAN);
    for r in rows {
        let was = seen.iter().position(|(id, _)| *id == r.id).map(|i| {
            let w = seen[i].1;
            seen[i].1 = r.live;
            w
        });
        if was.is_none() {
            seen.push((r.id.clone(), r.live));
        }
        if !watching || !r.announce || !shown(&r.kind) {
            continue;
        }
        match was {
            None => {
                if r.since.is_finite() && r.since >= from - EVENT_SEED_GRACE_MS {
                    let phase = if r.live { "begun" } else { "soon" };
                    out.push(Announcement { id: r.id.clone(), kind: r.kind.clone(), phase });
                }
            }
            Some(false) if r.live => out.push(Announcement { id: r.id.clone(), kind: r.kind.clone(), phase: "begun" }),
            _ => {}
        }
    }
    seen.retain(|(id, _)| rows.iter().any(|r| r.id == *id));
    out
}

/// One card: an event's announcement and its lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Card {
    pub key: u64,
    pub kind: String,
    pub id: Option<String>,
    pub phase: Option<String>,
    pub notes: Vec<String>,
    pub age: f64,
}

/// `createEventToasts`: the cards, in the order they came, `shown` at a time, each for `life_ms` of shown time.
#[derive(Debug, Clone)]
pub struct EventToasts {
    life_ms: f64,
    shown: usize,
    kept: usize,
    notes: usize,
    list: Vec<Card>,
    next_key: u64,
    /// Note text -> when it was last taken, in the order first taken.
    said: Vec<(String, f64)>,
}

impl Default for EventToasts {
    fn default() -> Self {
        Self::new(EVENT_TOAST_MS, EVENT_TOASTS_SHOWN, EVENT_TOASTS_KEPT, EVENT_TOAST_NOTES)
    }
}

impl EventToasts {
    pub fn new(life_ms: f64, shown: usize, kept: usize, notes: usize) -> Self {
        Self { life_ms, shown, kept, notes, list: Vec::new(), next_key: 1, said: Vec::new() }
    }

    fn make(&mut self, kind: &str, id: Option<String>, phase: Option<String>, note: Option<String>) -> u64 {
        let key = self.next_key;
        self.next_key += 1;
        self.list.push(Card { key, kind: kind.into(), id, phase, notes: note.into_iter().collect(), age: 0.0 });
        // past the kept, a waiting card goes (a shown one finishes its time): the oldest bare one, else the oldest
        while self.list.len() > self.shown.max(self.kept) {
            let at = (self.shown..self.list.len()).find(|&i| self.list[i].notes.is_empty()).unwrap_or(self.shown);
            self.list.remove(at);
        }
        key
    }

    /// An announcement: joins its event's card, or a card of a single kind that is only that kind's lines; else a
    /// card of its own. Answers the card's key.
    pub fn announce(&mut self, id: &str, kind: &str, phase: &str) -> u64 {
        let found = self.list.iter().position(|x| x.id.as_deref() == Some(id)).or_else(|| {
            if is_single(kind) {
                self.list.iter().position(|x| x.kind == kind && x.id.is_none())
            } else {
                None
            }
        });
        if let Some(i) = found {
            let c = &mut self.list[i];
            c.id = Some(id.into());
            c.phase = Some(phase.into());
            return c.key;
        }
        self.make(kind, Some(id.into()), Some(phase.into()), None)
    }

    /// An event's line (`note(kind, text, nowMs, id)`): none for an empty line or the same line again too soon.
    pub fn note(&mut self, kind: &str, text: &str, now_ms: f64, id: Option<&str>) -> Option<u64> {
        let s = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
        if s.is_empty() {
            return None;
        }
        if let Some((_, last)) = self.said.iter().find(|(t, _)| t == s) {
            if last.is_finite() && now_ms - last < EVENT_NOTE_SAME_MS {
                return None;
            }
        }
        match self.said.iter_mut().find(|(t, _)| t == s) {
            Some(slot) => slot.1 = now_ms,
            None => self.said.push((s.into(), now_ms)),
        }
        self.said.retain(|(_, at)| !(now_ms - at >= EVENT_NOTE_SAME_MS));
        // an empty id matches as none, but a card made with it keeps it (the JS's falsy test)
        let want = id.filter(|i| !i.is_empty());
        let single = is_single(kind);
        let mine = |x: &Card| {
            x.notes.len() < self.notes
                && match want {
                    Some(i) => x.id.as_deref() == Some(i),
                    None => single && x.kind == kind,
                }
        };
        if let Some(i) = self.list.iter().position(mine) {
            let (shown, life) = (i < self.shown, self.life_ms);
            let c = &mut self.list[i];
            if !c.notes.iter().any(|n| n == s) {
                c.notes.push(s.into());
            }
            if shown {
                c.age = c.age.min((life - EVENT_NOTE_MIN_MS).max(0.0));
            }
            return Some(c.key);
        }
        Some(self.make(kind, id.map(String::from), None, Some(s.into())))
    }

    /// Ages the cards shown by `dt_ms` (negative or NaN counts as 0); a card past its life goes.
    pub fn step(&mut self, dt_ms: f64) {
        let d = if dt_ms.is_nan() { 0.0 } else { dt_ms.max(0.0) };
        let n = self.shown.min(self.list.len());
        for c in &mut self.list[..n] {
            c.age += d;
        }
        let life = self.life_ms;
        self.list.retain(|c| c.age < life);
    }

    /// The card `key` taken whole.
    pub fn take(&mut self, key: u64) {
        self.list.retain(|c| c.key != key);
    }

    /// Every card of a kind let go.
    pub fn drop_kind(&mut self, kind: &str) {
        self.list.retain(|c| c.kind != kind);
    }

    /// The shown cards, oldest first.
    pub fn cards(&self) -> &[Card] {
        &self.list[..self.shown.min(self.list.len())]
    }

    /// How many cards wait.
    pub fn waiting(&self) -> usize {
        self.list.len().saturating_sub(self.shown)
    }

    pub fn clear(&mut self) {
        self.list.clear();
        self.said.clear();
    }
}
