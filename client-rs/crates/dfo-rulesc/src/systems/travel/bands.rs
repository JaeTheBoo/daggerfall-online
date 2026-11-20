//! src/systems/travel/travelBands.js: the roaming bands seen from the Overworld. A band is born of the land and the shared clock
//! (a cell of map pixels, a life's bucket of shared milliseconds and the bands' salt), so every player in an area
//! computes the same bands with nothing sent; only a chase is one player's, and its word rides the foes frame.
//!
//! Pure: the host hands the clock, the land's test (`ok`) and the traveller's feet.
//!
//! Already elsewhere: `chaseYields` (dfo-sysb naval_raiders `chase_yields`); the raiders' word (dfo-events raid/sea)
//! is the same law with the raiders' ids, so this module keeps its own for the bands'.

use serde_json::Value;

use crate::js::jsmath::{asin, atan, cos, hypot2, sin, tan};
use crate::js::{number_to_string, to_int32, trim};

use super::{js_round, seeded_rng};

use std::f64::consts::PI;

/// A cell of this many map pixels square has one chance of a band a life.
pub const BAND_CELL_PX: f64 = 2.0;
/// A band's life, real milliseconds on the shared clock.
pub const BAND_LIFE_MS: f64 = 12.0 * 60.0 * 1000.0;
/// The chance a cell holds a band in a life, by day.
pub const BAND_CHANCE_DAY: f64 = 0.75;
/// The chance a cell holds a band in a life, by night.
pub const BAND_CHANCE_NIGHT: f64 = 0.9;
/// A wandering band's pace (m/s).
pub const BAND_WANDER_MPS: f64 = 2.0;
/// How long a wandering band keeps one heading (ms).
pub const BAND_LEG_MS: f64 = 50.0 * 1000.0;
/// How many a band is: sizes 1 to 6 by these weights.
pub const BAND_SIZE_WEIGHTS: [f64; 6] = [12.0, 20.0, 24.0, 20.0, 14.0, 10.0];
/// Online, the highest level a band's tables are read at.
pub const BAND_LEVEL_MAX: f64 = 20.0;
/// How far a band sees a traveller by day (m).
pub const BAND_SIGHT_DAY_M: f64 = 320.0;
/// How far a band sees a traveller by night (m).
pub const BAND_SIGHT_NIGHT_M: f64 = 190.0;
/// A chasing band's pace (m/s).
pub const BAND_CHASE_MPS: f64 = 5.2;
/// A chase is given up past this far (m).
pub const BAND_LEASH_M: f64 = 900.0;
/// A chase is given up after this long without closing (ms).
pub const BAND_GIVE_UP_MS: f64 = 120.0 * 1000.0;
/// Contact under the Overworld (m).
pub const BAND_CONTACT_M: f64 = 30.0;
/// Contact with the view down (m).
pub const BAND_STAND_M: f64 = 45.0;
/// The nearest a band's anchor stands to the traveller (m).
pub const BAND_STAND_MIN_M: f64 = 18.0;
/// A contact with no ground to stand on tries again this often (ms).
pub const BAND_STAND_RETRY_MS: f64 = 1500.0;
/// ... this many times before the band is lost.
pub const BAND_STAND_TRIES: f64 = 5.0;
/// The cells within this many map pixels of the traveller are asked about.
pub const BAND_REACH_PX: f64 = 6.0;
/// The most bands one frame may name.
pub const BANDS_WIRE_MAX: usize = 8;
/// A chase word heard is believed this long (ms).
pub const BAND_WORD_MS: f64 = 3000.0;
/// Native units a map pixel.
const PIXEL_NATIVE: f64 = 32768.0;
/// Native units a metre (src/systems/travel/travelDungeons.js `NATIVE_PER_M`).
pub const NATIVE_PER_M: f64 = 32768.0 / 819.2;
/// The bands' own salt ('BAND').
const BAND_SEED: u32 = 0x4241_4e44;

/// `bandStandBearing`'s answer: the anchor's yaw and its bearing off it (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandBearing {
    pub yaw_rad: f64,
    pub bearing_degrees: f64,
}

