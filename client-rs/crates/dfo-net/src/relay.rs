//! The relay session: `src/net/online.js` OnlineSession's own socket - one room at a time, its hello, its welcome and
//! roster, its pose and chat pacing, its pings, its closes and its reconnects - as a pure state machine.
//!
//! Nothing here touches a socket or a clock. Every call takes `now` (the session's clock, ms) and leaves what it
//! wants done in [`RelaySession::take_effects`] (open, send, close a socket, mint a token) and what it heard in
//! [`RelaySession::take_events`]. The driver (`crate::relay_io`) owns the sockets and the clock and feeds their events
//! back in. `conformance/net.fixture.mjs` drives the real OnlineSession through the same scripts and the tests hold
//! this machine to every frame and every state it records.
//!
//! What is ported: `join`, `leave`, `supersede`, `resume`, `bar`, `unbar`, `rejoin`, `_open`, `_helloFrame`, the
//! socket's `open`/`message`/`close`/`error` (`_bind`), `_scheduleRetry`, `_afterMintHold`, `_tokenUnread`, `_send`
//! (SD-HELLO), `sendPose` with POSE-HZ, the heartbeat, HIBERNATE and LONE-SLEEP (`net/loneSleep.js`), `sendDeath`,
//! `sendChat`, `tick` (retries, the reconnect wave, pings and the stall clock, the fair `who` round, the seat's ask,
//! the unconfirmed prune), `_receive`, the second wire's `poses` and `fb`, and the frames `welcome`, `host`, `gp`,
//! `join`, `leave`, `pose`, `chat`, `n`, `law`, `banned`, `slowed`, `frozen`, `lease`, `yard` and `error`. The halo
//! rooms, a cell node's cover and the rehello's swap are in `relay/halo.rs`; the lease, the yard push, the look and the
//! card tables' sends in `relay/feats.rs`; the feature sends in `relay/sends.rs` and the hub's (with the held renown,
//! guild and home orders) in `relay/hubsends.rs`; every feature frame in in `relay/frames.rs`, told as
//! [`Event::Feature`]; the wire laws dfo-wire does not export, ported here, in `relay/laws.rs`; each peer's play-out in
//! `crate::smooth`. A frame of a kind the JS does not know (it drops it) is handed on as [`Event::Frame`].

use crate::gate::{token_gate, Bucket};
use crate::js::{
    self, int32, is_finite, is_integer, is_safe_integer, number, stringify, wrap_angle,
};
use crate::rooms::{self, relay_at_least};
use crate::wave::ReconnectWave;
use dfo_wire::relay::law::core::{js_string, sanitize_chat_str, sanitize_name, valid_pose};
use dfo_wire::relay::law::peers as peers_law;
use dfo_wire::relay::limits as L;
use indexmap::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

mod feats;
mod frames;
mod halo;
mod hubsends;
mod laws;
mod sends;
use crate::smooth;
pub use feats::{Yard, LEASE_MS, YARD_SEND_MS};
pub use halo::{covers_cell, is_coarse_node, node_of_cells, Halo, HaloStatus, Swap, HALO_WAIT_MS};
use smooth::{HaloPosed, Play};

/// A socket, as the session names it: the driver maps it to a real one.
pub type SockId = u64;

/// `BACKOFF_MIN_MS`: the first retry's floor.
pub const BACKOFF_MIN_MS: f64 = 1000.0;
/// `BACKOFF_MAX_MS`: the longest backoff.
pub const BACKOFF_MAX_MS: f64 = 8000.0;
/// `REPARTITION_SPAN_MS`: a moved node's rejoin is spread over this.
pub const REPARTITION_SPAN_MS: f64 = 2.0 * BACKOFF_MIN_MS;
/// `POSE_HZ`: the poses a second while the room is not crowded.
pub const POSE_HZ: f64 = 10.0;
/// `POSE_HZ_MIN`: the fewest in a crowd.
pub const POSE_HZ_MIN: f64 = 4.0;
/// `POSE_CROWD`: past this many peers the rate falls.
pub const POSE_CROWD: f64 = 24.0;
/// `TOKEN_WAIT_MS`: a mint's whole budget; past it the hello goes without a token.
pub const TOKEN_WAIT_MS: f64 = 8000.0;
/// `CLAIM_TTL_MS`: how long a claim of the seat stands.
pub const CLAIM_TTL_MS: f64 = 20_000.0;
/// `PEER_TIMEOUT_MS`: a peer unheard this long is hidden.
pub const PEER_TIMEOUT_MS: f64 = 4.0 * L::HEARTBEAT_MS as f64;
/// `TS_RESYNC_MS`.
pub const TS_RESYNC_MS: f64 = 2000.0;
/// `FALLEN_MAX`: the deaths remembered.
pub const FALLEN_MAX: usize = 256;
/// `KNOWN_MAX`: the introductions remembered.
pub const KNOWN_MAX: usize = (L::SOCKETS_MAX * 2) as usize;
/// `LINE_STALL_MS`: a ping unanswered this long is a stalled line.
pub const LINE_STALL_MS: f64 = L::PING_MS as f64;
/// `LAW_IN_HZ_MAX`: the relay's words on my own chat, a second, per room.
pub const LAW_IN_HZ_MAX: f64 = (2 * L::MUTE_HZ_MAX + L::CHAT_HZ_MAX) as f64;
/// `LAW_IN_BURST`.
pub const LAW_IN_BURST: f64 = 2.0 * LAW_IN_HZ_MAX;
/// `loneSleep.js` LONE_POSE_MS: the longest a lone session goes without a pose.
pub const LONE_POSE_MS: f64 = 60_000.0;
/// `loneSleep.js` LONE_HOLD_MS: a fight's counters hold the pose rate up this long.
pub const LONE_HOLD_MS: f64 = 5_000.0;
/// `loneSleep.js` LONE_FIGHT_KEYS.
pub const LONE_FIGHT_KEYS: [&str; 6] = ["wd", "an", "cn", "ar", "hk", "hu"];
/// `seatLive.js` SEAT_RELAY_MIN.
pub const SEAT_RELAY_MIN: i64 = 220;

/// The words a session says to a person (the JS's `t()` defaults).
pub mod words {
    /// `SEAT_TEXT`: another tab holds the seat.
    pub const SEAT: &str = "online in another tab, window or device, so this one is offline";
    /// The relay address was refused.
    pub const BAD_URL: &str = "the server address must start with wss://";
    /// `net.online.noSocket`: no room to open a socket to.
    pub const NO_SOCKET: &str = "no WebSocket";
    /// A ban.
    pub const BANNED: &str = "this account is banned";
    /// A tokenless hello refused while the service was slow.
    pub const WAITING_ACCOUNT: &str = "waiting for the account service";
    /// A policy close.
    pub const REFUSED: &str = "the server refused a message";
    /// A busy close.
    pub const BUSY: &str = "the room is busy";
    /// A socket error.
    pub const SOCKET_ERROR: &str = "socket error";
    /// An error frame with no words.
    pub const RELAY_ERROR: &str = "server error";
}

/// The session's state, as the JS spells it (`status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Never joined.
    Idle,
    /// A socket opening, its hello not yet said.
    Connecting,
    /// The hello said (the welcome may still be on its way).
    Open,
    /// No socket: left, dropped, or waiting to retry.
    Closed,
    /// Refused or failed; `error` says why.
    Error,
}

impl Status {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Idle => "idle",
            Status::Connecting => "connecting",
            Status::Open => "open",
            Status::Closed => "closed",
            Status::Error => "error",
        }
    }
}

/// What the session wants the driver to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Open a socket to `url`; its events come back under `sock`.
    Open { sock: SockId, url: String },
    /// Send one text frame.
    Send { sock: SockId, text: String },
    /// Close a socket. Its own close event, when it comes, is ignored.
    Close {
        sock: SockId,
        code: u16,
        reason: String,
    },
    /// Mint a token for `room` (the host's minter), within [`TOKEN_WAIT_MS`]; answer with
    /// [`RelaySession::on_minted`].
    Mint { sock: SockId, room: String },
    /// Tell the minter a hello carried `tok` into `room` (`mintToken.opened`).
    Opened { room: String, tok: String },
    /// Tell the minter the relay refused that hello before reading the token (`mintToken.unopened`).
    Unopened { room: String, tok: String },
}

/// What the session heard, for the game.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// My room's socket was welcomed (a reconnect's too); the welcome as it came.
    Welcomed { room: String, frame: Value },
    /// The room's host changed (`onHost`).
    Host { id: Option<String>, mine: bool },
    /// The relay's deploy, from a welcome (`onRelay`).
    Relay(String),
    /// The relay's clock minus the wall clock (`onClock`).
    Clock(f64),
    /// The room's memory (`onWorld`).
    World(Value),
    /// A chat line in (`onChat`): `{id, name, text, at, mine, sub, ch, me?, items?, item?, sg?, raw?}`.
    Chat(Value),
    /// Another tab took the seat (`onSuperseded`).
    Superseded,
    /// A peer's last pose: they fell (`onPeerDeath`).
    PeerDeath {
        id: String,
        name: Option<Value>,
        pose: Value,
        room: String,
        intro: bool,
    },
    /// The relay's word on my own chat (`onLaw`, `onBanned`, `onSlowed`): `{order}`, `{until}` or `{ms}`.
    Law { kind: String, value: Value },
    /// A staff thread's nudge (`onStaffNudge`).
    StaffNudge(i64),
    /// A frame of a kind no arm knows (the JS drops it): the room it came on, and the frame.
    Frame { room: String, frame: Value },
    /// My hub's lease, to hand on with [`RelaySession::send_lease`] (`onLease`).
    Lease(String),
    /// Yard cells that moved, from the hub (`onYardWords`).
    YardWords(Value),
    /// A feature frame, held to the JS's checks and its wire law: the JS host hook's name (`onGate`, `onTrade`, ...)
    /// and the arguments the JS calls it with. Three are module calls in the JS, not hooks: `hearMaulProof`,
    /// `restartHeard` and `stepBack` take the frame's word to the game's own module.
    Feature { on: &'static str, args: Vec<Value> },
}

/// The minter's side the session asks (`mintToken.coolMs`, `mintToken.holds`); what it tells the minter goes out as
/// [`Effect::Opened`] and [`Effect::Unopened`].
pub trait MinterHooks: Send {
    /// How long the next mint is still held off, ms.
    fn cool_ms(&mut self) -> f64;
    /// Whether a token `room` would be handed is held now.
    fn holds(&mut self, room: &str) -> bool;
}

/// `ownerTm()`: the owner clock's stamp for a foes frame, if the game keeps one.
pub type OwnerTm = Box<dyn FnMut() -> Option<f64> + Send>;
/// `WILD_GHOST_MS`: a body fallen in the open zone is still answered through its room this long.
pub const WILD_GHOST_MS: f64 = 150_000.0;
/// `WILD_ZONE_KEEP_MS`: my word on the zone is said again this often while I stand in it.
pub const WILD_ZONE_KEEP_MS: f64 = 15_000.0;

