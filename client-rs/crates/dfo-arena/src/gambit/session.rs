//! A game against a tavern regular (`src/systems/gambit/gambitTableSession.js`): the session on the caller's clock,
//! the stake's settlement, the regular's night book, the crowns; and the regulars' order at a table
//! (`src/scenes/gambitTableGame.js` `regularCrown`, `gambitRegulars`).

use super::js::{from_entries, js_set, JsObj, OrderedJson, MAX_SAFE};
use super::law::{finish_turn, gambit_act, GambitState, Step};
use super::patrons::{deal_regular, regular_step, tier_for, GambitTier, GAMBIT_TIERS};
use super::table::GAMBIT_TURN_END_MS;
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{json, Value};
use std::cell::RefCell;

/// `GAMBIT_REGULAR_PAUSE_MS`: the regular's pause before each action.
pub const GAMBIT_REGULAR_PAUSE_MS: f64 = 1200.0;
/// `GAMBIT_RESULT_MS`: the result is shown this long after the game is decided.
pub const GAMBIT_RESULT_MS: f64 = 1300.0;
/// `GAMBIT_STAKE_MULTS`: the tier's least stake times one of these.
pub const GAMBIT_STAKE_MULTS: [f64; 3] = [1.0, 2.0, 5.0];
/// `GAMBIT_WIN_PAYS`.
pub const GAMBIT_WIN_PAYS: i64 = 2;
/// `GAMBIT_NIGHT_MULT`.
pub const GAMBIT_NIGHT_MULT: i64 = 15;
/// `GAMBIT_PURSES_BOOK_MAX`.
pub const GAMBIT_PURSES_BOOK_MAX: usize = 24;
/// `GAMBIT_PURSES_NAMES_MAX`.
pub const GAMBIT_PURSES_NAMES_MAX: usize = 6;
/// `GAMBIT_LOG_MAX`.
pub const GAMBIT_LOG_MAX: usize = 12;

// shortcut: private copy of src/render/cardFaces.js SUIT_CROWNS' crowns, lowercased (owned by module card), dedupe at merge.
/// `GAMBIT_CROWNS`: the crowns a king is chosen from, in the Bay deck's suit order.
pub const GAMBIT_CROWNS: [&str; 4] = ["orsinium", "sentinel", "wayrest", "daggerfall"];
/// `GAMBIT_CROWN_FIRST`.
pub const GAMBIT_CROWN_FIRST: &str = "daggerfall";

/// `crownIndex(key)`: a crown's index, Daggerfall's for a key it does not hold.
pub fn crown_index(key: Option<&str>) -> usize {
    key.and_then(|k| GAMBIT_CROWNS.iter().position(|c| *c == k)).unwrap_or(3)
}
/// `gambitCrownRestore(v)`: the crown as the save keeps it.
pub fn gambit_crown_restore(key: Option<&str>) -> &'static str {
    GAMBIT_CROWNS[crown_index(key)]
}
/// `stakeOf(tier, mult)`: the tier's least stake times the pick, or 0.
pub fn stake_of(tier: &GambitTier, mult: f64) -> f64 {
    if GAMBIT_STAKE_MULTS.contains(&mult) {
        tier.stake as f64 * mult
    } else {
        0.0
    }
}

/// `regularCrown(seed, mine)` (src/scenes/gambitTableGame.js): the regular's seed's crown, the next round when it is the player's.
pub fn regular_crown(seed: i64, mine: &str) -> &'static str {
    let i = (seed as u32 % GAMBIT_CROWNS.len() as u32) as usize;
    GAMBIT_CROWNS[if GAMBIT_CROWNS[i] == mine { (i + 1) % GAMBIT_CROWNS.len() } else { i }]
}

/// A regular in a free chair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegularChair {
    /// The name.
    pub name: String,
    /// The seed.
    pub seed: i64,
    /// The chair.
    pub chair: i64,
}

