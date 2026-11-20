//! src/world/imperialFabric.js: the Imperial City's own streets and buildings. Each neighbourhood (a hood) lays a frame of
//! streets; each block between them its plots, court, back ranges, yard walls, sheds, wells and dead ends; each cell
//! gathers the plots near it, and then its stairs up onto the roofs and its bridges between them. Pure in the city's
//! metres; the caches only save work (their order never changes a result).

// The JS's own tests kept as written: `!(a < b)` is true for NaN, `x % n == 0` reads as the JS's.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_clamp
)]

use super::imperial::{polar, IMPERIAL_CELLS};
use super::imperial_city::m as I;
use super::imperial_city::{
    compound_gate_at, district_heart, hy, imperial_bearing, imperial_cell, imperial_district_at, imperial_geo,
    imperial_land, imperial_road_at, imperial_roads_near, max_of, min_of, point_seg, rect_point, rect_radii, seg_rect,
    university_gates, university_hall_at, university_tower_at, Cell, District, IMPERIAL_SECTORS, P2,
};
use super::js::{atan2, cos, round, sin, PI};
use super::meshkit::Tex;
use super::mournhold::BLOCK_M;
use super::paint::art;
use super::shapes::cap_art;
use crate::dungeon::hash32;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
const SALT: u32 = 0x1c12;

// src/player/motor.js
pub const JUMP_SPEED: f64 = 4.5;
pub const GRAVITY: f64 = 20.0;
pub const CAPSULE_RADIUS: f64 = 0.35;
pub const JUMP_RISE: f64 = (JUMP_SPEED * JUMP_SPEED) / (2.0 * GRAVITY);

pub const ROOF_STEP: f64 = 1.6;
pub const STOREY: f64 = 3.2;
pub const BAY: f64 = 1.6;
pub const ALLEY: f64 = 3.2;
pub const LEDGE_Y: f64 = 2.6;
pub const PARAPET: f64 = 0.9;

/// STAIR: the stairs up a front wall onto its roof.
pub mod stair {
    pub const RISE: f64 = 0.18;
    pub const TREAD: f64 = 0.3;
    pub const WIDTH: f64 = 1.4;
    pub const WALL: f64 = 0.3;
    pub const RAIL: f64 = super::PARAPET;
    pub const FLIGHT: f64 = 16.0;
    pub const LANDING: f64 = 1.2;
    pub const HEAD: f64 = 1.8;
    pub const END: f64 = 0.6;
    pub const INTO: f64 = 0.25;
    pub const TOL: f64 = 0.2;
    pub const STREET: f64 = 5.0;
    pub const MARGIN: f64 = 0.9;
    pub const ROOF: f64 = 3.0;
    pub const PITCH: f64 = 40.0;
    pub const WAIST: f64 = 0.5;
    pub const PIER: f64 = 0.6;
    pub const CLEAR: f64 = 3.0;
}
pub const STAIR_DEPTH: f64 = stair::WIDTH + stair::WALL;

pub const YARD_WALL_H: f64 = 1.8;
pub const YARD_WALL_T: f64 = 0.4;
pub const SHED_H: f64 = 2.4;
pub const SHED_W: f64 = 4.0;
const BACK_MIN: f64 = 30.0;
const BACK_GAP: f64 = 9.0;
const BACK_LEN: f64 = 24.0;
const BACK_LANE: f64 = 5.0;
pub const WELL_R: f64 = 0.9;
pub const WELL_H: f64 = 0.9;
pub const WELL_ROOF_H: f64 = 2.8;
pub const WELL_EAVE: f64 = 0.5;
pub const WELL_RIDGE: f64 = 0.9;
pub const SQUARE_FOUNTAIN_R: f64 = 3.2;
pub const SQUARE_FOUNTAIN_H: f64 = 3.6;
pub const PAVEMENT_W: f64 = 2.2;
pub const PAVEMENT_H: f64 = 0.15;
pub const STATUE_PLINTH: f64 = 3.2;
pub const STATUE_PLINTH_H: f64 = 2.2;
pub const STATUE_FIGURE: f64 = 5.4;
const BRIDGE_W: f64 = 2.4;
const MARGIN: f64 = 24.0;
const BUCKET: f64 = 8.0;

/// GROUND: what a point of a cell's ground is.
pub mod ground {
    pub const NONE: u8 = 0;
    pub const BUILDING: u8 = 1;
    pub const COURT: u8 = 2;
    pub const SQUARE: u8 = 3;
    pub const PARK: u8 = 4;
    pub const CANAL: u8 = 5;
    pub const STREET: u8 = 6;
    pub const PATH: u8 = 7;
    pub const STAIR: u8 = 8;
    pub const WALL: u8 = 9;
    pub const STATUE: u8 = 10;
    pub const UNDER: u8 = 11;
}
use ground as G;

pub type Quad = [P2; 4];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Grid,
    Polar,
    Park,
    Axial,
    Organic,
    Docks,
}

/// A district's style (IMPERIAL_STYLES).
pub struct Style {
    pub frame: Kind,
    pub p: [f64; 2],
    pub q: [f64; 2],
    /// [width, weight]
    pub streets: &'static [[f64; 2]],
    pub depth: [f64; 2],
    pub front: [f64; 2],
    pub k: [f64; 2],
    pub gable: f64,
    pub pitch: f64,
    pub walls: &'static [Tex],
    pub ground: [Tex; 2],
    pub roof: Tex,
    pub square: u32,
    /// Its courts gardens (court: 'garden'), not yards.
    pub garden: bool,
}

const OCHRE: Tex = cap_art(art::FACADE_OCHRE);
const BRICK: Tex = cap_art(art::FACADE_BRICK);
const WHITE: Tex = cap_art(art::FACADE_WHITE);
const FSTONE: Tex = cap_art(art::FACADE_STONE);
const FTIMBER: Tex = cap_art(art::FACADE_TIMBER);
const SHOP: Tex = cap_art(art::GROUND_SHOP);
const ARCADE: Tex = cap_art(art::GROUND_ARCADE);
const TERRACOTTA: Tex = cap_art(art::TERRACOTTA);
const BLUE_SLATE: Tex = cap_art(art::BLUE_SLATE);
pub const ROOF: Tex = cap_art(art::ROOF);

static MARKET: Style = Style {
    frame: Kind::Grid,
    p: [40.0, 56.0],
    q: [40.0, 56.0],
    streets: &[[7.0, 5.0], [ALLEY, 3.0], [10.0, 1.0]],
    depth: [9.0, 12.0],
    front: [5.0, 8.5],
    k: [4.0, 8.0],
    gable: 0.55,
    pitch: 32.0,
    walls: &[OCHRE, BRICK, WHITE],
    ground: [ARCADE, SHOP],
    roof: TERRACOTTA,
    square: 7,
    garden: false,
};
static ARENA: Style = Style {
    frame: Kind::Polar,
    p: [44.0, 64.0],
    q: [52.0, 70.0],
    streets: &[[7.0, 4.0], [ALLEY, 2.0], [11.0, 1.0]],
    depth: [10.0, 13.0],
    front: [6.0, 10.0],
    k: [3.0, 7.0],
    gable: 0.7,
    pitch: 30.0,
    walls: &[FTIMBER, BRICK, OCHRE],
    ground: [SHOP, SHOP],
    roof: TERRACOTTA,
    square: 0,
    garden: false,
};
static ARBORETUM: Style = Style {
    frame: Kind::Park,
    p: [70.0, 90.0],
    q: [70.0, 90.0],
    streets: &[[6.0, 1.0]],
    depth: [12.0, 16.0],
    front: [10.0, 16.0],
    k: [3.0, 5.0],
    gable: 0.3,
    pitch: 28.0,
    walls: &[WHITE, FSTONE],
    ground: [ARCADE, ARCADE],
    roof: BLUE_SLATE,
    square: 0,
    garden: true,
};
static TEMPLE: Style = Style {
    frame: Kind::Axial,
    p: [76.0, 104.0],
    q: [44.0, 58.0],
    streets: &[[8.0, 5.0], [ALLEY, 2.0], [12.0, 2.0]],
    depth: [11.0, 14.0],
    front: [7.0, 11.0],
    k: [5.0, 10.0],
    gable: 0.4,
    pitch: 34.0,
    walls: &[FSTONE, WHITE],
    ground: [ARCADE, ARCADE],
    roof: ROOF,
    square: 4,
    garden: false,
};
static TALOS: Style = Style {
    frame: Kind::Polar,
    p: [48.0, 62.0],
    q: [58.0, 74.0],
    streets: &[[9.0, 4.0], [ALLEY, 1.0], [13.0, 2.0]],
    depth: [11.0, 13.0],
    front: [7.0, 10.0],
    k: [6.0, 8.0],
    gable: 0.25,
    pitch: 30.0,
    walls: &[FSTONE, FSTONE, WHITE],
    ground: [SHOP, ARCADE],
    roof: ROOF,
    square: 0,
    garden: false,
};
static ELVEN: Style = Style {
    frame: Kind::Organic,
    p: [56.0, 78.0],
    q: [56.0, 78.0],
    streets: &[[5.0, 4.0], [ALLEY, 3.0], [8.0, 1.0], [10.0, 1.0]],
    depth: [9.0, 12.0],
    front: [6.0, 11.0],
    k: [3.0, 6.0],
    gable: 0.5,
    pitch: 36.0,
    walls: &[WHITE, FSTONE],
    ground: [ARCADE, SHOP],
    roof: BLUE_SLATE,
    square: 0,
    garden: true,
};
static WATERFRONT: Style = Style {
    frame: Kind::Docks,
    p: [64.0, 84.0],
    q: [24.0, 30.0],
    streets: &[[10.0, 4.0], [ALLEY, 2.0], [8.0, 2.0], [14.0, 1.0]],
    depth: [12.0, 14.0],
    front: [12.0, 20.0],
    k: [3.0, 5.0],
    gable: 0.85,
    pitch: 26.0,
    walls: &[FTIMBER, BRICK],
    ground: [SHOP, SHOP],
    roof: ROOF,
    square: 0,
    garden: false,
};
static UNIVERSITY: Style = Style {
    frame: Kind::Grid,
    p: [60.0, 76.0],
    q: [60.0, 76.0],
    streets: &[[10.0, 3.0], [ALLEY, 1.0], [8.0, 1.0]],
    depth: [11.0, 14.0],
    front: [8.0, 13.0],
    k: [5.0, 9.0],
    gable: 0.35,
    pitch: 34.0,
    walls: &[FSTONE, WHITE],
    ground: [ARCADE, ARCADE],
    roof: BLUE_SLATE,
    square: 5,
    garden: true,
};

pub fn style_of(d: District) -> Option<&'static Style> {
    Some(match d {
        District::Market => &MARKET,
        District::Arena => &ARENA,
        District::Arboretum => &ARBORETUM,
        District::Temple => &TEMPLE,
        District::Talos => &TALOS,
        District::Elven => &ELVEN,
        District::Waterfront => &WATERFRONT,
        District::University => &UNIVERSITY,
        _ => return None,
    })
}

pub const HOOD_RINGS: [f64; 6] = [2300.0, 3450.0, 4050.0, 5150.0, 5750.0, 6900.0];
pub const HEART_RING: i64 = 2;
const DOCK_RINGS: [f64; 3] = [6900.0, 7500.0, 8100.0];
const UNIVERSITY_HOOD: i64 = 7;

