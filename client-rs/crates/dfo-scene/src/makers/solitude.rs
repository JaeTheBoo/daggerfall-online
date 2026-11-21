//! Solitude's landmarks (`src/world/capitalSolitude.js`, its ground from `src/world/solitudeRelief.js`, its measures from
//! `src/world/tamrielCapitals.js` SOLITUDE): the sea stack and its arch, the Blue Palace, the walls and the Gate Road, Castle
//! Dour,
//! the docks, the cliffs and the terraces' works.

use super::js::{atan2, cos, hypot, round, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex, V3};
use super::mournhold::BLOCK_M;
use super::paint::{art, urban_art, URBAN_ARCHIVE};
use super::perlin::perlin_noise;
use super::shapes::{
    blob, cap, cap_art, crenels, dark_door, gable_roof, gated_run, hall, jitter, merlons0, outward, pyramid,
    rock_column, round_tower, square_tower, taper, vr, wall_run, wall_run0, Blob, RoundTower, SquareTower,
};

const MARBLE: Tex = cap_art(art::MARBLE);
const GOLD: Tex = cap_art(art::GOLD);
const ROOF: Tex = cap_art(art::ROOF);
const BRIDGE: Tex = cap_art(art::BRIDGE_STONE);
const DARK: Tex = cap_art(art::DARK);
const ROCK: Tex = cap_art(art::ROCK);
const BLUE: Tex = cap_art(art::BLUE_SLATE);
const TIMBER: Tex = cap_art(art::TIMBER);
const NORD: Tex = cap_art(art::NORD_STONE);
const WATER: Tex = cap_art(art::WATER);
const ASHLAR: Tex = [URBAN_ARCHIVE, urban_art::ASHLAR];
const HALF_TIMBER: Tex = [URBAN_ARCHIVE, urban_art::HALF_TIMBER];
/// WAREHOUSE_PLINTH: the warehouse's stone ground storey, metres.
const WAREHOUSE_PLINTH: f64 = 3.0;

fn pow(a: f64, b: f64) -> f64 {
    libm::pow(a, b)
}
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn smooth(t: f64) -> f64 {
    let k = clamp01(t);
    k * k * (3.0 - 2.0 * k)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a * (1.0 - t) + b * t
}
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}
fn max_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
fn min_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::INFINITY, f64::min)
}

// ---------------------------------------------------------------- src/world/solitudeRelief.js

pub(crate) const CELL: f64 = BLOCK_M / 16.0;
const PIX_X0: f64 = -2.0 * BLOCK_M;
const PIX_Z0: f64 = -3.0 * BLOCK_M;
const PIX_SIDE: f64 = 8.0 * BLOCK_M;
const EDGE_BAND: usize = 3;
const LV_CITY: f64 = 46.0;
const LV_UPPER: f64 = 52.0;
const LV_TERRACE: f64 = 60.0;
const LV_STACK: f64 = 64.0;
const LV_QUAY: f64 = 2.4;

// SOLITUDE_CLIFFS
const CL_WEST: f64 = -12.0;
const CL_NORTH: f64 = -112.0;
const CL_EAST: f64 = 546.0;
const CL_SOUTH: f64 = 422.0;
const CL_WEAR: f64 = 12.0;
const CL_WIDEN: f64 = 0.5;
const CL_WAVE: f64 = 47.0;

fn cliff_profile(t: f64) -> f64 {
    if t <= 0.0 {
        1.0
    } else if t >= 1.0 {
        0.0
    } else {
        pow(1.0 - t, 2.2)
    }
}

// SOLITUDE_DOCKS
const DK_X0: f64 = 51.2;
const DK_X1: f64 = 409.6;
const DK_EDGE: f64 = -166.4;
const DK_BACK: f64 = -134.4;
const DK_TOP: f64 = -108.8;
const DK_GATE: [f64; 4] = [236.8, 262.4, -121.6, -108.8]; // x0, x1, z0, z1
const DK_UPPER: [f64; 6] = [-121.6, -115.2, 83.2, 236.8, 34.0, LV_UPPER]; // z0, z1, x0, x1, h0, h1
const DK_HAIRPIN: [f64; 5] = [57.6, 83.2, -134.4, -115.2, 34.0]; // x0, x1, z0, z1, h
const DK_LOWER: [f64; 6] = [-134.4, -128.0, 83.2, 377.6, 34.0, LV_QUAY];
const DK_ARRIVAL: [f64; 3] = [377.6, 409.6, -128.0]; // x0, x1, z1

const MAIN_GATE: [f64; 2] = [318.4, 416.0];
const ROAD_BEND: f64 = 10.0;
const ROAD_HALF: f64 = 5.0;
const ROAD_SHOULDER: f64 = 12.0;
const ROAD_GRADE: f64 = 0.16;

const EAST_EDGE: [[f64; 2]; 11] = [
    [-307.2, 0.0],
    [51.2, 0.0],
    [102.4, 10.0],
    [153.6, 18.0],
    [204.8, 27.0],
    [256.0, 34.0],
    [307.2, 39.0],
    [358.4, 42.0],
    [409.6, 43.0],
    [460.8, 45.0],
    [512.0, 47.0],
];
const SOUTH_EDGE: [[f64; 2]; 11] = [
    [-204.8, 0.0],
    [150.0, 0.0],
    [204.8, 7.0],
    [256.0, 16.0],
    [307.2, 24.0],
    [358.4, 31.0],
    [409.6, 36.0],
    [460.8, 40.0],
    [512.0, 41.0],
    [563.2, 44.0],
    [614.4, 47.0],
];

// SOLITUDE_CRAG
const CRAG_X: f64 = 4.0 * BLOCK_M;
const CRAG_Z: f64 = 3.0 * BLOCK_M;
const CRAG_HALF: f64 = 80.0;
const CRAG_INNER: f64 = 78.0;
const CRAG_RAMP: f64 = 26.0;
const CRAG_RAMP_W: f64 = 12.0;

// SOLITUDE_LANE
const LANE_X0: f64 = 3.0 * BLOCK_M;
const LANE_X1: f64 = 327.6;
fn lane_stair_top() -> f64 {
    81.0 * CELL - 3.0 * BLOCK_M
}
fn lane_stair_foot() -> f64 {
    84.0 * CELL - 3.0 * BLOCK_M
}

// SOLITUDE_TERRACES
const TER_LINE_Z: f64 = 2.0 * BLOCK_M;
const TER_LINE_X0: f64 = -4.5;
const TER_LINE_X1: f64 = 3.0 * BLOCK_M;
const TER_DEPTH: f64 = CELL;
const TER_STAIRS: [[f64; 2]; 3] = [[49.4, 62.8], [130.0, 150.0], [236.0, 256.0]];
const TER_STAIR_W: f64 = 3.6;
const SPUR_X: f64 = 329.6;
const SPUR_Z0: f64 = 393.0;
const SPUR_Z1: f64 = 416.0;
const SPUR_HALF: f64 = CELL / 2.0;

const LOWER: [[usize; 2]; 6] = [[2, 5], [3, 5], [4, 5], [2, 6], [3, 6], [4, 6]];

fn line_noise(along: f64, seed: f64) -> f64 {
    clamp01(
        perlin_noise(along / CL_WAVE + seed * 17.3, seed * 7.1) * 0.75
            + perlin_noise((along * 3.3) / CL_WAVE + seed * 5.9, seed * 3.7 + 40.0) * 0.25,
    )
}

fn table_at(table: &[[f64; 2]], x: f64) -> f64 {
    if x <= table[0][0] {
        return table[0][1];
    }
    for i in 1..table.len() {
        if x <= table[i][0] {
            let ([x0, v0], [x1, v1]) = (table[i - 1], table[i]);
            return v0 + ((v1 - v0) * (x - x0)) / (x1 - x0);
        }
    }
    table[table.len() - 1][1]
}

fn tier_cell(x: f64, z: f64) -> [usize; 2] {
    [
        7f64.min(2f64.max(((x - PIX_X0) / BLOCK_M).floor())) as usize,
        6f64.min(2f64.max(((z - PIX_Z0) / BLOCK_M).floor())) as usize,
    ]
}

