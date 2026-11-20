//! The film's set (`src/ui/intro/set/imperialCity.js`): the Imperial City at seven pixels as the film was shot on it,
//! not the game's grown city (dfo-scene's `imperial_city`). Its measures, its plan, its ground and its trees, kept in
//! the JS's own arithmetic and order so the film's arrays match the JS's byte for byte. The plan's geometry helpers the
//! two cities share (a segment's or a point's distance to a rectangle) are dfo-scene's.

// The JS's own tests kept as written: `x % n == 0` and `a <= b && b <= c` read as the JS's.
#![allow(clippy::manual_is_multiple_of, clippy::manual_range_contains)]

use dfo_js::hash32;
use dfo_js::jsmath::{cos, hypot, sin};
use dfo_scene::makers::imperial_city::{imperial_bearing, point_seg, rect_point, rect_radii, seg_rect};
use dfo_scene::makers::mournhold::BLOCK_M;
use std::f64::consts::PI;
use std::sync::OnceLock;

pub type P2 = [f64; 2];

pub const IMPERIAL_CELLS: usize = 8 * 7;
const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
const SALT: f64 = 0x1c11 as f64;
pub const SHORE: &str = "Rumare Shore";
pub const OPEN_TILE: i32 = 63;

/// IMPERIAL: the set's measures, metres from the city's middle (x east, z south).
pub mod m {
    pub mod tower {
        pub const PLINTH_R: f64 = 172.0;
        pub const PLINTH_H: f64 = 44.0;
        pub const SHAFT_R0: f64 = 112.0;
        pub const SHAFT_R1: f64 = 76.0;
        pub const SHAFT_TOP: f64 = 940.0;
        pub const BAND: f64 = 120.0;
        pub const GALLERY_R: f64 = 124.0;
        pub const GALLERY_TOP: f64 = 988.0;
        pub const CROWN_R0: f64 = 72.0;
        pub const CROWN_R1: f64 = 54.0;
        pub const CROWN_TOP: f64 = 1096.0;
        pub const SPIRE_TOP: f64 = 1360.0;
        pub const FIN_R: f64 = 208.0;
        pub const FIN_TOP: f64 = 680.0;
        pub const FIN_THICK: f64 = 12.0;
        pub const DOOR: f64 = 8.0;
    }
    pub const PLAZA: f64 = 260.0;
    pub const WAY_R0: f64 = 548.0;
    pub const WAY_R1: f64 = 574.0;
    pub mod tombs {
        pub const R: f64 = 416.0;
        pub const N: u32 = 12;
        pub const W: f64 = 16.0;
        pub const H: f64 = 12.0;
    }
    pub mod palace_wall {
        pub const R: f64 = 650.0;
        pub const THICK: f64 = 6.0;
        pub const H: f64 = 16.0;
        pub const TOWER_R: f64 = 6.0;
        pub const TOWER_H: f64 = 24.0;
        pub const GATE: f64 = 12.0;
        pub const SIDES: f64 = 144.0;
    }
    pub mod city_wall {
        pub const R: f64 = 1950.0;
        pub const THICK: f64 = 10.0;
        pub const H: f64 = 28.0;
        pub const TOWER_R: f64 = 13.0;
        pub const TOWER_H: f64 = 40.0;
        pub const GATE: f64 = 18.0;
        pub const GATE_H: f64 = 17.0;
        pub const TOWER_EVERY: f64 = 5.0;
        pub const GATES: [f64; 4] = [45.0, 135.0, 172.0, 270.0];
        pub const WATCH_R: f64 = 20.0;
        pub const WATCH_H: f64 = 76.0;
    }
    pub mod district_wall {
        pub const THICK: f64 = 4.5;
        pub const H: f64 = 13.0;
        pub const GATE: f64 = 12.0;
        pub const GATE_H: f64 = 9.0;
    }
    pub const ISLE: f64 = 2200.0;
    pub const LAKE: f64 = 2720.0;
    pub mod colosseum {
        pub const B: f64 = 90.0;
        pub const R: f64 = 1390.0;
        pub const RX: f64 = 100.0;
        pub const RZ: f64 = 80.0;
        pub const H: f64 = 48.0;
        pub const TIERS: f64 = 3.0;
        pub const FLOOR: [f64; 2] = [62.0, 44.0];
        pub const WAY: f64 = 10.0;
    }
    pub mod temple {
        pub const B: f64 = 222.0;
        pub const R: f64 = 1475.0;
        pub const W: f64 = 44.0;
        pub const L: f64 = 96.0;
        pub const H: f64 = 28.0;
        pub const DOME_R: f64 = 17.0;
        pub const TOWER_S: f64 = 10.0;
        pub const TOWER_H: f64 = 48.0;
    }
    pub mod statue {
        pub const B: f64 = 270.0;
        pub const R: f64 = 1390.0;
        pub const PLINTH: f64 = 18.0;
        pub const PLAZA: f64 = 70.0;
    }
    pub mod prison {
        pub const B: f64 = 45.0;
        pub const R: f64 = 2340.0;
        pub const HALF: f64 = 130.0;
        pub const H: f64 = 18.0;
        pub const TOWER: f64 = 14.0;
        pub const BASTION_R: f64 = 20.0;
        pub const BASTION_H: f64 = 76.0;
    }
    pub mod university {
        pub const B: f64 = 135.0;
        pub const R: f64 = 2420.0;
        pub const HALF: f64 = 200.0;
        pub const H: f64 = 14.0;
        pub const TOWER: f64 = 10.0;
        pub const SPIRE_R: f64 = 18.0;
        pub const SPIRE_H: f64 = 150.0;
        pub const HALL: f64 = 60.0;
    }
    pub mod waterfront {
        pub const B0: f64 = 162.0;
        pub const B1: f64 = 198.0;
        pub const R1: f64 = 2370.0;
        pub const PIERS: [f64; 6] = [166.0, 172.0, 178.0, 184.0, 190.0, 196.0];
        pub const PIER_TO: f64 = 2560.0;
        pub const PIER_W: f64 = 9.0;
        pub const DECK: f64 = 1.2;
        pub const LIGHT_R: f64 = 6.0;
        pub const LIGHT_H: f64 = 30.0;
    }
    pub mod bridge {
        pub const B: f64 = 270.0;
        pub const W: f64 = 18.0;
        pub const DECK: f64 = 6.0;
        pub const PARAPET: f64 = 1.2;
        pub const PIER: f64 = 28.0;
        pub const LANDING: f64 = 40.0;
    }
    pub mod divines {
        pub const B: f64 = 150.0;
        pub const R: f64 = 1300.0;
        pub const COURT: f64 = 60.0;
        pub const RING: f64 = 34.0;
        pub const PLINTH: f64 = 3.6;
        pub const PLINTH_H: f64 = 2.6;
        pub const FIGURE: f64 = 6.5;
        pub const TALOS_PLINTH: f64 = 9.0;
        pub const TALOS_PLINTH_H: f64 = 5.4;
        pub const TALOS: f64 = 11.0;
    }
    pub const CAUSEWAY: f64 = 24.0;
}
use m::*;