/// `gambitRegulars(regulars)` (src/scenes/gambitTableGame.js): each regular at its tier, in tier order, then by chair.
pub fn gambit_regulars(regulars: &[RegularChair]) -> Vec<(RegularChair, &'static GambitTier)> {
    let mut out: Vec<_> = regulars.iter().map(|r| (r.clone(), tier_for(r.seed))).collect();
    let rank = |t: &GambitTier| GAMBIT_TIERS.iter().position(|x| x.key == t.key).unwrap_or(0);
    out.sort_by(|a, b| rank(a.1).cmp(&rank(b.1)).then(a.0.chair.cmp(&b.0.chair)));
    out
}

/// How a session's game was decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionOver {
    /// The winner (0 the player), or None for no game.
    pub winner: Option<i64>,
    /// 'king', 'forfeit' or 'void'.
    pub by: &'static str,
}

/// What the gold does once decided: `pay` the table hands the player, `net` the regular paid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    /// The gold handed the player.
    pub pay: i64,
    /// The regular's net payout.
    pub net: i64,
}

/// `GambitTableSession`: a game against a regular, clocked by the `now` it is handed.
pub struct GambitTableSession {
    /// The regular's name.
    pub name: String,
    /// The regular's seed.
    pub seed: i64,
    /// The regular's tier.
    pub tier: GambitTier,
    /// The stake put down.
    pub stake: i64,
    rand32: Box<dyn FnMut() -> f64>,
    events: Vec<Value>,
    end_at: Option<f64>,
    act_at: Option<f64>,
    result_at: Option<f64>,
    /// Whether the result was shown.
    pub shown: bool,
    /// The game decided.
    pub over: Option<SessionOver>,
    /// The game.
    pub state: Option<GambitState>,
}

impl GambitTableSession {
    /// `new GambitTableSession({army, regular, stake, rand32, now})`: dealt now, or over at once ('void') when the law
    /// deals none.
    // CLIENT-DECIDES: the board, the regular's army and every roll, offline.
    pub fn new(
        army: &[i64],
        name: &str,
        seed: i64,
        tier: GambitTier,
        stake: f64,
        mut rand32: Box<dyn FnMut() -> f64>,
        now: f64,
    ) -> Self {
        let state = deal_regular(army, &tier, &mut *rand32);
        let mut s = GambitTableSession {
            name: name.to_owned(),
            seed,
            tier,
            stake: if stake.fract() == 0.0 && stake > 0.0 && stake <= MAX_SAFE { stake as i64 } else { 0 },
            rand32,
            events: Vec::new(),
            end_at: None,
            act_at: None,
            result_at: None,
            shown: false,
            over: None,
            state,
        };
        match &s.state {
            None => {
                s.over = Some(SessionOver { winner: None, by: "void" });
                s.shown = true;
            }
            Some(st) => {
                let e = json!({ "t": "game", "layout": st.layout, "stake": s.stake });
                s.say(e, now);
            }
        }
        s
    }

    fn say(&mut self, mut e: Value, now: f64) {
        if let Some(o) = e.as_object_mut() {
            o.insert("at".into(), super::js::number(now));
        }
        self.events.push(e);
    }

    fn apply(&mut self, state: GambitState, events: Vec<super::law::GambitEvent>, now: f64) {
        for e in events {
            self.say(serde_json::to_value(e).unwrap_or(Value::Null), now);
        }
        let over = state.over;
        let ending = state.ending;
        self.state = Some(state);
        if let Some(o) = over {
            self.decide(Some(o.winner), "king", now);
        } else if ending {
            self.end_at = Some(now + GAMBIT_TURN_END_MS);
            self.act_at = None;
        }
    }

    fn decide(&mut self, winner: Option<i64>, by: &'static str, now: f64) {
        if self.over.is_some() {
            return;
        }
        self.over = Some(SessionOver { winner, by });
        self.end_at = None;
        self.act_at = None;
        self.result_at = Some(now + GAMBIT_RESULT_MS);
        self.say(json!({ "t": "decided", "winner": winner, "by": by }), now);
    }

