//! The Imperial City from afar (`src/world/imperialImpostor.js`): the city's silhouette as a few coloured quads a slice -
//! the White-Gold Tower and the palace (src/world/imperialCity.js's coarse LODs), the walls, the landmarks and the lake, and each
//! slice's streets as a handful of masses (its neighbourhoods' heights and colours) - and one slice's mesh in its
//! pixel's frame for the far ring. The city's metres: x east, z south, y up from its ground.

use crate::makers::fabric::{hood_at, Kind, STOREY};
use crate::makers::imperial::{palace_pillars, polar, IMPERIAL_CELLS, IMPERIAL_SPAN};
use crate::makers::imperial_city::{
    bridge_line, hy, imperial_district_at, imperial_geo, imperial_land, imperial_road_at, m as I, university_hall_at,
    university_tower_at, District, IMPERIAL_SECTORS,
};
use crate::makers::js::{cos, hypot, round, sin, PI};
use crate::makers::meshkit::{Tex, V3};
use crate::makers::mournhold::BLOCK_M;
use crate::makers::paint::art;
use crate::makers::shapes::cap_art;
use std::collections::HashMap;
use std::sync::OnceLock;

const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
const PIXEL: f64 = 8.0 * B;
const SPAN: f64 = IMPERIAL_SPAN as f64;

pub type Rgb = [u8; 3];

/// IMPOSTOR_COLOURS: the impostor's colours by material.
pub mod colour {
    use super::Rgb;
    pub const MARBLE: Rgb = [232, 228, 218];
    pub const GOLD: Rgb = [212, 172, 80];
    pub const STONE: Rgb = [168, 160, 144];
    pub const DARK: Rgb = [92, 86, 78];
    pub const FACADE_OCHRE: Rgb = [204, 158, 102];
    pub const FACADE_BRICK: Rgb = [150, 74, 50];
    pub const FACADE_WHITE: Rgb = [224, 220, 208];
    pub const FACADE_STONE: Rgb = [170, 164, 150];
    pub const FACADE_TIMBER: Rgb = [196, 182, 152];
    pub const TERRACOTTA: Rgb = [176, 84, 50];
    pub const BLUE_SLATE: Rgb = [66, 94, 134];
    pub const ROOF: Rgb = [82, 90, 102];
    pub const LEAVES: Rgb = [58, 96, 40];
    pub const LAKE: Rgb = [40, 66, 92];
    pub const PLAZA: Rgb = [184, 176, 160];
}
use colour as C;

/// How far in from a cell's edges its mass stands, metres.
pub const IMPOSTOR_INSET: f64 = 11.0;
/// A park's clump of trees, metres tall.
const PARK_TOP: f64 = 15.0;

/// A quad of the silhouette: its four corners, its outward normal, its colour, whether it is the lake (`sea`, `ground`),
/// its slice (-1 off the grid) and its middle.
#[derive(Clone, Debug, PartialEq)]
pub struct Quad {
    pub v: [V3; 4],
    pub n: V3,
    pub c: Rgb,
    pub sea: bool,
    pub ground: bool,
    pub s: i32,
    pub mid: V3,
}

/// A hash of integers in [0, 1).
fn u01(k: &[i32]) -> f64 {
    let mut h: u32 = 0x2f6b;
    for &v in k {
        h = (h ^ v as u32).wrapping_mul(0x9e3779b1);
        h ^= h >> 15;
    }
    h as f64 / 4294967296.0
}

/// The slice a point of the city's metres stands in (sy * IMPERIAL_SPAN + sx), or -1 off the grid.
pub fn impostor_slice_at(x: f64, z: f64) -> i32 {
    let sx = (x / PIXEL + SPAN / 2.0).floor();
    let sy = (z / PIXEL + SPAN / 2.0).floor();
    if sx < 0.0 || sy < 0.0 || sx >= SPAN || sy >= SPAN {
        -1
    } else {
        (sy * SPAN + sx) as i32
    }
}

