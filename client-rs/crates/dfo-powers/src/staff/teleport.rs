//! The staff teleport, the client's half (net/staffTeleport.js): `/tp @player` and `/tpa`. The hub authenticates
//! staff and routes one target's fresh answer only to its asker; the frames' own checks are dfo-wire's
//! (`valid_staff_teleport_in` / `_out`). Destinations stay JSON values: they are wire data of many shapes.

use std::sync::LazyLock;

use dfo_intent::WORLD_PIXEL_SPAN;
use dfo_wire::relay::law::hub::valid_staff_teleport_out;
use regex::Regex;
use serde_json::{json, Map, Value};

use super::re;
use super::rooms::{instance_of, instance_word, private_interior_of};
use crate::js::{is_safe_integer, js_string, js_stringify, to_uint32};

/// `STAFF_TP_RELAY_MIN`: the first relay that carries a staff teleport.
pub const STAFF_TP_RELAY_MIN: f64 = 159.0;
/// `STAFF_TP_TIMEOUT_MS`: how long an ask waits.
pub const STAFF_TP_TIMEOUT_MS: f64 = 8000.0;
/// `STAFF_PULL_RELAY_MIN`: the first relay that carries a pull.
pub const STAFF_PULL_RELAY_MIN: f64 = 281.0;
/// `STAFF_ABYSS_WORLD_RELAY_MIN`: the first relay that takes an abyss pit past the Bay.
pub const STAFF_ABYSS_WORLD_RELAY_MIN: f64 = 284.0;
/// `STAFF_PULL_TIMEOUT_MS`: how long a pull waits for the player's game to land.
pub const STAFF_PULL_TIMEOUT_MS: f64 = 30000.0;
/// `STAFF_TP_ERRORS`: the hub's refusal words.
pub const STAFF_TP_ERRORS: [&str; 8] =
    ["offline", "ambiguous", "busy", "private", "battle", "unavailable", "denied", "frozen"];
/// `STAFF_TP_FALLBACKS`: why the target's game was asked after all.
pub const STAFF_TP_FALLBACKS: [&str; 2] = ["missing", "mismatch"];

/// `staffTeleportSupported(v)`.
pub fn staff_teleport_supported(version: &str) -> bool {
    super::relay_at_least(version, STAFF_TP_RELAY_MIN)
}
/// `staffPullSupported(v)`.
pub fn staff_pull_supported(version: &str) -> bool {
    super::relay_at_least(version, STAFF_PULL_RELAY_MIN)
}
/// `staffAbyssWorldSupported(v)`.
pub fn staff_abyss_world_supported(version: &str) -> bool {
    super::relay_at_least(version, STAFF_ABYSS_WORLD_RELAY_MIN)
}

/// `quietTeleportAllowed(glyphs)`: an Admin (`dev`) or the Shadow Fang - the hub answers from the target's where
/// note, never asking their game. A Dungeon Master's `/tp @player` asks the target's game.
pub fn quiet_teleport_allowed<S: AsRef<str>>(glyphs: &[S]) -> bool {
    glyphs.iter().any(|g| g.as_ref() == "dev" || g.as_ref() == "shadowfang")
}
/// `staffPullAllowed(glyphs)`: who may bring a player to them - the same Admin and Shadow Fang.
pub fn staff_pull_allowed<S: AsRef<str>>(glyphs: &[S]) -> bool {
    quiet_teleport_allowed(glyphs)
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}
/// `finite`: a number within a billion.
fn finite(v: Option<&Value>) -> bool {
    num(v).is_some_and(|x| x.is_finite() && x.abs() <= 1e9)
}
/// `integer(v, max)`.
fn integer(v: Option<&Value>, max: f64) -> bool {
    num(v).is_some_and(|x| is_safe_integer(x) && (0.0..=max).contains(&x))
}
/// wire.js `worldPixelOk`.
fn world_pixel(v: Option<&Value>) -> bool {
    num(v).is_some_and(|x| crate::js::is_integer(x) && x.abs() < f64::from(WORLD_PIXEL_SPAN))
}

