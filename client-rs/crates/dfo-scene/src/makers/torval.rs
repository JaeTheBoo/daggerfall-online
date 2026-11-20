//! Torval's landmarks (`src/world/capitalTorval.js`, its measures from `src/world/capitalPlans.js` TORVAL and estateBeds): the
//! Mane's Palace under its great dome with four minarets, the Temple of the Two Moons on its terraces, the Mane's estate
//! of sugarcane with the palanquin on its dais, the quay on Topal Bay, and the sandstone walls with their domed towers.
//! Metres from the city's anchor, drawn as the map reads (+z south).

use super::js::{cos, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex};
use super::mournhold::BLOCK_M;
use super::paint::{art, urban_art, URBAN_ARCHIVE};
use super::shapes::{
    cap_art, crenels, dark_door, dome, entrance_door, gated_run, hall, ledge0, limb_n, outward, pyramid, square_tower,
    taper, vr, vru, SquareTower,
};
use crate::mesh::ModelDoor;

const SAND: Tex = cap_art(art::SANDSTONE);
const TERRA: Tex = cap_art(art::TERRACOTTA);
const GOLD: Tex = cap_art(art::GOLD);
const MARBLE: Tex = cap_art(art::MARBLE);
const DARK: Tex = cap_art(art::DARK);
const TIMBER: Tex = cap_art(art::TIMBER);
const CANE: Tex = cap_art(art::CANE);
const CLOTH: Tex = cap_art(art::CLOTH);
const SAND_BRICK: Tex = [URBAN_ARCHIVE, urban_art::SAND_BRICK];

// src/world/capitalPlans.js TORVAL: the palace, the temple, the estate, the palanquin, the quay and the walls.
const PAL_X: f64 = 0.0;
const PAL_Z: f64 = -BLOCK_M;
const PAL_W: f64 = 64.0;
const PAL_D: f64 = 52.0;
const PAL_H: f64 = 18.0;
const DOME_R: f64 = 18.0;
const DRUM_H: f64 = 6.0;
const DOME_H: f64 = 22.0;
const MINARET_R: f64 = 3.5;
const MINARET_H: f64 = 42.0;
const TEMPLE_X: f64 = 0.0;
const TEMPLE_Z: f64 = BLOCK_M;
const TIERS: [f64; 3] = [70.0, 54.0, 40.0];
const TIER_H: f64 = 4.0;
/// Each moon's [dx, radius, height].
const MASSER: [f64; 3] = [-9.0, 11.0, 13.0];
const SECUNDA: [f64; 3] = [12.0, 7.0, 9.0];
const TEMPLE_DRUM_H: f64 = 5.0;
const EST_HALF: f64 = 98.0;
const EST_H: f64 = 4.0;
const EST_THICK: f64 = 1.2;
const EST_GATE: f64 = 12.0;
const EST_GATE_H: f64 = 6.0;
const EST_PATH: f64 = 4.0;
const EST_BED_H: f64 = 2.8;
const EST_BED_D: f64 = 6.0;
const EST_PITCH: f64 = 15.0;
const PALANQUIN_DZ: f64 = -66.0;
const DAIS: f64 = 10.0;
const DAIS_H: f64 = 1.2;
const QUAY_EDGE: f64 = 368.0;
const PIERS: [f64; 4] = [-260.0, -120.0, 120.0, 260.0];
const PIER_TO: f64 = 440.0;
const PIER_W: f64 = 6.0;
const DECK: f64 = 1.2;

/// src/world/capitalPlans.js TORVAL.wall: the walls' sides, measures and towers.
#[derive(Clone, Copy, Debug)]
pub struct TorvalWall {
    pub west: f64,
    pub east: f64,
    pub north: f64,
    pub south: f64,
    pub thick: f64,
    pub h: f64,
    pub gate: f64,
    pub gate_h: f64,
    pub tower: f64,
    pub tower_h: f64,
    pub every: f64,
    pub north_gate: f64,
}
pub const TORVAL_WALL: TorvalWall = TorvalWall {
    west: -329.2,
    east: 329.2,
    north: -226.8,
    south: 364.0,
    thick: 5.0,
    h: 12.0,
    gate: 10.0,
    gate_h: 8.0,
    tower: 9.0,
    tower_h: 17.0,
    every: 115.0,
    north_gate: 160.0,
};