/// IMPERIAL_SECTORS: each district in the city wall and the bearing its sector begins at.
pub const IMPERIAL_SECTORS: [(&str, f64); 6] = [
    ("Market District", 0.0),
    ("Arena District", 60.0),
    ("Arboretum", 120.0),
    ("Temple District", 180.0),
    ("Talos Plaza District", 240.0),
    ("Elven Gardens District", 300.0),
];

/// IMPERIAL_MIX: the kinds of Daggerfall's blocks each district lays ("G" a garden).
const IMPERIAL_MIX: [(&str, &[&str]); 8] = [
    (
        "Market District",
        &["GENR", "GENR", "ARMR", "ARMR", "ALCH", "GEMS", "BOOK", "PAWN", "BANK", "TVRN", "GENR", "RESI"],
    ),
    ("Arena District", &["FIGH", "ARMR", "TVRN", "RESI", "RESI", "GENR", "PAWN", "RESI"]),
    ("Arboretum", &["G", "G", "G", "G", "RESI"]),
    ("Temple District", &["TEMP", "TEMP", "TEMP", "RESI", "RESI", "TVRN", "BOOK", "LIBR", "ALCH", "RESI"]),
    ("Talos Plaza District", &["RESI", "RESI", "RESI", "RESI", "TVRN", "BANK", "GENR", "RESI"]),
    ("Elven Gardens District", &["RESI", "RESI", "RESI", "G", "TVRN", "ALCH", "RESI", "G"]),
    ("Waterfront District", &["RESI", "RESI", "TVRN", "PAWN", "THIE", "GENR"]),
    ("Arcane University", &["MAGE", "LIBR", "MAGE"]),
];

