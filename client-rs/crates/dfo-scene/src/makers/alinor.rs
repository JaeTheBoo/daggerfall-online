//! Alinor's landmarks (`src/world/capitalAlinor.js`, its measures from `src/world/capitalPlans.js` ALINOR): the Royal Palace on
//! its three terraces, the bridges over the river, the harbour's quay and piers, the white walls and their towers.
//! Metres from Alinor's anchor, x east, z south.

use super::js::{hypot, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex};
use super::mournhold::BLOCK_M;
use super::paint::{art, urban_art, URBAN_ARCHIVE};
use super::shapes::{
    cap_art, dark_door, gable_roof, hall, ledge0, merlons0, outward, round_tower, taper, vr, vru, wall_run, wall_run0,
    RoundTower,
};

const MARBLE: Tex = cap_art(art::MARBLE);
const GOLD: Tex = cap_art(art::GOLD);
const DARK: Tex = cap_art(art::DARK);
const BRIDGE: Tex = cap_art(art::BRIDGE_STONE);
/// The palace's terraces, keep and wings in dressed white stone.
const DRESSED: Tex = [URBAN_ARCHIVE, urban_art::WHITE_ASHLAR];
/// A ground tile's side: the bank's last tile, where the ground slopes to the river.
const BANK_TILE: f64 = BLOCK_M / 16.0;

// src/world/capitalPlans.js ALINOR.palace
const KEEP: f64 = 36.0;
const KEEP_H: f64 = 30.0;
const WING: [f64; 3] = [30.0, 20.0, 18.0];
const SPIRE_R: f64 = 4.0;
const SPIRE_H: f64 = 50.0;
const SPIRE_ROOF: f64 = 16.0;
const TOWER_R: f64 = 8.0;
const TOWER_H: f64 = 70.0;
const CROWN: f64 = 30.0;
/// Each terrace: [its side, its top].
const TERRACES: [[f64; 2]; 3] = [[190.0, 5.0], [150.0, 10.0], [110.0, 15.0]];
const STAIR_W: f64 = 14.0;
const STAIR_FOOT: f64 = 97.0;
// ALINOR.river, bridges, quay
const RIVER_Z0: f64 = 3.0 * BLOCK_M;
const RIVER_Z1: f64 = 4.0 * BLOCK_M;
const BRIDGES: [f64; 2] = [-1.5 * BLOCK_M, 85.6];
const BRIDGE_W: f64 = 10.0;
const BRIDGE_RISE: f64 = 6.0;
const PARAPET: f64 = 1.1;
const QUAY_EDGE: f64 = 470.0;
const PIERS: [f64; 4] = [-260.0, -150.0, 150.0, 260.0];
const PIER_TO: f64 = 548.0;
const PIER_W: f64 = 6.0;
const PIER_DECK: f64 = 1.2;
// ALINOR.wall
const WALL_WEST: f64 = -329.2;
const WALL_EAST: f64 = 329.2;
const WALL_NORTH: f64 = -124.4;
const WALL_SOUTH: f64 = 466.0;
const WALL_THICK: f64 = 4.0;
const WALL_H: f64 = 12.0;
const WALL_GATE: f64 = 10.0;
const WALL_GATE_H: f64 = 9.0;
const WALL_TOWER: f64 = 4.5;
const WALL_TOWER_H: f64 = 20.0;
const WALL_ROOF: f64 = 10.0;
const WALL_EVERY: f64 = 120.0;
const NORTH_GATE: f64 = 158.0;
/// An abutment's foot over the street: its top a slope from here to the deck's end, never a ledge.
const ABUT_FOOT: f64 = -0.03;

/// alinorStairY: the grand stair's height at z, straight from its foot to the top terrace's edge.
pub fn stair_y(z: f64) -> f64 {
    let top = TERRACES[TERRACES.len() - 1];
    if z.is_nan() {
        return z; // Math.max/min keep a NaN
    }
    0f64.max(top[1].min((top[1] * (STAIR_FOOT - z)) / (STAIR_FOOT - top[0] / 2.0)))
}

fn spire() -> RoundTower {
    RoundTower { roof_h: Some(SPIRE_ROOF), sides: 12, wall: MARBLE, roof: GOLD, y: 0.0 }
}