/// A gilt crescent moon at (x, y, z): a short shaft, then an arc of radius `r` opening upward, thick at its foot and thin
/// at its horns, twice (crossed), so it reads from every side.
pub fn crescent(mb: &mut MeshBuilder, x: f64, y: f64, z: f64, r: f64, tex: Tex) {
    taper(mb, tex, 6, r * 0.12, y, r * 0.08, y + r * 0.5, vr(1.0));
    let (cy, n, a0, a1) = (y + r * 1.3, 8, PI * 1.05, PI * 1.95);
    let th = |t: f64| r * (0.06 + 0.16 * sin(PI * t));
    for (ux, uz) in [(1.0, 0.0), (0.0, 1.0)] {
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            let (b0, b1) = (a0 + (a1 - a0) * t0, a0 + (a1 - a0) * t1);
            limb_n(
                mb,
                tex,
                [x + ux * cos(b0) * r, cy + sin(b0) * r, z + uz * cos(b0) * r],
                [x + ux * cos(b1) * r, cy + sin(b1) * r, z + uz * cos(b1) * r],
                th(t0),
                th(t1),
                5,
            );
        }
    }
}

/// A minaret at (x, z): its slender shaft, a balcony's ledge two-thirds up, its small dome and gilt crescent.
pub fn minaret(mb: &mut MeshBuilder, x: f64, z: f64, r: f64, h: f64) {
    translated(mb, x, 0.0, z, |mb| {
        taper(mb, SAND, 10, r, -3.0, r * 0.85, h, vr(6.0));
        ledge0(mb, SAND, 10, r + 0.8, r * 0.85, h * 0.66, h * 0.66 + 0.6);
        ledge0(mb, SAND, 10, r * 0.85 + 0.4, r * 0.85, h, h + 0.8);
    });
    dome(mb, TERRA, x, h + 0.8, z, r, r * 1.3, 10, 5, 0.35);
    crescent(mb, x, h + 0.8 + r * 1.3 - 0.2, z, 1.1, GOLD);
}

/// THE MANE'S PALACE: a square palace of sandstone, crenellated, its great dome on its drum at the heart, a minaret at
/// each corner; its door south, to the temple.
pub fn mane_palace() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    hall(&mut mb, SAND, PAL_X, PAL_Z, PAL_W, PAL_D, -3.0, PAL_H, 0.2);
    crenels(&mut mb, SAND, PAL_X, PAL_Z, PAL_W, PAL_D, PAL_H, 3.0, 1.4, 1.4);
    translated(&mut mb, PAL_X, 0.0, PAL_Z, |mb| {
        taper(mb, SAND, 16, DOME_R, PAL_H, DOME_R, PAL_H + DRUM_H, vru(4.0, 2.0));
        ledge0(mb, GOLD, 16, DOME_R + 0.5, DOME_R, PAL_H + DRUM_H - 0.8, PAL_H + DRUM_H);
    });
    dome(&mut mb, TERRA, PAL_X, PAL_H + DRUM_H, PAL_Z, DOME_R, DOME_H, 16, 7, 0.3);
    crescent(&mut mb, PAL_X, PAL_H + DRUM_H + DOME_H - 0.4, PAL_Z, 2.6, GOLD);
    for sx in [1.0, -1.0] {
        for sz in [1.0, -1.0] {
            let (x, z) = (PAL_X + sx * (PAL_W / 2.0 + MINARET_R * 0.4), PAL_Z + sz * (PAL_D / 2.0 + MINARET_R * 0.4));
            minaret(&mut mb, x, z, MINARET_R, MINARET_H);
        }
    }
    dark_door(&mut mb, DARK, PAL_X, PAL_Z + PAL_D / 2.0, 6.0, 9.0, [0.0, 1.0], 0.0);
    mb
}

/// The palace's door to its halls, as the map reads (+z south): the castle's way in.
pub fn mane_palace_doors() -> Vec<ModelDoor> {
    vec![entrance_door(PAL_X, PAL_Z + PAL_D / 2.0, 6.0, 9.0, [0.0, 1.0], 0.0)]
}

