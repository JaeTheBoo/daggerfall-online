//! The world weather map (src/systems/weather/weatherMap.js): weather as systems on the land, born by a Poisson
//! process calibrated to DFU's weather table, riding the wind, growing and dying. The weather at a place is a pure
//! function of the place and the minute, the same on every client. Positions are field metres, time classic minutes.

// `!(a > b)` keeps the JS answer for NaN; loops, memos and signatures mirror the JS.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::needless_range_loop,
    clippy::type_complexity,
    clippy::too_many_arguments
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::air::{Fall, MAX_MAP_PIXEL_X, MAX_MAP_PIXEL_Y};
use crate::clock::{date_from_classic_minutes, season_value, sky_of_event, Season, SkyLaw};
use crate::travel::climate;
use crate::v8math::{cos, exp, hypot, imul, log, max, min, seeded_first, sin};
use crate::weather::{weather_table_for, SeededRng, WeatherRows};
use crate::weather_field::{ash_at_pixel, pixel_of_field, px_i, Land};

const PI: f64 = std::f64::consts::PI;
const WORLD_SEED: i32 = 0x5758_4D50;

/// The words where systems overlap, strongest first; `SUNNY` (clear air) follows them.
pub const PRIORITY: [&str; 8] = ["thunder", "rain", "snow", "sandstorm", "ashfall", "fog", "overcast", "cloudy"];
pub const THUNDER: usize = 0;
pub const RAIN: usize = 1;
pub const SNOW: usize = 2;
pub const SANDSTORM: usize = 3;
pub const ASHFALL: usize = 4;
pub const FOG: usize = 5;
pub const OVERCAST: usize = 6;
pub const CLOUDY: usize = 7;
pub const SUNNY: usize = 8;
/// A word's name (`SUNNY` is "sunny").
pub fn word_name(w: usize) -> &'static str {
    PRIORITY.get(w).copied().unwrap_or("sunny")
}
/// A word by its name.
pub fn word_of(name: &str) -> Option<usize> {
    if name == "sunny" {
        return Some(SUNNY);
    }
    PRIORITY.iter().position(|&w| w == name)
}
fn is_wet(w: usize) -> bool {
    w == RAIN || w == THUNDER || w == SNOW
}

/// A system type's law.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub parent: Option<usize>,
    pub core: (f64, f64),
    pub rings: &'static [(usize, f64)],
    pub life: (f64, f64),
    pub speed: f64,
    pub grow: f64,
    pub decay: f64,
    pub node: (f64, f64),
    /// The diurnal [amplitude, peak hour] in Summer, where it differs.
    pub summer: Option<(f64, f64)>,
    pub other: (f64, f64),
    pub salt: f64,
    pub amps: [f64; 3],
}
/// SYSTEM_TYPES, by PRIORITY's index.
pub const SYSTEM_TYPES: [Spec; 8] = [
    Spec {
        parent: Some(RAIN),
        core: (8000.0, 16000.0),
        rings: &[],
        life: (150.0, 420.0),
        speed: f64::NAN,
        grow: 0.25,
        decay: 0.35,
        node: (f64::NAN, f64::NAN),
        summer: Some((0.7, 16.0)),
        other: (0.3, 16.0),
        salt: 1.0,
        amps: [0.25, 0.15, 0.1],
    },
    Spec {
        parent: None,
        core: (40000.0, 75000.0),
        rings: &[(OVERCAST, 1.0), (CLOUDY, 1.0)],
        life: (720.0, 1800.0),
        speed: 30.0,
        grow: 0.2,
        decay: 0.3,
        node: (160000.0, 1440.0),
        summer: None,
        other: (0.0, 0.0),
        salt: 2.0,
        amps: [0.45, 0.2, 0.12],
    },
    Spec {
        parent: None,
        core: (40000.0, 75000.0),
        rings: &[(OVERCAST, 1.2)],
        life: (720.0, 1800.0),
        speed: 25.0,
        grow: 0.2,
        decay: 0.3,
        node: (160000.0, 1440.0),
        summer: None,
        other: (0.0, 0.0),
        salt: 3.0,
        amps: [0.45, 0.2, 0.12],
    },
    Spec {
        parent: None,
        core: (15000.0, 30000.0),
        rings: &[(CLOUDY, 1.0)],
        life: (240.0, 600.0),
        speed: 40.0,
        grow: 0.2,
        decay: 0.3,
        node: (80000.0, 720.0),
        summer: None,
        other: (0.4, 15.0),
        salt: 4.0,
        amps: [0.35, 0.15, 0.1],
    },
    Spec {
        parent: None,
        core: (15000.0, 28000.0),
        rings: &[(OVERCAST, 0.8)],
        life: (360.0, 960.0),
        speed: 20.0,
        grow: 0.2,
        decay: 0.3,
        node: (80000.0, 720.0),
        summer: None,
        other: (0.0, 0.0),
        salt: 8.0,
        amps: [0.4, 0.15, 0.1],
    },
    Spec {
        parent: None,
        core: (15000.0, 35000.0),
        rings: &[],
        life: (240.0, 600.0),
        speed: 5.0,
        grow: 0.25,
        decay: 0.3,
        node: (80000.0, 720.0),
        summer: None,
        other: (0.8, 4.0),
        salt: 5.0,
        amps: [0.3, 0.2, 0.15],
    },
    Spec {
        parent: None,
        core: (45000.0, 85000.0),
        rings: &[(CLOUDY, 1.0)],
        life: (720.0, 1800.0),
        speed: 25.0,
        grow: 0.2,
        decay: 0.25,
        node: (160000.0, 1440.0),
        summer: None,
        other: (0.0, 0.0),
        salt: 6.0,
        amps: [0.4, 0.2, 0.12],
    },
    Spec {
        parent: None,
        core: (40000.0, 80000.0),
        rings: &[],
        life: (480.0, 1440.0),
        speed: 28.0,
        grow: 0.2,
        decay: 0.25,
        node: (160000.0, 1440.0),
        summer: None,
        other: (0.25, 14.0),
        salt: 7.0,
        amps: [0.35, 0.2, 0.15],
    },
];
/// A front type's cell type (rain's thunder).
pub fn cell_of(t: usize) -> Option<usize> {
    (t == RAIN).then_some(THUNDER)
}
pub const BIRTH_RADIUS: f64 = 0.35;
pub const SAND_SHARE_OF_CLOUDY: f64 = 0.25;
pub const EDGE_INTENSITY: f64 = 0.2;
pub const COVER_EDGE: f64 = 0.25;
pub const APPROACH_M: f64 = 15000.0;
pub const WIND_SCALE_M: f64 = 240000.0;
pub const ASH_CEILING_SLACK: f64 = 1e-9;
/// The volcano's country (src/world/tamriel/tamrielBiomes.js ASH_COUNTRY): each ash zone's climate and ash share.
pub const ASH_COUNTRY: [(i64, f64); 3] =
    [(climate::MOUNTAIN, 0.3), (climate::MOUNTAIN, 0.5), (climate::MOUNTAIN, 0.15)];