/// impostorQuads' builders, onto `out`.
struct Lay<'a> {
    out: &'a mut Vec<Quad>,
}

impl Lay<'_> {
    fn quad_at(&mut self, v: [V3; 4], n: V3, c: Rgb, sea: bool, at: Option<[f64; 2]>) {
        let m = at.unwrap_or([(v[0][0] + v[2][0]) / 2.0, (v[0][2] + v[2][2]) / 2.0]);
        let mid = std::array::from_fn(|k| (v[0][k] + v[1][k] + v[2][k] + v[3][k]) / 4.0);
        self.out.push(Quad { v, n, c, sea, ground: sea, s: impostor_slice_at(m[0], m[1]), mid });
    }
    fn quad(&mut self, v: [V3; 4], n: V3, c: Rgb) {
        self.quad_at(v, n, c, false, None);
    }
    /// A box's top and four sides, axis-aligned.
    #[allow(clippy::too_many_arguments)]
    fn box_(&mut self, x0: f64, z0: f64, x1: f64, z1: f64, y0: f64, y1: f64, wall: Rgb, top: Rgb) {
        self.quad([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0], top);
        self.quad([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0.0, 0.0, -1.0], wall);
        self.quad([[x1, y0, z1], [x0, y0, z1], [x0, y1, z1], [x1, y1, z1]], [0.0, 0.0, 1.0], wall);
        self.quad([[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], [1.0, 0.0, 0.0], wall);
        self.quad([[x0, y0, z1], [x0, y0, z0], [x0, y1, z0], [x0, y1, z1]], [-1.0, 0.0, 0.0], wall);
    }
    /// A wall's run from a to b (the map's [x, z]), `t` thick, `h` tall: its two faces and its top.
    fn run(&mut self, a: [f64; 2], b: [f64; 2], t: f64, h: f64, c: Rgb) {
        let len = hy(b[0] - a[0], b[1] - a[1]);
        let n = [-(b[1] - a[1]) / len, (b[0] - a[0]) / len];
        let o = [(n[0] * t) / 2.0, (n[1] * t) / 2.0];
        let pa = [a[0] + o[0], a[1] + o[1]];
        let pb = [b[0] + o[0], b[1] + o[1]];
        let pc = [b[0] - o[0], b[1] - o[1]];
        let pd = [a[0] - o[0], a[1] - o[1]];
        self.quad(
            [[pa[0], 0.0, pa[1]], [pb[0], 0.0, pb[1]], [pb[0], h, pb[1]], [pa[0], h, pa[1]]],
            [n[0], 0.0, n[1]],
            c,
        );
        self.quad(
            [[pc[0], 0.0, pc[1]], [pd[0], 0.0, pd[1]], [pd[0], h, pd[1]], [pc[0], h, pc[1]]],
            [-n[0], 0.0, -n[1]],
            c,
        );
        self.quad([[pa[0], h, pa[1]], [pb[0], h, pb[1]], [pc[0], h, pc[1]], [pd[0], h, pd[1]]], [0.0, 1.0, 0.0], c);
    }
    /// A ring of `n` runs round the middle at radius r, a bearing's span each, `skip` the bearings left open.
    fn ring(&mut self, r: f64, n: u32, t: f64, h: f64, c: Rgb, skip: impl Fn(f64) -> bool) {
        for i in 0..n {
            let (b0, b1) = ((i as f64 * 360.0) / n as f64, ((i + 1) as f64 * 360.0) / n as f64);
            if !skip((b0 + b1) / 2.0) {
                self.run(polar(b0, r), polar(b1, r), t, h, c);
            }
        }
    }
    /// An n-sided prism about (x, z) from (r0, y0) to (r1, y1): its sides, and its top where `cap`.
    #[allow(clippy::too_many_arguments)]
    fn prism(&mut self, x: f64, z: f64, n: u32, r0: f64, y0: f64, r1: f64, y1: f64, c: Rgb, cap: bool) {
        let nf = n as f64;
        for i in 0..n {
            let a0 = (i as f64 * 2.0 * PI) / nf;
            let a1 = ((i + 1) as f64 * 2.0 * PI) / nf;
            let am = (a0 + a1) / 2.0;
            let p = |a: f64, r: f64, y: f64| [x + cos(a) * r, y, z + sin(a) * r];
            let nrm = [cos(am), (r0 - r1) / (y1 - y0).max(1.0), sin(am)];
            self.quad_at([p(a0, r0, y0), p(a1, r0, y0), p(a1, r1, y1), p(a0, r1, y1)], nrm, c, false, Some([x, z]));
        }
        if cap && r1 > 0.0 {
            let a = |k: u32| {
                let t = (k as f64 * 2.0 * PI) / nf;
                [x + cos(t) * r1, y1, z + sin(t) * r1]
            };
            for i in (0..n).step_by(2) {
                self.quad_at([[x, y1, z], a(i), a(i + 1), a(i + 2)], [0.0, 1.0, 0.0], c, false, Some([x, z]));
            }
        }
    }
}