/// JS `n >>> 0` of an integer.
fn u(n: i64) -> u32 {
    n as u32
}

fn u01(k: &[u32]) -> f64 {
    let mut v = Vec::with_capacity(k.len() + 1);
    v.push(SALT);
    v.extend_from_slice(k);
    hash32(&v) as f64 / 4294967296.0
}

fn span(lo: f64, hi: f64, k: &[u32]) -> f64 {
    lo + (hi - lo) * u01(k)
}

fn weighted(list: &[[f64; 2]], k: &[u32]) -> f64 {
    let total = list.iter().fold(0.0, |a, e| a + e[1]);
    let mut t = u01(k) * total;
    for &[v, w] in list {
        if t < w {
            return v;
        }
        t -= w;
    }
    list[list.len() - 1][0]
}

/// A neighbourhood: its frame of streets and its picks.
pub struct Hood {
    pub key: u32,
    pub district: District,
    pub ring: i64,
    pub half: i64,
    pub heart: bool,
    pub style: &'static Style,
    pub kind: Kind,
    pub centre: P2,
    pub turn: f64,
    pub p: [f64; 2],
    pub q: [f64; 2],
    pub k: [f64; 2],
    pub polar_r0: f64,
    pub spokes: f64,
    pub spoke0: f64,
    pub warp: f64,
    pub warp_l: f64,
    pub gable: f64,
    pub seed: u32,
}

thread_local! {
    static HOODS: RefCell<HashMap<u32, Rc<Hood>>> = RefCell::new(HashMap::new());
    static BLOCKS: RefCell<HashMap<(u32, i64, i64), Rc<Block>>> = RefCell::new(HashMap::new());
    static CLEAR: RefCell<HashMap<(i32, i32), Rc<ClearTest>>> = RefCell::new(HashMap::new());
    static CELLS: RefCell<HashMap<(i32, i32), Rc<CellLayout>>> = RefCell::new(HashMap::new());
}

/// shortcut: a cache past this many entries is dropped whole (they are pure), not trimmed oldest-first like the JS's
/// LRU.
const CACHE_KEEP: usize = 8192;

fn cached<K: std::hash::Hash + Eq + Copy, V>(
    map: &'static std::thread::LocalKey<RefCell<HashMap<K, Rc<V>>>>,
    k: K,
    make: impl FnOnce() -> V,
) -> Rc<V> {
    if let Some(v) = map.with(|m| m.borrow().get(&k).cloned()) {
        return v;
    }
    let v = Rc::new(make());
    map.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > CACHE_KEEP {
            m.clear();
        }
        m.insert(k, v.clone());
    });
    v
}

/// hoodAt: the neighbourhood a point stands in, or None (no fabric there).
pub fn hood_at(x: f64, z: f64) -> Option<Rc<Hood>> {
    let d = imperial_district_at(x, z)?;
    let style = style_of(d)?;
    let r = hy(x, z);
    let b = imperial_bearing(x, z);
    let (di, ring, half);
    if d == District::University {
        (di, ring, half) = (UNIVERSITY_HOOD, 0, 0);
    } else if d == District::Waterfront {
        di = 6;
        ring = if r < DOCK_RINGS[1] { 0 } else { 1 };
        half = if b < 180.0 { 0 } else { 1 };
    } else {
        di = IMPERIAL_SECTORS.iter().position(|(n, _)| *n == d).unwrap() as i64;
        let mut rg = 0;
        while rg < HOOD_RINGS.len() - 2 && r >= HOOD_RINGS[rg + 1] {
            rg += 1;
        }
        ring = rg as i64;
        half =
            if ring == HEART_RING { 4 } else { (((b - IMPERIAL_SECTORS[di as usize].1) / 15.0).floor() as i64).min(3) };
    }
    let key = u(di * 100 + ring * 10 + half);
    Some(cached(&HOODS, key, || make_hood(key, d, di, ring, half, style)))
}

fn make_hood(key: u32, d: District, di: i64, ring: i64, half: i64, style: &'static Style) -> Hood {
    let heart = ring == HEART_RING && di < 6;
    let uni = di == UNIVERSITY_HOOD;
    let sector = if di < 6 { IMPERIAL_SECTORS[di as usize].1 } else { 158.0 };
    let mid = if di < 6 {
        sector + if heart { 30.0 } else { 7.5 + 15.0 * half as f64 }
    } else if half == 0 {
        170.0
    } else {
        190.0
    };
    let rings: &[f64] = if di < 6 { &HOOD_RINGS } else { &DOCK_RINGS };
    let r_mid = (rings[ring as usize] + rings[ring as usize + 1]) / 2.0;
    let mut kind = style.frame;
    let centre = if uni {
        polar(I::UNI_B, I::UNI_R)
    } else if heart {
        district_heart(d).unwrap()
    } else if kind == Kind::Axial {
        polar(sector + 30.0, r_mid)
    } else {
        polar(mid, r_mid)
    };
    if kind == Kind::Polar && !heart && u01(&[key, 1]) < (if d == District::Arena { 0.5 } else { 0.35 }) {
        kind = Kind::Grid;
    }
    if kind == Kind::Park && (ring == 0 || ring == 4) {
        kind = Kind::Grid;
    }
    let radial = (mid * PI) / 180.0;
    let towards = atan2(-cos(radial), sin(radial));
    let turn = if uni {
        0.0
    } else if kind == Kind::Axial || kind == Kind::Docks {
        towards
    } else {
        towards + [0.0, 0.26, -0.26, 0.52, 0.79][(u01(&[key, 2]) * 5.0).floor() as usize]
    };
    let scale = span(0.86, 1.14, &[key, 3]);
    let k_shift = (u01(&[key, 4]) * 3.0).floor() - 1.0;
    let polar_r0 = if d == District::Arena && heart {
        B * 0.75 + 10.0
    } else if d == District::Talos && heart {
        I::STATUE_PLAZA + 12.0
    } else {
        span(30.0, 46.0, &[key, 5])
    };
    let is_polar = kind == Kind::Polar;
    let organic = kind == Kind::Organic;
    Hood {
        key,
        district: d,
        ring,
        half,
        heart,
        style,
        kind,
        centre,
        turn,
        p: [style.p[0] * scale, style.p[1] * scale],
        q: [style.q[0] * scale, style.q[1] * scale],
        k: [(style.k[0] + k_shift).max(2.0), (style.k[1] + k_shift).max(3.0)],
        polar_r0,
        spokes: if is_polar { 2.0 * round(span(9.0, 14.0, &[key, 6])) } else { 0.0 },
        spoke0: if is_polar {
            if heart {
                towards
            } else {
                u01(&[key, 11]) * 0.3
            }
        } else {
            0.0
        },
        warp: if organic { span(9.0, 16.0, &[key, 7]) } else { 0.0 },
        warp_l: if organic { span(70.0, 110.0, &[key, 8]) } else { 1.0 },
        gable: (style.gable + (u01(&[key, 9]) - 0.5) * 0.3).max(0.05).min(0.95),
        seed: hash32(&[SALT, key, 77]),
    }
}

pub fn to_frame(h: &Hood, x: f64, z: f64) -> P2 {
    let dx = x - h.centre[0];
    let dz = z - h.centre[1];
    if h.kind == Kind::Polar {
        return [atan2(dz, dx), hy(dx, dz)];
    }
    let c = cos(h.turn);
    let s = sin(h.turn);
    [dx * c + dz * s, -dx * s + dz * c]
}

pub fn from_frame(h: &Hood, u: f64, v: f64) -> P2 {
    if h.kind == Kind::Polar {
        return [h.centre[0] + cos(u) * v, h.centre[1] + sin(u) * v];
    }
    let (mut a, mut b) = (u, v);
    if h.kind == Kind::Organic {
        a = u + h.warp * sin(v / h.warp_l + (h.seed & 255) as f64);
        b = v + h.warp * sin(u / h.warp_l + ((h.seed >> 8) & 255) as f64);
    }
    let c = cos(h.turn);
    let s = sin(h.turn);
    [h.centre[0] + a * c - b * s, h.centre[1] + a * s + b * c]
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub at: f64,
    pub w: f64,
}

pub fn line_of(h: &Hood, axis: u32, i: i64) -> Line {
    let st = h.style;
    if h.kind == Kind::Polar && axis == 0 {
        let n = h.spokes;
        let a = (i as f64 * 2.0 * PI) / n + h.spoke0;
        let ni = n as i64;
        if h.heart && (((i % ni) + ni) % ni) % (ni / 2) == 0 {
            return Line { at: a, w: I::AVENUE_W + 6.0 };
        }
        return Line { at: a, w: weighted(st.streets, &[h.key, 12, u(i)]) };
    }
    if h.kind == Kind::Polar && axis == 1 {
        if i < 0 {
            return Line { at: -1e9, w: 0.0 };
        }
        let pitch = (h.q[0] + h.q[1]) / 2.0;
        let at =
            h.polar_r0 + i as f64 * pitch + if i > 0 { (u01(&[h.key, 13, u(i)]) - 0.5) * pitch * 0.3 } else { 0.0 };
        return Line { at, w: if i == 0 { 9.0 } else { weighted(st.streets, &[h.key, 14, u(i)]) } };
    }
    let r = if axis == 0 { h.p } else { h.q };
    let pitch = (r[0] + r[1]) / 2.0;
    if h.kind == Kind::Axial && axis == 1 && i == 0 {
        return Line { at: 0.0, w: I::AVENUE_W + 6.0 };
    }
    let at = i as f64 * pitch + (u01(&[h.key, 15 + axis, u(i)]) - 0.5) * (r[1] - r[0]);
    Line { at, w: weighted(st.streets, &[h.key, 17 + axis, u(i)]) }
}

pub fn line_range(h: &Hood, axis: u32, lo: f64, hi: f64) -> [i64; 2] {
    if h.kind == Kind::Polar && axis == 0 {
        let step = (2.0 * PI) / h.spokes;
        return [(lo / step).floor() as i64 - 1, (hi / step).ceil() as i64 + 1];
    }
    if h.kind == Kind::Polar && axis == 1 {
        let pitch = (h.q[0] + h.q[1]) / 2.0;
        return [
            ((((lo - h.polar_r0) / pitch).floor()) - 1.0).max(0.0) as i64,
            ((((hi - h.polar_r0) / pitch).ceil()) + 1.0).max(0.0) as i64,
        ];
    }
    let r = if axis == 0 { h.p } else { h.q };
    let pitch = (r[0] + r[1]) / 2.0;
    [(lo / pitch).floor() as i64 - 1, (hi / pitch).ceil() as i64 + 1]
}

// ---------------------------------------------------------------- what the fabric keeps clear

mod clear {
    pub const PALACE: f64 = 20.0;
    pub const CITY_WALL: f64 = 14.0;
    pub const DISTRICT_WALL: f64 = 10.0;
    pub const ROAD: f64 = 3.0;
    pub const WAY: f64 = 4.0;
    pub const GATE: f64 = 24.0;
    pub const TEMPLE: f64 = 26.0;
    pub const STATUE: f64 = 6.0;
    pub const DIVINES: f64 = 14.0;
    pub const POOL: f64 = 14.0;
    pub const MARKET: f64 = 4.0;
    pub const ARENA: f64 = 8.0;
    pub const BRIDGE_HEAD: f64 = 60.0;
    pub const QUAY: f64 = 26.0;
    pub const UNI_WALL: f64 = 26.0;
    pub const UNI_TOWER: f64 = 14.0;
    pub const UNI_HALL: f64 = 14.0;
    pub const UNI_WALK: f64 = 6.0;
}

