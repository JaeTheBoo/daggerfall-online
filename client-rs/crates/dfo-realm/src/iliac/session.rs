//! Iliac Hand against a tavern regular (`src/systems/iliac/iliacTableSession.js`): one game of the rules, the player at
//! seat 0 and the regular at seat 1, clocked by the `now` it is handed; and the forfeits' book the save keeps.
//!
//! CLIENT-DECIDES: the whole offline game runs on the device - the deal off the table's source, the regular's plays,
//! and for a game played for keeps the card each side pays (`src/systems/iliac/iliacTableSession.js:117` the stake drawn at the deal,
//! `:131` the regular's card drawn at the end). The host moves that card into or out of the pack.

use serde_json::{json, Map, Value};

use super::hand::{
    commit, game_result, iliac_view, legal_plays, new_game, plays_refusal, reveal, GameResult, GameState, Play,
};
use super::patrons::{forfeit_card, patron_plays};
use crate::js::{is_safe_integer, to_number, to_uint32};

/// `src/systems/iliac/iliacTableSession.js ILIAC_THINK_MS`.
pub const ILIAC_THINK_MS: f64 = 1400.0;
/// `src/systems/iliac/iliacTableSession.js ILIAC_THINK_SPREAD_MS`.
pub const ILIAC_THINK_SPREAD_MS: f64 = 1800.0;
/// `src/systems/iliac/iliacTableSession.js ILIAC_REVEAL_MS`.
pub const ILIAC_REVEAL_MS: f64 = 900.0;
/// `src/systems/iliac/iliacTableSession.js FORFEITS_BOOK_MAX`.
pub const FORFEITS_BOOK_MAX: usize = 24;

/// One seat of the evening: the player's or the regular's.
#[derive(Clone, Debug)]
pub struct SessionSeat {
    /// His id.
    pub id: Value,
    /// His name.
    pub name: Value,
    /// His deck (catalog ids, as handed in).
    pub deck: Value,
    /// The regular's temper.
    pub temper: Value,
    /// The regular's grade.
    pub grade: Value,
}

/// `src/systems/iliac/iliacTableSession.js IliacTableSession`.
pub struct IliacTableSession {
    /// The player's seat and the regular's.
    pub seats: [SessionSeat; 2],
    rand32: Box<dyn FnMut() -> f64>,
    /// A game for keeps.
    pub for_keeps: bool,
    /// The game (none when a deck was refused).
    pub state: Option<GameState>,
    /// The events since the last drain.
    pub events: Vec<Value>,
    /// `won`, `lost`, `draw`, `left`, `refused`, or none while it is played.
    pub over: Option<String>,
    /// `{from, card}` once a game for keeps is decided.
    pub prize: Option<Value>,
    /// When the turn both committed is turned over.
    pub reveal_at: Option<f64>,
    /// When the regular commits.
    pub think_at: f64,
    /// The player's staked card.
    pub stake: Value,
    /// Games the player won here (`noteAct('cards-won')`, heard by the running quests).
    pub cards_won: u32,
}

impl IliacTableSession {
    /// `new IliacTableSession({player, patron, rand32, now, forKeeps})`.
    pub fn new(
        player: SessionSeat,
        patron: SessionSeat,
        rand32: Box<dyn FnMut() -> f64>,
        now: f64,
        for_keeps: bool,
    ) -> Self {
        let mut s = IliacTableSession {
            seats: [player, patron],
            rand32,
            for_keeps,
            state: None,
            events: vec![],
            over: None,
            prize: None,
            reveal_at: None,
            think_at: 0.0,
            stake: Value::Null,
            cards_won: 0,
        };
        let decks = json!([s.seats[0].deck, s.seats[1].deck]);
        s.state = new_game(&decks, &mut *s.rand32, None);
        if s.state.is_none() {
            s.over = Some("refused".into());
        }
        s.think_at = now + s.thought();
        if s.for_keeps && s.state.is_some() {
            let deck = s.seats[0].deck.clone();
            let stake = forfeit_card(&deck, &mut s.unit_fn());
            s.stake = stake;
        }
        if let Some(st) = &s.state {
            let ids: Vec<Value> = st.holdings.iter().map(|h| json!(h.id)).collect();
            let e = json!({ "t": "game", "holdings": ids, "forKeeps": s.for_keeps });
            s.say(e, now);
        }
        s
    }

    fn unit(&mut self) -> f64 {
        f64::from(to_uint32((self.rand32)())) / 4_294_967_296.0
    }