/// THE TEMPLE OF THE TWO MOONS: three terraces of sandstone, each a step in; on the top two domes on their drums side by
/// side, Masser's of red tile and Secunda's of white stone; its stair north, to the palace.
pub fn two_moons_temple() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    for (i, s) in TIERS.iter().enumerate() {
        let y0 = if i == 0 { -3.0 } else { i as f64 * TIER_H };
        hall(&mut mb, SAND, TEMPLE_X, TEMPLE_Z, *s, *s, y0, (i + 1) as f64 * TIER_H, 0.2);
    }
    let top = TIERS.len() as f64 * TIER_H;
    for ([dx, r, h], tex) in [(MASSER, TERRA), (SECUNDA, MARBLE)] {
        translated(&mut mb, TEMPLE_X + dx, 0.0, TEMPLE_Z, |mb| {
            taper(mb, SAND, 14, r, top, r, top + TEMPLE_DRUM_H, vr(4.0))
        });
        dome(&mut mb, tex, TEMPLE_X + dx, top + TEMPLE_DRUM_H, TEMPLE_Z, r, h, 14, 6, 0.0);
        crescent(&mut mb, TEMPLE_X + dx, top + TEMPLE_DRUM_H + h - 0.2, TEMPLE_Z, r * 0.16, GOLD);
    }
    // the stair: a ramp from the ground to the top terrace's north edge
    let w = 8.0;
    let (z0, z1) = (TEMPLE_Z - TIERS[0] / 2.0 - 18.0, TEMPLE_Z - TIERS[TIERS.len() - 1] / 2.0);
    let (a, b) = ([TEMPLE_X - w / 2.0, 0.0, z0], [TEMPLE_X + w / 2.0, 0.0, z0]);
    let (c, d) = ([TEMPLE_X + w / 2.0, top, z1], [TEMPLE_X - w / 2.0, top, z1]);
    let n = outward(a, b, c, [TEMPLE_X, 0.0, TEMPLE_Z]);
    mb.quad_uv(SAND, a, b, c, d, n, [[0.0, 0.0], [2.0, 0.0], [2.0, -8.0], [0.0, -8.0]]);
    for s in [1.0, -1.0] {
        let x = TEMPLE_X + (s * w) / 2.0;
        mb.tri(SAND, [x, 0.0, z0], [x, 0.0, z1], [x, top, z1], [s, 0.0, 0.0]);
    }
    mb
}

/// src/world/capitalPlans.js estateBeds: the estate's cane beds, each [middle x, middle z, length along x, depth along z], beside
/// the palace east and west and north of it either side of the palanquin's way; each with its mirror across the axis.
pub fn estate_beds() -> Vec<[f64; 4]> {
    let mut out = Vec::new();
    let (x0, x1) = (PAL_W / 2.0 + MINARET_R * 2.0 + 4.0, EST_HALF - 6.0);
    let (n0, n1) = (DAIS / 2.0 + EST_PATH, x0 - EST_PATH);
    let mut z = PAL_Z - EST_HALF + 10.0;
    while z <= PAL_Z + EST_HALF - 10.0 {
        for s in [1.0, -1.0] {
            out.push([(s * (x0 + x1)) / 2.0, z, x1 - x0, EST_BED_D]);
        }
        z += EST_PITCH;
    }
    let mut z = PAL_Z - EST_HALF + 10.0;
    while z + EST_BED_D / 2.0 < PAL_Z - PAL_D / 2.0 - MINARET_R * 2.0 - 2.0 {
        for s in [1.0, -1.0] {
            out.push([(s * (n0 + n1)) / 2.0, z, n1 - n0, EST_BED_D]);
        }
        z += EST_PITCH;
    }
    out
}

/// THE MANE'S ESTATE: its own low wall of sandstone brick round the palace's four blocks, its one gate south; its
/// sugarcane in mirrored beds; the palanquin on its dais north of the palace (litter, posts, cloth canopy, poles).
pub fn mane_estate() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let h = EST_HALF;
    let (ne, nw, sw, se) =
        ([PAL_X + h, PAL_Z - h], [PAL_X - h, PAL_Z - h], [PAL_X - h, PAL_Z + h], [PAL_X + h, PAL_Z + h]);
    for (p, q) in [(ne, nw), (nw, sw), (se, ne)] {
        let (w, d) = ((q[0] - p[0]).abs() + EST_THICK, (q[1] - p[1]).abs() + EST_THICK);
        hall(&mut mb, SAND_BRICK, (p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, w, d, -1.0, EST_H, 0.25);
    }
    gated_run(&mut mb, SAND_BRICK, sw, se, EST_THICK, EST_H, h, EST_GATE, EST_GATE_H, 3.0);
    for [x, z, w, d] in estate_beds() {
        hall(&mut mb, CANE, x, z, w, d, -0.3, EST_BED_H, 0.3);
    }
    let qz = PAL_Z + PALANQUIN_DZ;
    hall(&mut mb, SAND, PAL_X, qz, DAIS, DAIS, -1.0, DAIS_H, 0.25);
    let y = DAIS_H;
    hall(&mut mb, TIMBER, PAL_X, qz, 2.4, 3.4, y + 0.6, y + 1.3, 0.5);
    for sx in [1.0, -1.0] {
        for sz in [1.0, -1.0] {
            mb.box_(TIMBER, [PAL_X + sx * 1.05, y + 2.1, qz + sz * 1.55], [0.18, 1.6, 0.18], 0.5);
        }
        mb.box_(TIMBER, [PAL_X + sx * 0.9, y + 0.9, qz], [0.16, 0.16, 6.4], 0.5);
        // its carrying poles
    }
    pyramid(&mut mb, CLOTH, PAL_X, qz, 2.9, 3.9, y + 2.9, 1.3);
    mb
}