/// universityGrounds: the University's compound inside its wall, and what in it stays clear.
pub struct UniGrounds {
    pub centre: P2,
    pub inner: f64,
    tower: P2,
    hall: P2,
    hh: f64,
    /// Each walk: (true, x) for a north-south walk, (false, z) for an east-west one.
    walks: Vec<(bool, f64)>,
}

impl UniGrounds {
    pub fn new() -> Self {
        let [cx, cz] = polar(I::UNI_B, I::UNI_R);
        let walks = university_gates()
            .iter()
            .map(|&gate| {
                let [gx, gz] = compound_gate_at([cx, cz], I::UNI_HALF, gate, 2.0);
                if gate[0] % 2.0 == 0.0 {
                    (true, gx)
                } else {
                    (false, gz)
                }
            })
            .collect();
        UniGrounds {
            centre: [cx, cz],
            inner: I::UNI_HALF - clear::UNI_WALL,
            tower: university_tower_at(),
            hall: university_hall_at(),
            hh: I::UNI_HALL / 2.0 + clear::UNI_HALL,
            walks,
        }
    }
    pub fn inside(&self, x: f64, z: f64) -> bool {
        (x - self.centre[0]).abs() < self.inner && (z - self.centre[1]).abs() < self.inner
    }
    pub fn kept(&self, x: f64, z: f64) -> bool {
        hy(x - self.tower[0], z - self.tower[1]) < I::UNI_SPIRE_R + clear::UNI_TOWER
            || ((x - self.hall[0]).abs() < self.hh && (z - self.hall[1]).abs() < self.hh)
            || self.walks.iter().any(|&(isx, w)| (if isx { (x - w).abs() } else { (z - w).abs() }) < clear::UNI_WALK)
    }
}

impl Default for UniGrounds {
    fn default() -> Self {
        Self::new()
    }
}

type Test = Box<dyn Fn(f64, f64, f64) -> bool>;
pub struct ClearTest(Vec<Test>);

impl ClearTest {
    fn test(&self, x: f64, z: f64) -> bool {
        let rr = hy(x, z);
        self.0.iter().any(|f| f(x, z, rr))
    }
}

fn make_clear_test(r: i32, c: i32) -> ClearTest {
    let g = imperial_geo();
    let m = 2.0;
    let x0 = (c as f64 - HALF) * B - m;
    let z0 = (r as f64 - HALF) * B - m;
    let x1 = x0 + B + 2.0 * m;
    let z1 = z0 + B + 2.0 * m;
    let near = |p: P2, d: f64| rect_point(x0, z0, x1, z1, p) < d;
    let [rmin, rmax] = rect_radii(x0, z0, x1, z1);
    let mut tests: Vec<Test> = vec![];
    if rmin < I::PALACE_WALL_R + clear::PALACE {
        tests.push(Box::new(|_, _, rr| rr < I::PALACE_WALL_R + clear::PALACE));
    }
    let cw = I::CITY_WALL_THICK / 2.0 + I::CITY_WALL_TOWER_R + clear::CITY_WALL;
    if rmin < I::CITY_WALL_R + cw && rmax > I::CITY_WALL_R - cw {
        tests.push(Box::new(move |_, _, rr| (rr - I::CITY_WALL_R).abs() < cw));
    }
    if rmax > I::ISLE - 40.0 {
        tests.push(Box::new(|x, z, _| !imperial_land(x, z)));
    }
    if rmax > I::CITY_WALL_R {
        let ug = Rc::new(UniGrounds::new());
        let uni = rect_point(x0, z0, x1, z1, ug.centre) < ug.inner * std::f64::consts::SQRT_2;
        let u2 = ug.clone();
        tests.push(Box::new(move |x, z, rr| {
            rr >= I::CITY_WALL_R
                && !(uni && u2.inside(x, z))
                && (imperial_district_at(x, z) != Some(District::Waterfront) || rr > I::WATERFRONT_R1 - clear::QUAY)
        }));
        if uni {
            tests.push(Box::new(move |x, z, _| ug.inside(x, z) && ug.kept(x, z)));
        }
        for &[a, b] in &g.ways {
            let w = I::CAUSEWAY / 2.0 + clear::WAY;
            if seg_rect(a, b, x0, z0, x1, z1, w) < w {
                tests.push(Box::new(move |x, z, _| point_seg(x, z, a, b) < w));
            }
        }
    }
    if rmin < I::CITY_WALL_R {
        let w = I::DISTRICT_WALL_THICK / 2.0 + clear::DISTRICT_WALL;
        for &[a, b] in &g.walls {
            if seg_rect(a, b, x0, z0, x1, z1, w) < w {
                tests.push(Box::new(move |x, z, _| point_seg(x, z, a, b) < w));
            }
        }
        if let Some(roads) = imperial_roads_near(x0, z0, x1, z1, clear::ROAD) {
            tests.push(Box::new(move |x, z, _| imperial_road_at(x, z, clear::ROAD, Some(&roads)).is_some()));
        }
    }
    let tw = I::TEMPLE_W / 2.0 + I::TEMPLE_TOWER_S + clear::TEMPLE;
    let tl = I::TEMPLE_L / 2.0 + I::TEMPLE_TOWER_S + clear::TEMPLE;
    let [tx, tz] = g.temple;
    if x1 > tx - tw && x0 < tx + tw && z1 > tz - tl && z0 < tz + tl {
        tests.push(Box::new(move |x, z, _| (x - tx).abs() < tw && (z - tz).abs() < tl));
    }
    for (p, d) in [
        (g.statue, I::STATUE_PLAZA + clear::STATUE),
        (g.divines, I::DIVINES_COURT + clear::DIVINES),
        (g.pool, I::POOL_R0 + clear::POOL),
        (g.bridge[0], clear::BRIDGE_HEAD),
    ] {
        if near(p, d) {
            tests.push(Box::new(move |x, z, _| hy(x - p[0], z - p[1]) < d));
        }
    }
    for &p in &g.wall_gates {
        if near(p, clear::GATE) {
            tests.push(Box::new(move |x, z, _| hy(x - p[0], z - p[1]) < clear::GATE));
        }
    }
    for (p, hw) in [(g.market, I::MARKET_HALF + clear::MARKET), (g.arena, B / 2.0 + clear::ARENA)] {
        if x1 > p[0] - hw && x0 < p[0] + hw && z1 > p[1] - hw && z0 < p[1] + hw {
            tests.push(Box::new(move |x, z, _| (x - p[0]).abs() < hw && (z - p[1]).abs() < hw));
        }
    }
    ClearTest(tests)
}

/// fabricKeptClear: does the fabric keep a point clear (a wall, a road, a landmark, the lake)?
pub fn fabric_kept_clear(x: f64, z: f64) -> bool {
    let r = (z / B + HALF).floor() as i32;
    let c = (x / B + HALF).floor() as i32;
    cached(&CLEAR, (r, c), || make_clear_test(r, c)).test(x, z)
}

// ---------------------------------------------------------------- the blocks

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof {
    Flat,
    GableS,
    GableT,
}

/// One building's plot.
pub struct Plot {
    pub q: Quad,
    pub out: u32,
    pub sw: [f64; 4],
    pub h: f64,
    pub roof: Roof,
    pub ridge: f64,
    pub wall: Tex,
    pub ground: Tex,
    pub roof_tex: Tex,
    pub ledge: bool,
    pub balcony: u32,
    pub tower: bool,
    pub key: u32,
    pub back: bool,
    kept: OnceCell<bool>,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub a: P2,
    pub b: P2,
}

/// A block between the streets.
pub struct Block {
    pub plots: Vec<Rc<Plot>>,
    pub court: Option<Quad>,
    pub lawn: Option<Quad>,
    pub square: bool,
    pub park: bool,
    pub corners: Quad,
    pub yards: Vec<Seg>,
    pub sheds: Vec<P2>,
    pub wells: Vec<P2>,
    pub dead_ends: Vec<Seg>,
    stair: OnceCell<Option<Rc<Stair>>>,
}

struct Bounds {
    lo: f64,
    hi: f64,
    w_lo: f64,
    w_hi: f64,
}

fn block_bounds(h: &Hood, axis: u32, i: i64) -> Bounds {
    let a = line_of(h, axis, i);
    let b = line_of(h, axis, i + 1);
    if h.kind == Kind::Polar && axis == 0 {
        return Bounds { lo: a.at, hi: b.at, w_lo: a.w, w_hi: b.w };
    }
    Bounds { lo: a.at + a.w / 2.0, hi: b.at - b.w / 2.0, w_lo: a.w, w_hi: b.w }
}

fn block_plots(h: &Rc<Hood>, i: i64, j: i64) -> Rc<Block> {
    cached(&BLOCKS, (h.key, i, j), || make_block(h, i, j))
}

fn block_point(h: &Hood, uu: &Bounds, v: &Bounds, s: f64, t: f64) -> P2 {
    if h.kind == Kind::Polar {
        let r = v.lo + (v.hi - v.lo) * t;
        let a0 = uu.lo + uu.w_lo / 2.0 / r.max(1.0);
        let a1 = uu.hi - uu.w_hi / 2.0 / r.max(1.0);
        return from_frame(h, a0 + (a1 - a0) * s, r);
    }
    from_frame(h, uu.lo + (uu.hi - uu.lo) * s, v.lo + (v.hi - v.lo) * t)
}

fn block_lengths(h: &Hood, uu: &Bounds, v: &Bounds) -> [f64; 2] {
    if h.kind == Kind::Polar {
        let rm = (v.lo + v.hi) / 2.0;
        return [((uu.hi - uu.lo) * rm - (uu.w_lo + uu.w_hi) / 2.0).max(0.0), v.hi - v.lo];
    }
    [uu.hi - uu.lo, v.hi - v.lo]
}

fn pieces(len: f64, lo: f64, hi: f64, k: &[u32]) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = vec![];
    let mut at = 0.0;
    let mut n = 0u32;
    let mut key = k.to_vec();
    key.push(0);
    while len - at > lo * 1.5 {
        *key.last_mut().unwrap() = n;
        n += 1;
        let w = span(lo, hi, &key).min(len - at - lo * 0.5);
        out.push([at, at + w]);
        at += w;
    }
    if len - at > 0.5 {
        if let Some(l) = out.last_mut() {
            l[1] = len;
        } else {
            out.push([0.0, len]);
        }
    }
    out
}

pub fn centroid(q: &Quad) -> P2 {
    [(q[0][0] + q[1][0] + q[2][0] + q[3][0]) / 4.0, (q[0][1] + q[1][1] + q[2][1] + q[3][1]) / 4.0]
}

pub fn in_quad(q: &Quad, x: f64, z: f64) -> bool {
    let mut sign = 0;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) & 3];
        let cr = (b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]);
        if cr != 0.0 {
            let sg = if cr > 0.0 { 1 } else { -1 };
            if sign != 0 && sg != sign {
                return false;
            }
            sign = sg;
        }
    }
    true
}