fn lower_tier(x: f64, z: f64) -> bool {
    if (LANE_X0..LANE_X1).contains(&x) && z >= lane_stair_foot() {
        return true;
    }
    LOWER.contains(&tier_cell(x, z))
}

fn plateau_height(x: f64, z: f64) -> f64 {
    let (dx, dz) = (x - CRAG_X, z - CRAG_Z);
    if dx.abs() <= CRAG_INNER && dz.abs() <= CRAG_INNER {
        if dz.abs() <= CRAG_RAMP_W / 2.0 && dx < -CRAG_INNER + CRAG_RAMP {
            return LV_CITY + (LV_UPPER - LV_CITY) * smooth((dx + CRAG_HALF) / (CRAG_RAMP + CRAG_HALF - CRAG_INNER));
        }
        return LV_UPPER;
    }
    let (top, foot) = (lane_stair_top(), lane_stair_foot());
    if (LANE_X0..LANE_X1).contains(&x) && (top..foot).contains(&z) {
        return LV_UPPER + ((LV_CITY - LV_UPPER) * (z - top)) / (foot - top);
    }
    if lower_tier(x, z) {
        LV_CITY
    } else {
        LV_UPPER
    }
}

const ON: f64 = 1e-6;
fn within(v: f64, a: f64, b: f64) -> bool {
    v >= a - ON && v <= b + ON
}
pub(crate) fn in_docks(x: f64, z: f64) -> bool {
    within(x, DK_X0, DK_X1) && (DK_EDGE - ON..DK_TOP).contains(&z)
}

fn docks_height(x: f64, z: f64) -> Option<f64> {
    let [gx0, gx1, gz0, gz1] = DK_GATE;
    if within(x, gx0, gx1) && within(z, gz0, gz1) {
        return Some(LV_UPPER);
    }
    let [uz0, uz1, ux0, ux1, uh0, uh1] = DK_UPPER;
    if within(z, uz0, uz1) && within(x, ux0, ux1) {
        return Some(lerp(uh0, uh1, clamp01((x - ux0) / (ux1 - ux0))));
    }
    let [px0, px1, pz0, pz1, ph] = DK_HAIRPIN;
    if within(x, px0, px1) && within(z, pz0, pz1) {
        return Some(ph);
    }
    let [wz0, wz1, wx0, wx1, wh0, wh1] = DK_LOWER;
    if within(z, wz0, wz1) && within(x, wx0, wx1) {
        return Some(lerp(wh0, wh1, clamp01((x - wx0) / (wx1 - wx0))));
    }
    let [ax0, ax1, az1] = DK_ARRIVAL;
    if within(x, DK_X0, DK_X1) && z >= DK_EDGE - ON && (z <= DK_BACK + ON || (within(x, ax0, ax1) && z <= az1 + ON)) {
        return Some(LV_QUAY);
    }
    None
}

fn south_slope(x: f64, z: f64) -> f64 {
    let end = PIX_Z0 + PIX_SIDE;
    let t = table_at(&SOUTH_EDGE, x);
    let top = if lower_tier(x, CL_SOUTH - 6.0) { LV_CITY } else { LV_UPPER };
    t + (top - t) * pow(1.0 - clamp01((z - CL_SOUTH) / (end - CL_SOUTH)), 1.5)
}

const ROAD_STEP: f64 = 12.0;

fn gate_road_line() -> Vec<[f64; 2]> {
    let c: [[f64; 2]; 6] = [
        [204.8, 512.0],
        [204.8, 480.0],
        [470.0, 480.0],
        [470.0, 444.0],
        [MAIN_GATE[0], 444.0],
        [MAIN_GATE[0], MAIN_GATE[1] - 3.0],
    ];
    let r = ROAD_BEND;
    let mut out = vec![c[0]];
    fn run(out: &mut Vec<[f64; 2]>, x: f64, z: f64) {
        let [px, pz] = out[out.len() - 1];
        let n = (hypot(&[x - px, z - pz]) / ROAD_STEP).ceil() as i32;
        for k in 1..=n {
            out.push([px + ((x - px) * k as f64) / n as f64, pz + ((z - pz) * k as f64) / n as f64]);
        }
    }
    for i in 1..c.len() - 1 {
        let ([ax, az], [bx, bz], [cx, cz]) = (c[i - 1], c[i], c[i + 1]);
        let (l1, l2) = (hypot(&[bx - ax, bz - az]), hypot(&[cx - bx, cz - bz]));
        let d1 = [(bx - ax) / l1, (bz - az) / l1];
        let d2 = [(cx - bx) / l2, (cz - bz) / l2];
        let turn = atan2(d1[0] * d2[1] - d1[1] * d2[0], d1[0] * d2[0] + d1[1] * d2[1]);
        let t = r * libm::tan(turn.abs() / 2.0);
        let s0 = [bx - d1[0] * t, bz - d1[1] * t];
        let side = sign(turn);
        let centre = [s0[0] - d1[1] * r * side, s0[1] + d1[0] * r * side];
        let a0 = atan2(s0[1] - centre[1], s0[0] - centre[0]);
        let n = 1f64.max((turn.abs() / (PI / 12.0)).ceil()) as i32;
        run(&mut out, s0[0], s0[1]);
        for k in 1..=n {
            let a = a0 + (turn * k as f64) / n as f64;
            out.push([centre[0] + cos(a) * r, centre[1] + sin(a) * r]);
        }
    }
    let last = c[c.len() - 1];
    run(&mut out, last[0], last[1]);
    out
}

/// gateRoadPoints: the Gate Road's line, each point [x, z, height].
fn gate_road_points() -> Vec<[f64; 3]> {
    let l = gate_road_line();
    let mut h = south_slope(l[0][0], l[0][1]);
    l.iter()
        .enumerate()
        .map(|(i, &[x, z])| {
            if i > 0 {
                h = if i == l.len() - 1 {
                    LV_CITY
                } else {
                    LV_CITY
                        .min(h.max(south_slope(x, z)))
                        .min(h + ROAD_GRADE * hypot(&[x - l[i - 1][0], z - l[i - 1][1]]))
                };
            }
            [x, z, h]
        })
        .collect()
}

/// The relief's tables, computed once per build (the JS's module constants).
pub(crate) struct Relief {
    road: Vec<[f64; 3]>,
}

impl Relief {
    pub(crate) fn new() -> Self {
        Relief { road: gate_road_points() }
    }

    pub(crate) fn gate_road_at(&self, x: f64, z: f64) -> (f64, f64) {
        let p = &self.road;
        let (mut best, mut h) = (f64::INFINITY, 0.0);
        for i in 1..p.len() {
            let ([ax, az, ah], [bx, bz, bh]) = (p[i - 1], p[i]);
            let (ux, uz) = (bx - ax, bz - az);
            let l2 = ux * ux + uz * uz;
            let t = clamp01(((x - ax) * ux + (z - az) * uz) / l2);
            let d = hypot(&[x - ax - ux * t, z - az - uz * t]);
            if d < best {
                best = d;
                h = ah + (bh - ah) * t;
            }
        }
        (best, h)
    }

    fn south_height(&self, x: f64, z: f64) -> f64 {
        let slope = south_slope(x, z);
        let (rd, rh) = self.gate_road_at(x, z);
        if rd <= ROAD_HALF {
            return rh;
        }
        let h = if rd < ROAD_HALF + ROAD_SHOULDER {
            rh + (slope - rh) * smooth((rd - ROAD_HALF) / ROAD_SHOULDER)
        } else {
            slope
        };
        // SOLITUDE_CARRIAGE_STAND
        let (sx0, sx1, sz0, sz1, bank) = (262.4, 294.4, CL_SOUTH, 435.2, 6.4);
        let d = hypot(&[max_of(&[sx0 - x, 0.0, x - sx1]), max_of(&[sz0 - z, 0.0, z - sz1])]);
        if d >= bank {
            h
        } else {
            LV_CITY + (h - LV_CITY) * smooth(d / bank)
        }
    }

