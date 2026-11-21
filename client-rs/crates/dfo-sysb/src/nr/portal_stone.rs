//! The Portal Stone (src/systems/portalStone.js): the counter's sale in Welkynd Shards, the holds that keep a portal
//! shut, where a portal opens, the step in, and the portal as its opener says it on the wire.
//!
//! The sale's mint (src/systems/gate/gateSpoils.js `portalStones`, the fresh stack it adds) is not ported: the counting rules are, and
//! the caller passes the stack the stones land on (`onto`, dfo-items `ItemRules::find_existing_stack`).

use crate::js::{is_integer, jsmath, number_to_string, round};
use dfo_events::gate::spoils::{PORTAL_STONE_NAME, PORTAL_STONE_SHARDS, PORTAL_STONE_TEMPLATE, WELKYND_SHARD_TEMPLATE};
use dfo_items::loot::LOOT_STACK_MAX;
use dfo_items::Item;
use dfo_travel::camp::{POSE_BOUND, POSE_Y_BOUND};
use dfo_travel::world::world_pixel_ok;
use serde_json::{json, Map, Value};

use super::portal_book::{native_on_pixel, native_point_ok};

/// How long a portal stands (ms).
pub const PORTAL_OPEN_MS: f64 = 30000.0;
/// How far in front of its opener a portal opens (metres).
pub const PORTAL_AHEAD: f64 = 2.0;
/// A wall nearer than that brings it in, this far short of the wall.
pub const PORTAL_WALL_GAP: f64 = 0.6;
/// Never nearer than this.
pub const PORTAL_MIN_AHEAD: f64 = 1.2;
/// The ground is looked for this far down from a metre over the feet.
pub const PORTAL_GROUND_PROBE: f64 = 3.0;
/// Inside a portal: this near its centre across the ground, and this near its foot in height.
pub const PORTAL_REACH: f64 = 0.9;
pub const PORTAL_REACH_Y: f64 = 2.0;
/// Online: the opener says its portal this near it; a peer believes one this near its opener; regrounds within this.
pub const PORTAL_SAY_REACH: f64 = 32.0;
pub const PORTAL_PEER_REACH: f64 = 40.0;
pub const PORTAL_REGROUND: f64 = 4.0;
/// The step is forgotten across a gap of frames this far apart (ms) or feet that jumped this far (m).
pub const PORTAL_STEP_GAP_MS: f64 = 250.0;
pub const PORTAL_STEP_JUMP: f64 = 1.5;