/// IMPERIAL_SIGNATURE, in the JS object's order.
const IMPERIAL_SIGNATURE: [(&str, &str); 7] = [
    ("Market District", "GENR"),
    ("Arena District", "FIGH"),
    ("Temple District", "TEMP"),
    ("Talos Plaza District", "BANK"),
    ("Elven Gardens District", "TVRN"),
    ("Waterfront District", "THIE"),
    ("Arcane University", "MAGE"),
];

fn rad(d: f64) -> f64 {
    (d * PI) / 180.0
}

/// A bearing (degrees clockwise from north) and a distance as metres.
pub fn polar(b: f64, r: f64) -> P2 {
    [r * sin(rad(b)), -r * cos(rad(b))]
}

fn hy(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}

fn in_box(x: f64, z: f64, c: P2, h: f64) -> bool {
    (x - c[0]).abs() <= h && (z - c[1]).abs() <= h
}

fn rect_box(x0: f64, z0: f64, x1: f64, z1: f64, c: P2, h: f64) -> bool {
    x1 >= c[0] - h && x0 <= c[0] + h && z1 >= c[1] - h && z0 <= c[1] + h
}

pub fn district_wall_lines() -> Vec<[P2; 2]> {
    IMPERIAL_SECTORS.iter().map(|&(_, b)| [polar(b, palace_wall::R), polar(b, city_wall::R)]).collect()
}

pub fn watch_towers_at() -> Vec<P2> {
    IMPERIAL_SECTORS.iter().map(|&(_, b)| polar(b, city_wall::R)).collect()
}

pub fn divines_at() -> P2 {
    polar(divines::B, divines::R)
}

pub fn divine_plinths() -> Vec<P2> {
    let [x, z] = divines_at();
    (0..8)
        .map(|i| {
            let [dx, dz] = polar(divines::B + 22.5 + i as f64 * 45.0, divines::RING);
            [x + dx, z + dz]
        })
        .collect()
}

/// A compound's gates: [side (0 north, 1 east, 2 south, 3 west), distance along it].
pub fn prison_gates() -> Vec<[f64; 2]> {
    vec![[2.0, prison::HALF]]
}

pub fn university_gates() -> Vec<[f64; 2]> {
    vec![[0.0, university::HALF * 1.65], [3.0, university::HALF * 0.35]]
}

fn compound_gate_at([x, z]: P2, half: f64, [side, along]: [f64; 2]) -> P2 {
    let out = 2.0;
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

pub fn prison_at() -> P2 {
    polar(prison::B, prison::R)
}

fn causeway_lines() -> Vec<[P2; 2]> {
    let mut v = vec![[polar(prison::B, city_wall::R), compound_gate_at(prison_at(), prison::HALF, prison_gates()[0])]];
    for g in university_gates() {
        let at = compound_gate_at(polar(university::B, university::R), university::HALF, g);
        v.push([polar(university::B, city_wall::R), at]);
    }
    v.push([polar(172.0, city_wall::R), polar(172.0, waterfront::R1 - 30.0)]);
    v
}

pub fn bridge_line() -> [P2; 2] {
    [polar(bridge::B, city_wall::R), polar(bridge::B, LAKE + bridge::LANDING)]
}

pub fn university_tower_at() -> P2 {
    let [x, z] = polar(university::B, university::R);
    [x + university::HALF * 0.55, z - university::HALF * 0.55]
}

pub fn university_hall_at() -> P2 {
    let [x, z] = polar(university::B, university::R);
    [x - university::HALF * 0.5, z + university::HALF * 0.5]
}

/// The Colosseum's four ways in through its stands.
pub fn colosseum_gate(dx: f64, dz: f64) -> bool {
    use colosseum::{FLOOR, WAY};
    (dz.abs() < WAY / 2.0 && dx.abs() > FLOOR[0] - 2.0) || (dx.abs() < WAY / 2.0 && dz.abs() > FLOOR[1] - 2.0)
}

/// The points and lines the ground's laws ask of every texel, worked once (the JS's geoOf).
struct Geo {
    divines: P2,
    ways: Vec<[P2; 2]>,
    district: Vec<[P2; 2]>,
    prison: P2,
    university: P2,
}

fn geo() -> &'static Geo {
    static G: OnceLock<Geo> = OnceLock::new();
    G.get_or_init(|| {
        let mut ways = causeway_lines();
        ways.push(bridge_line());
        Geo {
            divines: divines_at(),
            ways,
            district: district_wall_lines(),
            prison: prison_at(),
            university: polar(university::B, university::R),
        }
    })
}

