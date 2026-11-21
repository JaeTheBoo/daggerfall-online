//! The relay's King's Gambit table as this client sees it (`src/systems/gambit/gambitRemoteTable.js`): the room's
//! table (`RemoteGambitTable`) and one dealt game as the host's half of the client plays it (`RemoteGambitSession`).
//! The relay rolls and decides; this keeps what it said, checks a press by the law first and plays nothing.

use super::js::{get, int, num, seat, string, truthy};
use super::law::{gambit_refusal, GambitState};
use super::session::GAMBIT_RESULT_MS;
use super::table::{flip_gambit_event, flip_gambit_state, unflip_command, GAMBIT_REMOTE_GAP_MS};
use dfo_motor::jsmath::{ceil, max};
use serde_json::{json, Value};

/// `GAMBIT_SENT_MS`: a command unanswered this long is let go.
pub const GAMBIT_SENT_MS: f64 = 4000.0;
/// `GAMBIT_HELD_MAX`: the presses held while one is on its way.
pub const GAMBIT_HELD_MAX: usize = 4;
const LAW_ACTIONS: [&str; 4] = ["move", "attack", "potion", "end"];

/// `RemoteGambitTable`: the room's table - seats, readiness, the game, the clock.
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteGambitTable {
    /// This client's id.
    pub my_id: Option<String>,
    /// The table's state as last told (null before).
    pub state: Value,
    /// The last refusal word.
    pub error: Option<String>,
    /// The relay's clock less this client's.
    pub skew: f64,
}

impl RemoteGambitTable {
    /// `new RemoteGambitTable({myId})`.
    pub fn new(my_id: Option<&str>) -> Self {
        RemoteGambitTable { my_id: my_id.map(str::to_owned), state: Value::Null, error: None, skew: 0.0 }
    }
    /// `seat()`: my seat (0 the host, 1 the guest), or -1.
    pub fn seat(&self) -> i64 {
        let Some(seats) = get(&self.state, "seats").and_then(Value::as_array) else { return -1 };
        seats
            .iter()
            .position(|s| {
                truthy(Some(s))
                    && match (get(s, "id"), &self.my_id) {
                        (Some(Value::String(id)), Some(me)) => id == me,
                        (Some(Value::Null), None) => true,
                        _ => false,
                    }
            })
            .map_or(-1, |p| p as i64)
    }
    /// `other()`: the other seat's player, or null.
    pub fn other(&self) -> Value {
        let p = self.seat();
        if p < 0 {
            return Value::Null;
        }
        get(&self.state, "seats").and_then(|s| s.get((1 - p) as usize)).cloned().unwrap_or(Value::Null)
    }
    /// `ready(p)`: a seat's readiness.
    pub fn ready(&self, p: usize) -> bool {
        truthy(get(&self.state, "seats").and_then(|s| s.get(p)).and_then(|s| get(s, "ready")))
    }
    /// `apply(f, localNow)`: a frame of the relay's; answers the room's events it carried.
    pub fn apply(&mut self, f: &Value, local_now: f64) -> Vec<Value> {
        if let Some(now) = num(get(f, "now")).filter(|x| x.is_finite()) {
            self.skew = now - local_now;
        }
        if let Some(e) = string(get(f, "error")) {
            self.error = Some(e.to_owned());
            return vec![];
        }
        if truthy(get(f, "state")) {
            self.state = get(f, "state").cloned().unwrap_or(Value::Null);
        }
        self.error = None;
        get(f, "events").and_then(Value::as_array).cloned().unwrap_or_default()
    }
    /// `clockLeft(localNow)`: the turn's seconds left, None with no game.
    pub fn clock_left(&self, local_now: f64) -> Option<f64> {
        let at = if truthy(get(&self.state, "game")) { num(get(&self.state, "clockAt")) } else { None };
        at.filter(|a| *a != 0.0 && !a.is_nan()).map(|at| max(0.0, ceil((at - (local_now + self.skew)) / 1000.0)))
    }
}

/// `overBy(how)`: the relay's way the game ended, as the panel reads it.
pub fn over_by(how: &str) -> &'static str {
    match how {
        "king" => "king",
        "void" => "void",
        _ => "forfeit",
    }
}

/// How a remote game ended, as this seat reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteOver {
    /// The winner as read (0 this seat), None for no contest.
    pub winner: Option<i64>,
    /// 'king', 'forfeit' or 'void'.
    pub by: &'static str,
    /// The relay's word.
    pub how: String,
}

