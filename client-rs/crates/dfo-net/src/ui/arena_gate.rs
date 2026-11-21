//! scenes/arena/arenaOnline.js's client half: the Arena window's online presses after the gate (dfo-app
//! panels::arena_gate), the hall's words on the hall link and their answers, a private session's words on the
//! presence link, the bout the hall calls me to, and the window's online model.
//!
//! The book keeps what the JS module keeps and says what to send; the app's links send it (online/arena.rs). Every
//! outcome is the relay's or the service's: the book only words the asks and folds the answers.

use dfo_arena::arena::text::online as o;
use dfo_arena::duel::arena_law::{
    arena_bout_room, arena_no_text, arena_private_code, arena_private_code_of, arena_private_code_ok,
    arena_private_room, private_code_typed, ArenaOut,
};
use dfo_arena::duel::arena_link::{fold_hall, Hall};
use serde_json::{json, Value};

use super::{Ask, UiRoute};

/// `BOARD_STALE_MS`: a board younger than this is not asked again.
pub const BOARD_STALE_MS: f64 = 20_000.0;
/// `HALL_IDLE_MS`: the hall link is let go this long after the window last wanted it, unless I seek a bout.
pub const HALL_IDLE_MS: f64 = 60_000.0;

/// A bout I go to: its id, its room, how I stand in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bout {
    pub o: String,
    pub room: String,
    /// pvp, watch or pve.
    pub kind: &'static str,
    /// My side in a pvp bout.
    pub side: Option<i64>,
    /// A ladder bout's tier, bout and ticket.
    pub tier: Option<i64>,
    pub bout: Option<i64>,
    pub ticket: Option<String>,
    pub casual: bool,
    /// Each side's banner as the hall billed it, p0's and p1's (arenaOnline.js goTo's `banners`; mine is the realm's,
    /// added on the floor).
    pub banners: [Option<String>; 2],
    /// My account's banner while the bout was asked.
    pub mine: Option<String>,
    /// A ladder bout's step (arenaOnline.js goTo's `next`): its call, purse and title.
    pub next: Option<dfo_arena::arena::ladder::NextBout>,
    /// The hour's exhibition watched (`ex`): its hour.
    pub ex: Option<f64>,
    /// My `in` said in its room.
    pub sent: bool,
    /// A ladder bout: its ticket asked, and my level and banner for its `in`.
    pub asked: bool,
    pub lv: i64,
}

/// A private session I stand in (`sess`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub code: String,
    pub room: String,
    pub host: bool,
    pub sent: bool,
    /// The relay's last `pss`, as heard.
    pub state: Option<Value>,
    pub word: String,
}

/// Where the presence link should stand: a floor's room, or back where I stood before it.
#[derive(Clone, Debug, PartialEq)]
pub enum Move {
    Join(String),
    Back,
}

/// What a press reads besides its arguments.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ctx<'a> {
    /// The presence link's room, and whether its socket is open.
    pub here: Option<&'a str>,
    pub open: bool,
    pub signed_in: bool,
    pub guest: bool,
    pub level: i64,
    pub now: f64,
}

#[derive(Debug, Default)]
pub struct ArenaBook {
    pub hall: Hall,
    /// The hall link's socket is open (the app's link says so each frame).
    pub hall_open: bool,
    hall_wanted_at: Option<f64>,
    /// My last queue word, said again on a hall link come back.
    hall_q: Option<Value>,
    /// Hall words to send, oldest first.
    out: Vec<Value>,
    /// Presence-link words to send in the room I stand in.
    relay_out: Vec<Value>,
    pub board: Option<Value>,
    board_at: f64,
    board_asking: bool,
    asks: Vec<Ask>,
    pub bout: Option<Bout>,
    pub sess: Option<Session>,
    /// A session left, for the window's rejoin (`sessLast`): its words and code.
    sess_last: Option<(String, String)>,
    moves: Vec<Move>,
    /// The window's answer to its last press, numbered so the window shows each once.
    answer: (u64, bool, String),
    /// Lines for the chat.
    said: Vec<String>,
}

fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    let pre = format!("{key}=");
    args.iter()
        .find_map(|a| a.strip_prefix(&pre))
        .or_else(|| args.first().map(|a| a.split_once('=').map_or(a.as_str(), |(_, v)| v)))
}