/// buildAlinorPalace: the terraces cut by the grand stair, the keep banded in gold, its gabled wings, four spires and
/// the great tower under its gilt crown, its door south.
pub fn palace() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (k, w) = (KEEP / 2.0, STAIR_W / 2.0);
    let last = TERRACES[TERRACES.len() - 1];
    let mut y0 = 0.0;
    for [side, top] in TERRACES {
        let s = side / 2.0;
        let zc = STAIR_FOOT - ((STAIR_FOOT - last[0] / 2.0) * top) / last[1];
        hall(&mut mb, DRESSED, -(s + w) / 2.0, 0.0, s - w, side, y0 - 3.0, top, 0.2);
        hall(&mut mb, DRESSED, (s + w) / 2.0, 0.0, s - w, side, y0 - 3.0, top, 0.2);
        hall(&mut mb, DRESSED, 0.0, (zc - s) / 2.0, 2.0 * w, zc + s, y0 - 3.0, top, 0.2);
        for sx in [1.0, -1.0] {
            translated(&mut mb, (sx * (s + w)) / 2.0, top - 0.6, 0.0, |mb| {
                mb.box_(GOLD, [0.0, 0.3, s - 0.3], [s - w, 0.6, 0.6], 0.5)
            });
        }
        y0 = top;
    }
    let top = y0;
    let (foot, head) = ([0.0, 0.0, STAIR_FOOT], [0.0, top, last[0] / 2.0]);
    let (a, b, c, d) = ([-w, foot[1], foot[2]], [w, foot[1], foot[2]], [w, head[1], head[2]], [-w, head[1], head[2]]);
    mb.quad_uv(
        MARBLE,
        a,
        b,
        c,
        d,
        outward(a, b, c, [0.0, -10.0, 0.0]),
        [[0.0, 0.0], [2.0, 0.0], [2.0, -8.0], [0.0, -8.0]],
    );
    for sx in [1.0, -1.0] {
        let x = sx * (w + 0.3);
        let (lo, hi) = ([x, 0.0, foot[2]], [x, top + 1.0, head[2]]);
        mb.quad(MARBLE, [x, 0.0, lo[2]], [x, 0.0, hi[2]], hi, [x, 1.0, lo[2]], [sx, 0.0, 0.0]);
        mb.quad(MARBLE, [x, 0.0, hi[2]], [x, 0.0, lo[2]], [x, 1.0, lo[2]], hi, [-sx, 0.0, 0.0]);
    }
    translated(&mut mb, 0.0, top, 0.0, |mb| {
        hall(mb, DRESSED, 0.0, 0.0, KEEP, KEEP, -3.0, KEEP_H, 0.2);
        translated(mb, 0.0, KEEP_H - 1.2, 0.0, |mb| mb.box_(GOLD, [0.0, 0.6, 0.0], [KEEP + 0.6, 1.2, KEEP + 0.6], 0.5));
        let [ww, wd, wh] = WING;
        for s in [1.0, -1.0] {
            hall(mb, DRESSED, s * (k + ww / 2.0), 0.0, ww, wd, -3.0, wh, 0.2);
            gable_roof(mb, GOLD, DRESSED, s * (k + ww / 2.0), 0.0, ww, wd, wh, 7.0, true, 0.8);
        }
        for sx in [1.0, -1.0] {
            for sz in [1.0, -1.0] {
                round_tower(mb, sx * k, sz * k, SPIRE_R, SPIRE_H, spire());
            }
        }
        taper(mb, MARBLE, 12, TOWER_R, KEEP_H, TOWER_R * 0.85, TOWER_H, vru(6.0, 2.0));
        ledge0(mb, GOLD, 12, TOWER_R + 0.6, TOWER_R * 0.85, TOWER_H, TOWER_H + 1.4);
        taper(mb, GOLD, 12, TOWER_R * 0.85, TOWER_H + 1.4, 0.05, TOWER_H + 1.4 + CROWN, vr(6.0));
        dark_door(mb, DARK, 0.0, k, 5.0, 8.0, [0.0, 1.0], 0.0);
    });
    mb
}

/// alinorAbutments: each bridge's two abutments, [x0, z0, x1, z1], over the bank's last ground tile at each end.
pub fn abutments() -> Vec<[f64; 4]> {
    let hw = BRIDGE_W / 2.0;
    BRIDGES
        .iter()
        .flat_map(|&x| {
            [[x - hw, RIVER_Z0 - BANK_TILE, x + hw, RIVER_Z0], [x - hw, RIVER_Z1, x + hw, RIVER_Z1 + BANK_TILE]]
        })
        .collect()
}