/// src/world/imperialCity.js IMPERIAL's measures this reads and imperial_city's `m` lacks.
mod more {
    pub const TOWER_SIDES_PLINTH_R: f64 = 160.0;
    pub const TOWER_PLINTH_H: f64 = 56.0;
    pub const TOWER_DOME_H: f64 = 44.0;
    pub const TOWER_SHAFT_R0: f64 = 72.0;
    pub const TOWER_SHAFT_R1: f64 = 54.0;
    pub const TOWER_SHAFT_TOP: f64 = 1090.0;
    pub const TOWER_TIER: f64 = 126.0;
    pub const TOWER_CORNICE: f64 = 3.5;
    pub const TOWER_GALLERY_R: f64 = 70.0;
    pub const TOWER_GALLERY_TOP: f64 = 1120.0;
    pub const TOWER_CROWN_R0: f64 = 54.0;
    pub const TOWER_CROWN_R1: f64 = 46.0;
    pub const TOWER_CROWN_TOP: f64 = 1210.0;
    pub const TOWER_SPIRE_TOP: f64 = 1360.0;
    pub const TOMBS_R: f64 = 2080.0;
    pub const TOMBS_N: u32 = 24;
    pub const TOMBS_W: f64 = 26.0;
    pub const TOMBS_H: f64 = 18.0;
    pub const PALACE_R0: f64 = 312.0;
    pub const PALACE_R1: f64 = 352.0;
    pub const PALACE_H: f64 = 24.0;
    pub const PALACE_SIDES: u32 = 12;
    pub const PALACE_PAVILION_R: f64 = 16.0;
    pub const PALACE_PAVILION_H: f64 = 64.0;
    pub const PALACE_WALL_H: f64 = 20.0;
    pub const PALACE_WALL_GATE: f64 = 16.0;
    pub const CITY_WALL_H: f64 = 38.0;
    pub const CITY_WALL_TOWER_H: f64 = 52.0;
    pub const CITY_WALL_GATE: f64 = 24.0;
    pub const CITY_WALL_TOWER_EVERY: f64 = 2.0;
    pub const CITY_WALL_GATES: [f64; 9] = [30.0, 45.0, 90.0, 135.0, 150.0, 195.0, 210.0, 270.0, 330.0];
    pub const CITY_WALL_WATCH_H: f64 = 100.0;
    pub const DISTRICT_WALL_H: f64 = 16.0;
    pub const TEMPLE_H: f64 = 36.0;
    pub const TEMPLE_DOME_R: f64 = 24.0;
    pub const PRISON_H: f64 = 22.0;
    pub const PRISON_BASTION_R: f64 = 30.0;
    pub const PRISON_BASTION_H: f64 = 100.0;
    pub const UNI_H: f64 = 16.0;
    pub const UNI_SPIRE_H: f64 = 220.0;
    pub const BRIDGE_DECK: f64 = 8.0;
}
use more::*;