    pub(crate) fn height(&self, x: f64, z: f64) -> f64 {
        if let Some(d) = docks_height(x, z) {
            return d;
        }
        let top = if z > CL_SOUTH { self.south_height(x, z) } else { plateau_height(x, z) };
        let h = min_of(&[
            fall(top, 0.0, band_reach(CL_WEST - x, z, 1.0, 15.0)),
            fall(top, 0.0, band_reach(CL_NORTH - z, x, 2.0, 13.0)),
            fall(top, table_at(&EAST_EDGE, z), band_reach(x - CL_EAST, z, 3.0, 18.0)),
        ]);
        (if in_docks(x, z) { LV_QUAY } else { 0.0 }).max(h)
    }
}

fn band_reach(out: f64, along: f64, seed: f64, band: f64) -> f64 {
    let a = line_noise(along, seed);
    let b = line_noise(along * 0.61 + 400.0, seed + 5.0);
    (out - CL_WEAR * a) / (band * (1.0 + CL_WIDEN * b))
}

fn fall(top: f64, foot: f64, t: f64) -> f64 {
    if t <= 0.0 {
        top
    } else {
        foot + (top.max(foot) - foot) * cliff_profile(t)
    }
}

// ---------------------------------------------------------------- src/world/capitalSolitude.js

fn level_y(h: f64) -> f64 {
    h - LV_CITY
}

// SOLITUDE.arch
const ARCH_FROM: f64 = -116.0;
const ARCH_TO: f64 = -4.0;
const ARCH_W: f64 = 30.0;
const ARCH_SPRING_W: f64 = -112.0;
const ARCH_SPRING_E: f64 = -20.0;
const ARCH_CROWN: f64 = 42.0;
const ARCH_PARAPET: f64 = 1.5;
const UNDER: f64 = 16.0;
// SOLITUDE.stack
const ST_X: f64 = -160.0;
const ST_Z: f64 = 0.0;
const ST_R: f64 = 44.0;
const ST_FOOT: f64 = 58.0;
const ST_TOP: f64 = LV_STACK;

fn arch_top(x: f64) -> f64 {
    LV_STACK + (LV_TERRACE - LV_STACK) * clamp01((x - ARCH_FROM) / (ARCH_TO - ARCH_FROM))
}

fn arch_opening(x: f64) -> f64 {
    if x <= ARCH_SPRING_W || x >= ARCH_SPRING_E {
        0.0
    } else {
        ARCH_CROWN * pow(sin(PI * ((x - ARCH_SPRING_W) / (ARCH_SPRING_E - ARCH_SPRING_W))), 0.55)
    }
}

fn st(wall: Tex, roof: Tex, roof_h: f64, foot: f64) -> SquareTower {
    SquareTower { roof_h: Some(roof_h), wall, roof, foot }
}

/// buildSolitudeArch: the sea stack, the natural arch, the palace terrace and its grand stair.
pub fn arch() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let levels: [[f64; 2]; 10] = [
        [-UNDER, ST_FOOT + 5.0],
        [-2.0, ST_FOOT + 3.0],
        [6.0, ST_FOOT + 1.0],
        [14.0, ST_FOOT - 2.0],
        [22.0, ST_FOOT - 3.0],
        [31.0, ST_FOOT - 6.0],
        [39.0, ST_FOOT - 7.0],
        [47.0, ST_FOOT - 10.0],
        [55.0, ST_R + 3.0],
        [ST_TOP, ST_R],
    ];
    let lv: Vec<[f64; 2]> = levels.iter().map(|&[y, r]| [level_y(y), r]).collect();
    rock_column(&mut mb, ROCK, BRIDGE, ST_X, ST_Z, 32, &lv, 5.5, 0x501);
    for i in 0..9 {
        let a = (i as f64 / 9.0) * PI * 2.0 + jitter(&[0x507, i]) * 0.6;
        let r = ST_FOOT + 2.0 + jitter(&[0x508, i]) * 7.0;
        let s = 3.0 + jitter(&[0x509, i]) * 4.0;
        if cos(a) > 0.55 && sin(a).abs() < 0.5 {
            continue;
        }
        let o = Blob { n: 8, rings: 4, rough: 0.3, seed: 0x50a + i };
        blob(&mut mb, ROCK, ST_X + cos(a) * r, level_y(0.5), ST_Z + sin(a) * r, s * 1.4, s * 0.8, s, o);
    }
    let (x0, x1, n, hw) = (ARCH_FROM - 6.0, 4.0, 44usize, ARCH_W / 2.0);
    let xs: Vec<f64> = (0..=n).map(|i| x0 + ((x1 - x0) * i as f64) / n as f64).collect();
    let section = |i: usize, s: f64| -> Vec<V3> {
        let x = xs[i];
        let d = arch_top(x);
        let o = arch_opening(x);
        let ii = if o > 0.0 { o } else { -UNDER };
        let depth = d - ii;
        let flare = |y: f64| 14.0 * clamp01((14.0 - y) / 30.0);
        let j = |k: i32, w: f64| (jitter(&[0x502, i as i32, k, s as i32]) - 0.5) * 2.0 * w;
        let pts = [
            [hw + 0.6, d - 0.2],
            [hw + 1.8 + j(1, 0.5), d - 2.2],
            [hw + 3.5 + j(2, 1.6) + flare(d - 0.18 * depth), d - 0.18 * depth + j(12, 1.0)],
            [hw + 6.0 + j(3, 2.4) + flare(d - 0.4 * depth), d - 0.4 * depth + j(13, 1.4)],
            [hw + 6.5 + j(4, 2.4) + flare(d - 0.62 * depth), d - 0.62 * depth + j(14, 1.4)],
            [hw + 4.5 + j(5, 2.0) + flare(d - 0.82 * depth), d - 0.82 * depth + j(15, 1.0)],
            [hw + 1.0 + j(6, 1.5) + flare(ii + 1.5) * 0.6, ii + 1.5 + j(16, 0.6)],
            [hw - 6.0 + j(7, 2.0), ii + j(17, 0.8)],
            [0.0, ii - 1.2 + j(18, 0.8)],
        ];
        pts.iter().map(|&[z, y]| [x, level_y(y), s * z]).collect()
    };
    let sec_s: Vec<Vec<V3>> = (0..xs.len()).map(|i| section(i, 1.0)).collect();
    let sec_n: Vec<Vec<V3>> = (0..xs.len()).map(|i| section(i, -1.0)).collect();
    for i in 0..n {
        let mid =
            [(xs[i] + xs[i + 1]) / 2.0, level_y((arch_top(xs[i]) + (-UNDER).max(arch_opening(xs[i]))) / 2.0), 0.0];
        for sec in [&sec_s, &sec_n] {
            for k in 0..sec[i].len() - 1 {
                let (a, b, c, d) = (sec[i][k], sec[i + 1][k], sec[i + 1][k + 1], sec[i][k + 1]);
                mb.quad(ROCK, a, b, c, d, outward(a, b, c, mid));
            }
        }
        let (t0, t1, pz) = (level_y(arch_top(xs[i])), level_y(arch_top(xs[i + 1])), hw - 0.6);
        let (xa, xb) = (xs[i], xs[i + 1]);
        mb.quad(BRIDGE, [xa, t0, -pz], [xb, t1, -pz], [xb, t1, pz], [xa, t0, pz], [0.0, 1.0, 0.0]);
        for s in [1.0, -1.0] {
            let sec = if s > 0.0 { &sec_s } else { &sec_n };
            mb.quad(ROCK, [xa, t0, s * pz], [xb, t1, s * pz], sec[i + 1][0], sec[i][0], [0.0, 1.0, 0.0]);
            let (zo, zi, ph) = (s * (pz + 0.5), s * (pz - 0.5), ARCH_PARAPET);
            if xa >= ARCH_FROM - 1.0 && xb <= ARCH_TO + 1.0 {
                mb.quad(
                    NORD,
                    [xa, t0 - 0.6, zo],
                    [xb, t1 - 0.6, zo],
                    [xb, t1 + ph, zo],
                    [xa, t0 + ph, zo],
                    [0.0, 0.0, s],
                );
                mb.quad(NORD, [xa, t0, zi], [xb, t1, zi], [xb, t1 + ph, zi], [xa, t0 + ph, zi], [0.0, 0.0, -s]);
                let up = [0.0, 1.0, 0.0];
                mb.quad(NORD, [xa, t0 + ph, zi], [xb, t1 + ph, zi], [xb, t1 + ph, zo], [xa, t0 + ph, zo], up);
                if i % 2 == 0 {
                    mb.box_(NORD, [(xa + xb) / 2.0, (t0 + t1) / 2.0 + ph + 0.6, s * pz], [1.4, 1.2, 1.0], 0.4);
                }
            }
        }
    }
    let gx = ARCH_FROM + 6.0;
    let gy = level_y(arch_top(gx));
    let (gs, gh, ggh) = (8.0, 15.0, 7.0);
    for s in [1.0, -1.0] {
        square_tower(&mut mb, gx, s * (hw - gs / 2.0 + 1.2), gs, gy + gh, st(NORD, BLUE, 6.0, gy - 6.0));
    }
    hall(&mut mb, NORD, gx, 0.0, gs - 1.5, ARCH_W - 2.0 * gs + 3.0, gy + ggh, gy + gh - 2.0, 0.25);
    crenels(&mut mb, NORD, gx, 0.0, gs - 1.5, ARCH_W - 2.0 * gs + 3.0, gy + gh - 2.0, 2.2, 1.3, 1.4);
    // SOLITUDE.landing
    let (lx0, lx1, lw, stair_to, stair_w) = (-6.0, 46.0, 40.0, 96.0, 14.0);
    let top = level_y(LV_TERRACE);
    let foot = level_y(LV_UPPER);
    let (cx, hz, sw) = ((lx0 + lx1) / 2.0, lw / 2.0, stair_w / 2.0);
    hall(&mut mb, NORD, cx, 0.0, lx1 - lx0, lw, foot - 3.0, top, 0.25);
    let ty = top + 0.02;
    mb.quad(BRIDGE, [lx0, ty, -hz], [lx1, ty, -hz], [lx1, ty, hz], [lx0, ty, hz], [0.0, 1.0, 0.0]);
    for s in [1.0, -1.0] {
        wall_run(&mut mb, NORD, [lx0 + 4.0, s * (hz - 0.4)], [lx1, s * (hz - 0.4)], 0.8, top + 1.1, -top, 4.0);
        wall_run(&mut mb, NORD, [lx1 - 0.4, s * hz], [lx1 - 0.4, s * (sw + 0.6)], 0.8, top + 1.1, -top, 4.0);
    }
    stair(&mut mb, [lx1, 0.0], [stair_to, 0.0], stair_w, top, foot);
    mb
}