/// `bandStandBearing(yaw, camYaw, fovDegrees, seen, aspect, nearM, spacingM, backM)`: where a band met with the view
/// down stands round the traveller - its own bearing while that lies outside the view, else just past the view's
/// horizontal edge on its own side. Seen (under the Overworld) it stands where it was watched coming.
#[allow(clippy::too_many_arguments)]
pub fn band_stand_bearing(
    yaw: f64,
    cam_yaw: f64,
    fov_degrees: f64,
    seen: bool,
    aspect: f64,
    near_m: f64,
    spacing_m: f64,
    back_m: f64,
) -> StandBearing {
    let half = (atan(tan((fov_degrees * PI) / 360.0) * (if aspect > 0.0 { aspect } else { 1.0 })) * 180.0) / PI;
    let spread = (asin(jmin(1.0, spacing_m / near_m)) * 180.0) / PI;
    let base = jmax(fov_degrees + 2.0, half + spread + 2.0);
    let r = jmax(1.0, near_m - spacing_m);
    let turn = if back_m > 0.0 { (asin(jmin(1.0, (back_m * sin((base * PI) / 180.0)) / r)) * 180.0) / PI } else { 0.0 };
    let edge = base + turn;
    let off = (((((yaw - cam_yaw) * 180.0) / PI) % 360.0) + 540.0) % 360.0 - 180.0;
    if seen || off.abs() >= edge {
        StandBearing { yaw_rad: yaw, bearing_degrees: 0.0 }
    } else {
        StandBearing { yaw_rad: cam_yaw, bearing_degrees: if off < 0.0 { -edge } else { edge } }
    }
}

fn jmin(a: f64, b: f64) -> f64 {
    crate::js::min(a, b)
}

fn jmax(a: f64, b: f64) -> f64 {
    crate::js::max(a, b)
}

/// A cell's life's seed.
fn seed_of(cx: f64, cy: f64, life: f64) -> u32 {
    let m = |v: f64, k: i32| to_int32(v).wrapping_mul(k);
    (m(cx, 73_856_093) ^ m(cy, 19_349_663) ^ m(life, 83_492_791) ^ BAND_SEED as i32) as u32
}

/// The band a cell holds in a life.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// `b<cx>.<cy>.<life>`.
    pub id: String,
    pub cx: f64,
    pub cy: f64,
    pub life: f64,
    pub seed: u32,
    pub night: bool,
    /// Where it was born (native x, z).
    pub born: (f64, f64),
    pub born_ms: f64,
}

/// `bandOf({ cx, cy, life, night, ok })`: the band a cell holds in a life, or `None` (none rolled, or born in the
/// water or a town: `ok(x, z)` is the land's test).
pub fn band_of(cx: f64, cy: f64, life: f64, night: bool, ok: &mut dyn FnMut(f64, f64) -> bool) -> Option<Band> {
    let seed = seed_of(cx, cy, life);
    let mut r = seeded_rng(seed);
    if r() >= (if night { BAND_CHANCE_NIGHT } else { BAND_CHANCE_DAY }) {
        return None;
    }
    let span = BAND_CELL_PX * PIXEL_NATIVE;
    let x = cx * span + r() * span;
    let z = cy * span + r() * span;
    if !ok(x, z) {
        return None;
    }
    let id = format!("b{}.{}.{}", number_to_string(cx), number_to_string(cy), number_to_string(life));
    Some(Band { id, cx, cy, life, seed, night, born: (x, z), born_ms: life * BAND_LIFE_MS })
}

/// `bandMakeSeed`: the seed a band's members are rolled from ('MAKE').
pub fn band_make_seed(band: &Band) -> u32 {
    band.seed ^ 0x4d41_4b45
}

/// `bandSizeOf`: how many a band is (1..6), off its own stream ('SIZE').
pub fn band_size_of(band: &Band) -> f64 {
    let total: f64 = BAND_SIZE_WEIGHTS.iter().sum();
    let mut x = seeded_rng(band.seed ^ 0x5349_5a45)() * total;
    for (i, w) in BAND_SIZE_WEIGHTS.iter().enumerate() {
        x -= w;
        if x < 0.0 {
            return (i + 1) as f64;
        }
    }
    BAND_SIZE_WEIGHTS.len() as f64
}

/// `bandLevelOf`: the band's own level online, 1 + floor(20 u^2) ('LEVL').
pub fn band_level_of(band: &Band) -> f64 {
    let u = seeded_rng(band.seed ^ 0x4c45_564c)();
    1.0 + (BAND_LEVEL_MAX * u * u).floor()
}

/// Where a wandering band is (native x, z) and its heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wander {
    pub x: f64,
    pub z: f64,
    pub heading: f64,
}

/// `wanderAt(band, ms, ok)`: leg by leg from its birth, each leg a seeded heading; a leg whose whole end fails `ok`
/// turns back the way it came.
pub fn wander_at(band: &Band, ms: f64, ok: &mut dyn FnMut(f64, f64) -> bool) -> Wander {
    let mut r = seeded_rng(band.seed ^ 0x5157);
    let (mut x, mut z) = band.born;
    let mut heading = r() * PI * 2.0;
    let mut t = jmax(0.0, jmin(BAND_LIFE_MS, ms - band.born_ms));
    let leg_native = |dt: f64| ((BAND_WANDER_MPS * dt) / 1000.0) * NATIVE_PER_M;
    let full = leg_native(BAND_LEG_MS);
    while t > 0.0 {
        let dt = jmin(t, BAND_LEG_MS);
        let d = leg_native(dt);
        let mut go = ok(x + sin(heading) * full, z + cos(heading) * full);
        if !go {
            heading += PI;
            go = ok(x + sin(heading) * full, z + cos(heading) * full);
        }
        if go {
            x += sin(heading) * d;
            z += cos(heading) * d;
        }
        t -= dt;
        if dt == BAND_LEG_MS {
            heading += (r() - 0.5) * PI;
        }
    }
    Wander { x, z, heading }
}

