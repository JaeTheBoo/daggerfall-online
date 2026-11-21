//! The keep of a port's town, the water no ship may stand on (src/systems/naval/harbourKeep.js `harbourKeep`,
//! `CAPITAL_KEEPS`, `capitalKeep`): a harbour capital's own law (Solitude's rock, walls, piers, stack and arch;
//! Alinor's and Torval's walls and piers; the Imperial City's walls, Waterfront piers and lake ways), laid off its
//! slice's anchor, or a walled town's raster. The raster and the walls' test are dfo-sysb `naval::harbour_keep`'s;
//! the town's wall line is the host's (src/world/townWalls.js `townWallOf`, dfo-scene `makers::townwall`).
//!
//! Solitude's rock reads its ground (src/world/solitudeRelief.js `onSolitudeRock`, `solitudeGroundTile`,
//! `solitudeHeight` and what they read). dfo-scene `makers::solitude` ports that relief only inside its crate, so it is
//! ported again here, with V8's math.
//!
//! The capitals' measures are the JS's own numbers (src/world/tamrielCapitals.js SOLITUDE and CAPITALS,
//! src/world/capitalPlans.js ALINOR and TORVAL, src/world/imperialCity.js IMPERIAL, causewayLines and bridgeLine).

use dfo_motor::jsmath::{atan2, ceil, cos, floor, hypot2, max, min, sin, tan};
use dfo_sysb::naval::harbour_keep::{
    in_capital_walls, town_keep_field, town_kept, walls_of, CapitalWalls, KeepField, BLOCK_M, KEEP_SPARE,
};
use dfo_terrain::sampler::perlin_noise;
use dfo_travel::v8math::pow;
use std::f64::consts::PI;
use std::sync::OnceLock;

// ── src/world/solitudeRelief.js ──