struct Rect {
    s0: f64,
    s1: f64,
    t0: f64,
    t1: f64,
    out: u32,
}

fn make_block(h: &Hood, i: i64, j: i64) -> Block {
    let uu = block_bounds(h, 0, i);
    let v = block_bounds(h, 1, j);
    let [ls, lt] = block_lengths(h, &uu, &v);
    let corners = [
        block_point(h, &uu, &v, 0.0, 0.0),
        block_point(h, &uu, &v, 1.0, 0.0),
        block_point(h, &uu, &v, 1.0, 1.0),
        block_point(h, &uu, &v, 0.0, 1.0),
    ];
    let st = h.style;
    let seed = hash32(&[h.seed, u(i), u(j)]);
    let mut blk = Block {
        plots: vec![],
        court: None,
        lawn: None,
        square: false,
        park: false,
        corners,
        yards: vec![],
        sheds: vec![],
        wells: vec![],
        dead_ends: vec![],
        stair: OnceCell::new(),
    };
    if !(ls > 8.0 && lt > 8.0) {
        return blk;
    }
    if h.kind == Kind::Park && !(u01(&[seed, 1]) < 0.08) {
        blk.park = true;
        return blk;
    }
    if st.square != 0 && seed % st.square == 0 {
        blk.square = true;
        return blk;
    }
    let d = span(st.depth[0], st.depth[1], &[seed, 2]);
    let pt = |s: f64, t: f64| block_point(h, &uu, &v, s / ls, t / lt);
    let mut rects: Vec<Rect> = vec![];
    let solid = ls < 2.0 * d + 6.0 || lt < 2.0 * d + 6.0;
    if solid {
        if ls >= lt {
            for [a, b] in pieces(ls, st.front[0], st.front[1], &[seed, 3]) {
                let out = 0b0101 | if a == 0.0 { 0b1000 } else { 0 } | if b >= ls - 1e-6 { 0b0010 } else { 0 };
                rects.push(Rect { s0: a, s1: b, t0: 0.0, t1: lt, out });
            }
        } else {
            for [a, b] in pieces(lt, st.front[0], st.front[1], &[seed, 3]) {
                let out = 0b1010 | if a == 0.0 { 0b0001 } else { 0 } | if b >= lt - 1e-6 { 0b0100 } else { 0 };
                rects.push(Rect { s0: 0.0, s1: ls, t0: a, t1: b, out });
            }
        }
    } else {
        rects.push(Rect { s0: 0.0, s1: d, t0: 0.0, t1: d, out: 0b1001 });
        for [a, b] in pieces(ls - 2.0 * d, st.front[0], st.front[1], &[seed, 4]) {
            rects.push(Rect { s0: d + a, s1: d + b, t0: 0.0, t1: d, out: 0b0001 });
        }
        rects.push(Rect { s0: ls - d, s1: ls, t0: 0.0, t1: d, out: 0b0011 });
        for [a, b] in pieces(lt - 2.0 * d, st.front[0], st.front[1], &[seed, 5]) {
            rects.push(Rect { s0: ls - d, s1: ls, t0: d + a, t1: d + b, out: 0b0010 });
        }
        rects.push(Rect { s0: ls - d, s1: ls, t0: lt - d, t1: lt, out: 0b0110 });
        for [a, b] in pieces(ls - 2.0 * d, st.front[0], st.front[1], &[seed, 6]) {
            rects.push(Rect { s0: ls - d - b, s1: ls - d - a, t0: lt - d, t1: lt, out: 0b0100 });
        }
        rects.push(Rect { s0: 0.0, s1: d, t0: lt - d, t1: lt, out: 0b1100 });
        for [a, b] in pieces(lt - 2.0 * d, st.front[0], st.front[1], &[seed, 7]) {
            rects.push(Rect { s0: 0.0, s1: d, t0: lt - d - b, t1: lt - d - a, out: 0b1000 });
        }
    }
    let [k0, k1] = h.k;
    let mut k = k0 + (u01(&[seed, 8]) * (k1 - k0 + 1.0)).floor();
    let mut ks: Vec<f64> = (0..rects.len())
        .map(|n| {
            if n > 0 {
                let step = (u01(&[seed, 9, n as u32]) * 3.0).floor() - 1.0;
                k = k1.min(k0.max(k + step));
            }
            k
        })
        .collect();
    if !solid {
        let len = ks.len();
        let mut n = len - 1;
        while n > 0 && (ks[n] - ks[(n + 1) % len]).abs() > 1.0 {
            let nx = ks[(n + 1) % len];
            ks[n] = nx + (ks[n] - nx).signum();
            n -= 1;
        }
    }
    let line_w = [v.w_lo, uu.w_hi, v.w_hi, uu.w_lo];
    let tan_pitch = libm::tan((st.pitch * PI) / 180.0);
    let mut plots: Vec<Rc<Plot>> = rects
        .iter()
        .enumerate()
        .map(|(n, rc)| {
            let q = [pt(rc.s0, rc.t0), pt(rc.s1, rc.t0), pt(rc.s1, rc.t1), pt(rc.s0, rc.t1)];
            let pk = hash32(&[seed, 10, n as u32]);
            let tower = !solid && rects.len() > 6 && pk % 29 == 0;
            let eave = ks[n] * (STOREY / 2.0) + if tower { STOREY * 2.0 } else { 0.0 };
            let gable = !tower && u01(&[pk, 1]) < h.gable;
            let across = (rc.s1 - rc.s0).min(rc.t1 - rc.t0);
            let ridge_along_s = rc.s1 - rc.s0 >= rc.t1 - rc.t0;
            let ridge = if gable { eave + (across / 2.0) * tan_pitch } else { eave };
            let mut sw = [0.0; 4];
            for e in 0..4 {
                if rc.out & (1 << e) != 0 {
                    sw[e] = line_w[e];
                }
            }
            Rc::new(Plot {
                q,
                out: rc.out,
                sw,
                h: eave,
                roof: if gable {
                    if ridge_along_s {
                        Roof::GableS
                    } else {
                        Roof::GableT
                    }
                } else {
                    Roof::Flat
                },
                ridge,
                wall: st.walls[(pk % st.walls.len() as u32) as usize],
                ground: st.ground[((pk >> 4) % 2) as usize],
                roof_tex: if tower { ROOF } else { st.roof },
                ledge: (pk >> 8) % 3 != 0,
                balcony: if (pk >> 12) % 5 == 0 { 1 + ((pk >> 16) % 2) } else { 0 },
                tower,
                key: pk,
                back: false,
                kept: OnceCell::new(),
            })
        })
        .collect();
    let court = if solid { None } else { Some([pt(d, d), pt(ls - d, d), pt(ls - d, lt - d), pt(d, lt - d)]) };
    let lawn = court.map(|c| {
        court_ground(
            &c,
            [
                &|f| pt(d + (ls - 2.0 * d) * f, d),
                &|f| pt(ls - d, d + (lt - 2.0 * d) * f),
                &|f| pt(ls - d - (ls - 2.0 * d) * f, lt - d),
                &|f| pt(d, lt - d - (lt - 2.0 * d) * f),
            ],
        )
    });
    let cw = ls - 2.0 * d;
    let ct = lt - 2.0 * d;
    let mut backs: Vec<[f64; 4]> = vec![];
    if court.is_some() && cw.min(ct) >= BACK_MIN {
        let s0 = d + BACK_GAP;
        let s1 = ls - d - BACK_GAP;
        let t0 = d + BACK_GAP;
        let t1 = lt - d - BACK_GAP;
        let along_s = s1 - s0 >= t1 - t0;
        let len = if along_s { s1 - s0 } else { t1 - t0 };
        let n = round(len / BACK_LEN).max(1.0);
        let piece = (len - (n - 1.0) * BACK_LANE) / n;
        for k in 0..n as i64 {
            let a = (if along_s { s0 } else { t0 }) + k as f64 * (piece + BACK_LANE);
            let b = a + piece;
            backs.push(if along_s { [a, b, t0, t1] } else { [s0, s1, a, b] });
        }
    }
    let low = max_of(&[h.k[0] - 1.0, 2.0, min_of(&ks) - 2.0]);
    for (n, &[s0, s1, t0, t1]) in backs.iter().enumerate() {
        let q = [pt(s0, t0), pt(s1, t0), pt(s1, t1), pt(s0, t1)];
        let pk = hash32(&[seed, 26, n as u32]);
        let eave = low * (STOREY / 2.0);
        let gable = u01(&[pk, 1]) < h.gable.max(0.5);
        let ridge_along_s = s1 - s0 >= t1 - t0;
        let across = (s1 - s0).min(t1 - t0);
        plots.push(Rc::new(Plot {
            q,
            out: 0,
            sw: [0.0; 4],
            h: eave,
            roof: if gable {
                if ridge_along_s {
                    Roof::GableS
                } else {
                    Roof::GableT
                }
            } else {
                Roof::Flat
            },
            ridge: if gable { eave + (across / 2.0) * tan_pitch } else { eave },
            wall: st.walls[(pk % st.walls.len() as u32) as usize],
            ground: st.ground[0],
            roof_tex: st.roof,
            ledge: false,
            balcony: 0,
            tower: false,
            key: pk,
            back: true,
            kept: OnceCell::new(),
        }));
    }
    let mut yards = vec![];
    if court.is_some() && !backs.is_empty() {
        let [bs0, _, bt0, _] = backs[0];
        let bs1 = backs[backs.len() - 1][1];
        let bt1 = backs[backs.len() - 1][3];
        yards.push(Seg { a: pt(ls / 2.0, d), b: pt(ls / 2.0, bt0) });
        yards.push(Seg { a: pt(ls / 2.0, bt1), b: pt(ls / 2.0, lt - d) });
        yards.push(Seg { a: pt(d, lt / 2.0), b: pt(bs0, lt / 2.0) });
        yards.push(Seg { a: pt(bs1, lt / 2.0), b: pt(ls - d, lt / 2.0) });
    } else if court.is_some() {
        if cw > 14.0 {
            yards.push(Seg { a: pt(ls / 2.0, d), b: pt(ls / 2.0, lt - d) });
        }
        if ct > 14.0 && (cw <= 14.0 || u01(&[seed, 21]) < 0.6) {
            yards.push(Seg { a: pt(d, lt / 2.0), b: pt(ls - d, lt / 2.0) });
        }
    }
    let sheds = if court.is_some() && u01(&[seed, 22]) < 0.34 { vec![pt(d + 3.5, d + 3.5)] } else { vec![] };
    let wells = if court.is_some() && cw > 9.0 && ct > 9.0 && u01(&[seed, 24]) < 0.5 {
        vec![pt(ls - d - 3.0, lt - d - 3.0)]
    } else {
        vec![]
    };
    let mut dead_ends = vec![];
    let corner_at = [[0.0, 0.0], [ls, 0.0], [ls, lt], [0.0, lt]];
    for e in 0..4 {
        if line_w[e] > ALLEY + 0.01 || hash32(&[seed, 23, e as u32]) % 3 != 0 {
            continue;
        }
        let [cs, ct2] = corner_at[e];
        let out = line_w[e] + 0.6;
        let dir = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]][e];
        dead_ends.push(Seg { a: pt(cs, ct2), b: pt(cs + dir[0] * out, ct2 + dir[1] * out) });
    }
    blk.plots = plots;
    blk.court = court;
    blk.lawn = lawn;
    blk.yards = yards;
    blk.sheds = sheds;
    blk.wells = wells;
    blk.dead_ends = dead_ends;
    blk
}

