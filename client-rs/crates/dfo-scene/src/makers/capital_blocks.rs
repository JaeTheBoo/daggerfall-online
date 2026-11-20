//! The capitals' own blocks, native (`src/world/tamrielCapitals.js` capitalPortBlocks and portBlockJson, the laws of
//! `src/world/capitalPlans.js` and `src/world/tamrielCapitals.js`, the approaches of `src/world/capitalApproaches.js`, the footprint of
//! `src/world/capitalModels.js` capitalFootprint): Mournhold's and Solitude's own blocks, gardens and lakes, each the record
//! `own.rs` `rmb_from_json` reads back from the JS's bake.
//!
//! Not ported: the carriages at the gates (`src/world/capitalCarriages.js`). They stand only where Immersive Travel's records are
//! loaded, and the bake's blocks carry none.

use std::collections::HashSet;
use std::sync::OnceLock;

use dfo_assets::blocks::{
    RmbBlock, RmbBlock3dObjectRecord, RmbBlockFlatObjectRecord, RmbFldHeader, RmbGroundData, RmbGroundScenery,
    RmbGroundTile,
};

use super::capital_model;
use super::js::{hypot, round};
use super::mournhold::BLOCK_M;
use super::solitude::Relief;
use crate::dungeon::hash32;

const TILE_M: f64 = BLOCK_M / 16.0;
const AUTO_M: f64 = BLOCK_M / 64.0;
const RMB_UNITS: i32 = 4096;
pub(crate) const NO_GROUND: i32 = 0xff;
const CLOSED_BYTE: u8 = 0xfe;
const CAPITAL_SALT: u32 = 0xca9c;
const GARDEN_TREES: [i32; 4] = [12, 15, 16, 18];
/// The road painter's middle tile (src/world/road/roadPainter.js TILE.road), the approach's ground.
const APPROACH_TILE: i32 = 46;
const CAPITAL_RIM_TILES: f64 = 11.0;
/// A tile's sixteen automap cells' centres about its centre.
const CELL_OFFS: [f64; 4] = [-2.4, -0.8, 0.8, 2.4];

// ---------------------------------------------------------------- the footprint

/// The automap cells (1.6 m) a capital's models close: capitalFootprint's, the anchor's metres (x east, z south).
pub struct Footprint {
    cells: HashSet<i64>,
}

const FOOT_CELL: f64 = BLOCK_M / 64.0;
const BODY_PLANES: [f64; 3] = [0.5, 1.0, 1.6];

fn foot_key(i: i64, j: i64) -> i64 {
    (i + 4096) * 8192 + (j + 4096)
}

