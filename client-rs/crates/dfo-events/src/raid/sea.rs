//! The sea raiders (`src/systems/seaRaiders.js`): a cell's raider in a life of the shared clock, its course leg by
//! leg, a chase's step, and its word on the wire. Stateless - every player computes the same raider from the clock.

use std::f64::consts::PI;

use dfo_motor::jsmath::{cos, hypot2, sin};
use serde_json::Value;

use super::util::{imul, Mulberry};

pub const NATIVE_PIXEL: f64 = 32768.0;
pub const RAIDER_CELL_PX: f64 = 6.0;
pub const RAIDER_LIFE_MS: f64 = 20.0 * 60.0 * 1000.0;
pub const RAIDER_CHANCE: f64 = 0.35;
pub const RAIDER_SAIL_MPS: f64 = 3.0;
pub const RAIDER_LEG_MS: f64 = 120_000.0;
pub const RAIDER_SIGHT_M: f64 = 1000.0;
pub const RAIDER_SIGHT_NIGHT_M: f64 = 500.0;
pub const RAIDER_CHASE_MPS: f64 = 4.2;
pub const RAIDER_LEASH_M: f64 = 3000.0;
pub const RAIDER_GIVE_UP_MS: f64 = 180_000.0;
pub const RAIDER_CONTACT_M: f64 = 60.0;
pub const RAIDER_CONTACT_PLAY_M: f64 = 120.0;
pub const RAIDER_REACH_PX: f64 = 12.0;
pub const RAIDER_LABEL: &str = "Pirates";
pub const RAIDER_LEG_PROBES: u32 = 16;
/// The most entries a chase word carries (`src/systems/travel/travelBands.js BANDS_WIRE_MAX`).
pub const RAIDERS_WIRE_MAX: usize = 8;
pub const RAIDER_WORD_MS: f64 = 3000.0;
const RAIDER_SEED: i32 = 0x5241_4944;
/// Native units a metre.
const M: f64 = NATIVE_PIXEL / 819.2;
/// `src/net/wire.js WORLD_PIXEL_BOUND`.
const WORLD_PIXEL_BOUND: f64 = 8192.0;

/// A native point: x east, z north.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Native {
    pub x: f64,
    pub z: f64,
}

/// `nativeOfPixel`: a map pixel's native origin corner (its row counted south).
pub fn native_of_pixel(px: f64, py: f64) -> Native {
    Native { x: px * 32768.0, z: (499.0 - py) * 32768.0 }
}
/// `pixelOfNative`: the map pixel a native point stands in.
pub fn pixel_of_native(x: f64, z: f64) -> (f64, f64) {
    ((x / 32768.0).floor(), 499.0 - (z / 32768.0).floor())
}

fn seed_of(cx: f64, cy: f64, life: f64) -> u32 {
    (imul(cx + 1013.0, 73_856_093.0) ^ imul(cy + 2029.0, 19_349_663.0) ^ imul(life + 7.0, 83_492_791.0) ^ RAIDER_SEED)
        as u32
}

/// A cell's raider in a life.
#[derive(Clone, Debug, PartialEq)]
pub struct Raider {
    pub id: String,
    pub cx: f64,
    pub cy: f64,
    pub life: f64,
    pub seed: u32,
    pub born: Native,
    pub born_ms: f64,
    pub heading0: f64,
}

/// `raiderOf`: the raider of a cell in a life, or None - the chance rolled, its birth pixel `open`, its place `sea`.
pub fn raider_of(
    cx: f64,
    cy: f64,
    life: f64,
    open: &mut dyn FnMut(f64, f64) -> bool,
    sea: Option<&mut dyn FnMut(f64, f64) -> bool>,
) -> Option<Raider> {
    let seed = seed_of(cx, cy, life);
    let mut r = Mulberry(seed);
    if r.draw() >= RAIDER_CHANCE {
        return None;
    }
    let px = cx * RAIDER_CELL_PX + (r.draw() * RAIDER_CELL_PX).floor();
    let py = cy * RAIDER_CELL_PX + (r.draw() * RAIDER_CELL_PX).floor();
    if !open(px, py) {
        return None;
    }
    let o = native_of_pixel(px, py);
    let born = Native { x: o.x + r.draw() * NATIVE_PIXEL, z: o.z + r.draw() * NATIVE_PIXEL };
    if let Some(sea) = sea {
        if !sea(born.x, born.z) {
            return None;
        }
    }
    use crate::js::num_str;
    Some(Raider {
        id: format!("r{}.{}.{}", num_str(cx), num_str(cy), num_str(life)),
        cx,
        cy,
        life,
        seed,
        born,
        born_ms: life * RAIDER_LIFE_MS,
        heading0: r.draw() * PI * 2.0,
    })
}

/// Where a raider is and its heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiderPlace {
    pub x: f64,
    pub z: f64,
    pub heading: f64,
}