fn court_ground(court: &Quad, side: [&dyn Fn(f64) -> P2; 4]) -> Quad {
    let m = centroid(court);
    let mut lines: Vec<(P2, P2)> = vec![];
    let mut moved = false;
    for e in 0..4 {
        let a = court[e];
        let b = court[(e + 1) & 3];
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = match hy(d[0], d[1]) {
            0.0 => 1.0,
            l => l,
        };
        let mut n = [d[1] / l, -d[0] / l];
        if n[0] * ((a[0] + b[0]) / 2.0 - m[0]) + n[1] * ((a[1] + b[1]) / 2.0 - m[1]) < 0.0 {
            n = [-n[0], -n[1]];
        }
        let mut out: f64 = 0.0;
        for k in 1..16 {
            let p = side[e](k as f64 / 16.0);
            out = out.max((p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1]);
        }
        if out > 1e-6 {
            moved = true;
        }
        lines.push(([a[0] + n[0] * out, a[1] + n[1] * out], d));
    }
    if !moved {
        return *court;
    }
    std::array::from_fn(|e| {
        let (p1, d1) = lines[e];
        let (p0, d0) = lines[(e + 3) & 3];
        let det = d0[0] * d1[1] - d0[1] * d1[0];
        let k = ((p1[0] - p0[0]) * d1[1] - (p1[1] - p0[1]) * d1[0]) / det;
        [p0[0] + d0[0] * k, p0[1] + d0[1] * k]
    })
}

pub fn street_kind(w: f64) -> StreetKind {
    if w <= ALLEY + 0.01 {
        StreetKind::Alley
    } else if w < 7.0 {
        StreetKind::Lane
    } else if w < 10.0 {
        StreetKind::Side
    } else {
        StreetKind::Main
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreetKind {
    Alley,
    Lane,
    Side,
    Main,
}

// ---------------------------------------------------------------- the cells

fn bucket_key(bx: i64, bz: i64) -> i64 {
    (bx + 4096) * 8192 + (bz + 4096)
}

/// Every near block's ground things (a cell's ground reads them all).
#[derive(Default)]
pub struct GroundThings {
    pub yards: Vec<Seg>,
    pub dead_ends: Vec<Seg>,
    pub sheds: Vec<P2>,
    pub wells: Vec<P2>,
    pub fountains: Vec<P2>,
    pub statues: Vec<P2>,
}

/// The stairs and bridges a cell lays once its neighbours' plots are known (layWays).
#[derive(Default)]
pub struct Laid {
    pub near_stairs: Vec<Rc<Stair>>,
    pub ground_stairs: Vec<Rc<Stair>>,
    pub stairs: Vec<Rc<Stair>>,
    pub bridges: Vec<Bridge>,
}

type Way = (Rc<Hood>, i64, i64, Rc<Block>, bool);

/// A cell's layout (makeCell's CellLayout).
#[derive(Default)]
pub struct CellLayout {
    pub r: i32,
    pub c: i32,
    pub plots: Vec<Rc<Plot>>,
    pub near: Vec<Rc<Plot>>,
    pub courts: Vec<Quad>,
    pub squares: Vec<Quad>,
    pub parks: Vec<Quad>,
    pub canals: Vec<Quad>,
    pub yards: Vec<Seg>,
    pub sheds: Vec<P2>,
    pub wells: Vec<P2>,
    pub fountains: Vec<P2>,
    pub dead_ends: Vec<Seg>,
    pub statues: Vec<P2>,
    grid: HashMap<i64, Vec<Rc<Plot>>>,
    pub hoods: Vec<Rc<Hood>>,
    pub ground: GroundThings,
    ways: Vec<Way>,
    laid: OnceCell<Laid>,
}

impl CellLayout {
    pub fn laid(&self) -> &Laid {
        self.laid.get().expect("fabric_cell lays a cell's ways")
    }
}

fn kept_plot(h: &Hood, p: &Plot) -> bool {
    *p.kept.get_or_init(|| {
        let c = centroid(&p.q);
        p.q.iter()
            .chain(std::iter::once(&c))
            .all(|v| !fabric_kept_clear(v[0], v[1]) && hood_key(v[0], v[1]) == Some(h.key))
    })
}

fn hood_key(x: f64, z: f64) -> Option<u32> {
    hood_at(x, z).map(|h| h.key)
}

fn clear_pts(h: &Hood, pts: &[P2]) -> bool {
    pts.iter().all(|v| !fabric_kept_clear(v[0], v[1]) && hood_key(v[0], v[1]) == Some(h.key))
}

fn box_near(q: &[P2], x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
    let xs: Vec<f64> = q.iter().map(|v| v[0]).collect();
    let zs: Vec<f64> = q.iter().map(|v| v[1]).collect();
    min_of(&xs) < x1 && max_of(&xs) > x0 && min_of(&zs) < z1 && max_of(&zs) > z0
}

fn wrap_angle(a: f64, am: f64) -> f64 {
    am + atan2(sin(a - am), cos(a - am))
}

fn blocks_over(h: &Hood, x0: f64, z0: f64, x1: f64, z1: f64) -> Vec<[i64; 2]> {
    let pts: Vec<P2> = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [(x0 + x1) / 2.0, (z0 + z1) / 2.0]]
        .iter()
        .map(|&[x, z]| to_frame(h, x, z))
        .collect();
    let mut out = vec![];
    if h.kind == Kind::Polar {
        let am = pts[4][0];
        let as_: Vec<f64> = pts.iter().map(|p| wrap_angle(p[0], am)).collect();
        let rs: Vec<f64> = pts.iter().map(|p| p[1]).collect();
        let inside = hy(h.centre[0] - (x0 + x1) / 2.0, h.centre[1] - (z0 + z1) / 2.0) < hy(x1 - x0, z1 - z0);
        let [i0, i1] = if inside {
            [0, h.spokes as i64]
        } else {
            line_range(h, 0, min_of(&as_) - h.spoke0, max_of(&as_) - h.spoke0)
        };
        let [j0, j1] = line_range(h, 1, if inside { 0.0 } else { min_of(&rs) }, max_of(&rs));
        let n = h.spokes as i64;
        let mut seen = std::collections::HashSet::new();
        for i in i0..i1 {
            for j in j0..j1 {
                let ii = ((i % n) + n) % n;
                if seen.insert(ii * 4096 + j) {
                    out.push([ii, j]);
                }
            }
        }
        return out;
    }
    let w = if h.warp != 0.0 { h.warp + 2.0 } else { 0.0 };
    let us: Vec<f64> = pts.iter().map(|p| p[0]).collect();
    let vs: Vec<f64> = pts.iter().map(|p| p[1]).collect();
    let [i0, i1] = line_range(h, 0, min_of(&us) - w, max_of(&us) + w);
    let [j0, j1] = line_range(h, 1, min_of(&vs) - w, max_of(&vs) + w);
    for i in i0..i1 {
        for j in j0..j1 {
            out.push([i, j]);
        }
    }
    out
}

fn make_cell(r: i32, c: i32) -> CellLayout {
    let x0 = (c as f64 - HALF) * B;
    let z0 = (r as f64 - HALF) * B;
    let x1 = x0 + B;
    let z1 = z0 + B;
    let mut l = CellLayout { r, c, ..CellLayout::default() };
    if imperial_cell(r, c) != Some(Cell::Own) {
        return l;
    }
    let mut hoods: Vec<Rc<Hood>> = vec![];
    for i in 0..=4 {
        for j in 0..=4 {
            let h = hood_at(
                x0 - MARGIN + ((B + 2.0 * MARGIN) * i as f64) / 4.0,
                z0 - MARGIN + ((B + 2.0 * MARGIN) * j as f64) / 4.0,
            );
            if let Some(h) = h {
                if !hoods.iter().any(|o| o.key == h.key) {
                    hoods.push(h);
                }
            }
        }
    }
    l.hoods = hoods.clone();
    let in_cell = |p: P2| p[0] >= x0 && p[0] < x1 && p[1] >= z0 && p[1] < z1;
    let near_cell = |q: &Quad| {
        q.iter().any(|p| p[0] >= x0 - 2.0 && p[0] <= x1 + 2.0 && p[1] >= z0 - 2.0 && p[1] <= z1 + 2.0)
            || in_quad(q, (x0 + x1) / 2.0, (z0 + z1) / 2.0)
    };
    let near_plot = |q: &Quad| box_near(q, x0 - 2.0, z0 - 2.0, x1 + 2.0, z1 + 2.0);
    for h in &hoods {
        for [i, j] in blocks_over(h, x0 - MARGIN, z0 - MARGIN, x1 + MARGIN, z1 + MARGIN) {
            let blk = block_plots(h, i, j);
            for p in &blk.plots {
                if !near_plot(&p.q) || !kept_plot(h, p) {
                    continue;
                }
                l.near.push(p.clone());
                if in_cell(centroid(&p.q)) {
                    l.plots.push(p.clone());
                }
            }
            let mine = in_cell(centroid(&blk.corners));
            let own = |q: &Quad| {
                let m = centroid(q);
                hood_key(m[0], m[1]) == Some(h.key)
            };
            if let (Some(court), Some(lawn)) = (blk.court, blk.lawn) {
                if near_cell(&lawn) && own(&court) {
                    l.courts.push(lawn);
                }
            }
            if blk.square && near_cell(&blk.corners) && own(&blk.corners) {
                l.squares.push(blk.corners);
                let m = centroid(&blk.corners);
                let f = SQUARE_FOUNTAIN_R + 2.0;
                if clear_pts(h, &[m, [m[0] + f, m[1]], [m[0] - f, m[1]], [m[0], m[1] + f], [m[0], m[1] - f]]) {
                    l.ground.fountains.push(m);
                    if mine {
                        l.fountains.push(m);
                    }
                }
            }
            if blk.park && near_cell(&blk.corners) && own(&blk.corners) {
                l.parks.push(blk.corners);
                if let Some(st) = park_statue_of(h, i, j, &blk) {
                    l.ground.statues.push(st);
                    if mine {
                        l.statues.push(st);
                    }
                }
            }
            if h.kind == Kind::Organic && near_cell(&blk.corners) {
                if let Some(q) = canal_quad(h, j, &blk) {
                    l.canals.push(q);
                }
            }
            if !blk.plots.is_empty() {
                l.ways.push((h.clone(), i, j, blk.clone(), mine));
            }
            let whole = mine || near_cell(&blk.corners);
            let reaches = |a: P2, b: P2, pad: f64| whole || seg_rect(a, b, x0, z0, x1, z1, f64::INFINITY) <= pad;
            for y in &blk.yards {
                if reaches(y.a, y.b, YARD_WALL_T / 2.0 + 0.3) && clear_pts(h, &[y.a, y.b]) {
                    l.ground.yards.push(*y);
                    if mine {
                        l.yards.push(*y);
                    }
                }
            }
            for &s in &blk.sheds {
                if reaches(s, s, (SHED_W / 2.0 + 0.2) * std::f64::consts::SQRT_2) && clear_pts(h, &[s]) {
                    l.ground.sheds.push(s);
                    if mine {
                        l.sheds.push(s);
                    }
                }
            }
            for &w in &blk.wells {
                if reaches(w, w, hy(WELL_R + WELL_EAVE, WELL_RIDGE) + 0.3) && clear_pts(h, &[w]) {
                    l.ground.wells.push(w);
                    if mine {
                        l.wells.push(w);
                    }
                }
            }
            for d in &blk.dead_ends {
                if reaches(d.a, d.b, 0.6) && clear_pts(h, &[d.a, d.b]) {
                    l.ground.dead_ends.push(*d);
                    if mine {
                        l.dead_ends.push(*d);
                    }
                }
            }
        }
    }
    for p in &l.near {
        let xs: Vec<f64> = p.q.iter().map(|v| v[0]).collect();
        let zs: Vec<f64> = p.q.iter().map(|v| v[1]).collect();
        for bx in (min_of(&xs) / BUCKET).floor() as i64..=(max_of(&xs) / BUCKET).floor() as i64 {
            for bz in (min_of(&zs) / BUCKET).floor() as i64..=(max_of(&zs) / BUCKET).floor() as i64 {
                l.grid.entry(bucket_key(bx, bz)).or_default().push(p.clone());
            }
        }
    }
    l
}

fn canal_line(h: &Hood, j: i64) -> bool {
    h.kind == Kind::Organic && hash32(&[h.seed, 31, u(j)]) % 3 == 0 && line_of(h, 1, j).w > ALLEY + 0.01
}

fn canal_quad(h: &Hood, j: i64, blk: &Block) -> Option<Quad> {
    if !canal_line(h, j) {
        return None;
    }
    let [a, b] = [blk.corners[0], blk.corners[1]];
    let w = line_of(h, 1, j).w;
    let n = outward_of(&blk.corners, 0);
    let o = [n[0] * (w - 0.4), n[1] * (w - 0.4)];
    let q = [a, b, [b[0] + o[0], b[1] + o[1]], [a[0] + o[0], a[1] + o[1]]];
    if clear_pts(h, &q) {
        Some(q)
    } else {
        None
    }
}

fn park_statue_of(h: &Hood, i: i64, j: i64, blk: &Block) -> Option<P2> {
    if hash32(&[h.seed, 51, u(i), u(j)]) % 3 != 0 {
        return None;
    }
    let m = centroid(&blk.corners);
    if clear_pts(h, &[m, [m[0] + 6.0, m[1]], [m[0] - 6.0, m[1]], [m[0], m[1] + 6.0], [m[0], m[1] - 6.0]]) {
        Some(m)
    } else {
        None
    }
}

/// A plank bridge between two flat roofs across a street.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    pub from: P2,
    pub n: P2,
    pub len: f64,
    pub y: f64,
    pub width: f64,
    pub seed: u32,
}