impl Footprint {
    /// Every triangle steeper than a walkable slope, cut at each body plane, the cut walked in quarter cells; then two
    /// cells meeting at a corner joined. `meshes` the models' positions (x east, z north) and indices.
    pub fn of(meshes: &[(&[f32], &[u32])]) -> Self {
        let mut cells = HashSet::new();
        let mut order = Vec::new();
        let add = |k: i64, cells: &mut HashSet<i64>, order: &mut Vec<i64>| {
            if cells.insert(k) {
                order.push(k);
            }
        };
        for &(pos, ix) in meshes {
            let p = |i: usize| pos[i] as f64;
            for t in (0..ix.len() - ix.len() % 3).step_by(3) {
                let v = [ix[t] as usize * 3, ix[t + 1] as usize * 3, ix[t + 2] as usize * 3];
                let [a, b, c] = v;
                let (ux, uy, uz) = (p(b) - p(a), p(b + 1) - p(a + 1), p(b + 2) - p(a + 2));
                let (wx, wy, wz) = (p(c) - p(a), p(c + 1) - p(a + 1), p(c + 2) - p(a + 2));
                let (nx, ny, nz) = (uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx);
                let n = hypot(&[nx, ny, nz]);
                if n.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || ny.abs() > 0.7 * n {
                    continue;
                }
                for h in BODY_PLANES {
                    let mut cut: Vec<[f64; 2]> = Vec::new();
                    for e in 0..3 {
                        let (q, r) = (v[e], v[(e + 1) % 3]);
                        let (yq, yr) = (p(q + 1) - h, p(r + 1) - h);
                        if (yq >= 0.0) == (yr >= 0.0) {
                            continue;
                        }
                        let f = yq / (yq - yr);
                        cut.push([p(q) + (p(r) - p(q)) * f, -(p(q + 2) + (p(r + 2) - p(q + 2)) * f)]);
                    }
                    if cut.len() != 2 {
                        continue;
                    }
                    let ([x0, z0], [x1, z1]) = (cut[0], cut[1]);
                    let steps = 1f64.max((hypot(&[x1 - x0, z1 - z0]) / (FOOT_CELL / 4.0)).ceil());
                    let mut k = 0.0;
                    while k <= steps {
                        let x = x0 + ((x1 - x0) * k) / steps;
                        let z = z0 + ((z1 - z0) * k) / steps;
                        add(
                            foot_key((x / FOOT_CELL).floor() as i64, (z / FOOT_CELL).floor() as i64),
                            &mut cells,
                            &mut order,
                        );
                        k += 1.0;
                    }
                }
            }
        }
        // the JS walks a snapshot in insertion order and reads the live set
        for c in order.clone() {
            let (i, j) = (c.div_euclid(8192) - 4096, c.rem_euclid(8192) - 4096);
            for dj in [1, -1] {
                if cells.contains(&foot_key(i + 1, j + dj))
                    && !cells.contains(&foot_key(i + 1, j))
                    && !cells.contains(&foot_key(i, j + dj))
                {
                    add(foot_key(i + 1, j), &mut cells, &mut order);
                }
            }
        }
        Footprint { cells }
    }

    /// Does a model stand on the cell of (x, z), the anchor's metres.
    pub fn on(&self, x: f64, z: f64) -> bool {
        self.cells.contains(&foot_key((x / FOOT_CELL).floor() as i64, (z / FOOT_CELL).floor() as i64))
    }
}

// ---------------------------------------------------------------- the capitals

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Capital {
    Mournhold,
    Solitude,
}

struct Cap {
    tag: &'static str,
    anchor: [f64; 2],
    plan: [&'static str; 8],
    rim_m: f64,
    models: &'static [u32],
    markers: &'static [[f64; 3]],
}

const MOURNHOLD_CAP: Cap = Cap {
    tag: "MH",
    anchor: [4.0, 4.0],
    plan: [
        "G G G G G G G G",
        "G RESI TEMP F0 F1 RESI RESI G",
        "G RESI RESI F2 F3 LIBR RESI G",
        "G TVRN RESI R0 R1 GENR ARMR G",
        "G MAGE RESI R2 R3 B0 ALCH G",
        "G RESI LIBR P0 P1 B1 GEMS G",
        "G BOOK FIGH P2 P3 BANK PAWN G",
        "G G G G G G G G",
    ],
    rim_m: CAPITAL_RIM_TILES * TILE_M,
    models: &[910120, 910121, 910122, 910123, 910124, 910125],
    markers: &[[0.0, 120.0, 0.0], [-50.0, 205.0, 0.0], [50.0, 205.0, 0.0], [0.0, -110.0, 0.0]],
};
const MOURNHOLD_CODES: [&str; 14] =
    ["F0", "F1", "F2", "F3", "R0", "R1", "R2", "R3", "B0", "P0", "P1", "B1", "P2", "P3"];

const SOLITUDE_CAP: Cap = Cap {
    tag: "SO",
    anchor: [2.0, 3.0],
    plan: [
        "L L L L L L L L",
        "L L L Q0 Q1 Q2 L L",
        "L L P0 MAGE GENR TVRN RESI G",
        "L L P1 LIBR ALCH GEMS RESI G",
        "L L GRVE BOOK ARMR BANK TEMP G",
        "L L RESI FIGH PAWN D0 D1 G",
        "L L RESI RESI TVRN D2 D3 G",
        "L L G G G G G G",
    ],
    // SOLITUDE_EDGE_BAND + 1 tiles
    rim_m: 4.0 * TILE_M,
    models: &[910110, 910111, 910112, 910113, 910114, 910115, 910116],
    markers: &[[96.0, -60.0, 6.0], [96.0, 60.0, 6.0], [318.4, 398.0, 0.0]],
};
const SOLITUDE_CODES: [&str; 9] = ["P0", "P1", "Q0", "Q1", "Q2", "D0", "D1", "D2", "D3"];

fn cap_of(c: Capital) -> &'static Cap {
    match c {
        Capital::Mournhold => &MOURNHOLD_CAP,
        Capital::Solitude => &SOLITUDE_CAP,
    }
}