const CELL: f64 = BLOCK_M / 16.0;
const PIX_X0: f64 = -2.0 * BLOCK_M;
const PIX_Z0: f64 = -3.0 * BLOCK_M;
const PIX_SIDE: f64 = 8.0 * BLOCK_M;
const LV_CITY: f64 = 46.0;
const LV_UPPER: f64 = 52.0;
const LV_QUAY: f64 = 2.4;
const CL_WEST: f64 = -12.0;
const CL_NORTH: f64 = -112.0;
const CL_EAST: f64 = 546.0;
const CL_SOUTH: f64 = 422.0;
const CL_WEAR: f64 = 12.0;
const CL_WIDEN: f64 = 0.5;
const CL_WAVE: f64 = 47.0;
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
const ROAD_STEP: f64 = 12.0;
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
const CRAG_X: f64 = 4.0 * BLOCK_M;
const CRAG_Z: f64 = 3.0 * BLOCK_M;
const CRAG_HALF: f64 = 80.0;
const CRAG_INNER: f64 = 78.0;
const CRAG_RAMP: f64 = 26.0;
const CRAG_RAMP_W: f64 = 12.0;
const LANE_X0: f64 = 3.0 * BLOCK_M;
const LANE_X1: f64 = 327.6;
const LOWER: [[f64; 2]; 6] = [[2.0, 5.0], [3.0, 5.0], [4.0, 5.0], [2.0, 6.0], [3.0, 6.0], [4.0, 6.0]];
const ON: f64 = 1e-6;
/// The carriage stand outside the main gate: x0, x1, z0, z1, bank (SOLITUDE_CARRIAGE_STAND).
const STAND: [f64; 5] = [262.4, 294.4, CL_SOUTH, 435.2, 6.4];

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
fn stair_top() -> f64 {
    81.0 * CELL - 3.0 * BLOCK_M
}
fn stair_foot() -> f64 {
    84.0 * CELL - 3.0 * BLOCK_M
}
fn cliff_profile(t: f64) -> f64 {
    if t <= 0.0 {
        1.0
    } else if t >= 1.0 {
        0.0
    } else {
        pow(1.0 - t, 2.2)
    }
}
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
fn lower_tier(x: f64, z: f64) -> bool {
    if (LANE_X0..LANE_X1).contains(&x) && z >= stair_foot() {
        return true;
    }
    let c = min(7.0, max(2.0, floor((x - PIX_X0) / BLOCK_M)));
    let r = min(6.0, max(2.0, floor((z - PIX_Z0) / BLOCK_M)));
    LOWER.contains(&[c, r])
}
fn plateau_height(x: f64, z: f64) -> f64 {
    let (dx, dz) = (x - CRAG_X, z - CRAG_Z);
    if dx.abs() <= CRAG_INNER && dz.abs() <= CRAG_INNER {
        if dz.abs() <= CRAG_RAMP_W / 2.0 && dx < -CRAG_INNER + CRAG_RAMP {
            return LV_CITY + (LV_UPPER - LV_CITY) * smooth((dx + CRAG_HALF) / (CRAG_RAMP + CRAG_HALF - CRAG_INNER));
        }
        return LV_UPPER;
    }
    let (top, foot) = (stair_top(), stair_foot());
    if (LANE_X0..LANE_X1).contains(&x) && (top..foot).contains(&z) {
        return LV_UPPER + ((LV_CITY - LV_UPPER) * (z - top)) / (foot - top);
    }
    if lower_tier(x, z) {
        LV_CITY
    } else {
        LV_UPPER
    }
}
fn within(v: f64, a: f64, b: f64) -> bool {
    v >= a - ON && v <= b + ON
}
fn in_docks(x: f64, z: f64) -> bool {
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
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}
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
        let n = ceil(hypot2(x - px, z - pz) / ROAD_STEP);
        let mut k = 1.0;
        while k <= n {
            out.push([px + ((x - px) * k) / n, pz + ((z - pz) * k) / n]);
            k += 1.0;
        }
    }
    for i in 1..c.len() - 1 {
        let ([ax, az], [bx, bz], [cx, cz]) = (c[i - 1], c[i], c[i + 1]);
        let (l1, l2) = (hypot2(bx - ax, bz - az), hypot2(cx - bx, cz - bz));
        let d1 = [(bx - ax) / l1, (bz - az) / l1];
        let d2 = [(cx - bx) / l2, (cz - bz) / l2];
        let turn = atan2(d1[0] * d2[1] - d1[1] * d2[0], d1[0] * d2[0] + d1[1] * d2[1]);
        let t = r * tan(turn.abs() / 2.0);
        let s0 = [bx - d1[0] * t, bz - d1[1] * t];
        let side = sign(turn);
        let centre = [s0[0] - d1[1] * r * side, s0[1] + d1[0] * r * side];
        let a0 = atan2(s0[1] - centre[1], s0[0] - centre[0]);
        let n = max(1.0, ceil(turn.abs() / (PI / 12.0)));
        run(&mut out, s0[0], s0[1]);
        let mut k = 1.0;
        while k <= n {
            let a = a0 + (turn * k) / n;
            out.push([centre[0] + cos(a) * r, centre[1] + sin(a) * r]);
            k += 1.0;
        }
    }
    let last = c[c.len() - 1];
    run(&mut out, last[0], last[1]);
    out
}
/// The Gate Road's points, `[x, z, height]` (gateRoadPoints), made once.
fn gate_road_points() -> &'static [[f64; 3]] {
    static P: OnceLock<Vec<[f64; 3]>> = OnceLock::new();
    P.get_or_init(|| {
        let l = gate_road_line();
        let mut h = south_slope(l[0][0], l[0][1]);
        l.iter()
            .enumerate()
            .map(|(i, &[x, z])| {
                if i > 0 {
                    h = if i == l.len() - 1 {
                        LV_CITY
                    } else {
                        let rise = h + ROAD_GRADE * hypot2(x - l[i - 1][0], z - l[i - 1][1]);
                        min(min(LV_CITY, max(h, south_slope(x, z))), rise)
                    };
                }
                [x, z, h]
            })
            .collect()
    })
}
fn gate_road_at(x: f64, z: f64) -> (f64, f64) {
    let p = gate_road_points();
    let (mut best, mut h) = (f64::INFINITY, 0.0);
    for i in 1..p.len() {
        let ([ax, az, ah], [bx, bz, bh]) = (p[i - 1], p[i]);
        let (ux, uz) = (bx - ax, bz - az);
        let l2 = ux * ux + uz * uz;
        let t = clamp01(((x - ax) * ux + (z - az) * uz) / l2);
        let d = hypot2(x - ax - ux * t, z - az - uz * t);
        if d < best {
            best = d;
            h = ah + (bh - ah) * t;
        }
    }
    (best, h)
}
fn south_height(x: f64, z: f64) -> f64 {
    let slope = south_slope(x, z);
    let (rd, rh) = gate_road_at(x, z);
    if rd <= ROAD_HALF {
        return rh;
    }
    let h = if rd < ROAD_HALF + ROAD_SHOULDER {
        rh + (slope - rh) * smooth((rd - ROAD_HALF) / ROAD_SHOULDER)
    } else {
        slope
    };
    let [sx0, sx1, sz0, sz1, bank] = STAND;
    let d = hypot2(max(max(sx0 - x, 0.0), x - sx1), max(max(sz0 - z, 0.0), z - sz1));
    if d >= bank {
        h
    } else {
        LV_CITY + (h - LV_CITY) * smooth(d / bank)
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
        foot + (max(top, foot) - foot) * cliff_profile(t)
    }
}
/// Solitude's ground over the sea at a point, the anchor's metres (solitudeRelief.js `solitudeHeight`).
pub fn solitude_height(x: f64, z: f64) -> f64 {
    if let Some(d) = docks_height(x, z) {
        return d;
    }
    let top = if z > CL_SOUTH { south_height(x, z) } else { plateau_height(x, z) };
    let h = min(
        min(
            fall(top, 0.0, band_reach(CL_WEST - x, z, 1.0, 15.0)),
            fall(top, 0.0, band_reach(CL_NORTH - z, x, 2.0, 13.0)),
        ),
        fall(top, table_at(&EAST_EDGE, z), band_reach(x - CL_EAST, z, 3.0, 18.0)),
    );
    max(if in_docks(x, z) { LV_QUAY } else { 0.0 }, h)
}
/// Whether a tile of Solitude's ground at its centre is the water: all four corners the sea's (`solitudeGroundTile`'s
/// water; the rock or land past it are one to the keep).
fn solitude_water_tile(x: f64, z: f64) -> bool {
    let h = CELL / 2.0;
    [
        solitude_height(x - h, z - h),
        solitude_height(x + h, z - h),
        solitude_height(x - h, z + h),
        solitude_height(x + h, z + h),
    ]
    .iter()
    .all(|v| *v <= 1e-3)
}
/// Solitude's rock, where no ship's jetty lands (solitudeRelief.js `onSolitudeRock`): its pixel's land but the docks'
/// quay and the tile row on its sea edge.
pub fn on_solitude_rock(x: f64, z: f64) -> bool {
    let (i, j, n) = (floor((x - PIX_X0) / CELL), floor((z - PIX_Z0) / CELL), PIX_SIDE / CELL);
    if i < 0.0 || j < 0.0 || i >= n || j >= n || i.is_nan() || j.is_nan() {
        return false;
    }
    let zq = if (DK_EDGE - CELL..DK_EDGE).contains(&z) { DK_EDGE } else { z };
    if docks_height(x, zq) == Some(LV_QUAY) {
        return false;
    }
    !solitude_water_tile(PIX_X0 + (i + 0.5) * CELL, PIX_Z0 + (j + 0.5) * CELL)
}