/// A stair of 0.3 m steps from its head at `a` (at `top`) down to its foot at `b` (at `foot`), `w` wide.
pub fn stair(mb: &mut MeshBuilder, a: [f64; 2], b: [f64; 2], w: f64, top: f64, foot: f64) {
    let len = hypot(&[b[0] - a[0], b[1] - a[1]]);
    let (ux, uz) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
    let (nx, nz) = (-uz, ux);
    let steps = 1f64.max(round((top - foot) / 0.3)) as i32;
    let run = len / steps as f64;
    let p = |along: f64, across: f64, y: f64| [a[0] + ux * along + nx * across, y, a[1] + uz * along + nz * across];
    for k in 0..steps {
        let y = top - ((top - foot) * k as f64) / steps as f64;
        let s0 = run * k as f64;
        let s1 = len.min(run * (k + 1) as f64 + 0.02);
        let q = [p(s0, -w / 2.0, y), p(s1, -w / 2.0, y), p(s1, w / 2.0, y), p(s0, w / 2.0, y)];
        mb.quad(BRIDGE, q[0], q[1], q[2], q[3], [0.0, 1.0, 0.0]);
        let (f0, f1) = (p(s1, -w / 2.0, foot - 1.0), p(s1, w / 2.0, foot - 1.0));
        mb.quad(BRIDGE, f0, f1, p(s1, w / 2.0, y), p(s1, -w / 2.0, y), [ux, 0.0, uz]);
        for side in [1.0, -1.0] {
            let e = (side * w) / 2.0;
            let n = [nx * side, 0.0, nz * side];
            mb.quad(NORD, p(s0, e, foot - 1.0), p(s1, e, foot - 1.0), p(s1, e, y), p(s0, e, y), n);
        }
    }
    for side in [1.0, -1.0] {
        let e = side * (w / 2.0 + 0.3);
        let (h0, h1) = (top + 1.1, foot + 1.1);
        for off in [0.3, -0.3] {
            let n = [nx * sign(off), 0.0, nz * sign(off)];
            mb.quad(NORD, p(0.0, e + off, top), p(len, e + off, foot), p(len, e + off, h1), p(0.0, e + off, h0), n);
        }
        let up = [0.0, 1.0, 0.0];
        mb.quad(NORD, p(0.0, e - 0.3, h0), p(len, e - 0.3, h1), p(len, e + 0.3, h1), p(0.0, e + 0.3, h0), up);
    }
}

fn rt(y: f64, r_h: f64) -> RoundTower {
    RoundTower { roof_h: Some(r_h), y, wall: MARBLE, roof: BLUE, ..RoundTower::default() }
}

/// buildBluePalace: its court on the stack's top, the hall, the wings, the portico, the tower and the turrets.
pub fn blue_palace() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let y = level_y(ST_TOP);
    translated(&mut mb, ST_X, 0.0, ST_Z, |mb| cap(mb, BRIDGE, 28, ST_R - 0.5, y + 0.03, 1.0, 0.0));
    translated(&mut mb, ST_X, 0.0, ST_Z, |mb| {
        for i in 0..28 {
            let a0 = (i as f64 / 28.0) * PI * 2.0;
            let a1 = ((i + 1) as f64 / 28.0) * PI * 2.0;
            if cos((a0 + a1) / 2.0) > 0.92 {
                continue;
            }
            let r = ST_R - 1.2;
            let (p, q) = ([cos(a0) * r, sin(a0) * r], [cos(a1) * r, sin(a1) * r]);
            translated(mb, 0.0, y, 0.0, |mb| wall_run(mb, MARBLE, p, q, 0.6, 1.1, 0.2, 3.0));
        }
    });
    let (fx, fz, fr) = (-131.0, 0.0, 3.4);
    translated(&mut mb, fx, y, fz, |mb| {
        taper(mb, MARBLE, 16, fr, 0.0, fr, 0.9, vr(1.0));
        cap(mb, WATER, 16, fr - 0.3, 0.6, 1.0, 0.0);
        taper(mb, MARBLE, 8, 0.5, 0.6, 0.35, 3.2, vr(2.0));
    });
    let (hx, hzz, hw, hd, hh, hroof) = (-168.0, 0.0, 46.0, 26.0, 17.0, 11.0);
    hall(&mut mb, MARBLE, hx, hzz, hw, hd, y - 1.0, y + hh, 0.25);
    gable_roof(&mut mb, BLUE, MARBLE, hx, hzz, hw, hd, y + hh, hroof, true, 0.8);
    let mut wx = hx - hw / 2.0 + 4.0;
    while wx <= hx + hw / 2.0 - 4.0 {
        for s in [1.0, -1.0] {
            dark_door(&mut mb, DARK, wx, hzz + (s * hd) / 2.0, 1.6, 4.2, [0.0, s], y + 4.0);
            dark_door(&mut mb, DARK, wx, hzz + (s * hd) / 2.0, 1.4, 2.6, [0.0, s], y + 10.4);
        }
        wx += 4.5;
    }
    let (turret_r, turret_h, turret_roof) = (5.0, 32.0, 11.0);
    for s in [1.0, -1.0] {
        let (wgx, wdz, wgw, wgd, wgh, wgroof) = (-162.0, 23.0, 30.0, 13.0, 13.0, 7.0);
        let wz = hzz + s * wdz;
        hall(&mut mb, MARBLE, wgx, wz, wgw, wgd, y - 1.0, y + wgh, 0.25);
        gable_roof(&mut mb, BLUE, MARBLE, wgx, wz, wgw, wgd, y + wgh, wgroof, true, 0.8);
        let mut wx = wgx - wgw / 2.0 + 3.0;
        while wx <= wgx + wgw / 2.0 - 3.0 {
            dark_door(&mut mb, DARK, wx, wz - (s * wgd) / 2.0, 1.4, 3.4, [0.0, -s], y + 3.5);
            wx += 4.0;
        }
        let o = rt(y, turret_roof - 2.0);
        round_tower(&mut mb, wgx + wgw / 2.0, wz + s * (wgd / 2.0 - 1.0), turret_r - 0.8, turret_h - 8.0, o);
    }
    let ex = hx + hw / 2.0;
    let (po_d, po_w, po_h) = (6.0, 14.0, 10.0);
    for cz in [-4.5, -1.5, 1.5, 4.5] {
        translated(&mut mb, ex + po_d - 0.9, y, hzz + cz, |mb| taper(mb, MARBLE, 10, 0.55, 0.0, 0.48, po_h, vr(3.0)));
    }
    hall(&mut mb, MARBLE, ex + po_d / 2.0, hzz, po_d, po_w, y + po_h, y + po_h + 1.2, 0.25);
    gable_roof(&mut mb, BLUE, MARBLE, ex + po_d / 2.0, hzz, po_d, po_w, y + po_h + 1.2, 3.0, true, 0.4);
    hall(&mut mb, MARBLE, ex + po_d / 2.0, hzz, po_d, po_w, y - 0.6, y + 0.25, 0.25);
    dark_door(&mut mb, DARK, ex, hzz, 4.0, 6.5, [1.0, 0.0], y);
    let (ts, th, spire) = (13.0, 44.0, 17.0);
    let tx = hx - hw / 2.0 + ts / 2.0 + 3.0;
    hall(&mut mb, MARBLE, tx, hzz, ts, ts, y + hh, y + th, 0.25);
    for s in [1.0, -1.0] {
        dark_door(&mut mb, DARK, tx, hzz + (s * ts) / 2.0, 1.4, 4.0, [0.0, s], y + th - 9.0);
        dark_door(&mut mb, DARK, tx + (s * ts) / 2.0, hzz, 1.4, 4.0, [s, 0.0], y + th - 9.0);
    }
    crenels(&mut mb, MARBLE, tx, hzz, ts, ts, y + th, 2.2, 1.3, 1.0);
    pyramid(&mut mb, BLUE, tx, hzz, ts + 1.0, ts + 1.0, y + th + 1.0, spire);
    translated(&mut mb, tx, y + th + 1.0 + spire - 0.5, hzz, |mb| taper(mb, GOLD, 6, 0.5, 0.0, 0.02, 5.0, vr(2.0)));
    for s in [1.0, -1.0] {
        round_tower(&mut mb, hx - hw / 2.0, hzz + (s * hd) / 2.0, turret_r, turret_h, rt(y, turret_roof));
    }
    mb
}