/// `bandPixelOf`: the bands' pixel of a map pixel (the bands' rows run north, the map's south).
pub fn band_pixel_of(x: f64, y: f64) -> (f64, f64) {
    (x, 499.0 - y)
}

/// `bandsNear({ at, ms, night, ok, reach })`: every cell within `reach` of the traveller's pixel (the bands' own
/// convention), this life's band in it.
pub fn bands_near(at: (f64, f64), ms: f64, night: bool, ok: &mut dyn FnMut(f64, f64) -> bool, reach: f64) -> Vec<Band> {
    let life = (ms / BAND_LIFE_MS).floor();
    let c0x = ((at.0 - reach) / BAND_CELL_PX).floor();
    let c1x = ((at.0 + reach) / BAND_CELL_PX).floor();
    let c0y = ((at.1 - reach) / BAND_CELL_PX).floor();
    let c1y = ((at.1 + reach) / BAND_CELL_PX).floor();
    let mut out = Vec::new();
    let mut cy = c0y;
    while cy <= c1y {
        let mut cx = c0x;
        while cx <= c1x {
            if let Some(b) = band_of(cx, cy, life, night, ok) {
                out.push(b);
            }
            cx += 1.0;
        }
        cy += 1.0;
    }
    out
}

/// `bandSight`: how far a band sees, shorter by night.
pub fn band_sight(night: bool) -> f64 {
    if night {
        BAND_SIGHT_NIGHT_M
    } else {
        BAND_SIGHT_DAY_M
    }
}

/// What a chase step came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChaseWhat {
    Contact,
    Lost,
}

/// One step of a chase: the band's new place, how far it is, its nearest yet, when it last closed, and what happened
/// (`None` still running).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChaseStep {
    pub pos: (f64, f64),
    pub dist: f64,
    pub best: f64,
    pub gain_at: f64,
    pub what: Option<ChaseWhat>,
}

/// `bandChaseStep({ pos, feet, dt, scale, contact, gainAt, now, best })`: the band closes on the feet at
/// BAND_CHASE_MPS, to the contact's ring and no nearer.
#[allow(clippy::too_many_arguments)]
pub fn band_chase_step(
    pos: (f64, f64),
    feet: (f64, f64),
    dt: f64,
    scale: f64,
    contact: f64,
    gain_at: f64,
    now: f64,
    best: f64,
) -> ChaseStep {
    let (dx, dz) = (feet.0 - pos.0, feet.1 - pos.1);
    let dist = hypot2(dx, dz) / NATIVE_PER_M;
    let step = jmin(jmax(0.0, dist - contact), BAND_CHASE_MPS * dt * jmax(1.0, scale));
    let k = if dist > 1e-6 { step / dist } else { 0.0 };
    let np = (pos.0 + dx * k, pos.1 + dz * k);
    let left = dist - step;
    let gained = left < best - 1.0;
    let closer = if gained { left } else { best };
    let at = if gained { now } else { gain_at };
    let what = if left <= contact {
        Some(ChaseWhat::Contact)
    } else if left > BAND_LEASH_M || now - at > BAND_GIVE_UP_MS {
        Some(ChaseWhat::Lost)
    } else {
        None
    };
    ChaseStep { pos: np, dist: left, best: closer, gain_at: at, what }
}

/// `bandLabel(kindName, n)`: "Orc, 4"; one alone its kind alone.
pub fn band_label(kind_name: Option<&str>, n: f64) -> String {
    let k = trim(kind_name.unwrap_or(""));
    if n == 1.0 {
        return if k.is_empty() { "A lone foe".into() } else { k.into() };
    }
    if k.is_empty() {
        format!("A band, {}", number_to_string(n))
    } else {
        format!("{k}, {}", number_to_string(n))
    }
}

/// `chaseWordOf(chases, spent)` / `bandWordOf`: `[id, x, z, 1]` for each chase (whole native units), then
/// `[id, 0, 0, 2]` for each band spent here, at most BANDS_WIRE_MAX in all.
pub fn chase_word_of(chases: &[(String, (f64, f64))], spent: &[String]) -> Value {
    let mut out = Vec::new();
    for (id, (x, z)) in chases {
        if out.len() >= BANDS_WIRE_MAX {
            break;
        }
        out.push(serde_json::json!([id, js_round(*x), js_round(*z), 1]));
    }
    for id in spent {
        if out.len() >= BANDS_WIRE_MAX {
            break;
        }
        out.push(serde_json::json!([id, 0, 0, 2]));
    }
    Value::Array(out)
}