/// `n` with thousands separators, as `{x, number}` formats a whole number in English.
fn grouped(n: f64) -> String {
    let s = number_to_string(n);
    if !is_integer(n) || n.abs() < 1000.0 {
        return s;
    }
    let (sign, digits) = s.strip_prefix('-').map_or(("", s.as_str()), |d| ("-", d));
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

/// The counter's and the portal's words (`PORTAL_TEXT`).
pub mod text {
    use super::*;
    pub const NOT_HERE: &str = "A portal can only be opened under the open sky.";
    pub const NO_STREET: &str = "A portal cannot be opened on this street.";
    pub const WATER: &str = "You cannot open a portal in the water.";
    pub const ABOARD: &str = "You cannot open a portal aboard a boat.";
    pub const STANDING: &str = "Your portal is still open.";
    pub const NO_MAP: &str = "You cannot see the map to choose a destination.";
    pub const ROOM: &str = "There is no room here for a portal.";
    pub const GROUND: &str = "There is no ground here for a portal to stand on.";
    pub const EVENT: &str = "A portal cannot open this close to an event's gate.";
    /// `row`.
    pub fn row() -> String {
        format!("Portal Stone ({} shards)", number_to_string(PORTAL_STONE_SHARDS))
    }
    /// `ask(n, held)`.
    pub fn ask(n: f64, held: f64) -> String {
        let price = n * PORTAL_STONE_SHARDS;
        let a =
            if n == 1.0 { "Buy a Portal Stone".into() } else { format!("Buy {} Portal Stones", number_to_string(n)) };
        let b =
            if price == 1.0 { "1 Welkynd Shard".into() } else { format!("{} Welkynd Shards", number_to_string(price)) };
        format!("{a} for {b}? You carry {}.", number_to_string(held))
    }
    /// `bought(n)`.
    pub fn bought(n: f64) -> String {
        if n == 1.0 {
            "You buy a Portal Stone.".into()
        } else {
            format!("You buy {} Portal Stones.", number_to_string(n))
        }
    }
    /// `full(max)`.
    pub fn full(max: f64) -> String {
        format!("Your stack of Portal Stones holds no more than {}.", grouped(max))
    }
    /// `shardsText(n)` (src/systems/reforge.js): "1 Welkynd Shard", "3 Welkynd Shards".
    pub fn shards_text(n: f64) -> String {
        format!("{} Welkynd Shard{}", number_to_string(n), if n == 1.0 { "" } else { "s" })
    }
    /// `shards(held, kept)`.
    pub fn shards(held: f64, kept: f64) -> String {
        let more = if kept > 0.0 {
            format!(" you may spend ({} more are locked or worn)", number_to_string(kept))
        } else {
            String::new()
        };
        format!(
            "A {PORTAL_STONE_NAME} costs {}. You carry {}{more}.",
            shards_text(PORTAL_STONE_SHARDS),
            number_to_string(held)
        )
    }
    pub fn gone() -> String {
        format!("The {PORTAL_STONE_NAME} is no longer where you kept it.")
    }
    pub fn opened(name: &str) -> String {
        format!("A portal to {name} tears open. Step through before it closes.")
    }
    pub fn gift(n: f64) -> String {
        format!(
            "You have been given {} {PORTAL_STONE_NAME}s. Use one to open a portal to anywhere on the map.",
            number_to_string(n)
        )
    }
}

/// What may hold a portal shut (`portalHold`'s flags).
#[derive(Clone, Copy, Debug, Default)]
pub struct Holds {
    pub dead: bool,
    pub busy: bool,
    pub duel: bool,
    pub siege: bool,
    pub enemies: bool,
    pub journey: bool,
}

/// `portalHold(h)`: the first hold that stands, or None.
pub fn portal_hold(h: Holds) -> Option<&'static str> {
    if h.dead || h.busy {
        Some("busy")
    } else if h.duel {
        Some("duel")
    } else if h.siege {
        Some("siege")
    } else if h.enemies {
        Some("enemies")
    } else if h.journey {
        Some("journey")
    } else {
        None
    }
}

/// `PORTAL_HOLD_TEXT[hold]`.
pub fn portal_hold_text(hold: &str) -> Option<&'static str> {
    Some(match hold {
        "busy" => "You cannot use a portal right now.",
        "duel" => "You cannot leave a duel through a portal.",
        "siege" => "The wards of this battle hold every portal shut.",
        "enemies" => "You cannot use a portal with enemies nearby.",
        "journey" => "You cannot use a portal while you travel.",
        _ => return None,
    })
}

/// `portalStoneLines()`: the stone's card lines.
pub fn portal_stone_lines() -> [String; 2] {
    [
        "Opens a portal to any place on the map.".into(),
        format!(
            "It stays open for {} seconds, and anyone can step through.",
            number_to_string(round(PORTAL_OPEN_MS / 1000.0))
        ),
    ]
}

/// `it.stackCount ?? 1`.
fn count(it: &Item) -> f64 {
    match it.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    }
}

fn is_shard(it: &Item) -> bool {
    it.template_index() == Some(WELKYND_SHARD_TEMPLATE)
}

/// A shard the purse may spend: unlocked and not worn.
fn spendable(it: &Item) -> bool {
    is_shard(it) && !it.is_true("locked") && !it.has("equipSlot")
}

/// `shardsHeld(items)` (src/systems/reforge.js): the shards a pack may spend.
pub fn shards_held(items: &[Item]) -> f64 {
    items.iter().filter(|it| spendable(it)).map(count).fold(0.0, |a, b| a + b)
}

/// `shardsKept(items)`: the shards a pack may not spend (locked or worn).
pub fn shards_kept(items: &[Item]) -> f64 {
    items.iter().filter(|it| is_shard(it)).map(count).fold(0.0, |a, b| a + b) - shards_held(items)
}