static DUNGEON: LazyLock<Regex> = LazyLock::new(|| re(r"^dungeon:m([1-9][0-9]{0,9})(\.[ms])?(\.c[1-9][0-9]{0,2})?"));
static INTERIOR: LazyLock<Regex> = LazyLock::new(|| re(r"^interior:m[1-9]"));
static LAYOUT_PART: LazyLock<Regex> = LazyLock::new(|| re(r"^beautiful-(?:cities|villages)@[0-9]+\.[0-9]+\.[0-9]+$"));

/// `notePlace(p)`: where a where note puts staff - a destination the TP host loads, or `None` for a note this build
/// cannot place. Outside with the note's feet it is exact; otherwise `pos` is null and staff stand at the entrance.
pub fn note_place(p: &Value) -> Option<Value> {
    let (px, py) = (p.get("px"), p.get("py"));
    if !(world_pixel(px) && world_pixel(py)) {
        return None;
    }
    let mut d = Map::new();
    d.insert("pixel".into(), json!({ "x": px, "y": py }));
    d.insert("yaw".into(), json!(0));
    d.insert("pitch".into(), json!(0));
    let inside = num(p.get("in"));
    if inside == Some(0.0) {
        d.insert("kind".into(), json!("exterior"));
        let feet = [p.get("wx"), p.get("wy"), p.get("wz")];
        // validStaffDestination passes every note whose feet are finite within a billion
        let pos = if feet.iter().all(|f| finite(*f)) { json!(feet) } else { Value::Null };
        d.insert("pos".into(), pos);
        return Some(Value::Object(d));
    }
    let rk = p.get("rk").and_then(Value::as_str).unwrap_or("");
    let word = instance_of(rk).and_then(|i| instance_word(&i));
    d.insert("pos".into(), Value::Null);
    if inside == Some(1.0) {
        let m = DUNGEON.captures(rk)?;
        let map_id: f64 = m[1].parse().ok()?;
        if !(is_safe_integer(map_id) && map_id <= 4_294_967_295.0) {
            return None;
        }
        d.insert("kind".into(), json!("dungeon"));
        d.insert("mapId".into(), json!(map_id as u64));
        if let Some(w) = &word {
            d.insert("ins".into(), json!(w));
        }
        d.insert("whole".into(), json!(word.is_some() || (m.get(2).is_none() && m.get(3).is_none())));
        return Some(Value::Object(d));
    }
    let bk = p.get("bk");
    let home = private_interior_of(rk);
    let bkn = num(bk).unwrap_or(f64::NAN);
    let home_door = home.as_ref().and_then(|h| h.building_key()) == Some(bkn);
    if !integer(bk, 4_294_967_295.0) || bkn == 0.0 || !(INTERIOR.is_match(rk) || home_door) {
        return None;
    }
    // the door a strict restore finds by the building's key: its record the key's low byte, its first door
    let record = to_uint32(bkn) & 0xff;
    d.insert("kind".into(), json!("interior"));
    d.insert(
        "door".into(),
        json!({ "blockIndex": 0, "recordIndex": record, "doorIndex": 0, "buildingKey": to_uint32(bkn) }),
    );
    if home.is_some() {
        d.insert("privateRoom".into(), json!(rk));
    }
    if let Some(w) = word {
        d.insert("ins".into(), json!(w));
    }
    Some(Value::Object(d))
}

/// Who a finished `/tp @player` reached, and how.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TpWho {
    pub name: String,
    /// `note`: answered from the where note.
    pub via: Option<String>,
    /// Why the target's game was asked after all (`STAFF_TP_FALLBACKS`).
    pub fb: Option<String>,
}