    fn unit_fn(&mut self) -> impl FnMut() -> f64 + '_ {
        move || self.unit()
    }

    fn thought(&mut self) -> f64 {
        ILIAC_THINK_MS + (self.unit() * ILIAC_THINK_SPREAD_MS).floor()
    }

    fn say(&mut self, e: Value, now: f64) {
        let mut m = e.as_object().cloned().unwrap_or_default();
        m.insert("at".into(), crate::js::num(now));
        self.events.push(Value::Object(m));
    }

    fn arm_reveal(&mut self, now: f64) {
        if let Some(st) = &self.state {
            if st.players[0].plays.is_some() && st.players[1].plays.is_some() {
                self.reveal_at = Some(now + ILIAC_REVEAL_MS);
            }
        }
    }

    /// `playerCommit`: the player's plays; `None`, or the rules' refusal word.
    pub fn player_commit(&mut self, plays: &Value, now: f64) -> Option<&'static str> {
        let Some(st) = self.state.as_mut().filter(|_| self.over.is_none()) else {
            return Some("over");
        };
        if let Some(no) = commit(st, 0.0, plays) {
            return Some(no);
        }
        let n = plays.as_array().map_or(0, Vec::len);
        self.say(json!({ "t": "commit", "p": 0, "n": n }), now);
        self.arm_reveal(now);
        None
    }

    /// `tick`: the regular commits once his thought is done; a turn both committed is revealed after its beat.
    pub fn tick(&mut self, now: f64) {
        if self.over.is_some() || self.state.is_none() {
            return;
        }
        let waiting = self.state.as_ref().is_some_and(|st| st.players[1].plays.is_none());
        if waiting && now >= self.think_at {
            let (temper, grade) =
                (self.seats[1].temper.as_str().unwrap_or_default().to_string(), to_number(Some(&self.seats[1].grade)));
            let st = self.state.take().expect("checked above");
            let plays = {
                let mut u = self.unit_fn();
                patron_plays(&st, 1, &temper, grade, &mut u)
            };
            let mut st = st;
            if super::hand::commit_plays(&mut st, 1, &plays).is_some() {
                super::hand::commit_plays(&mut st, 1, &[]);
            }
            let n = st.players[1].plays.as_ref().map_or(0, Vec::len);
            self.state = Some(st);
            self.say(json!({ "t": "commit", "p": 1, "n": n }), now);
            self.arm_reveal(now);
        }
        if self.reveal_at.is_some_and(|at| now >= at) {
            self.reveal_at = None;
            let events = self.state.as_mut().map(reveal).unwrap_or_default();
            for e in events {
                self.say(e, now);
            }
            if self.state.as_ref().is_some_and(|s| s.over) {
                self.finish(now);
            } else {
                self.think_at = now + self.thought();
            }
        }
    }

    fn finish(&mut self, now: f64) {
        let Some(r) = self.state.as_ref().and_then(game_result) else { return };
        let over = match r.winner {
            Some(0) => "won",
            Some(_) => "lost",
            None => "draw",
        };
        self.over = Some(over.into());
        if self.for_keeps {
            if let Some(w) = r.winner {
                let from = if w == 0 { "patron" } else { "player" };
                let card = if from == "patron" {
                    let deck = self.seats[1].deck.clone();
                    forfeit_card(&deck, &mut self.unit_fn())
                } else {
                    self.stake.clone()
                };
                self.prize = crate::js::truthy(Some(&card)).then(|| json!({ "from": from, "card": card }));
            }
        }
        let e = json!({ "t": "end", "why": over, "result": r, "prize": self.prize });
        self.say(e, now);
        if r.winner == Some(0) {
            self.cards_won += 1;
        }
    }

    /// `legal`: the plays the player may commit one at a time now.
    pub fn legal(&self) -> Vec<Play> {
        match (&self.over, &self.state) {
            (None, Some(st)) => legal_plays(st, 0),
            _ => vec![],
        }
    }

    /// `refusal`: why a list of plays would be refused, or `None`.
    pub fn refusal(&self, plays: &Value) -> Option<&'static str> {
        match (&self.over, &self.state) {
            (None, Some(st)) => plays_refusal(Some(st), 0.0, plays),
            _ => Some("over"),
        }
    }

    /// `view`: the game as the player sees it, and the table's own words.
    pub fn view(&self) -> Value {
        let Some(st) = &self.state else { return Value::Null };
        let mut v = iliac_view(st, 0.0);
        let m = v.as_object_mut().expect("a view is an object");
        m.insert("names".into(), json!([self.seats[0].name, self.seats[1].name]));
        m.insert("temper".into(), self.seats[1].temper.clone());
        m.insert("grade".into(), self.seats[1].grade.clone());
        m.insert("forKeeps".into(), json!(self.for_keeps));
        m.insert("end".into(), self.over.as_ref().map_or(Value::Null, |o| json!(o)));
        m.insert("prize".into(), self.prize.clone().unwrap_or(Value::Null));
        m.insert("thinking".into(), json!(self.over.is_none() && st.players[1].plays.is_none()));
        m.insert("revealing".into(), json!(self.reveal_at.is_some()));
        v
    }

    /// `drain`: the events since the last drain.
    pub fn drain(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.events)
    }

    /// `leave`: the player stands up; a game under way is conceded. Answers the prize.
    pub fn leave(&mut self, now: f64) -> Value {
        if self.over.is_none() && self.state.is_some() {
            self.over = Some("left".into());
            if self.for_keeps {
                self.prize =
                    crate::js::truthy(Some(&self.stake)).then(|| json!({ "from": "player", "card": self.stake }));
            }
            let e = json!({ "t": "end", "why": "left", "result": null, "prize": self.prize });
            self.say(e, now);
        }
        self.prize.clone().unwrap_or(Value::Null)
    }

    /// The game's result, once over.
    pub fn result(&self) -> Option<GameResult> {
        self.state.as_ref().and_then(game_result)
    }
}