fn rand_bytes(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    let _ = getrandom::fill(&mut b);
    b
}

impl ArenaBook {
    fn banner(&self) -> Option<String> {
        let b = self.board.as_ref()?.pointer("/me/banner")?.as_str()?;
        matches!(b, "red" | "blue").then(|| b.to_string())
    }

    fn say_back(&mut self, ok: bool, text: &str) -> UiRoute {
        self.answer = (self.answer.0 + 1, ok, text.to_string());
        UiRoute::Window
    }

    /// The window's last answer: its number, whether it went, its words.
    pub fn answer(&self) -> &(u64, bool, String) {
        &self.answer
    }

    /// `wantHall` and `askBoard`, as the window's `model()` asks them while it stands open.
    pub fn want(&mut self, now: f64) {
        self.hall_wanted_at = Some(now);
        if !self.board_asking && now - self.board_at >= BOARD_STALE_MS {
            self.ask_board(now);
        }
    }

    fn ask_board(&mut self, now: f64) {
        if let Ok(a) = crate::account_routes::account_arena_board() {
            self.board_asking = true;
            self.board_at = now;
            self.asks.push(a);
        }
    }

    /// Whether the hall link should stand: wanted lately, or I seek a bout.
    pub fn hall_wanted(&self, now: f64) -> bool {
        let seeking = matches!(self.hall.queue.as_str(), "queued" | "offer");
        seeking || self.hall_wanted_at.is_some_and(|t| now - t <= HALL_IDLE_MS)
    }

    /// The hall link let go: the hall is empty again.
    pub fn hall_closed(&mut self) {
        self.hall = Hall::default();
        self.hall_open = false;
    }

    /// The hall link came back open: my queue word said again (O5).
    pub fn hall_reopened(&mut self) {
        if let Some(q) = self.hall_q.clone().filter(|_| self.hall.queue == "queued") {
            self.out.push(q);
        }
    }