/// A bridge's length from za to zb in n pieces: its walk at y(z), its parapets, and its underside `under` below the
/// walk or, with none, its sides down to `foot`.
#[allow(clippy::too_many_arguments)]
fn span(mb: &mut MeshBuilder, x: f64, za: f64, zb: f64, y: &dyn Fn(f64) -> f64, n: u32, under: Option<f64>, foot: f64) {
    let (hw, ph) = (BRIDGE_W / 2.0, PARAPET);
    for i in 0..n {
        let z0 = za + ((zb - za) * i as f64) / n as f64;
        let z1 = za + ((zb - za) * (i + 1) as f64) / n as f64;
        let (y0, y1) = (y(z0), y(z1));
        let (b0, b1) = match under {
            None => (foot, foot),
            Some(u) => (y0 - u, y1 - u),
        };
        let up = outward([x - hw, y0, z0], [x + hw, y0, z0], [x + hw, y1, z1], [x, -20.0, (z0 + z1) / 2.0]);
        let walk = [[0.0, 0.0], [2.0, 0.0], [2.0, -1.0], [0.0, -1.0]];
        mb.quad_uv(BRIDGE, [x - hw, y0, z0], [x + hw, y0, z0], [x + hw, y1, z1], [x - hw, y1, z1], up, walk);
        if under.is_some() {
            let dn = outward([x - hw, b0, z0], [x + hw, b0, z0], [x + hw, b1, z1], [x, 40.0, (z0 + z1) / 2.0]);
            mb.quad(BRIDGE, [x - hw, b0, z0], [x + hw, b0, z0], [x + hw, b1, z1], [x - hw, b1, z1], dn);
        }
        for s in [1.0, -1.0] {
            let (xo, xi) = (x + s * hw, x + s * (hw - 0.6));
            mb.quad(MARBLE, [xo, b0, z0], [xo, b1, z1], [xo, y1 + ph, z1], [xo, y0 + ph, z0], [s, 0.0, 0.0]);
            mb.quad(MARBLE, [xi, y0, z0], [xi, y1, z1], [xi, y1 + ph, z1], [xi, y0 + ph, z0], [-s, 0.0, 0.0]);
            mb.quad(
                MARBLE,
                [xi, y0 + ph, z0],
                [xi, y1 + ph, z1],
                [xo, y1 + ph, z1],
                [xo, y0 + ph, z0],
                [0.0, 1.0, 0.0],
            );
        }
    }
}

/// buildAlinorBridges: each bridge's deck arched to `BRIDGE_RISE` over the water, its parapets and three piers, and an
/// abutment at each end, its top a ramp from the street to the deck.
pub fn bridges() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (hw, ph, (z0, z1)) = (BRIDGE_W / 2.0, PARAPET, (RIVER_Z0, RIVER_Z1));
    let y_at = |z: f64| 0.3 + (BRIDGE_RISE - 0.3) * sin((PI * (z - z0)) / (z1 - z0));
    for x in BRIDGES {
        span(&mut mb, x, z0, z1, &y_at, 16, Some(1.2), 0.0);
        for t in [0.25, 0.5, 0.75] {
            let z = z0 + (z1 - z0) * t;
            hall(&mut mb, BRIDGE, x, z, BRIDGE_W - 1.0, 3.0, -4.0, y_at(z) - 1.2, 0.3);
        }
        for [zs, ze] in [[z0 - BANK_TILE, z0], [z1 + BANK_TILE, z1]] {
            span(&mut mb, x, zs, ze, &|z| ABUT_FOOT + ((0.3 - ABUT_FOOT) * (z - zs)) / (ze - zs), 1, None, -2.0);
            // Math.sign: zs never equals ze.
            let out = [0.0, 0.0, (zs - ze).signum()];
            mb.quad(
                BRIDGE,
                [x - hw, -2.0, zs],
                [x + hw, -2.0, zs],
                [x + hw, ABUT_FOOT, zs],
                [x - hw, ABUT_FOOT, zs],
                out,
            );
            for s in [1.0, -1.0] {
                mb.quad(
                    MARBLE,
                    [x + s * hw, ABUT_FOOT, zs],
                    [x + s * (hw - 0.6), ABUT_FOOT, zs],
                    [x + s * (hw - 0.6), ABUT_FOOT + ph, zs],
                    [x + s * hw, ABUT_FOOT + ph, zs],
                    out,
                );
            }
            let under = 0.3 - 1.2;
            mb.quad(
                BRIDGE,
                [x - hw, -2.0, ze],
                [x + hw, -2.0, ze],
                [x + hw, under, ze],
                [x - hw, under, ze],
                [0.0, 0.0, -out[2]],
            );
        }
    }
    mb
}

/// buildAlinorHarbour: the quay's kerb along the water and the white piers out into the bay.
pub fn harbour() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    hall(&mut mb, MARBLE, 0.0, QUAY_EDGE - 0.5, 614.0, 1.0, -2.0, 0.6, 0.5);
    let (mid, len) = ((QUAY_EDGE + PIER_TO) / 2.0, PIER_TO - QUAY_EDGE);
    for x in PIERS {
        hall(&mut mb, BRIDGE, x, mid, PIER_W, len, -3.0, PIER_DECK, 0.3);
        for s in [1.0, -1.0] {
            hall(&mut mb, MARBLE, x + s * (PIER_W / 2.0 - 0.3), mid, 0.6, len, PIER_DECK, PIER_DECK + 0.9, 0.5);
        }
    }
    mb
}

