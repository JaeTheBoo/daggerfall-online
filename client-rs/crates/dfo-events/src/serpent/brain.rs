//! What the page reads of the serpent's brain, ported from `src/net/serpent/serpentBrain.js`: its reaches and paces,
//! the attack table, the coil's crush and grip, the Maelstrom, the ships' references, the zones and phases, the
//! fold's leg pruning and a few reads of the fight. The fight's stepping, choosing and judging are the relay's.

use serde::Serialize;
use serde_json::Value;

use super::body::{Coil, Leg, BODY_LEN, LEGS_KEPT, MODE_BREACH, MODE_CRUISE, MODE_DEEP, MODE_REAR, SWIM_MIN_V};
use crate::js::{is_integer, JsMath};

pub const ARENA_R: f64 = 420.0;
pub const ENGAGE_R: f64 = 900.0;
pub const ADMIT_R: f64 = 1500.0;
pub const FAN_R: f64 = 3000.0;
pub const CRUISE_V: f64 = 11.0;
pub const DEEP_V: f64 = 14.0;
pub const RAM_WIND_V: f64 = 6.0;
pub const RAM_V: f64 = 34.0;
pub const SERPENT_DRAWN_MS: f64 = 12_000.0;

pub const HULLS: f64 = 5.0;
/// A hull's index, or -1.
pub fn clamp_hull(hl: f64) -> f64 {
    if is_integer(hl) && (0.0..HULLS).contains(&hl) {
        hl
    } else {
        -1.0
    }
}
/// A reference broadside a second, by hull.
pub const SHIP_REF: [f64; 5] = [0.0, 3.6, 10.0, 13.0, 12.0];
pub fn ref_of(hl: f64) -> f64 {
    let h = clamp_hull(hl);
    if h < 0.0 {
        0.0
    } else {
        SHIP_REF[h as usize]
    }
}
pub const SERPENT_TTK_S: f64 = 150.0;
pub const SERPENT_HAND_SHARE: f64 = SERPENT_TTK_S * SHIP_REF[2];
pub const SERPENT_BUCKET_RATE_X: f64 = 1.5;
pub const SERPENT_BUCKET_DEPTH_X: f64 = 20.0;
pub const SERPENT_HIT_CAP_X: f64 = 14.0;
pub const SERPENT_HIT_HZ_MAX: f64 = 6.0;
pub const SERPENT_HAND_REF: f64 = 1.5;
pub const SERPENT_HAND_REACH_M: f64 = 200.0;
pub const HEAD_X: f64 = 2.0;
pub const STUN_X: f64 = 1.5;
/// Where a blow struck.
pub const ZONES: [(&str, f64); 3] = [("body", 0.0), ("head", 1.0), ("coil", 2.0)];

pub const SERPENT_PHASE_AT: [f64; 2] = [0.66, 0.33];
pub const SERPENT_SHIELD_MS: f64 = 4000.0;
pub const SERPENT_PHASE_NAMES: [&str; 3] = ["The Hunt", "The Coil", "The Maelstrom"];
pub const SERPENT_POOL_TICK_MS: f64 = 1000.0;