/// `staffTpLine(who)`: the line a finished `/tp @player` says, and that the player can see it.
pub fn staff_tp_line(who: &TpWho) -> String {
    let name = &who.name;
    if who.via.as_deref() == Some("note") {
        format!(
            "Teleported to {name} from their where note - their game was told nothing, but the player can see you arrive."
        )
    } else if who.fb.as_deref() == Some("missing") {
        format!("Teleported to {name}'s exact position - their game was asked, because their where note was missing (the player can see this).")
    } else if who.fb.as_deref().is_some_and(|f| !f.is_empty()) {
        format!("Teleported to {name}'s exact position - their game was asked, because their where note did not match (the player can see this).")
    } else {
        format!("Teleported to {name}'s exact position (the player can see this).")
    }
}

/// `staffLayout(value)`: `classic`, the layout's packs sorted, or `None` for one the relay refuses.
pub fn staff_layout(value: Option<&Value>) -> Option<String> {
    let s = match value {
        None | Some(Value::Null) => return Some("classic".into()),
        Some(Value::String(s)) if s == "classic" => return Some("classic".into()),
        Some(Value::String(s)) if crate::js::js_len(s) <= 128 => s,
        _ => return None,
    };
    let mut parts: Vec<&str> = s.split('+').collect();
    if parts.len() > 2 || parts.iter().any(|p| !LAYOUT_PART.is_match(p)) {
        return None;
    }
    let vendors: std::collections::HashSet<&str> = parts.iter().map(|p| p.split('@').next().unwrap_or("")).collect();
    if vendors.len() != parts.len() {
        return None;
    }
    parts.sort_unstable();
    Some(parts.join("+"))
}

/// `staffDestinationKey(d)`: a destination's identity - two answers with one key are the same place.
pub fn staff_destination_key(d: &Value) -> String {
    let f = |k: &str| d.get(k).map_or_else(|| "undefined".into(), js_string);
    let opt = |k: &str| d.get(k).filter(|v| !v.is_null()).map_or_else(String::new, js_string);
    let pixel = d.get("pixel").unwrap_or(&Value::Null);
    let site = format!(
        "{}:{},{}",
        f("kind"),
        pixel.get("x").map_or_else(|| "undefined".into(), js_string),
        pixel.get("y").map_or_else(|| "undefined".into(), js_string)
    );
    let undef = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
    match d.get("kind").and_then(Value::as_str) {
        Some("interior") => {
            let cabin = d.get("sailingCabin").filter(|c| truthy(c));
            let ident = match cabin {
                Some(c) => json!([
                    undef(c.get("uid")),
                    undef(c.get("hull")),
                    undef(c.get("origin")),
                    undef(d.get("cabinOwner"))
                ]),
                None => json!([undef(d.get("door")), staff_layout(d.get("layout"))]),
            };
            format!("{site}:{}:{}:{}", js_stringify(&ident), opt("privateRoom"), opt("ins"))
        }
        Some("dungeon") => format!(
            "{site}:{}:{}:{}:{}",
            f("mapId"),
            opt("locationKey"),
            opt("ins"),
            if d.get("whole").is_some_and(truthy) { "w" } else { "" }
        ),
        Some("gate") => {
            let g = d.get("gate").unwrap_or(&Value::Null);
            let c = g.get("c").filter(|v| !v.is_null()).map_or_else(|| "0".into(), js_string);
            format!("gate:{}.{c}", g.get("day").map_or_else(|| "undefined".into(), js_string))
        }
        Some("abyss") => {
            let a = d.get("abyss").unwrap_or(&Value::Null);
            let s = |k: &str| a.get(k).map_or_else(|| "undefined".into(), js_string);
            format!(
                "{site}:{},{}:{},{}",
                s("PitMapX"),
                s("PitMapY"),
                s("TemplateRegionIndex"),
                s("TemplateLocationIndex")
            )
        }
        _ => site,
    }
}