fn codes_of(c: Capital) -> &'static [&'static str] {
    match c {
        Capital::Mournhold => &MOURNHOLD_CODES,
        Capital::Solitude => &SOLITUDE_CODES,
    }
}

/// A block's own metres (x east, z north) at the plan's (cx, r) as the anchor's (x east, z south).
fn anchor_metres(cap: &Cap, cx: usize, r: usize, x: f64, z: f64) -> [f64; 2] {
    [(cx as f64 - cap.anchor[0]) * BLOCK_M + x, (r as f64 + 1.0 - cap.anchor[1]) * BLOCK_M - z]
}

/// inCapitalRim: within the rim of the plan's outer edge (x east, z south of its north-west corner).
fn in_rim(cap: &Cap, x: f64, z: f64) -> bool {
    let m = cap.rim_m;
    x < m || z < m || x > 8.0 * BLOCK_M - m || z > 8.0 * BLOCK_M - m
}

/// capitalCarrier: the first own block in the plan's order whose square has the anchor on it.
fn carrier(c: Capital) -> Option<(usize, usize)> {
    let cap = cap_of(c);
    let [ax, ar] = cap.anchor;
    for r in 0..8 {
        for (cx, cell) in cap.plan[r].split(' ').enumerate() {
            let (fx, fr) = (cx as f64, r as f64);
            if codes_of(c).contains(&cell) && fx <= ax && ax <= fx + 1.0 && fr <= ar && ar <= fr + 1.0 {
                return Some((cx, r));
            }
        }
    }
    None
}

// ---------------------------------------------------------------- Mournhold's laws (src/world/capitalPlans.js)

fn in_box(dx: f64, dz: f64, x: f64, z: f64, w: f64, d: f64) -> bool {
    (dx - x).abs() < w / 2.0 && (dz - z).abs() < d / 2.0
}

const MH_PLAZA_Z: f64 = 2.0 * BLOCK_M;
const MH_PLAZA_R: f64 = 70.0;

fn mournhold_tile(dx: f64, dz: f64) -> i32 {
    let (x, z) = (dx - 0.0, dz - MH_PLAZA_Z);
    if x.abs() >= BLOCK_M || z.abs() >= BLOCK_M {
        return 3;
    }
    let r = hypot(&[x, z]);
    if r < 20.0 || x.abs() < 4.0 || z.abs() < 4.0 || (r - MH_PLAZA_R).abs() < 3.0 {
        3
    } else {
        2
    }
}

fn mournhold_closed(dx: f64, dz: f64) -> bool {
    let (x, z) = (dx - 0.0, dz - MH_PLAZA_Z);
    let r = hypot(&[x, z]);
    if in_box(dx, dz, 0.0, MH_PLAZA_Z, 12.0 + 1.0, 12.0 + 1.0) {
        return true;
    }
    if (r - MH_PLAZA_R).abs() < 1.2 && x.abs().min(z.abs()) > 8.0 / 2.0 {
        return true;
    }
    if in_box(dx, dz, 0.0, -2.0 * BLOCK_M, 72.0, 72.0) {
        return true;
    }
    if [-55.0, 55.0].iter().any(|&px| in_box(dx, dz, px, (-152.0 + -112.0) / 2.0, 16.0, -112.0 - -152.0)) {
        return true;
    }
    in_box(dx, dz, 0.0, 0.0, 84.0, 56.0)
}

