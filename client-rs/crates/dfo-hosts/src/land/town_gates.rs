//! Port of src/world/townGates.js: a walled town's gates for their roads. Each gate in its pixel's tiles and what
//! stands in its road's way, for the terrain's gate roads (dfo-terrain `gateroads::lay_gate_roads`). A wall made on the
//! town's outline (dfo-scene `townwall`) stands its gates on its pieces; a ring the town keeps stands them in its
//! blocks.
//!
//! The host resolves the town as the JS's townGateRoads reads it ([`GateTownIn`]): its blocks (a wall carrier none),
//! its tile origin (dfo-terrain `location::tile_origin`), its wall and its carrier's RMB half.

use dfo_assets::blocks::RmbBlock;
use dfo_motor::jsmath::hypot2;
use dfo_scene::makers::js::{cos, sin, PI};
use dfo_scene::makers::townwall::{town_wall_cells, Piece, TownWall, GATE};
use dfo_terrain::gateroads::{Gate, GateTown, BLOCK_HARD, BLOCK_SOFT};

const TILE_M: f64 = 6.4;
const BLOCK_M: f64 = 102.4;
const D: i32 = 128;
/// SHAPE_AUTOMAP_SIDE: a block's town-map cells a side.
const S_SIDE: usize = 64;
/// GATE_OPENING: the gate model's way through, its middle along the model's +x and its half width (m).
pub const GATE_OPENING_ALONG: f64 = -3.185;
pub const GATE_OPENING_HALF: f64 = 4.865;
/// GATE_CLEAR's model and flat reach (m).
pub const GATE_CLEAR_MODEL: f64 = 2.4;
pub const GATE_CLEAR_FLAT: f64 = 0.8;
/// TOWN_WALL_MODEL_BASE: a wall's own model ids start here.
pub const TOWN_WALL_MODEL_BASE: i32 = 1_000_000;

/// A gate's opening: its middle and its outward normal, in the town's metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub at: [f64; 2],
    pub out: [f64; 2],
}

/// gateOpening: a gate piece's opening.
pub fn gate_opening(at: [f64; 2], out: [f64; 2], stretch: f64) -> Opening {
    let s = GATE_OPENING_ALONG * stretch;
    Opening { at: [at[0] + s * out[1], at[1] - s * out[0]], out }
}

fn piece_opening(p: &Piece) -> Opening {
    gate_opening(p.at, p.out, p.stretch)
}

/// blockGates: a kept ring's gates, each gate model its blocks stand, its opening facing out, in the town's metres.
pub fn block_gates<'a>(w: usize, h: usize, rmb_at: &dyn Fn(usize, usize) -> Option<&'a RmbBlock>) -> Vec<Opening> {
    let mut out = Vec::new();
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = rmb_at(bx, by) else { continue };
            for s in &rmb.sub_records {
                for o in &s.exterior.block3d_object_records {
                    if o.model_id_num != GATE as i32 {
                        continue;
                    }
                    let f = (f64::from(s.y_rotation) * PI) / 1024.0;
                    let (c, sn) = (cos(f), sin(f));
                    let (lx, lz) = (f64::from(o.x_pos) * 0.025, f64::from(o.z_pos) * 0.025);
                    let sx = bx as f64 * BLOCK_M + f64::from(s.x_pos) * 0.025;
                    let sz = by as f64 * BLOCK_M + f64::from(4096 - s.z_pos) * 0.025;
                    let ff = f + (f64::from(o.y_rotation) * PI) / 1024.0;
                    out.push(gate_opening([sx + lx * c - lz * sn, sz + lx * sn + lz * c], [-sin(ff), cos(ff)], 1.0));
                }
            }
        }
    }
    out
}

/// townHouses: each town-map cell a block's automap marks (0xfb aside), row-major from the south-west.
pub fn town_houses<'a>(w: usize, h: usize, rmb_at: &dyn Fn(usize, usize) -> Option<&'a RmbBlock>) -> Vec<u8> {
    let s = S_SIDE;
    let ww = w * s;
    let mut out = vec![0u8; ww * h * s];
    for by in 0..h {
        for bx in 0..w {
            let Some(a) = rmb_at(bx, by).map(|r| &r.fld_header.auto_map_data) else { continue };
            for y in 0..s {
                for x in 0..s {
                    let v = a.get(y * s + x).copied().unwrap_or(0);
                    if v != 0 && v != 0xfb {
                        out[(by * s + s - 1 - y) * ww + bx * s + x] = 1;
                    }
                }
            }
        }
    }
    out
}