// ── src/systems/naval/harbourKeep.js ──

/// A capital's straight piers: its quay's `edge`, out to `pier_to`, each `pier_w` wide at its `piers`.
struct Quay {
    edge: f64,
    pier_to: f64,
    pier_w: f64,
    piers: &'static [f64],
}
fn on_pier(q: &Quay, dx: f64, dz: f64) -> bool {
    dz >= min(q.edge, q.pier_to) - KEEP_SPARE
        && dz <= max(q.edge, q.pier_to) + KEEP_SPARE
        && q.piers.iter().any(|p| (dx - p).abs() <= q.pier_w / 2.0 + KEEP_SPARE)
}
fn seg_distance(x: f64, z: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ux, uz) = (b[0] - a[0], b[1] - a[1]);
    let l = ux * ux + uz * uz;
    let t = if l > 0.0 { max(0.0, min(1.0, ((x - a[0]) * ux + (z - a[1]) * uz) / l)) } else { 0.0 };
    hypot2(x - a[0] - ux * t, z - a[1] - uz * t)
}

const SOLITUDE_DOCKS: Quay = Quay { edge: -166.4, pier_to: -238.0, pier_w: 7.0, piers: &[256.0, 335.0] };
const ALINOR_QUAY: Quay = Quay { edge: 470.0, pier_to: 548.0, pier_w: 6.0, piers: &[-260.0, -150.0, 150.0, 260.0] };
const TORVAL_QUAY: Quay = Quay { edge: 368.0, pier_to: 440.0, pier_w: 6.0, piers: &[-260.0, -120.0, 120.0, 260.0] };
/// SOLITUDE.stack (x, z, foot) and SOLITUDE.arch (to, w).
const STACK: [f64; 3] = [-160.0, 0.0, 58.0];
const ARCH_TO: f64 = -4.0;
const ARCH_W: f64 = 30.0;
/// The arch's foot each side of its middle, and the stack's at the water (`ARCH_FOOT`, `STACK_FOOT`).
pub const ARCH_FOOT: f64 = ARCH_W / 2.0 + 16.0;
pub const STACK_FOOT: f64 = STACK[2] + 19.0;
/// IMPERIAL.cityWall (r, towerR) and IMPERIAL.waterfront (r1, pierTo, pierW; its piers every 2 degrees from 160 to 200).
const IC_WALL: [f64; 2] = [6900.0, 16.0];
const IC_FRONT: [f64; 3] = [8100.0, 8450.0, 10.0];
/// The Imperial City's ways over the lake: its causeways and Talos Bridge (causewayLines, bridgeLine), the JS's own
/// numbers.
const IC_WAYS: [[[f64; 2]; 2]; 5] = [
    [[4879.036790187178, -4879.036790187179], [5232.590180780451, -4930.590180780452]],
    [[4879.036790187179, 4879.036790187178], [5082.300858899107, 4961.300858899106]],
    [[4879.036790187179, 4879.036790187178], [4961.300858899107, 5082.300858899106]],
    [[-1785.8514112073904, 6664.888201394572], [-2088.669693977339, 7795.021418152782]],
    [[-6900.0, 1.2675094371175106e-12], [-10040.0, 1.844318079515914e-12]],
];
/// Half a lake way's width: the wider of the bridge (24) and a causeway (30), and KEEP_SPARE.
const IC_WAY_HALF: f64 = 30.0 / 2.0 + KEEP_SPARE;