    pub fn take_out(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.out)
    }
    /// A cheer (1) or a boo (-1) from the stands of the bout I watch, down its room (arenaOnline.js `send.cheer`,
    /// `{ k: 'ch', c }`). Whether a bout stands to take it.
    pub fn cheer(&mut self, c: i64) -> bool {
        if self.bout.is_none() || (c != 1 && c != -1) {
            return false;
        }
        self.relay_out.push(json!({ "k": "ch", "c": c }));
        true
    }

    pub fn take_relay_out(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.relay_out)
    }
    pub fn take_moves(&mut self) -> Vec<Move> {
        std::mem::take(&mut self.moves)
    }
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }
    pub fn take_said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.said)
    }

    /// `act(kind, data)`: an online press. Its answer is the window's ([`ArenaBook::answer`]).
    pub fn press(&mut self, kind: &str, args: &[String], c: &Ctx) -> UiRoute {
        if kind.starts_with("priv") {
            return self.session_act(kind, args, c);
        }
        match kind {
            "queue" | "casual" => {
                if self.sess.is_some() {
                    return self.say_back(false, o::PRIV_IN);
                }
                if c.guest {
                    return self.say_back(false, o::WHY_GUEST);
                }
                if self.bout.is_some() {
                    return self.say_back(false, o::WHY_BUSY);
                }
                self.hall_wanted_at = Some(c.now);
                if !self.hall_open {
                    return self.say_back(false, o::HALL_WAIT);
                }
                let mut q = json!({ "k": "q", "lv": c.level.max(1) });
                if let Some(b) = self.banner() {
                    q["b"] = json!(b);
                }
                if kind == "casual" {
                    q["u"] = json!(1);
                }
                self.out.push(q.clone());
                self.hall_q = Some(q);
                self.say_back(true, o::queue_state("queued").unwrap_or(""))
            }
            "unqueue" => {
                self.out.push(json!({ "k": "x" }));
                self.hall.queue = "idle".into();
                self.hall.offer = None;
                self.hall_q = None;
                self.say_back(true, o::LEAVE_QUEUE)
            }
            "accept" | "decline" => {
                let Some(off) = self.hall.offer.as_ref().map(|f| f.o.clone()) else {
                    return self.say_back(false, arena_no_text("lapsed").unwrap_or(""));
                };
                let yes = kind == "accept";
                self.out.push(json!({ "k": if yes { "y" } else { "n" }, "o": off }));
                if !yes {
                    self.hall.queue = "idle".into();
                    self.hall.offer = None;
                }
                self.say_back(true, if yes { o::ACCEPT } else { o::DECLINE })
            }
            // the stands: a bout on the hall's list, or the hour's exhibition (its own room, as the Herald's Watch)
            "spectate" => {
                if self.bout.is_some() {
                    return self.say_back(false, o::WHY_BUSY);
                }
                let Some(id) = arg(args, "o").filter(|x| !x.is_empty()) else {
                    return self.say_back(false, o::BOUT_OVER);
                };
                let entry = self.hall.live.iter().find(|x| x.o == id);
                if let Some(h) = entry.filter(|x| x.kind == "ex").map(|x| x.h) {
                    let Some(h) = h else { return self.say_back(false, o::BOUT_OVER) };
                    self.watch_hour(h as f64);
                    return self.say_back(true, "");
                }
                let b = Bout {
                    o: id.to_string(),
                    room: arena_bout_room(id),
                    kind: "watch",
                    side: None,
                    tier: None,
                    bout: None,
                    ticket: None,
                    casual: false,
                    banners: [entry.and_then(|e| e.a.as_ref()?.b.clone()), entry.and_then(|e| e.b.as_ref()?.b.clone())],
                    mine: self.banner(),
                    next: None,
                    ex: None,
                    sent: false,
                    asked: false,
                    lv: 1,
                };
                self.go_to(b);
                self.say_back(true, "")
            }
            // arenaGate.js heraldAct('watch'): the hour's exhibition from the stands (the window's card names its hour)
            "watch" => {
                if self.bout.is_some() {
                    return self.say_back(false, o::WHY_BUSY);
                }
                let Some(h) = arg(args, "hour").and_then(|h| h.parse::<f64>().ok()) else {
                    return self.say_back(false, o::BOUT_OVER);
                };
                self.watch_hour(h);
                self.say_back(true, "")
            }
            "fight" => self.fight_ladder(c),
            _ => UiRoute::Unported("arenaOnline.js act: this press is not the hall's"),
        }
    }

    /// `sessionAct`: a private session's presses.
    fn session_act(&mut self, kind: &str, args: &[String], c: &Ctx) -> UiRoute {
        if kind == "privHost" || kind == "privJoin" {
            if !c.signed_in || !c.open {
                return self.say_back(false, o::PRIV_SIGN_IN);
            }
            if self.sess.is_some() {
                return self.say_back(false, o::PRIV_IN);
            }
            if self.bout.is_some() {
                return self.say_back(false, o::WHY_BUSY);
            }
            if matches!(self.hall.queue.as_str(), "queued" | "offer") {
                return self.say_back(false, o::PRIV_QUEUED);
            }
            let (code, host) = if kind == "privHost" {
                if c.guest {
                    return self.say_back(false, arena_no_text("host guest").unwrap_or(""));
                }
                (arena_private_code(rand_bytes), true)
            } else {
                let code = private_code_typed(arg(args, "code").unwrap_or(""));
                if !arena_private_code_ok(&code) {
                    return self.say_back(false, o::PRIV_BAD_CODE);
                }
                (code, false)
            };
            self.enter_session(code, host);
            return self.say_back(true, "");
        }
        let Some(s) = self.sess.as_mut() else {
            return self.say_back(false, arena_no_text("no session").unwrap_or(""));
        };
        if kind == "privLeave" {
            self.leave_session(true, "");
            return self.say_back(true, "");
        }
        let host = s.state.as_ref().and_then(|p| p.get("h")).and_then(Value::as_i64) == Some(1);
        if !host {
            return self.say_back(false, arena_no_text("host only").unwrap_or(""));
        }
        s.word.clear();
        let w = match kind {
            "privPick" => {
                let mut w = json!({ "k": "ps", "a": "pick" });
                for k in ["r", "b"] {
                    if let Some(v) = args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))) {
                        w[k] = json!(v);
                    }
                }
                w
            }
            "privKick" => json!({ "k": "ps", "a": "kick", "m": arg(args, "m").unwrap_or("") }),
            "privGo" => json!({ "k": "ps", "a": "go" }),
            "privVoid" => json!({ "k": "ps", "a": "void" }),
            "privClose" => json!({ "k": "ps", "a": "close" }),
            "privLock" => json!({ "k": "ps", "a": "lock", "l": i64::from(arg(args, "l") != Some("0")) }),
            _ => return self.say_back(false, ""),
        };
        if c.here != Some(s.room.as_str()) || !c.open {
            return self.say_back(false, o::HALL_WAIT);
        }
        self.relay_out.push(w);
        self.say_back(true, "")
    }

    /// `enterSession`: the session's room joined, its hello said once I stand in it.
    fn enter_session(&mut self, code: String, host: bool) {
        let room = arena_private_room(&code);
        self.said.push(o::priv_entering(&code));
        self.moves.push(Move::Join(room.clone()));
        self.sess = Some(Session { code, room, host, ..Session::default() });
        self.sess_last = None;
    }

    /// `leaveSession`: out of the session, and (`leave`) back where I stood.
    fn leave_session(&mut self, leave: bool, text: &str) {
        if let Some(s) = self.sess.take() {
            self.sess_last = Some((text.to_string(), s.code));
        }
        if leave {
            self.moves.push(Move::Back);
        }
    }

    /// `goTo`: the bout's room joined (its floor scene is the app's).
    fn go_to(&mut self, b: Bout) {
        self.moves.push(Move::Join(b.room.clone()));
        self.bout = Some(b);
    }

    /// `fightLadder`: the account's climb's next bout, fought in its own room once the service's ticket is in.
    fn fight_ladder(&mut self, c: &Ctx) -> UiRoute {
        use dfo_arena::arena::ladder::{arena_ladder_restore, next_ladder_bout};
        if self.bout.is_some() {
            return self.say_back(false, o::WHY_BUSY);
        }
        let Some(board) = self.board.as_ref() else {
            self.ask_board(c.now);
            return self.say_back(false, o::CLIMB_WAIT);
        };
        let climb = arena_ladder_restore(board.pointer("/me/ladder").unwrap_or(&Value::Null));
        let Some(next) = next_ladder_bout(&climb) else {
            return self.say_back(false, dfo_arena::arena::text::herald::LADDER_DONE);
        };
        if c.guest {
            return self.say_back(false, o::GUEST_LADDER);
        }
        let mut id = [0u8; 8];
        id.copy_from_slice(&rand_bytes(8));
        let o = dfo_arena::arena::scenes::new_bout_id(id);
        let room = arena_bout_room(&o);
        let b = Bout {
            o,
            room,
            kind: "pve",
            side: None,
            tier: Some(next.tier),
            bout: Some(next.bout),
            ticket: None,
            casual: false,
            banners: [None, None],
            mine: self.banner(),
            next: Some(next.clone()),
            ex: None,
            sent: false,
            asked: false,
            lv: c.level.max(1),
        };
        self.go_to(b);
        self.say_back(true, "")
    }

    /// The hour's exhibition watched from the stands (arenaOnline.js exhibitionBout): its id, its room (`x<hour>`),
    /// entered as a watcher.
    fn watch_hour(&mut self, hour: f64) {
        let room = dfo_arena::duel::arena_law::arena_exhibition_room(hour);
        let o = dfo_arena::duel::arena_exhibition::exhibition_bout_id(hour);
        let b = Bout {
            o,
            room,
            kind: "watch",
            side: None,
            tier: None,
            bout: None,
            ticket: None,
            casual: false,
            banners: [Some("red".into()), Some("blue".into())],
            mine: self.banner(),
            next: None,
            ex: Some(hour),
            sent: false,
            asked: false,
            lv: 1,
        };
        self.go_to(b);
    }

    /// `endBout`: the bout let go, and back where I stood.
    fn end_bout(&mut self) {
        if self.bout.take().is_some() {
            self.moves.push(Move::Back);
        }
    }

    /// `hallWord`: a word heard on the hall link.
    pub fn heard_hall(&mut self, w: &Value, now: f64) {
        let Ok(word) = serde_json::from_value::<ArenaOut>(w.clone()) else { return };
        self.hall = fold_hall(&self.hall, Some(&word), now, 0.0);
        match &word {
            ArenaOut::QueueOut { m } if !m.is_empty() && m != "left" => {
                self.said.push(arena_no_text(m).map_or_else(|| m.clone(), str::to_string));
                self.hall_q = None;
            }
            ArenaOut::Offer { vs, .. } => {
                let r = vs.r.map_or_else(|| "?".to_string(), |r| r.to_string());
                self.said.push(o::offer_line(vs.n.as_deref().unwrap_or(""), &r));
            }
            ArenaOut::Go { o, side, u, vs } => {
                self.hall_q = None;
                let room = arena_bout_room(o);
                let casual = *u == Some(1);
                let bout = Bout {
                    o: o.clone(),
                    room,
                    kind: "pvp",
                    side: Some(*side),
                    tier: None,
                    bout: None,
                    ticket: None,
                    casual,
                    banners: if *side == 0 { [None, vs.b.clone()] } else { [vs.b.clone(), None] },
                    mine: self.banner(),
                    next: None,
                    ex: None,
                    sent: false,
                    asked: false,
                    lv: 1,
                };
                self.go_to(bout);
            }
            _ => {}
        }
    }

    /// A word heard in the room the presence link stands in: a session's state, a bout's end.
    pub fn heard_room(&mut self, w: &Value, room: Option<&str>) {
        let Ok(word) = serde_json::from_value::<ArenaOut>(w.clone()) else { return };
        match &word {
            ArenaOut::Session(_) => {
                if let Some(s) = self.sess.as_mut().filter(|s| Some(s.room.as_str()) == room) {
                    s.state = Some(w.clone());
                }
            }
            ArenaOut::No { m } => {
                if let Some(s) = self.sess.as_mut().filter(|s| Some(s.room.as_str()) == room) {
                    s.word = arena_no_text(m).unwrap_or(m).to_string();
                    if matches!(m.as_str(), "removed" | "closed") {
                        let t = s.word.clone();
                        self.leave_session(true, &t);
                    }
                    return;
                }
                if self.bout.as_ref().is_some_and(|b| Some(b.room.as_str()) == room) {
                    self.said.push(arena_no_text(m).unwrap_or(m).to_string());
                    if matches!(m.as_str(), "no bout" | "void" | "no contest") {
                        self.end_bout();
                    }
                }
            }
            _ => {
                let ended = dfo_arena::duel::arena_link::verdict_of_word(Some(&word)).is_some();
                if ended && self.bout.as_ref().is_some_and(|b| Some(b.room.as_str()) == room) {
                    if self.bout.as_ref().is_some_and(|b| b.casual) {
                        self.said.push(o::CASUAL_END.into());
                    }
                    let now = self.board_at + BOARD_STALE_MS;
                    self.ask_board(now);
                    self.end_bout();
                }
            }
        }
    }

    /// One frame on the presence link: my `in` (a bout) or my hello (a session) said once I stand in its room.
    pub fn frame(&mut self, here: Option<&str>, open: bool) {
        if let Some(s) = self.sess.as_mut() {
            if here != Some(s.room.as_str()) || !open {
                s.sent = false;
            } else if !s.sent {
                let a = if s.host && s.state.is_none() { "open" } else { "join" };
                let mut w = json!({ "k": "ps", "a": a });
                if let Some(b) = self.board.as_ref().and_then(|b| b.pointer("/me/banner")).and_then(Value::as_str) {
                    if matches!(b, "red" | "blue") {
                        w["bn"] = json!(b);
                    }
                }
                self.relay_out.push(w);
                s.sent = true;
            }
        }
        // a room I stand in with no session is a session's (sessionTick C3): adopted
        if self.sess.is_none() && open {
            if let Some(code) = here.and_then(arena_private_code_of) {
                let room = here.unwrap_or_default().to_string();
                self.sess = Some(Session { code: code.to_string(), room, ..Session::default() });
            }
        }
        let Some(b) = self.bout.as_mut() else { return };
        if here != Some(b.room.as_str()) || !open {
            b.sent = false;
            return;
        }
        // askTicket: asked once the floor is entered and the bout still mine
        if b.kind == "pve" && !b.asked {
            b.asked = true;
            let (t, n, o) = (json!(b.tier), json!(b.bout), json!(b.o));
            if let Ok(a) = crate::account_routes::account_arena_attempt(&t, &n, &o) {
                self.asks.push(a);
            }
        }
        if b.sent || (b.kind == "pve" && b.ticket.is_none()) {
            return;
        }
        let w = match b.kind {
            "watch" => json!({ "k": "in", "r": "s" }),
            "pve" => {
                let mut w = json!({ "k": "in", "r": "f", "tier": b.tier, "bout": b.bout, "lv": b.lv, "z": b.ticket });
                if let Some(bn) = self.board.as_ref().and_then(|x| x.pointer("/me/banner")).and_then(Value::as_str) {
                    if matches!(bn, "red" | "blue") {
                        w["b"] = json!(bn);
                    }
                }
                w
            }
            _ => json!({ "k": "in", "r": "f" }),
        };
        self.relay_out.push(w);
        b.sent = true;
    }

    /// The service's answer to one of the book's asks. Whether it was one.
    pub fn heard_account(&mut self, route: &str, answer: &Value) -> bool {
        if route == "accountArena.attempt" {
            let tk = answer
                .pointer("/data/ticket")
                .and_then(Value::as_str)
                .filter(|_| answer.get("ok") == Some(&Value::Bool(true)));
            match (tk, self.bout.as_mut().filter(|b| b.kind == "pve")) {
                (Some(t), Some(b)) => b.ticket = Some(t.to_string()),
                (None, Some(_)) => {
                    let err = answer.get("error").and_then(Value::as_str).unwrap_or("");
                    if err == "order" {
                        let now = self.board_at + BOARD_STALE_MS;
                        self.ask_board(now);
                    }
                    let line = if matches!(err, "order" | "ladder-needs-account") {
                        crate::account::account_refusal_text(err)
                    } else {
                        dfo_arena::arena::text::online::TICKET_FAIL
                    };
                    self.said.push(line.to_string());
                    self.end_bout();
                }
                _ => {}
            }
            return true;
        }
        if route != "accountArena.board" {
            return false;
        }
        self.board_asking = false;
        if answer.get("ok") == Some(&Value::Bool(true)) {
            if let Some(d) = answer.get("data").filter(|d| !d.is_null()) {
                self.board = Some(d.clone());
            }
        }
        true
    }

    /// `model()`: the window's online half.
    pub fn model(&self, guest: bool, now: f64, now_s: f64) -> Value {
        let mut hall = serde_json::to_value(&self.hall).unwrap_or(Value::Null);
        hall["status"] = json!(if self.hall_open { "open" } else { "off" });
        let session = match (&self.sess, &self.sess_last) {
            (Some(s), _) => json!({
                "in": true, "code": s.code,
                "host": s.state.as_ref().map_or(s.host, |p| p.get("h").and_then(Value::as_i64) == Some(1)),
                "state": s.state, "word": s.word,
            }),
            (None, last) => json!({
                "in": false,
                "word": last.as_ref().map_or("", |l| l.0.as_str()),
                "back": last.as_ref().map_or("", |l| l.1.as_str()),
            }),
        };
        json!({
            "board": self.board,
            "hall": hall,
            "guest": guest,
            "busy": self.bout.is_some() || self.sess.is_some(),
            "inSession": self.sess.is_some(),
            "now": now,
            "nowS": now_s,
            "session": session,
        })
    }
}

