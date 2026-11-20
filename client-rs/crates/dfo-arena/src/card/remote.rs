//! The relay's table as this client sees it (`src/systems/card/cardRemoteTable.js`): the relay's frames folded into the
//! shapes the offline evening offers (view, legal, drain), on this client's clock. Frames are loose JSON (each already
//! passed `holdem::valid_holdem_out`), so the state, the turn and the events stay `serde_json::Value`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::holdem::valid_holdem_out;
use super::js::{as_num, strict_eq, truthy};

/// `src/systems/card/cardRemoteTable.js` `CATCH_UP_MS`.
pub const CATCH_UP_MS: f64 = 20000.0;
/// `src/systems/card/cardRemoteTable.js` `SIT_REFUSALS`: the relay's refusals of a sit.
pub const SIT_REFUSALS: [&str; 14] = [
    "taken",
    "no such chair",
    "bad table",
    "table differs",
    "account seated",
    "busy",
    "gold table",
    "friendly table",
    "bad stake",
    "stake spent",
    "stake refused",
    "stake elsewhere",
    "stakes closed",
    "cashed out",
];
/// `src/systems/card/cardRemoteTable.js` `SIT_OTHER_GAME`.
pub const SIT_OTHER_GAME: &str = "other game";

/// The chair given up, and why: `refused`, `broke`, `stood` or `other game`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lost {
    pub chair: i64,
    pub why: String,
}

/// `src/systems/card/cardRemoteTable.js` `RemoteCardTable`.
#[derive(Clone, Debug, Default)]
pub struct RemoteCardTable {
    pub my_id: Option<String>,
    /// The chair I sit in (-1 watching).
    pub chair: i64,
    pub state: Option<Value>,
    /// `{handNo, cards}`.
    pub hole: Option<Value>,
    pub turn: Option<Value>,
    pub events: Vec<Value>,
    /// The last hand an event (or a catch-up) introduced; `None` where the JS holds `undefined`, NaN where it holds NaN.
    pub seen_hand: Option<f64>,
    pub error: Option<String>,
    pub confirmed: bool,
    pub lost: Option<Lost>,
    pub said: u32,
    pub need_look: bool,
    pub n: Option<f64>,
    /// The quest hooks the JS calls (`noteAct('cards-won')`), for the host to hand on.
    pub noted_acts: Vec<&'static str>,
}

/// JS `Math.max(a, ...b)` over numbers (`None` an `undefined`, read as NaN).
fn js_max(vals: impl Iterator<Item = Option<f64>>) -> f64 {
    let mut m = f64::NEG_INFINITY;
    for v in vals {
        let x = v.unwrap_or(f64::NAN);
        if x.is_nan() {
            return f64::NAN;
        }
        if x > m || (x == 0.0 && m == 0.0 && m.is_sign_negative()) {
            m = x;
        }
    }
    m
}

impl RemoteCardTable {
    /// `new RemoteCardTable({myId, chair})`.
    pub fn new(my_id: Option<String>, chair: i64) -> Self {
        RemoteCardTable { my_id, chair, seen_hand: Some(0.0), ..Default::default() }
    }

    fn lose(&mut self, why: &str) {
        self.lost = Some(Lost { chair: self.chair, why: why.into() });
        self.chair = -1;
        self.confirmed = false;
        self.turn = None;
    }

    /// `resit`: my socket was replaced - the chair pending once more.
    pub fn resit(&mut self) {
        self.confirmed = false;
        self.turn = None;
        self.lost = None;
    }

    /// `playerSeat`: the chair.
    pub fn player_seat(&self) -> i64 {
        self.chair
    }