/// A coarse prism: n sides from (r0, y0) to (r1, y1), its colour, its top closed where `cap`.
struct Prism {
    n: u32,
    r0: f64,
    y0: f64,
    r1: f64,
    y1: f64,
    c: Rgb,
    cap: bool,
}

/// imperialTowerLod: the tower drawn coarse - the rotunda, its dome, the shaft in bands of two tiers each under a gilt
/// band, the gallery, the crown and the spire.
fn tower_lod() -> Vec<Prism> {
    let foot = TOWER_PLINTH_H + TOWER_DOME_H * 0.6;
    let r_at = |y: f64| TOWER_SHAFT_R0 + (TOWER_SHAFT_R1 - TOWER_SHAFT_R0) * ((y - foot) / (TOWER_SHAFT_TOP - foot));
    let pr = |n, r0, y0, r1, y1, c, cap| Prism { n, r0, y0, r1, y1, c, cap };
    let (pl_r, pl_h) = (TOWER_SIDES_PLINTH_R, TOWER_PLINTH_H);
    let mut out = vec![
        pr(16, pl_r, 0.0, pl_r, pl_h, C::MARBLE, true),
        pr(16, pl_r, pl_h, TOWER_SHAFT_R0, pl_h + TOWER_DOME_H, C::MARBLE, false),
    ];
    let mut y = foot;
    while y < TOWER_SHAFT_TOP - 1.0 {
        let y1 = TOWER_SHAFT_TOP.min(y + 2.0 * TOWER_TIER);
        out.push(pr(12, r_at(y), y, r_at(y1), y1, C::MARBLE, false));
        if y1 < TOWER_SHAFT_TOP {
            let r = r_at(y1) + TOWER_CORNICE * 2.0;
            out.push(pr(12, r, y1 - 3.0, r, y1, C::GOLD, false));
        }
        y += 2.0 * TOWER_TIER;
    }
    let (g, top) = (TOWER_GALLERY_R, TOWER_GALLERY_TOP);
    out.push(pr(12, g, TOWER_SHAFT_TOP, g, top, C::MARBLE, true));
    out.push(pr(12, TOWER_CROWN_R0, top, TOWER_CROWN_R1, TOWER_CROWN_TOP, C::MARBLE, true));
    out.push(pr(12, TOWER_CROWN_R1 * 0.55, TOWER_CROWN_TOP, 0.0, TOWER_SPIRE_TOP, C::GOLD, false));
    out
}