/// JS truthiness of a JSON value.
pub(crate) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `STAFF_TP_ERROR_TEXT`: the line for each refusal word.
pub fn staff_tp_error_text(error: &str) -> Option<&'static str> {
    Some(match error {
        "offline" => "That player is not online.",
        "ambiguous" => "More than one player matches. Use their full name.",
        "busy" => "A player is changing locations or the server is busy. Try again.",
        "private" => "That private room is not ready. Both players and the server need the latest update.",
        "battle" => "That player is in a battle instance. Use its authorized entry.",
        "unavailable" => "The target location is unavailable or their client needs updating.",
        "denied" => "The server did not authorize this staff teleport.",
        "frozen" => "That player is frozen. Lift the freeze first.",
        _ => return None,
    })
}

/// `staffPullLine(who)`: the line a finished pull says to staff.
pub fn staff_pull_line(name: &str) -> String {
    format!("{name} was brought to you (the player can see this).")
}
/// `staffPulledLine()`: the line the player sees on landing.
pub const STAFF_PULLED_LINE: &str = "A staff member brought you here.";

/// What the teleport client asks of its host.
#[derive(Clone, Debug, PartialEq)]
pub enum TpOut {
    /// A frame for the hub link.
    Send(Value),
    /// The pending ask (by nonce) answered: the hub's checked frame, or the line refusing it.
    Settle { nonce: String, result: Result<Value, String> },
    /// The hub brought this game to staff (`pull`): land at `dest`, then call `landed`.
    Land { ticket: Value, dest: Value },
}

/// A pending ask.
#[derive(Clone, Debug, PartialEq)]
struct Pending {
    nonce: String,
    deadline: f64,
}

/// `createStaffTeleportClient`, without its timers and promises: the host sends what it is handed, calls `tick` with
/// the clock, and settles its own waits from `TpOut::Settle`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StaffTeleportClient {
    pending: Option<Pending>,
    serial: u64,
    landing: bool,
    /// Whether this game can land a pull at all (`pulled` given).
    pub can_land: bool,
}

impl StaffTeleportClient {
    /// A client; `can_land` false refuses every pull `unavailable`.
    pub fn new(can_land: bool) -> Self {
        Self { can_land, ..Self::default() }
    }

    fn request(
        &mut self,
        mut frame: Map<String, Value>,
        ms: f64,
        now: f64,
        send: impl FnOnce(&Value) -> bool,
    ) -> Result<String, String> {
        self.serial += 1;
        let nonce = format!("tp-{}", self.serial);
        if self.pending.is_some() {
            return Err("A player lookup is already in progress.".into());
        }
        frame.insert("nonce".into(), json!(nonce));
        self.pending = Some(Pending { nonce: nonce.clone(), deadline: now + ms });
        if !send(&Value::Object(frame)) {
            self.pending = None;
            return Err("Exact player teleport requires an updated, connected server.".into());
        }
        Ok(nonce)
    }

    /// `ask(target)`: `{ name }`, `{ id }` or `{ id, cap: 1 }`. Answers the ask's nonce, or the line refusing it now.
    pub fn ask(
        &mut self,
        target: &Map<String, Value>,
        now: f64,
        send: impl FnOnce(&Value) -> bool,
    ) -> Result<String, String> {
        let mut frame = Map::new();
        frame.insert("k".into(), json!("ask"));
        frame.extend(target.clone());
        self.request(frame, STAFF_TP_TIMEOUT_MS, now, send)
    }

    /// `pull(target, dest)`: bring a player (`{ id }`, `{ acct }` or `{ name }`) to `dest`.
    pub fn pull(
        &mut self,
        target: &Map<String, Value>,
        dest: &Value,
        now: f64,
        send: impl FnOnce(&Value) -> bool,
    ) -> Result<String, String> {
        let mut frame = Map::new();
        frame.insert("k".into(), json!("pull"));
        frame.extend(target.clone());
        frame.insert("dest".into(), dest.clone());
        self.request(frame, STAFF_PULL_TIMEOUT_MS, now, send)
    }