/// Mournhold's approaches (src/world/capitalApproaches.js, its span one pixel): each gate's rectangles in its side's frame
/// `[u, v]`, with the side's edge.
struct Way {
    side: u8,
    edge: f64,
    rects: Vec<[f64; 4]>,
}

fn side_uv(side: u8, x: f64, z: f64, e: f64) -> [f64; 2] {
    match side {
        b'N' => [x, z - e],
        b'S' => [x, e - z],
        b'W' => [z, x - e],
        _ => [z, e - x],
    }
}

fn mournhold_ways() -> &'static [Way] {
    static WAYS: OnceLock<Vec<Way>> = OnceLock::new();
    WAYS.get_or_init(|| {
        let cap = &MOURNHOLD_CAP;
        let [ax, ar] = cap.anchor;
        let gates: [(u8, [f64; 2]); 4] =
            [(b'N', [0.0, -330.0]), (b'E', [330.0, 0.0]), (b'S', [0.0, 330.0]), (b'W', [-330.0, 0.0])];
        let (t, h) = (TILE_M, TILE_M);
        let mut out = Vec::new();
        for (side, g) in gates {
            let lateral = if side == b'W' || side == b'E' { 1 } else { 0 };
            let e = match side {
                b'N' => -ar * BLOCK_M,
                b'S' => (8.0 - ar) * BLOCK_M,
                b'W' => -ax * BLOCK_M,
                _ => (8.0 - ax) * BLOCK_M,
            };
            let s = ((g[lateral] + cap.anchor[lateral] * BLOCK_M) / (8.0 * BLOCK_M)).floor().clamp(0.0, 0.0);
            let mid = (8.0 * s + 4.0 - cap.anchor[lateral]) * BLOCK_M;
            let arrival = if lateral == 1 { [e, mid] } else { [mid, e] };
            let [ua, _] = side_uv(side, arrival[0], arrival[1], e);
            let [ug0, vg] = side_uv(side, g[0], g[1], e);
            let ug = round(ug0 / t) * t;
            let rects = if (ug - ua).abs() < t {
                vec![[ua - h, 0.0, ua + h, vg]]
            } else {
                let vs = vg - 3.0 * t;
                vec![
                    [ua - h, 0.0, ua + h, vs + h],
                    [ua.min(ug) - h, vs - h, ua.max(ug) + h, vs + h],
                    [ug - h, vs - h, ug + h, vg],
                ]
            };
            out.push(Way { side, edge: e, rects });
        }
        out
    })
}

// ---------------------------------------------------------------- Solitude's laws (src/world/tamrielCapitals.js)

const SO_WATER: i32 = 0;
const SO_ROCK: i32 = 1;
const SO_GRASS: i32 = 2;
const SO_STONE: i32 = 3;

fn solitude_relief() -> &'static Relief {
    static R: OnceLock<Relief> = OnceLock::new();
    R.get_or_init(Relief::new)
}

/// solitudeGroundTile: the water where all four corners are the sea's, the rock where they climb over 3.2 m, else
/// `land`.
fn solitude_ground_tile(x: f64, z: f64, land: i32) -> i32 {
    let rel = solitude_relief();
    let h = super::solitude::CELL / 2.0;
    let c = [rel.height(x - h, z - h), rel.height(x + h, z - h), rel.height(x - h, z + h), rel.height(x + h, z + h)];
    if c.iter().all(|&v| v <= 1e-3) {
        return SO_WATER;
    }
    let max = c.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = c.iter().copied().fold(f64::INFINITY, f64::min);
    if max - min > 3.2 {
        SO_ROCK
    } else {
        land
    }
}