struct Queued {
    events: Vec<Value>,
    game: Value,
    theirs: bool,
}

/// `RemoteGambitSession`: one dealt game, read from seat `side`.
pub struct RemoteGambitSession {
    /// The seat read from (a watcher reads the host's).
    pub side: i64,
    /// Whether a watcher's.
    pub watch: bool,
    /// Presses held while one is on its way.
    pub held: Vec<Value>,
    /// The game's number.
    pub game_no: f64,
    send_cmd: Box<dyn FnMut(&Value) -> bool>,
    send_forfeit: Box<dyn FnMut() -> bool>,
    events: Vec<Value>,
    queue: Vec<Queued>,
    shown_at: f64,
    sent_at: Option<f64>,
    result_at: Option<f64>,
    /// Whether the result was shown.
    pub shown: bool,
    /// The end, once the relay says it.
    pub over: Option<RemoteOver>,
    /// Always 0 online: the regulars' gold is never in it.
    pub stake: i64,
    /// The board as this seat reads it.
    pub state: GambitState,
}

impl RemoteGambitSession {
    /// `new RemoteGambitSession({side, game, gameNo, send, forfeit, now, watch, midway})`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        side: i64,
        game: &GambitState,
        game_no: f64,
        send: Box<dyn FnMut(&Value) -> bool>,
        forfeit: Box<dyn FnMut() -> bool>,
        now: f64,
        watch: bool,
        midway: bool,
    ) -> Self {
        let side = if side == 1 { 1 } else { 0 };
        let state = if side == 1 { flip_gambit_state(game) } else { game.clone() };
        let mut s = RemoteGambitSession {
            side,
            watch,
            held: vec![],
            game_no,
            send_cmd: send,
            send_forfeit: forfeit,
            events: vec![],
            queue: vec![],
            shown_at: f64::NEG_INFINITY,
            sent_at: None,
            result_at: None,
            shown: false,
            over: None,
            stake: 0,
            state,
        };
        let mut e = json!({ "t": "game", "layout": s.state.layout, "stake": 0 });
        if midway {
            e["midway"] = Value::Bool(true);
        }
        s.say(e, now);
        s
    }

    fn view(&self, game: &Value) -> Option<GambitState> {
        let g: GambitState = serde_json::from_value(game.clone()).ok()?;
        Some(if self.side == 1 { flip_gambit_state(&g) } else { g })
    }
    fn ev(&self, e: &Value) -> Value {
        if self.side == 1 {
            flip_gambit_event(e)
        } else {
            e.clone()
        }
    }
    fn say(&mut self, mut e: Value, now: f64) {
        if let Some(o) = e.as_object_mut() {
            o.insert("at".into(), super::js::number(now));
        }
        self.events.push(e);
    }
    fn flip_seat(&self, s: Option<&Value>) -> Value {
        match num(s) {
            Some(x) if self.side == 1 => super::js::number(1.0 - x),
            _ => s.cloned().unwrap_or(Value::Null),
        }
    }

    /// `feed(events, state)`: a frame of the room's for this game, queued to be shown on the clock.
    pub fn feed(&mut self, events: Vec<Value>, state: &Value) {
        let last = get(state, "last").filter(|l| num(get(l, "gameNo")) == Some(self.game_no)).cloned();
        let game = match get(state, "game") {
            Some(g) if !g.is_null() => g.clone(),
            _ => last.as_ref().and_then(|l| get(l, "game")).cloned().unwrap_or(Value::Null),
        };
        let theirs = events.iter().any(|e| {
            string(get(e, "t")).is_some_and(|t| LAW_ACTIONS.contains(&t))
                && (self.watch || seat(get(e, "side")) == Some(1 - self.side))
        });
        let told = !truthy(get(state, "game"))
            && last.is_some()
            && !events.iter().any(|e| string(get(e, "t")) == Some("result"));
        let mut events = events;
        if let (true, Some(l)) = (told, &last) {
            let mut r = json!({ "t": "result" });
            for k in ["gameNo", "winner", "how"] {
                if let Some(v) = get(l, k) {
                    r[k] = v.clone();
                }
            }
            events.push(r);
        }
        self.queue.push(Queued { events, game, theirs });
    }

    /// `tick(now)`: the queued frames shown in turn, the other side's actions apart; held presses sent; the result
    /// after its beat.
    pub fn tick(&mut self, now: f64) {
        if self.sent_at.is_some_and(|at| now - at >= GAMBIT_SENT_MS) {
            self.sent_at = None;
        }
        while let Some(q) = self.queue.first() {
            if q.theirs && now < self.shown_at + GAMBIT_REMOTE_GAP_MS {
                break;
            }
            let q = self.queue.remove(0);
            if q.theirs {
                self.shown_at = now;
            }
            self.show(q, now);
        }
        while !self.held.is_empty() && self.sent_at.is_none() && self.queue.is_empty() {
            let cmd = self.held.remove(0);
            let no = if self.over.is_some() {
                None
            } else {
                gambit_refusal(Some(&self.state), 0, &cmd).or_else(|| self.send(&cmd, now))
            };
            if let Some(why) = no {
                self.say(json!({ "t": "refused", "why": why, "cmd": cmd }), now);
            }
        }
        if self.over.is_some() {
            self.held.clear();
        }
        if let Some(o) = self.over.clone() {
            if !self.shown && self.result_at.is_some_and(|at| now >= at) {
                self.shown = true;
                self.say(json!({ "t": "result", "winner": o.winner, "by": o.by, "how": o.how }), now);
            }
        }
    }

    fn show(&mut self, q: Queued, now: f64) {
        if truthy(Some(&q.game)) {
            if let Some(st) = self.view(&q.game) {
                self.state = st;
            }
        }
        for e in &q.events {
            match string(get(e, "t")) {
                Some("result") => {
                    if self.over.is_some() || num(get(e, "gameNo")) != Some(self.game_no) {
                        continue;
                    }
                    let winner = match get(e, "winner") {
                        Some(Value::Null) | None => None,
                        // A winner that is not a whole side reads as none, where the JS would keep the fraction.
                        w => int(w).map(|w| if self.side == 1 { 1 - w as i64 } else { w as i64 }),
                    };
                    let how = string(get(e, "how")).unwrap_or("").to_owned();
                    let by = over_by(&how);
                    self.over = Some(RemoteOver { winner, by, how: how.clone() });
                    self.result_at = Some(now + GAMBIT_RESULT_MS);
                    self.say(json!({ "t": "decided", "winner": winner, "by": by, "how": how }), now);
                }
                Some(t @ ("timeout" | "forfeit")) => {
                    let side = self.flip_seat(get(e, "seat"));
                    self.say(json!({ "t": t, "side": side }), now);
                }
                Some("game" | "sit" | "leave" | "ready" | "unready") => {}
                _ => {
                    let e = self.ev(e);
                    self.say(e, now);
                }
            }
        }
        self.sent_at = None;
    }

    /// `act(cmd, now)`: the player's command (side 0 as read) - None, or the law's refusal word ('over', 'link').
    pub fn act(&mut self, cmd: &Value, now: f64) -> Option<&'static str> {
        if self.over.is_some() {
            return Some("over");
        }
        if let Some(no) = gambit_refusal(Some(&self.state), 0, cmd) {
            return Some(no);
        }
        if self.sent_at.is_some() || !self.queue.is_empty() {
            if self.held.len() < GAMBIT_HELD_MAX {
                self.held.push(cmd.clone());
            }
            return None;
        }
        self.send(cmd, now)
    }
    fn send(&mut self, cmd: &Value, now: f64) -> Option<&'static str> {
        let out = if self.side == 1 { unflip_command(cmd) } else { cmd.clone() };
        if !(self.send_cmd)(&out) {
            return Some("link");
        }
        self.sent_at = Some(now);
        None
    }

    /// `forfeit(now)`: said to the relay, whose result decides it.
    pub fn forfeit(&mut self, _now: f64) {
        if self.over.is_none() {
            (self.send_forfeit)();
        }
    }
    /// `playing()`.
    pub fn playing(&self) -> bool {
        self.over.is_none()
    }
    /// `turnOf()`: whose turn as read, while under way.
    pub fn turn_of(&self) -> Option<i64> {
        self.playing().then_some(self.state.turn)
    }
    /// `settlement()`: a friendly game pays nothing.
    pub fn settlement(&self) -> Option<(i64, i64)> {
        self.over.as_ref().map(|_| (0, 0))
    }
    /// `drain()`.
    pub fn drain(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.events)
    }
}