/// The landmarks, the walls and the lake (impostorQuads with no slice).
fn whole_quads(lay: &mut Lay) {
    let g = imperial_geo();
    let [tx, tz] = g.temple;
    // the lake round the isle, the docks' reach where the Waterfront stands out into it
    for i in 0..120 {
        let b0 = i as f64 * 3.0;
        let b1 = b0 + 3.0;
        let inner =
            |b: f64| if (I::WATERFRONT_B0..=I::WATERFRONT_B1).contains(&b) { I::WATERFRONT_R1 } else { I::ISLE };
        let p = |b: f64, r: f64| {
            let [x, z] = polar(b, r);
            [x, 0.2, z]
        };
        let r_in = inner(b0 + 1.5);
        let v = [p(b0, r_in), p(b1, r_in), p(b1, I::LAKE), p(b0, I::LAKE)];
        lay.quad_at(v, [0.0, 1.0, 0.0], C::LAKE, true, Some(polar(b0 + 1.5, (I::ISLE + I::LAKE) / 2.0)));
    }
    for t in tower_lod() {
        lay.prism(0.0, 0.0, t.n, t.r0, t.y0, t.r1, t.y1, t.c, t.cap);
    }
    // imperialPalaceLod: the wings and their slate round the ring's middle, the pillar-towers
    let n = PALACE_SIDES as f64;
    let wc: Vec<[f64; 2]> = (0..PALACE_SIDES)
        .map(|k| polar(180.0 / n + (k as f64 * 360.0) / n, (PALACE_R0 + PALACE_R1) / 2.0 / cos(PI / n)))
        .collect();
    for k in 0..wc.len() {
        let (a, b) = (wc[k], wc[(k + 1) % wc.len()]);
        lay.run(a, b, PALACE_R1 - PALACE_R0, PALACE_H, C::MARBLE);
        lay.run(a, b, (PALACE_R1 - PALACE_R0) * 0.5, PALACE_H + 6.0, C::BLUE_SLATE);
    }
    for [x, z] in palace_pillars() {
        let r = PALACE_PAVILION_R;
        lay.prism(x, z, 8, r, 0.0, r, PALACE_PAVILION_H + 2.0, C::MARBLE, true);
    }
    for i in 0..TOMBS_N {
        let [x, z] = polar(22.5 + i as f64 * (360.0 / TOMBS_N as f64), TOMBS_R);
        let w = TOMBS_W / 2.0;
        lay.box_(x - w, z - w, x + w, z + w, 0.0, TOMBS_H + 10.0, C::MARBLE, C::MARBLE);
    }
    // the walls: the palace's and the city's rings (their gates open), the district walls' runs, the watch towers
    let gate_at = |gates: Vec<f64>, w: f64, r: f64| {
        move |b: f64| gates.iter().any(|&q| (((b - q + 540.0) % 360.0) - 180.0).abs() < ((w / r) * 180.0) / PI)
    };
    let palace_gates = IMPERIAL_SECTORS.iter().map(|&(_, b)| b + 30.0).collect();
    let skip = gate_at(palace_gates, PALACE_WALL_GATE * 4.0, I::PALACE_WALL_R);
    lay.ring(I::PALACE_WALL_R, 96, I::PALACE_WALL_THICK, PALACE_WALL_H, C::STONE, skip);
    let skip = gate_at(CITY_WALL_GATES.to_vec(), CITY_WALL_GATE * 4.0, I::CITY_WALL_R);
    lay.ring(I::CITY_WALL_R, 240, I::CITY_WALL_THICK, CITY_WALL_H, C::STONE, skip);
    let mut i = 0.0;
    while i < 360.0 {
        let [x, z] = polar(i, I::CITY_WALL_R);
        let r = I::CITY_WALL_TOWER_R;
        lay.box_(x - r, z - r, x + r, z + r, 0.0, CITY_WALL_TOWER_H, C::STONE, C::ROOF);
        i += CITY_WALL_TOWER_EVERY * 6.0;
    }
    for &[a, b] in &g.walls {
        let n = (hy(b[0] - a[0], b[1] - a[1]) / 200.0).ceil();
        for k in 0..n as u32 {
            let (k0, k1) = (k as f64, (k + 1) as f64);
            let p = [a[0] + ((b[0] - a[0]) * k0) / n, a[1] + ((b[1] - a[1]) * k0) / n];
            let q = [a[0] + ((b[0] - a[0]) * k1) / n, a[1] + ((b[1] - a[1]) * k1) / n];
            lay.run(p, q, I::DISTRICT_WALL_THICK, DISTRICT_WALL_H, C::STONE);
        }
        let r = I::CITY_WALL_WATCH_R;
        lay.box_(b[0] - r, b[1] - r, b[0] + r, b[1] + r, 0.0, CITY_WALL_WATCH_H, C::STONE, C::ROOF);
    }
    // the landmarks: the Temple of the One, Talos's statue, the Prison and its Bastion, the University, its spire and
    // its hall, the arena, the Talos Bridge's deck over the lake
    let (pw, pl) = (I::TEMPLE_W / 2.0, I::TEMPLE_L / 2.0);
    lay.box_(tx - pw, tz - pl, tx + pw, tz + pl, 0.0, TEMPLE_H + 8.0, C::MARBLE, C::BLUE_SLATE);
    let (dr, dy) = (TEMPLE_DOME_R, TEMPLE_H + 8.0);
    lay.prism(tx, tz, 8, dr, dy, dr * 0.4, dy + dr, C::GOLD, true);
    let st = g.statue;
    lay.box_(st[0] - 6.0, st[1] - 6.0, st[0] + 6.0, st[1] + 6.0, 0.0, 52.0, C::GOLD, C::GOLD);
    let prison = polar(I::PRISON_B, I::PRISON_R);
    let uni = polar(I::UNI_B, I::UNI_R);
    for ([cx, cz], half, h) in [(prison, I::PRISON_HALF, PRISON_H), (uni, I::UNI_HALF, UNI_H)] {
        let q = [[cx - half, cz - half], [cx + half, cz - half], [cx + half, cz + half], [cx - half, cz + half]];
        for e in 0..4 {
            lay.run(q[e], q[(e + 1) & 3], 10.0, h, C::STONE);
        }
    }
    let br = PRISON_BASTION_R;
    lay.prism(prison[0], prison[1], 8, br, 0.0, br * 0.85, PRISON_BASTION_H, C::DARK, true);
    let [ux, uz] = university_tower_at();
    lay.prism(ux, uz, 8, I::UNI_SPIRE_R, 0.0, I::UNI_SPIRE_R * 0.6, UNI_SPIRE_H, C::MARBLE, true);
    let [hx, hz] = university_hall_at();
    let hh = I::UNI_HALL / 2.0;
    lay.box_(hx - hh, hz - hh, hx + hh, hz + hh, 0.0, 34.0, C::MARBLE, C::BLUE_SLATE);
    lay.prism(g.arena[0], g.arena[1], 12, 46.0, 0.0, 46.0, 24.0, C::FACADE_OCHRE, false);
    let [ba, bb] = bridge_line();
    let bn = (hy(bb[0] - ba[0], bb[1] - ba[1]) / 150.0).ceil();
    for k in 0..bn as u32 {
        let (k0, k1) = (k as f64, (k + 1) as f64);
        let p = [ba[0] + ((bb[0] - ba[0]) * k0) / bn, ba[1] + ((bb[1] - ba[1]) * k0) / bn];
        let q = [ba[0] + ((bb[0] - ba[0]) * k1) / bn, ba[1] + ((bb[1] - ba[1]) * k1) / bn];
        lay.run(p, q, I::BRIDGE_W, BRIDGE_DECK, C::STONE);
    }
}

