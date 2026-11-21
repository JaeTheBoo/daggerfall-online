//! The game server session: `src/scenes/gsShadowHost.js` createGsShadowHost's own socket - where the page opens it
//! (a dungeon's, a building's or, when the server takes it, a cell's room), its token and hello, the motor's frames
//! batched every SEND_MS into `in` frames (at most IN_FRAMES_MAX a batch), a fix obeyed, the relay id renewed, the
//! pass asked again (`src/scenes/gsPassAsk.js`), and its closes and retries - as a pure state machine like `relay`.
//!
//! The motor is the caller's: before each motor update it asks [`GsSession::before_update`] for a fix to stand the
//! body at, and after it reports the motor's word in [`GsSession::after_update`]. A placement the game makes (a spawn,
//! a push) is told with [`GsSession::anchor`]. The feature hosts riding the same socket (foes, loot, vitals, wear,
//! magic, the led foes: [`crate::gs_hosts`]) are not here: their frames come out as [`GsEvent::Frame`], their
//! stops as [`GsEvent::Stopped`], and they send through [`GsSession::send_frame`]; the ones that pump with the
//! session's own pump in [`GsSession::after_update_with`]'s hook.

use crate::js::{is_safe_integer, number, stringify};
use crate::relay::{MinterHooks, RelaySession, SockId};
use crate::rooms;
use dfo_wire::gs::pure::{encode_frame, MotorInput};
use serde_json::{json, Map, Value};

/// `SEND_MS`: the most often an `in` batch goes.
pub const SEND_MS: f64 = 50.0;
/// `RETRY_MS`: the wait after a lost or refused socket.
pub const RETRY_MS: f64 = 3000.0;
/// `src/net/gsWire.js` IN_FRAMES_MAX: the most frames a batch carries; a batch this full goes at once.
pub const IN_FRAMES_MAX: usize = 64;
/// `src/net/gsWire.js` COORD_MAX.
pub const COORD_MAX: f64 = 1e7;
/// `CLOSE_ROOM_SHUT`: the server's reach does not hold this room.
pub const CLOSE_ROOM_SHUT: u16 = 4003;
/// `src/net/gsWire.js` CLOSE_NO_WALLS: the server has no walls for the room.
pub const CLOSE_NO_WALLS: u16 = 4004;
/// `src/net/pageBuild.js` CLOSE_OLD_PAGE: a server of a newer build seats no page of this one.
pub const CLOSE_OLD_PAGE: u16 = 4005;
/// `GS_TOKEN_ROOM`: the room the minter keeps the game server under.
pub const GS_TOKEN_ROOM: &str = "gs";
/// `src/net/gsPass.js` GS_PASS_RENEW_S.
pub const GS_PASS_RENEW_S: f64 = 3600.0;
/// `src/net/gsPass.js` GS_PASS_ASK_MS.
pub const GS_PASS_ASK_MS: f64 = 30_000.0;
/// `src/scenes/gsPassAsk.js` PASS_ASK_MAX_MS.
pub const PASS_ASK_MAX_MS: f64 = 600_000.0;
/// `src/scenes/gsPassAsk.js` PASS_ASK_SLACK_MS.
pub const PASS_ASK_SLACK_MS: f64 = 2000.0;

/// What the session wants done.
#[derive(Debug, Clone, PartialEq)]
pub enum GsEffect {
    /// Open a socket to the server's `/play`.
    Open { sock: SockId, url: String },
    /// Send one text frame.
    Send { sock: SockId, text: String },
    /// Close a socket.
    Close { sock: SockId, code: u16, reason: String },
    /// Mint a token from the relay session's minter, for [`GS_TOKEN_ROOM`]; answer with [`GsSession::on_minted`].
    Mint { room: String },
    /// Tell the minter the hello carried `tok` (`opened(GS_TOKEN_ROOM, tok)`).
    Opened { tok: String },
    /// Ask the relay to seal the game server pass again (`askGsPass`).
    AskGsPass,
}

