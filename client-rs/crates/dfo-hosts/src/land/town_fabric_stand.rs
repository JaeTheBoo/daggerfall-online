//! Port of src/world/urban/townFabricStand.js: which towns wear the urban fabric, where their main streets run, the
//! key of the ground a plan was made on, and the plans and model ids kept while a town is near (the
//! TOWN_FABRIC_KEEP most recently built). The model is dfo-scene's `makers::town_fabric` from the plan.
//!
//! The plan itself is dfo-scene's `makers::town_plan` (townFabric.js `fabricGrid`/`planSteps`): [`plan_fabric`] reads
//! a town's blocks ([`fabric_block_of`]), its ground, its painted roads and its wall's cells, and plans it from its
//! ends ([`fabric_ends`]; a capital's from [`capital_fabric_town`], a walled town's gates from [`wall_gates`]). The
//! host keeps the session's walls (townWalls.js townWallOf / townWallWaits), the town's style and a capital's block
//! lift, and registers the model.

use dfo_assets::blocks::RmbBlock;
use dfo_scene::makers::town_fabric::{
    fabric_faces, face, FabricPlan, FABRIC_LAND_Y, FABRIC_PAVE_Y, FABRIC_ROAD_Y, NAV_CELL,
};
use dfo_scene::makers::town_plan::{
    fabric_grid, is_port_cell, plan_town, FabricBlock, FabricRecord, PlanOpts, TownPlan,
};
use dfo_scene::makers::townwall::{town_wall_cells_grown, TownWall, GATE};
use dfo_scene::rmb::misc_model_matrix;
use std::rc::Rc;

/// The fabric's model ids: past every other custom model's.
pub const TOWN_FABRIC_MODEL_BASE: u32 = 5_000_000;
/// How many towns' plans and models are kept.
pub const TOWN_FABRIC_KEEP: usize = 24;
/// How far in from a city's gate its main street starts (m).
pub const GATE_IN_M: f64 = 12.0;
/// A block's side in the BLOCK_M of src/world/tamrielCapitals.js (m).
pub const CAPITAL_BLOCK_M: f64 = 102.4;
/// src/world/urban/townFabric.js FABRIC_CELLS: a block's cells a side.
pub const FABRIC_CELLS: f64 = 64.0;
/// src/world/urban/townFabric.js FOOT_FACED.road: a misc model's foot plate (its rectangle in its own metres).
pub const FOOT_FACED_ROAD: [(u32, [f64; 4]); 2] =
    [(41712, [-1.06, 0.34, 0.09, 1.24]), (43603, [-0.57, 0.43, 0.59, 2.45])];

/// What kind of place a location is, as the fabric reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum FabricTown {
    /// A capital (`k` its CAPITALS index - 0 the Imperial City), its anchor block and plan rows, and the sides its gates
    /// face ('N', 'S', 'E', 'W').
    Capital { k: u32, anchor: [f64; 2], plan_rows: usize, gates: Vec<char> },
    /// A town of the countryside (`dungeon`: a lair).
    Country { dungeon: bool, walled_gates: Option<Vec<WallGate>>, location_type: u32 },
    /// One of Arena's places.
    Arena { walled_gates: Option<Vec<WallGate>>, location_type: u32 },
    /// A Bay town, or anything else.
    Other,
}

/// A wall's gate: its middle (`at`, the location's metres) and its outward step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallGate {
    pub at: [f64; 2],
    pub out: [f64; 2],
}

/// MapsFile LOCATION_TYPES: a city and a hamlet.
pub const TOWN_CITY: u32 = 0;
pub const TOWN_HAMLET: u32 = 1;

/// `fabricTown(dfLocation)`: every town past the Bay but the Imperial City and the lairs. `exterior` is whether it has
/// exterior data.
pub fn fabric_town(t: &FabricTown, exterior: bool) -> bool {
    if !exterior {
        return false;
    }
    match t {
        FabricTown::Capital { k, .. } => *k != 0,
        FabricTown::Country { dungeon, .. } => !dungeon,
        FabricTown::Arena { .. } => true,
        FabricTown::Other => false,
    }
}

/// Where a town's main streets run: its ends and its middle, in cells of its grid (x east, z north).
#[derive(Clone, Debug, PartialEq)]
pub struct FabricEnds {
    pub mains: bool,
    pub ends: Vec<[f64; 2]>,
    pub centre: [f64; 2],
}