const KNOWN: [i64; 10] = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232];
const DAY_BINS: usize = 48;
const POISSON_CHUNK: f64 = 30.0;
const STRENGTH_SEED: i32 = 0x5354_5247;
/// CLOUD_COVER, SKY_WEIGHT and src/systems/wind/wind.js VIOLENCE by type.
pub const CLOUD_COVER: [f64; 8] = [1.0, 1.0, 1.0, 0.6, 1.0, 0.5, 1.0, 0.4];
pub const SKY_WEIGHT: [f64; 8] = [1.0, 0.9, 0.85, 0.95, 0.9, 0.6, 0.7, 0.5];
pub const VIOLENCE: [f64; 9] = [1.0, 0.55, 0.45, 0.95, 0.3, 0.08, 0.3, 0.25, 0.1];
/// The strength range a type's systems are drawn in (rain, ashfall), else none.
pub fn strength_range(t: usize) -> Option<(f64, f64)> {
    match t {
        RAIN => Some((EDGE_INTENSITY, 1.0)),
        ASHFALL => Some((0.35, 1.0)),
        _ => None,
    }
}
const WIND_TERMS: [(f64, f64, f64, f64); 3] =
    [(0.5, 0.0, 1.2, 0.0), (0.3, 0.0, PI * 2.0, (PI * 2.0) / 7200.0), (0.2, 0.0, PI * 2.0, -(PI * 2.0) / 3312.0)];

pub type Shape = [f64; 7];

fn shape_of(t: usize, u: [f64; 6]) -> Shape {
    let [a2m, a3m, a4m] = SYSTEM_TYPES[t].amps;
    let (a2, p2, a3, p3, a4, p4) =
        (a2m * u[0], u[1] * PI * 2.0, a3m * u[2], u[3] * PI * 2.0, a4m * u[4], u[5] * PI * 2.0);
    let n = 1.0 / (1.0 + (a2 * a2 + a3 * a3 + a4 * a4) / 2.0).sqrt();
    [
        n,
        a2 * cos(2.0 * p2),
        a2 * sin(2.0 * p2),
        a3 * cos(3.0 * p3),
        a3 * sin(3.0 * p3),
        a4 * cos(4.0 * p4),
        a4 * sin(4.0 * p4),
    ]
}
/// m(theta) for the bearing of (dx, dz).
pub fn shape_factor(shape: Option<&Shape>, dx: f64, dz: f64) -> f64 {
    let d = hypot(dx, dz);
    let Some(s) = shape else { return 1.0 };
    if !(d > 0.0) {
        return s[0];
    }
    let (c, sn) = (dx / d, dz / d);
    let c2 = c * c - sn * sn;
    let s2 = 2.0 * c * sn;
    let c3 = c * (4.0 * c * c - 3.0);
    let s3 = sn * (3.0 - 4.0 * sn * sn);
    let c4 = 2.0 * c2 * c2 - 1.0;
    let s4 = 2.0 * s2 * c2;
    s[0] * (1.0 + s[1] * c2 + s[2] * s2 + s[3] * c3 + s[4] * s3 + s[5] * c4 + s[6] * s4)
}
/// The largest m(theta) a shape reaches.
pub fn shape_bound(s: &Shape) -> f64 {
    s[0] * (1.0 + hypot(s[1], s[2]) + hypot(s[3], s[4]) + hypot(s[5], s[6]))
}
/// The largest m(theta) a type's shape can reach.
pub fn shape_max(t: usize) -> f64 {
    let a = SYSTEM_TYPES[t].amps;
    1.0 + (((0.0 + a[0]) + a[1]) + a[2])
}

/// The envelope at age share `u`: rises over `grow`, holds, falls over `decay`.
pub fn envelope(spec: &Spec, u: f64) -> f64 {
    if u <= 0.0 || u >= 1.0 {
        return 0.0;
    }
    if u < spec.grow {
        return u / spec.grow;
    }
    if u > 1.0 - spec.decay {
        return (1.0 - u) / spec.decay;
    }
    1.0
}
fn radius_share(e: f64) -> f64 {
    BIRTH_RADIUS + (1.0 - BIRTH_RADIUS) * e
}
pub fn mean_area_share(spec: &Spec) -> f64 {
    let (a, b) = (BIRTH_RADIUS, 1.0 - BIRTH_RADIUS);
    let ramp = a * a + a * b + (b * b) / 3.0;
    (spec.grow + spec.decay) * ramp + (1.0 - spec.grow - spec.decay)
}
fn mean_sq((lo, hi): (f64, f64)) -> f64 {
    (lo * lo + lo * hi + hi * hi) / 3.0
}
fn mean((lo, hi): (f64, f64)) -> f64 {
    (lo + hi) / 2.0
}
/// The expected space-time volume of a type's core over a life.
pub fn core_volume(t: usize) -> f64 {
    let spec = &SYSTEM_TYPES[t];
    PI * mean_sq(spec.core) * mean(spec.life) * mean_area_share(spec)
}
fn node_volume(t: usize) -> f64 {
    let n = SYSTEM_TYPES[t].node;
    n.0 * n.0 * n.1
}
/// The diurnal factor for a type at an hour and season.
pub fn diurnal(t: usize, hour: f64, season: Season) -> f64 {
    let spec = &SYSTEM_TYPES[t];
    let (amp, peak) = match (season, spec.summer) {
        (Season::Summer, Some(s)) => s,
        _ => spec.other,
    };
    1.0 + amp * cos(((hour - peak) / 24.0) * 2.0 * PI)
}
fn max_diurnal(t: usize) -> f64 {
    let spec = &SYSTEM_TYPES[t];
    let mut m = 1.0 + spec.other.0;
    if let Some(s) = spec.summer {
        m = max(1.0 + s.0, m);
    }
    m
}
/// The widest a type's disc can reach at full growth.
pub fn max_radius(t: usize) -> f64 {
    let s = &SYSTEM_TYPES[t];
    s.core.1 * (1.0 + s.rings.iter().fold(0.0, |a, r| a + r.1)).sqrt() * shape_max(t)
}
/// The furthest a birth of `t` can sit from a system that touches a disc of `range`.
pub fn search_reach(t: usize, range: f64) -> f64 {
    let spec = &SYSTEM_TYPES[t];
    let cells = match cell_of(t) {
        Some(c) => spec.core.1 * shape_max(t) + 2.0 * SYSTEM_TYPES[c].core.1 * shape_max(c),
        None => 0.0,
    };
    max(max_radius(t), cells) + spec.speed * spec.life.1 + range
}

// ---- the calibration ----