/// The route of an arena press the book does not take (dfo-app panels::arena_gate sends the rest to the book).
pub fn route(kind: &str) -> UiRoute {
    UiRoute::Unported(match kind {
        "wager" => "arenaGate.js wager: the book's stake has no realm act (the save's arenaBook)",
        _ => return UiRoute::Refused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx<'static> {
        Ctx { here: Some("cell:1,2"), open: true, signed_in: true, guest: false, level: 7, now: 1000.0 }
    }

    #[test]
    fn the_queue_waits_for_the_hall_then_says_its_word() {
        let mut b = ArenaBook::default();
        b.press("queue", &[], &ctx());
        assert_eq!(b.answer().2, o::HALL_WAIT);
        assert!(b.hall_wanted(1000.0));
        b.hall_open = true;
        b.press("casual", &[], &ctx());
        assert_eq!(b.take_out(), vec![json!({ "k": "q", "lv": 7, "u": 1 })]);
        assert_eq!(b.answer().2, "Searching");
        b.heard_hall(
            &json!({ "k": "of", "o": "abc123def456", "vs": { "n": "Ysolde", "r": 1210 }, "until": 5000 }),
            1.0,
        );
        assert_eq!(b.hall.queue, "offer");
        b.press("accept", &[], &ctx());
        assert_eq!(b.take_out(), vec![json!({ "k": "y", "o": "abc123def456" })]);
        b.heard_hall(&json!({ "k": "go", "o": "abc123def456", "side": 1, "vs": { "n": "Ysolde" } }), 2.0);
        assert_eq!(b.take_moves(), vec![Move::Join(arena_bout_room("abc123def456"))]);
        b.frame(Some(&arena_bout_room("abc123def456")), true);
        assert_eq!(b.take_relay_out(), vec![json!({ "k": "in", "r": "f" })]);
        b.heard_room(&json!({ "k": "no", "m": "void" }), Some(&arena_bout_room("abc123def456")));
        assert_eq!(b.take_moves(), vec![Move::Back]);
    }

    #[test]
    fn the_stands_go_to_a_watched_bouts_room_or_the_hours() {
        let mut b = ArenaBook::default();
        b.press("watch", &["14".into()], &ctx());
        assert_eq!(b.take_moves(), vec![Move::Join("arena:x14".into())]);
        b.frame(Some("arena:x14"), true);
        assert_eq!(b.take_relay_out(), vec![json!({ "k": "in", "r": "s" })]);
        b.press("spectate", &["abc123def456".into()], &ctx());
        assert_eq!(b.answer().2, o::WHY_BUSY);
        b.bout = None;
        b.press("spectate", &["abc123def456".into()], &ctx());
        assert_eq!(b.take_moves(), vec![Move::Join(arena_bout_room("abc123def456"))]);
    }

    #[test]
    fn a_ladder_bout_asks_its_ticket_in_its_room_and_says_in_with_it() {
        let mut b = ArenaBook::default();
        b.press("fight", &[], &ctx());
        assert_eq!(b.answer().2, o::CLIMB_WAIT);
        assert_eq!(b.take_asks().len(), 1, "the board asked");
        b.heard_account("accountArena.board", &json!({ "ok": true, "data": { "me": { "banner": "red" } } }));
        b.press("fight", &[], &ctx());
        let Some(Move::Join(room)) = b.take_moves().pop() else { panic!("the ladder floor") };
        b.frame(Some(&room), true);
        assert_eq!(b.take_asks()[0].route, "accountArena.attempt");
        assert!(b.take_relay_out().is_empty(), "no in before the ticket");
        b.heard_account("accountArena.attempt", &json!({ "ok": true, "data": { "ticket": "tk1" } }));
        b.frame(Some(&room), true);
        let w = b.take_relay_out().pop().expect("the in");
        assert_eq!(
            (w["z"].as_str(), w["tier"].as_i64(), w["b"].as_str(), w["lv"].as_i64()),
            (Some("tk1"), Some(0), Some("red"), Some(7))
        );
    }

    #[test]
    fn a_private_session_is_joined_by_its_code_and_its_host_words_wait_for_its_room() {
        let mut b = ArenaBook::default();
        b.press("privJoin", &["code=abc-def".into()], &ctx());
        let room = arena_private_room("ABCDEF");
        assert_eq!(b.take_moves(), vec![Move::Join(room.clone())]);
        b.frame(Some(&room), true);
        assert_eq!(b.take_relay_out(), vec![json!({ "k": "ps", "a": "join" })]);
        b.press("privGo", &[], &Ctx { here: Some(&room), ..ctx() });
        assert_eq!(b.answer().2, arena_no_text("host only").unwrap());
        b.press("privLeave", &[], &ctx());
        assert_eq!(b.take_moves(), vec![Move::Back]);
    }
}