/// `fabricEnds(dfLocation, W, H)`: a capital from the middle of each side its gates face to its anchor; a walled
/// town from each gate (GATE_IN_M in); a city from each side's middle; a hamlet along its longer axis; else none.
pub fn fabric_ends(t: &FabricTown, w: f64, h: f64) -> FabricEnds {
    let mid = [w / 2.0, h / 2.0];
    let side = |s: char| match s {
        'N' => Some([w / 2.0, h]),
        'S' => Some([w / 2.0, 0.0]),
        'E' => Some([w, h / 2.0]),
        'W' => Some([0.0, h / 2.0]),
        _ => None,
    };
    let (gates, kind) = match t {
        FabricTown::Capital { anchor, plan_rows, gates, .. } => {
            let rows = 8.min(*plan_rows) as f64;
            let centre = [(anchor[0] * CAPITAL_BLOCK_M) / 1.6, ((rows - anchor[1]) * CAPITAL_BLOCK_M) / 1.6];
            return FabricEnds { mains: true, ends: gates.iter().filter_map(|&s| side(s)).collect(), centre };
        }
        FabricTown::Country { walled_gates, location_type, .. } | FabricTown::Arena { walled_gates, location_type } => {
            (walled_gates.as_ref(), Some(*location_type))
        }
        FabricTown::Other => (None, None),
    };
    if let Some(g) = gates.filter(|g| !g.is_empty()) {
        let ends = g
            .iter()
            .map(|g| [(g.at[0] - g.out[0] * GATE_IN_M) / 1.6, (g.at[1] - g.out[1] * GATE_IN_M) / 1.6])
            .collect();
        return FabricEnds { mains: true, ends, centre: mid };
    }
    let s = |c| side(c).expect("a side");
    match kind {
        Some(TOWN_CITY) => FabricEnds { mains: true, ends: vec![s('N'), s('S'), s('E'), s('W')], centre: mid },
        Some(TOWN_HAMLET) if w.max(h) > FABRIC_CELLS => {
            let ends = if w >= h { vec![s('W'), s('E')] } else { vec![s('S'), s('N')] };
            FabricEnds { mains: true, ends, centre: mid }
        }
        _ => FabricEnds { mains: false, ends: Vec::new(), centre: mid },
    }
}

/// src/world/tamrielCapitals.js CAPITALS, as the fabric reads them: each capital's anchor block, its plan's rows (none
/// for the Imperial City, which wears no fabric) and the sides its gates face, in CAPITALS order.
pub const CAPITAL_FABRIC: [([f64; 2], usize, &[char]); 7] = [
    ([100.0, 100.0], 0, &['W']),
    ([2.0, 3.0], 8, &['S']),
    ([4.0, 4.0], 8, &['N', 'E', 'S', 'W']),
    ([4.0, 2.0], 16, &['N', 'E', 'W']),
    ([4.0, 4.0], 8, &['N', 'E', 'S', 'W']),
    ([4.0, 3.0], 16, &['N', 'E', 'W']),
    ([4.0, 3.0], 8, &['N', 'S']),
];

/// A capital as the fabric reads it (its `dfLocation.capital.k`); none past CAPITALS.
pub fn capital_fabric_town(k: u32) -> Option<FabricTown> {
    let (anchor, plan_rows, gates) = CAPITAL_FABRIC.get(k as usize)?;
    Some(FabricTown::Capital { k, anchor: *anchor, plan_rows: *plan_rows, gates: gates.to_vec() })
}

/// src/world/townWalls.js GATE_OPENING.along: a gate's opening's middle along its piece, from the piece's centre.
pub const GATE_OPENING_ALONG: f64 = -3.185;

/// `townWallGatesOf`: a city's wall's gates - each gate's opening's middle (gateOpening) and its outward normal.
pub fn wall_gates(wall: &TownWall) -> Vec<WallGate> {
    wall.pieces
        .iter()
        .filter(|p| p.model == GATE)
        .map(|p| {
            let s = GATE_OPENING_ALONG * p.stretch;
            WallGate { at: [p.at[0] + s * p.out[1], p.at[1] - s * p.out[0]], out: p.out }
        })
        .collect()
}