    /// `ingest`: one frame from the relay, `at` the local clock it arrived at.
    pub fn ingest(&mut self, frame: &Value) {
        let Some(fo) = frame.as_object() else { return };
        let mut f: Map<String, Value> = fo.clone();
        if let Some(delta) = fo.get("delta").filter(|d| truthy(Some(d))) {
            let n_ok = match (as_num(fo.get("n")), self.n) {
                // `this.n + 1` with `this.n` null is 1
                (Some(n), prev) => super::js::is_integer(n) && n == prev.unwrap_or(0.0) + 1.0,
                _ => false,
            };
            let Some(state) = self.state.as_ref().filter(|_| n_ok) else {
                self.need_look = true;
                return;
            };
            let mut merged = state.as_object().cloned().unwrap_or_default();
            if let Some(d) = delta.as_object() {
                for (k, v) in d {
                    merged.insert(k.clone(), v.clone());
                }
            }
            let merged = Value::Object(merged);
            if !valid_holdem_out(&json!({"table": 0, "events": [], "state": merged})) {
                self.need_look = true;
                return;
            }
            f.insert("state".into(), merged);
        }
        if truthy(f.get("state")) {
            self.need_look = false;
            self.n = as_num(f.get("n")).filter(|n| super::js::is_integer(*n));
        }
        let local = as_num(f.get("at")).unwrap_or(0.0);
        let now = as_num(f.get("now"));
        let shift = |t: Option<&Value>| match (as_num(t), now) {
            (Some(t), Some(now)) => t - now + local,
            _ => local,
        };
        if let Some(e) = f.get("error").and_then(Value::as_str) {
            self.error = Some(e.to_string());
            self.said += 1;
            if !self.confirmed && self.chair >= 0 && SIT_REFUSALS.contains(&e) {
                self.lose("refused");
            }
            if !self.confirmed && self.chair >= 0 && e == SIT_OTHER_GAME {
                self.lose(SIT_OTHER_GAME);
            }
            return;
        }
        if truthy(f.get("hole")) {
            self.hole = f.get("hole").cloned();
            return;
        }
        if let Some(turn) = f.get("turn").filter(|t| truthy(Some(t))) {
            let mut t = turn.as_object().cloned().unwrap_or_default();
            let at = shift(turn.get("clockAt"));
            t.insert("clockAt".into(), super::js::num(at));
            self.turn = Some(Value::Object(t));
            self.error = None;
            return;
        }
        let Some(st) = f.get("state").filter(|s| truthy(Some(s))).cloned() else { return };
        let mut events: Vec<Value> = f
            .get("events")
            .and_then(Value::as_array)
            .map(|es| {
                es.iter()
                    .map(|e| {
                        let mut e = e.as_object().cloned().unwrap_or_default();
                        let at = shift(e.get("at"));
                        e.insert("at".into(), super::js::num(at));
                        Value::Object(e)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let hand_no = st.get("handNo");
        let hand = st.get("hand").filter(|h| truthy(Some(h)));
        if events.iter().any(|e| e.get("t").and_then(Value::as_str) == Some("hand")) {
            let hands = events
                .iter()
                .filter(|e| e.get("t").and_then(Value::as_str) == Some("hand"))
                .map(|e| hand_num(e.get("hand")));
            self.seen_hand = Some(js_max(std::iter::once(self.seen_hand).chain(hands)));
        } else if hand.is_some() && !strict_eq(hand_no, self.seen_hand.map(super::js::num).as_ref()) {
            // a hand under way that no event of mine dealt: told as the events it took, long enough ago to lie at rest
            let then = super::js::num(local - CATCH_UP_MS);
            let hand_seats = st.get("handSeats").cloned().unwrap_or(Value::Null);
            let mut caught = Vec::new();
            let mut h0 = Map::new();
            h0.insert("t".into(), "hand".into());
            for (k, v) in [
                ("hand", hand_no),
                ("button", st.get("button")),
                ("seats", Some(&hand_seats)),
                ("seed", st.get("seed")),
            ] {
                if let Some(v) = v {
                    h0.insert(k.into(), v.clone());
                }
            }
            h0.insert("at".into(), then.clone());
            caught.push(Value::Object(h0));
            let board = hand.and_then(|h| h.get("board")).and_then(Value::as_array).cloned().unwrap_or_default();
            for (len, street) in [(3, "flop"), (4, "turn"), (5, "river")] {
                if board.len() >= len {
                    caught.push(json!({"t": "street", "street": street, "board": board[..len].to_vec(), "at": then}));
                }
            }
            if let Some(seats) = hand.and_then(|h| h.get("seats")).and_then(Value::as_array) {
                for (k, s) in seats.iter().enumerate() {
                    if truthy(s.get("folded")) {
                        let seat = hand_seats.get(k).cloned().unwrap_or(Value::Null);
                        caught
                            .push(json!({"t": "act", "seat": seat, "type": "fold", "to": null, "paid": 0, "at": then}));
                    }
                }
            }
            caught.append(&mut events);
            events = caught;
            self.seen_hand = as_num(hand_no);
        }
        if !strict_eq(hand_no, self.state.as_ref().and_then(|s| s.get("handNo"))) {
            self.turn = None;
        }
        self.state = Some(st.clone());
        if !events.is_empty() {
            self.error = None;
        }
        let seats = st.get("seats").and_then(Value::as_array).cloned().unwrap_or_default();
        let mine = self.my_id.as_deref().and_then(|me| {
            seats.iter().position(|s| s.get("id").and_then(Value::as_str) == Some(me) && !truthy(s.get("leaving")))
        });
        if let Some(mine) = mine {
            self.chair = mine as i64;
            self.confirmed = true;
            self.lost = None;
        } else if self.chair >= 0 && (self.confirmed || truthy(seats.get(self.chair as usize))) {
            let chair = self.chair as f64;
            let broke = events.iter().any(|e| {
                e.get("t").and_then(Value::as_str) == Some("leave")
                    && as_num(e.get("seat")) == Some(chair)
                    && truthy(e.get("broke"))
            });
            let why = if !self.confirmed {
                "refused"
            } else if broke {
                "broke"
            } else {
                "stood"
            };
            self.lose(why);
        }
        for e in &events {
            if e.get("t").and_then(Value::as_str) == Some("showdown") && self.confirmed && self.chair >= 0 {
                let chair = self.chair as f64;
                let won = e
                    .get("result")
                    .and_then(|r| r.get("pots"))
                    .and_then(|p| p.get(0))
                    .and_then(|p| p.get("winners"))
                    .and_then(Value::as_array)
                    .is_some_and(|w| {
                        w.iter().any(|k| {
                            let seat = k.as_u64().and_then(|k| e.get("seats").and_then(|s| s.get(k as usize)));
                            as_num(seat) == Some(chair)
                        })
                    });
                if won {
                    self.noted_acts.push("cards-won");
                }
            }
        }
        self.events.extend(events);
    }

    /// `drain`: the events since the last drain.
    pub fn drain(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.events)
    }

    /// `legal`: the relay's word for my turn, while the hand it named is still mine to act in.
    pub fn legal(&self) -> Option<Value> {
        let st = self.state.as_ref()?;
        let h = st.get("hand").filter(|h| truthy(Some(h)))?;
        let turn = self.turn.as_ref()?;
        if self.chair < 0 || !strict_eq(turn.get("handNo"), st.get("handNo")) {
            return None;
        }
        let to_act = as_num(h.get("toAct")).filter(|k| *k >= 0.0)?;
        let at = st.get("handSeats").and_then(|hs| hs.get(to_act as usize));
        if super::js::is_integer(to_act) && as_num(at) == Some(self.chair as f64) {
            turn.get("legal").cloned()
        } else {
            None
        }
    }

    /// `view`: chairs as seats, my hole cards in the hand at my chair, the last showdown - the session view's shape.
    pub fn view(&self) -> Option<Value> {
        let st = self.state.as_ref()?;
        let seats: Vec<Value> = st
            .get("seats")
            .and_then(Value::as_array)
            .map(|ss| {
                ss.iter()
                    .enumerate()
                    .map(|(i, s)| {
                        if truthy(Some(s)) {
                            let kind = if i as i64 == self.chair { "player" } else { "peer" };
                            json!({"id": s.get("id"), "name": s.get("name"), "kind": kind, "stack": s.get("stack"), "gone": truthy(s.get("leaving"))})
                        } else {
                            json!({"id": null, "name": "", "kind": "empty", "stack": 0, "gone": true})
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut hand = st.get("hand").cloned();
        if let (Some(Value::Object(h)), Some(hole)) = (hand.as_mut(), self.hole.as_ref()) {
            if strict_eq(hole.get("handNo"), st.get("handNo")) {
                let k = st
                    .get("handSeats")
                    .and_then(Value::as_array)
                    .and_then(|hs| hs.iter().position(|c| as_num(Some(c)) == Some(self.chair as f64)));
                if let (Some(k), Some(Value::Array(hseats))) = (k, h.get_mut("seats")) {
                    if let Some(Value::Object(s)) = hseats.get_mut(k) {
                        if !truthy(s.get("hole")) {
                            s.insert("hole".into(), hole.get("cards").cloned().unwrap_or(Value::Null));
                        }
                    }
                }
            }
        }
        let mut v = Map::new();
        for (k, val) in [
            ("handNo", st.get("handNo").cloned()),
            ("button", st.get("button").cloned()),
            ("stakes", Some(json!({"sb": st.get("sb"), "bb": st.get("bb")}))),
            ("over", Some(Value::Null)),
            ("seats", Some(Value::Array(seats))),
            ("handSeats", st.get("handSeats").cloned()),
            ("hand", hand),
            ("showdown", if truthy(st.get("hand")) { Some(Value::Null) } else { st.get("last").cloned() }),
        ] {
            if let Some(val) = val {
                v.insert(k.into(), val);
            }
        }
        Some(Value::Object(v))
    }

    /// `holeOf`: the hole card the cloth may show me at `chair` - my own; -1 (a back) for anyone else's.
    pub fn hole_of(&self, chair: i64, r: usize) -> i64 {
        let Some(hole) = self.hole.as_ref() else { return -1 };
        if chair != self.chair || !strict_eq(hole.get("handNo"), self.state.as_ref().and_then(|s| s.get("handNo"))) {
            return -1;
        }
        hole.get("cards").and_then(|c| c.get(r)).and_then(Value::as_i64).unwrap_or(-1)
    }

    /// `seated`: how many sit at the table.
    pub fn seated(&self) -> usize {
        self.state
            .as_ref()
            .and_then(|s| s.get("seats"))
            .and_then(Value::as_array)
            .map_or(0, |s| s.iter().filter(|x| truthy(Some(x))).count())
    }

    /// `clockLeft`: how long I have left to act, in ms (0 when it is not my turn).
    pub fn clock_left(&self, local: f64) -> f64 {
        match (self.legal(), self.turn.as_ref()) {
            (Some(_), Some(t)) => 0f64.max(as_num(t.get("clockAt")).unwrap_or(f64::NAN) - local),
            _ => 0.0,
        }
    }
}

/// An event's `hand` as `Math.max` reads it: a number, `null` 0, a boolean 0/1, anything else NaN.
fn hand_num(v: Option<&Value>) -> Option<f64> {
    match v {
        None => None,
        Some(Value::String(s)) => Some(super::js::string_to_number(s)),
        Some(other) => Some(super::js::to_number(Some(other))),
    }
}