// SOLITUDE.wall
const W_WEST: f64 = -7.0;
const W_NORTH: f64 = -108.0;
const W_EAST: f64 = 530.0;
const W_SOUTH: f64 = 416.0;
const W_THICK: f64 = 5.0;
const W_H: f64 = 14.0;
const W_TOWER: f64 = 10.0;
const W_TOWER_H: f64 = 20.0;
const W_GATE: f64 = 10.0;
const W_GATE_H: f64 = 9.0;
const W_NORTH_GATE: f64 = 250.0;
const W_SOUTH_GATE: f64 = MAIN_GATE[0];
const W_ARCH_GAP: f64 = 17.0;
const W_SINK_NORTH: f64 = 22.0;
const W_SINK_WEST: f64 = 14.0;

fn wall_corners() -> [[f64; 2]; 4] {
    [[W_EAST, W_NORTH], [W_WEST, W_NORTH], [W_WEST, W_SOUTH], [W_EAST, W_SOUTH]]
}

/// solitudeTowers: the corners, a pair at each gate and at the arch, and those along the sides.
fn wall_towers() -> Vec<[f64; 2]> {
    let g = W_GATE / 2.0 + W_TOWER / 2.0 + 0.5;
    let mut out = wall_corners().to_vec();
    out.extend([
        [W_NORTH_GATE - g, W_NORTH],
        [W_NORTH_GATE + g, W_NORTH],
        [W_SOUTH_GATE - g, W_SOUTH],
        [W_SOUTH_GATE + g, W_SOUTH],
        [W_WEST, -W_ARCH_GAP - W_TOWER / 2.0 - 1.5],
        [W_WEST, W_ARCH_GAP + W_TOWER / 2.0 + 1.5],
    ]);
    out.extend([100.0, 430.0].map(|x| [x, W_NORTH]));
    out.extend([120.0, 470.0].map(|x| [x, W_SOUTH]));
    out.extend([150.0, 290.0].map(|z| [W_WEST, z]));
    out.extend([40.0, 170.0, 300.0].map(|z| [W_EAST, z]));
    out
}

/// buildSolitudeWall: the towered rectangle on its cliffs, its gates and gatehouse, and the Gate Road.
fn wall(rel: &Relief, drawn: &Drawn) -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let up = level_y(LV_UPPER);
    let [ne, nw, sw, se] = wall_corners();
    let step_w = [W_WEST, TER_LINE_Z];
    let step_s = [SPUR_X, W_SOUTH];
    let on = |mb: &mut MeshBuilder, base: f64, f: &dyn Fn(&mut MeshBuilder)| translated(mb, 0.0, base, 0.0, |mb| f(mb));
    on(&mut mb, up, &|mb| {
        gated_run(mb, NORD, ne, nw, W_THICK, W_H, W_EAST - W_NORTH_GATE, W_GATE, W_GATE_H, W_SINK_NORTH)
    });
    let (gap_n, gap_s) = ([W_WEST, -W_ARCH_GAP], [W_WEST, W_ARCH_GAP]);
    on(&mut mb, up, &|mb| {
        wall_run(mb, NORD, nw, gap_n, W_THICK, W_H, W_SINK_WEST, 6.0);
        merlons0(mb, NORD, nw, gap_n, W_THICK, W_H);
    });
    on(&mut mb, up, &|mb| {
        wall_run(mb, NORD, gap_s, step_w, W_THICK, W_H, W_SINK_WEST, 6.0);
        merlons0(mb, NORD, gap_s, step_w, W_THICK, W_H);
    });
    wall_run(&mut mb, NORD, step_w, sw, W_THICK, W_H, W_SINK_WEST, 6.0);
    merlons0(&mut mb, NORD, step_w, sw, W_THICK, W_H);
    gated_run(&mut mb, NORD, sw, step_s, W_THICK, W_H, W_SOUTH_GATE - W_WEST, W_GATE, W_GATE_H, 3.0);
    on(&mut mb, up, &|mb| {
        wall_run(mb, NORD, step_s, se, W_THICK, W_H, 3.0 + up, 6.0);
        merlons0(mb, NORD, step_s, se, W_THICK, W_H);
    });
    on(&mut mb, up, &|mb| {
        wall_run0(mb, NORD, se, ne, W_THICK, W_H);
        merlons0(mb, NORD, se, ne, W_THICK, W_H);
    });
    let step = |x: f64, z: f64| z == W_SOUTH && (x - SPUR_X).abs() < W_TOWER;
    let tower_base = |x: f64, z: f64| {
        if (x == W_WEST && z > TER_LINE_Z) || (z == W_SOUTH && x < SPUR_X && !step(x, z)) {
            0.0
        } else {
            up
        }
    };
    let mut towers = wall_towers();
    towers.push(step_w);
    for [x, z] in towers {
        let foot = if z == W_NORTH {
            -W_SINK_NORTH
        } else if x == W_WEST {
            -W_SINK_WEST
        } else if step(x, z) {
            -up - 3.0
        } else {
            -3.0
        };
        on(&mut mb, tower_base(x, z), &|mb| square_tower(mb, x, z, W_TOWER, W_TOWER_H, st(NORD, ROOF, 7.0, foot)));
    }
    let (g_out, g_up, gx) = (1.5, 6.0, W_SOUTH_GATE);
    hall(&mut mb, NORD, gx, W_SOUTH, W_GATE + 1.0, W_THICK + 2.0 * g_out, W_GATE_H, W_H + g_up, 0.25);
    crenels(&mut mb, NORD, gx, W_SOUTH, W_GATE + 1.0, W_THICK + 2.0 * g_out, W_H + g_up, 2.4, 1.3, 1.4);
    dark_door(&mut mb, DARK, gx, W_SOUTH + W_THICK / 2.0 + g_out, 1.4, 2.2, [0.0, 1.0], W_H);
    gate_road(&mut mb, rel, drawn);
    mb
}