/// The table's row as each worn word's target share (RAIN-HOURS, the ash's hours).
pub fn target_shares(table: &WeatherRows, season: Season, ash: f64) -> [f64; 8] {
    let row = table[season as usize].map(f64::from);
    let mut t =
        [row[6] / 100.0, row[4] / 100.0, row[5] / 100.0, 0.0, 0.0, row[3] / 100.0, row[2] / 100.0, row[1] / 100.0];
    if weather_table_for(climate::DESERT).is_some_and(|d| std::ptr::eq(table, d)) {
        t[SANDSTORM] = t[CLOUDY] * SAND_SHARE_OF_CLOUDY;
        t[CLOUDY] -= t[SANDSTORM];
    }
    let mut freed = 0.0;
    for w in [RAIN, THUNDER] {
        freed += t[w] * (1.0 - 0.5);
        t[w] *= 0.5;
    }
    const DRY: [usize; 4] = [CLOUDY, OVERCAST, FOG, SANDSTORM];
    let dry = row[0] / 100.0 + DRY.iter().fold(0.0, |s, &w| s + t[w]);
    if dry > 0.0 {
        for w in DRY {
            t[w] *= 1.0 + freed / dry;
        }
    }
    let sky = dry + freed;
    if ash > 0.0 && sky > 0.0 {
        t[ASHFALL] = min(ash, sky);
        for w in DRY {
            t[w] *= 1.0 - t[ASHFALL] / sky;
        }
    }
    t
}
/// The covering mean each worn word needs for its share.
pub fn cover_means(targets: &[f64; 8]) -> [f64; 8] {
    let mut mu = [0.0; 8];
    let mut free = 1.0;
    for w in 0..8 {
        let ratio = min(targets[w] / free, 0.999);
        mu[w] = if ratio > 0.0 { -log(1.0 - ratio) } else { 0.0 };
        free *= 1.0 - ratio;
    }
    mu
}
fn cell_mean(nu: f64, c: f64) -> f64 {
    nu * (1.0 - exp(-c))
}

type Rings = [Vec<(usize, f64)>; 8];
struct Flat {
    core: [f64; 8],
    rings: Rings,
}
fn solve_flat(targets: &[f64; 8]) -> Flat {
    let mu = cover_means(targets);
    let mut painters: [Vec<(usize, usize, f64)>; 8] = Default::default();
    let mut core = [0.0; 8];
    let mut rings: Rings = Default::default();
    for t in 0..8 {
        if SYSTEM_TYPES[t].parent.is_some() {
            continue;
        }
        let painted = painters[t].iter().fold(0.0, |s, &(pt, k, m)| s + m * rings[pt][k].1);
        if painted > mu[t] {
            for &(pt, k, _) in &painters[t] {
                rings[pt][k].1 *= mu[t] / painted;
            }
        }
        core[t] = max(0.0, mu[t] - painted);
        if let Some(cell) = cell_of(t) {
            let nu = core[t] + mu[cell];
            core[t] = nu;
            core[cell] = if nu > 0.0 { -log(1.0 - min(mu[cell] / nu, 0.999)) } else { 0.0 };
            rings[cell] = Vec::new();
        }
        rings[t] = SYSTEM_TYPES[t].rings.to_vec();
        if core[t] > 0.0 {
            for k in 0..rings[t].len() {
                painters[rings[t][k].0].push((t, k, core[t]));
            }
        }
    }
    Flat { core, rings }
}

/// A type's exposure over the day, in DAY_BINS bins.
pub fn exposure(t: usize, season: Season) -> Vec<f64> {
    let spec = &SYSTEM_TYPES[t];
    let mut ages = Vec::new();
    let mut a = 5.0;
    while a < spec.life.1 {
        let mut w = 0.0;
        for k in 0..32 {
            let l = spec.life.0 + ((f64::from(k) + 0.5) / 32.0) * (spec.life.1 - spec.life.0);
            if a < l {
                let r = radius_share(envelope(spec, a / l));
                w += r * r;
            }
        }
        ages.push((a, w));
        a += 10.0;
    }
    let total = ages.iter().fold(0.0, |s, &(_, w)| s + w);
    (0..DAY_BINS)
        .map(|i| {
            let hour = ((i as f64 + 0.5) * 24.0) / DAY_BINS as f64;
            ages.iter().fold(0.0, |s, &(a, w)| s + w * diurnal(t, hour - a / 60.0, season)) / total
        })
        .collect()
}
fn day_shares(flat: &Flat, ex: &[Vec<f64>; 8]) -> [f64; 8] {
    let mut shares = [0.0; 8];
    for i in 0..DAY_BINS {
        let mut mu = [0.0; 8];
        for t in 0..8 {
            if SYSTEM_TYPES[t].parent.is_some() {
                continue;
            }
            let m = flat.core[t] * ex[t][i];
            if let Some(cell) = cell_of(t) {
                let cells = cell_mean(m, flat.core[cell] * ex[cell][i]);
                mu[cell] += cells;
                mu[t] += m - cells;
            } else {
                mu[t] += m;
            }
            for &(word, share) in &flat.rings[t] {
                mu[word] += m * share;
            }
        }
        let mut free = 1.0;
        for w in 0..8 {
            shares[w] += (free * (1.0 - exp(-mu[w]))) / DAY_BINS as f64;
            free *= exp(-mu[w]);
        }
    }
    shares
}

/// A climate and season's birth law: each type's weight, and its rings as born there.
#[derive(Clone, Debug, PartialEq)]
pub struct BirthLaw {
    pub weight: [f64; 8],
    pub rings: [Rc<Vec<(usize, f64)>>; 8],
}

/// A born system: a lattice birth (a front or a lone system) or a front's cell.
#[derive(Debug)]
pub struct Born {
    pub ty: usize,
    pub id: String,
    pub born_x: f64,
    pub born_z: f64,
    pub born_at: f64,
    pub shape: Shape,
    pub core: f64,
    pub life: f64,
    pub rings: Rc<Vec<(usize, f64)>>,
    pub strength: Option<f64>,
    pub front: Option<Rc<Born>>,
    pub ox: f64,
    pub oz: f64,
    heads: [f64; 3],
}

/// A born system standing at a minute: its place, envelope, bands (outer radius, word; core out), its radius and
/// reach, a cell's clip (its front's core now), and its centre's distance from the asker.
#[derive(Clone, Debug)]
pub struct Standing {
    pub born: Rc<Born>,
    pub age: f64,
    pub env: f64,
    pub bands: Vec<(f64, usize)>,
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub reach: f64,
    pub clip: Option<(f64, f64, f64, Shape)>,
    pub d: f64,
}
impl Standing {
    pub fn ty(&self) -> usize {
        self.born.ty
    }
}

/// A span's systems: every birth alive in [t0, t1] near a disc, and each front's cells drawn when first near.
pub struct Span {
    pub x: f64,
    pub z: f64,
    pub t0: f64,
    pub t1: f64,
    pub range: f64,
    list: Vec<(Rc<Born>, f64, RefCell<Option<Option<Vec<Rc<Born>>>>>)>,
}

/// The map's worn word at a place.
#[derive(Clone, Debug)]
pub struct Worn {
    pub word: usize,
    pub intensity: f64,
    pub system: Option<Standing>,
    pub raw: usize,
    pub fall: WetFall,
    pub share: Option<f64>,
}
/// What falls at a place: the strongest wet band's intensity, each wet word's strongest, the cloud cover.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WetFall {
    pub intensity: f64,
    pub rain: f64,
    pub thunder: f64,
    pub snow: f64,
    pub cover: f64,
}
impl WetFall {
    /// As the air reads it.
    pub fn air(&self) -> Fall {
        Fall { intensity: self.intensity, snow: self.snow, snow_whole: false, cover: Some(self.cover) }
    }
}