/// A capital's walls as a keep reads them (`CAPITAL_WALLS`).
pub fn capital_walls(key: &str) -> Option<CapitalWalls> {
    Some(match key {
        "solitude" => walls_of(-7.0, 530.0, -108.0, 416.0, 5.0, 10.0 / 2.0, false),
        "alinor" => walls_of(-329.2, 329.2, -124.4, 466.0, 4.0, 4.5 + 0.6, true),
        "torval" => walls_of(-329.2, 329.2, -226.8, 364.0, 5.0, 9.0 / 2.0, true),
        _ => return None,
    })
}
/// imperialCity.js `imperialBearing`: degrees clockwise from north.
fn imperial_bearing(x: f64, z: f64) -> f64 {
    let b = (atan2(x, -z) * 180.0) / PI;
    if b < 0.0 {
        b + 360.0
    } else {
        b
    }
}

/// A harbour capital's keep at a point, the anchor's metres (x east, z south) - `None` for a capital that keeps no
/// harbour (`CAPITAL_KEEPS[key]`).
pub fn capital_law(key: &str, dx: f64, dz: f64) -> Option<bool> {
    let walls = |k: &str| capital_walls(k).is_some_and(|w| in_capital_walls(&w, dx, dz));
    Some(match key {
        "solitude" => {
            on_solitude_rock(dx, dz)
                || walls("solitude")
                || on_pier(&SOLITUDE_DOCKS, dx, dz)
                || hypot2(dx - STACK[0], dz - STACK[1]) <= STACK_FOOT + KEEP_SPARE
                || ((STACK[0]..=ARCH_TO + KEEP_SPARE).contains(&dx) && dz.abs() <= ARCH_FOOT + KEEP_SPARE)
        }
        "alinor" => walls("alinor") || on_pier(&ALINOR_QUAY, dx, dz),
        "torval" => walls("torval") || on_pier(&TORVAL_QUAY, dx, dz),
        "imperial-city" => {
            let r = hypot2(dx, dz);
            if r <= IC_WALL[0] + IC_WALL[1] + KEEP_SPARE {
                return Some(true);
            }
            let [r1, pier_to, pier_w] = IC_FRONT;
            if r >= r1 - KEEP_SPARE && r <= pier_to + KEEP_SPARE {
                let b = imperial_bearing(dx, dz);
                let pier = (0..21).map(|k| 160.0 + 2.0 * f64::from(k)).any(|p: f64| {
                    (((b - p + 540.0) % 360.0) - 180.0).abs() * (PI / 180.0) * r <= pier_w / 2.0 + KEEP_SPARE
                });
                if pier {
                    return Some(true);
                }
            }
            IC_WAYS.iter().any(|[a, c]| seg_distance(dx, dz, *a, *c) <= IC_WAY_HALF)
        }
        _ => return None,
    })
}