/// Object keys in JS's own order: array indices ascending, then the rest as inserted.
pub fn js_keys(m: &Map<String, Value>) -> Vec<&String> {
    let idx = |k: &str| {
        (!k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0')))
            .then(|| k.parse::<u64>().ok().filter(|n| *n < 4_294_967_295))
            .flatten()
    };
    let mut ints: Vec<(&String, u64)> = m.keys().filter_map(|k| idx(k).map(|n| (k, n))).collect();
    ints.sort_by_key(|x| x.1);
    let mut out: Vec<&String> = ints.into_iter().map(|x| x.0).collect();
    out.extend(m.keys().filter(|k| idx(k).is_none()));
    out
}

/// `src/systems/iliac/iliacTableSession.js forfeitsFor`: the regulars at tavern `key` who have paid on `day`.
pub fn forfeits_for(book: &Value, key: &str, day: f64) -> Vec<String> {
    let Some(e) = book.get(key).filter(|e| crate::js::truthy(Some(e))) else { return vec![] };
    if e.get("day").and_then(Value::as_f64) != Some(day) {
        return vec![];
    }
    e.get("paid")
        .and_then(Value::as_array)
        .map(|p| p.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

fn day_or_0(v: Option<&Value>) -> f64 {
    match v.and_then(|e| e.get("day")) {
        None | Some(Value::Null) => 0.0,
        d => to_number(d),
    }
}

/// `src/systems/iliac/iliacTableSession.js forfeitsAfter`: the book after regular `name` paid at `key` on `day`.
pub fn forfeits_after(book: &Value, key: &str, day: f64, name: &str) -> Value {
    let mut paid = forfeits_for(book, key, day);
    if !paid.iter().any(|n| n == name) {
        paid.push(name.to_string());
    }
    let mut dedup: Vec<String> = Vec::new();
    for p in paid {
        if !dedup.contains(&p) {
            dedup.push(p);
        }
    }
    let mut next = match book {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    next.insert(key.to_string(), json!({ "day": crate::js::num(day), "paid": dedup }));
    let mut keys: Vec<String> = js_keys(&next).into_iter().cloned().collect();
    dfo_js::sort_by(&mut keys, |a, b| {
        ({
            let d = day_or_0(next.get(b)) - day_or_0(next.get(a));
            let d =
                if d != 0.0 && !d.is_nan() { d } else { f64::from(u8::from(b == key)) - f64::from(u8::from(a == key)) };
            if d < 0.0 {
                std::cmp::Ordering::Less
            } else if d > 0.0 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }) as i8 as f64
    });
    Value::Object(keys.into_iter().take(FORFEITS_BOOK_MAX).map(|k| (k.clone(), next[&k].clone())).collect())
}

/// `src/systems/iliac/iliacTableSession.js forfeitsBookRestore`: the book as the save keeps it - only well-formed entries.
pub fn forfeits_book_restore(raw: &Value) -> Value {
    let Some(m) = raw.as_object() else { return json!({}) };
    let mut out = Map::new();
    for k in js_keys(m).into_iter().take(FORFEITS_BOOK_MAX) {
        let v = &m[k];
        let day = v.get("day").and_then(Value::as_f64).filter(|d| is_safe_integer(*d));
        let (Some(day), Some(paid)) = (day, v.get("paid").and_then(Value::as_array)) else { continue };
        let paid: Vec<Value> = paid.iter().filter(|n| n.is_string()).take(6).cloned().collect();
        out.insert(k.clone(), json!({ "day": crate::js::num(day), "paid": paid }));
    }
    Value::Object(out)
}