/// A facade's or a roof's colour by its picture, or `or`.
fn colour_of(t: Tex, or: Rgb) -> Rgb {
    match t {
        t if t == cap_art(art::FACADE_OCHRE) => C::FACADE_OCHRE,
        t if t == cap_art(art::FACADE_BRICK) => C::FACADE_BRICK,
        t if t == cap_art(art::FACADE_WHITE) => C::FACADE_WHITE,
        t if t == cap_art(art::FACADE_STONE) => C::FACADE_STONE,
        t if t == cap_art(art::FACADE_TIMBER) => C::FACADE_TIMBER,
        t if t == cap_art(art::TERRACOTTA) => C::TERRACOTTA,
        t if t == cap_art(art::BLUE_SLATE) => C::BLUE_SLATE,
        t if t == cap_art(art::ROOF) => C::ROOF,
        _ => or,
    }
}

/// Whether a cell's middle is open for a street's mass: none on the landmarks' grounds, the roads, the walls, the lake
/// or the Palace District.
fn clear(x: f64, z: f64) -> bool {
    let g = imperial_geo();
    let rr = hy(x, z);
    if rr < I::PALACE_WALL_R + 40.0 || (rr - I::CITY_WALL_R).abs() < 60.0 || !imperial_land(x, z) {
        return false;
    }
    if imperial_district_at(x, z) == Some(District::Palace) || imperial_road_at(x, z, 6.0, None).is_some() {
        return false;
    }
    let [tx, tz] = g.temple;
    if (x - tx).abs() < I::TEMPLE_W / 2.0 + 50.0 && (z - tz).abs() < I::TEMPLE_L / 2.0 + 50.0 {
        return false;
    }
    let rounds = [
        (g.statue, I::STATUE_PLAZA + 40.0),
        (g.divines, I::DIVINES_COURT + 40.0),
        (g.pool, I::POOL_R0 + 40.0),
        (g.market, I::MARKET_HALF * 1.5),
        (g.arena, 120.0),
        (university_tower_at(), 80.0),
    ];
    if rounds.iter().any(|&(p, d)| hy(x - p[0], z - p[1]) < d) {
        return false;
    }
    let squares = [(polar(I::PRISON_B, I::PRISON_R), I::PRISON_HALF), (polar(I::UNI_B, I::UNI_R), I::UNI_HALF)];
    if squares.iter().any(|&(p, half)| (x - p[0]).abs().max((z - p[1]).abs()) < half + 40.0) {
        return false;
    }
    !g.walls.iter().any(|&[a, b]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (libm::pow(dx, 2.0) + libm::pow(dz, 2.0))).clamp(0.0, 1.0);
        hy(x - a[0] - t * dx, z - a[1] - t * dz) < 50.0
    })
}