/// `mayChat(line)`: whether a line may go out.
pub type MayChat = Box<dyn FnMut(&str) -> bool + Send>;

/// What a session is made with (the JS constructor's options).
#[derive(Debug, Clone)]
pub struct RelayConfig {
    /// The relay's address (checked by `relayUrl`).
    pub url: String,
    /// This peer's id and its secret (`peerId`, `peerSecret`).
    pub id: String,
    /// The secret that proves the id.
    pub secret: String,
    /// The name said in the hello.
    pub name: String,
    /// The look said in the hello.
    pub look: Value,
    /// False: a channel's session - no pose, a ping for a heartbeat.
    pub presence: bool,
    /// The account and its secret (the hub link's alone).
    pub acct: Option<(String, String)>,
    /// The second wire (`w2`).
    pub wire2: bool,
    /// A token is minted for every hello.
    pub mints: bool,
}

#[derive(Debug, Clone, Copy)]
struct Ear {
    heard: f64,
    asked: Option<f64>,
    posed: f64,
}

/// `mintSiegePass(room)`: a fresh pass for each hello into a battle's room, or none. The JS awaits the service for up
/// to TOKEN_WAIT_MS; here the hook answers at once, so the driver keeps a pass minted ahead (the service's pass lives
/// a minute) and hands over the newest.
pub type SiegePass = Box<dyn FnMut(&str) -> Option<String> + Send>;

/// A peer as this session keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct Peer {
    /// The relay's id for it.
    pub id: String,
    /// Its name, sanitized (`null` until an introduction says it).
    pub name: Value,
    /// Its newest pose, as `validPose` keeps it (`null` for none).
    pub pose: Value,
    /// Its account, as the relay verified it.
    pub sub: Option<String>,
    /// Its look (`validLook` is the drawing's; kept as the relay said it).
    pub look: Value,
    /// Introduced by the relay (a welcome's roster or a join), not just heard posing.
    pub told: bool,
    /// Stood from memory, asked for once more.
    pub recall: bool,
    /// When it was last heard (the session's clock).
    pub seen_at: f64,
    /// The room its latest pose came through: a `who` ask goes down it.
    pub heard_in: Option<String>,
    /// The rooms whose welcome left it unnamed, and when.
    pub unconfirmed: Option<IndexMap<String, f64>>,
    /// Its play-out: where it is drawn (`play.shown`) and how it gets there.
    pub play: Play,
    /// Its renown level, as the relay stamped it (only ever rises in a room's word): null for none.
    pub lv: Value,
    /// Its guild tag, as the relay stamped it: null for none.
    pub gt: Value,
}

/// What this session remembers of a peer it was introduced to (`_known`).
#[derive(Debug, Clone, PartialEq)]
struct Known {
    name: Value,
    look: Value,
    sub: Option<String>,
    lv: Value,
    gt: Value,
}

/// The session's counters (`stats`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stats {
    /// Frames sent.
    pub sent: u64,
    /// Poses sent.
    pub poses: u64,
    /// Frames read.
    pub received: u64,
    /// Sockets reopened.
    pub reconnects: u64,
    /// Chat lines sent.
    pub chats: u64,
    /// Lines in dropped at the gates.
    pub chats_dropped: u64,
    /// Frames dropped unparsed for their size.
    pub oversize: u64,
    /// Poses a halo was not due.
    pub halo_thinned: u64,
}

/// One relay session (`OnlineSession`).
pub struct RelaySession {
    url: Option<String>,
    /// This peer's id.
    pub id: String,
    secret: String,
    /// The name said in the hello.
    pub name: String,
    /// The look said in the hello.
    pub look: Value,
    presence: bool,
    acct: Option<(String, String)>,
    wire2: bool,
    minter: Option<Box<dyn MinterHooks>>,
    mints: bool,
    rand: Box<dyn FnMut() -> f64 + Send>,
    wave: Arc<Mutex<ReconnectWave>>,
    /// The wall clock (`Date.now()`), read only for the relay's clock offset.
    wall: Box<dyn FnMut() -> f64 + Send>,

    /// The room joined.
    pub room: Option<String>,
    /// The state, as the JS spells it.
    pub status: Status,
    /// What went wrong, for a person.
    pub error: Option<String>,
    /// The relay closed with a reason a retry will not change.
    pub terminal: bool,
    /// When it did.
    pub terminal_at: Option<f64>,
    /// Another tab holds the seat: nothing joins until `resume`.
    pub superseded: bool,
    /// Banned: nothing joins until `unbar`.
    pub barred: bool,
    claim_at: Option<f64>,
    /// When my room last refused me busy.
    pub busy_at: Option<f64>,
    /// The room's host, the relay's word.
    pub host: Option<String>,
    /// The welcome's count when its list was cut.
    pub room_count: Option<f64>,
    /// The layer of the place my room is.
    pub layer: i64,
    /// The layer my next room is asked for first.
    pub layer_hint: i64,
    layer_room: Option<String>,
    /// The game server the welcome named (`gsAt`).
    pub gs_at: Option<String>,
    /// The relay's pass for that server: `(room, pass)`.
    pub gs_pass: Option<(String, String)>,
    /// The relay's clock minus the wall clock.
    pub clock_offset_ms: f64,
    /// The relay routes a party's line (`chanOk`).
    pub chan_ok: bool,
    /// ... and a guild's (`guildOk`).
    pub guild_ok: bool,
    /// ... and an action line (`emoteOk`).
    pub emote_ok: bool,
    /// The hub spoke the staff channel's word (`staffOk`).
    pub staff_ok: bool,
    /// A lone session may go quiet to this relay (`loneOk`).
    pub lone_ok: bool,
    /// The relay names a dungeon's seat among its live sockets (`seatLiveOk`).
    pub seat_live_ok: bool,
    /// The host says a referee may stand in a halo (`haloWhole`).
    pub halo_whole: bool,
    /// Every welcome on any socket.
    pub welcomes: u64,
    /// The peers, in the order they were stood.
    pub peers: IndexMap<String, Peer>,
    /// The counters.
    pub stats: Stats,

    ws: Option<SockId>,
    next_sock: SockId,
    welcomed: HashSet<SockId>,
    opened: HashSet<SockId>,
    status_at_error: HashMap<SockId, Status>,
    tokenless: HashMap<SockId, String>,
    hello_tok: HashMap<SockId, String>,
    rf_on: HashMap<SockId, bool>,
    ear: HashMap<SockId, Ear>,
    backoff: f64,
    retry_at: Option<f64>,
    token_retry: bool,
    drop_at: Option<f64>,
    closed_by_us: bool,
    shard_miss: u32,
    hub_bus: bool,
    last_sent: Option<Value>,
    last_sent_at: f64,
    last_ping_at: f64,
    ts_last: f64,
    pose: Option<Value>,
    dead: bool,
    lone_hold: f64,
    lone_was: bool,
    seat_heard_at: f64,
    seat_asked_at: f64,
    rooms: HashMap<String, IndexSet<String>>,
    fallen: IndexMap<String, (Option<f64>, f64)>,
    known: IndexMap<String, Known>,
    who: IndexMap<String, f64>,
    ask_cursor: Option<String>,
    rejoin_for: Option<f64>,
    rejoin_factor: Option<f64>,
    cbucket: Option<Bucket>,
    wbucket: Option<Bucket>,
    in_chat: HashMap<String, Bucket>,
    in_party_chat: Option<Bucket>,
    in_guild_chat: Option<Bucket>,
    in_law: HashMap<String, Bucket>,
    effects: Vec<Effect>,
    events: Vec<Event>,

    halo: IndexMap<String, Halo>,
    cover: Option<String>,
    swap: IndexMap<String, Swap>,
    retired: IndexMap<SockId, SockId>,
    rehello_want: bool,
    rehello_at: f64,
    made_room: HashMap<SockId, String>,
    halo_posed: HashMap<SockId, HaloPosed>,
    /// The `x` and `z` each halo last heard, as they went (absent stays absent), for the JS's `===`.
    halo_posed_xz: HashMap<SockId, (Option<Value>, Option<Value>)>,
    halo_pinged: HashMap<SockId, f64>,
    lease_hand: HashMap<SockId, (Option<String>, f64)>,
    oks: IndexMap<&'static str, bool>,
    lease: Option<String>,
    lease_at: f64,
    lease_ask_at: f64,
    lease_once: bool,
    lease_door: bool,
    yard: Yard,
    look_dirty: bool,
    lk_bucket: Option<Bucket>,
    buckets: HashMap<String, Bucket>,
    may_chat: Option<MayChat>,
    owner_tm: Option<OwnerTm>,
    fallen_in: IndexMap<String, (String, f64)>,
    sd_turn_q: f64,
    serpent_site_said: Option<(Option<SockId>, Value)>,
    gate_site_said: (Option<SockId>, Vec<Value>),
    /// The grant law my cell's welcome said (`grantMode`): None before it, else off, measure or enforce.
    pub grant_mode: Option<String>,
    wild_zone: i64,
    wild_streets: bool,
    wild_zone_at: f64,
    wild_flag: bool,
    /// The held renown, guild and home orders, and the hub's lists.
    pub orders: hubsends::Orders,
    mint_siege_pass: Option<SiegePass>,
    siege_pass: Option<String>,
    /// What the feature frames keep: the grant senders, the live event, my guild tag.
    pub heard: frames::Heard,
    relay_v: Option<String>,
    /// In no party (the host says): `sendParty` sends my where note, at its own pace.
    pub solo: bool,
}

/// `poseHzFor(peers)`: a crowd is spoken to less often.
pub fn pose_hz_for(peers: usize) -> f64 {
    let n = peers as f64;
    if n <= POSE_CROWD {
        POSE_HZ
    } else {
        POSE_HZ_MIN.max(crate::backoff::js_round((POSE_HZ * POSE_CROWD) / n))
    }
}

/// `wire.js` poseChanged(a, b): a move past 0.01 in place or turn, or any of the body's flags.
pub fn pose_changed(a: Option<&Value>, b: Option<&Value>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return true;
    };
    let eps = 0.01;
    let f = |v: &Value, k: &str| number(v.get(k));
    let i = |v: &Value, k: &str| int32(v.get(k));
    let diff = |k: &str| (f(a, k) - f(b, k)).abs() > eps;
    let flag = |k: &str| i(a, k) != i(b, k);
    let fy = |v: &Value| match v.get("fy") {
        None | Some(Value::Null) => Value::Null,
        Some(x) => x.clone(),
    };
    diff("x")
        || diff("y")
        || diff("z")
        || wrap_angle(f(a, "yaw") - f(b, "yaw")).abs() > eps
        || diff("pitch")
        || [
            "mv", "wd", "an", "am", "sr", "cn", "rd", "rv", "rc", "hs", "lh", "wb", "dd",
        ]
        .iter()
        .any(|k| flag(k))
        || !js_strict_eq(&fy(a), &fy(b))
        || ["lc", "lt", "hl", "hk", "hu", "xk", "cv"]
            .iter()
            .any(|k| flag(k))
        || flag("cl")
        || (i(a, "cl") > 0 && wrap_angle(cw(a) - cw(b)).abs() > eps)
        || ["ck", "cy", "st", "ga", "gb", "gm"].iter().any(|k| flag(k))
}