/// What the session heard.
#[derive(Debug, Clone, PartialEq)]
pub enum GsEvent {
    /// The server welcomed the seat.
    Welcome(Value),
    /// The server does not run the open world: the page's fights there stay its own for the page's life.
    CellsServed(bool),
    /// The server has no walls for the room (run gs_place).
    NoWalls(String),
    /// The server is of a newer build: the page is out of date.
    PageOutdated,
    /// A frame for a feature host (foes, loot, vitals...).
    Frame(Value),
    /// The socket closed or left the room: the feature hosts stop.
    Stopped,
}

/// Where the room's frame stands (`roomFrame`): `at` for a dungeon or a building; `None` for the open world, whose
/// point the caller gives in the world's metres ([`MotorReport::world`]). `turn` is the frame's `[m0, m2, m8, m10]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoomFrame {
    /// The frame's origin in the page's scene, or None for the open world's frame.
    pub at: Option<[f64; 3]>,
    /// The frame's turn, for the server to check against its own.
    pub turn: Option<[f64; 4]>,
}

/// The motor's word after an update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotorReport {
    /// Where the body stands, in the page's scene.
    pub pos: [f64; 3],
    /// The body jumped on this update.
    pub jumped: bool,
    /// The motor's step clock (`_acc`).
    pub acc: f64,
    /// The water's surface, when the body is in a room with water.
    pub water: Option<f64>,
    /// Movement the server does not model (`unmodelled(motor, held)`), with [`GsSession::held`].
    pub unmodelled: bool,
    /// The body's point in the open world's metres, for a cell (`worldMetres(toWorld(pos))`).
    pub world: Option<[f64; 3]>,
}

/// What the page knows at this pump.
#[derive(Debug, Clone, Default)]
pub struct PumpContext {
    /// The relay session's room.
    pub room: Option<String>,
    /// The relay session's id.
    pub id: Option<String>,
    /// The relay's pass: `(room, pass)`.
    pub pass: Option<(String, String)>,
    /// The room's frame, or None while a building is still being built.
    pub frame: Option<RoomFrame>,
    /// The weapon is sheathed in the dungeon's hands.
    pub sheathed: bool,
    /// The relay will take a `gp` ask now (`askGsPass()` answers true).
    pub pass_askable: bool,
    /// The wall clock, seconds.
    pub wall_s: f64,
}

impl PumpContext {
    /// What the page knows at this pump, the relay's part read off its session (`session().room`, `.id`, `.gsPass`,
    /// and whether `askGsPass()` would ask now); the room's frame, the hands and the wall clock are the game's.
    pub fn from_relay(relay: &RelaySession, frame: Option<RoomFrame>, sheathed: bool, wall_s: f64) -> Self {
        Self {
            room: relay.room.clone(),
            id: Some(relay.id.clone()).filter(|id| !id.is_empty()),
            pass: relay.gs_pass.clone(),
            frame,
            sheathed,
            pass_askable: relay.gs_pass_askable(),
            wall_s,
        }
    }
}

/// The hello's parts the game supplies: the stats (with the jump), the sheet, the vitals' fields, the build tag.
#[derive(Debug, Clone, Default)]
pub struct HelloParts {
    /// `{speed, running, swimming, jump}`.
    pub stats: Value,
    /// The character sheet, when the server may read it.
    pub sheet: Option<Value>,
    /// The vitals host's fields (`vitals.hello()`).
    pub vitals: Map<String, Value>,
    /// The page's build tag.
    pub bt: String,
}

#[derive(Debug, Clone)]
struct PassAsk {
    unnamed: bool,
    at: f64,
    wait: f64,
    seen: Option<String>,
    ends: Option<f64>,
}