/// solitudeDrawn: the relief at the terrain's vertices (32-bit, as the JS's Float32Array), and the ground drawn on
/// them.
pub struct Drawn {
    h: Vec<f32>,
}

const DN: usize = 128;
const DHD: usize = DN + 1;

impl Drawn {
    fn new(rel: &Relief) -> Self {
        let cell = PIX_SIDE / DN as f64;
        let mut h = vec![0f32; DHD * DHD];
        for x in 0..=DN {
            for y in 0..=DN {
                h[x * DHD + y] = rel.height(PIX_X0 + x as f64 * cell, PIX_Z0 + (DN - y) as f64 * cell) as f32;
            }
        }
        Drawn { h }
    }

    fn cell() -> f64 {
        PIX_SIDE / DN as f64
    }

    fn hv(&self, x: i64, y: i64) -> f64 {
        let c = |v: i64| v.clamp(0, DN as i64) as usize;
        self.h[c(x) * DHD + c(y)] as f64
    }

    fn at(&self, ax: f64, az: f64) -> f64 {
        let cell = Self::cell();
        let n = DN as f64;
        let fx = (ax - PIX_X0) / cell;
        let fy = n - (az - PIX_Z0) / cell;
        let qx = 0f64.max((n - 1.0).min(fx.floor()));
        let qy = 0f64.max((n - 1.0).min(fy.floor()));
        let (u, v) = (fx - qx, fy - qy);
        let (qx, qy) = (qx as i64, qy as i64);
        let (h00, h10, h01, h11) = (self.hv(qx, qy), self.hv(qx + 1, qy), self.hv(qx, qy + 1), self.hv(qx + 1, qy + 1));
        if v >= u {
            h00 + v * (h01 - h00) + u * (h11 - h01)
        } else {
            h00 + u * (h10 - h00) + v * (h11 - h10)
        }
    }
}

const ACROSS: usize = 4;

fn gate_road(mb: &mut MeshBuilder, rel: &Relief, d: &Drawn) {
    let road_from = PIX_Z0 + PIX_SIDE - EDGE_BAND as f64 * (PIX_SIDE / 128.0);
    let p = &rel.road;
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 1..p.len() {
        let ([ax, az, _], [bx, bz, _]) = (p[i - 1], p[i]);
        let n = 1f64.max((hypot(&[bx - ax, bz - az]) / 2.0).ceil()) as i32;
        for k in (if i == 1 { 0 } else { 1 })..=n {
            pts.push([ax + ((bx - ax) * k as f64) / n as f64, az + ((bz - az) * k as f64) / n as f64]);
        }
    }
    let across: Vec<[f64; 2]> = (0..pts.len())
        .map(|i| {
            let a = pts[i.saturating_sub(1)];
            let b = pts[(i + 1).min(pts.len() - 1)];
            let l = hypot(&[b[0] - a[0], b[1] - a[1]]);
            [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
        })
        .collect();
    let edge = |i: usize, s: f64| {
        let x = pts[i][0] + across[i][0] * ROAD_HALF * s;
        let z = pts[i][1] + across[i][1] * ROAD_HALF * s;
        [x, level_y(d.at(x, z)) + 0.1, z]
    };
    let falls = |i: usize, s: f64| {
        let [x, y, z] = edge(i, s);
        y - level_y(d.at(x + across[i][0] * 6.0 * s, z + across[i][1] * 6.0 * s)) > 1.8
    };
    for i in 0..pts.len() - 1 {
        let (a0, a1, b0, b1) = (edge(i, -1.0), edge(i, 1.0), edge(i + 1, -1.0), edge(i + 1, 1.0));
        if max_of(&[a0[2], a1[2], b0[2], b1[2]]) > road_from {
            continue;
        }
        for j in 0..2 * ACROSS {
            let s0 = j as f64 / ACROSS as f64 - 1.0;
            let s1 = (j + 1) as f64 / ACROSS as f64 - 1.0;
            mb.quad(BRIDGE, edge(i, s0), edge(i + 1, s0), edge(i + 1, s1), edge(i, s1), [0.0, 1.0, 0.0]);
        }
        for s in [1.0, -1.0] {
            if !falls(i, s) || !falls(i + 1, s) {
                continue;
            }
            let (pa, pb) = if s > 0.0 { (a1, b1) } else { (a0, b0) };
            let h = (pa[1] + pb[1]) / 2.0 + 0.9;
            wall_run(mb, NORD, [pa[0], pa[2]], [pb[0], pb[2]], 0.6, h, -pa[1].min(pb[1]) + 2.5, 3.0);
        }
    }
}

/// buildCastleDour: the curtain on its crag, its towers and gates, the keep, its turrets and the Emperor's Tower.
pub fn castle_dour() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (cx, cz, h, thick, ch, tower, tower_h, gate, gate_h) = (CRAG_X, CRAG_Z, 80.0, 4.0, 16.0, 12.0, 26.0, 10.0, 9.0);
    let up = level_y(LV_UPPER);
    let (ne, nw, sw, se) = ([cx + h, cz - h], [cx - h, cz - h], [cx - h, cz + h], [cx + h, cz + h]);
    gated_run(&mut mb, NORD, ne, nw, thick, up + ch, h, gate, up + gate_h, 3.0);
    gated_run(&mut mb, NORD, nw, sw, thick, up + ch, h, gate, gate_h, 3.0);
    wall_run0(&mut mb, NORD, sw, se, thick, up + ch);
    merlons0(&mut mb, NORD, sw, se, thick, up + ch);
    wall_run0(&mut mb, NORD, se, ne, thick, up + ch);
    merlons0(&mut mb, NORD, se, ne, thick, up + ch);
    for [x, z] in [ne, nw, sw, se] {
        square_tower(&mut mb, x, z, tower, up + tower_h, st(NORD, ROOF, 8.0, -3.0));
    }
    let (kdx, kdz, kw, kd, kh, kroof) = (26.0, 24.0, 36.0, 44.0, 28.0, 11.0);
    let (kx, kz) = (cx + kdx, cz + kdz);
    hall(&mut mb, ASHLAR, kx, kz, kw, kd, up - 3.0, up + kh, 0.25);
    gable_roof(&mut mb, ROOF, ASHLAR, kx, kz, kd, kw, up + kh, kroof, false, 0.8);
    dark_door(&mut mb, DARK, kx - kw / 2.0, kz, 3.6, 5.5, [-1.0, 0.0], up);
    for sx in [1.0, -1.0] {
        for sz in [1.0, -1.0] {
            let (x, z) = (kx + (sx * kw) / 2.0, kz + (sz * kd) / 2.0);
            square_tower(&mut mb, x, z, 6.0, up + kh + 6.0, st(NORD, ROOF, 5.0, up - 3.0));
        }
    }
    let (edx, edz, es, eh, eroof) = (-30.0, -30.0, 12.0, 56.0, 14.0);
    square_tower(&mut mb, cx + edx, cz + edz, es, up + eh, st(ASHLAR, ROOF, eroof, up - 3.0));
    let (p, wx) = (1.6, cx - h);
    for [z0, z1] in [[cz - h, cz - gate / 2.0], [cz + gate / 2.0, cz + h]] {
        hall(&mut mb, NORD, wx - thick / 2.0 - p / 2.0, (z0 + z1) / 2.0, p, z1 - z0, -1.0, 1.6, 0.25);
        hall(&mut mb, BRIDGE, wx + thick / 2.0 + p / 2.0, (z0 + z1) / 2.0, p, z1 - z0, up - 2.0, up + 0.05, 0.25);
    }
    for s in [1.0, -1.0] {
        let z = cz + s * (CRAG_RAMP_W / 2.0 + 0.4);
        let (x0, x1) = (wx + thick / 2.0, wx + CRAG_RAMP + (CRAG_HALF - CRAG_INNER));
        wall_run(&mut mb, NORD, [x0, z], [x1, z], 0.8, up + 1.1, 1.0, 4.0);
    }
    mb
}