fn ways_of(h: &Rc<Hood>, i: i64, j: i64, blk: &Block, bridges: &mut Vec<Bridge>) {
    let seed = hash32(&[h.seed, 41, u(i), u(j)]);
    for p in blk.plots.iter().filter(|p| kept_plot(h, p)) {
        if p.roof != Roof::Flat || p.tower {
            continue;
        }
        for e in 0..4 {
            if p.out & (1 << e) == 0 || p.sw[e] <= ALLEY + 0.01 || hash32(&[seed, 43, p.key, e as u32]) % 4 != 0 {
                continue;
            }
            let a = p.q[e];
            let b = p.q[(e + 1) & 3];
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let n = outward_of(&p.q, e);
            let mut d = 1.0;
            while d <= 18.0 {
                let fx = m[0] + n[0] * d;
                let fz = m[1] + n[1] * d;
                let Some(h2) = hood_at(fx, fz) else { break };
                if fabric_kept_clear(fx, fz) {
                    break;
                }
                let Some(far) = plot_at_in(&h2, fx, fz) else {
                    d += 0.5;
                    continue;
                };
                if !Rc::ptr_eq(&far, p)
                    && far.key > p.key
                    && far.roof == Roof::Flat
                    && !far.tower
                    && (far.h - p.h).abs() <= ROOF_STEP
                    && d > ALLEY + 0.5
                    && !stair_over(h, m[0] + n[0] * 0.5, m[1] + n[1] * 0.5, BRIDGE_W / 2.0)
                    && !stair_over(&h2, m[0] + n[0] * (d - 0.5), m[1] + n[1] * (d - 0.5), BRIDGE_W / 2.0)
                {
                    bridges.push(Bridge {
                        from: m,
                        n,
                        len: d,
                        y: p.h.min(far.h),
                        width: BRIDGE_W,
                        seed: hash32(&[seed, p.key, e as u32]),
                    });
                }
                break;
            }
        }
    }
}

// ---------------------------------------------------------------- the stairs

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunKind {
    Flight,
    Landing,
    Head,
}

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub kind: RunKind,
    pub s0: f64,
    pub s1: f64,
    pub y: f64,
    pub m: f64,
}

/// A stair up a front wall onto its plot's roof.
#[derive(Clone, Debug)]
pub struct Stair {
    pub at: P2,
    pub t: P2,
    pub n: P2,
    pub y0: f64,
    pub top: f64,
    pub key: u32,
    pub edge: usize,
    pub risers: f64,
    pub rise: f64,
    pub flights: Vec<f64>,
    pub len: f64,
    pub runs: Vec<Run>,
    pub box_: [f64; 4],
}

pub struct StairPlan {
    pub risers: f64,
    pub rise: f64,
    pub flights: Vec<f64>,
    pub len: f64,
}

pub fn stair_plan(rise: f64) -> StairPlan {
    let n = (rise / stair::RISE - 1e-9).ceil().max(1.0);
    let nf = (n / stair::FLIGHT).ceil();
    let flights: Vec<f64> =
        (0..nf as i64).map(|k| (n / nf).floor() + if (k as f64) < n % nf { 1.0 } else { 0.0 }).collect();
    let len = flights.iter().fold(0.0, |a, m| a + (m - 1.0) * stair::TREAD) + (nf - 1.0) * stair::LANDING + stair::HEAD;
    StairPlan { risers: n, rise: rise / n, flights, len }
}

pub fn stair_runs(s: &Stair) -> Vec<Run> {
    let mut out = vec![];
    let mut at = 0.0;
    let mut y = s.y0;
    let mut n = 0.0;
    for (k, &m) in s.flights.iter().enumerate() {
        let run = (m - 1.0) * stair::TREAD;
        let last = k == s.flights.len() - 1;
        let l = if last { stair::HEAD } else { stair::LANDING };
        out.push(Run { kind: RunKind::Flight, s0: at, s1: at + run, y, m });
        at += run;
        n += m;
        y = if last { s.top } else { s.y0 + n * s.rise };
        out.push(Run { kind: if last { RunKind::Head } else { RunKind::Landing }, s0: at, s1: at + l, y, m: 0.0 });
        at += l;
    }
    out
}

pub fn stair_surface(s: &Stair, along: f64) -> f64 {
    if along < 0.0 {
        return s.y0;
    }
    for g in &s.runs {
        if along > g.s1 + 1e-9 {
            continue;
        }
        if g.kind != RunKind::Flight {
            return g.y;
        }
        return g.y + g.m.min(((along - g.s0) / stair::TREAD + 1e-9).floor() + 1.0) * s.rise;
    }
    s.runs[s.runs.len() - 1].y
}

pub fn stair_middle(s: &Stair) -> P2 {
    [
        s.at[0] + (s.t[0] * s.len) / 2.0 + (s.n[0] * STAIR_DEPTH) / 2.0,
        s.at[1] + (s.t[1] * s.len) / 2.0 + (s.n[1] * STAIR_DEPTH) / 2.0,
    ]
}

pub fn in_stair(s: &Stair, x: f64, z: f64, pad: f64) -> bool {
    let dx = x - s.at[0];
    let dz = z - s.at[1];
    let along = dx * s.t[0] + dz * s.t[1];
    let out = dx * s.n[0] + dz * s.n[1];
    along > -pad && along < s.len + pad && out > -0.2 && out < STAIR_DEPTH + 0.3
}

pub fn stair_ground(s: &Stair, x: f64, z: f64) -> u8 {
    if !in_stair(s, x, z, stair::MARGIN) {
        return 0;
    }
    let dx = x - s.at[0];
    let dz = z - s.at[1];
    let along = dx * s.t[0] + dz * s.t[1];
    if along < s.runs[1].s1 || along > s.len - stair::WALL - 1.0 {
        return G::STAIR;
    }
    let mut k = 3;
    while k < s.runs.len() {
        if s.runs[k].kind == RunKind::Landing && along > s.runs[k].s0 - 1.0 && along < s.runs[k].s1 + 1.0 {
            return G::STAIR;
        }
        k += 2;
    }
    if stair_surface(s, along - 0.5) - stair::RISE - stair::WAIST >= stair::CLEAR {
        G::UNDER
    } else {
        G::STAIR
    }
}

fn base_cell_at(x: f64, z: f64) -> Rc<CellLayout> {
    base_cell((z / B + HALF).floor() as i32, (x / B + HALF).floor() as i32)
}

fn plot_in(l: &CellLayout, x: f64, z: f64) -> Option<Rc<Plot>> {
    l.grid
        .get(&bucket_key((x / BUCKET).floor() as i64, (z / BUCKET).floor() as i64))?
        .iter()
        .find(|p| in_quad(&p.q, x, z))
        .cloned()
}

fn keeps_a_door(o: &Plot, s: &Stair) -> bool {
    let c = centroid(&o.q);
    let l = base_cell_at(c[0], c[1]);
    let open = |q: P2| {
        let g = ground_in(&l, q[0], q[1], false);
        g == G::STREET || g == G::SQUARE
    };
    let mut any = false;
    for e in 0..4 {
        if o.out & (1 << e) == 0 {
            continue;
        }
        let a = o.q[e];
        let b = o.q[(e + 1) & 3];
        let len = hy(b[0] - a[0], b[1] - a[1]);
        let n = outward_of(&o.q, e);
        let t = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let bays = round(len / BAY).max(1.0);
        let bay = len / bays;
        for k in 0..bays as i64 {
            let kf = k as f64;
            let m = [a[0] + t[0] * (kf + 0.5) * bay, a[1] + t[1] * (kf + 0.5) * bay];
            let pts = [[-stair::MARGIN, 0.3], [0.0, 0.3], [stair::MARGIN, 0.3], [0.0, 0.8], [0.0, 2.0]]
                .map(|[uu, d]| [m[0] + t[0] * uu + n[0] * d, m[1] + t[1] * uu + n[1] * d]);
            if !open(pts[3]) || !open(pts[4]) {
                continue;
            }
            any = true;
            if !pts.iter().any(|q| stair_ground(s, q[0], q[1]) == G::STAIR) {
                return true;
            }
        }
    }
    !any
}

fn foot_blocked(x: f64, z: f64) -> bool {
    let c = base_cell_at(x, z);
    let near = |w: &Seg, d: f64| point_seg(x, z, w.a, w.b) < d + CAPSULE_RADIUS;
    plot_in(&c, x, z).is_some()
        || ground_in(&c, x, z, false) == G::CANAL
        || c.ground.dead_ends.iter().any(|w| near(w, 0.3))
        || c.ground.yards.iter().any(|w| near(w, YARD_WALL_T / 2.0))
}