/// `fabricBlockOf(b)`: a laid block as the fabric reads it - its town map, its ground's records and its misc models'
/// and flats' places (with a foot plate where FOOT_FACED names one); none for a port cell or a block with no RMB.
pub fn fabric_block_of(name: &str, rmb: Option<&RmbBlock>) -> Option<FabricBlock> {
    let rmb = rmb.filter(|_| !is_port_cell(name))?;
    let fh = &rmb.fld_header;
    let gt = &fh.ground_data.ground_tiles;
    let ground = (0..256).map(|i| gt.get(i / 16).and_then(|c| c.get(i % 16)).map_or(1, |t| t.texture_record)).collect();
    let at = |x: i32, z: i32| (x as f64 * 0.025, (z as f64 + 4096.0) * 0.025);
    let mut records: Vec<FabricRecord> = rmb
        .misc3d_object_records
        .iter()
        .map(|r| {
            let (x, z) = at(r.x_pos, r.z_pos);
            let m = misc_model_matrix(r).map(f64::from);
            let id = r.model_id_num as u32;
            FabricRecord { x, z, id: Some(id), plate: foot_plate(id, &m) }
        })
        .collect();
    records.extend(rmb.misc_flat_object_records.iter().map(|r| {
        let (x, z) = at(r.x_pos, r.z_pos);
        FabricRecord { x, z, id: None, plate: None }
    }));
    Some(FabricBlock { automap: fh.auto_map_data.clone(), ground, records })
}

/// `townFabricFor`'s plan: the town (`w` x `h` blocks, `block_at` each block's [`fabric_block_of`]) planned on its
/// ground (`ground`, the terrain job's 128 x 128 town tiles, none its whole grid) and its painted roads (`paths`), clear
/// of its wall (`wall`, townWallOf's), from its ends, its dice its map id.
#[allow(clippy::too_many_arguments)] // townFabricFor's own asks, one each
pub fn plan_fabric<'b>(
    t: &FabricTown,
    w: i64,
    h: i64,
    block_at: impl Fn(i64, i64) -> Option<&'b FabricBlock>,
    ground: Option<&[u8]>,
    paths: Option<&[u8]>,
    tile_pos: [i64; 2],
    wall: Option<&TownWall>,
    map_id: u32,
) -> TownPlan {
    let under =
        wall.map(|wl| town_wall_cells_grown(wl, w as usize, h as usize, NAV_CELL * std::f64::consts::FRAC_1_SQRT_2));
    let ww = w * FABRIC_CELLS as i64;
    let on_ground = |x: i64, z: i64| {
        ground.is_none_or(|g| on_town_tile(g, tile_pos, x, z))
            && !under.as_ref().is_some_and(|u| u[(z * ww + x) as usize] != 0)
    };
    let on_road = |x: i64, z: i64| paths.is_some_and(|p| on_town_tile(p, tile_pos, x, z));
    let grid = fabric_grid(
        w,
        h,
        block_at,
        (ground.is_some() || under.is_some()).then_some(&on_ground as &dyn Fn(i64, i64) -> bool),
        paths.is_some().then_some(&on_road as &dyn Fn(i64, i64) -> bool),
    );
    let ends = fabric_ends(t, grid.ww as f64, grid.hh as f64);
    plan_town(
        &grid,
        &PlanOpts { ends: ends.ends, centre: Some(ends.centre), seed: map_id, mains: ends.mains, out_walls: true },
    )
}

/// `footPlate(r)`: a misc model's foot plate where its block stands it - the box round its rectangle's corners in
/// the block's metres `[x0, z0, x1, z1]`; none for a model with none. `m` is its misc model matrix (column-major).
pub fn foot_plate(model_id: u32, m: &[f64; 16]) -> Option<[f64; 4]> {
    let rect = FOOT_FACED_ROAD.iter().find(|(id, _)| *id == model_id)?.1;
    let mut out = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for [x, z] in [[rect[0], rect[1]], [rect[2], rect[1]], [rect[2], rect[3]], [rect[0], rect[3]]] {
        let wx = m[0] * x + m[8] * z + m[12];
        let wz = m[2] * x + m[10] * z + m[14];
        out = [out[0].min(wx), out[1].min(wz), out[2].max(wx), out[3].max(wz)];
    }
    Some(out)
}

/// src/world/townShape.js `onTownTile(tiles, tilePos, gx, gy)`: whether a grid cell's terrain tile (128 x 128) is set.
pub fn on_town_tile(tiles: &[u8], tile_pos: [i64; 2], gx: i64, gy: i64) -> bool {
    const D: i64 = 128;
    let ty = tile_pos[1] + (gy >> 2);
    let tx = tile_pos[0] + (gx >> 2);
    tx >= 0 && ty >= 0 && tx < D && ty < D && tiles.get((tx + ty * D) as usize).is_some_and(|t| *t != 0)
}