/// A cell's key: a park's grove, or a neighbourhood's walls, roof, storeys and gable.
#[derive(Clone, Copy, PartialEq)]
enum Key {
    Park,
    Hood(Tex, Tex, i64, bool),
}

/// A slice's streets as a few masses (sliceMasses): its cells keyed by what stands on each, the cells of one key merged
/// into rectangles (greedy, as wide and then as deep as the key runs), each a box inset from its outer edges.
fn slice_masses(lay: &mut Lay, s: i32) {
    let (sx, sy) = (s % IMPERIAL_SPAN, s / IMPERIAL_SPAN);
    let mut key: [Option<Key>; 64] = [None; 64];
    let mut tops: Vec<(Key, (f64, Rgb, Rgb))> = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            let (r, c) = (sy * 8 + i, sx * 8 + j);
            let x = (c as f64 - HALF + 0.5) * B;
            let z = (r as f64 - HALF + 0.5) * B;
            if hy(x, z) > I::WATERFRONT_R1 + B || !clear(x, z) {
                continue;
            }
            let Some(h) = hood_at(x, z) else { continue };
            let (k, sp) = if h.kind == Kind::Park {
                if u01(&[r >> 1, c >> 1, 5]) >= 0.5 {
                    continue; // a grove a 2 x 2 of cells, one in two
                }
                (Key::Park, (PARK_TOP, C::LEAVES, C::LEAVES))
            } else {
                let storeys = round((h.k[0] + h.k[1]) / 2.0);
                let gable = h.gable >= 0.5;
                let k = Key::Hood(h.style.walls[0], h.style.roof, storeys as i64, gable);
                let top = storeys * STOREY + if gable { 2.4 } else { 0.9 };
                (k, (top, colour_of(h.style.walls[0], C::STONE), colour_of(h.style.roof, C::ROOF)))
            };
            key[(i * 8 + j) as usize] = Some(k);
            if !tops.iter().any(|(t, _)| *t == k) {
                tops.push((k, sp));
            }
        }
    }
    let spec_of = |k: Key| tops.iter().find(|(t, _)| *t == k).map(|(_, s)| *s).expect("a key's spec");
    let mut used = [false; 64];
    for i in 0..8usize {
        for j in 0..8usize {
            let Some(k) = key[i * 8 + j] else { continue };
            if used[i * 8 + j] {
                continue;
            }
            let mut w = 1;
            while j + w < 8 && !used[i * 8 + j + w] && key[i * 8 + j + w] == Some(k) {
                w += 1;
            }
            let mut d = 1;
            while i + d < 8 && (j..j + w).all(|q| !used[(i + d) * 8 + q] && key[(i + d) * 8 + q] == Some(k)) {
                d += 1;
            }
            for a in i..i + d {
                for q in j..j + w {
                    used[a * 8 + q] = true;
                }
            }
            let (top, wall, roof) = spec_of(k);
            let (c0, r0) = ((sx * 8) as f64 + j as f64, (sy * 8) as f64 + i as f64);
            lay.box_(
                (c0 - HALF) * B + IMPOSTOR_INSET,
                (r0 - HALF) * B + IMPOSTOR_INSET,
                (c0 + w as f64 - HALF) * B - IMPOSTOR_INSET,
                (r0 + d as f64 - HALF) * B - IMPOSTOR_INSET,
                0.0,
                top + (u01(&[s, i as i32, j as i32, 9]) - 0.5) * 2.0,
                wall,
                roof,
            );
        }
    }
}

