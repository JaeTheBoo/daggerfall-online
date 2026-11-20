//! The Ketch's client on this screen (src/scenes/ketch/ketchClient.js), its display and input side: the words it
//! says, the presses it offers aboard (a cradle's, a socket's, a resonator's, a loose cell's, the line's, the lifts'
//! and the chest's activation boxes), whether a press is near enough to send, and which ship a ride up asks for.
//! The link, the claims, the Ketchmaster's shares, the carry and every grant are rules (dfo-events ketch and the
//! client wiring in dfo-app).

use dfo_events::ketch::deck::{deck_to_dungeon, KT_BRIDGE_CRADLES, KT_CRADLES, KT_REACH, KT_RESONATORS, KT_SOCKETS};
use dfo_motor::jsmath::hypot2;
use serde_json::Value;

/// The cast-back's share of health off the nets, the fall's waking share, the line's ride (m/s).
pub const KT_CAST_BACK_LOSS: f64 = 0.15;
pub const KT_FALL_WAKE: f64 = 0.25;
pub const KT_LINE_SPEED: f64 = 11.0;
/// How long after the step aboard a refusal is still the door's (ms).
pub const KT_DOOR_MS: f64 = 20_000.0;
/// The device key the ship I was taken into is kept under.
pub const KT_SHIP_KEY: &str = "ketch.myShip";

/// KT_CLIENT_TEXT (ketch.client.*), in English.
pub mod text {
    pub const SIGN_IN: &str = "Sign in to ride the anchor-lift.";
    pub const OLDER: &str = "Your game is out of date. Reload or update to board the Ketch.";
    pub const LET_GO: &str = "You drop the aether cell.";
    pub const HANDS_FULL: &str = "Your hands are full.";
    pub const CHEST: &str = "The Ketchmaster's chest";
    pub const CHEST_SUB: &str = "Open your share";
    pub const CHEST_EMPTY: &str = "The Ketchmaster's chest holds nothing of yours yet.";
    pub const CELL: &str = "An aether cell";
    pub const CELL_TAKE: &str = "Take it up";
    pub const CELL_LOOSE: &str = "A dropped aether cell";
    pub const SOCKET: &str = "An engine socket";
    pub const SOCKET_SET: &str = "Set your cell";
    pub const RESONATOR: &str = "A false resonator";
    pub const LINE: &str = "The bosun's line";
    pub const LINE_SUB: &str = "Ride it to the bridge";
    pub const DOWN: &str = "The anchor-lift";
    pub const STERN: &str = "The stern lift";
    pub const DOWN_SUB: &str = "Ride it down";
    pub const AWAY: &str = "The Ketch has gone. You are back in the fields outside Daggerfall.";
    /// awayAt: the same of a station's city (the Bay's is AWAY).
    pub fn away_at(city: Option<&str>) -> String {
        match city {
            Some(c) => format!("The Ketch has gone. You are back in the fields outside {c}."),
            None => AWAY.into(),
        }
    }
}

/// The ship kept for this voyage: its voyage, me, its owner, the party I was in then.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub n: f64,
    pub a: String,
    pub o: String,
    pub p: Option<String>,
}
/// ketchShipKept: the ship a `st` word from the ship under me (`at`: voyage, owner) says I am of, in `party`.
pub fn ketch_ship_kept(w: &Value, mine: Option<&str>, at: Option<(f64, &str)>, party: Option<&str>) -> Option<Kept> {
    let (mine, (n, owner)) = (mine?, at?);
    let in_crew = w
        .get("cr")
        .and_then(Value::as_array)
        .is_some_and(|cr| cr.iter().any(|c| c.get(0).and_then(Value::as_str) == Some(mine)));
    (w.get("k").and_then(Value::as_str) == Some("st") && w.get("n").and_then(Value::as_f64) == Some(n) && in_crew)
        .then(|| Kept { n, a: mine.into(), o: owner.into(), p: party.map(Into::into) })
}
/// The ship a ride up asks for: a kept owner's, or a captain's (my party leader's, else mine).
#[derive(Clone, Debug, PartialEq)]
pub enum ShipAsk {
    Owner(String),
    Captain(String),
}
/// ketchShipChoice.
pub fn ketch_ship_choice(
    n: f64,
    mine: &str,
    leader: Option<&str>,
    kept: Option<&Kept>,
    party: Option<&str>,
) -> ShipAsk {
    match kept {
        Some(k) if k.n == n && k.a == mine && !k.o.is_empty() && k.p.as_deref() == party => ShipAsk::Owner(k.o.clone()),
        _ => ShipAsk::Captain(leader.unwrap_or(mine).into()),
    }
}

/// A press's reach: the room's own less a step for the pose it last heard.
pub const KT_PRESS_REACH: f64 = KT_REACH + 0.4;
/// ketchPressSpot: a press's spot on the deck ([x, z]) by its key, a lying cell's read from `cl.lo`.
pub fn ketch_press_spot(key: &str, cl: Option<&Value>) -> Option<[f64; 2]> {
    let n: f64 = key.split(':').nth(2).and_then(|s| s.parse().ok()).unwrap_or(f64::NAN);
    let idx = (n >= 0.0 && n.fract() == 0.0).then_some(n as usize);
    let get = |a: &[[f64; 2]]| idx.and_then(|i| a.get(i).copied());
    if key.starts_with("kt:cr:") {
        return get(&KT_CRADLES);
    }
    if key.starts_with("kt:bc:") {
        return get(&KT_BRIDGE_CRADLES);
    }
    if key.starts_with("kt:sk:") {
        return get(&*KT_SOCKETS);
    }
    if key.starts_with("kt:rs:") {
        return get(&*KT_RESONATORS);
    }
    if key.starts_with("kt:lo:") {
        let lo = cl?.get("lo")?.as_array()?;
        let l = lo.iter().find(|q| q.get(0).and_then(Value::as_f64) == Some(n))?;
        let f = |i: usize| l.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        return Some([f(1), f(3)]);
    }
    None
}
/// ketchPressFar: is a press from `feet` (the deck's frame) further than the room takes it?
pub fn ketch_press_far(key: &str, cl: Option<&Value>, feet: Option<[f64; 3]>) -> bool {
    match (ketch_press_spot(key, cl), feet) {
        (Some(s), Some(f)) => hypot2(f[0] - s[0], f[2] - s[1]) > KT_PRESS_REACH,
        _ => false,
    }
}
/// ketchShipUnheard: no word of her `since_ms` past the door's time after the step aboard.
pub fn ketch_ship_unheard(n: Option<f64>, since_ms: f64) -> bool {
    !n.is_some_and(|n| n >= 0.0) && since_ms > KT_DOOR_MS
}

/// An activation target: its key, its box (the dungeon's frame), how far it is seen and pressed.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub key: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub distance: f64,
    pub reach: f64,
}
/// The activation box about a deck point: `h` tall, `half` either side (the loot piles' shape).
pub fn ketch_target(key: &str, x: f64, y: f64, z: f64, h: f64, half: f64, reach: f64) -> Target {
    let p = deck_to_dungeon(x, y, z);
    Target {
        key: key.into(),
        min: [p[0] - half, p[1], p[2] - half],
        max: [p[0] + half, p[1] + h, p[2] + half],
        distance: reach + 2.0,
        reach,
    }
}
/// The target's defaults: 1.2 tall, 0.55 either side, the press's reach.
pub fn ketch_target_at(key: &str, x: f64, y: f64, z: f64) -> Target {
    ketch_target(key, x, y, z, 1.2, 0.55, KT_PRESS_REACH)
}