fn cw(v: &Value) -> f64 {
    match v.get("cw") {
        None | Some(Value::Null) => 0.0,
        x => number(x),
    }
}

/// `===` on two JSON values (an object or array equal only to itself: never, between two frames).
/// `last.x === pose.x && last.z === pose.z && (last.mv | 0) === (pose.mv | 0)`: an absent field is `undefined`, which
/// equals only another absent one.
pub(super) fn stands_at(x: Option<&Value>, z: Option<&Value>, mv: i32, pose: &Value) -> bool {
    let eq = |a: Option<&Value>, b: Option<&Value>| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => js_strict_eq(a, b),
        _ => false,
    };
    eq(x, pose.get("x")) && eq(z, pose.get("z")) && mv == int32(pose.get("mv"))
}

fn js_strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Object(_), _) | (Value::Array(_), _) => false,
        _ => a == b,
    }
}

/// `wire.js` poseTsDiff: `a - b` on the pose clock's ring.
pub fn pose_ts_diff(a: f64, b: f64) -> f64 {
    let m = L::POSE_TS_MOD as f64;
    let d = (((a - b) % m) + m) % m;
    if d > m / 2.0 {
        d - m
    } else {
        d
    }
}

/// `tokenRetryable(why)`: a hello refused for this missing token is asked again.
pub fn token_retryable(why: Option<&str>) -> bool {
    why.is_some_and(|w| w != "no-session" && w != "auth" && w != "banned")
}

/// `gsAddress.js` gsAddressOf: a game server's address as a client may join it, scheme and host alone. The JS reads
/// it through `new URL`; the url crate is the same WHATWG parser.
pub fn gs_address_of(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    if s.is_empty() || dfo_wire::relay::js_len(s) > 200 {
        return None;
    }
    let u = url::Url::parse(s).ok()?;
    let scheme = u.scheme();
    let host = u.host_str().filter(|h| !h.is_empty())?;
    if (scheme != "ws" && scheme != "wss") || !u.username().is_empty() || u.password().is_some() {
        return None;
    }
    if u.path() != "/" || s.contains(['?', '#']) {
        return None;
    }
    Some(match u.port() {
        Some(p) => format!("{scheme}://{host}:{p}"),
        None => format!("{scheme}://{host}"),
    })
}

/// `gsPass.js` gsPassOf: a welcome's (or a `gp`'s) pass for `room`.
pub fn gs_pass_of(m: &Value, room: &str) -> Option<(String, String)> {
    let p = m.get("gp")?.as_str()?;
    (dfo_wire::relay::js_len(p) <= 512).then(|| (room.to_string(), p.to_string()))
}

fn sub_of(m: &Value) -> Option<String> {
    let s = m.get("sub")?.as_str()?;
    let ok = (4..=40).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    ok.then(|| s.to_string())
}

fn str_of(m: &Value, k: &str) -> Option<String> {
    m.get(k).and_then(Value::as_str).map(str::to_string)
}

impl RelaySession {
    /// A session (`new OnlineSession(...)`). `rand` is `Math.random`'s shape, `wave` the page's one, `wall` the wall
    /// clock, `minter` the host's minter's hooks (when `config.mints`).
    pub fn new(
        config: RelayConfig,
        rand: Box<dyn FnMut() -> f64 + Send>,
        wave: Arc<Mutex<ReconnectWave>>,
        wall: Box<dyn FnMut() -> f64 + Send>,
        minter: Option<Box<dyn MinterHooks>>,
    ) -> Self {
        let url = rooms::relay_url(&config.url);
        Self {
            url,
            id: config.id,
            secret: config.secret,
            name: config.name,
            look: config.look,
            presence: config.presence,
            acct: config.acct,
            wire2: config.wire2,
            minter,
            mints: config.mints,
            rand,
            wave,
            wall,
            room: None,
            status: Status::Idle,
            error: None,
            terminal: false,
            terminal_at: None,
            superseded: false,
            barred: false,
            claim_at: None,
            busy_at: None,
            host: None,
            room_count: None,
            layer: 0,
            layer_hint: 0,
            layer_room: None,
            gs_at: None,
            gs_pass: None,
            clock_offset_ms: 0.0,
            chan_ok: false,
            guild_ok: false,
            emote_ok: false,
            staff_ok: false,
            lone_ok: false,
            seat_live_ok: false,
            halo_whole: false,
            welcomes: 0,
            peers: IndexMap::new(),
            stats: Stats::default(),
            ws: None,
            next_sock: 1,
            welcomed: HashSet::new(),
            opened: HashSet::new(),
            status_at_error: HashMap::new(),
            tokenless: HashMap::new(),
            hello_tok: HashMap::new(),
            rf_on: HashMap::new(),
            ear: HashMap::new(),
            backoff: BACKOFF_MIN_MS,
            retry_at: None,
            token_retry: false,
            drop_at: None,
            closed_by_us: false,
            shard_miss: 0,
            hub_bus: false,
            last_sent: None,
            last_sent_at: f64::NEG_INFINITY,
            last_ping_at: f64::NEG_INFINITY,
            ts_last: f64::NEG_INFINITY,
            pose: None,
            dead: false,
            lone_hold: f64::NEG_INFINITY,
            lone_was: false,
            seat_heard_at: f64::NEG_INFINITY,
            seat_asked_at: f64::NEG_INFINITY,
            rooms: HashMap::new(),
            fallen: IndexMap::new(),
            known: IndexMap::new(),
            who: IndexMap::new(),
            ask_cursor: None,
            rejoin_for: None,
            rejoin_factor: None,
            cbucket: None,
            wbucket: None,
            in_chat: HashMap::new(),
            in_party_chat: None,
            in_guild_chat: None,
            in_law: HashMap::new(),
            effects: Vec::new(),
            events: Vec::new(),
            halo: IndexMap::new(),
            cover: None,
            swap: IndexMap::new(),
            retired: IndexMap::new(),
            rehello_want: false,
            rehello_at: f64::NEG_INFINITY,
            made_room: HashMap::new(),
            halo_posed: HashMap::new(),
            halo_posed_xz: HashMap::new(),
            halo_pinged: HashMap::new(),
            lease_hand: HashMap::new(),
            oks: IndexMap::new(),
            lease: None,
            lease_at: f64::NEG_INFINITY,
            lease_ask_at: f64::NEG_INFINITY,
            lease_once: false,
            lease_door: false,
            yard: Yard::default(),
            look_dirty: false,
            lk_bucket: None,
            buckets: HashMap::new(),
            may_chat: None,
            owner_tm: None,
            fallen_in: IndexMap::new(),
            sd_turn_q: 0.0,
            serpent_site_said: None,
            gate_site_said: (None, Vec::new()),
            grant_mode: Some("off".into()),
            wild_zone: 0,
            wild_streets: false,
            wild_zone_at: f64::NEG_INFINITY,
            wild_flag: false,
            orders: hubsends::Orders::default(),
            heard: frames::Heard::default(),
            mint_siege_pass: None,
            siege_pass: None,
            relay_v: None,
            solo: false,
        }
    }

    /// `mayChat`: the code of conduct's gate on every line out, whatever door it came by.
    pub fn set_may_chat(&mut self, f: MayChat) {
        self.may_chat = Some(f);
    }

    /// `mintSiegePass`: the pass a battle room's hello carries (see [`SiegePass`]).
    pub fn set_siege_pass(&mut self, f: SiegePass) {
        self.mint_siege_pass = Some(f);
    }

    /// What the driver must do, in order, since the last call.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// What the session heard, in order, since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// When the next retry is due (ms), if one is waiting.
    pub fn retry_at(&self) -> Option<f64> {
        self.retry_at
    }

    /// The backoff the next retry spreads over.
    pub fn backoff(&self) -> f64 {
        self.backoff
    }

    /// My room's socket, if one is open or opening.
    pub fn socket(&self) -> Option<SockId> {
        self.ws
    }

    /// `claim`: the hub link's next hello claims the seat, for CLAIM_TTL_MS after it was set.
    pub fn claim(&self, now: f64) -> bool {
        self.claim_at.is_some_and(|at| now - at <= CLAIM_TTL_MS)
    }

    /// `claim = v`.
    pub fn set_claim(&mut self, v: bool, now: f64) {
        self.claim_at = v.then_some(now);
    }

    /// `welcomed`: my room's socket is open and its relay answered the hello.
    pub fn welcomed(&self) -> bool {
        self.status == Status::Open && self.ws.is_some_and(|w| self.welcomed.contains(&w))
    }

    /// `isHost()`.
    pub fn is_host(&self) -> bool {
        !self.id.is_empty() && self.host.as_deref() == Some(self.id.as_str())
    }

    /// `othersHere`: how many others share my room.
    pub fn others_here(&self) -> f64 {
        if let Some(n) = self.room_count {
            return (n - 1.0).max(0.0);
        }
        self.room
            .as_ref()
            .and_then(|r| self.rooms.get(r))
            .map_or(0.0, |s| s.len() as f64)
    }

    fn rand(&mut self) -> f64 {
        (self.rand)()
    }

    /// `_roomOf(ws)`: the room a socket serves now - my own, a halo's, or none (a stale socket's events are ignored).
    fn room_of(&self, sock: SockId) -> Option<String> {
        if self.ws == Some(sock) {
            return self.room.clone();
        }
        self.halo
            .iter()
            .find(|(_, h)| h.ws == Some(sock))
            .map(|(r, _)| r.clone())
    }

    fn ear_of(&mut self, sock: SockId) -> &mut Ear {
        self.ear.entry(sock).or_insert(Ear {
            heard: f64::NEG_INFINITY,
            asked: None,
            posed: f64::NEG_INFINITY,
        })
    }

    // ── joining and leaving ────────────────────────────────────────

    /// `join(room, pose)`: enter a room, leaving the last.
    pub fn join(&mut self, room: &str, pose: Option<Value>, now: f64) {
        if self.superseded || self.barred {
            return;
        }
        if self.room.as_deref() == Some(room) && self.ws.is_some() {
            return;
        }
        if self.halo_wait(room, now) {
            if let Some(p) = pose {
                self.send_pose(p, now);
            }
            return;
        }
        self.who.clear();
        if self.cross_covered(room, &pose) || self.cross_promoted(room, &pose, now) {
            return;
        }
        self.leave(now);
        self.room = Some(room.to_string());
        if pose.is_some() {
            self.pose = pose;
        }
        self.closed_by_us = false;
        self.terminal = false;
        self.backoff = BACKOFF_MIN_MS;
        self.open(now);
    }

    /// `supersede()`: another tab took the seat.
    pub fn supersede(&mut self, now: f64) {
        self.leave(now);
        self.superseded = true;
        self.terminal = true;
        self.terminal_at = Some(now);
        self.status = Status::Error;
        self.error = Some(words::SEAT.into());
    }