/// The ground law a reader wears the map's words under (src/systems/weather/weatherSim.js mapGround): the word as it falls at field
/// (x, z) at a minute, and on the air's lane the snow share there (`air_share`, with `has_air`).
pub trait GroundLaw {
    fn word(&self, word: usize, x: f64, z: f64, minutes: f64) -> usize;
    fn has_air(&self) -> bool {
        false
    }
    fn air_share(&self, _x: f64, _z: f64, _fall: &Fall, _minutes: f64, _alt: Option<f64>) -> f64 {
        0.0
    }
}

/// A sky cell: one band of a system as a disc, how much it matters from the asker, and a wet band's nearest fall.
#[derive(Clone, Debug)]
pub struct SkyCell {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub word: usize,
    pub raw: usize,
    pub imp: f64,
    pub rank: usize,
    pub id: String,
    pub d: f64,
    pub shape: Shape,
    pub clip: Option<(f64, f64, f64, Shape)>,
    pub env: f64,
    pub near: Option<(f64, f64)>,
    pub fall: Option<f64>,
    pub snow: Option<f64>,
}

/// One forecast step.
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastStep {
    pub at: f64,
    pub word: usize,
    pub intensity: f64,
}
/// forecastAt's answer.
#[derive(Clone, Debug)]
pub struct Forecast {
    pub at: f64,
    pub now: Worn,
    pub steps: Vec<ForecastStep>,
    pub next: Option<(f64, usize)>,
}

/// The map over a land: its laws and births kept as the JS keeps them (pure, so keeping them changes nothing).
pub struct WeatherMap<'a> {
    pub land: &'a dyn Land,
    /// The sky's calendar, when the event clock maps onto a sky of its own (src/systems/skyCalendar.js).
    pub sky: Option<SkyLaw>,
    laws: RefCell<HashMap<(usize, usize, u64), Rc<BirthLaw>>>,
    exposures: RefCell<HashMap<(usize, usize), Rc<Vec<f64>>>>,
    ceilings: RefCell<Option<([f64; 8], [[f64; 4]; 8])>>,
    births: RefCell<HashMap<(usize, u64, u64, u64), Rc<Vec<Rc<Born>>>>>,
    cells: RefCell<HashMap<String, Rc<Vec<Rc<Born>>>>>,
}

fn table_of(c: Option<i64>) -> Option<&'static WeatherRows> {
    c.filter(|c| KNOWN.contains(c)).and_then(weather_table_for)
}
fn id_hash(id: &str) -> i32 {
    let mut h: i32 = 0x811c_9dc5u32 as i32;
    for u in id.encode_utf16() {
        h = (h ^ i32::from(u)).wrapping_mul(0x0100_0193);
    }
    h
}
/// A system's strength: its type's range placed by its id's own draw; 1 for a type with none.
pub fn system_strength(t: usize, id: &str) -> f64 {
    match strength_range(t) {
        Some((lo, hi)) => lo + (hi - lo) * seeded_first((id_hash(id) ^ STRENGTH_SEED) as u32),
        None => 1.0,
    }
}
fn poisson(mut lambda: f64, r: &mut SeededRng) -> f64 {
    let mut k = 0.0;
    while lambda > POISSON_CHUNK {
        k += poisson(POISSON_CHUNK, r);
        lambda -= POISSON_CHUNK;
    }
    let limit = exp(-lambda);
    let mut p = r.next_f64();
    while p > limit {
        k += 1.0;
        p *= r.next_f64();
    }
    k
}

