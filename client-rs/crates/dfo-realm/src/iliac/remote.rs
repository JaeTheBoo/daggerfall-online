//! The relay's Iliac table as this client sees it (`src/systems/iliac/iliacRemoteTable.js`): the room's table and this
//! player's own view kept from the relay's frames, the view the panel shows, and the turn's clock in local seconds.
//! Nothing here deals or judges.

use serde_json::{json, Value};

use crate::js::truthy;

/// `src/systems/iliac/iliacRemoteTable.js RemoteIliacTable`.
#[derive(Clone, Debug, Default)]
pub struct RemoteIliacTable {
    /// This client's id.
    pub my_id: Value,
    /// The room's table (`state`), or null.
    pub state: Value,
    /// This player's own view (`mine`), or null.
    pub mine: Value,
    /// The relay's last refusal.
    pub error: Option<String>,
    /// The relay's clock less this client's.
    pub skew: f64,
    /// The ranked games' receipts handed this socket.
    pub receipts: Vec<String>,
    /// Hands this player won (`noteAct('cards-won')`, heard by the running quests).
    pub cards_won: u32,
}

fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

/// `a === b` where either may be `undefined` (`None`).
fn strict_opt(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => strict_eq(x, y),
        _ => false,
    }
}

impl RemoteIliacTable {
    /// `new RemoteIliacTable({myId})`.
    pub fn new(my_id: Value) -> Self {
        RemoteIliacTable { my_id, state: Value::Null, mine: Value::Null, ..Default::default() }
    }

    /// `seat`: my seat (0 or 1), or -1.
    pub fn seat(&self) -> i64 {
        self.state
            .get("seats")
            .and_then(Value::as_array)
            .and_then(|s| {
                s.iter().position(|x| truthy(Some(x)) && x.get("id").is_some_and(|id| strict_eq(id, &self.my_id)))
            })
            .map_or(-1, |i| i as i64)
    }

    /// `waiting`: I sit and the table waits for a second player.
    pub fn waiting(&self) -> bool {
        let all = self.state.get("seats").and_then(Value::as_array).is_some_and(|s| s.iter().all(|x| truthy(Some(x))));
        self.seat() >= 0 && !truthy(self.state.get("game")) && !all
    }

    /// `apply`: a frame of the relay's for this table at `local_now`; answers the room's events it carried.
    pub fn apply(&mut self, f: &Value, local_now: f64) -> Vec<Value> {
        if let Some(now) = f.get("now").and_then(Value::as_f64).filter(|x| x.is_finite()) {
            self.skew = now - local_now;
        }
        if let Some(e) = f.get("error").and_then(Value::as_str) {
            self.error = Some(e.to_string());
            return vec![];
        }
        if let Some(r) = f.get("receipt").and_then(Value::as_str) {
            self.receipts.push(r.to_string());
            return vec![];
        }
        if truthy(f.get("mine")) {
            self.mine = f["mine"].clone();
            self.error = None;
            return vec![];
        }
        let events = f.get("events").and_then(Value::as_array);
        if !truthy(f.get("state")) {
            if let Some(events) = events {
                for e in events {
                    if e.get("t").and_then(Value::as_str) != Some("commit") {
                        continue;
                    }
                    let seat = e.get("seat").map(|s| match s {
                        Value::String(k) => k.clone(),
                        other => crate::js::to_js_string(Some(other)),
                    });
                    let pl = seat.and_then(|k| {
                        let players = self.state.get_mut("game")?.get_mut("players")?.as_array_mut()?;
                        let i: usize = k.parse().ok().filter(|i: &usize| i.to_string() == k)?;
                        players.get_mut(i)
                    });
                    if let Some(pl) = pl.filter(|p| truthy(Some(p))) {
                        if let Some(o) = pl.as_object_mut() {
                            o.insert("committed".into(), json!(true));
                        }
                    }
                }
                return events.clone();
            }
        }
        if truthy(f.get("state")) {
            self.state = f["state"].clone();
            if truthy(Some(&self.mine)) && !strict_opt(self.mine.get("gameNo"), self.state.get("gameNo")) {
                self.mine = Value::Null;
            }
            if self.seat() < 0 {
                self.mine = Value::Null;
            }
        }
        let events = f.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
        let seat = self.seat();
        let won = events.iter().any(|e| {
            e.get("t").and_then(Value::as_str) == Some("end")
                && e.get("winner").is_some_and(|w| !w.is_null() && w.as_f64() == Some(seat as f64))
        });
        if won {
            self.cards_won += 1;
        }
        events
    }

    /// `view`: the game as this client shows it, with the seats' names; null with no game on the cloth.
    pub fn view(&self) -> Value {
        if !truthy(Some(&self.state)) {
            return Value::Null;
        }
        let st = &self.state;
        let game = st.get("game").cloned().unwrap_or(Value::Null);
        let v = if self.seat() >= 0 {
            let mine_now = strict_opt(self.mine.get("gameNo"), st.get("gameNo"));
            if mine_now {
                self.mine.get("view").cloned().unwrap_or(Value::Null)
            } else {
                game
            }
        } else if !game.is_null() {
            game
        } else {
            st.get("last").and_then(|l| l.get("view")).cloned().unwrap_or(Value::Null)
        };
        if !truthy(Some(&v)) {
            return Value::Null;
        }
        let mut m = match v {
            Value::Object(m) => m,
            _ => serde_json::Map::new(),
        };
        let names: Vec<Value> = st
            .get("seats")
            .and_then(Value::as_array)
            .map(|s| {
                s.iter()
                    .map(|x| {
                        if x.is_null() {
                            Value::Null
                        } else {
                            x.get("name").cloned().filter(|n| !n.is_null()).unwrap_or(Value::Null)
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        m.insert("names".into(), Value::Array(names));
        m.insert("forKeeps".into(), json!(false));
        let ranked = truthy(st.get("ranked")) || truthy(st.get("last").and_then(|l| l.get("ranked")));
        m.insert("ranked".into(), json!(ranked));
        Value::Object(m)
    }

    /// `clockLeft`: the seconds my turn's clock has left at `local_now` (0 with no game).
    pub fn clock_left(&self, local_now: f64) -> f64 {
        let at = if truthy(self.state.get("game")) { crate::js::to_number(self.state.get("clockAt")) } else { 0.0 };
        if at != 0.0 && !at.is_nan() {
            let x = ((at - (local_now + self.skew)) / 1000.0).ceil();
            if x.is_nan() || x > 0.0 {
                x
            } else {
                0.0
            }
        } else {
            0.0
        }
    }
}