impl PassAsk {
    fn new() -> Self {
        Self { unnamed: false, at: f64::NEG_INFINITY, wait: GS_PASS_ASK_MS + PASS_ASK_SLACK_MS, seen: None, ends: None }
    }
    fn heard(&mut self, named: bool) {
        self.unnamed = !named;
        if named {
            self.wait = GS_PASS_ASK_MS + PASS_ASK_SLACK_MS;
        }
    }
    /// Whether to ask now.
    fn pump(&mut self, pass: Option<&str>, now: f64, wall_s: f64, askable: bool) -> bool {
        if pass.map(str::to_string) != self.seen {
            self.seen = pass.map(str::to_string);
            self.ends = pass.and_then(gs_pass_expiry);
        }
        if !self.unnamed && self.ends.is_none_or(|e| e - wall_s > GS_PASS_RENEW_S) {
            return false;
        }
        if now - self.at < self.wait || !askable {
            return false;
        }
        if self.at > f64::NEG_INFINITY {
            self.wait = (self.wait * 2.0).min(PASS_ASK_MAX_MS);
        }
        self.at = now;
        true
    }
}

/// `src/net/gsPass.js` gsPassExpiry: the end a pass says (its body's fifth field), unchecked.
pub fn gs_pass_expiry(pass: &str) -> Option<f64> {
    if dfo_wire::relay::js_len(pass) > 512 {
        return None;
    }
    let body = &pass[..pass.find('.').unwrap_or(0)];
    let bytes = unb64u(body)?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    let e = v.as_array()?.get(4)?;
    is_safe_integer(Some(e)).then(|| number(Some(e)))
}

fn unb64u(text: &str) -> Option<Vec<u8>> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return None;
    }
    let val = |b: u8| -> u32 {
        match b {
            b'A'..=b'Z' => u32::from(b - b'A'),
            b'a'..=b'z' => u32::from(b - b'a') + 26,
            b'0'..=b'9' => u32::from(b - b'0') + 52,
            b'-' => 62,
            _ => 63,
        }
    };
    if text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        let n = chunk.iter().enumerate().fold(0u32, |a, (i, b)| a | val(*b) << (18 - 6 * i));
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..chunk.len() - 1]);
    }
    Some(out)
}

/// `src/net/gsWire.js` readFix: a fix's stamp, place and why, or None.
pub fn read_fix(f: &Value) -> Option<(i64, [f64; 3], String)> {
    let n = f.get("n");
    if !is_safe_integer(n) || number(n) < 1.0 {
        return None;
    }
    let p = f.get("p")?.as_array()?;
    if p.len() != 3 {
        return None;
    }
    let mut at = [0.0; 3];
    for (i, c) in p.iter().enumerate() {
        let v = c.as_f64().filter(|v| v.is_finite() && v.abs() < COORD_MAX)?;
        at[i] = v;
    }
    let why = f
        .get("why")
        .and_then(Value::as_str)
        .map(|s| s.encode_utf16().take(16).collect::<Vec<_>>())
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default();
    Some((number(n) as i64, at, why))
}