/// alinorWallCorners: the south-east end at the quay, the north-east, the north-west, the south-west end.
pub fn wall_corners() -> [[f64; 2]; 4] {
    [[WALL_EAST, WALL_SOUTH], [WALL_EAST, WALL_NORTH], [WALL_WEST, WALL_NORTH], [WALL_WEST, WALL_SOUTH]]
}

/// A gap in a run: the distance along it, the width, and a gate's lintel foot (None: open to the sky).
type Gap = (f64, f64, Option<f64>);

/// brokenRun: a run of the walls from p to q broken for each gap.
fn broken_run(mb: &mut MeshBuilder, p: [f64; 2], q: [f64; 2], mut gaps: Vec<Gap>) {
    let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
    let (ux, uz) = ((q[0] - p[0]) / len, (q[1] - p[1]) / len);
    let at_ = |t: f64| [p[0] + ux * t, p[1] + uz * t];
    dfo_js::sort_by(&mut gaps, |a, b| a.0 - b.0);
    let mut s0 = 0.0;
    for (at, w, lintel) in gaps {
        let (a, b) = (at_(s0), at_(at - w / 2.0));
        wall_run0(mb, MARBLE, a, b, WALL_THICK, WALL_H);
        merlons0(mb, MARBLE, a, b, WALL_THICK, WALL_H);
        if let Some(l) = lintel {
            translated(mb, 0.0, l, 0.0, |mb| {
                wall_run(mb, MARBLE, at_(at - w / 2.0), at_(at + w / 2.0), WALL_THICK, WALL_H - l, 0.0, 6.0)
            });
        }
        s0 = at + w / 2.0;
    }
    wall_run0(mb, MARBLE, at_(s0), q, WALL_THICK, WALL_H);
    merlons0(mb, MARBLE, at_(s0), q, WALL_THICK, WALL_H);
}

/// alinorRiverGaps: where the river runs under the east and west walls, [the distance, the width].
pub fn river_gaps() -> ([f64; 2], [f64; 2]) {
    let w = RIVER_Z1 - RIVER_Z0 - 2.0 * (WALL_TOWER + 1.0);
    let mid = (RIVER_Z0 + RIVER_Z1) / 2.0;
    ([WALL_SOUTH - mid, w], [mid - WALL_NORTH, w])
}

/// buildAlinorWall: white stone on the three landward sides with their gates, open where the river runs under them,
/// slender towers under gold cones.
pub fn wall() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let [se, ne, nw, sw] = wall_corners();
    let side = WALL_SOUTH - WALL_NORTH;
    let (east, west) = river_gaps();
    broken_run(&mut mb, se, ne, vec![(side / 2.0, WALL_GATE, Some(WALL_GATE_H)), (east[0], east[1], None)]);
    broken_run(&mut mb, ne, nw, vec![(WALL_EAST - NORTH_GATE, WALL_GATE, Some(WALL_GATE_H))]);
    broken_run(&mut mb, nw, sw, vec![(side / 2.0, WALL_GATE, Some(WALL_GATE_H)), (west[0], west[1], None)]);
    for [x, z] in towers() {
        let o = RoundTower { roof_h: Some(WALL_ROOF), sides: 12, wall: MARBLE, roof: GOLD, y: 0.0 };
        round_tower(&mut mb, x, z, WALL_TOWER, WALL_TOWER_H, o);
    }
    mb
}

/// alinorTowers: the four ends, a pair at each gate, the north side's between, and a pair at the river.
pub fn towers() -> Vec<[f64; 2]> {
    let g = WALL_GATE / 2.0 + WALL_TOWER + 0.5;
    let mid_z = (WALL_SOUTH + WALL_NORTH) / 2.0;
    let mut out = wall_corners().to_vec();
    out.extend([
        [WALL_WEST, mid_z - g],
        [WALL_WEST, mid_z + g],
        [WALL_EAST, mid_z - g],
        [WALL_EAST, mid_z + g],
        [NORTH_GATE - g, WALL_NORTH],
        [NORTH_GATE + g, WALL_NORTH],
    ]);
    let mut x = WALL_EVERY;
    while x < WALL_EAST - WALL_TOWER * 2.0 {
        out.push([x + g, WALL_NORTH]);
        out.push([-x - g, WALL_NORTH]);
        x += WALL_EVERY;
    }
    for x in [WALL_WEST, WALL_EAST] {
        out.push([x, RIVER_Z0 + WALL_TOWER]);
        out.push([x, RIVER_Z1 - WALL_TOWER]);
    }
    out
}

/// Alinor's landmark models by id (src/world/tamrielCapitals.js CAPITAL_MODELS), as the model door builds them.
pub fn build(id: u32) -> Option<MeshBuilder> {
    Some(match id {
        910130 => palace(),
        910132 => harbour(),
        910133 => wall(),
        910134 => bridges(),
        _ => return None,
    })
}
