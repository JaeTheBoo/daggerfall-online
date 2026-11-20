//! imperialCity.js's plan laws: the city's measures, its districts, land, roads and walls, and the plan's cells. Pure
//! functions of the city's metres (x east, z south, a bearing clockwise from north), kept in the JS's own arithmetic so
//! the fabric built on them matches the bake bit for bit.

// The JS's own tests kept as written: `!(a < b)` is true for NaN, `x % n == 0` reads as the JS's.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_clamp
)]

use super::imperial::{polar, IMPERIAL_CELLS};
use super::js::{atan2, hypot, sin, PI};
use super::mournhold::BLOCK_M;
use std::sync::OnceLock;

pub const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;

/// The measures the fabric reads (imperialCity.js IMPERIAL).
pub mod m {
    pub const PLAZA: f64 = 300.0;
    pub const WAY_R0: f64 = 2140.0;
    pub const WAY_R1: f64 = 2180.0;
    pub const PALACE_WALL_R: f64 = 2300.0;
    pub const PALACE_WALL_THICK: f64 = 8.0;
    pub const PALACE_WALL_TOWER_R: f64 = 8.0;
    pub const CITY_WALL_R: f64 = 6900.0;
    pub const CITY_WALL_THICK: f64 = 14.0;
    pub const CITY_WALL_TOWER_R: f64 = 16.0;
    pub const CITY_WALL_WATCH_R: f64 = 26.0;
    pub const RINGS: [f64; 3] = [3450.0, 4600.0, 5750.0];
    pub const RING_W: f64 = 20.0;
    pub const RADIALS: [f64; 2] = [15.0, 45.0];
    pub const RADIAL_W: f64 = 16.0;
    pub const DISTRICT_WALL_THICK: f64 = 6.0;
    pub const DISTRICT_WALL_GATES: [f64; 3] = [0.25, 0.5, 0.75];
    pub const ISLE: f64 = 7900.0;
    pub const LAKE: f64 = 10000.0;
    pub const MOUTH: f64 = 1228.8;
    pub const AVENUE_W: f64 = 30.0;
    pub const HEART: f64 = 4600.0;
    pub const ARENA_B: f64 = 90.0;
    pub const ARENA_R: f64 = 4600.0;
    pub const TEMPLE_B: f64 = 210.0;
    pub const TEMPLE_R: f64 = 4400.0;
    pub const TEMPLE_W: f64 = 60.0;
    pub const TEMPLE_L: f64 = 130.0;
    pub const TEMPLE_TOWER_S: f64 = 14.0;
    pub const STATUE_B: f64 = 270.0;
    pub const STATUE_R: f64 = 4600.0;
    pub const STATUE_PLAZA: f64 = 110.0;
    pub const PRISON_B: f64 = 45.0;
    pub const PRISON_R: f64 = 7400.0;
    pub const PRISON_HALF: f64 = 300.0;
    pub const UNI_B: f64 = 135.0;
    pub const UNI_R: f64 = 7500.0;
    pub const UNI_HALF: f64 = 340.0;
    pub const UNI_TOWER: f64 = 14.0;
    pub const UNI_SPIRE_R: f64 = 24.0;
    pub const UNI_HALL: f64 = 90.0;
    pub const WATERFRONT_B0: f64 = 158.0;
    pub const WATERFRONT_B1: f64 = 202.0;
    pub const WATERFRONT_R1: f64 = 8100.0;
    pub const PIER_TO: f64 = 8450.0;
    pub const BRIDGE_B: f64 = 270.0;
    pub const BRIDGE_W: f64 = 24.0;
    pub const BRIDGE_LANDING: f64 = 40.0;
    pub const DIVINES_B: f64 = 150.0;
    pub const DIVINES_R: f64 = 4600.0;
    pub const DIVINES_COURT: f64 = 70.0;
    pub const DIVINES_RING: f64 = 40.0;
    pub const POOL_B: f64 = 330.0;
    pub const POOL_R: f64 = 4600.0;
    pub const POOL_R0: f64 = 70.0;
    pub const MARKET_B: f64 = 30.0;
    pub const MARKET_R: f64 = 4600.0;
    pub const MARKET_HALF: f64 = 90.0;
    pub const CAUSEWAY: f64 = 30.0;
}
use m::*;

/// The Waterfront's gate in the city wall.
pub const WATERFRONT_GATE: f64 = 195.0;

/// The districts the plan names (imperialCity.js's strings).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum District {
    Market,
    Arena,
    Arboretum,
    Temple,
    Talos,
    Elven,
    Palace,
    Prison,
    University,
    Waterfront,
    CityIsle,
    Shore,
}

/// IMPERIAL_SECTORS: the six districts in the city wall and the bearing each sector begins at.
pub const IMPERIAL_SECTORS: [(District, f64); 6] = [
    (District::Market, 0.0),
    (District::Arena, 60.0),
    (District::Arboretum, 120.0),
    (District::Temple, 180.0),
    (District::Talos, 240.0),
    (District::Elven, 300.0),
];

pub type P2 = [f64; 2];

/// JS `Math.hypot(a, b)`.
pub fn hy(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}

pub fn imperial_bearing(x: f64, z: f64) -> f64 {
    let b = (atan2(x, -z) * 180.0) / PI;
    if b < 0.0 {
        b + 360.0
    } else {
        b
    }
}