fn solitude_closed(dx: f64, dz: f64) -> bool {
    let half = 5.0 / 2.0 + 0.5;
    if solitude_ground_tile(dx, dz, SO_STONE) != SO_STONE {
        return true;
    }
    if (0.0..96.0).contains(&dx) && dz.abs() < 40.0 / 2.0 {
        return true;
    }
    if (dz - -108.0).abs() < half && (dx - 250.0).abs() > 10.0 / 2.0 {
        return true;
    }
    if (dx - 530.0).abs() < half && dz > -108.0 && dz < 416.0 {
        return true;
    }
    if (dx - 190.0).abs() < 80.0 / 2.0 && (dz - -153.0).abs() < 22.0 / 2.0 {
        return true;
    }
    let (cx, cz) = (dx - 4.0 * BLOCK_M, dz - 3.0 * BLOCK_M);
    let r = cx.abs().max(cz.abs());
    if (r - 80.0).abs() < 4.0 / 2.0 + 0.5
        && !(cx < 0.0 && cz.abs() < 10.0 / 2.0)
        && !(cz < 0.0 && cx.abs() < 10.0 / 2.0)
    {
        return true;
    }
    if (cx.abs() - 80.0).abs() < 12.0 / 2.0 && (cz.abs() - 80.0).abs() < 12.0 / 2.0 {
        return true;
    }
    if (cx - 26.0).abs() < 36.0 / 2.0 && (cz - 24.0).abs() < 44.0 / 2.0 {
        return true;
    }
    (cx - -30.0).abs() < 12.0 / 2.0 && (cz - -30.0).abs() < 12.0 / 2.0
}

fn solitude_approach(dx: f64, dz: f64) -> bool {
    (416.0 - 3.0..=-3.0 * BLOCK_M + 8.0 * BLOCK_M).contains(&dz)
        && solitude_relief().gate_road_at(dx, dz).0 <= 5.0 + TILE_M / 2.0
}

// ---------------------------------------------------------------- the laws by capital

fn own_tile(c: Capital, dx: f64, dz: f64) -> i32 {
    match c {
        Capital::Mournhold => mournhold_tile(dx, dz),
        Capital::Solitude => solitude_ground_tile(dx, dz, SO_STONE),
    }
}

fn own_closed(c: Capital, dx: f64, dz: f64) -> bool {
    match c {
        Capital::Mournhold => mournhold_closed(dx, dz),
        Capital::Solitude => solitude_closed(dx, dz),
    }
}

/// onCapitalApproach, the anchor's metres.
fn on_way(c: Capital, x: f64, z: f64) -> bool {
    match c {
        Capital::Mournhold => mournhold_ways().iter().any(|w| {
            let [u, v] = side_uv(w.side, x, z, w.edge);
            w.rects.iter().any(|&[u0, v0, u1, v1]| u > u0 && u < u1 && v > v0 && v < v1)
        }),
        Capital::Solitude => solitude_approach(x, z),
    }
}

/// The capital's garden ground law (`cap.ground.garden`): its tile and its shut, or None for the shared garden's.
fn garden_law(c: Capital, dx: f64, dz: f64) -> Option<(i32, bool)> {
    match c {
        Capital::Mournhold => None,
        Capital::Solitude => {
            let t = solitude_ground_tile(dx, dz, SO_GRASS);
            Some((t, t != SO_GRASS))
        }
    }
}

/// The capital's lake ground law (`cap.ground.lake`), or None for plain water.
fn lake_law(c: Capital) -> bool {
    c == Capital::Solitude
}

fn lake_tile(dx: f64, dz: f64) -> i32 {
    solitude_ground_tile(dx, dz, if super::solitude::in_docks(dx, dz) { SO_STONE } else { SO_ROCK })
}