/// buildSolitudeDocks: the quay's kerb, the piers, the warehouse and its goods, the Docks Way's parapets.
fn docks(rel: &Relief) -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (q, sea) = (level_y(LV_QUAY), level_y(0.0));
    let c = PIX_SIDE / 128.0;
    let n = DK_EDGE - c;
    let (qx0, qx1) = (DK_X0, DK_X1);
    hall(
        &mut mb,
        NORD,
        (qx0 + qx1) / 2.0,
        (n + DK_EDGE + 1.2) / 2.0,
        qx1 - qx0 + 2.0 * c,
        c + 1.2,
        sea - 4.0,
        q + 0.4,
        0.5,
    );
    hall(&mut mb, NORD, qx0 + (1.2 - c) / 2.0, (n + DK_BACK) / 2.0, c + 1.2, DK_BACK - n, sea - 4.0, q + 0.4, 0.5);
    let az1 = DK_ARRIVAL[2];
    hall(&mut mb, NORD, qx1 - (1.2 - c) / 2.0, (n + az1) / 2.0, c + 1.2, az1 - n, sea - 4.0, q + 0.4, 0.5);
    let (pier_to, pier_w, deck) = (-238.0, 7.0, 1.4);
    for x in [256.0, 335.0] {
        let (len, zc) = (DK_EDGE - pier_to, (DK_EDGE + pier_to) / 2.0);
        hall(&mut mb, TIMBER, x, zc, pier_w, len, q + deck - 0.4, q + deck, 0.5);
        let mut z = DK_EDGE - 4.0;
        while z > pier_to {
            for s in [1.0, -1.0] {
                let c = [x + s * (pier_w / 2.0 - 0.5), (q + deck - 0.4 + sea - 4.0) / 2.0, z];
                mb.box_(TIMBER, c, [0.6, q + deck - 0.4 - sea + 4.0, 0.6], 0.5);
            }
            z -= 8.0;
        }
        for s in [1.0, -1.0] {
            mb.box_(TIMBER, [x + s * (pier_w / 2.0 - 0.4), q + deck + 0.5, pier_to + 1.5], [0.5, 1.0, 0.5], 0.5);
        }
    }
    let (hx, hz, hw, hd, hh, hroof) = (190.0, -153.0, 80.0, 22.0, 11.0, 7.0);
    hall(&mut mb, NORD, hx, hz, hw, hd, q - 1.0, q + WAREHOUSE_PLINTH, 0.25);
    hall(&mut mb, HALF_TIMBER, hx, hz, hw, hd, q + WAREHOUSE_PLINTH, q + hh, 0.25);
    gable_roof(&mut mb, ROOF, HALF_TIMBER, hx, hz, hw, hd, q + hh, hroof, true, 0.8);
    for dx in [-hw / 4.0, hw / 4.0] {
        dark_door(&mut mb, DARK, hx + dx, hz - hd / 2.0, 5.0, 5.0, [0.0, -1.0], q);
    }
    dark_door(&mut mb, DARK, hx + hw / 2.0, hz, 4.0, 4.5, [1.0, 0.0], q);
    for i in 0..10 {
        let x = hx - hw / 2.0 + 4.0 + jitter(&[0x5d1, i]) * (hw - 8.0);
        let z = hz - hd / 2.0 - 2.5 - jitter(&[0x5d2, i]) * 3.0;
        let s = 0.9 + jitter(&[0x5d3, i]) * 0.5;
        if i % 3 != 0 {
            mb.box_(TIMBER, [x, q + s / 2.0, z], [s, s, s], 0.6);
        } else {
            translated(&mut mb, x, q, z, |mb| {
                taper(mb, TIMBER, 8, 0.42, 0.0, 0.42, 1.1, vr(1.0));
                cap(mb, TIMBER, 8, 0.42, 1.1, 1.0, 0.0);
            });
        }
    }
    let ph = 1.1;
    let deck_at = |x: f64, z: f64| level_y(rel.height(x, z));
    let mut parapet = |x0: f64, z0: f64, x1: f64, z1: f64, keep: &dyn Fn(f64, f64) -> bool| {
        let n = 1f64.max((hypot(&[x1 - x0, z1 - z0]) / 3.2).ceil()) as i32;
        for k in 0..n {
            let (kf, k1) = (k as f64, (k + 1) as f64);
            let (ax, az) = (x0 + ((x1 - x0) * kf) / n as f64, z0 + ((z1 - z0) * kf) / n as f64);
            let (bx, bz) = (x0 + ((x1 - x0) * k1) / n as f64, z0 + ((z1 - z0) * k1) / n as f64);
            if !keep((ax + bx) / 2.0, (az + bz) / 2.0) {
                continue;
            }
            let (ya, yb) = (deck_at(ax, az), deck_at(bx, bz));
            wall_run(&mut mb, NORD, [ax, az], [bx, bz], 0.6, ya.max(yb) + ph, -ya.min(yb) + 1.2, 3.0);
        }
    };
    let inset = 0.5;
    let all = |_: f64, _: f64| true;
    let [_, uz1, ..] = DK_UPPER;
    let uz0 = DK_UPPER[0];
    let [px0, px1, pz0, ..] = DK_HAIRPIN;
    let gx1 = DK_GATE[1];
    parapet(px0 + inset, uz0 + inset, gx1, uz0 + inset, &all);
    parapet(px0 + inset, uz1, px0 + inset, pz0 + inset, &all);
    parapet(px0 + inset, pz0 + inset, px1, pz0 + inset, &all);
    let [wz0, _, wx0, wx1, ..] = DK_LOWER;
    let over = |x: f64, z: f64| rel.height(x, z + 0.5 - inset) - LV_QUAY > 1.8;
    parapet(wx0, wz0 + inset, wx1, wz0 + inset, &over);
    mb
}

/// buildSolitudeTerraces: the retaining wall between the tiers, its stairs, the lane's stair and the spur.
pub fn terraces() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let up = level_y(LV_UPPER);
    let sw = TER_STAIR_W;
    let (z0, z1) = (TER_LINE_Z - TER_DEPTH, TER_LINE_Z + 0.4);
    let (lx0, lx1) = (TER_LINE_X0, TER_LINE_X1);
    hall(&mut mb, NORD, (lx0 + lx1) / 2.0, (z0 + z1) / 2.0, lx1 - lx0, z1 - z0, -1.0, up, 0.25);
    let ty = up + 0.03;
    mb.quad(BRIDGE, [lx0, ty, z0], [lx1, ty, z0], [lx1, ty, z1], [lx0, ty, z1], [0.0, 1.0, 0.0]);
    let mut gaps: Vec<[f64; 2]> = TER_STAIRS.iter().map(|&[_, b]| [b, b + sw]).collect();
    dfo_js::sort_by(&mut gaps, |p, q| p[0] - q[0]);
    gaps.push([lx1, lx1]);
    let mut from = lx0;
    for [g0, g1] in gaps {
        if g0 - from > 0.5 {
            wall_run(&mut mb, NORD, [from, z1 - 0.3], [g0, z1 - 0.3], 0.6, up + 1.1, -up, 3.0);
        }
        from = g1;
    }
    for [a, b] in TER_STAIRS {
        let zc = z1 + sw / 2.0;
        stair(&mut mb, [b, zc], [a, zc], sw, up, 0.0);
        hall(&mut mb, BRIDGE, b + sw / 2.0, zc, sw, sw, -1.0, up, 0.25);
        wall_run(&mut mb, NORD, [b, z1 + sw - 0.3], [b + sw, z1 + sw - 0.3], 0.6, up + 1.1, -up, 3.0);
        wall_run(&mut mb, NORD, [b + sw - 0.3, z1], [b + sw - 0.3, z1 + sw - 0.6], 0.6, up + 1.1, -up, 3.0);
    }
    let lw = LANE_X1 - LANE_X0 - 4.4;
    let lx = LANE_X0 + 0.4 + lw / 2.0;
    stair(&mut mb, [lx, lane_stair_top()], [lx, lane_stair_foot()], lw, up, 0.0);
    hall(&mut mb, NORD, SPUR_X, (SPUR_Z0 + SPUR_Z1) / 2.0, 2.0 * SPUR_HALF, SPUR_Z1 - SPUR_Z0, -1.0, up, 0.25);
    let (sl, sr) = (SPUR_X - SPUR_HALF, SPUR_X + SPUR_HALF);
    mb.quad(BRIDGE, [sl, ty, SPUR_Z0], [sr, ty, SPUR_Z0], [sr, ty, SPUR_Z1], [sl, ty, SPUR_Z1], [0.0, 1.0, 0.0]);
    wall_run(&mut mb, NORD, [sl + 0.3, SPUR_Z0], [sl + 0.3, SPUR_Z1], 0.6, up + 1.1, -up, 3.0);
    mb
}