fn in_box(x: f64, z: f64, c: P2, h: f64) -> bool {
    (x - c[0]).abs() <= h && (z - c[1]).abs() <= h
}

/// JS `Math.max`/`Math.min` over several numbers (NaN never arises here).
pub fn max_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
pub fn min_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::INFINITY, f64::min)
}

pub fn rect_radii(x0: f64, z0: f64, x1: f64, z1: f64) -> [f64; 2] {
    let nx = if x0 > 0.0 {
        x0
    } else if x1 < 0.0 {
        x1
    } else {
        0.0
    };
    let nz = if z0 > 0.0 {
        z0
    } else if z1 < 0.0 {
        z1
    } else {
        0.0
    };
    [hy(nx, nz), hy(x0.abs().max(x1.abs()), z0.abs().max(z1.abs()))]
}

pub fn point_seg(px: f64, pz: f64, a: P2, b: P2) -> f64 {
    let [ax, az] = a;
    let [bx, bz] = b;
    let dx = bx - ax;
    let dz = bz - az;
    let l2 = dx * dx + dz * dz;
    let t = if l2 != 0.0 { (((px - ax) * dx + (pz - az) * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
    hy(px - ax - t * dx, pz - az - t * dz)
}

fn cross(p: P2, q: P2, r: P2, s: P2) -> bool {
    let d = (q[0] - p[0]) * (s[1] - r[1]) - (q[1] - p[1]) * (s[0] - r[0]);
    if d == 0.0 {
        return false;
    }
    let t = ((r[0] - p[0]) * (s[1] - r[1]) - (r[1] - p[1]) * (s[0] - r[0])) / d;
    let u = ((r[0] - p[0]) * (q[1] - p[1]) - (r[1] - p[1]) * (q[0] - p[0])) / d;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

pub fn seg_rect(a: P2, b: P2, x0: f64, z0: f64, x1: f64, z1: f64, cap: f64) -> f64 {
    let bx = max_of(&[0.0, x0 - a[0].max(b[0]), a[0].min(b[0]) - x1]);
    let bz = max_of(&[0.0, z0 - a[1].max(b[1]), a[1].min(b[1]) - z1]);
    let bx_ = hy(bx, bz);
    if bx_ >= cap {
        return bx_;
    }
    let inside = |p: P2| p[0] >= x0 && p[0] <= x1 && p[1] >= z0 && p[1] <= z1;
    if inside(a) || inside(b) {
        return 0.0;
    }
    let cs = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
    let edges = [(cs[0], cs[1]), (cs[1], cs[2]), (cs[2], cs[3]), (cs[3], cs[0])];
    if edges.iter().any(|&(r, s)| cross(a, b, r, s)) {
        return 0.0;
    }
    let mut v: Vec<f64> = cs.iter().map(|&[x, z]| point_seg(x, z, a, b)).collect();
    for &(r, s) in &edges {
        v.push(point_seg(a[0], a[1], r, s));
        v.push(point_seg(b[0], b[1], r, s));
    }
    min_of(&v)
}

pub fn rect_point(x0: f64, z0: f64, x1: f64, z1: f64, p: P2) -> f64 {
    hy(max_of(&[x0 - p[0], 0.0, p[0] - x1]), max_of(&[z0 - p[1], 0.0, p[1] - z1]))
}

fn rect_box(x0: f64, z0: f64, x1: f64, z1: f64, c: P2, h: f64) -> bool {
    x1 >= c[0] - h && x0 <= c[0] + h && z1 >= c[1] - h && z0 <= c[1] + h
}

pub fn district_wall_lines() -> Vec<[P2; 2]> {
    IMPERIAL_SECTORS.iter().map(|&(_, b)| [polar(b, PALACE_WALL_R), polar(b, CITY_WALL_R)]).collect()
}

pub fn district_wall_gates() -> Vec<P2> {
    district_wall_lines()
        .iter()
        .flat_map(|&[a, b]| DISTRICT_WALL_GATES.map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]))
        .collect()
}

pub fn avenue_lines() -> Vec<[P2; 2]> {
    IMPERIAL_SECTORS.iter().map(|&(_, b)| [polar(b + 30.0, PALACE_WALL_R), polar(b + 30.0, CITY_WALL_R)]).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RoadKind {
    Avenue,
    Radial,
    Ring,
    Way,
}

/// A road: a radial's bearing `b` or a ring's radius `r` (the other 0), and its width.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Road {
    pub kind: RoadKind,
    pub b: f64,
    pub r: f64,
    pub w: f64,
}

pub fn imperial_roads() -> &'static [Road] {
    static R: OnceLock<Vec<Road>> = OnceLock::new();
    R.get_or_init(|| {
        let mut out = vec![];
        for &(_, b) in &IMPERIAL_SECTORS {
            out.push(Road { kind: RoadKind::Avenue, b: b + 30.0, r: 0.0, w: AVENUE_W });
        }
        for &(_, b) in &IMPERIAL_SECTORS {
            for o in RADIALS {
                out.push(Road { kind: RoadKind::Radial, b: b + o, r: 0.0, w: RADIAL_W });
            }
        }
        for r in RINGS {
            out.push(Road { kind: RoadKind::Ring, b: 0.0, r, w: RING_W });
        }
        out.push(Road { kind: RoadKind::Way, b: 0.0, r: (WAY_R0 + WAY_R1) / 2.0, w: WAY_R1 - WAY_R0 });
        out
    })
}

/// JS `((((b - rb) % 360) + 540) % 360) - 180`.
fn bearing_off(b: f64, rb: f64) -> f64 {
    ((((b - rb) % 360.0) + 540.0) % 360.0) - 180.0
}

pub fn road_distance(x: f64, z: f64, road: &Road) -> f64 {
    let rr = hy(x, z);
    if matches!(road.kind, RoadKind::Ring | RoadKind::Way) {
        return (rr - road.r).abs();
    }
    if !(PALACE_WALL_R..=CITY_WALL_R).contains(&rr) {
        return f64::INFINITY;
    }
    let db = bearing_off(imperial_bearing(x, z), road.b);
    if db.abs() >= 90.0 {
        f64::INFINITY
    } else {
        rr * sin((db.abs() * PI) / 180.0)
    }
}

pub fn imperial_roads_near(x0: f64, z0: f64, x1: f64, z1: f64, pad: f64) -> Option<Vec<Road>> {
    let [rmin, rmax] = rect_radii(x0, z0, x1, z1);
    let mut out = vec![];
    let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [(x0 + x1) / 2.0, (z0 + z1) / 2.0]];
    let diag = hy(x1 - x0, z1 - z0);
    for road in imperial_roads() {
        let reach = road.w / 2.0 + pad;
        if matches!(road.kind, RoadKind::Ring | RoadKind::Way) {
            if rmin < road.r + reach && rmax > road.r - reach {
                out.push(*road);
            }
            continue;
        }
        if rmax < PALACE_WALL_R || rmin > CITY_WALL_R {
            continue;
        }
        let d = min_of(
            &corners
                .iter()
                .map(|&[x, z]| {
                    let rr = hy(x, z);
                    let db = bearing_off(imperial_bearing(x, z), road.b).abs();
                    if db >= 90.0 {
                        f64::INFINITY
                    } else {
                        rr * sin((db * PI) / 180.0)
                    }
                })
                .collect::<Vec<_>>(),
        );
        if d < reach + diag {
            out.push(*road);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn imperial_road_at(x: f64, z: f64, pad: f64, roads: Option<&[Road]>) -> Option<Road> {
    roads.unwrap_or(imperial_roads()).iter().find(|r| road_distance(x, z, r) < r.w / 2.0 + pad).copied()
}

pub fn district_heart(d: District) -> Option<P2> {
    let s = IMPERIAL_SECTORS.iter().find(|(n, _)| *n == d)?;
    Some(if d == District::Temple { polar(TEMPLE_B, TEMPLE_R) } else { polar(s.1 + 30.0, HEART) })
}

pub fn divines_at() -> P2 {
    polar(DIVINES_B, DIVINES_R)
}

pub fn divine_plinths() -> Vec<P2> {
    let [x, z] = divines_at();
    (0..8)
        .map(|i| {
            let [dx, dz] = polar(DIVINES_B + 22.5 + i as f64 * 45.0, DIVINES_RING);
            [x + dx, z + dz]
        })
        .collect()
}

pub fn prison_gates() -> [[f64; 2]; 2] {
    [[2.0, PRISON_HALF], [3.0, PRISON_HALF]]
}

pub fn university_gates() -> [[f64; 2]; 2] {
    [[0.0, UNI_HALF * 1.65], [3.0, UNI_HALF * 0.35]]
}

pub fn compound_gate_at([x, z]: P2, half: f64, [side, along]: [f64; 2], out: f64) -> P2 {
    if side == 0.0 {
        [x + half - along, z - half - out]
    } else if side == 1.0 {
        [x + half + out, z + half - along]
    } else if side == 2.0 {
        [x - half + along, z + half + out]
    } else {
        [x - half - out, z - half + along]
    }
}

pub fn prison_gate_at() -> P2 {
    compound_gate_at(polar(PRISON_B, PRISON_R), PRISON_HALF, prison_gates()[0], 2.0)
}

pub fn university_gates_at() -> Vec<P2> {
    university_gates().iter().map(|&g| compound_gate_at(polar(UNI_B, UNI_R), UNI_HALF, g, 2.0)).collect()
}

pub fn causeway_lines() -> Vec<[P2; 2]> {
    let mut out = vec![[polar(PRISON_B, CITY_WALL_R), prison_gate_at()]];
    for g in university_gates_at() {
        out.push([polar(UNI_B, CITY_WALL_R), g]);
    }
    out.push([polar(WATERFRONT_GATE, CITY_WALL_R), polar(WATERFRONT_GATE, WATERFRONT_R1 - 30.0)]);
    out
}

pub fn bridge_line() -> [P2; 2] {
    [polar(BRIDGE_B, CITY_WALL_R), polar(BRIDGE_B, LAKE + BRIDGE_LANDING)]
}

fn land_compounds() -> &'static [P2; 2] {
    static C: OnceLock<[P2; 2]> = OnceLock::new();
    C.get_or_init(|| [polar(PRISON_B, PRISON_R), polar(UNI_B, UNI_R)])
}

pub fn imperial_land(x: f64, z: f64) -> bool {
    let r = hy(x, z);
    if r >= LAKE && z > 0.0 && x.abs() < MOUTH {
        return false;
    }
    if r <= ISLE || r >= LAKE {
        return true;
    }
    let [prison, university] = *land_compounds();
    if in_box(x, z, prison, PRISON_HALF + 24.0) || in_box(x, z, university, UNI_HALF + 24.0) {
        return true;
    }
    let b = imperial_bearing(x, z);
    b >= WATERFRONT_B0 && b <= WATERFRONT_B1 && r <= WATERFRONT_R1
}

pub fn imperial_district_at(x: f64, z: f64) -> Option<District> {
    let r = hy(x, z);
    if r < PALACE_WALL_R {
        return Some(District::Palace);
    }
    if r < CITY_WALL_R {
        let b = imperial_bearing(x, z);
        return Some(IMPERIAL_SECTORS[((b / 60.0).floor() as usize).min(5)].0);
    }
    if in_box(x, z, polar(PRISON_B, PRISON_R), PRISON_HALF + 24.0) {
        return Some(District::Prison);
    }
    if in_box(x, z, polar(UNI_B, UNI_R), UNI_HALF + 24.0) {
        return Some(District::University);
    }
    if !imperial_land(x, z) {
        return None;
    }
    if r >= LAKE {
        return Some(District::Shore);
    }
    let b = imperial_bearing(x, z);
    Some(if b >= WATERFRONT_B0 && b <= WATERFRONT_B1 { District::Waterfront } else { District::CityIsle })
}

pub fn imperial_arena_cell() -> [i32; 2] {
    let [x, z] = polar(ARENA_B, ARENA_R);
    [(z / BLOCK_M + HALF).floor() as i32, (x / BLOCK_M + HALF).floor() as i32]
}

pub fn imperial_arena_at() -> P2 {
    let [r, c] = imperial_arena_cell();
    [(c as f64 - HALF + 0.5) * BLOCK_M, (r as f64 - HALF + 0.5) * BLOCK_M]
}

pub fn university_tower_at() -> P2 {
    let [x, z] = polar(UNI_B, UNI_R);
    [x + UNI_HALF * 0.55, z - UNI_HALF * 0.55]
}

pub fn university_hall_at() -> P2 {
    let [x, z] = polar(UNI_B, UNI_R);
    [x - UNI_HALF * 0.5, z + UNI_HALF * 0.5]
}

/// The city's fixed points the fabric reads (imperialGeo's).
pub struct Geo {
    pub temple: P2,
    pub statue: P2,
    pub pool: P2,
    pub market: P2,
    pub divines: P2,
    pub ways: Vec<[P2; 2]>,
    pub bridge: [P2; 2],
    pub walls: Vec<[P2; 2]>,
    pub avenues: Vec<[P2; 2]>,
    pub wall_gates: Vec<P2>,
    pub arena: P2,
}

pub fn imperial_geo() -> &'static Geo {
    static G: OnceLock<Geo> = OnceLock::new();
    G.get_or_init(|| {
        let mut ways = causeway_lines();
        ways.push(bridge_line());
        Geo {
            temple: polar(TEMPLE_B, TEMPLE_R),
            statue: polar(STATUE_B, STATUE_R),
            pool: polar(POOL_B, POOL_R),
            market: polar(MARKET_B, MARKET_R),
            divines: divines_at(),
            ways,
            bridge: bridge_line(),
            walls: district_wall_lines(),
            avenues: avenue_lines(),
            wall_gates: district_wall_gates(),
            arena: imperial_arena_at(),
        }
    })
}

/// Where the city's own landmarks stand, by a rectangle of the plan (imperialReserved).
pub fn imperial_reserved(x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
    let [rmin, rmax] = rect_radii(x0, z0, x1, z1);
    if rmin < PALACE_WALL_R + PALACE_WALL_THICK / 2.0 + PALACE_WALL_TOWER_R + 2.0 {
        return true;
    }
    let mm = CITY_WALL_THICK / 2.0 + CITY_WALL_WATCH_R + 2.0;
    if rmin < CITY_WALL_R + mm && rmax > CITY_WALL_R - mm {
        return true;
    }
    let g = imperial_geo();
    let dw = DISTRICT_WALL_THICK / 2.0 + 3.0;
    if g.walls.iter().any(|&[a, b]| seg_rect(a, b, x0, z0, x1, z1, dw) < dw) {
        return true;
    }
    if rmax > PALACE_WALL_R && rmin < CITY_WALL_R {
        for road in imperial_roads() {
            let reach = road.w / 2.0 + 4.0;
            if road.kind == RoadKind::Ring {
                if rmin < road.r + reach && rmax > road.r - reach {
                    return true;
                }
            } else if road.kind != RoadKind::Way
                && seg_rect(polar(road.b, PALACE_WALL_R), polar(road.b, CITY_WALL_R), x0, z0, x1, z1, reach) < reach
            {
                return true;
            }
        }
    }
    if rect_point(x0, z0, x1, z1, divines_at()) < DIVINES_COURT + 4.0 {
        return true;
    }
    // The ways' fourth (the Waterfront's causeway) is measured at the bridge's width, as the JS does.
    if g.ways.iter().enumerate().any(|(i, &[a, b])| {
        let w = (if i == 3 { BRIDGE_W } else { CAUSEWAY }) / 2.0 + 4.0;
        seg_rect(a, b, x0, z0, x1, z1, w) < w
    }) {
        return true;
    }
    if rect_point(x0, z0, x1, z1, polar(TEMPLE_B, TEMPLE_R))
        < hy(TEMPLE_W / 2.0 + TEMPLE_TOWER_S, TEMPLE_L / 2.0 + TEMPLE_TOWER_S) + 6.0
    {
        return true;
    }
    if rect_point(x0, z0, x1, z1, polar(STATUE_B, STATUE_R)) < STATUE_PLAZA + 4.0
        || rect_point(x0, z0, x1, z1, polar(POOL_B, POOL_R)) < POOL_R0 + 8.0
        || rect_box(x0, z0, x1, z1, polar(MARKET_B, MARKET_R), MARKET_HALF)
        || rect_box(x0, z0, x1, z1, polar(PRISON_B, PRISON_R), PRISON_HALF + 24.0)
    {
        return true;
    }
    let uc = polar(UNI_B, UNI_R);
    let um = UNI_TOWER + 4.0;
    let inner = UNI_HALF - um;
    if rect_box(x0, z0, x1, z1, uc, UNI_HALF + um)
        && !(x0 >= uc[0] - inner && x1 <= uc[0] + inner && z0 >= uc[1] - inner && z1 <= uc[1] + inner)
    {
        return true;
    }
    if rect_point(x0, z0, x1, z1, university_tower_at()) < UNI_SPIRE_R + 6.0
        || rect_point(x0, z0, x1, z1, university_hall_at()) < UNI_HALL / 2.0 + 6.0
    {
        return true;
    }
    let b0 = imperial_bearing((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    rmax > WATERFRONT_R1 - 40.0 && rmin < PIER_TO + 6.0 && b0 >= WATERFRONT_B0 - 4.0 && b0 <= WATERFRONT_B1 + 4.0
}

/// A cell's square, the city's metres.
pub fn imperial_cell_rect(r: i32, c: i32) -> [f64; 4] {
    let (r, c) = (r as f64, c as f64);
    [(c - HALF) * B, (r - HALF) * B, (c - HALF + 1.0) * B, (r - HALF + 1.0) * B]
}

fn land_share(x0: f64, z0: f64) -> u8 {
    let mut n = 0;
    for i in 0..5 {
        for j in 0..5 {
            if imperial_land(x0 + (i as f64 + 0.5) * (B / 5.0), z0 + (j as f64 + 0.5) * (B / 5.0)) {
                n += 1;
            }
        }
    }
    match n {
        0 => 0,
        25 => 2,
        _ => 1,
    }
}

/// One cell of the plan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Lake,
    Open,
    Arena,
    Own,
}

/// cellOf: the plan's cell at a row and column, or None off the plan.
pub fn imperial_cell(r: i32, c: i32) -> Option<Cell> {
    if r < 0 || c < 0 || r >= IMPERIAL_CELLS || c >= IMPERIAL_CELLS {
        return None;
    }
    let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let land = land_share(x0, z0);
    if land == 0 {
        return Some(if imperial_reserved(x0, z0, x1, z1) { Cell::Own } else { Cell::Lake });
    }
    if land == 2 && imperial_district_at(xm, zm) == Some(District::Shore) {
        return Some(Cell::Open);
    }
    if [r, c] == imperial_arena_cell() {
        return Some(Cell::Arena);
    }
    Some(Cell::Own)
}

// ---------------------------------------------------------------- the ground's laws (imperialTile, imperialClosed,
// imperialTree)

/// The plan's own hash salt (imperialCity.js SALT).
pub const PLAN_SALT: u32 = 0x1c11;
/// The land past the far shore's tile (OPEN_TILE).
pub const OPEN_TILE: i32 = 63;
/// The gardens' statues' plinth (imperialCity.js STATUE_PLINTH).
pub const GARDEN_STATUE_PLINTH: f64 = 2.8;
pub const IMPERIAL_TREES: [i32; 4] = [12, 15, 16, 18];

const TOWER_PLINTH_R: f64 = 160.0;
const TOMBS_R: f64 = 2080.0;
const TOMBS_N: f64 = 24.0;
const TOMBS_W: f64 = 26.0;
const TOMBS_PODIUM: f64 = 3.0;
const TOMBS_WALK: f64 = 10.0;
const PALACE_R0: f64 = 312.0;
const PALACE_R1: f64 = 352.0;
const PALACE_SIDES: f64 = 12.0;
const PALACE_GATE: f64 = 26.0;
const PAVILION_R: f64 = 16.0;
const TERRACE: f64 = 16.0;
const GARDEN_EVERY: f64 = 30.0;
const GARDEN_PATH: f64 = 14.0;
const GARDEN_WALKS: [f64; 2] = [900.0, 1500.0];
const GARDEN_WALK: f64 = 8.0;
const FOUNTAIN_R: f64 = 9.0;
const FOUNTAIN_ROUND: f64 = 6.0;
const STATUE_EVERY: f64 = 160.0;
const STATUE_OFF: f64 = 9.5;
const ROW_OFF: f64 = 16.0;
const ROW_EVERY: f64 = 12.8;
pub const TALOS_PLINTH: f64 = 22.0;
const DIVINE_PLINTH: f64 = 3.6;
const DIVINES_TALOS_PLINTH: f64 = 9.0;
pub const PRISON_BASTION_R: f64 = 30.0;
pub const PRISON_TOWER: f64 = 18.0;
pub const PALACE_WALL_TOWER: f64 = PALACE_WALL_TOWER_R;

fn rad(d: f64) -> f64 {
    (d * PI) / 180.0
}

/// The city's points the ground's laws read (more of imperialGeo's).
pub struct Points {
    pub plinths: Vec<P2>,
    pub prison: P2,
    pub uni: P2,
    pub uni_tower: P2,
    pub uni_hall: P2,
    pub fountains: Vec<P2>,
    pub statues: Vec<P2>,
}

pub fn imperial_points() -> &'static Points {
    static P: OnceLock<Points> = OnceLock::new();
    P.get_or_init(|| Points {
        plinths: divine_plinths(),
        prison: polar(PRISON_B, PRISON_R),
        uni: polar(UNI_B, UNI_R),
        uni_tower: university_tower_at(),
        uni_hall: university_hall_at(),
        fountains: super::imperial::palace_fountains(),
        statues: super::imperial::palace_statues().iter().map(|s| [s[0], s[1]]).collect(),
    })
}

pub fn garden_path_distance(x: f64, z: f64) -> [f64; 2] {
    let r = hy(x, z);
    let b = imperial_bearing(x, z);
    let pb = (super::js::round(b / GARDEN_EVERY) * GARDEN_EVERY) % 360.0;
    if r < PALACE_R1 || r > WAY_R0 {
        return [f64::INFINITY, pb];
    }
    [(r * sin(rad(b - pb))).abs(), pb]
}

fn tomb_bearing(i: f64) -> f64 {
    22.5 + i * (360.0 / TOMBS_N)
}

pub fn tomb_frame(x: f64, z: f64, i: f64) -> P2 {
    let b = rad(tomb_bearing(i));
    let [tx, tz] = polar(tomb_bearing(i), TOMBS_R);
    let (dx, dz) = (x - tx, z - tz);
    [dx * sin(b) - dz * super::js::cos(b), dx * super::js::cos(b) + dz * sin(b)]
}

pub fn nearest_tomb(x: f64, z: f64) -> f64 {
    ((super::js::round((imperial_bearing(x, z) - 22.5) / (360.0 / TOMBS_N)) % TOMBS_N) + TOMBS_N) % TOMBS_N
}

fn palace_outer() -> f64 {
    PALACE_R1 / super::js::cos(PI / PALACE_SIDES)
}

pub fn in_palace(x: f64, z: f64) -> bool {
    let r = hy(x, z);
    if r < PALACE_R0 - 1.0 || r > palace_outer() + PAVILION_R + 1.0 {
        return false;
    }
    let step = 360.0 / PALACE_SIDES;
    let b = imperial_bearing(x, z);
    let mid = super::js::round(b / step) * step;
    let d = rad(b - mid);
    let across = r * super::js::cos(d);
    let along = r * sin(d);
    if super::imperial::palace_pillars().iter().any(|&[cx, cz]| hy(x - cx, z - cz) < PAVILION_R + 0.5) {
        return true;
    }
    if across < PALACE_R0 - 0.5 || across > PALACE_R1 + 0.5 {
        return false;
    }
    !(super::imperial::palace_gates().iter().any(|g| ((((mid - g) % 360.0) + 360.0) % 360.0).abs() < 1e-6)
        && along.abs() < PALACE_GATE / 2.0 - 0.5)
}

fn palace_ground(x: f64, z: f64, r: f64) -> i32 {
    if r < palace_outer() + PAVILION_R + TERRACE {
        return 3;
    }
    if r > WAY_R1 {
        return 2;
    }
    if garden_path_distance(x, z)[0] < GARDEN_PATH / 2.0 {
        return 3;
    }
    for w in GARDEN_WALKS {
        if (r - w).abs() < GARDEN_WALK / 2.0 {
            return 3;
        }
        if (r - w).abs() < FOUNTAIN_R + FOUNTAIN_ROUND {
            for b in super::imperial::garden_paths() {
                let [fx, fz] = polar(b, w);
                if hy(x - fx, z - fz) < FOUNTAIN_R + FOUNTAIN_ROUND {
                    return 3;
                }
            }
        }
    }
    if r > TOMBS_R - TOMBS_W && r < WAY_R0 + 1.0 {
        let [f, s] = tomb_frame(x, z, nearest_tomb(x, z));
        let h = TOMBS_W / 2.0 + TOMBS_PODIUM;
        if s.abs() < h && f > -h && f < h {
            return 3;
        }
        if s.abs() < TOMBS_WALK / 2.0 && f >= 0.0 {
            return 3;
        }
    }
    2
}

/// imperialTile: the plan's own ground tile at a point, or -1 where the fabric's law decides.
pub fn imperial_tile(x: f64, z: f64) -> i32 {
    if !imperial_land(x, z) {
        return 0;
    }
    let r = hy(x, z);
    if r >= LAKE {
        return if r < LAKE + 10.0 { 1 } else { OPEN_TILE };
    }
    if r < PLAZA || (r >= WAY_R0 && r <= WAY_R1) {
        return 3;
    }
    if r < PALACE_WALL_R - 6.0 {
        return palace_ground(x, z, r);
    }
    if (r - PALACE_WALL_R).abs() <= 10.0 || (r - CITY_WALL_R).abs() <= 18.0 {
        return 3;
    }
    let g = imperial_geo();
    if hy(x - g.pool[0], z - g.pool[1]) < POOL_R0 {
        return 0;
    }
    if hy(x - g.divines[0], z - g.divines[1]) < DIVINES_COURT {
        return 3;
    }
    if g.ways.iter().any(|&[a, b]| point_seg(x, z, a, b) <= CAUSEWAY / 2.0) {
        return 3;
    }
    if r < CITY_WALL_R && imperial_road_at(x, z, 0.0, None).is_some() {
        return 3;
    }
    match imperial_district_at(x, z) {
        Some(District::CityIsle | District::Prison) => 2,
        _ => -1,
    }
}

fn statue_stands(r: f64) -> bool {
    r < WAY_R0 - 40.0 && !GARDEN_WALKS.iter().any(|w| (r - w).abs() < FOUNTAIN_R + FOUNTAIN_ROUND + 6.0)
}

fn statue_at(x: f64, z: f64) -> bool {
    let [dp, pb] = garden_path_distance(x, z);
    let lim = GARDEN_STATUE_PLINTH / 2.0 + 0.5;
    if (dp - STATUE_OFF).abs() >= lim {
        return false;
    }
    let along = hy(x, z) * super::js::cos(rad(imperial_bearing(x, z) - pb));
    let r0 = PALACE_R1 + TERRACE + 60.0;
    let k = super::js::round((along - r0) / STATUE_EVERY);
    let rk = r0 + k * STATUE_EVERY;
    k >= 0.0 && statue_stands(rk) && (along - rk).abs() < lim
}

fn palace_closed(x: f64, z: f64, r: f64) -> bool {
    if r < palace_outer() + PAVILION_R + 1.0 && in_palace(x, z) {
        return true;
    }
    if GARDEN_WALKS.iter().any(|w| (r - w).abs() < FOUNTAIN_R + 1.0)
        && imperial_points().fountains.iter().any(|&[fx, fz]| hy(x - fx, z - fz) < FOUNTAIN_R + 0.5)
    {
        return true;
    }
    statue_at(x, z)
}

/// imperialClosed: is a point shut by a landmark's own law (its walls, plinths, water).
pub fn imperial_closed(x: f64, z: f64) -> bool {
    let r = hy(x, z);
    if r < TOWER_PLINTH_R + 1.0 {
        return true;
    }
    let g = imperial_geo();
    let p = imperial_points();
    if (r - TOMBS_R).abs() < TOMBS_W {
        let [f, s] = tomb_frame(x, z, nearest_tomb(x, z));
        if f.abs() < TOMBS_W / 2.0 + TOMBS_PODIUM && s.abs() < TOMBS_W / 2.0 + TOMBS_PODIUM {
            return true;
        }
    }
    if r < PALACE_WALL_R && palace_closed(x, z, r) {
        return true;
    }
    let [tx, tz] = g.temple;
    if (x - tx).abs() < TEMPLE_W / 2.0 + 0.5 && (z - tz).abs() < TEMPLE_L / 2.0 + 0.5 {
        return true;
    }
    let [sx, sz] = g.statue;
    if (x - sx).abs() < TALOS_PLINTH / 2.0 + 0.5 && (z - sz).abs() < TALOS_PLINTH / 2.0 + 0.5 {
        return true;
    }
    let [ax, az] = g.divines;
    if (x - ax).abs() < DIVINES_TALOS_PLINTH / 2.0 + 1.5 && (z - az).abs() < DIVINES_TALOS_PLINTH / 2.0 + 1.5 {
        return true;
    }
    if (x - ax).abs() < DIVINES_COURT
        && (z - az).abs() < DIVINES_COURT
        && p.plinths
            .iter()
            .any(|&[px, pz]| (x - px).abs() < DIVINE_PLINTH / 2.0 + 0.5 && (z - pz).abs() < DIVINE_PLINTH / 2.0 + 0.5)
    {
        return true;
    }
    if hy(x - g.pool[0], z - g.pool[1]) < POOL_R0 {
        return true;
    }
    if hy(x - p.prison[0], z - p.prison[1]) < PRISON_BASTION_R + 1.0 {
        return true;
    }
    let [ux, uz] = p.uni_tower;
    let [hx, hz] = p.uni_hall;
    hy(x - ux, z - uz) < UNI_SPIRE_R + 1.0
        || ((x - hx).abs() < UNI_HALL / 2.0 + 0.5 && (z - hz).abs() < UNI_HALL / 2.0 + 0.5)
}

/// JS `Math.floor(v) >>> 0`.
pub fn floor_u32(v: f64) -> u32 {
    v.floor() as i64 as u32
}

fn palace_tree(x: f64, z: f64, r: f64, h: u32) -> bool {
    let half = 3.2;
    if r < PALACE_R1 + PAVILION_R * 2.0 + TERRACE + 20.0 || r > WAY_R0 - 4.0 || (r - TOMBS_R).abs() < TOMBS_W {
        return false;
    }
    let [dp, pb] = garden_path_distance(x, z);
    if (dp - ROW_OFF).abs() < half {
        return ((r * super::js::cos(rad(imperial_bearing(x, z) - pb))).abs() / ROW_EVERY).floor() % 2.0 == 0.0;
    }
    for w in GARDEN_WALKS {
        if ((r - w).abs() - ROW_OFF).abs() < half {
            return dp > GARDEN_PATH && ((imperial_bearing(x, z) * rad(1.0) * w) / ROW_EVERY).floor() % 2.0 == 0.0;
        }
    }
    if dp < ROW_OFF + half || GARDEN_WALKS.iter().any(|w| (r - w).abs() < ROW_OFF + half) {
        return false;
    }
    let grove = sin(x / 83.0) * sin(z / 79.0) + sin((x - z) / 131.0) * 0.5;
    if grove > 0.7 {
        h % 3 == 0
    } else {
        h % 40 == 0
    }
}

/// imperialTree: the plan's own tree at a point, or -1.
pub fn imperial_tree(x: f64, z: f64) -> i32 {
    if imperial_tile(x, z) != 2 {
        return -1;
    }
    let r = hy(x, z);
    let d = imperial_district_at(x, z);
    let h = crate::dungeon::hash32(&[PLAN_SALT, floor_u32(x), floor_u32(z), 9]);
    let pick = IMPERIAL_TREES[((h >> 3) % 4) as usize];
    if d == Some(District::Palace) {
        return if palace_tree(x, z, r, h) { pick } else { -1 };
    }
    if d == Some(District::CityIsle) && h % 10 == 0 {
        pick
    } else {
        -1
    }
}

// ---------------------------------------------------------------- the landmarks' parts (EXTENTS, IMPERIAL_SLICE_PARTS)

/// The landmarks in IMPERIAL_MODELS' order, as their slots (model id less 910200).
const LANDMARK_SLOTS: [u32; 14] = [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14];

fn ring_touches(x0: f64, z0: f64, x1: f64, z1: f64, r: f64, m: f64) -> bool {
    let [lo, hi] = rect_radii(x0, z0, x1, z1);
    lo < r + m && hi > r - m
}

fn extent(slot: u32, [x0, z0, x1, z1]: [f64; 4]) -> bool {
    match slot {
        0 => rect_point(x0, z0, x1, z1, [0.0, 0.0]) < TOWER_PLINTH_R + 6.0,
        1 => ring_touches(x0, z0, x1, z1, PALACE_WALL_R, PALACE_WALL_THICK + PALACE_WALL_TOWER_R * 3.0 + 6.0),
        2 => ring_touches(x0, z0, x1, z1, TOMBS_R, TOMBS_W * 1.5 + 6.0),
        3 => ring_touches(
            x0,
            z0,
            x1,
            z1,
            CITY_WALL_R,
            CITY_WALL_THICK + CITY_WALL_TOWER_R.max(CITY_WALL_WATCH_R) * 1.5 + 8.0,
        ),
        4 => district_wall_lines()
            .iter()
            .any(|&[a, b]| seg_rect(a, b, x0, z0, x1, z1, DISTRICT_WALL_THICK + 6.0) < DISTRICT_WALL_THICK + 6.0),
        6 => {
            rect_point(x0, z0, x1, z1, polar(TEMPLE_B, TEMPLE_R)) < hy(TEMPLE_W, TEMPLE_L) / 2.0 + TEMPLE_TOWER_S + 8.0
        }
        7 => rect_point(x0, z0, x1, z1, polar(STATUE_B, STATUE_R)) < STATUE_PLAZA + 8.0,
        8 => rect_box(x0, z0, x1, z1, polar(PRISON_B, PRISON_R), PRISON_HALF + PRISON_TOWER + 8.0),
        9 => rect_box(x0, z0, x1, z1, polar(UNI_B, UNI_R), UNI_HALF + UNI_SPIRE_R + 8.0),
        10 => {
            for i in 0..=16 {
                for j in 0..=16 {
                    let x = x0 + ((x1 - x0) * i as f64) / 16.0;
                    let z = z0 + ((z1 - z0) * j as f64) / 16.0;
                    let (r, b) = (hy(x, z), imperial_bearing(x, z));
                    if r > WATERFRONT_R1 - 12.0
                        && r < PIER_TO + 12.0
                        && b > WATERFRONT_B0 - 3.0
                        && b < WATERFRONT_B1 + 3.0
                    {
                        return true;
                    }
                }
            }
            false
        }
        11 => {
            let [a, b] = bridge_line();
            seg_rect(a, b, x0, z0, x1, z1, BRIDGE_W + 6.0) < BRIDGE_W + 6.0
        }
        12 => rect_point(x0, z0, x1, z1, divines_at()) < DIVINES_COURT + 8.0,
        13 => rect_point(x0, z0, x1, z1, [0.0, 0.0]) < palace_outer() + PAVILION_R + 6.0,
        14 => {
            let p = imperial_points();
            p.fountains.iter().any(|&q| rect_point(x0, z0, x1, z1, q) < FOUNTAIN_R + 4.0)
                || p.statues.iter().any(|&q| rect_point(x0, z0, x1, z1, q) < GARDEN_STATUE_PLINTH + 2.0)
        }
        _ => false,
    }
}

/// IMPERIAL_SLICE_PARTS: a slice's landmarks' part ids, in IMPERIAL_MODELS' order.
pub fn imperial_slice_parts(s: i32) -> Vec<u32> {
    let rect = super::imperial::slice_rect(s);
    LANDMARK_SLOTS
        .iter()
        .filter(|&&slot| extent(slot, rect))
        .map(|&slot| 920000 + slot * super::imperial::IMPERIAL_PART_SLOT + s as u32)
        .collect()
}