/// `fabricGroundKey(ground, paths, tilePos, tw, th)`: the town's ground and its painted roads under its grid as a key
/// (FNV-1a over its tiles, in base 36); '' where it has neither.
pub fn fabric_ground_key(ground: Option<&[u8]>, paths: Option<&[u8]>, tile_pos: [i64; 2], tw: i64, th: i64) -> String {
    if ground.is_none() && paths.is_none() {
        return String::new();
    }
    let mut h: u32 = 0x811c9dc5;
    for y in 0..th {
        for x in 0..tw {
            let g = if ground.is_some_and(|g| on_town_tile(g, tile_pos, x * 4, y * 4)) { 1 } else { 2 };
            h = (h ^ g).wrapping_mul(0x01000193);
            let p = if paths.is_some_and(|p| on_town_tile(p, tile_pos, x * 4, y * 4)) { 3 } else { 4 };
            h = (h ^ p).wrapping_mul(0x01000193);
        }
    }
    base36(h)
}

fn base36(mut n: u32) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(char::from_digit(n % 36, 36).expect("a digit"));
        n /= 36;
    }
    out.iter().rev().collect()
}

/// A town's fabric as kept: its plan and its walk shut, its model id, its style, the ground it was planned on and the
/// face each cell is laid with.
#[derive(Debug)]
pub struct Fabric {
    pub plan: FabricPlan,
    pub shut: Vec<u8>,
    pub model_id: u32,
    pub style: String,
    pub ground_key: String,
    pub faces: Vec<u8>,
}

/// What a `fabric_for` asked: the fabric, the model ids to take off the model door (towns let go), and whether the
/// model id is new (the host registers its model).
pub struct FabricAsk {
    pub fabric: Rc<Fabric>,
    pub fresh: bool,
    pub unregister: Vec<u32>,
}

/// The fabrics kept by map id, the most recently built last.
#[derive(Default)]
pub struct TownFabrics {
    kept: Vec<(u32, Rc<Fabric>)>,
    next: u32,
}

impl TownFabrics {
    /// `townFabricFor`'s keep: the town's fabric planned on `ground_key` - the one kept when it was planned on the same
    /// ground, else planned again (`plan` answers its plan, its walk shut and its style; `cobbles` a city's side
    /// streets). The host answers none itself for a town the fabric does not dress or whose wall waits for its roads.
    pub fn fabric_for(
        &mut self,
        map_id: u32,
        ground_key: &str,
        cobbles: bool,
        plan: impl FnOnce() -> (FabricPlan, Vec<u8>, String),
    ) -> FabricAsk {
        let mut unregister = Vec::new();
        if let Some(k) = self.kept.iter().position(|(id, _)| *id == map_id) {
            let (_, had) = self.kept.remove(k);
            if had.ground_key == ground_key {
                self.kept.push((map_id, had.clone()));
                return FabricAsk { fabric: had, fresh: false, unregister };
            }
            unregister.push(had.model_id);
        }
        let (plan, shut, style) = plan();
        let model_id = TOWN_FABRIC_MODEL_BASE + self.next;
        self.next += 1;
        let faces = fabric_faces(&plan, &style, cobbles).0;
        let made = Rc::new(Fabric { plan, shut, model_id, style, ground_key: ground_key.into(), faces });
        self.kept.push((map_id, made.clone()));
        while self.kept.len() > TOWN_FABRIC_KEEP {
            unregister.push(self.kept.remove(0).1.model_id);
        }
        FabricAsk { fabric: made, fresh: true, unregister }
    }

    /// `townFabricOf(dfLocation)`: a town's fabric as kept.
    pub fn of(&self, map_id: u32) -> Option<&Rc<Fabric>> {
        self.kept.iter().find(|(id, _)| *id == map_id).map(|(_, f)| f)
    }

    /// `_resetTownFabrics`: every model id to take off the model door.
    pub fn reset(&mut self) -> Vec<u32> {
        self.kept.drain(..).map(|(_, f)| f.model_id).collect()
    }
}

/// `fabricLift(fabric, lx, lz)`: how far a flat stood on the land rises to stand on the street laid at `(lx, lz)` (the
/// location's metres): the face's height over the land; 0 where none is laid or no fabric stands.
pub fn fabric_lift(fabric: Option<&Fabric>, lx: f64, lz: f64) -> f64 {
    let Some(f) = fabric else { return 0.0 };
    let (w, h) = (f.plan.w, f.plan.h);
    let x = (lx / NAV_CELL).floor() as i64;
    let z = (lz / NAV_CELL).floor() as i64;
    if x < 0 || z < 0 || x >= w || z >= h {
        return 0.0;
    }
    match f.faces.get((z * w + x) as usize).copied() {
        Some(face::ROAD) => FABRIC_ROAD_Y - FABRIC_LAND_Y,
        Some(face::FLAGS) => FABRIC_PAVE_Y - FABRIC_LAND_Y,
        _ => 0.0,
    }
}