    /// `resume({claim})`: "Play online here".
    pub fn resume(&mut self, claim: bool, now: f64) {
        if !self.superseded {
            return;
        }
        self.superseded = false;
        self.terminal = false;
        self.terminal_at = None;
        self.status = Status::Closed;
        self.error = None;
        self.set_claim(claim, now);
    }

    /// `bar()`: my account is banned - every room left.
    pub fn bar(&mut self, now: f64) {
        self.leave(now);
        self.barred = true;
        self.terminal = true;
        self.terminal_at = Some(now);
        self.status = Status::Error;
        self.error = Some(words::BANNED.into());
    }

    /// `unbar()`: the ban lifted.
    pub fn unbar(&mut self) {
        if !self.barred {
            return;
        }
        self.barred = false;
        self.terminal = false;
        self.terminal_at = None;
        self.status = Status::Closed;
        self.error = None;
    }

    /// `leave()`: the socket closes, the peers go.
    pub fn leave(&mut self, _now: f64) {
        self.closed_by_us = true;
        self.cover = None;
        let ws = self.ws.take();
        self.close_sock(ws, "leaving");
        for s in std::mem::take(&mut self.swap).into_values() {
            self.close_sock(Some(s.ws), "leaving");
        }
        for old in std::mem::take(&mut self.retired).into_values() {
            self.close_sock(Some(old), "leaving");
        }
        self.rehello_want = false;
        self.end_halo();
        if let Some(r) = self.room.clone() {
            self.forget_room(&r);
        }
        self.rooms.clear();
        self.retry_at = None;
        self.token_retry = false;
        self.room = None;
        self.dead = false;
        self.peers.clear();
        self.fallen.clear();
        self.fallen_in.clear();
        self.forget_hub_lists();
        self.set_event(Value::Null, false);
        self.who.clear();
        self.status = Status::Closed;
        self.set_host(None, _now);
    }

    /// `rejoin(room, afterMs)`: the one door back for a session a terminal close ended. Whether it joined.
    pub fn rejoin(&mut self, room: &str, after_ms: f64, now: f64) -> bool {
        if self.superseded || self.barred {
            return false;
        }
        if self.room.is_some() && !self.terminal {
            return false;
        }
        if self.terminal && self.rejoin_for != self.terminal_at {
            self.rejoin_for = self.terminal_at;
            self.rejoin_factor = Some(0.5 + self.rand());
        }
        if self.terminal
            && now - self.terminal_at.unwrap_or(0.0) < after_ms * self.rejoin_factor.unwrap_or(1.0)
        {
            return false;
        }
        self.join(room, None, now);
        true
    }

    fn open(&mut self, now: f64) {
        self.cover = None;
        let Some(url) = self.url.clone() else {
            self.status = Status::Error;
            self.error = Some(words::BAD_URL.into());
            self.terminal = true;
            self.terminal_at = Some(now);
            return;
        };
        // `!this.room`: a room named "" is none, and says so
        let Some(room) = self.room.clone().filter(|r| !r.is_empty()) else {
            self.status = Status::Error;
            self.error = Some(words::NO_SOCKET.into());
            return;
        };
        let ly = if Some(&room) == self.layer_room.as_ref() && self.layer > 0 {
            self.layer
        } else {
            self.layer_hint
        };
        let q = if rooms::is_layered(&room) && ly > 0 {
            format!("?ly={ly}")
        } else {
            String::new()
        };
        let sock = self.new_sock(&room, format!("{url}/room/{room}{q}"));
        self.ws = Some(sock);
        self.oks.insert("own", false);
        self.status = Status::Connecting;
        self.token_retry = false;
    }

    /// `_helloFrame(tok, room)`.
    fn hello_frame(&mut self, tok: Option<&str>, room: &str, now: f64) -> Value {
        let pose = match (&self.pose, self.presence) {
            (Some(p), true) => {
                let mut p = p.clone();
                if let Value::Object(m) = &mut p {
                    if self.dead {
                        m.insert("mv".into(), json!(0));
                        m.insert("dd".into(), json!(1));
                    }
                    m.insert("ts".into(), js::num(self.stamp_ts(now)));
                }
                p
            }
            _ => Value::Null,
        };
        let mut f = Map::new();
        f.insert("t".into(), json!("hello"));
        f.insert("id".into(), json!(self.id));
        f.insert("secret".into(), json!(self.secret));
        f.insert("name".into(), json!(self.name));
        f.insert("look".into(), self.look.clone());
        f.insert("pose".into(), pose);
        if let Some(t) = tok {
            f.insert("tok".into(), json!(t));
        }
        if let Some((a, s)) = &self.acct {
            f.insert("acct".into(), json!(a));
            f.insert("asecret".into(), json!(s));
            f.insert("ps".into(), json!(1));
        }
        if self.claim(now) {
            f.insert("cl".into(), json!(1));
        }
        if self.wire2 {
            f.insert("w2".into(), json!(1));
        }
        let mine = self.room.clone().unwrap_or_default();
        if (rooms::is_social_room(&mine) || rooms::is_region_room(&mine)) && !self.hub_bus {
            f.insert("hs".into(), json!(1));
        }
        if rooms::is_battle_room(&mine) {
            if let Some(sp) = &self.siege_pass {
                f.insert("sp".into(), json!(sp));
            }
        }
        if rooms::ground_room(room) {
            f.insert("gl".into(), json!(L::GROUND_LAW));
        }
        if rooms::streams_foes(room) {
            f.insert("gv".into(), json!(L::GRANT_HELLO_LAW));
        }
        if rooms::is_cell_room(room) {
            f.insert("cv".into(), json!(L::CELL_HELLO_LAW));
        }
        if rooms::loot_room(room) {
            f.insert("ll".into(), json!(L::LOOT_HELLO_LAW));
        }
        if rooms::lease_room(room) {
            f.insert("ls".into(), json!(1));
        }
        if rooms::is_social_room(room) {
            f.insert("sm".into(), json!(1));
        }
        f.insert("fv".into(), json!(1));
        Value::Object(f)
    }

    // ── the socket's events (`_bind`) ──────────────────────────────

    /// The socket opened.
    pub fn on_open(&mut self, sock: SockId, now: f64) {
        self.opened.insert(sock);
        self.ear_of(sock).heard = now;
        let Some(room) = self.room_of(sock).or_else(|| self.swap_room(sock)) else {
            return;
        };
        if self.mints {
            self.effects.push(Effect::Mint { sock, room });
            return;
        }
        self.say_hello(sock, &room, None, now);
    }

    /// The mint asked by [`Effect::Mint`] answered: a token, or none and why (`late` past TOKEN_WAIT_MS).
    pub fn on_minted(&mut self, sock: SockId, tok: Option<String>, why: Option<String>, now: f64) {
        let Some(room) = self.room_of(sock).or_else(|| self.swap_room(sock)) else {
            return;
        };
        match &tok {
            Some(_) => {
                self.tokenless.remove(&sock);
            }
            None => {
                self.tokenless
                    .insert(sock, why.unwrap_or_else(|| "refused".into()));
            }
        }
        self.say_hello(sock, &room, tok.as_deref(), now);
    }

    /// The rest of `onopen`: a replacement promoted, the hello said (my room's resets its pacing; a halo's opens it).
    fn say_hello(&mut self, sock: SockId, room: &str, tok: Option<&str>, now: f64) {
        if Some(room) == self.room.as_deref() && rooms::is_battle_room(room) {
            if let Some(mint) = self.mint_siege_pass.as_mut() {
                self.siege_pass = mint(room);
            }
        }
        if self.room_of(sock).is_none() && !self.promote(sock, room) {
            return;
        }
        let room = room.to_string();
        let frame = self.hello_frame(tok, &room, now);
        if let Some(t) = tok {
            self.effects.push(Effect::Opened {
                room: room.clone(),
                tok: t.to_string(),
            });
            self.hello_tok.insert(sock, t.to_string());
        }
        if Some(&room) != self.room.as_ref() {
            if let Some(h) = self.halo.get_mut(&room) {
                h.status = HaloStatus::Open;
                h.retry_at = None;
            }
            self.raw_send(sock, stringify(&frame), now);
            self.stats.sent += 1;
            return;
        }
        for k in [
            "amap",
            "find",
            "trav",
            "staffTeleport",
            "worldPixels",
            "staffPull",
            "abyssWorld",
            "follow",
            "instance",
            "guildInstance",
            "relayCfg",
        ] {
            self.oks.insert(k, false);
        }
        self.orders.last_party = None;
        self.orders.last_party_at = f64::NEG_INFINITY;
        self.grant_mode = None;
        self.status = Status::Open;
        self.error = None;
        self.last_sent = None;
        self.last_sent_at = f64::NEG_INFINITY;
        self.send(&frame, now);
        if !self.presence {
            self.last_sent_at = now;
        }
    }

    /// A text frame came in on `sock`.
    pub fn on_message(&mut self, sock: SockId, data: &str, now: f64) {
        // a frame from a socket already closed and pruned keeps no record
        if !self.ear.contains_key(&sock) && self.room_of(sock).is_none() {
            return;
        }
        let e = self.ear_of(sock);
        e.heard = now;
        e.asked = None;
        if let Some(room) = self.room_of(sock) {
            self.receive(data, &room, now);
            self.lone_wake(now);
        }
    }

    /// The browser's `error` on `sock` (a `close` follows).
    pub fn on_error(&mut self, sock: SockId) {
        if self
            .room_of(sock)
            .is_some_and(|r| Some(&r) == self.room.as_ref())
        {
            self.status_at_error.entry(sock).or_insert(self.status);
            self.status = Status::Error;
            self.error = Some(words::SOCKET_ERROR.into());
        }
    }

    /// The socket closed with `code` (1005 when none was said) and `reason`.
    pub fn on_close(&mut self, sock: SockId, code: u16, reason: &str, now: f64) {
        self.retire(Some(sock));
        self.swap.retain(|_, s| s.ws != sock);
        self.closed(sock, code, reason, now);
        // a socket's own records go with it (the JS keeps them in WeakMaps)
        self.prune_socks();
    }