fn lake_closed(dx: f64, dz: f64) -> bool {
    !super::solitude::in_docks(dx, dz) || solitude_ground_tile(dx, dz, SO_STONE) != SO_STONE
}

fn garden_tree(x: f64, z: f64) -> i32 {
    let h = hash32(&[CAPITAL_SALT, x.floor() as i64 as u32, z.floor() as i64 as u32, 9]);
    if h.is_multiple_of(5) {
        GARDEN_TREES[((h >> 3) % 4) as usize]
    } else {
        -1
    }
}

fn footprint(c: Capital) -> &'static Footprint {
    static MH: OnceLock<Footprint> = OnceLock::new();
    static SO: OnceLock<Footprint> = OnceLock::new();
    let cell = if c == Capital::Mournhold { &MH } else { &SO };
    cell.get_or_init(|| {
        let models: Vec<_> = cap_of(c).models.iter().filter_map(|&id| capital_model(id)).collect();
        let meshes: Vec<(&[f32], &[u32])> = models.iter().map(|m| (&m.positions[..], &m.indices[..])).collect();
        Footprint::of(&meshes)
    })
}

// ---------------------------------------------------------------- the blocks

/// portBlockJson read back by blockFromJson: the ground at each tile's centre, the trees, the automap, the records.
pub(crate) fn port_block(
    name: &str,
    tile: impl Fn(f64, f64) -> i32,
    tree: impl Fn(f64, f64) -> i32,
    closed: impl Fn(f64, f64) -> bool,
    models: Vec<RmbBlock3dObjectRecord>,
    flats: Vec<RmbBlockFlatObjectRecord>,
) -> RmbBlock {
    let blank_tile = RmbGroundTile { tile_bitfield: 0, texture_record: 0, is_rotated: false, is_flipped: false };
    let blank_tree = RmbGroundScenery { tile_bitfield: 255, unknown1: 0, texture_record: -1 };
    let mut tiles = vec![vec![blank_tile; 16]; 16];
    let mut trees = vec![vec![blank_tree; 16]; 16];
    for ty in 0..16 {
        for tx in 0..16 {
            let (x, z) = ((tx as f64 + 0.5) * TILE_M, (15.0 - ty as f64 + 0.5) * TILE_M);
            let t = tile(x, z);
            let bits = if t == NO_GROUND { NO_GROUND } else { t & 0x3f } as u8;
            tiles[tx][ty] = RmbGroundTile {
                tile_bitfield: bits,
                texture_record: bits & 0x3f,
                is_rotated: bits & 0x40 == 0x40,
                is_flipped: bits & 0x80 == 0x80,
            };
            let rec = tree(x, z);
            trees[tx][ty] = RmbGroundScenery {
                tile_bitfield: if rec < 0 { 255 } else { ((rec + 1) * 4) as u8 },
                unknown1: 0,
                texture_record: rec,
            };
        }
    }
    let mut auto = Vec::with_capacity(64 * 64);
    for ay in 0..64 {
        for ax in 0..64 {
            let (x, z) = ((ax as f64 + 0.5) * AUTO_M, (63.0 - ay as f64 + 0.5) * AUTO_M);
            auto.push(if closed(x, z) { CLOSED_BYTE } else { 0 });
        }
    }
    RmbBlock {
        fld_header: RmbFldHeader {
            num_block_data_records: 0,
            num_misc3d_object_records: models.len() as u8,
            num_misc_flat_object_records: flats.len() as u8,
            block_positions: Vec::new(),
            building_data_list: Vec::new(),
            section2_unknown_data: Vec::new(),
            block_data_sizes: Vec::new(),
            ground_data: RmbGroundData { header: Vec::new(), ground_tiles: tiles, ground_scenery: trees },
            auto_map_data: auto,
            name: name.to_string(),
            other_names: Vec::new(),
        },
        sub_records: Vec::new(),
        misc3d_object_records: models,
        misc_flat_object_records: flats,
    }
}