/// `spendShards(items, n)` (src/systems/reforge.js): `n` shards off the spendable stacks, from the pack's end, emptied stacks
/// out; nothing taken when it could not.
pub fn spend_shards(items: &mut Vec<Item>, n: f64) -> bool {
    if !(n > 0.0) {
        return true;
    }
    if shards_held(items) < n {
        return false;
    }
    let mut owed = n;
    let mut i = items.len();
    while i > 0 && owed > 0.0 {
        i -= 1;
        if !spendable(&items[i]) {
            continue;
        }
        let have = count(&items[i]);
        if have <= owed {
            items.remove(i);
            owed -= have;
        } else {
            items[i].set_num("stackCount", have - owed);
            owed = 0.0;
        }
    }
    true
}

/// `portalStoneRoom(items)`: how many stones the stack a sale lands on may still take. `onto` is that stack's count
/// (None: a fresh stack).
pub fn portal_stone_room(onto: Option<f64>) -> f64 {
    LOOT_STACK_MAX - onto.unwrap_or(0.0)
}

/// `portalStoneMax(items)`: the most stones one sale may buy.
pub fn portal_stone_max(held: f64, onto: Option<f64>) -> f64 {
    crate::js::max(0.0, crate::js::min((held / PORTAL_STONE_SHARDS).floor(), portal_stone_room(onto)))
}

/// `portalStoneRefusal(items, n)`: why `n` stones may not be bought (`count`, `shards`, `stack`), or None.
pub fn portal_stone_refusal(held: f64, onto: Option<f64>, n: f64) -> Option<&'static str> {
    if !is_integer(n) || n < 1.0 {
        Some("count")
    } else if held < n * PORTAL_STONE_SHARDS {
        Some("shards")
    } else if n > portal_stone_room(onto) {
        Some("stack")
    } else {
        None
    }
}

/// `portalStoneRefusalText(items, reason)`.
pub fn portal_stone_refusal_text(items: &[Item], reason: &str) -> String {
    if reason == "stack" {
        text::full(LOOT_STACK_MAX)
    } else {
        text::shards(shards_held(items), shards_kept(items))
    }
}

/// `spendPortalStone(item, list)`: one stone off the stack at `at`, or the record off the list.
pub fn spend_portal_stone(list: &mut Vec<Item>, at: usize) -> bool {
    let Some(item) = list.get_mut(at) else { return false };
    if item.template_index() != Some(PORTAL_STONE_TEMPLATE) {
        return false;
    }
    let n = count(item);
    if n > 1.0 {
        item.set_num("stackCount", n - 1.0);
    } else {
        list.remove(at);
    }
    true
}

/// A probe: from an origin, along a direction, this far at most; the distance to what it hit, or None.
pub type Probe<'a> = &'a dyn Fn([f64; 3], [f64; 3], f64) -> Option<f64>;

/// `portalPlace(feet, yaw, { ground, wall })`: where a portal opens, or why not (`room`, `ground`).
pub fn portal_place(
    feet: [f64; 3],
    yaw: f64,
    ground: Option<Probe>,
    wall: Option<Probe>,
) -> Result<[f64; 3], &'static str> {
    let dir = [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)];
    let top = feet[1] + 1.0;
    let mut ahead = PORTAL_AHEAD;
    if let Some(hit) = wall.and_then(|w| w([feet[0], top, feet[2]], dir, PORTAL_AHEAD + PORTAL_WALL_GAP)) {
        if hit.is_finite() {
            ahead = crate::js::min(ahead, hit - PORTAL_WALL_GAP);
        }
    }
    if ahead < PORTAL_MIN_AHEAD {
        return Err("room");
    }
    let x = feet[0] + dir[0] * ahead;
    let z = feet[2] + dir[2] * ahead;
    match ground.and_then(|g| g([x, top, z], [0.0, -1.0, 0.0], PORTAL_GROUND_PROBE)) {
        Some(d) if d.is_finite() && d <= PORTAL_GROUND_PROBE => Ok([x, top - d, z]),
        _ => Err("ground"),
    }
}