/// CLIFF_STEEP: how steep a terrain cell's corners climb before the rock is drawn over it.
const CLIFF_STEEP: f64 = 3.2;
const SKIN_LEAST: f64 = 0.15;
const SKIN_BULGE: f64 = 1.5;
const SKIN_MASONRY: f64 = 0.25;
const SKIN_SUB: usize = 4;
const SKIN_UNDER: f64 = 6.0;

/// buildSolitudeCliffs: the rock over every steep cell of the terrain's grid, the docks' masonry in their square.
fn cliffs(rel: &Relief, d: &Drawn) -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (n, hd, cell) = (DN, DHD, Drawn::cell());
    let h = |x: i64, y: i64| d.hv(x, y);
    let ax = |x: f64| PIX_X0 + x * cell;
    let az = |y: f64| PIX_Z0 + (n as f64 - y) * cell;
    let on_road = |x: f64, z: f64| rel.gate_road_at(x, z).0 < ROAD_HALF + ROAD_SHOULDER + cell;
    let in_city = |x: f64, z: f64| x > W_WEST && x < W_EAST && z > W_NORTH && z < W_SOUTH;
    let mut steep = vec![0u8; n * n];
    let band = EDGE_BAND;
    for x in band + 1..n - band - 1 {
        for y in band + 1..n - band - 1 {
            let (cxm, cym) = (ax(x as f64 + 0.5), az(y as f64 + 0.5));
            if in_city(cxm, cym) || on_road(cxm, cym) {
                continue;
            }
            let (xi, yi) = (x as i64, y as i64);
            let c = [h(xi, yi), h(xi + 1, yi), h(xi, yi + 1), h(xi + 1, yi + 1)];
            if max_of(&c) - min_of(&c) > CLIFF_STEEP {
                steep[x * n + y] = 1;
            }
        }
    }
    let mut lone = Vec::new();
    for x in 0..n as i64 {
        for y in 0..n as i64 {
            if steep[x as usize * n + y as usize] == 0 {
                continue;
            }
            let mut k = 0;
            for dx in -1..=1i64 {
                for dy in -1..=1i64 {
                    let (px, py) = (x + dx, y + dy);
                    if (dx != 0 || dy != 0)
                        && px >= 0
                        && py >= 0
                        && px < n as i64
                        && py < n as i64
                        && steep[px as usize * n + py as usize] != 0
                    {
                        k += 1;
                    }
                }
            }
            if k < 2 {
                lone.push(x as usize * n + y as usize);
            }
        }
    }
    for i in lone {
        steep[i] = 0;
    }
    let is_steep =
        |x: i64, y: i64| x >= 0 && y >= 0 && x < n as i64 && y < n as i64 && steep[x as usize * n + y as usize] == 1;
    let mut wgt = vec![0f32; hd * hd];
    let mut nrm = vec![0f32; hd * hd * 3];
    for x in 0..=n as i64 {
        for y in 0..=n as i64 {
            let all = is_steep(x - 1, y - 1) && is_steep(x, y - 1) && is_steep(x - 1, y) && is_steep(x, y);
            let at = x as usize * hd + y as usize;
            wgt[at] = if all { 1.0 } else { 0.0 };
            let gx = (h(x + 1, y) - h(x - 1, y)) / (2.0 * cell);
            let gz_s = -(h(x, y + 1) - h(x, y - 1)) / (2.0 * cell);
            let l = hypot(&[gx, 1.0, gz_s]);
            nrm[at * 3] = (-gx / l) as f32;
            nrm[at * 3 + 1] = (1.0 / l) as f32;
            nrm[at * 3 + 2] = (-gz_s / l) as f32;
        }
    }
    let k = SKIN_SUB;
    for qx in 0..n {
        for qy in 0..n {
            if steep[qx * n + qy] == 0 {
                continue;
            }
            let masonry = in_docks(ax(qx as f64 + 0.5), az(qy as f64 + 0.5));
            let tex = if masonry { NORD } else { ROCK };
            let (qxi, qyi) = (qx as i64, qy as i64);
            let (h00, h10, h01, h11) = (h(qxi, qyi), h(qxi + 1, qyi), h(qxi, qyi + 1), h(qxi + 1, qyi + 1));
            let idx = [qx * hd + qy, (qx + 1) * hd + qy, qx * hd + qy + 1, (qx + 1) * hd + qy + 1];
            let at = |u: f64, v: f64| -> V3 {
                let base = if v >= u {
                    h00 + v * (h01 - h00) + u * (h11 - h01)
                } else {
                    h00 + u * (h10 - h00) + v * (h11 - h10)
                };
                let bl = |c: [f64; 4]| {
                    c[0] * (1.0 - u) * (1.0 - v) + c[1] * u * (1.0 - v) + c[2] * (1.0 - u) * v + c[3] * u * v
                };
                let w = bl(idx.map(|i| wgt[i] as f64));
                let nv: [f64; 3] = std::array::from_fn(|kk| bl(idx.map(|i| nrm[i * 3 + kk] as f64)));
                let nl = match hypot(&nv) {
                    0.0 => 1.0,
                    l => l,
                };
                let (x, z) = (ax(qx as f64 + u), az(qy as f64 + v));
                let strata = perlin_noise((x + z) * 0.09, base * 0.33) * 0.7
                    + perlin_noise(x * 0.31 + 91.0, z * 0.31 - base * 0.12) * 0.3;
                let dd = if masonry { SKIN_MASONRY } else { SKIN_LEAST + w * SKIN_BULGE * strata };
                let y = if base <= 0.02 { level_y(base) - SKIN_UNDER } else { level_y(base) };
                [x + (nv[0] / nl) * dd, y + (nv[1] / nl) * dd, z + (nv[2] / nl) * dd]
            };
            let pts: Vec<Vec<V3>> =
                (0..=k).map(|i| (0..=k).map(|j| at(i as f64 / k as f64, j as f64 / k as f64)).collect()).collect();
            for i in 0..k {
                for j in 0..k {
                    let (sw, se, nw, ne) = (pts[i][j], pts[i + 1][j], pts[i][j + 1], pts[i + 1][j + 1]);
                    for [a, b, c] in [[sw, nw, ne], [sw, ne, se]] {
                        if let Some(nn) = face_up(a, b, c) {
                            mb.tri(tex, a, b, c, nn);
                        }
                    }
                }
            }
        }
    }
    mb
}

fn face_up(a: V3, b: V3, c: V3) -> Option<V3> {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = hypot(&n);
    if l.is_nan() || l <= 1e-6 {
        return None;
    }
    Some(if n[1] < 0.0 { n.map(|k| -k / l) } else { n.map(|k| k / l) })
}

/// Solitude's landmark models by id (CAPITAL_MODELS 910110..=910116), as the model door builds them.
pub fn build(id: u32) -> Option<MeshBuilder> {
    Some(match id {
        910110 => arch(),
        910111 => blue_palace(),
        910112 => {
            let rel = Relief::new();
            let d = Drawn::new(&rel);
            wall(&rel, &d)
        }
        910113 => castle_dour(),
        910114 => docks(&Relief::new()),
        910115 => {
            let rel = Relief::new();
            let d = Drawn::new(&rel);
            cliffs(&rel, &d)
        }
        910116 => terraces(),
        _ => return None,
    })
}