/// miscModelAt: a misc model at a block's metres (x, z) on the ground.
pub(crate) fn misc_model_at(id: u32, x: f64, z: f64) -> RmbBlock3dObjectRecord {
    RmbBlock3dObjectRecord {
        object_id1: 0,
        object_id2: 0,
        model_id: id.to_string(),
        model_id_num: id as i32,
        object_type: 0,
        unknown1: 0,
        unknown2: 0,
        unknown3: 0,
        x_pos1: 0,
        y_pos1: 0,
        z_pos1: 0,
        x_pos: round(x / 0.025) as i32,
        y_pos: -4,
        z_pos: round(z / 0.025) as i32 - RMB_UNITS,
        null_value2: 0,
        x_rotation: 0,
        y_rotation: 0,
        z_rotation: 0,
        unknown4: 0,
        unknown5: 0,
    }
}

/// startMarkerAt: the editor's start marker (archive 199, record 10) at a block's metres, `h` over the ground.
pub(crate) fn start_marker_at(x: f64, z: f64, h: f64) -> RmbBlockFlatObjectRecord {
    RmbBlockFlatObjectRecord {
        position: 0,
        x_pos: round(x / 0.025) as i32,
        y_pos: if h != 0.0 { -(round(h / 0.025) as i32) } else { 0 },
        z_pos: round(z / 0.025) as i32 - RMB_UNITS,
        texture_bitfield: (199 << 7) | 10,
        texture_archive: 199,
        texture_record: 10,
        faction_id: 0,
        flags: 0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Own,
    Garden,
    Lake,
}

/// Which capital's block a name is, of what kind, at which plan cell (cx, r).
fn locate(name: &str) -> Option<(Capital, Kind, usize, usize)> {
    for c in [Capital::Mournhold, Capital::Solitude] {
        let cap = cap_of(c);
        for r in 0..8 {
            for (cx, cell) in cap.plan[r].split(' ').enumerate() {
                let cell36 = |k: &str| {
                    let d = |n: usize| std::char::from_digit(n as u32, 36).unwrap_or('0');
                    format!("TES{k}{}{}{}.RMB", cap.tag, d(r), d(cx))
                };
                let ring = r == 0 || cx == 0 || r == 7 || cx == 7;
                let hit = if codes_of(c).contains(&cell) {
                    name == format!("TESA{}{cell}.RMB", cap.tag).as_str()
                } else if cell == "G" {
                    name == cell36("G")
                } else if cell == "L" && (ring || lake_law(c)) {
                    name == cell36("L")
                } else {
                    false
                };
                if hit {
                    let kind = match cell {
                        "G" => Kind::Garden,
                        "L" => Kind::Lake,
                        _ => Kind::Own,
                    };
                    return Some((c, kind, cx, r));
                }
            }
        }
    }
    None
}

/// A capital's own block by its name (Mournhold's and Solitude's own `TESA`, gardens `TESG`, lakes `TESL`), as the JS
/// serves it: the record `own.rs` `rmb_from_json` reads from the bake. None for any other name.
pub fn capital_block(name: &str) -> Option<RmbBlock> {
    let (c, kind, cx, r) = locate(name)?;
    let cap = cap_of(c);
    let foot = footprint(c);
    let am = |x: f64, z: f64| anchor_metres(cap, cx, r, x, z);
    let rim = |x: f64, z: f64| in_rim(cap, cx as f64 * BLOCK_M + x, (r as f64 + 1.0) * BLOCK_M - z);
    let way = |x: f64, z: f64| {
        let [dx, dz] = am(x, z);
        on_way(c, dx, dz)
    };
    let on = |x: f64, z: f64| {
        let [dx, dz] = am(x, z);
        foot.on(dx, dz)
    };
    // rimmed: the approach's road, else the rim's no ground, else the law's
    let rimmed_tile = |x: f64, z: f64, inner: &dyn Fn(f64, f64) -> i32| {
        if way(x, z) {
            APPROACH_TILE
        } else if rim(x, z) {
            NO_GROUND
        } else {
            inner(x, z)
        }
    };
    Some(match kind {
        Kind::Own => {
            let (models, flats) = if carrier(c) == Some((cx, r)) {
                let at = [(cap.anchor[0] - cx as f64) * BLOCK_M, (r as f64 + 1.0 - cap.anchor[1]) * BLOCK_M];
                (
                    cap.models.iter().map(|&id| misc_model_at(id, at[0], at[1])).collect(),
                    cap.markers.iter().map(|&[dx, dz, h]| start_marker_at(at[0] + dx, at[1] - dz, h)).collect(),
                )
            } else {
                (Vec::new(), Vec::new())
            };
            port_block(
                name,
                |x, z| {
                    rimmed_tile(x, z, &|x, z| {
                        let [dx, dz] = am(x, z);
                        own_tile(c, dx, dz)
                    })
                },
                |_, _| -1,
                |x, z| {
                    let [dx, dz] = am(x, z);
                    rim(x, z) || own_closed(c, dx, dz) || foot.on(dx, dz)
                },
                models,
                flats,
            )
        }
        Kind::Garden => {
            let tile = |x: f64, z: f64| {
                let [dx, dz] = am(x, z);
                garden_law(c, dx, dz).map_or(2, |g| g.0)
            };
            let shut = |x: f64, z: f64| {
                let [dx, dz] = am(x, z);
                garden_law(c, dx, dz).is_some_and(|g| g.1)
            };
            port_block(
                name,
                |x, z| rimmed_tile(x, z, &tile),
                |x, z| {
                    if rim(x, z) || way(x, z) {
                        return -1;
                    }
                    let under = CELL_OFFS.iter().any(|&a| CELL_OFFS.iter().any(|&b| on(x + a, z + b)));
                    if under || tile(x, z) != 2 {
                        -1
                    } else {
                        garden_tree(x, z)
                    }
                },
                |x, z| rim(x, z) || on(x, z) || shut(x, z),
                Vec::new(),
                Vec::new(),
            )
        }
        Kind::Lake => {
            let law = lake_law(c);
            port_block(
                name,
                |x, z| {
                    rimmed_tile(x, z, &|x, z| {
                        if law {
                            let [dx, dz] = am(x, z);
                            lake_tile(dx, dz)
                        } else {
                            0
                        }
                    })
                },
                |_, _| -1,
                |x, z| {
                    let [dx, dz] = am(x, z);
                    rim(x, z) || on(x, z) || (law && lake_closed(dx, dz))
                },
                Vec::new(),
                Vec::new(),
            )
        }
    })
}

/// Every name `capital_block` answers, in the JS's order (own blocks, gardens, lakes; each capital's plan order).
pub fn capital_block_names() -> Vec<String> {
    let mut out = Vec::new();
    for want in [Kind::Own, Kind::Garden, Kind::Lake] {
        for c in [Capital::Solitude, Capital::Mournhold] {
            let cap = cap_of(c);
            for r in 0..8 {
                for (cx, cell) in cap.plan[r].split(' ').enumerate() {
                    let name = match (want, cell) {
                        (Kind::Own, code) if codes_of(c).contains(&code) => format!("TESA{}{code}.RMB", cap.tag),
                        (Kind::Garden, "G") | (Kind::Lake, "L") => {
                            let d = |n: usize| std::char::from_digit(n as u32, 36).unwrap_or('0');
                            let k = if cell == "G" { "G" } else { "L" };
                            format!("TES{k}{}{}{}.RMB", cap.tag, d(r), d(cx))
                        }
                        _ => continue,
                    };
                    if locate(&name).is_some() {
                        out.push(name);
                    }
                }
            }
        }
    }
    out
}