/// `portalStonePlace(feet, yaw, probes)`: the place, refused `event` where `event_ground(at)` stands.
pub fn portal_stone_place(
    feet: [f64; 3],
    yaw: f64,
    ground: Option<Probe>,
    wall: Option<Probe>,
    event_ground: &dyn Fn([f64; 3]) -> bool,
) -> Result<[f64; 3], &'static str> {
    match portal_place(feet, yaw, ground, wall) {
        Ok(at) if event_ground(at) => Err("event"),
        p => p,
    }
}

/// `insidePortal(feet, at)`.
pub fn inside_portal(feet: [f64; 3], at: [f64; 3]) -> bool {
    jsmath::hypot2(feet[0] - at[0], feet[2] - at[2]) <= PORTAL_REACH && (feet[1] - at[1]).abs() <= PORTAL_REACH_Y
}

/// `portalStepIn(was, feet, at)`: `(inside, entered)`; `was` None is never asked or forgotten.
pub fn portal_step_in(was: Option<bool>, feet: [f64; 3], at: [f64; 3]) -> (bool, bool) {
    let inside = inside_portal(feet, at);
    (inside, inside && was == Some(false))
}

fn q2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// A standing portal, as its opener holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub id: String,
    /// `native`: where it stands, in the world frame.
    pub native: [f64; 3],
    /// The destination's map pixel.
    pub pixel: [f64; 2],
    /// A kept house's door the step lands at, if any.
    pub at: Option<[f64; 3]>,
    /// When it seals (ms).
    pub until: f64,
}

/// `portalWire(gate, nowMs)`: the portal as its opener says it.
pub fn portal_wire(g: &Gate, now_ms: f64) -> Value {
    let mut m = Map::new();
    m.insert("i".into(), g.id.clone().into());
    m.insert("p".into(), json!([q2(g.native[0]), q2(g.native[1]), q2(g.native[2])]));
    m.insert("d".into(), json!([g.pixel[0], g.pixel[1]]));
    m.insert("r".into(), crate::js::max(0.0, round(g.until - now_ms)).into());
    if let Some(a) = g.at {
        m.insert("a".into(), json!([q2(a[0]), q2(a[1]), q2(a[2])]));
    }
    Value::Object(m)
}

fn id_ok(s: &str) -> bool {
    (1..=24).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `validPortalRecord(r)`: the record projected, or None when a field is outside its law.
pub fn valid_portal_record(r: &Value) -> Option<Value> {
    let o = r.as_object()?;
    let i = o.get("i").and_then(Value::as_str).filter(|s| id_ok(s))?;
    let p = o.get("p").and_then(|p| {
        let a = p.as_array().filter(|a| a.len() == 3)?;
        let v: Option<Vec<f64>> = a.iter().map(|x| x.as_f64().filter(|x| x.is_finite())).collect();
        v
    })?;
    if p[0].abs() > POSE_BOUND || p[2].abs() > POSE_BOUND || p[1].abs() > POSE_Y_BOUND {
        return None;
    }
    let d = o.get("d").and_then(Value::as_array).filter(|d| d.len() == 2)?;
    let d: Vec<f64> = d.iter().map(|x| x.as_f64().filter(|&x| is_integer(x))).collect::<Option<_>>()?;
    if !world_pixel_ok(d[0]) || !world_pixel_ok(d[1]) {
        return None;
    }
    let rr = o.get("r").and_then(Value::as_f64).filter(|r| r.is_finite() && *r > 0.0 && *r <= PORTAL_OPEN_MS)?;
    let a = match o.get("a") {
        None => None,
        Some(a) => Some(native_point_ok(a).filter(|a| native_on_pixel(*a, [d[0], d[1]]))?),
    };
    let mut m = Map::new();
    m.insert("i".into(), i.into());
    m.insert("p".into(), json!([p[0], p[1], p[2]]));
    m.insert("d".into(), json!([d[0], d[1]]));
    m.insert("r".into(), rr.into());
    if let Some(a) = a {
        m.insert("a".into(), json!([a[0], a[1], a[2]]));
    }
    Some(Value::Object(m))
}