    fn closed(&mut self, sock: SockId, code: u16, reason: &str, now: f64) {
        let Some(room) = self.room_of(sock) else {
            return;
        };
        let code = i64::from(code);
        if Some(&room) != self.room.as_ref() {
            self.halo_closed(sock, &room, code, reason, now);
            return;
        }
        self.yard_link_closed();
        if rooms::is_channel_shard(&room) && !self.opened.contains(&sock) && !self.closed_by_us {
            self.shard_miss += 1;
            if self.shard_miss >= 2 {
                self.shard_miss = 0;
                self.hub_bus = true;
                self.ws = None;
                self.join(&rooms::channel_of(&room), None, now);
                return;
            }
        }
        self.ws = None;
        self.set_host(None, now);
        if code == L::CLOSE_REPLACED {
            self.superseded = true;
            self.terminal = true;
            self.terminal_at = Some(now);
            self.status = Status::Error;
            self.error = Some(words::SEAT.into());
            self.end_halo();
            self.forget_room(&room);
            self.events.push(Event::Superseded);
            return;
        }
        if code == L::CLOSE_POLICY && reason == "banned" {
            self.bar(now);
            return;
        }
        if code == L::CLOSE_POLICY && token_retryable(self.tokenless.get(&sock).map(String::as_str))
        {
            self.status = Status::Closed;
            self.error = Some(words::WAITING_ACCOUNT.into());
            self.backoff = self.backoff.max(BACKOFF_MAX_MS / 2.0);
            self.schedule_retry(now);
            self.retry_at = self.after_mint_hold(self.retry_at, now);
            self.token_retry = true;
            return;
        }
        if code == L::CLOSE_POLICY {
            self.terminal = true;
            self.terminal_at = Some(now);
            self.status = Status::Error;
            if self.error.is_none() {
                self.error = Some(words::REFUSED.into());
            }
            self.end_halo();
            self.forget_room(&room);
            return;
        }
        if !self.opened.contains(&sock) && !self.closed_by_us && rooms::is_gate_room(&room) {
            self.busy_at = Some(now);
        }
        if code == L::CLOSE_REPARTITION {
            self.status = Status::Closed;
            self.drop_at = None;
            self.retry_at = Some(now + BACKOFF_MIN_MS + self.rand() * REPARTITION_SPAN_MS);
            return;
        }
        if code == L::CLOSE_BUSY {
            self.token_unread(sock, &room, code, reason);
            self.busy_at = Some(now);
            self.status = Status::Closed;
            self.error = Some(words::BUSY.into());
            self.backoff = self.backoff.max(BACKOFF_MAX_MS / 2.0);
            self.schedule_retry(now);
            return;
        }
        let was = self
            .status_at_error
            .get(&sock)
            .copied()
            .unwrap_or(self.status);
        if !self.closed_by_us {
            self.drop_at = if was == Status::Open {
                let wave = self.wave.clone();
                let mut w = wave.lock().unwrap_or_else(|e| e.into_inner());
                Some(w.dropped(now, &mut *self.rand))
            } else {
                None
            };
        }
        self.status = Status::Closed;
        if !self.closed_by_us {
            self.schedule_retry(now);
        }
    }

    /// `_scheduleRetry()`: jittered over [1 s, 2 s] the first time, the backoff doubling after.
    fn schedule_retry(&mut self, now: f64) {
        if self.closed_by_us || self.terminal || self.room.is_none() {
            return;
        }
        let span = BACKOFF_MIN_MS.max(self.backoff - BACKOFF_MIN_MS);
        self.retry_at = Some(now + BACKOFF_MIN_MS + self.rand() * span);
        self.backoff = BACKOFF_MAX_MS.min(self.backoff * 2.0);
    }

    /// `_afterMintHold(at)`: not before the minter's next mint may be asked.
    fn after_mint_hold(&mut self, at: Option<f64>, now: f64) -> Option<f64> {
        let hold = self.minter.as_mut().map_or(0.0, |m| m.cool_ms());
        match at {
            Some(a) if hold > 0.0 => Some(a.max(now + hold + self.rand() * BACKOFF_MIN_MS)),
            _ => at,
        }
    }

    // ── sending ────────────────────────────────────────────────────

    /// `_send(o)`: down my room's socket, the hello and a ping before its welcome and nothing else.
    fn send(&mut self, o: &Value, now: f64) -> bool {
        let Some(ws) = self.ws else {
            return false;
        };
        if self.status != Status::Open {
            return false;
        }
        let t = o.get("t").and_then(Value::as_str);
        if t != Some("hello") && t != Some("ping") && !self.welcomed.contains(&ws) {
            return false;
        }
        self.raw_send(ws, stringify(o), now);
        self.stats.sent += 1;
        true
    }

    /// One frame down `sock`, through LONE-SLEEP's `loneAhead` on a cell's socket: a frame that is no ping, hello, pose
    /// or lease, said while lone, takes my pose ahead of it.
    /// The wrappers are chosen by the room the socket was opened for (`loneAhead(_leased(ws))`); the lease's is
    /// `feats::lease_send`.
    fn raw_send(&mut self, sock: SockId, text: String, now: f64) {
        let cell = self
            .made_room
            .get(&sock)
            .is_some_and(|r| rooms::is_cell_room(r));
        if cell {
            let quiet = [
                "{\"t\":\"ping\"",
                "{\"t\":\"hello\"",
                "{\"t\":\"pose\"",
                "{\"t\":\"lease\"",
            ]
            .iter()
            .any(|p| text.starts_with(p));
            if !quiet {
                if self.lone_was && self.welcomed.contains(&sock) {
                    self.pose_ahead(sock, now);
                }
                if text.starts_with("{\"t\":\"grant\",\"k\":\"mint\"") {
                    self.lone_hold = now + LONE_HOLD_MS;
                }
            }
        }
        self.lease_send(sock, text, now);
    }