/// Whether `s` is `-?\d{min..=max}` at its start; answers the rest.
fn signed_digits(s: &str, signed: bool, max: usize) -> Option<&str> {
    let s = if signed { s.strip_prefix('-').unwrap_or(s) } else { s };
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    (1..=max).contains(&n).then(|| &s[n..])
}

/// `BAND_ID_RE`: `b<cx>.<cy>.<life>`, cells of 1 to 4 digits, a life of 1 to 9.
pub fn band_id_ok(id: &str) -> bool {
    (|| {
        let s = signed_digits(id.strip_prefix('b')?, true, 4)?;
        let s = signed_digits(s.strip_prefix('.')?, true, 4)?;
        signed_digits(s.strip_prefix('.')?, false, 9)
    })()
    .is_some_and(str::is_empty)
}

/// A chaser's place: its pixel (rows counted south) one the wire carries (TAMRIEL-WIDE: the world's bound).
fn chaser_place_ok(x: f64, z: f64) -> bool {
    let ok = |p: f64| p.abs() < f64::from(dfo_intent::WORLD_PIXEL_SPAN) && dfo_intent::world_pixel_ok(p as i32);
    x.fract() == 0.0 && z.fract() == 0.0 && ok((x / PIXEL_NATIVE).floor()) && ok(499.0 - (z / PIXEL_NATIVE).floor())
}

/// `validChaseWord(raw, idRe)`: the valid entries (ids `id_ok` takes), each chaser once, at most BANDS_WIRE_MAX.
pub fn valid_chase_word(raw: &Value, id_ok: &dyn Fn(&str) -> bool) -> Value {
    let Some(raw) = raw.as_array() else { return Value::Array(Vec::new()) };
    let mut out: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for e in raw {
        if out.len() >= BANDS_WIRE_MAX {
            break;
        }
        let Some(e) = e.as_array().filter(|e| e.len() == 4) else { continue };
        let Some(id) = e[0].as_str() else { continue };
        if !id_ok(id) || seen.contains(id) {
            continue;
        }
        let flag = e[3].as_f64();
        if flag != Some(1.0) && flag != Some(2.0) {
            continue;
        }
        let (x, z) = (e[1].as_f64(), e[2].as_f64());
        if flag == Some(1.0) {
            match (x, z) {
                (Some(x), Some(z)) if chaser_place_ok(x, z) => {}
                _ => continue,
            }
        }
        seen.insert(id.to_string());
        out.push(if flag == Some(1.0) {
            serde_json::json!([id, e[1], e[2], 1])
        } else {
            serde_json::json!([id, 0, 0, 2])
        });
    }
    Value::Array(out)
}

/// `validBandWord`: a band word heard, projected.
pub fn valid_band_word(raw: &Value) -> Value {
    valid_chase_word(raw, &band_id_ok)
}

/// `bandLifeOf(id)`: the number after the id's last dot (NaN when it is none).
pub fn band_life_of(id: &str) -> f64 {
    let tail = id.rfind('.').map_or(id, |i| &id[i + 1..]);
    crate::js::string_to_number(tail)
}

/// `bandNearMe(id, at, life)`: whether a word naming the band can be about one near me - this life's or the one
/// just over, a cell within the reach about my pixel.
pub fn band_near_me(id: &str, at: (f64, f64), life: f64) -> bool {
    let parse = || {
        let s = id.strip_prefix('b')?;
        let n1 = s.strip_prefix('-').unwrap_or(s).bytes().take_while(u8::is_ascii_digit).count();
        let n1 = n1 + usize::from(s.starts_with('-'));
        let (a, s) = s.split_at(n1);
        let s = s.strip_prefix('.')?;
        let n2 = s.strip_prefix('-').unwrap_or(s).bytes().take_while(u8::is_ascii_digit).count();
        let n2 = n2 + usize::from(s.starts_with('-'));
        let (b, s) = s.split_at(n2);
        let c = s.strip_prefix('.')?;
        let digits = |t: &str| !t.strip_prefix('-').unwrap_or(t).is_empty();
        (digits(a) && digits(b) && !c.is_empty() && c.bytes().all(|x| x.is_ascii_digit())).then_some((a, b, c))
    };
    let Some((a, b, c)) = parse() else { return false };
    let num = crate::js::string_to_number;
    let l = num(c);
    if l != life && l != life - 1.0 {
        return false;
    }
    let reach = BAND_REACH_PX + BAND_CELL_PX;
    (num(a) * BAND_CELL_PX - at.0).abs() <= reach && (num(b) * BAND_CELL_PX - at.1).abs() <= reach
}
