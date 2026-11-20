//! A death in the zone, the client's side: the words the fall sends, the remains' chunks on the wire, where a risen
//! body stands and which towns it may rise in. Ported from `src/systems/wild/wildDeath.js`.

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js::{json_len, to_number};
use super::mask::{wild_inside, wild_near, wild_ring_at, WildMask};

/// `src/net/wire.js` `WILD_ITEMS_MAX`: the most items a wild frame carries.
// shortcut: private copy of src/net/wire.js:WILD_ITEMS_MAX (owned by module pvp), dedupe at merge.
pub const WILD_ITEMS_MAX: usize = 16;
/// `wildDropLaw.js` `WILD_FALL_PACKS`.
pub const WILD_FALL_PACKS: u32 = 1;
/// `wildDropLaw.js` `WILD_FALL_LETTERS`.
pub const WILD_FALL_LETTERS: u32 = 1;

/// The words a fall sends (`wildFallWords`): this game applies the packs' and the letters' takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallWords {
    pub packs: u32,
    pub letters: u32,
}

/// `wildFallWords`.
pub fn wild_fall_words() -> FallWords {
    FallWords { packs: WILD_FALL_PACKS, letters: WILD_FALL_LETTERS }
}

/// `wildTookAny(out, gold)`: did the service's answer take anything - a piece, or any gold (the purse, the cart, a
/// companion's pack, a letter's share). `out_len` is the pieces taken.
pub fn wild_took_any(out_len: usize, gold: Option<&Value>) -> bool {
    let pos = |v: Option<&Value>| to_number(v) > 0.0;
    let any = |v: Option<&Value>| v.and_then(Value::as_object).is_some_and(|o| o.values().any(|n| pos(Some(n))));
    out_len > 0
        || gold
            .is_some_and(|g| pos(g.get("purse")) || pos(g.get("cart")) || any(g.get("packs")) || any(g.get("letters")))
}

/// `wildChunks(list, size, bytes)`: the list cut into frames of at most `size` items and `bytes` JSON characters
/// (a frame's brackets counted). Answers the cut lists' indices.
pub fn wild_chunks(list: &[Value], size: usize, bytes: f64) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut n = 2.0;
    for (i, it) in list.iter().enumerate() {
        let w = (json_len(it) + 1) as f64;
        if !cur.is_empty() && (cur.len() >= size || n + w > bytes) {
            out.push(std::mem::take(&mut cur));
            n = 2.0;
        }
        cur.push(i);
        n += w;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `wildSpawnSpot`'s options.
pub struct SpawnSpotOpts<'a> {
    /// Other bodies' places (`[x, y, z]`), `None` for an empty slot.
    pub bodies: &'a [Option<[f64; 3]>],
    /// May a body stand at `p` facing `face`.
    pub clear: &'a dyn Fn([f64; 3], f64) -> bool,
    pub yaw: f64,
    pub room: f64,
    pub step: f64,
    pub reach: f64,
}

/// A place and a facing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpawnSpot {
    pub pos: [f64; 3],
    pub yaw: f64,
}

/// `wildSpawnSpot(centre, opts)`: a risen body's place near `centre` - rings outward, eight places a ring, clear of
/// other bodies by `room`, the first facing `clear` allows; the centre itself when none is.
pub fn wild_spawn_spot(centre: [f64; 3], o: &SpawnSpotOpts) -> SpawnSpot {
    let free = |p: [f64; 3]| o.bodies.iter().all(|b| b.is_none_or(|b| m::hypot2(b[0] - p[0], b[2] - p[2]) >= o.room));
    let mut r = 0.0;
    while r <= o.reach {
        let n = if r == 0.0 { 1.0 } else { 8.0 };
        let mut k = 0.0;
        while k < n {
            let a = o.yaw + (k * std::f64::consts::PI * 2.0) / n;
            let p = [centre[0] + m::sin(a) * r, centre[1], centre[2] + m::cos(a) * r];
            if free(p) {
                for t in 0..4 {
                    let face = o.yaw + (f64::from(t) * std::f64::consts::PI) / 2.0;
                    if (o.clear)(p, face) {
                        return SpawnSpot { pos: p, yaw: face };
                    }
                }
            }
            k += 1.0;
        }
        r += o.step;
    }
    SpawnSpot { pos: centre, yaw: o.yaw }
}

/// A place a body may rise at (`wildRisePicks`' `hit`): its kind and world map pixel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RiseHit {
    pub kind: String,
    pub x: f64,
    pub y: f64,
}

/// One of `wildRisePicks`' tests, tried in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RisePick {
    /// A city.
    City,
    /// A city or temple outside the zone's near band.
    Out,
    /// A city or temple in the zone, in this ring.
    InRing(u32),
    /// A city or temple in the zone.
    InZone,
}

/// `wildRisePicks(mask, px, { inDungeon, kill })`: the tests a rise tries in turn - from a hall, a city; from a death
/// in the zone that was no player's, a town of its ring, then of the zone; else a town outside the zone.
pub fn wild_rise_picks(mask: Option<&WildMask>, px: (f64, f64), in_dungeon: bool, kill: bool) -> Vec<RisePick> {
    let inside = mask.is_some() && wild_inside(mask, px.0, px.1);
    if inside && in_dungeon {
        return vec![RisePick::City, RisePick::Out];
    }
    if inside && !kill {
        return vec![RisePick::InRing(wild_ring_at(px.0, px.1, mask)), RisePick::InZone, RisePick::Out];
    }
    vec![RisePick::Out]
}

/// Does `hit` pass `pick`.
pub fn rise_pick_ok(pick: RisePick, mask: Option<&WildMask>, hit: &RiseHit) -> bool {
    let town = hit.kind == "city" || hit.kind == "temple";
    match pick {
        RisePick::City => hit.kind == "city",
        RisePick::Out => town && !(mask.is_some() && wild_near(mask, hit.x, hit.y)),
        RisePick::InZone => town && wild_inside(mask, hit.x, hit.y),
        RisePick::InRing(r) => town && wild_inside(mask, hit.x, hit.y) && wild_ring_at(hit.x, hit.y, mask) == r,
    }
}