fn footprint_taken(s: &Stair) -> bool {
    let fr = |v: P2| {
        let dx = v[0] - s.at[0];
        let dz = v[1] - s.at[1];
        [dx * s.t[0] + dz * s.t[1], dx * s.n[0] + dz * s.n[1]]
    };
    let pt = |x: f64, o: f64| [s.at[0] + s.t[0] * x + s.n[0] * o, s.at[1] + s.t[1] * x + s.n[1] * o];
    let out = STAIR_DEPTH + 0.05;
    let near = |v: P2, r: f64| {
        let [x, o] = fr(v);
        hy(max_of(&[0.0, -x, x - s.len]), max_of(&[0.0, -o, o - out])) < r
    };
    let across = |w: &Seg, r: f64| seg_rect(fr(w.a), fr(w.b), 0.0, 0.0, s.len, out, r) < r;
    let mut under = vec![];
    let mut x = 0.0;
    while x <= s.len {
        for o in [0.1, STAIR_DEPTH / 2.0, STAIR_DEPTH] {
            under.push(pt(x, o));
        }
        x += 0.5;
    }
    let mut x = 0.05;
    while x < s.len {
        for o in [0.25, 0.85, 1.45, STAIR_DEPTH - 0.02] {
            let p = pt(x, o);
            if plot_in(&base_cell_at(p[0], p[1]), p[0], p[1]).is_some() {
                return true;
            }
        }
        x += 0.25;
    }
    let mut cells: Vec<Rc<CellLayout>> = vec![];
    for [x, z] in [[s.box_[0], s.box_[1]], [s.box_[2], s.box_[1]], [s.box_[0], s.box_[3]], [s.box_[2], s.box_[3]]] {
        let c = base_cell_at(x, z);
        if !cells.iter().any(|o| Rc::ptr_eq(o, &c)) {
            cells.push(c);
        }
    }
    for c in &cells {
        let g = &c.ground;
        if g.dead_ends.iter().any(|w| across(w, 0.3 + 0.05))
            || g.yards.iter().any(|w| across(w, YARD_WALL_T / 2.0 + 0.05))
        {
            return true;
        }
        if g.sheds.iter().any(|&v| near(v, SHED_W * std::f64::consts::FRAC_1_SQRT_2 + 0.05))
            || g.wells.iter().any(|&v| near(v, WELL_R + 0.05))
        {
            return true;
        }
        if g.statues.iter().any(|&v| near(v, STATUE_PLINTH * std::f64::consts::FRAC_1_SQRT_2 + 0.05))
            || g.fountains.iter().any(|&v| near(v, SQUARE_FOUNTAIN_R + 0.05))
        {
            return true;
        }
        if c.courts.iter().chain(&c.parks).chain(&c.canals).any(|q| under.iter().any(|v| in_quad(q, v[0], v[1]))) {
            return true;
        }
    }
    false
}

fn stair_over(h: &Rc<Hood>, x: f64, z: f64, pad: f64) -> bool {
    for [i, j] in blocks_over(h, x - 4.0, z - 4.0, x + 4.0, z + 4.0) {
        let blk = block_plots(h, i, j);
        let s = if blk.plots.is_empty() { None } else { block_stair(h, i, j, &blk) };
        if let Some(s) = s {
            if in_stair(&s, x, z, pad) {
                return true;
            }
        }
    }
    false
}

fn block_stair(h: &Rc<Hood>, i: i64, j: i64, blk: &Block) -> Option<Rc<Stair>> {
    blk.stair.get_or_init(|| find_stair(h, i, j, blk).map(Rc::new)).clone()
}