/// impostorQuads: a slice's streets' masses, or (None) the landmarks, the walls and the lake.
pub fn impostor_quads(slice: Option<i32>) -> Vec<Quad> {
    let mut out = Vec::new();
    let mut lay = Lay { out: &mut out };
    match slice {
        Some(s) => slice_masses(&mut lay, s),
        None => whole_quads(&mut lay),
    }
    out
}

/// The landmarks' quads by their slice (the lake left to the ground), made once.
fn landmarks_of(s: i32) -> &'static [Quad] {
    static L: OnceLock<HashMap<i32, Vec<Quad>>> = OnceLock::new();
    let map = L.get_or_init(|| {
        let mut m: HashMap<i32, Vec<Quad>> = HashMap::new();
        for q in impostor_quads(None) {
            if !q.sea && !q.ground && q.s >= 0 {
                m.entry(q.s).or_default().push(q);
            }
        }
        m
    });
    map.get(&s).map_or(&[], |v| v.as_slice())
}

/// One slice's silhouette mesh, four vertices a quad, two triangles: in its pixel's frame (x east and z north from its
/// south-west corner), y up from its ground.
pub struct LandmarkMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<u8>,
    pub indices: Vec<u32>,
}

/// imperialLandmarkMesh: the landmarks whose middles stand in slice `s` and its streets' masses, or None where
/// nothing stands.
pub fn imperial_landmark_mesh(s: i32) -> Option<LandmarkMesh> {
    let quads: Vec<Quad> = landmarks_of(s).iter().cloned().chain(impostor_quads(Some(s))).collect();
    if quads.is_empty() {
        return None;
    }
    let (sx, sy) = ((s % IMPERIAL_SPAN) as f64, (s / IMPERIAL_SPAN) as f64);
    let ox = (sx - SPAN / 2.0) * PIXEL;
    let oz = (sy - SPAN / 2.0 + 1.0) * PIXEL;
    let n = quads.len();
    let mut m = LandmarkMesh {
        positions: Vec::with_capacity(n * 12),
        normals: Vec::with_capacity(n * 12),
        colors: Vec::with_capacity(n * 12),
        indices: Vec::with_capacity(n * 6),
    };
    for (i, q) in quads.iter().enumerate() {
        let l = match hypot(&q.n) {
            0.0 => 1.0,
            l => l,
        };
        for v in &q.v {
            m.positions.extend([(v[0] - ox) as f32, v[1] as f32, (oz - v[2]) as f32]);
            m.normals.extend([(q.n[0] / l) as f32, (q.n[1] / l) as f32, (-q.n[2] / l) as f32]);
            m.colors.extend(q.c);
        }
        let v = (i * 4) as u32;
        m.indices.extend([v, v + 1, v + 2, v, v + 2, v + 3]);
    }
    Some(m)
}