    /// `cancel()`: the connection changed; the pending ask is refused.
    pub fn cancel(&mut self) -> Option<TpOut> {
        let p = self.pending.take()?;
        Some(TpOut::Settle { nonce: p.nonce, result: Err("Teleport cancelled: the connection changed.".into()) })
    }

    /// The clock: a pending ask past its time is refused.
    pub fn tick(&mut self, now: f64) -> Option<TpOut> {
        if self.pending.as_ref().is_some_and(|p| now >= p.deadline) {
            let p = self.pending.take()?;
            return Some(TpOut::Settle {
                nonce: p.nonce,
                result: Err("The player did not answer. They may be offline or need a client update.".into()),
            });
        }
        None
    }

    /// `receive(raw)`: a hub frame, checked by dfo-wire's `valid_staff_teleport_out` first (a bad one changes
    /// nothing). `capture` is the host's exact place now, or `Err(())` when it cannot say (answered `unavailable`).
    pub fn receive(&mut self, raw: &Value, capture: impl FnOnce() -> Result<Map<String, Value>, ()>) -> Vec<TpOut> {
        let m = valid_staff_teleport_out(raw);
        let Some(o) = m.as_object() else { return vec![] };
        match o.get("k").and_then(Value::as_str) {
            Some("capture") => {
                let mut frame = Map::new();
                frame.insert("k".into(), json!("answer"));
                frame.insert("ticket".into(), o.get("ticket").cloned().unwrap_or(Value::Null));
                match capture() {
                    Ok(r) => frame.extend(r),
                    Err(()) => {
                        frame.insert("error".into(), json!("unavailable"));
                    }
                }
                vec![TpOut::Send(Value::Object(frame))]
            }
            Some("pull") => {
                let ticket = o.get("ticket").cloned().unwrap_or(Value::Null);
                if self.landing || !self.can_land {
                    let no = if self.landing { "busy" } else { "unavailable" };
                    return vec![TpOut::Send(json!({ "k": "landed", "ticket": ticket, "no": no }))];
                }
                self.landing = true;
                vec![TpOut::Land { ticket, dest: o.get("dest").cloned().unwrap_or(Value::Null) }]
            }
            _ => {
                let nonce = o.get("nonce").and_then(Value::as_str);
                if self.pending.as_ref().map(|p| p.nonce.as_str()) != nonce || nonce.is_none() {
                    return vec![];
                }
                let p = self.pending.take().map(|p| p.nonce).unwrap_or_default();
                let result = match o.get("error") {
                    Some(e) => Err(staff_tp_error_text(e.as_str().unwrap_or("")).unwrap_or("undefined").to_string()),
                    None => Ok(m.clone()),
                };
                vec![TpOut::Settle { nonce: p, result }]
            }
        }
    }

    /// A pull's landing done: `error` the refusal word, if any (one not in `STAFF_TP_ERRORS` is dropped).
    pub fn landed(&mut self, ticket: &Value, error: Option<&str>) -> Value {
        self.landing = false;
        let mut frame = json!({ "k": "landed", "ticket": ticket });
        if let Some(e) = error.filter(|e| STAFF_TP_ERRORS.contains(e)) {
            frame["no"] = json!(e);
        }
        frame
    }
}

/// The next thing `followStaffPlayer` needs.
#[derive(Clone, Debug, PartialEq)]
pub enum FollowStep {
    /// Ask the hub (the client's `ask`) with this target.
    Ask(Map<String, Value>),
    /// Load this destination, then call `prepared`.
    Prepare(Value),
    /// Place staff at this destination (the exact spot), then the follow is done with the answer.
    Place { dest: Value, answer: Value },
    /// Done: the hub's last answer.
    Done(Value),
    /// Refused, in words.
    Fail(String),
}