/// A capital's slice: its plan's anchor (column, row of a block) and its dims' width, and the slice at its centre
/// (src/world/tamrielCapitals.js CAPITALS, capitalDims, capitalCentre), by CAPITALS' index.
const CAPITALS: [([f64; 2], f64, f64); 7] = [
    ([100.0, 100.0], 25.0, 312.0),
    ([2.0, 3.0], 1.0, 0.0),
    ([4.0, 4.0], 1.0, 0.0),
    ([4.0, 2.0], 1.0, 0.0),
    ([4.0, 4.0], 1.0, 0.0),
    ([4.0, 3.0], 1.0, 0.0),
    ([4.0, 3.0], 1.0, 0.0),
];

/// A town's footprint in the scene (metres, z north).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
}

/// What the host knows of a port's town (`harbourKeep`'s `loc`).
#[derive(Debug, Clone, PartialEq)]
pub enum KeepLoc<'a> {
    /// A capital's slice: its key, its CAPITALS index and its slice (`None`: the capital's centre).
    Capital { key: &'a str, k: usize, s: Option<f64> },
    /// A walled town: its wall's line (townWallOf's, the town's metres from its grid's south-west corner, z north)
    /// and its exterior's width and height in blocks.
    Walled { line: &'a [[f64; 2]], width: f64, height: f64 },
}

/// A port town's keep in the scene.
#[derive(Debug, Clone, PartialEq)]
pub enum HarbourKeep {
    /// A capital's law, laid off its anchor at (`ax`, `az`).
    Capital { key: String, ax: f64, az: f64 },
    /// A walled town's raster off its footprint's south-west corner.
    Town { field: KeepField, min_x: f64, min_z: f64 },
}

impl HarbourKeep {
    /// Whether scene point `(x, z)` is kept from the ships.
    pub fn kept(&self, x: f64, z: f64) -> bool {
        match self {
            Self::Capital { key, ax, az } => capital_law(key, x - ax, az - z).unwrap_or(false),
            Self::Town { field, min_x, min_z } => town_kept(field, *min_x, *min_z, x, z),
        }
    }
}

/// THE KEEP OF A PORT'S TOWN (`harbourKeep`): a capital's law off its slice's anchor, a walled town's raster, or
/// `None` where its town keeps none. A walled town's line under three points keeps none, as an unwalled town.
pub fn harbour_keep(loc: &KeepLoc, rect: Rect) -> Option<HarbourKeep> {
    match *loc {
        KeepLoc::Capital { key, k, s } => {
            if !matches!(key, "solitude" | "alinor" | "torval" | "imperial-city") {
                return None;
            }
            let (anchor, w, centre) = *CAPITALS.get(k)?;
            let s = s.unwrap_or(centre);
            let (sx, sy) = (s % w, floor(s / w));
            Some(HarbourKeep::Capital {
                key: key.into(),
                ax: rect.min_x + (anchor[0] - sx * 8.0) * BLOCK_M,
                az: rect.max_z - (anchor[1] - sy * 8.0) * BLOCK_M,
            })
        }
        KeepLoc::Walled { line, width, height } => (line.len() >= 3).then(|| HarbourKeep::Town {
            field: town_keep_field(line, width, height),
            min_x: rect.min_x,
            min_z: rect.min_z,
        }),
    }
}