/// THE QUAY: its kerb along the bay and timber piers out over the water.
pub fn torval_quay() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    hall(&mut mb, SAND, 0.0, QUAY_EDGE - 0.5, 614.0, 1.0, -2.0, 0.6, 0.5);
    for x in PIERS {
        hall(&mut mb, TIMBER, x, (QUAY_EDGE + PIER_TO) / 2.0, PIER_W, PIER_TO - QUAY_EDGE, DECK - 0.4, DECK, 0.5);
        let mut z = QUAY_EDGE + 4.0;
        while z < PIER_TO {
            for s in [1.0, -1.0] {
                let c = [x + s * (PIER_W / 2.0 - 0.5), (DECK - 0.4 - 3.0) / 2.0, z];
                mb.box_(TIMBER, c, [0.6, DECK - 0.4 + 3.0, 0.6], 0.5);
            }
            z += 8.0;
        }
    }
    mb
}

/// The walls' corners on the landward sides, in the order whose runs face their merlons out.
pub fn torval_wall_corners(w: &TorvalWall) -> [[f64; 2]; 4] {
    [[w.east, w.south], [w.east, w.north], [w.west, w.north], [w.west, w.south]]
}

/// The walls' towers: the four ends, a pair at each gate, and between.
pub fn torval_towers(w: &TorvalWall) -> Vec<[f64; 2]> {
    let g = w.gate / 2.0 + w.tower / 2.0 + 0.5;
    let mid_z = (w.south + w.north) / 2.0;
    let mut out = torval_wall_corners(w).to_vec();
    out.extend([
        [w.west, mid_z - g],
        [w.west, mid_z + g],
        [w.east, mid_z - g],
        [w.east, mid_z + g],
        [w.north_gate - g, w.north],
        [w.north_gate + g, w.north],
    ]);
    let mut x = w.every;
    while x < w.east - w.tower {
        out.push([x + g, w.north]);
        out.push([-x - g, w.north]);
        x += w.every;
    }
    out
}

/// THE WALLS: sandstone on the three landward sides, a gate in each, square towers under small domes at the corners,
/// by the gates and between.
pub fn torval_wall() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let w = &TORVAL_WALL;
    let [se, ne, nw, sw] = torval_wall_corners(w);
    let side = w.south - w.north;
    gated_run(&mut mb, SAND, se, ne, w.thick, w.h, side / 2.0, w.gate, w.gate_h, 3.0);
    gated_run(&mut mb, SAND, ne, nw, w.thick, w.h, w.east - w.north_gate, w.gate, w.gate_h, 3.0);
    gated_run(&mut mb, SAND, nw, sw, w.thick, w.h, side / 2.0, w.gate, w.gate_h, 3.0);
    for [x, z] in torval_towers(w) {
        square_tower(
            &mut mb,
            x,
            z,
            w.tower,
            w.tower_h,
            SquareTower { wall: SAND, roof_h: Some(0.0), ..Default::default() },
        );
        dome(&mut mb, TERRA, x, w.tower_h + 1.4, z, w.tower * 0.36, w.tower * 0.42, 10, 4, 0.3);
    }
    mb
}

/// Torval's landmark models by id (src/world/tamrielCapitals.js CAPITAL_MODELS), as the model door builds them.
pub fn build(id: u32) -> Option<MeshBuilder> {
    Some(match id {
        910150 => mane_palace(),
        910151 => two_moons_temple(),
        910152 => torval_quay(),
        910153 => torval_wall(),
        910154 => mane_estate(),
        _ => return None,
    })
}
