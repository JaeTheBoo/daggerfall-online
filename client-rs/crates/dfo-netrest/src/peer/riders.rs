//! `src/net/peer/peerRiders.js`, the pure law of a peer drawn as an Eye of the Beholder sprite: the table a riding or
//! beast pose shows, a sprite's look, and a walker's hands. The sprite art store, the riders' and walkers' layers and
//! the decode door draw pictures and are not ported.

use serde_json::{json, Value};

use super::climb::peer_moving;
use super::gather::{gather_act_of, peer_gather_tool};
use super::util::{get, truthy};

/// src/net/peer/peerRiders.js `CLAW_TABLE`: the claw a beast's swing plays.
pub const CLAW_TABLE: &str = "AttackMeleeLycan";
/// src/net/peer/peerRiders.js `RIDER_RETRY_MS`: a sprite whose fetch failed is asked again after this long.
pub const RIDER_RETRY_MS: f64 = 30000.0;
/// src/net/peer/peerRiders.js `RIDER_LOOKS_KEPT`: riders' dyed horse looks kept at once.
pub const RIDER_LOOKS_KEPT: usize = 12;
/// src/net/peer/peerRiders.js `RIDER_LOOK_IDLE_MS`: how long a look undrawn stands before it may go.
pub const RIDER_LOOK_IDLE_MS: f64 = 2000.0;
/// src/net/peer/peerRiders.js `RIDER_PIXELS_KEPT`: sprites' decoded pictures kept.
pub const RIDER_PIXELS_KEPT: usize = 64;
/// src/net/peer/peerRiders.js `PEER_SWING_SPEED`: the Speed a peer's on-foot swing is timed at.
pub const PEER_SWING_SPEED: f64 = 50.0;
/// src/net/peer/peerRiders.js `WALK_GATHER_STROKES`: the melee clip's stroke a gathering act's blow plays.
pub const WALK_GATHER_STROKE_BLOW: i32 = 1;
/// The stroke the net's throw plays.
pub const WALK_GATHER_STROKE_THROW: i32 = 0;
/// src/net/peer/peerRiders.js `WARM_QUEUE_MAX`: the most walker frames waiting to be composed.
pub const WARM_QUEUE_MAX: usize = 960;

/// src/net/peer/peerRiders.js `rideTable`: standing, walking or galloping, by the pose's `mv` (strictly 1 or 2).
pub fn ride_table(mv: Option<&Value>) -> &'static str {
    let m = mv.and_then(Value::as_f64);
    if m == Some(2.0) {
        "GallopHorse"
    } else if m == Some(1.0) {
        "MoveHorse"
    } else {
        "IdleHorse"
    }
}

/// src/net/peer/peerRiders.js `beastTable`: the loop a beast-form pose shows (src/player/eyeOfTheBeholder/eotbBillboard.js chooseTable, transformed).
pub fn beast_table(pose: Option<&Value>) -> &'static str {
    if peer_moving(pose) {
        "MoveLycan"
    } else if truthy(get(pose, "wd")) {
        "IdleMeleeLycan"
    } else {
        "IdleLycan"
    }
}

/// src/net/peer/peerRiders.js `spriteLookOf`: a sprite's look - a rider's horse, or a worn-armour walker's `LA:` key less its
/// record and frame - None for the shared class sprites.
pub fn sprite_look_of(s: Option<&Value>) -> Option<Value> {
    if let Some(h) = get(s, "horse").filter(|h| truthy(Some(h))) {
        return Some(h.clone());
    }
    let key = get(s, "key")?.as_str()?;
    if !key.starts_with("LA:") {
        return None;
    }
    let p: Vec<&str> = key.split(':').collect();
    if p.len() < 5 {
        return None;
    }
    Some(json!(format!("{}:{}:{}:{}", p[0], p[1], p[2], strip_cast(p[4]))))
}

/// `/!\d\d?$/` taken off: a cast's picture is the same look.
fn strip_cast(s: &str) -> &str {
    let b = s.as_bytes();
    for n in [2usize, 1] {
        if b.len() > n && b[b.len() - n - 1] == b'!' && b[b.len() - n..].iter().all(u8::is_ascii_digit) {
            return &s[..s.len() - n - 1];
        }
    }
    s
}

/// A walker's hands as its standing table reads them (src/net/peer/peerRiders.js `walkerHands`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkerHands {
    /// No weapon drawn.
    pub sheathed: bool,
    /// A spell readied.
    pub spellcasting: bool,
    /// A bow drawn.
    pub using_bow: bool,
}

/// src/net/peer/peerRiders.js `walkerHands`: at a gathering act the act's (ready only while it holds a tool), else the pose's own.
pub fn walker_hands(pose: Option<&Value>) -> WalkerHands {
    if gather_act_of(pose).is_some() {
        return WalkerHands { sheathed: peer_gather_tool(pose).is_none(), spellcasting: false, using_bow: false };
    }
    WalkerHands {
        sheathed: !truthy(get(pose, "wd")),
        spellcasting: truthy(get(pose, "sr")),
        using_bow: get(pose, "wd").and_then(Value::as_f64) == Some(2.0),
    }
}