    /// `act(cmd, now)`: the player's command (side 0) - None, or the law's refusal word.
    pub fn act(&mut self, cmd: &Value, now: f64) -> Option<&'static str> {
        let Some(st) = self.state.as_ref().filter(|_| self.over.is_none()) else { return Some("over") };
        match gambit_act(st, 0, cmd, &mut *self.rand32) {
            Step::Refused(no) => {
                if no == "rand" {
                    self.decide(None, "void", now);
                }
                Some(no)
            }
            Step::Taken { state, events } => {
                self.apply(state, events, now);
                None
            }
        }
    }

    /// `tick(now)`: a turn ending ends after its beat; on the regular's turn the regular acts, a pause before each.
    pub fn tick(&mut self, now: f64) {
        if let Some(over) = self.over {
            if !self.shown && self.result_at.is_some_and(|at| now >= at) {
                self.shown = true;
                self.say(json!({ "t": "result", "winner": over.winner, "by": over.by }), now);
            }
            return;
        }
        let Some(st) = self.state.clone() else { return };
        if self.end_at.is_some_and(|at| now >= at) {
            self.end_at = None;
            match finish_turn(&st, &mut *self.rand32) {
                Step::Refused(_) => self.decide(None, "void", now),
                Step::Taken { state, events } => {
                    self.apply(state, events, now);
                    if self.over.is_none() && self.state.as_ref().is_some_and(|s| s.turn == 1) {
                        self.act_at = Some(now + GAMBIT_REGULAR_PAUSE_MS);
                    }
                }
            }
            return;
        }
        if st.turn != 1 || st.ending || !self.act_at.is_some_and(|at| now >= at) {
            return;
        }
        let cell = RefCell::new(&mut self.rand32);
        let mut ai = || (cell.borrow_mut())();
        let mut game = || (cell.borrow_mut())();
        let step = regular_step(&st, 1, &self.tier, &mut ai, &mut game);
        match step {
            None => self.decide(None, "void", now),
            Some(step) => {
                self.apply(step.state, step.events, now);
                if self.over.is_none() && self.state.as_ref().is_some_and(|s| !s.ending) {
                    self.act_at = Some(now + GAMBIT_REGULAR_PAUSE_MS);
                }
            }
        }
    }

    /// `forfeit(now)`: the player forfeits; the regular wins.
    pub fn forfeit(&mut self, now: f64) {
        if self.over.is_some() || self.state.is_none() {
            return;
        }
        self.say(json!({ "t": "forfeit", "side": 0 }), now);
        self.decide(Some(1), "forfeit", now);
    }

    /// `playing()`: dealt and undecided.
    pub fn playing(&self) -> bool {
        self.state.is_some() && self.over.is_none()
    }
    /// `turnOf()`: whose turn, while playing.
    pub fn turn_of(&self) -> Option<i64> {
        if self.playing() {
            self.state.as_ref().map(|s| s.turn)
        } else {
            None
        }
    }

    /// `settlement()`: what the gold does once decided, None while undecided.
    // CLIENT-DECIDES: the stake's payout and the regular's book, from a game the client played.
    pub fn settlement(&self) -> Option<Settlement> {
        let over = self.over?;
        Some(match over.winner {
            None => Settlement { pay: self.stake, net: 0 },
            Some(_) if self.stake == 0 => Settlement { pay: 0, net: 0 },
            Some(0) => Settlement { pay: self.stake * GAMBIT_WIN_PAYS, net: self.stake },
            Some(_) => Settlement { pay: 0, net: -self.stake },
        })
    }

    /// `drain()`: the events since the last drain.
    pub fn drain(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.events)
    }
}