/// The venom's pool a spit leaves.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct VenomPool {
    pub r: f64,
    pub ms: f64,
    pub pct: f64,
    pub base: f64,
}
/// An attack: its timing, its shape on the sea, what it does to a ship, the mode it swims in and when it is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attack {
    pub id: f64,
    pub key: &'static str,
    pub name: &'static str,
    pub windup: f64,
    pub active: f64,
    pub recover: f64,
    pub shape: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arc: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r0: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r1: Option<f64>,
    pub hull: f64,
    pub base: f64,
    pub sail: f64,
    pub crew: f64,
    pub shove: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<VenomPool>,
    pub mode: f64,
    pub phase: f64,
    pub range: f64,
    pub min_gap: f64,
    pub w: f64,
}
const A: Attack = Attack {
    id: 0.0,
    key: "",
    name: "",
    windup: 0.0,
    active: 0.0,
    recover: 0.0,
    shape: "none",
    r: None,
    arc: None,
    width: None,
    r0: None,
    r1: None,
    hull: 0.0,
    base: 0.0,
    sail: 0.0,
    crew: 0.0,
    shove: 0.0,
    pool: None,
    mode: MODE_DEEP,
    phase: 99.0,
    range: 9999.0,
    min_gap: 0.0,
    w: 0.0,
};
/// The attacks by their wire id.
pub const SERPENT_ATTACK_BY_ID: [Attack; 8] = [
    Attack {
        id: 0.0,
        key: "lash",
        name: "Tail Lash",
        windup: 2600.0,
        active: 400.0,
        recover: 900.0,
        shape: "sector",
        r: Some(85.0),
        arc: Some(120.0),
        hull: 0.06,
        base: 6.0,
        sail: 0.06,
        crew: 2.0,
        shove: 4.0,
        mode: MODE_CRUISE,
        phase: 1.0,
        range: 170.0,
        w: 3.0,
        ..A
    },
    Attack {
        id: 1.0,
        key: "ram",
        name: "Breaching Ram",
        windup: 3600.0,
        active: 4400.0,
        recover: 1800.0,
        shape: "lane",
        width: Some(18.0),
        hull: 0.14,
        base: 12.0,
        sail: 0.05,
        crew: 3.0,
        shove: 9.0,
        phase: 1.0,
        range: 170.0,
        min_gap: 60.0,
        w: 2.0,
        ..A
    },
    Attack {
        id: 2.0,
        key: "breach",
        name: "Rising Maw",
        windup: 3200.0,
        active: 400.0,
        recover: 3000.0,
        shape: "disc",
        r: Some(20.0),
        hull: 0.07,
        base: 8.0,
        sail: 0.1,
        crew: 2.0,
        shove: 6.0,
        phase: 1.0,
        range: 320.0,
        w: 2.0,
        ..A
    },
    Attack {
        id: 3.0,
        key: "spit",
        name: "Venom Spit",
        windup: 2600.0,
        active: 300.0,
        recover: 900.0,
        shape: "disc",
        r: Some(13.0),
        hull: 0.015,
        base: 2.0,
        crew: 1.0,
        pool: Some(VenomPool { r: 13.0, ms: 9000.0, pct: 0.02, base: 1.0 }),
        mode: MODE_BREACH,
        phase: 1.0,
        range: 260.0,
        min_gap: 30.0,
        w: 2.0,
        ..A
    },
    Attack {
        id: 4.0,
        key: "coil",
        name: "Constrict",
        windup: 4800.0,
        recover: 600.0,
        shape: "ring",
        r: Some(36.0),
        phase: 2.0,
        range: 320.0,
        w: 2.0,
        ..A
    },
    Attack {
        id: 5.0,
        key: "roar",
        name: "Abyssal Roar",
        windup: 2800.0,
        active: 300.0,
        recover: 1600.0,
        shape: "rings",
        r0: Some(22.0),
        r1: Some(120.0),
        hull: 0.05,
        base: 5.0,
        sail: 0.18,
        crew: 1.0,
        shove: 3.0,
        mode: MODE_REAR,
        phase: 3.0,
        range: 150.0,
        w: 2.0,
        ..A
    },
    Attack { id: 6.0, key: "cry", name: "Satakal's Call", windup: 2600.0, recover: 400.0, mode: MODE_REAR, ..A },
    Attack { id: 7.0, key: "mael", name: "The Maelstrom", windup: 5000.0, recover: 800.0, ..A },
];
/// An attack by its key (`SERPENT_ATTACK_TABLE[key]`).
pub fn attack(key: &str) -> Option<&'static Attack> {
    SERPENT_ATTACK_BY_ID.iter().find(|a| a.key == key)
}
/// An attack by its wire id, as the JS indexes its array: a whole number in range.
pub fn attack_by_id(a: f64) -> Option<&'static Attack> {
    if is_integer(a) && a >= 0.0 {
        SERPENT_ATTACK_BY_ID.get(a as usize)
    } else {
        None
    }
}
/// The ram's lane is as long as its run (m).
pub fn ram_len() -> f64 {
    RAM_V * (SERPENT_ATTACK_BY_ID[1].active / 1000.0)
}
/// How far from its head as it begins the ram reaches (m).
pub fn ram_reach() -> f64 {
    RAM_WIND_V * (SERPENT_ATTACK_BY_ID[1].windup / 1000.0) + ram_len()
}
pub const SPIT_FLIGHT_MS: f64 = 900.0;
pub const BREACH_LEAD_MS: f64 = 1200.0;