/// imperialLand: City Isle, the compounds' grounds, the Waterfront, and the far shore past the lake.
pub fn imperial_land(x: f64, z: f64) -> bool {
    let r = hy(x, z);
    if r <= ISLE || r >= LAKE {
        return true;
    }
    let g = geo();
    if in_box(x, z, g.prison, prison::HALF + 24.0) || in_box(x, z, g.university, university::HALF + 24.0) {
        return true;
    }
    let b = imperial_bearing(x, z);
    b >= waterfront::B0 && b <= waterfront::B1 && r <= waterfront::R1
}

/// imperialDistrictAt: the district a point stands in, or None (the lake).
pub fn imperial_district_at(x: f64, z: f64) -> Option<&'static str> {
    let r = hy(x, z);
    if r < palace_wall::R {
        return Some("Green Emperor Way");
    }
    if r < city_wall::R {
        let b = imperial_bearing(x, z);
        return Some(IMPERIAL_SECTORS[((b / 60.0).floor() as usize).min(5)].0);
    }
    let g = geo();
    if in_box(x, z, g.prison, prison::HALF + 24.0) {
        return Some("Prison District");
    }
    if in_box(x, z, g.university, university::HALF + 24.0) {
        return Some("Arcane University");
    }
    if !imperial_land(x, z) {
        return None;
    }
    if r >= LAKE {
        return Some(SHORE);
    }
    let b = imperial_bearing(x, z);
    Some(if b >= waterfront::B0 && b <= waterfront::B1 && r > ISLE - 60.0 {
        "Waterfront District"
    } else {
        "City Isle"
    })
}

/// imperialReserved: whether a rectangle of the plan touches any of the city's own.
fn imperial_reserved(x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
    let [rmin, rmax] = rect_radii(x0, z0, x1, z1);
    if rmin < palace_wall::R + palace_wall::THICK / 2.0 + palace_wall::TOWER_R + 2.0 {
        return true;
    }
    let mg = city_wall::THICK / 2.0 + city_wall::TOWER_R + 2.0;
    if rmin < city_wall::R + mg && rmax > city_wall::R - mg {
        return true;
    }
    let g = geo();
    let dw = district_wall::THICK / 2.0 + 3.0;
    if g.district.iter().any(|&[a, b]| seg_rect(a, b, x0, z0, x1, z1, dw) < dw) {
        return true;
    }
    if rect_point(x0, z0, x1, z1, g.divines) < divines::COURT + 4.0 {
        return true;
    }
    // the JS's index 3 (the Waterfront's causeway) takes the bridge's width, and the bridge the causeway's
    let way = |i: usize| (if i == 3 { bridge::W } else { CAUSEWAY }) / 2.0 + 4.0;
    if g.ways.iter().enumerate().any(|(i, &[a, b])| seg_rect(a, b, x0, z0, x1, z1, way(i)) < way(i)) {
        return true;
    }
    let cc = polar(colosseum::B, colosseum::R);
    let (crx, crz) = (colosseum::RX, colosseum::RZ);
    if x1 >= cc[0] - crx - 6.0 && x0 <= cc[0] + crx + 6.0 && z1 >= cc[1] - crz - 6.0 && z0 <= cc[1] + crz + 6.0 {
        return true;
    }
    let t = temple::TOWER_S;
    if rect_point(x0, z0, x1, z1, polar(temple::B, temple::R)) < hy(temple::W / 2.0 + t, temple::L / 2.0 + t) + 6.0 {
        return true;
    }
    if rect_point(x0, z0, x1, z1, polar(statue::B, statue::R)) < statue::PLAZA + 4.0 {
        return true;
    }
    if rect_box(x0, z0, x1, z1, g.prison, prison::HALF + 24.0) {
        return true;
    }
    let uc = g.university;
    let um = university::TOWER + 4.0;
    let inner = university::HALF - um;
    if rect_box(x0, z0, x1, z1, uc, university::HALF + um)
        && !(x0 >= uc[0] - inner && x1 <= uc[0] + inner && z0 >= uc[1] - inner && z1 <= uc[1] + inner)
    {
        return true;
    }
    if rect_point(x0, z0, x1, z1, university_tower_at()) < university::SPIRE_R + 6.0
        || rect_point(x0, z0, x1, z1, university_hall_at()) < university::HALL / 2.0 + 6.0
    {
        return true;
    }
    let b0 = imperial_bearing((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    rmax > waterfront::R1 - 40.0
        && rmin < waterfront::PIER_TO + 6.0
        && b0 >= waterfront::B0 - 4.0
        && b0 <= waterfront::B1 + 4.0
}

/// landShare: 0 no land in the cell, 1 some, 2 all, over a 5 x 5 of its points.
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

/// A plan cell's code: "L" the lake, "O" open ground past it, "I" a block of the city's own (its row and column, which
/// the film never reads, left off), or a kind of Daggerfall's blocks ("G" a garden).
pub type Cell = &'static str;

/// IMPERIAL_CITY_PLAN: IMPERIAL_CELLS rows north to south, each as many cells west to east.
pub fn imperial_city_plan() -> &'static Vec<Vec<Cell>> {
    static PLAN: OnceLock<Vec<Vec<Cell>>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let district =
            |r: usize, c: usize| imperial_district_at((c as f64 - HALF + 0.5) * B, (r as f64 - HALF + 0.5) * B);
        let mut rows: Vec<Vec<Cell>> = (0..IMPERIAL_CELLS)
            .map(|r| {
                (0..IMPERIAL_CELLS)
                    .map(|c| {
                        let (x0, z0) = ((c as f64 - HALF) * B, (r as f64 - HALF) * B);
                        let land = land_share(x0, z0);
                        if land == 0 {
                            return "L";
                        }
                        let d = district(r, c);
                        if land == 2 && d == Some(SHORE) {
                            return "O";
                        }
                        let mix = IMPERIAL_MIX.iter().find(|(k, _)| Some(*k) == d).map(|(_, v)| *v);
                        match mix {
                            Some(mix) if land != 1 && !imperial_reserved(x0, z0, x0 + B, z0 + B) => {
                                mix[hash32(&[SALT, c as f64, r as f64, 11.0]) as usize % mix.len()]
                            }
                            _ => "I",
                        }
                    })
                    .collect()
            })
            .collect();
        for (d, kind) in IMPERIAL_SIGNATURE {
            let cells: Vec<(usize, usize, Cell)> = (0..IMPERIAL_CELLS)
                .flat_map(|r| (0..IMPERIAL_CELLS).map(move |c| (r, c)))
                .map(|(r, c)| (r, c, rows[r][c]))
                .filter(|&(r, c, cell)| district(r, c) == Some(d) && cell != "L" && cell != "I")
                .collect();
            if let Some(&(r, c, _)) = cells.first() {
                if !cells.iter().any(|&(_, _, cell)| cell == kind) {
                    rows[r][c] = kind;
                }
            }
        }
        rows
    })
}