// ── A REGULAR'S NIGHT: THE BOOK ──────────────────────────────────────────────────────────────────────────────────

/// One table's entry in the night's book: its day and each regular's net payout, in JS key order.
#[derive(Debug, Clone, PartialEq)]
pub struct BookEntry {
    /// The game day.
    pub day: i64,
    /// Each regular's net payout.
    pub net: JsObj<i64>,
}

/// The night's book (`gambitPurses`): each table's entry, in JS key order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Book(pub JsObj<BookEntry>);

struct NetMap<'a>(&'a JsObj<i64>);
impl Serialize for NetMap<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}
impl Serialize for BookEntry {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(2))?;
        m.serialize_entry("day", &self.day)?;
        m.serialize_entry("net", &NetMap(&self.net))?;
        m.end()
    }
}
impl Serialize for Book {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}

fn safe(x: i64) -> Option<i64> {
    (x.unsigned_abs() as f64 <= MAX_SAFE).then_some(x)
}

/// `gambitNightPaid(book, key, day, name)`: what the regular paid out net at the table that day.
pub fn gambit_night_paid(book: &Book, key: &str, day: i64, name: &str) -> i64 {
    book.0
        .iter()
        .find(|(k, _)| k == key)
        .filter(|(_, e)| e.day == day)
        .and_then(|(_, e)| e.net.iter().find(|(n, _)| n == name))
        .and_then(|(_, v)| safe(*v))
        .unwrap_or(0)
}
/// `gambitNightLeft(book, key, day, name, tier)`: what is left of the regular's night, never below 0.
pub fn gambit_night_left(book: &Book, key: &str, day: i64, name: &str, tier: &GambitTier) -> i64 {
    (tier.stake * GAMBIT_NIGHT_MULT - gambit_night_paid(book, key, day, name)).max(0)
}
/// `gambitPursesAfter(book, key, day, name, net)`: the book after the regular paid out `net` (a non-integer counts 0).
// CLIENT-DECIDES: the regular's night book that caps an offline table's payouts.
pub fn gambit_purses_after(book: &Book, key: &str, day: i64, name: &str, net: f64) -> Book {
    let kept = book.0.iter().find(|(k, e)| k == key && e.day == day).map(|(_, e)| e.net.clone()).unwrap_or_default();
    let net = if net.fract() == 0.0 && net.abs() <= MAX_SAFE { net as i64 } else { 0 };
    let mut names = kept;
    js_set(&mut names, name.to_owned(), gambit_night_paid(book, key, day, name) + net);
    let skip = names.len().saturating_sub(GAMBIT_PURSES_NAMES_MAX);
    let mut next = book.0.clone();
    js_set(&mut next, key.to_owned(), BookEntry { day, net: from_entries(names.into_iter().skip(skip)) });
    let mut keys: Vec<(String, BookEntry)> = next;
    keys.sort_by(|a, b| b.1.day.cmp(&a.1.day).then((b.0 == key).cmp(&(a.0 == key))));
    Book(from_entries(keys.into_iter().take(GAMBIT_PURSES_BOOK_MAX)))
}
/// `gambitPursesRestore(raw)`: the book as the save keeps it - only well-formed entries, bounded.
pub fn gambit_purses_restore(raw: &OrderedJson) -> Book {
    let OrderedJson::Obj(o) = raw else { return Book::default() };
    let mut out = Vec::new();
    for (k, v) in o.iter().take(GAMBIT_PURSES_BOOK_MAX) {
        let Some(day) = v.get("day").and_then(OrderedJson::safe_int) else { continue };
        let Some(OrderedJson::Obj(net)) = v.get("net") else { continue };
        let net = net.iter().filter_map(|(n, x)| x.safe_int().map(|x| (n.clone(), x))).take(GAMBIT_PURSES_NAMES_MAX);
        js_set(&mut out, k.clone(), BookEntry { day, net: from_entries(net) });
    }
    Book(out)
}