#[derive(Clone, Debug, PartialEq)]
enum FollowWait {
    First,
    Capture,
    Fresh(Value),
    Prepared(Value),
    Over,
}

/// `followStaffPlayer(name, { ask, prepare, place, allowed })` as a step machine: load the target's place, then ask
/// for that player again, until two answers name one place. A note this build cannot place asks the target's game.
#[derive(Clone, Debug, PartialEq)]
pub struct FollowTp {
    id: Value,
    cap: bool,
    attempt: u32,
    wait: FollowWait,
}

fn dest_of(a: &Value) -> Option<Value> {
    match a.get("dest").filter(|d| !d.is_null()) {
        Some(d) => Some(d.clone()),
        None => note_place(a.get("note").unwrap_or(&Value::Null)),
    }
}

impl FollowTp {
    /// Starts a follow of `name`: the first ask.
    pub fn begin(name: &str) -> (Self, FollowStep) {
        let mut t = Map::new();
        t.insert("name".into(), json!(name));
        (Self { id: Value::Null, cap: false, attempt: 0, wait: FollowWait::First }, FollowStep::Ask(t))
    }

    fn id_ask(&self) -> Map<String, Value> {
        let mut t = Map::new();
        t.insert("id".into(), self.id.clone());
        if self.cap {
            t.insert("cap".into(), json!(1));
        }
        t
    }

    fn fail(&mut self, why: &str) -> FollowStep {
        self.wait = FollowWait::Over;
        FollowStep::Fail(why.into())
    }

    /// One pass of the loop with `answer` in hand; `allowed` is the player's readiness now.
    fn pass(&mut self, answer: Value, allowed: bool) -> FollowStep {
        if self.attempt >= 3 {
            return self.fail("The player kept changing locations. Try /tp again.");
        }
        if !allowed {
            return self.fail("Teleport cancelled: your player is no longer ready.");
        }
        match dest_of(&answer) {
            None => {
                self.cap = true;
                self.wait = FollowWait::Capture;
                FollowStep::Ask(self.id_ask())
            }
            Some(dest) => {
                self.wait = FollowWait::Prepared(dest.clone());
                FollowStep::Prepare(dest)
            }
        }
    }

    /// An answer to the last `Ask`.
    pub fn answer(&mut self, a: Value, allowed: bool) -> FollowStep {
        let id_of = |a: &Value| a.get("id").cloned().unwrap_or(Value::Null);
        match std::mem::replace(&mut self.wait, FollowWait::Over) {
            FollowWait::First => {
                self.id = id_of(&a);
                self.pass(a, allowed)
            }
            FollowWait::Capture => {
                if id_of(&a) != self.id {
                    return self.fail("The target player changed.");
                }
                self.attempt += 1;
                self.pass(a, allowed)
            }
            FollowWait::Fresh(dest) => {
                if !allowed {
                    return self.fail("Teleport cancelled: your player is no longer ready.");
                }
                if id_of(&a) != self.id {
                    return self.fail("The target player changed.");
                }
                if let Some(now) = dest_of(&a) {
                    if staff_destination_key(&dest) == staff_destination_key(&now) {
                        if now.get("pos").is_some_and(truthy) {
                            return FollowStep::Place { dest: now, answer: a };
                        }
                        return FollowStep::Done(a);
                    }
                }
                self.attempt += 1;
                self.pass(a, allowed)
            }
            _ => self.fail("The follow is not waiting for an answer."),
        }
    }

    /// The destination from the last `Prepare` is loaded: the fresh ask.
    pub fn prepared(&mut self) -> FollowStep {
        match std::mem::replace(&mut self.wait, FollowWait::Over) {
            FollowWait::Prepared(dest) => {
                self.wait = FollowWait::Fresh(dest);
                FollowStep::Ask(self.id_ask())
            }
            _ => self.fail("The follow is not loading a place."),
        }
    }
}