/// `raiderAt`: where a raider is at shared time `ms` - its course from birth, a leg's way chosen by the whole leg.
pub fn raider_at(raider: &Raider, ms: f64, sea: &mut dyn FnMut(f64, f64) -> bool) -> RaiderPlace {
    let mut r = Mulberry(raider.seed ^ 0x9e37_79b9);
    let t = 0f64.max(RAIDER_LIFE_MS.min(ms - raider.born_ms));
    let legs = (t / RAIDER_LEG_MS).floor();
    let (mut x, mut z, mut h) = (raider.born.x, raider.born.z, raider.heading0);
    let step = RAIDER_SAIL_MPS * M * (RAIDER_LEG_MS / 1000.0);
    let sail = |frac: f64, x: &mut f64, z: &mut f64, h: &mut f64, sea: &mut dyn FnMut(f64, f64) -> bool| {
        let clear = |hd: f64, sea: &mut dyn FnMut(f64, f64) -> bool| {
            (1..=RAIDER_LEG_PROBES).all(|k| {
                let f = (step * f64::from(k)) / f64::from(RAIDER_LEG_PROBES);
                sea(*x + sin(hd) * f, *z + cos(hd) * f)
            })
        };
        let way = if clear(*h, sea) {
            Some(*h)
        } else if clear(*h + PI, sea) {
            Some(*h + PI)
        } else {
            None
        };
        let Some(way) = way else { return };
        *h = way;
        *x += sin(*h) * step * frac;
        *z += cos(*h) * step * frac;
    };
    let mut k = 0.0;
    while k < legs {
        sail(1.0, &mut x, &mut z, &mut h, sea);
        h += (r.draw() - 0.5) * PI;
        k += 1.0;
    }
    sail((t - legs * RAIDER_LEG_MS) / RAIDER_LEG_MS, &mut x, &mut z, &mut h, sea);
    RaiderPlace { x, z, heading: h }
}

/// `raidersNear`: the raiders about map pixel (`at_x`, `at_y`) at shared time `ms`, each where it sails now.
pub fn raiders_near(
    at_x: f64,
    at_y: f64,
    ms: f64,
    open: &mut dyn FnMut(f64, f64) -> bool,
    sea: &mut dyn FnMut(f64, f64) -> bool,
    reach: f64,
) -> Vec<(Raider, RaiderPlace)> {
    let life = (ms / RAIDER_LIFE_MS).floor();
    let (c0x, c1x) = (((at_x - reach) / RAIDER_CELL_PX).floor(), ((at_x + reach) / RAIDER_CELL_PX).floor());
    let (c0y, c1y) = (((at_y - reach) / RAIDER_CELL_PX).floor(), ((at_y + reach) / RAIDER_CELL_PX).floor());
    let mut out = Vec::new();
    let mut cy = c0y;
    while cy <= c1y {
        let mut cx = c0x;
        while cx <= c1x {
            if let Some(raider) = raider_of(cx, cy, life, open, Some(&mut *sea)) {
                let at = raider_at(&raider, ms, sea);
                out.push((raider, at));
            }
            cx += 1.0;
        }
        cy += 1.0;
    }
    out
}

/// `raiderSight`: how far a raider's lookout sees.
pub fn raider_sight(night: bool) -> f64 {
    if night {
        RAIDER_SIGHT_NIGHT_M
    } else {
        RAIDER_SIGHT_M
    }
}

/// A chase's state after a step.
#[derive(Clone, Debug, PartialEq)]
pub struct ChaseStep {
    pub state: &'static str,
    pub pos: Native,
    pub left: f64,
    pub best: f64,
    pub best_at: f64,
}

/// `chaseStep`: the raider at `pos` closes on `quarry`; contact alongside, lost past the leash, given up or balked by
/// land, else the chase goes on.
#[allow(clippy::too_many_arguments)]
pub fn chase_step(
    pos: Native,
    quarry: Native,
    dt: f64,
    scale: f64,
    contact: f64,
    now: f64,
    best: f64,
    best_at: f64,
    sea: &mut dyn FnMut(f64, f64) -> bool,
) -> ChaseStep {
    use crate::js::JsMath;
    let (dx, dz) = (quarry.x - pos.x, quarry.z - pos.z);
    let dist = hypot2(dx, dz) / M;
    let mv = dist.js_min(RAIDER_CHASE_MPS * dt * 1f64.js_max(scale));
    let k = if dist > 0.0 { mv / dist } else { 0.0 };
    let next = Native { x: pos.x + dx * k, z: pos.z + dz * k };
    let left = dist - mv;
    if left <= contact {
        return ChaseStep { state: "contact", pos: next, left, best: best.js_min(left), best_at: now };
    }
    if !sea(next.x, next.z) {
        return ChaseStep { state: "lost", pos, left: dist, best, best_at };
    }
    let gained = left < best - 1.0;
    let (b, at) = if gained { (left, now) } else { (best, best_at) };
    let state = if left > RAIDER_LEASH_M || now - at > RAIDER_GIVE_UP_MS { "lost" } else { "chase" };
    ChaseStep { state, pos: next, left, best: b, best_at: at }
}