/// What townGateRoads reads of a town.
pub struct GateTownIn<'a> {
    /// The town's blocks across and down.
    pub w: usize,
    pub h: usize,
    /// The town's south-west tile in its pixel (getLocationTerrainTileOrigin).
    pub origin: [i32; 2],
    /// A block's RMB half (None for a wall carrier or a block the archive lacks).
    pub rmb_at: &'a dyn Fn(usize, usize) -> Option<&'a RmbBlock>,
    /// A capital: its own approaches, none here.
    pub capital: bool,
    /// The town's outline: walled, and a Bay wall on its outline.
    pub walled: bool,
    pub bay: bool,
    /// The wall made on the outline (townWallOf; None while it waits for its roads).
    pub wall: Option<&'a TownWall>,
    /// The wall carrier's RMB half, when block (0, 0) is one.
    pub carrier: Option<&'a RmbBlock>,
}

/// townGateRoads: the town's gates in its pixel's tiles and the tiles their roads may not cross (BLOCK_HARD for a
/// house or the wall, BLOCK_SOFT for a block's model or flat). None for a town with no gate, a capital, and a wall
/// still waiting for its roads.
pub fn town_gate_roads(t: &GateTownIn<'_>) -> Option<GateTown> {
    if t.capital {
        return None;
    }
    let (w, h) = (t.w, t.h);
    let wall = if t.walled { Some(t.wall?) } else { None };
    let at: Vec<Opening> = match wall {
        Some(wl) => wl.pieces.iter().filter(|p| p.model == GATE).map(piece_opening).collect(),
        None => block_gates(w, h, t.rmb_at),
    };
    if at.is_empty() {
        return None;
    }
    let houses = town_houses(w, h, t.rmb_at);
    let records = rmb_at_records(w, h, t.rmb_at);
    let walls = wall.map(|wl| town_wall_cells(wl, w, h));
    let things = match (wall, t.carrier) {
        (Some(wl), Some(c)) => gate_things_outside(c, wl),
        _ => Vec::new(),
    };
    let mut town = gates_and_blocks(&at, t.origin, w, h, &houses, &records, walls.as_deref(), &things);
    let Some(wl) = wall else { return Some(town) };
    // the gates' roads as the yards read them: the wall's pieces one thick (townWall's yardPieces)
    let yard_wall =
        TownWall { pieces: wl.pieces.iter().map(|p| Piece { thick: 1.0, ..p.clone() }).collect(), ..wl.clone() };
    let yard_at: Vec<Opening> = yard_wall.pieces.iter().filter(|p| p.model == GATE).map(piece_opening).collect();
    let yard_cells = town_wall_cells(&yard_wall, w, h);
    let yard = gates_and_blocks(&yard_at, t.origin, w, h, &houses, &records, Some(&yard_cells), &[]);
    if t.bay {
        town.inside = Some(inside_wall(&wl.line, walls.as_deref().unwrap_or(&[]), w * S_SIDE, t.origin));
    }
    town.yard = Some(Box::new(yard));
    Some(town)
}

/// The gates in the pixel's tiles and the tiles their roads may not cross, off openings `at`; `things` the gate things
/// outside the wall ([x, z, model]).
#[allow(clippy::too_many_arguments)]
fn gates_and_blocks(
    at: &[Opening],
    o: [i32; 2],
    w: usize,
    h: usize,
    houses: &[u8],
    records: &[[f64; 2]],
    walls: Option<&[u8]>,
    things: &[(f64, f64, bool)],
) -> GateTown {
    let (ox, oy) = (f64::from(o[0]), f64::from(o[1]));
    let gates = at
        .iter()
        .map(|g| Gate {
            x: ox + g.at[0] / TILE_M,
            y: oy + g.at[1] / TILE_M,
            ox: g.out[0],
            oy: g.out[1],
            half: Some(GATE_OPENING_HALF / TILE_M),
        })
        .collect();
    let mut blocked = vec![0u8; (D * D) as usize];
    let s = S_SIDE;
    let c = TILE_M / (BLOCK_M / s as f64);
    let mut mark = |tx: i32, ty: i32, v: u8| {
        if tx >= 0 && ty >= 0 && tx < D && ty < D {
            let i = (tx + ty * D) as usize;
            if blocked[i] != BLOCK_HARD {
                blocked[i] = v;
            }
        }
    };
    for r in records {
        mark(o[0] + (r[0] / TILE_M).floor() as i32, o[1] + (r[1] / TILE_M).floor() as i32, BLOCK_SOFT);
    }
    for &(x, z, model) in things {
        let reach = if model { GATE_CLEAR_MODEL } else { GATE_CLEAR_FLAT };
        for tx in ((x - reach) / TILE_M).floor() as i32..=((x + reach) / TILE_M).floor() as i32 {
            for ty in ((z - reach) / TILE_M).floor() as i32..=((z + reach) / TILE_M).floor() as i32 {
                let (tx0, ty0) = (f64::from(tx) * TILE_M, f64::from(ty) * TILE_M);
                let dx = tx0.max(x.min(tx0 + TILE_M)) - x;
                let dz = ty0.max(z.min(ty0 + TILE_M)) - z;
                if hypot2(dx, dz) < reach {
                    mark(o[0] + tx, o[1] + ty, if model { BLOCK_HARD } else { BLOCK_SOFT });
                }
            }
        }
    }
    for cy in 0..h * s {
        for cx in 0..w * s {
            let i = cy * w * s + cx;
            if houses[i] != 0 || walls.is_some_and(|wl| wl.get(i).is_some_and(|&v| v != 0)) {
                mark(o[0] + (cx as f64 / c).floor() as i32, o[1] + (cy as f64 / c).floor() as i32, BLOCK_HARD);
            }
        }
    }
    GateTown { gates, blocked, inside: None, yard: None }
}