/// `shutTownFabric(nav, dfLocation)`: a town's walk grid shut where its fabric shuts it.
pub fn shut_town_fabric(grid: &mut [u8], fabric: Option<&Fabric>) {
    let Some(f) = fabric.filter(|f| f.shut.len() == grid.len()) else { return };
    for (g, s) in grid.iter_mut().zip(&f.shut) {
        if *s != 0 {
            *g = 0;
        }
    }
}

/// `fabricWalkShut(shut, dfLocation).key`: the town's shut's key and whether its fabric stands.
pub fn fabric_walk_shut_key(shut_key: Option<&str>, has_fabric: bool) -> String {
    format!("{}|{}", shut_key.unwrap_or("shut"), if has_fabric { "fabric" } else { "" })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(w: i64, h: i64) -> FabricPlan {
        FabricPlan { w, h, kind: vec![0; (w * h) as usize], under: vec![0; (w * h) as usize], ..Default::default() }
    }

    #[test]
    fn which_towns_and_their_ends() {
        let cap = FabricTown::Capital { k: 0, anchor: [1.0, 2.0], plan_rows: 10, gates: vec!['N'] };
        assert!(!fabric_town(&cap, true));
        let e = fabric_ends(&cap, 128.0, 128.0);
        assert_eq!(e.ends, vec![[64.0, 128.0]]);
        assert_eq!(e.centre, [64.0, (8.0 - 2.0) * CAPITAL_BLOCK_M / 1.6]);
        let city = FabricTown::Arena { walled_gates: None, location_type: TOWN_CITY };
        assert!(fabric_town(&city, true) && !fabric_town(&city, false));
        assert_eq!(fabric_ends(&city, 128.0, 64.0).ends.len(), 4);
        let ham = FabricTown::Country { dungeon: false, walled_gates: None, location_type: TOWN_HAMLET };
        assert_eq!(fabric_ends(&ham, 128.0, 64.0).ends, vec![[0.0, 32.0], [128.0, 32.0]]);
        assert!(!fabric_ends(&ham, 64.0, 64.0).mains);
        let gate = WallGate { at: [16.0, 0.0], out: [0.0, -1.0] };
        let walled = FabricTown::Country { dungeon: false, walled_gates: Some(vec![gate]), location_type: 2 };
        assert_eq!(fabric_ends(&walled, 64.0, 64.0).ends, vec![[10.0, 7.5]]);
    }

    #[test]
    fn kept_by_ground_and_let_go_past_the_keep() {
        let mut f = TownFabrics::default();
        let a = f.fabric_for(1, "k", false, || (plan(2, 2), vec![1, 0, 0, 0], "redguard".into()));
        assert!(a.fresh && a.fabric.model_id == TOWN_FABRIC_MODEL_BASE);
        let b = f.fabric_for(1, "k", false, || unreachable!());
        assert!(!b.fresh);
        let c = f.fabric_for(1, "k2", false, || (plan(2, 2), vec![], "redguard".into()));
        assert_eq!(c.unregister, vec![TOWN_FABRIC_MODEL_BASE]);
        for id in 2..=TOWN_FABRIC_KEEP as u32 + 1 {
            f.fabric_for(id, "", false, || (plan(1, 1), vec![], "redguard".into()));
        }
        assert!(f.of(1).is_none());
        let mut grid = vec![1u8; 4];
        let a = a.fabric;
        shut_town_fabric(&mut grid, Some(&a));
        assert_eq!(grid, vec![0, 1, 1, 1]);
        assert_eq!(fabric_lift(Some(&a), -1.0, 0.0), 0.0);
        assert_eq!(fabric_walk_shut_key(None, true), "shut|fabric");
    }

    #[test]
    fn the_ground_key_is_fnv_in_base_36() {
        assert_eq!(fabric_ground_key(None, None, [0, 0], 1, 1), "");
        let tiles = vec![1u8; 128 * 128];
        // FNV-1a of 1 then 4 from 0x811c9dc5
        let mut h: u32 = 0x811c9dc5;
        h = (h ^ 1).wrapping_mul(0x01000193);
        h = (h ^ 4).wrapping_mul(0x01000193);
        assert_eq!(fabric_ground_key(Some(&tiles), None, [0, 0], 1, 1), base36(h));
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
        let m = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 0.0, 20.0, 1.0];
        assert_eq!(foot_plate(41712, &m), Some([-1.06 + 10.0, 0.34 + 20.0, 0.09 + 10.0, 1.24 + 20.0]));
        assert_eq!(foot_plate(1, &m), None);
    }
}