fn js_cmp(d: f64) -> std::cmp::Ordering {
    if d < 0.0 {
        std::cmp::Ordering::Less
    } else if d > 0.0 {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

fn find_stair(h: &Rc<Hood>, _i: i64, j: i64, blk: &Block) -> Option<Stair> {
    let seed = hash32(&[h.seed, 41, u(_i), u(j)]);
    let kept: Vec<Rc<Plot>> = blk.plots.iter().filter(|p| kept_plot(h, p)).cloned().collect();
    let mut tries: Vec<(Rc<Plot>, usize, u32)> = vec![];
    for p in &kept {
        if p.out == 0 || p.tower {
            continue;
        }
        for e in 0..4 {
            if p.out & (1 << e) == 0 || p.sw[e] < stair::STREET {
                continue;
            }
            if p.roof != Roof::Flat && (p.roof == Roof::GableS) != (e % 2 == 0) {
                continue;
            }
            if (e == 0 && canal_line(h, j)) || (e == 2 && canal_line(h, j + 1)) {
                continue;
            }
            tries.push((p.clone(), e, hash32(&[seed, 47, p.key, e as u32])));
        }
    }
    tries.sort_by(|(up, ue, uk), (vp, ve, vk)| {
        let d = up.h - vp.h;
        if d != 0.0 {
            return js_cmp(d);
        }
        let d = vp.sw[*ve] - up.sw[*ue];
        if d != 0.0 {
            return js_cmp(d);
        }
        js_cmp(*uk as f64 - *vk as f64)
    });
    for (p, e, k) in &tries {
        for dir in if k & 1 != 0 { [1.0, -1.0] } else { [-1.0, 1.0] } {
            if let Some(s) = stair_at(h, &kept, p, *e, dir) {
                return Some(s);
            }
        }
    }
    None
}

fn stair_at(h: &Hood, kept: &[Rc<Plot>], p: &Rc<Plot>, e: usize, dir: f64) -> Option<Stair> {
    let a = p.q[e];
    let b = p.q[(e + 1) & 3];
    let wall = hy(b[0] - a[0], b[1] - a[1]);
    if wall < stair::HEAD + 2.0 * stair::END {
        return None;
    }
    let uu = [(b[0] - a[0]) / wall, (b[1] - a[1]) / wall];
    let t = if dir > 0.0 { uu } else { [-uu[0], -uu[1]] };
    let n = outward_of(&p.q, e);
    let corner = if dir > 0.0 { b } else { a };
    let y0 = if street_kind(p.sw[e]) == StreetKind::Main { PAVEMENT_H } else { 0.0 };
    let plan = stair_plan(p.h - y0);
    let back = stair::END + plan.len;
    let at = [corner[0] - t[0] * back, corner[1] - t[1] * back];
    let dot = |v: P2, w: P2| (v[0] - at[0]) * w[0] + (v[1] - at[1]) * w[1];
    let mut fronts: Vec<(f64, f64, Rc<Plot>)> = vec![];
    for o in kept {
        for f in 0..4 {
            if o.out & (1 << f) == 0 {
                continue;
            }
            let c0 = o.q[f];
            let c1 = o.q[(f + 1) & 3];
            let nf = outward_of(&o.q, f);
            if nf[0] * n[0] + nf[1] * n[1] < 0.98 || dot(c0, n).abs() > stair::TOL || dot(c1, n).abs() > stair::TOL {
                continue;
            }
            fronts.push((dot(c0, t).min(dot(c1, t)), dot(c0, t).max(dot(c1, t)), o.clone()));
        }
    }
    let head = |x: f64, o: f64| [at[0] + t[0] * x + n[0] * o, at[1] + t[1] * x + n[1] * o];
    let q = p.q;
    let ridge = if p.roof == Roof::GableS { [q[3], q[0], q[1], q[2]] } else { q };
    let r0 = [(ridge[0][0] + ridge[1][0]) / 2.0, (ridge[0][1] + ridge[1][1]) / 2.0];
    let r1 = [(ridge[2][0] + ridge[3][0]) / 2.0, (ridge[2][1] + ridge[3][1]) / 2.0];
    for x in [plan.len - stair::HEAD, plan.len - stair::WALL] {
        let hp = head(x, -stair::ROOF);
        if !in_quad(&p.q, hp[0], hp[1]) {
            return None;
        }
        let h0 = head(x, 0.0);
        if p.roof != Roof::Flat
            && p.ridge - p.h > libm::tan((stair::PITCH * PI) / 180.0) * point_seg(h0[0], h0[1], r0, r1)
        {
            return None;
        }
    }
    let mut s = Stair {
        at,
        t,
        n,
        y0,
        top: p.h,
        key: p.key,
        edge: e,
        risers: plan.risers,
        rise: plan.rise,
        flights: plan.flights.clone(),
        len: plan.len,
        runs: vec![],
        box_: [0.0; 4],
    };
    s.runs = stair_runs(&s);
    let mut x = 0.0;
    while x <= plan.len + 1e-9 {
        let y = stair_surface(&s, x);
        let on: Vec<&(f64, f64, Rc<Plot>)> =
            fronts.iter().filter(|(s0, s1, _)| x >= s0 - 1e-6 && x <= s1 + 1e-6).collect();
        let into = [at[0] + t[0] * x - n[0] * stair::INTO, at[1] + t[1] * x - n[1] * stair::INTO];
        if on.is_empty() || !on.iter().all(|(_, _, o)| Rc::ptr_eq(o, p) || o.h >= y + stair::RAIL) {
            return None;
        }
        if !on.iter().any(|(_, _, o)| in_quad(&o.q, into[0], into[1])) {
            return None;
        }
        x += 0.25;
    }
    let sp = plan.len + 2.0 * stair::MARGIN;
    let k1 = sp.ceil();
    for k in 0..=k1 as i64 {
        for o in [0.4, STAIR_DEPTH + 0.3] {
            let x = -stair::MARGIN + (sp * k as f64) / k1;
            let px = at[0] + t[0] * x + n[0] * o;
            let pz = at[1] + t[1] * x + n[1] * o;
            if fabric_kept_clear(px, pz) || hood_key(px, pz) != Some(h.key) {
                return None;
            }
        }
    }
    for x in [-0.3, -0.9, -1.5] {
        for o in [0.75, 1.05] {
            let q = head(x, o);
            if foot_blocked(q[0], q[1]) {
                return None;
            }
        }
    }
    let c = [
        head(-stair::MARGIN, -0.2),
        head(plan.len + stair::MARGIN, -0.2),
        head(plan.len + stair::MARGIN, STAIR_DEPTH + 0.3),
        head(-stair::MARGIN, STAIR_DEPTH + 0.3),
    ];
    let xs = c.map(|c| c[0]);
    let zs = c.map(|c| c[1]);
    s.box_ = [min_of(&xs), min_of(&zs), max_of(&xs), max_of(&zs)];
    if footprint_taken(&s) {
        return None;
    }
    let mut os: Vec<&Rc<Plot>> = vec![p];
    for (_, _, q) in &fronts {
        if !os.iter().any(|o| Rc::ptr_eq(o, q)) {
            os.push(q);
        }
    }
    for o in os {
        if !keeps_a_door(o, &s) {
            return None;
        }
    }
    Some(s)
}

fn plot_at_in(h: &Rc<Hood>, x: f64, z: f64) -> Option<Rc<Plot>> {
    for [i, j] in blocks_over(h, x - 0.5, z - 0.5, x + 0.5, z + 0.5) {
        for p in &block_plots(h, i, j).plots {
            if in_quad(&p.q, x, z) {
                return if kept_plot(h, p) { Some(p.clone()) } else { None };
            }
        }
    }
    None
}

pub fn outward_of(q: &Quad, e: usize) -> P2 {
    let a = q[e];
    let b = q[(e + 1) & 3];
    let m = centroid(q);
    let mut n = [b[1] - a[1], -(b[0] - a[0])];
    let l = match hy(n[0], n[1]) {
        0.0 => 1.0,
        l => l,
    };
    n = [n[0] / l, n[1] / l];
    let mx = (a[0] + b[0]) / 2.0 - m[0];
    let mz = (a[1] + b[1]) / 2.0 - m[1];
    if n[0] * mx + n[1] * mz < 0.0 {
        [-n[0], -n[1]]
    } else {
        n
    }
}

// ---------------------------------------------------------------- the ground

fn park_path(x: f64, z: f64) -> bool {
    let w = 3.2;
    let p = 64.0;
    let ox = x + 9.0 * sin(z / 47.0);
    let oz = z + 9.0 * sin(x / 53.0);
    ((((ox % p) + p) % p) - p / 2.0).abs() < w / 2.0 || ((((oz % p) + p) % p) - p / 2.0).abs() < w / 2.0
}

fn near_seg(x: f64, z: f64, w: &Seg, d: f64) -> bool {
    point_seg(x, z, w.a, w.b) < d
}

pub fn fabric_ground_in(l: &CellLayout, x: f64, z: f64) -> u8 {
    ground_in(l, x, z, true)
}

fn ground_in(l: &CellLayout, x: f64, z: f64, stairs: bool) -> u8 {
    let hood_here = if l.hoods.len() == 1 { Some(l.hoods[0].clone()) } else { hood_at(x, z) };
    let Some(hood_here) = hood_here else { return G::NONE };
    if fabric_kept_clear(x, z) {
        return G::NONE;
    }
    if let Some(ps) = l.grid.get(&bucket_key((x / BUCKET).floor() as i64, (z / BUCKET).floor() as i64)) {
        if ps.iter().any(|p| in_quad(&p.q, x, z)) {
            return G::BUILDING;
        }
    }
    let g = &l.ground;
    if g.yards.iter().any(|w| near_seg(x, z, w, YARD_WALL_T / 2.0 + 0.3))
        || g.dead_ends.iter().any(|w| near_seg(x, z, w, 0.6))
        || g.sheds.iter().any(|s| (x - s[0]).abs() < SHED_W / 2.0 + 0.2 && (z - s[1]).abs() < SHED_W / 2.0 + 0.2)
        || g.wells.iter().any(|w| hy(x - w[0], z - w[1]) < WELL_R + 0.3)
    {
        return G::WALL;
    }
    let mut under = false;
    if stairs {
        for s in &l.laid().ground_stairs {
            let g = stair_ground(s, x, z);
            if g == G::STAIR {
                return g;
            }
            if g != 0 {
                under = true;
            }
        }
    }
    if under && hood_here.kind != Kind::Park {
        return G::UNDER;
    }
    if g.statues.iter().any(|s| hy(x - s[0], z - s[1]) < STATUE_PLINTH / 2.0 + 0.6)
        || g.fountains.iter().any(|f| hy(x - f[0], z - f[1]) < SQUARE_FOUNTAIN_R + 0.3)
    {
        return G::STATUE;
    }
    if l.canals.iter().any(|q| in_quad(q, x, z)) {
        return G::CANAL;
    }
    if l.courts.iter().any(|q| in_quad(q, x, z)) {
        return G::COURT;
    }
    if l.squares.iter().any(|q| in_quad(q, x, z)) {
        return G::SQUARE;
    }
    if l.parks.iter().any(|q| in_quad(q, x, z)) || hood_here.kind == Kind::Park {
        return if park_path(x, z) { G::PATH } else { G::PARK };
    }
    G::STREET
}

// ---------------------------------------------------------------- the cell, laid

fn base_cell(r: i32, c: i32) -> Rc<CellLayout> {
    cached(&CELLS, (r, c), || make_cell(r, c))
}

fn lay_ways(l: &CellLayout) -> Laid {
    let x0 = (l.c as f64 - HALF) * B;
    let z0 = (l.r as f64 - HALF) * B;
    let x1 = x0 + B;
    let z1 = z0 + B;
    let mut laid = Laid::default();
    for (h, i, j, blk, mine) in &l.ways {
        let stair = if box_near(&blk.corners, x0 - 6.0, z0 - 6.0, x1 + 6.0, z1 + 6.0) {
            block_stair(h, *i, *j, blk)
        } else {
            None
        };
        if let Some(s) = stair {
            laid.near_stairs.push(s.clone());
            if s.box_[0] < x1 + MARGIN && s.box_[2] > x0 - MARGIN && s.box_[1] < z1 + MARGIN && s.box_[3] > z0 - MARGIN
            {
                laid.ground_stairs.push(s.clone());
            }
            let m = stair_middle(&s);
            if m[0] >= x0 && m[0] < x1 && m[1] >= z0 && m[1] < z1 {
                laid.stairs.push(s);
            }
        }
        if *mine {
            ways_of(h, *i, *j, blk, &mut laid.bridges);
        }
    }
    laid
}

/// fabricCell: a cell's layout with its stairs and bridges laid.
pub fn fabric_cell(r: i32, c: i32) -> Rc<CellLayout> {
    let l = base_cell(r, c);
    l.laid.get_or_init(|| lay_ways(&l));
    l
}

/// One street's run of points inside a cell (fabricStreetsIn).
#[derive(Clone, Copy, Debug)]
pub struct Street {
    pub a: P2,
    pub b: P2,
    pub w: f64,
    pub kind: StreetKind,
}

pub fn fabric_streets_in(r: i32, c: i32) -> Vec<Street> {
    let l = fabric_cell(r, c);
    let x0 = (c as f64 - HALF) * B;
    let z0 = (r as f64 - HALF) * B;
    let x1 = x0 + B;
    let z1 = z0 + B;
    let step = 4.0;
    let mut out = vec![];
    let in_cell = |p: P2| p[0] >= x0 && p[0] < x1 && p[1] >= z0 && p[1] < z1;
    for h in &l.hoods {
        if h.kind == Kind::Park {
            continue;
        }
        let pts: Vec<P2> = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].iter().map(|&[x, z]| to_frame(h, x, z)).collect();
        let wrapped = || {
            let am = pts[0][0];
            pts.iter().map(|p| wrap_angle(p[0], am)).collect::<Vec<f64>>()
        };
        for axis in [0u32, 1] {
            let other = 1 - axis as usize;
            let (lo, hi);
            if h.kind == Kind::Polar {
                if axis == 0 {
                    let as_ = wrapped();
                    (lo, hi) = (min_of(&as_) - h.spoke0, max_of(&as_) - h.spoke0);
                } else {
                    let rs: Vec<f64> = pts.iter().map(|p| p[1]).collect();
                    (lo, hi) = (min_of(&rs), max_of(&rs));
                }
            } else {
                let vs: Vec<f64> = pts.iter().map(|p| p[axis as usize]).collect();
                (lo, hi) = (min_of(&vs) - h.warp, max_of(&vs) + h.warp);
            }
            let [i0, i1] = line_range(h, axis, lo, hi);
            let os: Vec<f64> = pts.iter().map(|p| p[other]).collect();
            for i in i0..=i1 {
                let line = line_of(h, axis, i);
                if !(line.w > ALLEY + 0.01) {
                    continue;
                }
                let mut run: Option<(P2, P2, u32)> = None;
                let mut emit = |run: &mut Option<(P2, P2, u32)>| {
                    if let Some((a, b, n)) = *run {
                        if n > 1 {
                            out.push(Street { a, b, w: line.w, kind: street_kind(line.w) });
                        }
                    }
                    *run = None;
                };
                let (o_lo, o_hi) = if h.kind == Kind::Polar && axis == 1 {
                    let as_ = wrapped();
                    (min_of(&as_), max_of(&as_))
                } else {
                    (min_of(&os) - h.warp, max_of(&os) + h.warp)
                };
                let steps = if h.kind == Kind::Polar && axis == 1 {
                    (((o_hi - o_lo) * line.at.max(1.0)) / step).ceil()
                } else {
                    ((o_hi - o_lo) / step).ceil()
                };
                for k in 0..=steps as i64 {
                    let o = o_lo + ((o_hi - o_lo) * k as f64) / steps.max(1.0);
                    let p = if axis == 0 { from_frame(h, line.at, o) } else { from_frame(h, o, line.at) };
                    let ok = in_cell(p)
                        && hood_key(p[0], p[1]) == Some(h.key)
                        && fabric_ground_in(&l, p[0], p[1]) == G::STREET;
                    if ok {
                        match &mut run {
                            None => run = Some((p, p, 1)),
                            Some((_, b, n)) => {
                                *b = p;
                                *n += 1;
                            }
                        }
                    } else {
                        emit(&mut run);
                    }
                }
                emit(&mut run);
            }
        }
    }
    out
}

// ---------------------------------------------------------------- the ground's tiles, shut and trees

const ORCHARD_PATCH: f64 = 96.0;
const ORCHARD_TILE: f64 = 6.4;

/// fabricTileOf: a ground's tile (-1 where the fabric lays none).
pub fn fabric_tile_of(g: u8, x: f64, z: f64) -> i32 {
    match g {
        G::NONE => -1,
        G::CANAL => 0,
        G::PARK => 2,
        G::COURT if hood_at(x, z).is_some_and(|h| h.style.garden) => 2,
        _ => 3,
    }
}

/// fabricClosedOf: does a ground shut the automap.
pub fn fabric_closed_of(g: u8) -> bool {
    matches!(g, G::BUILDING | G::COURT | G::WALL | G::STAIR | G::STATUE | G::CANAL)
}

fn floor_u32(v: f64) -> u32 {
    v.floor() as i64 as u32
}

/// fabricTreeOf: a court's or a park's tree, or -1.
pub fn fabric_tree_of(g: u8, x: f64, z: f64, trees: &[i32]) -> i32 {
    let hh = hash32(&[SALT, floor_u32(x), floor_u32(z), 19]);
    let pick = trees[(hh >> 3) as usize % trees.len()];
    let orchard = || hash32(&[SALT, floor_u32(x / ORCHARD_PATCH), floor_u32(z / ORCHARD_PATCH), 29]) % 3 == 0;
    let row = || (x / ORCHARD_TILE).floor() % 2.0 == 0.0 && (z / ORCHARD_TILE).floor() % 2.0 == 0.0;
    if g == G::COURT {
        let hood = hood_at(x, z);
        let garden = hood.as_ref().is_some_and(|h| h.style.garden);
        if garden && hood.as_ref().is_some_and(|h| h.district == District::Elven) && orchard() {
            return if row() { pick } else { -1 };
        }
        return if hh % (if garden { 5 } else { 11 }) == 0 { pick } else { -1 };
    }
    if g == G::PARK {
        if orchard() {
            return if row() { pick } else { -1 };
        }
        let grove = sin(x / 61.0) * sin(z / 57.0) + sin((x + z) / 91.0) * 0.6;
        return if (grove > 0.55 && hh % 3 == 0) || hh % 41 == 0 { pick } else { -1 };
    }
    -1
}