fn id_ok(id: &str) -> bool {
    (4..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// One page's game server session.
/// The most sent frames kept for the feel between takes.
const SAID_KEPT: usize = 256;

pub struct GsSession {
    play_url: String,
    cells: bool,
    rand: Box<dyn FnMut() -> f64 + Send>,
    ws: Option<SockId>,
    next_sock: SockId,
    ws_room: Option<String>,
    open: bool,
    retry_at: f64,
    last_send: f64,
    frames: Vec<[f64; 6]>,
    jumps: Vec<usize>,
    free: bool,
    anchor: bool,
    failed: bool,
    unminted: bool,
    held: Option<Value>,
    enforce: bool,
    fix_n: i64,
    fix: Option<(i64, [f64; 3], String)>,
    named: Option<String>,
    pass_sent: Option<String>,
    minted: Option<String>,
    pass_ask: PassAsk,
    effects: Vec<GsEffect>,
    events: Vec<GsEvent>,
    minter: Option<Box<dyn MinterHooks>>,
    /// The feature frames sent since the last take (the combat feel's `said`, combatFeelHost.js).
    said: Vec<Value>,
}

impl GsSession {
    /// A session for the server at `url` (the page's `?gs=`); `cells` when the page can tell a scene point in the
    /// map's units (`toWorld`), so a cell is joined too.
    pub fn new(url: &str, cells: bool, rand: Box<dyn FnMut() -> f64 + Send>) -> Self {
        let play_url = if url.ends_with("/play") {
            url.to_string()
        } else {
            format!("{}/play", url.strip_suffix('/').unwrap_or(url))
        };
        Self {
            play_url,
            cells,
            rand,
            ws: None,
            next_sock: 1,
            ws_room: None,
            open: false,
            retry_at: 0.0,
            last_send: 0.0,
            frames: Vec::new(),
            jumps: Vec::new(),
            free: false,
            anchor: true,
            failed: false,
            unminted: false,
            held: None,
            enforce: false,
            fix_n: 0,
            fix: None,
            named: None,
            pass_sent: None,
            minted: None,
            pass_ask: PassAsk::new(),
            effects: Vec::new(),
            said: Vec::new(),
            events: Vec::new(),
            minter: None,
        }
    }

    /// What the driver must do, in order.
    pub fn take_effects(&mut self) -> Vec<GsEffect> {
        std::mem::take(&mut self.effects)
    }
    /// The feature frames sent since the last take, oldest first.
    pub fn take_said(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.said)
    }
    /// What the session heard, in order.
    pub fn take_events(&mut self) -> Vec<GsEvent> {
        std::mem::take(&mut self.events)
    }
    /// The server's `/play` address.
    pub fn url(&self) -> &str {
        &self.play_url
    }
    /// The room the seat is for.
    pub fn room(&self) -> Option<&str> {
        self.ws_room.as_deref()
    }
    /// Welcomed and open.
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// The welcome said the server corrects movement.
    pub fn enforce(&self) -> bool {
        self.enforce
    }
    /// The last fix this body obeyed.
    pub fn fix_n(&self) -> i64 {
        self.fix_n
    }
    /// The stats the server runs this body on, for `unmodelled`.
    pub fn held(&self) -> Option<&Value> {
        self.held.as_ref()
    }
    /// Whether this server takes the open world's cells.
    pub fn cells(&self) -> bool {
        self.cells
    }

    /// A placement of the game's own (a spawn, a push, a carry): the server is told where the body stands.
    pub fn anchor(&mut self) {
        self.anchor = true;
    }

    /// Before a motor update: the place a waiting fix stands the body at (through the motor's spawn, which is not
    /// a placement to tell of: no [`GsSession::anchor`] for it), in the page's scene.
    pub fn before_update(&mut self, frame: Option<&RoomFrame>) -> Option<[f64; 3]> {
        self.fix.as_ref()?;
        let at = if self.open { frame.and_then(|f| f.at) } else { None }?;
        let (n, p, _) = self.fix.take()?;
        self.fix_n = n;
        self.frames.clear();
        self.jumps.clear();
        self.free = false;
        self.anchor = false;
        Some([p[0] + at[0], p[1] + at[1], p[2] + at[2]])
    }

    /// After a motor update: its frame batched, then the pump.
    #[allow(clippy::too_many_arguments)]
    pub fn after_update(
        &mut self,
        now: f64,
        dt: f64,
        input: &MotorInput,
        yaw: f64,
        pitch: f64,
        motor: &MotorReport,
        ctx: &PumpContext,
    ) {
        self.after_update_with(now, dt, input, yaw, pitch, motor, ctx, &mut |_| {});
    }

    /// [`GsSession::after_update`], with `hosts` pumping the feature hosts while the socket is open: after the id and
    /// the pass, before the batch, as the JS pump runs them.
    #[allow(clippy::too_many_arguments)]
    pub fn after_update_with(
        &mut self,
        now: f64,
        dt: f64,
        input: &MotorInput,
        yaw: f64,
        pitch: f64,
        motor: &MotorReport,
        ctx: &PumpContext,
        hosts: &mut dyn FnMut(&mut GsSession),
    ) {
        if motor.jumped {
            self.jumps.push(self.frames.len());
        }
        self.frames.push(encode_frame(dt, input, yaw, pitch));
        if motor.unmodelled {
            self.free = true;
        }
        self.pump(now, motor, ctx, hosts);
    }

    fn pass_of(&self, ctx: &PumpContext) -> Option<String> {
        ctx.pass.as_ref().filter(|(r, _)| Some(r) == self.ws_room.as_ref()).map(|(_, p)| p.clone())
    }

    fn pump(&mut self, now: f64, motor: &MotorReport, ctx: &PumpContext, hosts: &mut dyn FnMut(&mut GsSession)) {
        if ctx.room != self.ws_room && now >= self.retry_at {
            self.connect(ctx.room.clone());
        }
        if self.open {
            self.renew_id(ctx, now);
            let pass = self.pass_of(ctx);
            if self.pass_ask.pump(pass.as_deref(), now, ctx.wall_s, ctx.pass_askable) {
                self.effects.push(GsEffect::AskGsPass);
            }
            hosts(self);
        }
        let frame = if self.open { ctx.frame } else { None };
        let Some(frame) = frame else {
            self.frames.clear();
            self.jumps.clear();
            self.anchor = true;
            return;
        };
        if now - self.last_send < SEND_MS && self.frames.len() < IN_FRAMES_MAX {
            return;
        }
        let (p, w) = match frame.at {
            Some(at) => (
                Some([motor.pos[0] - at[0], motor.pos[1] - at[1], motor.pos[2] - at[2]]),
                motor.water.map(|y| y - at[1]),
            ),
            None => (motor.world, None),
        };
        let mut f = Map::new();
        f.insert("t".into(), json!("in"));
        f.insert("f".into(), json!(self.frames));
        f.insert("j".into(), json!(self.jumps));
        f.insert("p".into(), p.map_or(Value::Null, |p| json!(p)));
        f.insert("w".into(), w.map_or(Value::Null, |w| json!(w)));
        f.insert("free".into(), json!(self.free));
        f.insert("anchor".into(), json!(self.anchor));
        if self.free || self.anchor {
            f.insert("a".into(), json!(motor.acc));
        }
        if ctx.sheathed {
            f.insert("h".into(), json!(1));
        }
        if self.fix_n != 0 {
            f.insert("n".into(), json!(self.fix_n));
        }
        if self.anchor {
            if let Some(turn) = frame.turn {
                f.insert("o".into(), json!(turn));
            }
        }
        if let Some(ws) = self.ws {
            self.effects.push(GsEffect::Send { sock: ws, text: stringify(&Value::Object(f)) });
        }
        self.frames.clear();
        self.jumps.clear();
        self.free = false;
        self.anchor = false;
        self.last_send = now;
    }

    fn renew_id(&mut self, ctx: &PumpContext, now: f64) {
        let _ = now;
        let pass = self.pass_of(ctx);
        let Some(id) = ctx.id.clone() else {
            return;
        };
        if (Some(&id) == self.named.as_ref() && pass == self.pass_sent) || !id_ok(&id) {
            return;
        }
        self.named = Some(id.clone());
        self.pass_sent = pass.clone();
        let mut f = Map::new();
        f.insert("t".into(), json!("id"));
        f.insert("id".into(), json!(id));
        if let Some(p) = pass {
            f.insert("pass".into(), json!(p));
        }
        if let Some(ws) = self.ws {
            self.effects.push(GsEffect::Send { sock: ws, text: stringify(&Value::Object(f)) });
        }
    }

    fn connect(&mut self, room: Option<String>) {
        if let Some(ws) = self.ws.take() {
            self.effects.push(GsEffect::Close { sock: ws, code: 1000, reason: "leaving".into() });
        }
        self.open = false;
        self.enforce = false;
        self.fix = None;
        self.events.push(GsEvent::Stopped);
        self.ws_room = room.clone();
        let Some(room) = room else {
            return;
        };
        if rooms::is_cell_room(&room) && !self.cells {
            return;
        }
        if !rooms::is_world_room(&room) && !rooms::is_cell_room(&room) {
            return;
        }
        self.effects.push(GsEffect::Mint { room });
    }

    /// The page's minter (`session().mintToken`): its hold (`coolMs()`) is read for a mint that failed
    /// ([`GsSession::on_minted_by`]).
    pub fn set_minter(&mut self, minter: Box<dyn MinterHooks>) {
        self.minter = Some(minter);
    }

    /// The mint asked by [`GsEffect::Mint`] answered for `room`: a token, or none (a refusal or a throw). `id` and
    /// `pass` are the relay session's id and its pass for that room now; `cool_ms` the minter's hold.
    pub fn on_minted(
        &mut self,
        room: &str,
        tok: Option<String>,
        id: Option<String>,
        pass: Option<(String, String)>,
        cool_ms: f64,
        now: f64,
    ) {
        self.minted_with(room, tok, id, pass, &mut || cool_ms, now);
    }

    /// [`GsSession::on_minted`] with the relay's part from `ctx` and the hold read off the minter set by
    /// [`GsSession::set_minter`] only when the mint failed, as src/scenes/gsShadowHost.js reads `coolMs()` (0 with no minter).
    pub fn on_minted_by(&mut self, room: &str, tok: Option<String>, ctx: &PumpContext, now: f64) {
        let mut minter = self.minter.take();
        let mut cool = || minter.as_mut().map_or(0.0, |m| m.cool_ms());
        self.minted_with(room, tok, ctx.id.clone(), ctx.pass.clone(), &mut cool, now);
        self.minter = minter;
    }

    fn minted_with(
        &mut self,
        room: &str,
        tok: Option<String>,
        id: Option<String>,
        pass: Option<(String, String)>,
        cool_ms: &mut dyn FnMut() -> f64,
        now: f64,
    ) {
        if self.ws_room.as_deref() != Some(room) {
            return;
        }
        let Some(tok) = tok else {
            self.unminted = true;
            self.ws_room = None;
            let r = (self.rand)();
            self.retry_at = now + RETRY_MS.max(cool_ms()) * (1.0 + r / 2.0);
            return;
        };
        self.unminted = false;
        let sock = self.next_sock;
        self.next_sock += 1;
        self.effects.push(GsEffect::Open { sock, url: self.play_url.clone() });
        self.ws = Some(sock);
        self.named = id;
        self.pass_sent = pass.filter(|(r, _)| r == room).map(|(_, p)| p);
        self.minted = Some(tok);
    }

    /// The socket opened: the hello goes.
    pub fn on_open(&mut self, sock: SockId, hello: &HelloParts) {
        if self.ws != Some(sock) {
            return;
        }
        let (Some(tok), Some(room)) = (self.minted.clone(), self.ws_room.clone()) else {
            return;
        };
        let mut f = Map::new();
        f.insert("t".into(), json!("hello"));
        f.insert("tok".into(), json!(tok));
        f.insert("room".into(), json!(room));
        if let Some(id) = &self.named {
            f.insert("id".into(), json!(id));
        }
        if let Some(p) = &self.pass_sent {
            f.insert("pass".into(), json!(p));
        }
        f.insert("stats".into(), hello.stats.clone());
        if let Some(s) = &hello.sheet {
            f.insert("sheet".into(), s.clone());
        }
        for (k, v) in &hello.vitals {
            f.insert(k.clone(), v.clone());
        }
        f.insert("bt".into(), json!(hello.bt));
        self.effects.push(GsEffect::Send { sock, text: stringify(&Value::Object(f)) });
        self.effects.push(GsEffect::Opened { tok });
    }

    /// A frame of the feature hosts' own, down the open socket. Whether it went.
    pub fn send_frame(&mut self, frame: &Value) -> bool {
        match (self.open, self.ws) {
            (true, Some(ws)) => {
                self.effects.push(GsEffect::Send { sock: ws, text: stringify(frame) });
                if self.said.len() < SAID_KEPT {
                    self.said.push(frame.clone());
                }
                true
            }
            _ => false,
        }
    }

    /// A text frame came in on `sock`.
    pub fn on_message(&mut self, sock: SockId, data: &str) {
        if self.ws != Some(sock) {
            return;
        }
        let Ok(f) = serde_json::from_str::<Value>(data) else {
            return;
        };
        match f.get("t").and_then(Value::as_str) {
            Some("welcome") => {
                self.open = true;
                self.anchor = true;
                self.failed = false;
                self.held = f.get("stats").filter(|s| !s.is_null()).cloned();
                self.enforce = f.get("enforce") == Some(&Value::Bool(true));
                self.fix_n = 0;
                self.fix = None;
                if self.pass_sent.is_some() {
                    if let Some(id) = f.get("id") {
                        let named = !id.is_null() && id.as_str() == self.named.as_deref();
                        self.pass_ask.heard(named);
                    }
                }
                self.events.push(GsEvent::Welcome(f));
            }
            Some("stats") => {
                if let Some(s) = f.get("stats").filter(|s| !s.is_null()) {
                    self.held = Some(s.clone());
                }
            }
            Some("id") => {
                if self.pass_sent.is_some() {
                    self.pass_ask.heard(f.get("ok").and_then(Value::as_f64) == Some(1.0));
                }
            }
            Some("fix") if self.enforce => {
                if let Some(x) = read_fix(&f) {
                    self.fix = Some(x);
                }
            }
            _ => self.events.push(GsEvent::Frame(f)),
        }
    }

    /// The socket closed with `code`.
    pub fn on_close(&mut self, sock: SockId, code: u16, now: f64) {
        if self.ws != Some(sock) {
            return;
        }
        self.events.push(GsEvent::Stopped);
        let room = self.ws_room.clone().unwrap_or_default();
        if code == CLOSE_ROOM_SHUT && rooms::is_cell_room(&room) {
            self.cells = false;
            self.ws = None;
            self.open = false;
            self.events.push(GsEvent::CellsServed(false));
            return;
        }
        if code == CLOSE_NO_WALLS {
            self.ws = None;
            self.open = false;
            self.events.push(GsEvent::NoWalls(room));
            return;
        }
        if code == CLOSE_OLD_PAGE {
            self.events.push(GsEvent::PageOutdated);
        }
        self.failed = true;
        self.ws = None;
        self.open = false;
        self.ws_room = None;
        self.retry_at = now + RETRY_MS;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_says_when_it_ends() {
        // [s, ci, room, id, e] as base64url JSON, then a signature
        let body = "WyJzIixudWxsLCJyIiwiaWQiLDE3OTAwMDAwMDBd";
        assert_eq!(gs_pass_expiry(&format!("{body}.sig")), Some(1_790_000_000.0));
        assert_eq!(gs_pass_expiry("pass.sig"), None);
    }

    #[test]
    fn a_fix_is_read_whole_or_not_at_all() {
        assert_eq!(
            read_fix(&json!({"n": 1, "p": [5, 0, 5], "why": "wall"})),
            Some((1, [5.0, 0.0, 5.0], "wall".into()))
        );
        assert_eq!(read_fix(&json!({"n": 0, "p": [5, 0, 5]})), None);
        assert_eq!(read_fix(&json!({"n": 1, "p": [5, 0]})), None);
    }
}