    fn pose_ahead(&mut self, sock: SockId, now: f64) {
        let Some(pose) = self.pose.clone() else {
            return;
        };
        if self.dead {
            return;
        }
        let mine = Some(sock) == self.ws;
        let same = if mine {
            self.last_sent
                .as_ref()
                .is_some_and(|l| stands_at(l.get("x"), l.get("z"), int32(l.get("mv")), &pose))
        } else {
            self.halo_stands(sock, &pose)
        };
        if same {
            return;
        }
        let mut out = pose.clone();
        if let Value::Object(m) = &mut out {
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        self.lease_send(sock, stringify(&json!({"t": "pose", "p": out})), now);
        self.stats.sent += 1;
        if mine {
            self.last_sent = Some(pose);
            self.last_sent_at = now;
            self.stats.poses += 1;
        } else {
            self.halo_posed_now(sock, &out, now);
        }
    }

    /// `_stampTs()`: a pose's send time, never less than one past the last.
    fn stamp_ts(&mut self, now: f64) -> f64 {
        self.ts_last = (self.ts_last + 1.0).max(now.floor());
        self.ts_last % L::POSE_TS_MOD as f64
    }

    fn stalled(&self, sock: Option<SockId>, now: f64) -> bool {
        sock.and_then(|s| self.ear.get(&s))
            .is_some_and(|e| e.asked.is_some_and(|a| now - a >= LINE_STALL_MS))
    }

    fn pose_held(&mut self, sock: Option<SockId>, now: f64) -> bool {
        self.stalled(sock, now)
            && sock.is_some_and(|s| now - self.ear_of(s).posed < L::HEARTBEAT_MS as f64)
    }

    fn alone(&self) -> bool {
        let rf = |w: &SockId| self.rf_on.get(w).copied().unwrap_or(false);
        let refereed = self.halo_whole
            || self.ws.is_some_and(|w| rf(&w))
            || self.halo.values().any(|h| h.ws.is_some_and(|w| rf(&w)));
        let room = self.room.clone().unwrap_or_default();
        !refereed
            && self.others_here() == 0.0
            && self.peers.is_empty()
            && (rooms::is_cell_room(&room) || rooms::is_world_room(&room))
    }

    fn lone(&self, now: f64) -> bool {
        let room = self.room.clone().unwrap_or_default();
        self.alone()
            && self.lone_ok
            && self.presence
            && rooms::is_cell_room(&room)
            && self.status == Status::Open
            && self.ws.is_some_and(|w| self.welcomed.contains(&w))
            && now >= self.lone_hold
    }

    fn lone_wake(&mut self, now: f64) {
        if self.lone_was && !self.dead && !self.lone(now) {
            if let Some(p) = self.pose.clone() {
                self.send_pose(p, now);
            }
        }
    }

    /// `sendPose(pose)`: at POSE_HZ when it moved, every HEARTBEAT_MS regardless (none while alone). Whether it went.
    pub fn send_pose(&mut self, pose: Value, now: f64) -> bool {
        if !self.presence {
            return false;
        }
        if self.pose.as_ref().is_some_and(|last| {
            LONE_FIGHT_KEYS
                .iter()
                .any(|k| int32(last.get(*k)) != int32(pose.get(*k)))
        }) {
            self.lone_hold = now + LONE_HOLD_MS;
        }
        let lone = self.lone(now);
        self.lone_was = lone;
        let hold = lone && now - self.last_sent_at < LONE_POSE_MS;
        let lone_say = lone && !hold;
        self.pose = Some(pose.clone());
        self.dead = false;
        if hold {
            return false;
        }
        if now - self.last_sent_at < 1000.0 / pose_hz_for(self.peers.len()) {
            return false;
        }
        let quiet = self.alone();
        if !pose_changed(self.last_sent.as_ref(), Some(&pose))
            && (now - self.last_sent_at < L::HEARTBEAT_MS as f64 || quiet)
        {
            return false;
        }
        let halo_open = self
            .halo
            .values()
            .any(|h| h.status == HaloStatus::Open && h.ws.is_some());
        if !(self.ws.is_some() && self.status == Status::Open) && !halo_open {
            return false;
        }
        let mut out = pose.clone();
        if let Value::Object(m) = &mut out {
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        let mut went = if self.pose_held(self.ws, now) {
            false
        } else {
            self.send(&json!({"t": "pose", "p": out}), now)
        };
        if went {
            if let Some(ws) = self.ws {
                self.ear_of(ws).posed = now;
            }
        }
        let whole = !went || self.halo_whole;
        let halos: Vec<(String, Option<SockId>, HaloStatus)> = if lone_say {
            Vec::new()
        } else {
            self.halo
                .iter()
                .map(|(r, h)| (r.clone(), h.ws, h.status))
                .collect()
        };
        let text = stringify(&json!({"t": "pose", "p": out}));
        for (room, ws, status) in halos {
            let Some(ws) = ws.filter(|w| status == HaloStatus::Open && self.welcomed.contains(w))
            else {
                continue;
            };
            if self.pose_held(Some(ws), now) {
                continue;
            }
            let rf = self.rf_on.get(&ws).copied().unwrap_or(false);
            if !whole
                && !rf
                && !smooth::halo_pose_due(self.halo_posed.get(&ws), &out, now)
                && !self.halo_alone(&room, &out)
            {
                self.stats.halo_thinned += 1;
                continue;
            }
            self.raw_send(ws, text.clone(), now);
            self.stats.sent += 1;
            went = true;
            self.halo_posed_now(ws, &out, now);
            self.ear_of(ws).posed = now;
        }
        if !went {
            return false;
        }
        self.last_sent = Some(pose);
        self.last_sent_at = now;
        self.stats.poses += 1;
        true
    }

    /// `sendDeath()`: my last pose, flagged dead, past the pose rate; every hello after says it.
    pub fn send_death(&mut self, now: f64) -> bool {
        let Some(last) = self.pose.clone().or_else(|| self.last_sent.clone()) else {
            return false;
        };
        if !self.presence {
            return false;
        }
        self.dead = true;
        let mut p = last;
        if let Value::Object(m) = &mut p {
            m.insert("mv".into(), json!(0));
            m.insert("dd".into(), json!(1));
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        let s = stringify(&json!({"t": "pose", "p": p}));
        let mut socks: Vec<SockId> = self
            .ws
            .filter(|w| self.status == Status::Open && self.welcomed.contains(w))
            .into_iter()
            .collect();
        socks.extend(
            self.halo
                .values()
                .filter(|h| h.status == HaloStatus::Open)
                .filter_map(|h| h.ws)
                .filter(|w| self.welcomed.contains(w)),
        );
        for ws in &socks {
            self.raw_send(*ws, s.clone(), now);
            self.stats.sent += 1;
        }
        !socks.is_empty()
    }

    /// `sendChat(text, {ch, me})`: cleaned and gated as the relay cleans and gates it. Whether it went.
    pub fn send_chat(&mut self, text: &str, ch: Option<&str>, me: bool, now: f64) -> bool {
        self.send_chat_items(text, ch, me, None, now)
    }

    /// `sendChat(text, {ch, me, items})`: and the items linked beside the words (`item` alone is a list of one), when
    /// the wire admits them all.
    pub fn send_chat_items(
        &mut self,
        text: &str,
        ch: Option<&str>,
        me: bool,
        items: Option<&[Value]>,
        now: f64,
    ) -> bool {
        let line = sanitize_chat_str(text);
        if line.is_empty() {
            return false;
        }
        if let Some(may) = self.may_chat.as_mut() {
            if !may(&line) {
                return false;
            }
        }
        if let Some(c) = ch {
            if !dfo_wire::relay::CHAT_LINE_CHANNELS.contains(&c)
                || !(if c == "guild" {
                    self.guild_ok
                } else {
                    self.chan_ok
                })
            {
                return false;
            }
            if c == "staff" && !self.staff_ok {
                return false;
            }
        }
        if me && !self.emote_ok {
            return false;
        }
        let wired = items
            .filter(|l| !l.is_empty())
            .map(|l| dfo_wire::relay::law::peers::valid_chat_items(&Value::Array(l.to_vec())))
            .filter(|w| w.as_array().is_some_and(|a| !a.is_empty()));
        let gate = token_gate(
            self.cbucket,
            now,
            L::CHAT_HZ_MAX as f64,
            L::CHAT_HZ_MAX as f64,
        );
        if !gate.pass {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("chat"));
        f.insert("text".into(), json!(line));
        if let Some(c) = ch {
            f.insert("ch".into(), json!(c));
        }
        if me {
            f.insert("me".into(), json!(true));
        }
        if let Some(w) = wired {
            let first = w[0].clone();
            f.insert("items".into(), w);
            f.insert("item".into(), first);
        }
        if !self.send(&Value::Object(f), now) {
            return false;
        }
        self.cbucket = Some(gate.bucket);
        self.stats.chats += 1;
        true
    }

    /// Any frame of a feature this port hands on (a trade, a gate word...), down my room's socket after its welcome.
    pub fn send_frame(&mut self, frame: &Value, now: f64) -> bool {
        self.send(frame, now)
    }

    // ── the clock ──────────────────────────────────────────────────

    /// `tick()`: the retry, the heartbeat and pings, the fair ask, the seat's ask, the unconfirmed prune.
    pub fn tick(&mut self, now: f64) {
        if self.token_retry && self.retry_at.is_some_and(|r| now < r) {
            let room = self.room.clone().unwrap_or_default();
            if self.minter.as_mut().is_some_and(|m| m.holds(&room)) {
                self.retry_at = Some(now);
            }
        }
        if self.retry_at.is_some_and(|r| now >= r)
            && self.ws.is_none()
            && !self.closed_by_us
            && !self.terminal
            && self.room.is_some()
        {
            let hold = match self.drop_at {
                Some(d) => self
                    .wave
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .hold_until(Some(d), now),
                None => None,
            };
            self.drop_at = None;
            if let Some(h) = hold {
                self.retry_at = Some(h);
            } else {
                self.retry_at = None;
                self.stats.reconnects += 1;
                self.open(now);
            }
        }
        self.tick_halo_retries(now);
        if !self.presence
            && self.status == Status::Open
            && now - self.last_sent_at >= L::HEARTBEAT_MS as f64
            && self.send(&json!({"t": "ping"}), now)
        {
            self.last_sent_at = now;
        }
        self.tick_lease(now);
        let room = self.room.clone().unwrap_or_default();
        if self.status == Status::Open && rooms::is_social_room(&room) {
            let n = self.others_here() + 1.0;
            self.wave
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .note_online(n as i64);
        }
        let ping = L::PING_MS as f64;
        let deaf = self
            .ws
            .is_some_and(|w| now - self.ear.get(&w).map_or(f64::NEG_INFINITY, |e| e.heard) >= ping)
            && now - self.last_ping_at >= ping;
        if self.presence
            && self.status == Status::Open
            && (now - self.last_sent_at.max(self.last_ping_at) >= ping || deaf)
        {
            if let Some(w) = self.ws {
                self.asked_on(w, now);
            }
            let went = self.send(&json!({"t": "ping"}), now);
            let halos: Vec<SockId> = self
                .halo
                .values()
                .filter(|h| h.status == HaloStatus::Open)
                .filter_map(|h| h.ws)
                .collect();
            for w in halos {
                self.asked_on(w, now);
                self.raw_send(w, "{\"t\":\"ping\"}".into(), now);
            }
            if went {
                self.last_ping_at = now;
            }
        }
        if self.presence {
            self.tick_halo_pings(now);
        }
        if self.presence && self.status == Status::Open {
            self.ask_round(now);
        }
        self.ask_seat(now);
        if self.orders.rn_order.is_some() {
            self.flush_renown(now);
        }
        if !self.orders.gd_held.is_empty() {
            self.flush_guild(now);
        }
        if !self.orders.hm_held.is_empty() {
            self.flush_home(now);
        }
        self.flush_look(now);
        self.flush_rehello(now);
        self.tick_yard(now);
        let ids: Vec<String> = self.peers.keys().cloned().collect();
        for id in ids {
            let Some(p) = self.peers.get(&id) else {
                continue;
            };
            if p.unconfirmed.is_some() && now - p.seen_at > PEER_TIMEOUT_MS {
                let rs: Vec<String> = p
                    .unconfirmed
                    .as_ref()
                    .map(|u| u.keys().cloned().collect())
                    .unwrap_or_default();
                for r in rs {
                    self.unmember(&r, &id);
                }
            }
            if let Some(p) = self.peers.get_mut(&id) {
                if !p.pose.is_null() {
                    p.play.draw(&p.pose, now);
                }
            }
        }
    }

    fn who_gate(&self, now: f64) -> crate::gate::Gated {
        token_gate(
            self.wbucket,
            now,
            L::WHO_HZ_MAX as f64,
            L::WHO_HZ_MAX as f64,
        )
    }

    fn ask_who(&mut self, room: &str, id: &str, now: f64) -> bool {
        if id == self.id || self.peers.get(id).is_some_and(|p| p.told && !p.recall) {
            return false;
        }
        if self
            .who
            .get(id)
            .is_some_and(|at| now - at < L::WHO_RETRY_MS as f64)
        {
            return false;
        }
        let ws = if Some(room) == self.room.as_deref() {
            self.ws.filter(|_| self.status == Status::Open)
        } else {
            self.halo
                .get(room)
                .filter(|h| h.status == HaloStatus::Open)
                .and_then(|h| h.ws)
        };
        let Some(ws) = ws.filter(|w| self.welcomed.contains(w)) else {
            return false;
        };
        let gate = self.who_gate(now);
        self.wbucket = Some(gate.bucket);
        if !gate.pass {
            return false;
        }
        self.raw_send(ws, stringify(&json!({"t": "who", "id": id})), now);
        self.stats.sent += 1;
        if self.who.len() >= 256 {
            self.who.retain(|_, t| now - *t < L::WHO_RETRY_MS as f64);
        }
        self.who.shift_remove(id);
        self.who.insert(id.to_string(), now);
        true
    }

    fn ask_round(&mut self, now: f64) {
        if !self.who_gate(now).pass {
            return;
        }
        let ids: Vec<String> = self
            .peers
            .values()
            .filter(|p| !p.told || p.recall)
            .map(|p| p.id.clone())
            .collect();
        if ids.is_empty() {
            self.ask_cursor = None;
            return;
        }
        let from = self
            .ask_cursor
            .as_ref()
            .map_or(0, |c| ids.iter().position(|i| i == c).map_or(0, |i| i + 1));
        for k in 0..ids.len() {
            let id = ids[(from + k) % ids.len()].clone();
            let room = self
                .peers
                .get(&id)
                .and_then(|p| p.heard_in.clone())
                .or_else(|| self.room.clone())
                .unwrap_or_default();
            if self.ask_who(&room, &id, now) {
                self.ask_cursor = Some(id);
                continue;
            }
            if !self.who_gate(now).pass {
                return;
            }
        }
    }

    fn ask_seat(&mut self, now: f64) {
        let Some(last) = self.last_sent.clone() else {
            return;
        };
        let room = self.room.clone().unwrap_or_default();
        let due = self.presence
            && rooms::seat_streams(&room)
            && self.seat_live_ok
            && self.status == Status::Open
            && self.host.is_some()
            && !self.is_host()
            && now - self.seat_heard_at >= L::FOES_STALE_MS as f64
            && now - self.seat_asked_at >= L::FOES_FULL_MS as f64;
        if !due {
            return;
        }
        self.seat_asked_at = now;
        let mut p = last;
        if let Value::Object(m) = &mut p {
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        self.send(&json!({"t": "pose", "p": p}), now);
    }

    // ── reading ────────────────────────────────────────────────────

    fn receive(&mut self, data: &str, room: &str, now: f64) {
        if dfo_wire::relay::js_len(data) > L::INBOUND_FRAME_MAX as usize {
            self.stats.oversize += 1;
            return;
        }
        let Ok(m) = serde_json::from_str::<Value>(data) else {
            return;
        };
        if !m.is_object() {
            return;
        }
        match m.get("t").and_then(Value::as_str) {
            Some("poses") => {
                self.poses(&m, room, L::WIRE2_BATCH_MAX as usize, now);
            }
            Some("fb") => self.batch(&m, room, now),
            _ => self.frame(m, room, now),
        }
    }

    fn poses(&mut self, m: &Value, room: &str, max: usize, now: f64) -> usize {
        let l = m
            .get("l")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut i = 0;
        while i < l.len() && i < max {
            if let Value::Array(e) = &l[i] {
                let id = e.first().cloned().unwrap_or(Value::Null);
                let p = e.get(1).cloned().unwrap_or(Value::Null);
                let mut f = Map::new();
                f.insert("t".into(), json!("pose"));
                f.insert("id".into(), id);
                f.insert("p".into(), p);
                self.frame(Value::Object(f), room, now);
            }
            i += 1;
        }
        i
    }

    fn batch(&mut self, m: &Value, room: &str, now: f64) {
        let f = m
            .get("f")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut left = L::WIRE2_BATCH_MAX as usize;
        for x in f {
            if left == 0 {
                break;
            }
            if !x.is_object() {
                left -= 1;
                continue;
            }
            match x.get("t").and_then(Value::as_str) {
                Some("poses") => {
                    let took = self.poses(&x, room, left, now);
                    left = left.saturating_sub(took.max(1));
                }
                Some("fb") => left -= 1,
                _ => {
                    left -= 1;
                    self.frame(x, room, now);
                }
            }
        }
    }

    fn line_in(&mut self, room: &str, ch: Option<&str>, now: f64) -> bool {
        let g = match ch {
            Some("party") => {
                let g = token_gate(
                    self.in_party_chat,
                    now,
                    L::PARTY_CHAT_ROOM_HZ_MAX as f64,
                    L::PARTY_CHAT_ROOM_HZ_MAX as f64,
                );
                self.in_party_chat = Some(g.bucket);
                g
            }
            Some("guild") => {
                let g = token_gate(
                    self.in_guild_chat,
                    now,
                    L::GUILD_CHAT_ROOM_HZ_MAX as f64,
                    L::GUILD_CHAT_ROOM_HZ_MAX as f64,
                );
                self.in_guild_chat = Some(g.bucket);
                g
            }
            _ => {
                let g = token_gate(
                    self.in_chat.get(room).copied(),
                    now,
                    L::CHAT_ROOM_HZ_MAX as f64,
                    L::CHAT_ROOM_HZ_MAX as f64,
                );
                self.in_chat.insert(room.to_string(), g.bucket);
                g
            }
        };
        if !g.pass {
            self.stats.chats_dropped += 1;
        }
        g.pass
    }

    fn law_in(&mut self, room: &str, now: f64) -> bool {
        let g = token_gate(
            self.in_law.get(room).copied(),
            now,
            LAW_IN_HZ_MAX,
            LAW_IN_BURST,
        );
        self.in_law.insert(room.to_string(), g.bucket);
        if !g.pass {
            self.stats.chats_dropped += 1;
        }
        g.pass
    }

    fn frame(&mut self, m: Value, room: &str, now: f64) {
        self.stats.received += 1;
        let primary = Some(room) == self.room.as_deref();
        let id = str_of(&m, "id");
        let kind = m.get("t").and_then(Value::as_str).unwrap_or("").to_string();
        match kind.as_str() {
            "welcome" => self.welcome(&m, room, primary, now),
            "lease" => self.lease_in(&m, room, now),
            "frozen" => self.frozen_in(&m, room, now),
            "yard" => {
                if primary && rooms::is_social_room(room) {
                    self.hear_yard(&m, now);
                }
            }
            "host" => {
                if primary {
                    self.set_host(id, now);
                }
            }
            "gp" => {
                if primary {
                    if let Some(p) = gs_pass_of(&m, room) {
                        self.gs_pass = Some(p);
                    }
                }
            }
            "join" => {
                let Some(id) = id.filter(|i| *i != self.id) else {
                    return;
                };
                if let Some(rc) = self.room_count {
                    let n = m.get("n");
                    self.room_count = Some(if is_safe_integer(n) && number(n) >= 1.0 {
                        number(n)
                    } else if !self.peers.contains_key(&id) {
                        rc + 1.0
                    } else {
                        rc
                    });
                }
                self.member(room, &id, &m, now, true);
                if primary {
                    self.last_sent_at = 0.0;
                }
            }
            "leave" => {
                let Some(id) = id else {
                    return;
                };
                if let Some(rc) = self.room_count {
                    if id != self.id {
                        let n = m.get("n");
                        if is_safe_integer(n) && number(n) >= 1.0 {
                            self.room_count = Some(number(n));
                        } else if self.rooms.get(room).is_some_and(|s| s.contains(&id))
                            || !self.peers.contains_key(&id)
                        {
                            self.room_count = Some((rc - 1.0).max(0.0));
                        }
                    }
                }
                self.unmember(room, &id);
            }
            "pose" => self.pose_in(&m, room, now),
            "chat" if m.get("ch").and_then(Value::as_str) == Some("staff") => {
                let sl = m.get("sl");
                if !rooms::is_social_room(room)
                    || !is_safe_integer(sl)
                    || number(sl) <= 0.0
                    || !self.law_in(room, now)
                {
                    return;
                }
                self.staff_ok = true;
                self.events.push(Event::StaffNudge(number(sl) as i64));
            }
            "chat" => self.chat_in(&m, room, now),
            "n" => {
                let n = m.get("n");
                let seat = 1.0;
                if primary && rooms::is_chat_room(room) && is_safe_integer(n) && number(n) >= seat {
                    let held = self.rooms.get(room).map_or(0.0, |s| s.len() as f64);
                    self.room_count = (number(n) > held + seat).then(|| number(n));
                }
            }
            "law" | "banned" | "slowed" => {
                if !self.law_in(room, now) {
                    return;
                }
                let v = match kind.as_str() {
                    "law" => m
                        .get("order")
                        .and_then(Value::as_str)
                        .filter(|o| !o.is_empty() && dfo_wire::relay::js_len(o) <= 1024)
                        .map(|o| json!({"order": o})),
                    "banned" => m
                        .get("until")
                        .filter(|u| is_safe_integer(Some(u)) && number(Some(u)) >= 0.0)
                        .map(|u| json!({"until": u})),
                    _ => m
                        .get("ms")
                        .filter(|x| {
                            is_safe_integer(Some(x))
                                && number(Some(x)) > 0.0
                                && number(Some(x)) <= 60_000.0
                        })
                        .map(|x| json!({"ms": x})),
                };
                if let Some(value) = v {
                    self.events.push(Event::Law { kind, value });
                }
            }
            "error" => {
                if primary {
                    self.status = Status::Error;
                    self.error = Some(match m.get("m") {
                        None | Some(Value::Null) => words::RELAY_ERROR.into(),
                        Some(x) => js_string(x),
                    });
                }
            }
            _ => {
                if !self.feature_frame(&kind, &m, room, primary, now) {
                    self.events.push(Event::Frame {
                        room: room.into(),
                        frame: m,
                    });
                }
            }
        }
    }

    fn welcome(&mut self, m: &Value, room: &str, primary: bool, now: f64) {
        if primary {
            self.shard_miss = 0;
        }
        self.welcomes += 1;
        let ws = if primary {
            self.ws
        } else {
            self.halo.get(room).and_then(|h| h.ws)
        };
        if let Some(ws) = ws {
            self.welcomed.insert(ws);
        }
        let ly = m.get("ly");
        let ly = if rooms::is_layered(room)
            && is_integer(ly)
            && number(ly) > 0.0
            && number(ly) < L::LAYERS_MAX as f64
        {
            number(ly) as i64
        } else {
            0
        };
        let cover = if rooms::is_cell_room(room) {
            node_of_cells(m.get("cells")).filter(|n| is_coarse_node(n) && covers_cell(n, room))
        } else {
            None
        };
        if primary {
            self.layer = ly;
            self.layer_room = Some(room.to_string());
            self.cover = cover;
            self.gs_at = m.get("gs").and_then(gs_address_of);
            self.gs_pass = gs_pass_of(m, room);
            self.claim_at = None;
            self.backoff = BACKOFF_MIN_MS;
        } else if let Some(h) = self.halo.get_mut(room) {
            h.ly = ly;
            h.cover = cover;
            h.gs_pass = gs_pass_of(m, room);
            h.backoff = BACKOFF_MIN_MS;
        }
        self.retire(ws);
        let v = m
            .get("v")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty() && dfo_wire::relay::js_len(v) <= 32)
            .map(str::to_string);
        if primary {
            self.seat_live_ok = relay_at_least(v.as_deref(), SEAT_RELAY_MIN);
            self.seat_heard_at = now;
        }
        if let Some(v) = &v {
            self.events.push(Event::Relay(v.clone()));
        }
        self.welcome_flags(v.as_deref(), room, primary);
        if primary {
            self.chan_ok = relay_at_least(v.as_deref(), L::CHAN_RELAY_MIN);
            self.emote_ok = relay_at_least(v.as_deref(), L::EMOTE_RELAY_MIN);
            self.lone_ok = relay_at_least(v.as_deref(), L::WORLD_WIDE_RELAY_MIN);
            self.guild_ok = relay_at_least(v.as_deref(), L::GUILD_RELAY_MIN);
            if self.wild_zone == 1 && self.ok("wild") {
                if let Some(ws) = ws {
                    self.say_zone(ws, 1, false, false, now);
                    self.wild_zone_at = now;
                }
            }
            self.grant_mode = Some(
                if relay_at_least(v.as_deref(), laws::GRANT_RELAY_MIN) && rooms::streams_foes(room)
                {
                    m.get("gm")
                        .and_then(Value::as_str)
                        .map_or("off", laws::grant_mode_of)
                } else {
                    "off"
                }
                .to_string(),
            );
            self.relay_v = v.clone();
        }
        if let Some(ws) = ws {
            let o = &mut self.orders;
            o.rn_sock.entry(ws).or_default().ok = relay_at_least(v.as_deref(), L::RENOWN_RELAY_MIN);
            self.flush_renown(now);
            let g = self
                .orders
                .gd_sock
                .entry(ws)
                .or_insert((false, f64::NEG_INFINITY));
            g.0 = relay_at_least(v.as_deref(), L::GUILD_RELAY_MIN);
            self.flush_guild(now);
        }
        if primary {
            self.orders.hm_at = f64::NEG_INFINITY;
            self.flush_home(now);
            if rooms::is_social_room(room) {
                let ev = m
                    .get("ev")
                    .filter(|e| crate::smooth::truthy(Some(&peers_law::valid_live_event(e))));
                let ev = ev.map_or(
                    Value::Null,
                    |e| json!({"kind": e.get("kind"), "at": e.get("at")}),
                );
                self.set_event(ev, false);
                self.lease_door = m.get("ldo").and_then(Value::as_f64) == Some(1.0);
                self.yard_link_welcomed(m, now);
            }
            self.events.push(Event::Welcomed {
                room: room.into(),
                frame: m.clone(),
            });
        }
        if let Some(ws) = ws {
            self.rf_on
                .insert(ws, m.get("rf").and_then(Value::as_f64) == Some(1.0));
        }
        let mut keep = IndexSet::new();
        for p in m
            .get("peers")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(pid) = p.get("id").and_then(Value::as_str).map(str::to_string) else {
                continue;
            };
            if pid == self.id {
                continue;
            }
            keep.insert(pid.clone());
            self.member(room, &pid, &p, now, true);
        }
        let held: Vec<String> = self
            .rooms
            .get(room)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        for pid in held {
            if !keep.contains(&pid) {
                if let Some(p) = self.peers.get_mut(&pid) {
                    p.unconfirmed
                        .get_or_insert_with(IndexMap::new)
                        .insert(room.to_string(), now);
                }
            }
        }
        let n = m.get("n");
        self.room_count = (is_finite(n) && number(n) > keep.len() as f64 + 1.0).then(|| number(n));
        if !primary {
            return;
        }
        self.set_host(str_of(m, "host"), now);
        if is_finite(m.get("now")) {
            let wall = (self.wall)();
            let at = number(m.get("now"));
            if (at - wall).abs() < 366.0 * 24.0 * 3600.0 * 1000.0 {
                self.clock_offset_ms = at - wall;
                self.events.push(Event::Clock(self.clock_offset_ms));
            }
        }
        if let Some(w) = m.get("world").filter(|w| w.is_object()) {
            self.events.push(Event::World(w.clone()));
        }
    }

    fn set_host(&mut self, id: Option<String>, now: f64) {
        if id == self.host {
            return;
        }
        self.host = id;
        self.seat_heard_at = now;
        let mine = self.is_host();
        self.events.push(Event::Host {
            id: self.host.clone(),
            mine,
        });
    }

    fn chat_in(&mut self, m: &Value, room: &str, now: f64) {
        let text = m
            .get("text")
            .and_then(Value::as_str)
            .map(sanitize_chat_str)
            .unwrap_or_default();
        let Some(id) = str_of(m, "id") else {
            return;
        };
        if text.is_empty() {
            return;
        }
        let ch = m
            .get("ch")
            .and_then(Value::as_str)
            .filter(|c| dfo_wire::relay::CHAT_LINE_CHANNELS.contains(c))
            .map(str::to_string);
        if !self.line_in(room, ch.as_deref(), now) {
            return;
        }
        let list = match (m.get("items"), m.get("item")) {
            (Some(Value::Array(a)), _) if !a.is_empty() => Some(a.clone()),
            (_, Some(i @ Value::Object(_))) => Some(vec![i.clone()]),
            _ => None,
        };
        let mut line = Map::new();
        line.insert("id".into(), json!(id));
        line.insert(
            "name".into(),
            sanitize_name(m.get("name").unwrap_or(&Value::Null)),
        );
        line.insert("text".into(), json!(text));
        line.insert(
            "at".into(),
            if is_finite(m.get("at")) {
                m["at"].clone()
            } else {
                js::num(now)
            },
        );
        line.insert("mine".into(), json!(id == self.id));
        line.insert("sub".into(), sub_of(m).map_or(Value::Null, Value::from));
        line.insert("ch".into(), ch.map_or(Value::Null, Value::from));
        if m.get("me") == Some(&Value::Bool(true)) {
            line.insert("me".into(), json!(true));
        }
        if let Some(l) = list {
            line.insert("item".into(), l[0].clone());
            line.insert("items".into(), Value::Array(l));
        }
        if let Some(sg) = m.get("sg").and_then(Value::as_str).filter(|s| {
            s.len() == 86
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        }) {
            line.insert("sg".into(), json!(sg));
            if let Some(raw) = m
                .get("text")
                .and_then(Value::as_str)
                .filter(|t| dfo_wire::relay::js_len(t) <= L::CHAT_MAX as usize)
            {
                line.insert("raw".into(), json!(raw));
            }
        }
        self.events.push(Event::Chat(Value::Object(line)));
    }

    fn pose_in(&mut self, m: &Value, room: &str, now: f64) {
        let pose = valid_pose(m.get("p").unwrap_or(&Value::Null));
        let Some(id) = str_of(m, "id") else {
            return;
        };
        if pose.is_null() || id == self.id {
            return;
        }
        let dd = js::int32(pose.get("dd")) != 0
            || pose.get("dd").is_some_and(|d| d.as_bool() == Some(true));
        if !dd && self.died_since(&id, &pose, now) {
            return;
        }
        self.rooms
            .entry(room.to_string())
            .or_default()
            .insert(id.clone());
        if !dd {
            self.fallen.shift_remove(&id);
        }
        if dd {
            let name = self.peers.get(&id).map(|p| p.name.clone());
            self.fell(&id, name, pose, room, now, false);
            return;
        }
        if let Some(p) = self.peers.get_mut(&id) {
            if !p.told || p.recall {
                p.heard_in = Some(room.to_string());
            }
            if let Some(u) = p.unconfirmed.as_mut() {
                u.shift_remove(room);
                if u.is_empty() {
                    p.unconfirmed = None;
                }
            }
            self.arrive(&id, pose, now, room, false);
            return;
        }
        let stub = json!({"id": id, "name": null, "look": null, "pose": m.get("p").cloned().unwrap_or(Value::Null)});
        self.member(room, &id, &stub, now, false);
        if let Some(p) = self.peers.get_mut(&id) {
            if p.play.src.is_none() {
                p.play.src = Some(room.to_string());
                p.play.src_at = Some(now);
            }
            if !p.told || p.recall {
                p.heard_in = Some(room.to_string());
            }
        }
    }

    /// `_arrive(p, pose, now, room, intro)`: a pose in for a peer, heard through `room`.
    fn arrive(&mut self, id: &str, pose: Value, now: f64, room: &str, intro: bool) {
        let Self {
            peers,
            rooms: held,
            halo,
            ws,
            status,
            cover,
            room: me,
            ..
        } = self;
        let Some(p) = peers.get_mut(id) else {
            return;
        };
        let holds = |src: &str| {
            held.get(src).is_some_and(|s| s.contains(id))
                && halo::in_room_parts(src, me, *ws, *status, halo, cover)
        };
        p.play
            .arrive(&mut p.pose, &mut p.seen_at, pose, now, room, intro, &holds);
    }

    fn died_since(&self, id: &str, pose: &Value, now: f64) -> bool {
        let Some((ts, at)) = self.fallen.get(id) else {
            return false;
        };
        let Some(ts) = ts else {
            return false;
        };
        is_integer(pose.get("ts"))
            && now - at <= TS_RESYNC_MS
            && pose_ts_diff(number(pose.get("ts")), *ts) <= 0.0
    }

    fn fell(
        &mut self,
        id: &str,
        name: Option<Value>,
        pose: Value,
        room: &str,
        now: f64,
        intro: bool,
    ) {
        if !self.fallen.contains_key(id) {
            let ts = is_integer(pose.get("ts")).then(|| number(pose.get("ts")));
            self.fallen.insert(id.to_string(), (ts, now));
            if self.fallen.len() > FALLEN_MAX {
                self.fallen.shift_remove_index(0);
            }
            self.events.push(Event::PeerDeath {
                id: id.into(),
                name,
                pose,
                room: room.into(),
                intro,
            });
        }
        for s in self.rooms.values_mut() {
            s.shift_remove(id);
        }
        self.peers.shift_remove(id);
        self.fallen_in
            .insert(id.to_string(), (room.to_string(), now));
        if self.fallen_in.len() > 64 {
            self.fallen_in.shift_remove_index(0);
        }
    }

    fn member(&mut self, room: &str, id: &str, p: &Value, now: f64, told: bool) {
        let dead = if told {
            valid_pose(p.get("pose").unwrap_or(&Value::Null))
        } else {
            Value::Null
        };
        let dd = |v: &Value| js::int32(v.get("dd")) != 0;
        if !dead.is_null() && !dd(&dead) && self.died_since(id, &dead, now) {
            return;
        }
        self.rooms
            .entry(room.to_string())
            .or_default()
            .insert(id.to_string());
        if let Some(have) = self.peers.get_mut(id) {
            let last = if have.play.timed {
                have.play.ts_raw.map(js::num)
            } else {
                have.pose.get("ts").cloned()
            };
            let heard_since = is_integer(dead.get("ts"))
                && is_integer(last.as_ref())
                && pose_ts_diff(number(dead.get("ts")), number(last.as_ref())) < 0.0;
            if let Some(u) = have.unconfirmed.as_mut() {
                u.shift_remove(room);
                if u.is_empty() {
                    have.unconfirmed = None;
                }
            }
            if !dead.is_null() && dd(&dead) && heard_since {
                return;
            }
            if told {
                have.name = sanitize_name(p.get("name").unwrap_or(&Value::Null));
                have.look = p.get("look").cloned().unwrap_or(Value::Null);
                have.told = true;
                have.recall = false;
                if let Some(s) = sub_of(p) {
                    have.sub = Some(s);
                }
                have.lv = peers_law::read_renown(p);
                have.gt = peers_law::read_guild_tag(p);
                let k = Known {
                    name: have.name.clone(),
                    look: have.look.clone(),
                    sub: have.sub.clone(),
                    lv: have.lv.clone(),
                    gt: have.gt.clone(),
                };
                self.remember(id, k);
                let pose = valid_pose(p.get("pose").unwrap_or(&Value::Null));
                if !pose.is_null() {
                    self.arrive(id, pose, now, room, true);
                } else if let Some(have) = self.peers.get_mut(id) {
                    have.seen_at = now;
                }
            }
            if !dead.is_null() && dd(&dead) {
                let name = self.peers.get(id).map(|p| p.name.clone());
                self.fell(id, name, dead, room, now, true);
            }
            return;
        }
        let knew = if told {
            None
        } else {
            self.known.get(id).cloned()
        };
        let k = knew.clone().unwrap_or_else(|| Known {
            name: sanitize_name(p.get("name").unwrap_or(&Value::Null)),
            look: p.get("look").cloned().unwrap_or(Value::Null),
            sub: sub_of(p),
            lv: peers_law::read_renown(p),
            gt: peers_law::read_guild_tag(p),
        });
        let name = k.name.clone();
        let pose = valid_pose(p.get("pose").unwrap_or(&Value::Null));
        let made = Peer {
            id: id.to_string(),
            name: name.clone(),
            play: Play::new(&pose, now),
            pose,
            sub: k.sub.clone(),
            look: k.look.clone(),
            told: told || knew.is_some(),
            recall: !told && knew.is_some(),
            seen_at: now,
            heard_in: None,
            unconfirmed: None,
            lv: k.lv.clone(),
            gt: k.gt.clone(),
        };
        if told {
            self.remember(id, k);
        }
        self.peers.insert(id.to_string(), made);
        if !dead.is_null() && dd(&dead) {
            self.fell(id, Some(name), dead, room, now, true);
        }
    }

    fn remember(&mut self, id: &str, k: Known) {
        self.known.shift_remove(id);
        self.known.insert(id.to_string(), k);
        if self.known.len() > KNOWN_MAX {
            self.known.shift_remove_index(0);
        }
    }

    fn held(&self, id: &str) -> bool {
        self.rooms.values().any(|s| s.contains(id))
    }

    fn unmember(&mut self, room: &str, id: &str) {
        if let Some(s) = self.rooms.get_mut(room) {
            s.shift_remove(id);
        }
        if let Some(p) = self.peers.get_mut(id) {
            if p.play.src.as_deref() == Some(room) {
                p.play.src = None;
            }
            if let Some(u) = p.unconfirmed.as_mut() {
                u.shift_remove(room);
                if u.is_empty() {
                    p.unconfirmed = None;
                }
            }
        }
        if !self.held(id) {
            self.peers.shift_remove(id);
        }
    }

    fn forget_room(&mut self, room: &str) {
        let s = self.rooms.remove(room);
        if Some(room) == self.room.as_deref() {
            self.room_count = None;
            self.forget_hub_lists();
        }
        self.in_chat.remove(room);
        self.in_law.remove(room);
        self.forget_heard(room);
        if let Some(s) = s {
            for id in s {
                if !self.held(&id) {
                    self.peers.shift_remove(&id);
                }
            }
        }
        for p in self.peers.values_mut() {
            if p.play.src.as_deref() == Some(room) {
                p.play.src = None;
            }
        }
    }
}