fn value_noise(x: f64, z: f64, salt: f64) -> f64 {
    let (gx, gz) = (x.floor(), z.floor());
    let (fx, fz) = (x - gx, z - gz);
    let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = noise_at(gx, gz, salt);
    let b = noise_at(gx + 1.0, gz, salt);
    let c = noise_at(gx, gz + 1.0, salt);
    let d = noise_at(gx + 1.0, gz + 1.0, salt);
    (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sz
}
fn noise_at(i: f64, j: f64, salt: f64) -> f64 {
    seeded_first(
        (imul(i, 0x27d4_eb2d as f64) ^ imul(j, 0x1656_67b1 as f64) ^ imul(salt, 0x9e37_79b1u32 as f64) ^ WORLD_SEED)
            as u32,
    )
}
fn headings(x: f64, z: f64) -> [f64; 3] {
    let (nx, nz) = (x / WIND_SCALE_M, z / WIND_SCALE_M);
    let mut h = [0.0; 3];
    for (i, t) in WIND_TERMS.iter().enumerate() {
        h[i] = t.1 + t.2 * (value_noise(nx, nz, 11.0 + i as f64) - 0.5);
    }
    h
}
/// The wind at a place and minute, as shares of full speed.
pub fn wind_at(x: f64, z: f64, minutes: f64) -> (f64, f64) {
    let h = headings(x, z);
    let (mut vx, mut vz) = (0.0, 0.0);
    for (i, t) in WIND_TERMS.iter().enumerate() {
        let a = h[i] + t.3 * minutes;
        vx += t.0 * cos(a);
        vz += t.0 * sin(a);
    }
    (vx, vz)
}
fn path_with(h: &[f64; 3], from: f64, to: f64) -> (f64, f64) {
    let (mut dx, mut dz) = (0.0, 0.0);
    for (i, t) in WIND_TERMS.iter().enumerate() {
        let (share, turn) = (t.0, t.3);
        if turn == 0.0 {
            dx += share * cos(h[i]) * (to - from);
            dz += share * sin(h[i]) * (to - from);
            continue;
        }
        let (a0, a1) = (h[i] + turn * from, h[i] + turn * to);
        dx += (share * (sin(a1) - sin(a0))) / turn;
        dz += (share * (cos(a0) - cos(a1))) / turn;
    }
    (dx, dz)
}
/// How far a system born at (x, z) at minute t0 has ridden by minute t, in wind shares times minutes.
pub fn wind_path(x: f64, z: f64, t0: f64, t: f64) -> (f64, f64) {
    path_with(&headings(x, z), t0, t)
}
/// Where a born system stands at `minutes`, alive or not.
pub fn place_of(b: &Born, minutes: f64) -> (f64, f64) {
    let host = b.front.as_deref().unwrap_or(b);
    let speed = SYSTEM_TYPES[host.ty].speed;
    let p = path_with(&host.heads, host.born_at, minutes);
    (host.born_x + p.0 * speed + b.ox, host.born_z + p.1 * speed + b.oz)
}
fn outline_reach(b: &Born, core: f64) -> f64 {
    let mut area = 1.0;
    for r in b.rings.iter() {
        if r.1 > 0.0 {
            area += r.1;
        }
    }
    core * area.sqrt() * shape_bound(&b.shape)
}
/// A born system at `minutes` (systemAt), or none before its birth or after its death; `near` (x, z, range) none where
/// its outline misses that disc.
pub fn standing(b: &Rc<Born>, minutes: f64, near: Option<(f64, f64, f64)>) -> Option<Standing> {
    let age = minutes - b.born_at;
    if age < 0.0 || age >= b.life {
        return None;
    }
    let spec = &SYSTEM_TYPES[b.ty];
    let env = envelope(spec, age / b.life);
    let (x, z) = place_of(b, minutes);
    let core = b.core * radius_share(env);
    if let Some((x0, z0, range)) = near {
        if !(hypot(x - x0, z - z0) - outline_reach(b, core) <= range) {
            return None;
        }
    }
    let mut clip = None;
    if let Some(f) = &b.front {
        let f_age = minutes - f.born_at;
        if f_age < 0.0 || f_age >= f.life {
            return None;
        }
        let (fx, fz) = place_of(f, minutes);
        let f_core = f.core * radius_share(envelope(&SYSTEM_TYPES[f.ty], f_age / f.life));
        if hypot(x - fx, z - fz) >= f_core * shape_bound(&f.shape) + core * shape_bound(&b.shape) {
            return None;
        }
        clip = Some((fx, fz, f_core, f.shape));
    }
    let mut bands = vec![(core, b.ty)];
    let mut area = 1.0;
    for &(word, share) in b.rings.iter() {
        if !(share > 0.0) {
            continue;
        }
        area += share;
        bands.push((core * f64::sqrt(area), word));
    }
    let r = bands[bands.len() - 1].0;
    Some(Standing { born: b.clone(), age, env, bands, x, z, r, reach: r * shape_bound(&b.shape), clip, d: f64::NAN })
}
fn take_near(out: &mut Vec<Standing>, b: &Rc<Born>, x: f64, z: f64, range: f64, minutes: f64) {
    if let Some(mut s) = standing(b, minutes, Some((x, z, range))) {
        s.d = hypot(s.x - x, s.z - z);
        out.push(s);
    }
}
fn by_d(out: &mut [Standing]) {
    dfo_js::sort_by(out, |a, b| a.d - b.d);
}
/// A point's distance from a system in the system's own measure.
pub fn radial_of(s: &Standing, x: f64, z: f64) -> f64 {
    hypot(x - s.x, z - s.z) / shape_factor(Some(&s.born.shape), x - s.x, z - s.z)
}
/// The band over radial distance `d`, or none outside every band.
pub fn band_index_at(s: &Standing, d: f64) -> Option<usize> {
    if !(d < s.r) {
        return None;
    }
    s.bands.iter().position(|b| d < b.0)
}
/// The intensity at radial distance `d`.
pub fn band_intensity_at(s: &Standing, d: f64) -> f64 {
    let core = s.bands[0].0;
    let f = if core > 0.0 { min(1.0, d / core) } else { 1.0 };
    s.born.strength.unwrap_or(1.0) * s.env * (1.0 - (1.0 - EDGE_INTENSITY) * f * f)
}
/// The band's word and intensity at radial distance `d`.
pub fn band_at(s: &Standing, d: f64) -> Option<(usize, f64)> {
    band_index_at(s, d).map(|k| (s.bands[k].1, band_intensity_at(s, d)))
}
/// Whether (x, z) is within a system's clip.
pub fn inside_clip(s: &Standing, x: f64, z: f64) -> bool {
    match &s.clip {
        None => true,
        Some((cx, cz, cr, sh)) => hypot(cx - x, cz - z) / shape_factor(Some(sh), x - cx, z - cz) < *cr,
    }
}
/// A system's cloud cover at radial distance `rad`.
pub fn cover_at_radial(s: &Standing, rad: f64) -> f64 {
    if !(rad < s.r) {
        return 0.0;
    }
    let t = min(1.0, max(0.0, (rad / s.r - (1.0 - COVER_EDGE)) / COVER_EDGE));
    CLOUD_COVER[s.born.ty] * s.env * (1.0 - t * t * (3.0 - 2.0 * t))
}
/// What falls among systems at (x, z): fallAmong.
pub fn fall_among(systems: &[Standing], x: f64, z: f64) -> WetFall {
    let mut f = WetFall::default();
    for s in systems {
        let (dx, dz) = (x - s.x, z - s.z);
        if dx * dx + dz * dz >= s.reach * s.reach || !inside_clip(s, x, z) {
            continue;
        }
        let rad = radial_of(s, x, z);
        let Some(k) = band_index_at(s, rad) else { continue };
        let c = cover_at_radial(s, rad);
        if c > f.cover {
            f.cover = c;
        }
        let word = s.bands[k].1;
        if is_wet(word) {
            let i = band_intensity_at(s, rad);
            if i > f.intensity {
                f.intensity = i;
            }
            if word == SNOW {
                if i > f.snow {
                    f.snow = i;
                }
            } else if word == RAIN {
                if i > f.rain {
                    f.rain = i;
                }
            } else if i > f.thunder {
                f.thunder = i;
            }
        }
    }
    f
}
/// The worn word among systems at (x, z): `ground` the word law, or `air` the air's law (the snow share under a fall).
pub fn worn_among(
    systems: &[Standing],
    x: f64,
    z: f64,
    ground: Option<&dyn Fn(usize, f64, f64) -> usize>,
    air: Option<&dyn Fn(f64, f64, &Fall) -> f64>,
) -> Worn {
    let mut best: Option<(usize, f64, usize, usize)> = None; // word, intensity, system index, raw
    let mut f = WetFall::default();
    for (si, s) in systems.iter().enumerate() {
        let (dx, dz) = (x - s.x, z - s.z);
        if dx * dx + dz * dz >= s.reach * s.reach || !inside_clip(s, x, z) {
            continue;
        }
        let rad = radial_of(s, x, z);
        let Some((bw, bi)) = band_at(s, rad) else { continue };
        let c = cover_at_radial(s, rad);
        if c > f.cover {
            f.cover = c;
        }
        if is_wet(bw) {
            if bi > f.intensity {
                f.intensity = bi;
            }
            if bw == SNOW {
                if bi > f.snow {
                    f.snow = bi;
                }
            } else if bw == RAIN {
                if bi > f.rain {
                    f.rain = bi;
                }
            } else if bi > f.thunder {
                f.thunder = bi;
            }
        }
        let word = match (air, ground) {
            (None, Some(g)) => g(bw, x, z),
            _ => bw,
        };
        let better = match best {
            None => true,
            Some((w, i, _, _)) => (word < w && word < SUNNY) || (word == w && bi > i),
        };
        if better {
            best = Some((word, bi, si, bw));
        }
    }
    let Some((word, intensity, si, raw)) = best else {
        return Worn { word: SUNNY, intensity: 0.0, system: None, raw: SUNNY, fall: f, share: None };
    };
    let mut worn = Worn { word, intensity, system: Some(systems[si].clone()), raw, fall: f, share: None };
    if let Some(a) = air {
        if is_wet(raw) {
            let share = a(x, z, &f.air());
            worn.share = Some(share);
            worn.word = if share >= 0.5 {
                SNOW
            } else if raw == SNOW {
                RAIN
            } else {
                raw
            };
        }
    }
    worn
}
/// The sky's cells: every system's bands as nested discs, ranked by how much they matter from (x, z).
pub fn sky_cells(
    systems: &[Standing],
    x: f64,
    z: f64,
    ground: Option<&dyn Fn(usize, f64, f64) -> usize>,
) -> Vec<SkyCell> {
    let mut out = Vec::new();
    for s in systems {
        let d = radial_of(s, x, z);
        for &(r, raw) in &s.bands {
            let word = ground.map_or(raw, |g| g(raw, s.x, s.z));
            let imp = SKY_WEIGHT.get(word).copied().unwrap_or(0.5) * (if d <= r { 2.0 } else { r / d });
            let mut cell = SkyCell {
                x: s.x,
                z: s.z,
                r,
                word,
                raw,
                imp,
                rank: word,
                id: format!("{}:{}", s.born.id, word_name(raw)),
                d,
                shape: s.born.shape,
                clip: s.clip,
                env: s.env,
                near: None,
                fall: None,
                snow: None,
            };
            if is_wet(raw) {
                let k = if d > 0.0 { min(1.0, (r * 0.999) / d) } else { 0.0 };
                cell.near = Some((s.x + (x - s.x) * k, s.z + (z - s.z) * k));
                cell.fall = Some(band_at(s, min(d, r * 0.999)).map_or(0.0, |b| b.1));
            }
            out.push(cell);
        }
    }
    out
}
/// The wind of the storms drawing near (src/systems/wind/wind.js VIOLENCE's scale).
pub fn approach_at(systems: &[Standing], x: f64, z: f64) -> f64 {
    let mut best = 0.0;
    for s in systems {
        let gap = max(0.0, hypot(s.x - x, s.z - z) - s.r * shape_factor(Some(&s.born.shape), x - s.x, z - s.z));
        if gap >= APPROACH_M {
            continue;
        }
        let v = VIOLENCE[s.born.ty] * s.env * (1.0 - gap / APPROACH_M);
        if v > best {
            best = v;
        }
    }
    best
}

impl<'a> WeatherMap<'a> {
    pub fn new(land: &'a dyn Land, sky: Option<SkyLaw>) -> Self {
        WeatherMap {
            land,
            sky,
            laws: RefCell::default(),
            exposures: RefCell::default(),
            ceilings: RefCell::default(),
            births: RefCell::default(),
            cells: RefCell::default(),
        }
    }
    /// src/systems/skyCalendar.js skyMinuteOfEvent.
    pub fn sky_minute(&self, m: f64) -> f64 {
        match &self.sky {
            Some(l) if m.is_finite() => sky_of_event(l, m),
            _ => m,
        }
    }
    fn season_at(&self, sky: f64) -> Season {
        season_value(&date_from_classic_minutes(sky))
    }
    fn exposure(&self, t: usize, season: Season) -> Rc<Vec<f64>> {
        let key = (t, season as usize);
        if let Some(e) = self.exposures.borrow().get(&key) {
            return e.clone();
        }
        let e = Rc::new(exposure(t, season));
        self.exposures.borrow_mut().insert(key, e.clone());
        e
    }
    /// The birth law for a climate and season (and the place's ash), or none for a climate with no table.
    pub fn birth_law(&self, c: Option<i64>, season: Season, ash: f64) -> Option<Rc<BirthLaw>> {
        let table = table_of(c)?;
        let ash_key = if ash > 0.0 { ash } else { 0.0 };
        let key = (table as *const WeatherRows as usize, season as usize, ash_key.to_bits());
        if let Some(l) = self.laws.borrow().get(&key) {
            return Some(l.clone());
        }
        let targets = target_shares(table, season, ash);
        let ex: [Vec<f64>; 8] = std::array::from_fn(|t| self.exposure(t, season).to_vec());
        let mut aim = targets;
        let mut flat = solve_flat(&aim);
        for _ in 0..40 {
            let got = day_shares(&flat, &ex);
            let mut worst: f64 = 0.0;
            for w in 0..8 {
                let err = targets[w] - got[w];
                worst = max(worst, err.abs());
                aim[w] = max(0.0, aim[w] + err);
            }
            if worst < 1e-6 {
                break;
            }
            flat = solve_flat(&aim);
        }
        let weight = std::array::from_fn(|t| {
            flat.core[t] * (if SYSTEM_TYPES[t].parent.is_some() { 1.0 } else { node_volume(t) }) / core_volume(t)
        });
        let rings = std::array::from_fn(|t| Rc::new(flat.rings[t].clone()));
        let law = Rc::new(BirthLaw { weight, rings });
        self.laws.borrow_mut().insert(key, law.clone());
        Some(law)
    }
    fn ceilings(&self) -> ([f64; 8], [[f64; 4]; 8]) {
        if let Some(c) = *self.ceilings.borrow() {
            return c;
        }
        let seasons = [Season::Fall, Season::Spring, Season::Summer, Season::Winter];
        let raise_to = |into: &mut [f64; 8], s: Season| {
            for c in KNOWN {
                if let Some(l) = self.birth_law(Some(c), s, 0.0) {
                    for t in 0..8 {
                        into[t] = max(into[t], l.weight[t]);
                    }
                }
            }
        };
        let raise_to_ash = |into: &mut [f64; 8], s: Season| {
            for (c, ash) in ASH_COUNTRY {
                if let Some(l) = self.birth_law(Some(c), s, ash) {
                    for t in 0..8 {
                        if l.weight[t] > into[t] * (1.0 + ASH_CEILING_SLACK) {
                            into[t] = l.weight[t];
                        }
                    }
                }
            }
        };
        let mut c = [0.0; 8];
        for s in seasons {
            raise_to(&mut c, s);
        }
        for s in seasons {
            raise_to_ash(&mut c, s);
        }
        for t in 0..8 {
            c[t] *= max_diurnal(t);
        }
        let mut sc = [[0.0; 4]; 8];
        for s in seasons {
            let mut z = [0.0; 8];
            raise_to(&mut z, s);
            raise_to_ash(&mut z, s);
            for t in 0..8 {
                let spec = &SYSTEM_TYPES[t];
                let amp = match (s, spec.summer) {
                    (Season::Summer, Some(v)) => v.0,
                    _ => spec.other.0,
                };
                sc[t][s as usize] = z[t] * (1.0 + amp.abs());
            }
        }
        *self.ceilings.borrow_mut() = Some((c, sc));
        (c, sc)
    }
    /// Every type's ceiling (typeCeilings).
    pub fn type_ceilings(&self) -> [f64; 8] {
        self.ceilings().0
    }
    /// Each type's ceiling in a season (seasonCeilings), by Season's number.
    pub fn season_ceilings(&self) -> [[f64; 4]; 8] {
        self.ceilings().1
    }
    fn climate_of_field(&self, x: f64, z: f64) -> Option<i64> {
        let p = pixel_of_field(x, z);
        if p.0 < 0.0 || p.1 < 0.0 || p.0 >= MAX_MAP_PIXEL_X || p.1 >= MAX_MAP_PIXEL_Y {
            let pi = px_i(p);
            if let Some(c) = self.land.climate_at(pi.0, pi.1) {
                if c >= 0 {
                    return Some(c);
                }
            }
        }
        let cx = min(MAX_MAP_PIXEL_X - 1.0, max(0.0, p.0));
        let cy = min(MAX_MAP_PIXEL_Y - 1.0, max(0.0, p.1));
        self.land.climate_at(cx as i64, cy as i64)
    }
    fn law_at(&self, x: f64, z: f64, season: Season) -> Option<Rc<BirthLaw>> {
        let c = self.climate_of_field(x, z);
        let ash = if c == Some(climate::MOUNTAIN) {
            let p = px_i(pixel_of_field(x, z));
            ash_at_pixel(self.land, p.0, p.1)
        } else {
            0.0
        };
        self.birth_law(c, season, ash)
    }
    /// The births of type `t` in node (gx, gz, gt) of its lattice.
    pub fn births_in(&self, t: usize, gx: f64, gz: f64, gt: f64) -> Rc<Vec<Rc<Born>>> {
        let key = (t, gx.to_bits(), gz.to_bits(), gt.to_bits());
        if let Some(b) = self.births.borrow().get(&key) {
            return b.clone();
        }
        let out = Rc::new(self.draw_births(t, gx, gz, gt));
        let mut memo = self.births.borrow_mut();
        if memo.len() >= 40000 {
            memo.clear();
        }
        memo.insert(key, out.clone());
        out
    }
    fn draw_births(&self, t: usize, gx: f64, gz: f64, gt: f64) -> Vec<Rc<Born>> {
        let ceiling = self.type_ceilings()[t];
        let spec = &SYSTEM_TYPES[t];
        if !(ceiling > 0.0) || spec.parent.is_some() {
            return Vec::new();
        }
        let seed = imul(gx, 73_856_093.0)
            ^ imul(gz, 19_349_663.0)
            ^ imul(gt, 83_492_791.0)
            ^ imul(spec.salt, 2_971_215_073.0)
            ^ WORLD_SEED;
        let mut r = SeededRng::new(seed as u32);
        let n = poisson(ceiling, &mut r);
        let (node_m, node_min) = spec.node;
        let mut out = Vec::new();
        let mut i = 0.0;
        while i < n {
            let born_x = (gx + r.next_f64()) * node_m;
            let born_z = (gz + r.next_f64()) * node_m;
            let born_at = (gt + r.next_f64()) * node_min;
            let (keep, rc, rl) = (r.next_f64(), r.next_f64(), r.next_f64());
            let u: [f64; 6] = std::array::from_fn(|_| r.next_f64());
            let sky_born = self.sky_minute(born_at);
            let season = self.season_at(sky_born);
            let law = self.law_at(born_x, born_z, season);
            let hour = (((sky_born % 1440.0) + 1440.0) % 1440.0) / 60.0;
            let idx = i;
            i += 1.0;
            let Some(law) = law else { continue };
            if keep * ceiling >= law.weight[t] * diurnal(t, hour, season) {
                continue;
            }
            let id = format!(
                "{}:{}:{}:{}:{}",
                PRIORITY[t],
                crate::js::num_str(gx),
                crate::js::num_str(gz),
                crate::js::num_str(gt),
                crate::js::num_str(idx)
            );
            out.push(Rc::new(Born {
                ty: t,
                strength: Some(system_strength(t, &id)),
                id,
                born_x,
                born_z,
                born_at,
                shape: shape_of(t, u),
                core: spec.core.0 + rc * (spec.core.1 - spec.core.0),
                life: spec.life.0 + rl * (spec.life.1 - spec.life.0),
                rings: law.rings[t].clone(),
                front: None,
                ox: 0.0,
                oz: 0.0,
                heads: headings(born_x, born_z),
            }));
        }
        out
    }
    /// The cells a front throws over its life.
    pub fn cells_of(&self, front: &Rc<Born>) -> Rc<Vec<Rc<Born>>> {
        if cell_of(front.ty).is_none() {
            return Rc::new(Vec::new());
        }
        if let Some(c) = self.cells.borrow().get(&front.id) {
            return c.clone();
        }
        let out = Rc::new(self.draw_cells(front));
        let mut memo = self.cells.borrow_mut();
        if memo.len() >= 40000 {
            memo.clear();
        }
        memo.insert(front.id.clone(), out.clone());
        out
    }
    fn draw_cells(&self, front: &Rc<Born>) -> Vec<Rc<Born>> {
        let Some(t) = cell_of(front.ty) else { return Vec::new() };
        let ceiling = self.type_ceilings()[t];
        if !(ceiling > 0.0) {
            return Vec::new();
        }
        let (fspec, spec) = (&SYSTEM_TYPES[front.ty], &SYSTEM_TYPES[t]);
        let mut r = SeededRng::new((id_hash(&front.id) ^ imul(spec.salt, 2_971_215_073.0) ^ WORLD_SEED) as u32);
        let reach = front.core * shape_bound(&front.shape) + spec.core.1 * shape_max(t);
        let lead = spec.life.1;
        let n = poisson(ceiling * PI * reach * reach * (lead + front.life), &mut r);
        let season_ceil = self.season_ceilings()[t];
        let mut out = Vec::new();
        let mut i = 0.0;
        while i < n {
            let born_at = front.born_at - lead + r.next_f64() * (lead + front.life);
            let rad = reach * r.next_f64().sqrt();
            let ang = r.next_f64() * PI * 2.0;
            let (keep, rc, rl) = (r.next_f64(), r.next_f64(), r.next_f64());
            let u: [f64; 6] = std::array::from_fn(|_| r.next_f64());
            let idx = i;
            i += 1.0;
            let sky_born = self.sky_minute(born_at);
            let season = self.season_at(sky_born);
            if keep * ceiling >= season_ceil[season as usize] {
                continue;
            }
            let (ox, oz) = (rad * cos(ang), rad * sin(ang));
            let p = path_with(&front.heads, front.born_at, born_at);
            let born_x = front.born_x + p.0 * fspec.speed + ox;
            let born_z = front.born_z + p.1 * fspec.speed + oz;
            let law = self.law_at(born_x, born_z, season);
            let hour = (((sky_born % 1440.0) + 1440.0) % 1440.0) / 60.0;
            let Some(law) = law else { continue };
            if keep * ceiling >= law.weight[t] * diurnal(t, hour, season) {
                continue;
            }
            out.push(Rc::new(Born {
                ty: t,
                id: format!("{}/{}", front.id, crate::js::num_str(idx)),
                born_x,
                born_z,
                born_at,
                shape: shape_of(t, u),
                core: spec.core.0 + rc * (spec.core.1 - spec.core.0),
                life: spec.life.0 + rl * (spec.life.1 - spec.life.0),
                rings: law.rings[t].clone(),
                strength: None,
                front: Some(front.clone()),
                ox,
                oz,
                heads: [0.0; 3],
            }));
        }
        out
    }
    fn lattice(&self, t: usize, x: f64, z: f64, t0: f64, t1: f64, range: f64, mut each: impl FnMut(&Rc<Born>)) {
        let spec = &SYSTEM_TYPES[t];
        let reach = search_reach(t, range);
        let (node_m, node_min) = spec.node;
        let (gx0, gx1) = (((x - reach) / node_m).floor(), ((x + reach) / node_m).floor());
        let (gz0, gz1) = (((z - reach) / node_m).floor(), ((z + reach) / node_m).floor());
        let (gt0, gt1) = (((t0 - spec.life.1) / node_min).floor(), (t1 / node_min).floor());
        let mut gt = gt0;
        while gt <= gt1 {
            let mut gx = gx0;
            while gx <= gx1 {
                let mut gz = gz0;
                while gz <= gz1 {
                    for b in self.births_in(t, gx, gz, gt).iter() {
                        each(b);
                    }
                    gz += 1.0;
                }
                gx += 1.0;
            }
            gt += 1.0;
        }
    }
    /// Every system alive at `minutes` whose disc may come within `range` of (x, z), nearest first. `types` the
    /// front types asked (PRIORITY's indices).
    pub fn systems_near(&self, x: f64, z: f64, minutes: f64, range: f64, types: &[usize]) -> Vec<Standing> {
        let mut out = Vec::new();
        for &t in types {
            if SYSTEM_TYPES[t].parent.is_some() {
                continue;
            }
            let cell = cell_of(t);
            self.lattice(t, x, z, minutes, minutes, range, |b| {
                take_near(&mut out, b, x, z, range, minutes);
                let Some(c) = cell else { return };
                if minutes < b.born_at || minutes >= b.born_at + b.life {
                    return;
                }
                let p = place_of(b, minutes);
                if hypot(p.0 - x, p.1 - z)
                    - (b.core * shape_bound(&b.shape) + 2.0 * SYSTEM_TYPES[c].core.1 * shape_max(c))
                    > range
                {
                    return;
                }
                for cb in self.cells_of(b).iter() {
                    take_near(&mut out, cb, x, z, range, minutes);
                }
            });
        }
        by_d(&mut out);
        out
    }
    /// The systems near a disc over [t0, t1], to be read at any minute of it (systemsAmong).
    pub fn systems_span(&self, x: f64, z: f64, t0: f64, t1: f64, range: f64, types: &[usize]) -> Span {
        let mut list = Vec::new();
        for &t in types {
            if SYSTEM_TYPES[t].parent.is_some() {
                continue;
            }
            let cell = cell_of(t);
            let cell_reach = cell.map_or(0.0, |c| 2.0 * SYSTEM_TYPES[c].core.1 * shape_max(c));
            self.lattice(t, x, z, t0, t1, range, |b| {
                if b.born_at > t1 || b.born_at + b.life <= t0 {
                    return;
                }
                list.push((b.clone(), cell_reach, RefCell::new(if cell.is_some() { Some(None) } else { None })));
            });
        }
        Span { x, z, t0, t1, range, list }
    }
    /// A span's systems at `minutes`.
    pub fn systems_among(&self, span: &Span, minutes: f64) -> Vec<Standing> {
        let (x, z, range) = (span.x, span.z, span.range);
        let mut out = Vec::new();
        for (b, cell_reach, cells) in &span.list {
            take_near(&mut out, b, x, z, range, minutes);
            if cells.borrow().is_none() || minutes < b.born_at || minutes >= b.born_at + b.life {
                continue;
            }
            let p = place_of(b, minutes);
            if hypot(p.0 - x, p.1 - z) - (b.core * shape_bound(&b.shape) + cell_reach) > range {
                continue;
            }
            let mut slot = cells.borrow_mut();
            let drawn = slot.as_mut().map(|o| {
                o.get_or_insert_with(|| {
                    self.cells_of(b)
                        .iter()
                        .filter(|c| c.born_at <= span.t1 && c.born_at + c.life > span.t0)
                        .cloned()
                        .collect()
                })
                .clone()
            });
            drop(slot);
            for c in drawn.unwrap_or_default() {
                take_near(&mut out, &c, x, z, range, minutes);
            }
        }
        by_d(&mut out);
        out
    }
    fn weather_of(
        &self,
        x: f64,
        z: f64,
        minutes: f64,
        span: Option<&Span>,
        ground: Option<&dyn GroundLaw>,
        alt: Option<f64>,
    ) -> Worn {
        let systems = match span {
            Some(s) => self.systems_among(s, minutes),
            None => self.systems_near(x, z, minutes, 0.0, &[0, 1, 2, 3, 4, 5, 6, 7]),
        };
        let word_law = ground.map(|g| move |w: usize, gx: f64, gz: f64| g.word(w, gx, gz, minutes));
        let air_law = ground
            .filter(|g| g.has_air())
            .map(|g| move |ax: f64, az: f64, f: &Fall| g.air_share(ax, az, f, minutes, alt));
        worn_among(
            &systems,
            x,
            z,
            word_law.as_ref().map(|f| f as &dyn Fn(usize, f64, f64) -> usize),
            air_law.as_ref().map(|f| f as &dyn Fn(f64, f64, &Fall) -> f64),
        )
    }
    /// The weather at a place and a minute.
    pub fn weather_at(&self, x: f64, z: f64, minutes: f64, ground: Option<&dyn GroundLaw>, alt: Option<f64>) -> Worn {
        self.weather_of(x, z, minutes, None, ground, alt)
    }
    /// One walk of the map serving weatherAt at any whole minute of [first, last].
    pub fn weather_span(&self, x: f64, z: f64, first: f64, last: f64) -> Span {
        self.systems_span(x, z, first - 1.0, if last >= first { last } else { first }, 0.0, &[0, 1, 2, 3, 4, 5, 6, 7])
    }
    /// weatherAt's answer at `minutes` from a span.
    pub fn weather_among(&self, span: &Span, minutes: f64, ground: Option<&dyn GroundLaw>, alt: Option<f64>) -> Worn {
        let held = crate::js::is_integer(minutes) && minutes >= span.t0 + 1.0 && minutes <= span.t1;
        self.weather_of(span.x, span.z, minutes, held.then_some(span), ground, alt)
    }
    /// The forecast: the weather every `step` minutes for `hours`, and the first minute it becomes something else.
    #[allow(clippy::too_many_arguments)]
    pub fn forecast_at(
        &self,
        x: f64,
        z: f64,
        minutes: f64,
        hours: f64,
        step: f64,
        ground: Option<&dyn GroundLaw>,
        alt: Option<f64>,
        span: Option<&Span>,
    ) -> Forecast {
        let read = |at: f64| match span {
            Some(s) => self.weather_among(s, at, ground, alt),
            None => self.weather_at(x, z, at, ground, alt),
        };
        let now = read(minutes);
        let mut steps = Vec::new();
        let mut next = None;
        let mut at = minutes + step;
        while at <= minutes + hours * 60.0 {
            let w = read(at);
            steps.push(ForecastStep { at, word: w.word, intensity: w.intensity });
            if next.is_none() && w.word != now.word {
                next = Some((at, w.word));
            }
            // JS never ends when a step makes no progress (zero, negative, or lost to rounding).
            if !(at + step > at) {
                break;
            }
            at += step;
        }
        Forecast { at: minutes, now, steps, next }
    }
}