pub const COIL_MS: f64 = 24_000.0;
pub const COIL_ESC_MS: f64 = 3000.0;
pub const SERPENT_STUN_MS: f64 = 9000.0;
/// A blow on a ship: a share of her hull and a base more, a share of her canvas, crew lost; and how far it throws.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Blow {
    pub hull: f64,
    pub base: f64,
    pub sail: f64,
    pub crew: f64,
    pub shove: f64,
}
pub const CRUSH: Blow = Blow { hull: 0.25, base: 15.0, sail: 0.2, crew: 4.0, shove: 12.0 };
/// The coil's grip each second.
pub const GRIP: Blow = Blow { hull: 0.008, base: 1.0, sail: 0.0, crew: 0.15, shove: 0.0 };

pub const MAEL_R: f64 = 230.0;
pub const MAEL_EYE_R: f64 = 40.0;
pub const MAEL_PULL: [f64; 2] = [1.0, 3.8];
pub const MAEL_SWIRL: f64 = 4.0;
/// What the eye grinds off a hull each second: a share and a base more.
pub const MAEL_GRIND: [f64; 2] = [0.012, 1.0];

/// Does the coil hold a ship now: drawn, and not let go.
pub fn coil_holds(coil: Option<&Coil>, now: f64) -> bool {
    coil.is_some_and(|c| !c.off.is_some_and(|o| o > 0.0) && now >= c.at)
}
/// The ships fighting it: fighters (`f.players`) with a share in its health, not retired.
pub fn serpent_ships_fighting(f: &Value) -> f64 {
    let players = f.get("players").and_then(Value::as_object);
    let truthy = crate::ketch::link::truthy;
    players.map_or(0, |p| {
        p.values()
            .filter(|p| p.get("share").and_then(Value::as_f64).is_some_and(|s| s > 0.0) && !truthy(p.get("retired")))
            .count()
    }) as f64
}
/// Is she on a ship of her own: the hull her latest word says (`on`), else her claim (`hl`), at least 0.
pub fn serpent_on_ship(p: &Value) -> bool {
    let v = match p.get("on") {
        None | Some(Value::Null) => p.get("hl"),
        on => on,
    };
    match v {
        None => false,
        Some(Value::Null) => true, // null reads as 0
        Some(Value::Bool(_)) => true,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|n| n >= 0.0),
        Some(Value::String(s)) => {
            let t = s.trim();
            t.is_empty() || t.parse::<f64>().is_ok_and(|n| n >= 0.0)
        }
        Some(_) => false,
    }
}
/// An angle into [-PI, PI).
pub fn serpent_wrap_yaw(a: f64) -> f64 {
    use std::f64::consts::PI;
    let mut x = (a + PI) % (2.0 * PI);
    if x < 0.0 {
        x += 2.0 * PI;
    }
    x - PI
}

/// How many legs to drop from the front: those the whole body has swum past (a jump ends what it reaches back to),
/// then any past twice `LEGS_KEPT`.
pub fn prune_legs(legs: &[Leg], t: f64) -> usize {
    let mut start = 0;
    while legs.len() - start > 1 {
        let second = &legs[start + 1];
        if second.at > t {
            break;
        }
        if !second.j && track_since(&legs[start..], t, second.at) < BODY_LEN {
            break;
        }
        start += 1;
    }
    start + (legs.len() - start).saturating_sub(LEGS_KEPT * 2)
}
/// The track's length (m) from the head at `t` back to `since`.
fn track_since(legs: &[Leg], t: f64, since: f64) -> f64 {
    let (mut len, mut end) = (0.0, t);
    for l in legs.iter().rev() {
        if !(end > since) {
            break;
        }
        if l.at > end {
            continue;
        }
        let from = l.at.js_max(since);
        len += (SWIM_MIN_V.js_max(l.v) * (end - from)) / 1000.0;
        end = l.at;
    }
    len
}