/// insideWall: each pixel tile (x + y * 128) whose middle stands inside the wall's line and off its cells (`cells`,
/// `cw` a row): 1 inside, 0 under the wall or outside it. A row's crossings of the line, filled between pairs.
pub fn inside_wall(line: &[[f64; 2]], cells: &[u8], cw: usize, o: [i32; 2]) -> Vec<u8> {
    let mut out = vec![0u8; (D * D) as usize];
    let ch = cells.len().checked_div(cw).unwrap_or(0);
    let c = TILE_M / (BLOCK_M / S_SIDE as f64);
    let (ox, oy) = (f64::from(o[0]), f64::from(o[1]));
    for ty in 0..D {
        let z = (f64::from(ty) - oy + 0.5) * TILE_M;
        let mut xs = Vec::new();
        let n = line.len();
        for i in 0..n {
            let k = (i + n - 1) % n;
            let ([x1, z1], [x2, z2]) = (line[k], line[i]);
            if (z1 > z) != (z2 > z) {
                xs.push(x1 + ((z - z1) * (x2 - x1)) / (z2 - z1));
            }
        }
        xs.sort_by(f64::total_cmp);
        let mut q = 0;
        while q + 1 < xs.len() {
            let mut tx = 0.max((xs[q] / TILE_M - 0.5 + ox).ceil() as i32);
            while tx < D && (f64::from(tx) - ox + 0.5) * TILE_M <= xs[q + 1] {
                let cx = ((f64::from(tx) - ox + 0.5) * c).floor() as i64;
                let cy = ((f64::from(ty) - oy + 0.5) * c).floor() as i64;
                let under = cx >= 0
                    && cy >= 0
                    && (cx as usize) < cw
                    && (cy as usize) < ch
                    && cells[cy as usize * cw + cx as usize] != 0;
                if !under {
                    out[(tx + ty * D) as usize] = 1;
                }
                tx += 1;
            }
            q += 2;
        }
    }
    out
}

/// The wall carrier's gate things standing outside its wall (Immersive Travel's carriage, team and driver): [x, z,
/// model] in the town's metres, never the wall's own model nor a start marker.
fn gate_things_outside(rmb: &RmbBlock, wall: &TownWall) -> Vec<(f64, f64, bool)> {
    let line = &wall.line;
    let inside = |x: f64, z: f64| {
        let n = line.len();
        let mut c = false;
        for i in 0..n {
            let k = (i + n - 1) % n;
            let ([xi, zi], [xk, zk]) = (line[i], line[k]);
            if (zi > z) != (zk > z) && x < ((xk - xi) * (z - zi)) / (zk - zi) + xi {
                c = !c;
            }
        }
        c
    };
    let at = |x: i32, z: i32| (f64::from(x) * 0.025, f64::from(z + 4096) * 0.025);
    let models = rmb.misc3d_object_records.iter().filter(|r| r.model_id_num < TOWN_WALL_MODEL_BASE).map(|r| {
        let (x, z) = at(r.x_pos, r.z_pos);
        (x, z, true)
    });
    let flats =
        rmb.misc_flat_object_records.iter().filter(|r| !(r.texture_archive == 199 && r.texture_record == 10)).map(
            |r| {
                let (x, z) = at(r.x_pos, r.z_pos);
                (x, z, false)
            },
        );
    models.chain(flats).filter(|&(x, z, _)| !inside(x, z)).collect()
}

/// Each block's misc models' and flats' places in the town's metres.
fn rmb_at_records<'a>(w: usize, h: usize, rmb_at: &dyn Fn(usize, usize) -> Option<&'a RmbBlock>) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = rmb_at(bx, by) else { continue };
            let place = |x: i32, z: i32| {
                [bx as f64 * BLOCK_M + f64::from(x) * 0.025, by as f64 * BLOCK_M + f64::from(z + 4096) * 0.025]
            };
            out.extend(rmb.misc3d_object_records.iter().map(|r| place(r.x_pos, r.z_pos)));
            out.extend(rmb.misc_flat_object_records.iter().map(|r| place(r.x_pos, r.z_pos)));
        }
    }
    out
}