/// imperialTile: 0 water, 1 sand, 2 grass, 3 stone, OPEN_TILE the land past the far shore.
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
    if r < palace_wall::R - 6.0 {
        return 2;
    }
    if (r - palace_wall::R).abs() <= 8.0 || (r - city_wall::R).abs() <= 14.0 {
        return 3;
    }
    let g = geo();
    if hy(x - g.divines[0], z - g.divines[1]) < divines::COURT {
        return 3;
    }
    if g.ways.iter().any(|&[a, b]| point_seg(x, z, a, b) <= CAUSEWAY / 2.0) {
        return 3;
    }
    match imperial_district_at(x, z) {
        Some("Arboretum" | "City Isle" | "Elven Gardens District") => 2,
        _ => 3,
    }
}

const TREES: [i32; 4] = [12, 15, 16, 18];

/// imperialTree: a tree's record at a tile's centre, or -1.
pub fn imperial_tree(x: f64, z: f64) -> i32 {
    if imperial_tile(x, z) != 2 {
        return -1;
    }
    let r = hy(x, z);
    let every = match imperial_district_at(x, z) {
        Some("Green Emperor Way") => {
            if r > PLAZA + 10.0 && (r - tombs::R).abs() > tombs::W {
                7
            } else {
                0
            }
        }
        Some("Arboretum") => 4,
        Some("City Isle") => 10,
        _ => 0u32,
    };
    if every == 0 {
        return -1;
    }
    let h = hash32(&[SALT, x.floor(), z.floor(), 9.0]);
    if h % every == 0 {
        TREES[((h >> 3) % TREES.len() as u32) as usize]
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_stands_where_the_set_has_it() {
        assert_eq!(imperial_district_at(0.0, -100.0), Some("Green Emperor Way"));
        assert_eq!(imperial_district_at(0.0, 3000.0), Some(SHORE));
        assert_eq!(imperial_tile(0.0, 2500.0), 0, "the lake");
        assert_eq!(imperial_city_plan().len(), IMPERIAL_CELLS);
    }
}