/// `RAIDER_ID_RE`: `r<cx>.<cy>.<life>`, the cells four digits either sign, the life nine.
pub fn raider_id_ok(id: &str) -> bool {
    let Some(rest) = id.strip_prefix('r') else { return false };
    let p: Vec<&str> = rest.split('.').collect();
    let digits = |s: &str, max: usize| !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit());
    let signed = |s: &str| digits(s.strip_prefix('-').unwrap_or(s), 4);
    p.len() == 3 && signed(p[0]) && signed(p[1]) && digits(p[2], 9)
}

/// `raiderWordOf` (`src/systems/travel/travelBands.js chaseWordOf`): `[id, x, z, 1]` for each chase of me, then `[id, 0, 0, 2]` for each
/// spent here, at most RAIDERS_WIRE_MAX.
pub fn raider_word_of(chases: &[(String, Native)], spent: &[String]) -> Value {
    let mut out = Vec::new();
    for (id, p) in chases {
        if out.len() >= RAIDERS_WIRE_MAX {
            break;
        }
        out.push(serde_json::json!([id, crate::js::round(p.x), crate::js::round(p.z), 1]));
    }
    for id in spent {
        if out.len() >= RAIDERS_WIRE_MAX {
            break;
        }
        out.push(serde_json::json!([id, 0, 0, 2]));
    }
    Value::Array(out)
}

fn world_pixel_ok(v: f64) -> bool {
    crate::js::is_integer(v) && v.abs() < WORLD_PIXEL_BOUND
}

/// `validRaiderWord` (`src/systems/travel/travelBands.js validChaseWord`): the valid entries, each raider once, at most RAIDERS_WIRE_MAX.
pub fn valid_raider_word(raw: &Value) -> Value {
    let Some(list) = raw.as_array() else { return Value::Array(vec![]) };
    let mut out: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for e in list {
        if out.len() >= RAIDERS_WIRE_MAX {
            break;
        }
        let Some(e) = e.as_array().filter(|e| e.len() == 4) else { continue };
        let Some(id) = e[0].as_str().filter(|id| raider_id_ok(id) && !seen.iter().any(|s| s == id)) else { continue };
        let flag = e[3].as_f64();
        if flag != Some(1.0) && flag != Some(2.0) {
            continue;
        }
        if flag == Some(1.0) {
            let (Some(x), Some(z)) = (e[1].as_f64(), e[2].as_f64()) else { continue };
            let ok = crate::js::is_integer(x)
                && crate::js::is_integer(z)
                && world_pixel_ok((x / NATIVE_PIXEL).floor())
                && world_pixel_ok(499.0 - (z / NATIVE_PIXEL).floor());
            if !ok {
                continue;
            }
        }
        seen.push(id.to_string());
        let one = flag == Some(1.0);
        out.push(serde_json::json!([
            id,
            if one { e[1].clone() } else { 0.into() },
            if one { e[2].clone() } else { 0.into() },
            e[3].clone()
        ]));
    }
    Value::Array(out)
}

/// `raiderLifeOf`: a raider id's life (`Number` of what follows its last dot).
pub fn raider_life_of(id: &str) -> f64 {
    let tail = &id[id.rfind('.').map_or(0, |i| i + 1)..];
    let t = super::util::js_trim(tail);
    if t.is_empty() {
        0.0
    } else {
        t.parse().unwrap_or(f64::NAN)
    }
}

/// `raiderNearMe`: can a word naming this raider be about one near map pixel (`at_x`, `at_y`) - this life's or the
/// last, its cell within the reach?
pub fn raider_near_me(id: &str, at_x: f64, at_y: f64, life: f64) -> bool {
    let Some(rest) = id.strip_prefix('r') else { return false };
    let p: Vec<&str> = rest.split('.').collect();
    let int = |s: &str| {
        let d = s.strip_prefix('-').unwrap_or(s);
        (!d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<f64>().unwrap_or(f64::NAN))
    };
    if p.len() != 3 || p[2].starts_with('-') {
        return false;
    }
    let (Some(cx), Some(cy), Some(l)) = (int(p[0]), int(p[1]), int(p[2])) else { return false };
    if l != life && l != life - 1.0 {
        return false;
    }
    let reach = RAIDER_REACH_PX + RAIDER_CELL_PX;
    (cx * RAIDER_CELL_PX - at_x).abs() <= reach && (cy * RAIDER_CELL_PX - at_y).abs() <= reach
}
