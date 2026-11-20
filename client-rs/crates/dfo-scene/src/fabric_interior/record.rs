//! src/world/interior/fabricInterior.js's record: a fabric building's interior in RMB's own shape (its 3D objects, flats, section-3
//! spawn points, people and doors), from its plan and its cast (its donor's interior record). Every model is the
//! kit's or a prop of FURNITURE; every position the kit's grid's. The furniture is stood room by room only where the
//! room stays walkable (`Walk`), and the donor's people and markers are stood again on the free floor.

use std::collections::{HashMap, HashSet};

use dfo_assets::blocks::{
    RmbBlock3dObjectRecord, RmbBlockData, RmbBlockDoorRecord, RmbBlockFlatObjectRecord, RmbBlockHeader,
    RmbBlockSection3Record,
};

use super::kit::{
    door, furn, kit_model, kit_shift, measure, piece, pieces_of, pool_shelves, Back, KIT_CELL, KIT_INSET,
};
use super::kit::{KIT_LADDER, KIT_STOREY, TALL};
use super::{
    at, cell_x, cell_z, fabric_side_of, fabric_turned, hatch_landing, hatch_of, hole_of, is_open, is_stair, ladder_of,
    modi, open_edges, pick, quarters_but, Cell, Plan, SideKind, Storey, Way, WayKind, FABRIC_SIDES, FABRIC_SIDE_TURN,
    FABRIC_WALL_SCALE, SALT,
};
use crate::dungeon::hash32;
use crate::makers::js::round;
use crate::mesh::js_hypot;

const SIDE: [[i32; 2]; 4] = FABRIC_SIDES;
const SIDE_TURN: [i32; 4] = FABRIC_SIDE_TURN;
/// src/world/interior/interiorLayout.js's object types and markers, src/world/rmbFlats.js's editor archive.
const PROP_MODEL_TYPE: u8 = 3;
const FLOOR_MODEL_TYPE: u8 = 5;
const EDITOR_FLATS_ARCHIVE: u16 = 199;
const MARKER_REST: u16 = 4;
const MARKER_ENTER: u16 = 8;
const MARKER_TREASURE: u16 = 19;
const MARKER_LADDER_BOTTOM: u16 = 21;
const MARKER_LADDER_TOP: u16 = 22;

/// A placed model as the JS writes it: positions may be halves (a quarter tile's edge), and a stretched piece carries
/// RMBLayout.GetModelScaleVector's xScale, yScale and zScale (None where 1).
#[derive(Clone, Debug, PartialEq)]
pub struct FabricObject {
    pub model_id_num: i32,
    pub object_type: u8,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub y_rotation: i32,
    pub scale: [Option<f64>; 3],
}

/// A fabric building's interior record: the JS's fields, with each carried person's and marker's `castPos` (where
/// its donor's record stood it) beside it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FabricRecord {
    pub objects: Vec<FabricObject>,
    pub flats: Vec<RmbBlockFlatObjectRecord>,
    pub flat_cast_pos: Vec<Option<[i32; 3]>>,
    pub spawns: Vec<RmbBlockSection3Record>,
    pub people: Vec<RmbBlockFlatObjectRecord>,
    pub people_cast_pos: Vec<[i32; 3]>,
    pub doors: Vec<RmbBlockDoorRecord>,
}

impl FabricRecord {
    /// The record as dfo_assets' RmbBlockData, for interior::layout_interior.
    /// shortcut: half positions round to whole units and the pieces' scales are dropped (RmbBlock3dObjectRecord has
    /// neither); upgrade when layout_interior reads a scaled, fractional model record (the stair lintels need it).
    pub fn to_block_data(&self) -> RmbBlockData {
        let objects = self
            .objects
            .iter()
            .map(|o| RmbBlock3dObjectRecord {
                object_id1: (o.model_id_num / 100) as i16,
                object_id2: (o.model_id_num % 100) as u8,
                model_id: o.model_id_num.to_string(),
                model_id_num: o.model_id_num,
                object_type: o.object_type,
                unknown1: 0,
                unknown2: 0,
                unknown3: 0,
                x_pos1: 0,
                y_pos1: 0,
                z_pos1: 0,
                x_pos: round(o.x) as i32,
                y_pos: round(o.y) as i32,
                z_pos: round(o.z) as i32,
                null_value2: 0,
                x_rotation: 0,
                y_rotation: o.y_rotation as i16,
                z_rotation: 0,
                unknown4: 0,
                unknown5: 0,
            })
            .collect::<Vec<_>>();
        let n = |v: usize| v.min(255) as u8;
        RmbBlockData {
            header: RmbBlockHeader {
                position: 0,
                num3d_object_records: n(objects.len()),
                num_flat_object_records: n(self.flats.len()),
                num_section3_records: n(self.spawns.len()),
                num_people_records: n(self.people.len()),
                num_door_records: n(self.doors.len()),
                unknown1: 0,
                unknown2: 0,
                unknown3: 0,
                unknown4: 0,
                unknown5: 0,
                unknown6: 0,
            },
            block3d_object_records: objects,
            block_flat_object_records: self.flats.clone(),
            block_section3_records: self.spawns.clone(),
            block_people_records: self.people.clone(),
            block_door_records: self.doors.clone(),
        }
    }
}

type Bx = [f64; 4];

fn half(v: f64) -> f64 {
    round(v * 2.0) / 2.0
}
/// Math.sign.
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

fn model(id: i32, object_type: u8, x: f64, y: f64, z: f64, y_rotation: f64, scale: [Option<f64>; 3]) -> FabricObject {
    FabricObject {
        model_id_num: id,
        object_type,
        x: half(x),
        y: half(y),
        z: half(z),
        y_rotation: modi(round(y_rotation) as i64, 2048) as i32,
        scale,
    }
}

/// kitPiece: a kit piece's set-0 origin at (x, up, z), turned, stretched about its origin (sy up, sx along, sz across).
#[allow(clippy::too_many_arguments)]
fn kit_piece(p: i32, set: i32, t: u8, x: f64, up: f64, z: f64, turn: i32, sy: f64, sx: f64, sz: f64) -> FabricObject {
    let id = kit_model(p, set);
    let [hx, hy, hz] = kit_shift(id).unwrap_or([0.0; 3]);
    let [ox, oz] = fabric_turned(turn as f64, hx * sx, hz * sz);
    let s = |v: f64| if v == 1.0 { None } else { Some(v) };
    model(id, t, x - ox, -(up - hy * sy), z - oz, turn as f64, [s(sx), s(sy), s(sz)])
}
fn kit_piece1(p: i32, set: i32, t: u8, x: f64, up: f64, z: f64, turn: i32) -> FabricObject {
    kit_piece(p, set, t, x, up, z, turn, 1.0, 1.0, 1.0)
}

/// quarterPiece: a quarter of a floor or ceiling tile, its outer edges on the whole tile's, in quarter `q`.
fn quarter_piece(p: i32, set: i32, t: u8, x: f64, up: f64, z: f64, q: [i32; 2]) -> FabricObject {
    let [x0, x1, z0, z1] = if p == piece::FLOOR { measure::FLOOR_BOX } else { measure::CEILING_BOX };
    let px = x + (if q[0] > 0 { x1 } else { x0 }) / 2.0;
    let pz = z + (if q[1] > 0 { z1 } else { z0 }) / 2.0;
    kit_piece(p, set, t, px, up, pz, 0, 1.0, 0.5, 0.5)
}

fn flat(archive: u16, record: u16, x: f64, y: f64, z: f64) -> RmbBlockFlatObjectRecord {
    RmbBlockFlatObjectRecord {
        position: 0,
        x_pos: round(x) as i32,
        y_pos: round(y) as i32,
        z_pos: round(z) as i32,
        texture_bitfield: (archive << 7) | record,
        texture_archive: archive,
        texture_record: record,
        faction_id: 0,
        flags: 0,
    }
}

fn side_index(from: Cell, to: Cell) -> usize {
    SIDE.iter().position(|d| from[0] + d[0] == to[0] && from[1] + d[1] == to[1]).expect("neighbouring cells")
}

/// Where a ladder stands in its cell, its turn, and how far before it its foot's marker stands.
struct LadderAt {
    x: f64,
    z: f64,
    turn: i32,
    foot: f64,
}
fn ladder_at(w: &Way) -> LadderAt {
    let lf = furn(KIT_LADDER);
    let hatch_along = measure::WALL_HALF - lf.x1 - 1.0;
    let d = SIDE[w.s];
    let e = if w.kind == WayKind::Hatch { SIDE[w.t] } else { [0, 0] };
    let off = measure::WALL_HALF - lf.z1 - 1.0;
    LadderAt {
        x: cell_x(w.i) + d[0] as f64 * off + e[0] as f64 * hatch_along,
        z: cell_z(w.j) + d[1] as f64 * off + e[1] as f64 * hatch_along,
        turn: SIDE_TURN[w.s] - SIDE_TURN[2],
        foot: if w.kind == WayKind::Hatch { 40.0 } else { off + 16.0 },
    }
}

/// fabricPieceBox: a piece's footprint [x0, z0, x1, z1] stood at (x, z) turned `turn`.
pub fn fabric_piece_box(id: i32, turn: f64, x: f64, z: f64) -> Bx {
    let f = furn(id);
    let c = [
        fabric_turned(turn, f.x0, f.z0),
        fabric_turned(turn, f.x1, f.z0),
        fabric_turned(turn, f.x1, f.z1),
        fabric_turned(turn, f.x0, f.z1),
    ];
    let min = |k: usize| c.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    let max = |k: usize| c.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    [min(0) + x, min(1) + z, max(0) + x, max(1) + z]
}
fn overlaps(a: &Bx, b: &Bx, m: f64) -> bool {
    a[0] < b[2] + m && b[0] < a[2] + m && a[1] < b[3] + m && b[1] < a[3] + m
}
const POST_OUT: f64 = KIT_INSET + measure::POST_FACE;
const LINTEL_FOOT: f64 = KIT_CELL - 1.0;
const LINTEL_HEAD: f64 = KIT_STOREY + KIT_CELL - 1.0;
const LINTEL_SCALE: f64 = 2.0 / 126.0;

/// A free spot of the floor (the cast's places).
#[derive(Clone, Copy, Debug)]
struct Spot {
    k: i32,
    x: f64,
    z: f64,
    room: usize,
    used: bool,
    near: i32,
}
#[derive(Clone, Copy, Debug)]
struct Keeper {
    k: i32,
    x: f64,
    z: f64,
}
#[derive(Clone, Copy, Debug)]
struct Bed {
    k: i32,
    x: f64,
    z: f64,
    rest: Option<[f64; 2]>,
}

/// fabricInteriorRecord: the interior record from the plan and its cast (a donor's interior record, or none).
pub fn fabric_interior_record(plan: &Plan, cast: Option<&RmbBlockData>) -> FabricRecord {
    let mut r = crate::makers::paint::rng(hash32(&[SALT, plan.key, 2]));
    let rng: &mut dyn FnMut() -> f64 = &mut r;
    let mut rec = FabricRecord::default();
    let objs = &mut rec.objects;
    let w = measure::WALL_HALF;
    let set = plan.set;
    let mut spots: Vec<Spot> = Vec::new();
    let mut keeper: Option<Keeper> = None;
    let mut beds: Vec<Bed> = Vec::new();
    for st in &plan.storeys {
        let y0 = st.k as f64 * KIT_STOREY;
        let hatch_in = hatch_of(st);
        let hatch_up = st.up.filter(|u| u.kind == WayKind::Hatch);
        let below = if hatch_in.is_none() { st.down.map(|d| [d.i, d.j]) } else { None };
        let above = if hatch_up.is_none() { st.up.map(|u| [u.i, u.j]) } else { None };
        let down_stair = st.down.is_some_and(|d| d.kind == WayKind::Stair);
        let up_stair = st.up.is_some_and(|u| u.kind == WayKind::Stair);
        for &here in &plan.cells {
            let (x, z) = (cell_x(here[0]), cell_z(here[1]));
            let hatched = hatch_in.is_some_and(|h| [h.i, h.j] == here);
            if let (true, Some(h)) = (hatched, hatch_in) {
                for q in quarters_but(h.q) {
                    objs.push(quarter_piece(piece::FLOOR, set, FLOOR_MODEL_TYPE, x, y0, z, q));
                }
            } else if Some(here) != below {
                objs.push(kit_piece1(piece::FLOOR, set, FLOOR_MODEL_TYPE, x, y0, z, 0));
            }
            match hatch_up {
                Some(h) if [h.i, h.j] == here => {
                    for q in quarters_but(h.q) {
                        objs.push(quarter_piece(piece::CEILING, set, 13, x, y0 + KIT_CELL, z, q));
                    }
                }
                _ => {
                    if Some(here) != above && !(down_stair && Some(here) == below) {
                        objs.push(kit_piece1(piece::CEILING, set, 13, x, y0 + KIT_CELL, z, 0));
                    }
                }
            }
            let [lx, lz] = if hatched { hatch_landing(st) } else { [0, 0] };
            if Some(here) != below && !(up_stair && Some(here) == above) {
                rec.spawns.push(RmbBlockSection3Record {
                    x_pos: round(x + lx as f64 * 32.0) as i32,
                    y_pos: -(y0 as i32),
                    z_pos: round(z + lz as f64 * 32.0) as i32,
                    unknown1: 0,
                    unknown2: 10,
                    unknown3: 0,
                });
            }
        }
        // the walls
        let wy = y0 + KIT_CELL / 2.0;
        for &[i, j] in &plan.cells {
            for s in 0..4 {
                let Some(kind) = fabric_side_of(plan, st, i, j, s) else { continue };
                let (x, z, d) = (cell_x(i), cell_z(j), SIDE[s]);
                let p = match kind {
                    SideKind::Exit => piece::EXIT,
                    SideKind::Doorway => piece::DOORWAY,
                    SideKind::Window => piece::WINDOW,
                    SideKind::Wall => piece::WALL,
                };
                let out = w + if kind == SideKind::Doorway { measure::DOORWAY_BACK } else { 0.0 };
                objs.push(kit_piece(
                    p,
                    set,
                    13,
                    x + d[0] as f64 * out,
                    wy,
                    z + d[1] as f64 * out,
                    SIDE_TURN[s],
                    FABRIC_WALL_SCALE,
                    1.0,
                    1.0,
                ));
            }
        }
        // the posts
        let room_at = |c: Cell| st.room_of.get(&c).copied();
        let mut corners: Vec<String> = Vec::new();
        let mut seen: HashSet<Cell> = HashSet::new();
        for &[i, j] in &plan.cells {
            for [a, b] in [[0, 0], [1, 0], [0, 1], [1, 1]] {
                if seen.insert([i + a, j + b]) {
                    corners.push(format!("{},{}", i + a, j + b));
                }
            }
        }
        corners.sort();
        for v in &corners {
            let (i, j) =
                v.split_once(',').map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())).unwrap();
            let (vx, vz) = (cell_x(i) - KIT_CELL / 2.0, cell_z(j) - KIT_CELL / 2.0);
            let spokes: [(usize, Cell, Cell); 4] = [
                (0, [i - 1, j - 1], [i, j - 1]),
                (1, [i, j - 1], [i, j]),
                (2, [i - 1, j], [i, j]),
                (3, [i - 1, j - 1], [i - 1, j]),
            ];
            let wall: Vec<bool> =
                spokes.iter().map(|&(_, a, b)| room_at(a) != room_at(b) && !is_open(st, a, b)).collect();
            if !wall.iter().any(|&b| b) {
                continue;
            }
            for &(s, a, b) in &spokes {
                if wall[s] || room_at(a).is_none() || room_at(b).is_none() {
                    continue;
                }
                let d = SIDE[s];
                let turn = SIDE_TURN[s] - SIDE_TURN[0];
                let half_of = if is_stair(st, a) {
                    Some(b)
                } else if is_stair(st, b) {
                    Some(a)
                } else {
                    None
                };
                let (px, pz) = (vx + d[0] as f64 * POST_OUT, vz + d[1] as f64 * POST_OUT);
                match half_of {
                    None => objs.push(kit_piece(piece::POST, set, 13, px, wy, pz, turn, FABRIC_WALL_SCALE, 1.0, 1.0)),
                    Some(h) => {
                        let ux = if d[0] != 0 { 0.0 } else { sign(cell_x(h[0]) - vx) };
                        let uz = if d[0] != 0 { sign(cell_z(h[1]) - vz) } else { 0.0 };
                        let q = KIT_INSET / 2.0;
                        objs.push(kit_piece(
                            piece::POST,
                            set,
                            13,
                            px + ux * q,
                            wy,
                            pz + uz * q,
                            turn,
                            FABRIC_WALL_SCALE,
                            0.5,
                            1.0,
                        ));
                    }
                }
            }
        }
        // the doors
        for (_, wd) in &st.doorways {
            let from_a = st.room_of.get(&wd.a) == Some(&wd.from);
            let (c, nb) = if from_a { (wd.a, wd.b) } else { (wd.b, wd.a) };
            let s = side_index(c, nb);
            let [ox, oz] = fabric_turned(SIDE_TURN[s] as f64, door::OUT, door::ALONG);
            rec.doors.push(RmbBlockDoorRecord {
                position: 0,
                x_pos: round(cell_x(c[0]) + ox) as i32,
                y_pos: door::Y - y0 as i32,
                z_pos: round(cell_z(c[1]) + oz) as i32,
                y_rotation: modi((door::Y_ROTATION + SIDE_TURN[s]) as i64, 2048) as i16,
                open_rotation: door::OPEN_ROTATION,
                door_model_index: door::INDEX,
                unknown: door::UNKNOWN,
                null_value1: 0,
            });
        }
        // the way up
        if let Some(u) = st.up.filter(|u| u.kind == WayKind::Stair) {
            let (x, z, e) = (cell_x(u.i), cell_z(u.j), u.e);
            let (f, h, ee) = (SIDE[e], SIDE[(e + 2) % 4], KIT_CELL / 2.0);
            objs.push(kit_piece1(piece::STAIR, set, 13, x, y0 + KIT_CELL, z, SIDE_TURN[e] - SIDE_TURN[2]));
            objs.push(kit_piece(
                piece::WALL,
                set,
                13,
                x + f[0] as f64 * ee,
                y0 + LINTEL_FOOT,
                z + f[1] as f64 * ee,
                SIDE_TURN[(e + 2) % 4],
                LINTEL_SCALE,
                1.0,
                1.0,
            ));
            objs.push(kit_piece(
                piece::WALL,
                set,
                13,
                x + h[0] as f64 * ee,
                y0 + LINTEL_HEAD,
                z + h[1] as f64 * ee,
                SIDE_TURN[e],
                LINTEL_SCALE,
                1.0,
                1.0,
            ));
        }
        if let Some(lad) = ladder_of(st) {
            let a = ladder_at(&lad);
            let d = SIDE[lad.s];
            objs.push(model(KIT_LADDER, PROP_MODEL_TYPE, a.x, y0 + 2.0, a.z, a.turn as f64, [None; 3]));
            let fl = flat(
                EDITOR_FLATS_ARCHIVE,
                MARKER_LADDER_BOTTOM,
                a.x - d[0] as f64 * a.foot,
                -y0,
                a.z - d[1] as f64 * a.foot,
            );
            rec.flats.push(fl);
            rec.flat_cast_pos.push(None);
        }
        if let (Some(hole), Some(dn)) = (hole_of(st), st.down) {
            let t = dn.top;
            let s = side_index(t, hole);
            let fl = flat(
                EDITOR_FLATS_ARCHIVE,
                MARKER_LADDER_TOP,
                cell_x(t[0]) + SIDE[s][0] as f64 * 30.0,
                -y0,
                cell_z(t[1]) + SIDE[s][1] as f64 * 30.0,
            );
            rec.flats.push(fl);
            rec.flat_cast_pos.push(None);
        }
        if let Some(h) = hatch_in {
            let [lx, lz] = hatch_landing(st);
            let fl = flat(
                EDITOR_FLATS_ARCHIVE,
                MARKER_LADDER_TOP,
                cell_x(h.i) + lx as f64 * 30.0,
                -y0,
                cell_z(h.j) + lz as f64 * 30.0,
            );
            rec.flats.push(fl);
            rec.flat_cast_pos.push(None);
        }
        let need_bed = plan.kind == "house" && st.k as usize == plan.storeys.len() - 1 && beds.is_empty();
        let (fk, fbeds) = furnish_storey(plan, st, rng, objs, &mut spots, need_bed);
        keeper = keeper.or(fk);
        beds.extend(fbeds);
    }
    rec.flats.push(flat(EDITOR_FLATS_ARCHIVE, MARKER_ENTER, cell_x(0), 0.0, cell_z(0)));
    rec.flat_cast_pos.push(None);
    cast_into(plan, cast, &mut rec, &mut spots, keeper, &beds, rng);
    rec
}

// ---------------------------------------------------------------- the furniture

fn parts(role: &str) -> &'static [(&'static str, u32)] {
    match role {
        "shop" => &[("counter", 1), ("shelf", 9), ("crate", 2), ("chest", 1)],
        "bedroom" => &[("bed", 1), ("wardrobe", 1), ("chest", 1), ("dresser", 1), ("bed", 1), ("cupboard", 1)],
        "living" => &[
            ("hearth", 1),
            ("table", 1),
            ("cupboard", 1),
            ("bench", 1),
            ("dresser", 1),
            ("shelf", 1),
            ("table", 1),
            ("crate", 1),
        ],
        "kitchen" => &[("table", 1), ("cabinet", 2), ("crate", 2), ("cupboard", 1), ("hearth", 1)],
        "cottage" => &[("bed", 1), ("hearth", 1), ("table", 1), ("chest", 1), ("cupboard", 1), ("crate", 1)],
        "taproom" => &[("bar", 1), ("hearth", 1), ("table", 4), ("bench", 2), ("crate", 2), ("table", 4)],
        "cellar" => &[("crate", 6), ("cabinet", 1), ("shelf", 1)],
        "guestroom" => &[("bed", 1), ("chest", 1), ("dresser", 1), ("bed", 1)],
        "hall" => &[("table", 2), ("shelf", 4), ("hearth", 1), ("bench", 2), ("chest", 1), ("table", 2), ("shelf", 4)],
        "study" => &[("shelf", 4), ("table", 1), ("pedestal", 1), ("chest", 1)],
        "counting" => &[("counter", 1), ("chest", 3), ("shelf", 2), ("crate", 1)],
        "vault" => &[("chest", 6), ("crate", 3)],
        "library" => &[("shelf", 12), ("table", 2), ("pedestal", 1)],
        "nave" => &[("pedestal", 2), ("bench", 4), ("table", 1), ("shelf", 2), ("bench", 4)],
        // "store", and any part without its own list
        _ => &[("crate", 4), ("cabinet", 1), ("chest", 1), ("shelf", 1), ("crate", 3)],
    }
}
const KEEPER_AT: f64 = 18.0;
const KEEPER_BACK: f64 = 32.0;
const BODY: f64 = 14.0;
const PX: f64 = 8.0;
const WALK_SHARE: f64 = 0.8;
const THRESHOLD: f64 = 24.0;
const SWING: f64 = 48.0;
const MOUTH: f64 = 44.0;
const DOOR_SPAN: f64 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum WayUse {
    Door,
    Exit,
    Stair,
}

/// waysOf: each way through a storey's cells, [cell, side, kind].
fn ways_of(st: &Storey) -> Vec<(Cell, usize, WayUse)> {
    let mut out = Vec::new();
    for (_, w) in &st.doorways {
        let s = side_index(w.a, w.b);
        out.push((w.a, s, WayUse::Door));
        out.push((w.b, (s + 2) % 4, WayUse::Door));
    }
    if let Some(e) = st.exit {
        out.push(([e[0], e[1]], e[2] as usize, WayUse::Exit));
    }
    for (p, q) in open_edges(st) {
        out.push((q, side_index(q, p), WayUse::Stair));
    }
    out
}

/// sideBox: a box `depth` deep in from the wall on side `s` of cell (i, j), `half` either side of its middle.
fn side_box(i: i32, j: i32, s: usize, depth: f64, half: f64) -> Bx {
    let (x, z, d, w) = (cell_x(i), cell_z(j), SIDE[s], KIT_CELL / 2.0);
    let a = if d[0] != 0 {
        [x + d[0] as f64 * w, x + d[0] as f64 * (w - depth)]
    } else {
        [z + d[1] as f64 * w, z + d[1] as f64 * (w - depth)]
    };
    if d[0] != 0 {
        [a[0].min(a[1]), z - half, a[0].max(a[1]), z + half]
    } else {
        [x - half, a[0].min(a[1]), x + half, a[0].max(a[1])]
    }
}

/// A room's walk (roomWalk): the floor a body's middle can stand on, the pieces blocking it, and its anchors.
struct Walk {
    x0: f64,
    z0: f64,
    nx: i64,
    nz: i64,
    free: Vec<u8>,
    free_count: i64,
    mark: Vec<u32>,
    todo: Vec<i64>,
    gen: u32,
    anchors: Vec<[f64; 2]>,
}

impl Walk {
    fn new(plan: &Plan, st: &Storey, cells: &[Cell], anchors: Vec<[f64; 2]>) -> Walk {
        let in_room: HashSet<Cell> = cells.iter().copied().collect();
        let mut memo: HashMap<(i32, i32, usize), bool> = HashMap::new();
        let mut open = |i: i32, j: i32, s: usize| -> bool {
            *memo
                .entry((i, j, s))
                .or_insert_with(|| in_room.contains(&at([i, j], s)) && fabric_side_of(plan, st, i, j, s).is_none())
        };
        let h = KIT_CELL / 2.0;
        let min = |f: &dyn Fn(&Cell) -> f64| cells.iter().map(f).fold(f64::INFINITY, f64::min);
        let max = |f: &dyn Fn(&Cell) -> f64| cells.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
        let x0 = min(&|c| cell_x(c[0])) - h;
        let z0 = min(&|c| cell_z(c[1])) - h;
        let nx = round((max(&|c| cell_x(c[0])) + h - x0) / PX) as i64;
        let nz = round((max(&|c| cell_z(c[1])) + h - z0) / PX) as i64;
        let n = (nx * nz) as usize;
        let mut free = vec![0u8; n];
        let mut free_count = 0i64;
        let l = measure::WALL_HALF - BODY;
        for &[i, j] in cells {
            let p0 = round((cell_x(i) - h - x0) / PX) as i64;
            let q0 = round((cell_z(j) - h - z0) / PX) as i64;
            let cn = (KIT_CELL / PX) as i64;
            let mut ok: HashMap<i64, bool> = HashMap::new();
            for pz in q0..q0 + cn {
                for px in p0..p0 + cn {
                    let dx = x0 + (px as f64 + 0.5) * PX - cell_x(i);
                    let dz = z0 + (pz as f64 + 0.5) * PX - cell_z(j);
                    let ex: i64 = if dx > l {
                        1
                    } else if dx < -l {
                        3
                    } else {
                        -1
                    };
                    let ez: i64 = if dz > l {
                        2
                    } else if dz < -l {
                        0
                    } else {
                        -1
                    };
                    let k = (ex + 1) * 5 + ez + 1;
                    let good = match ok.get(&k) {
                        Some(&g) => g,
                        None => {
                            let g = (|| {
                                if (ex >= 0 && !open(i, j, ex as usize)) || (ez >= 0 && !open(i, j, ez as usize)) {
                                    return false;
                                }
                                if ex < 0 || ez < 0 {
                                    return true;
                                }
                                let (di, dj) = (i + SIDE[ex as usize][0], j + SIDE[ez as usize][1]);
                                in_room.contains(&[di, dj])
                                    && open(di, dj, (ex as usize + 2) % 4)
                                    && open(di, dj, (ez as usize + 2) % 4)
                            })();
                            ok.insert(k, g);
                            g
                        }
                    };
                    if good {
                        free[(pz * nx + px) as usize] = 1;
                        free_count += 1;
                    }
                }
            }
        }
        let mut walk = Walk { x0, z0, nx, nz, free, free_count, mark: vec![0; n], todo: vec![0; n], gen: 0, anchors };
        let on_floor = (0..walk.anchors.len()).find(|&a| walk.near(walk.anchors[a], |w, q| w.free[q] == 1) >= 0);
        if let Some(f) = on_floor.filter(|&f| f > 0) {
            let a = walk.anchors.remove(f);
            walk.anchors.insert(0, a);
        }
        let g = walk.reach(None).0;
        let mut n = walk.anchors.len();
        while n > 1 {
            n -= 1;
            if !walk.reached_by(g, walk.anchors[n]) {
                walk.anchors.remove(n);
            }
        }
        walk
    }

    fn rect(&self, b: &Bx, by: f64) -> [i64; 4] {
        [
            0i64.max(((b[0] - by - self.x0) / PX - 0.5).floor() as i64 + 1),
            0i64.max(((b[1] - by - self.z0) / PX - 0.5).floor() as i64 + 1),
            (self.nx - 1).min(((b[2] + by - self.x0) / PX - 0.5).ceil() as i64 - 1),
            (self.nz - 1).min(((b[3] + by - self.z0) / PX - 0.5).ceil() as i64 - 1),
        ]
    }

    fn block(&mut self, b: &Bx, by: f64) {
        let r = self.rect(b, by);
        for pz in r[1]..=r[3] {
            for px in r[0]..=r[2] {
                let p = (pz * self.nx + px) as usize;
                if self.free[p] != 0 {
                    self.free[p] = 0;
                    self.free_count -= 1;
                }
            }
        }
    }

    /// The pixel a point stands in or beside that `test` takes, else -1.
    fn near(&self, pt: [f64; 2], test: impl Fn(&Walk, usize) -> bool) -> i64 {
        let cx = ((pt[0] - self.x0) / PX).floor() as i64;
        let cz = ((pt[1] - self.z0) / PX).floor() as i64;
        for [ox, oz] in [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]] {
            let (px, pz) = (cx + ox, cz + oz);
            if px >= 0 && pz >= 0 && px < self.nx && pz < self.nz && test(self, (pz * self.nx + px) as usize) {
                return pz * self.nx + px;
            }
        }
        -1
    }

    /// The free floor reached from the first anchor (with `extra` stood too): (its generation, total free, reached).
    fn reach(&mut self, extra: Option<&Bx>) -> (u32, i64, i64) {
        let r = match extra {
            Some(b) => self.rect(b, BODY),
            None => [1, 1, 0, 0],
        };
        let mut total = self.free_count;
        for pz in r[1]..=r[3] {
            for px in r[0]..=r[2] {
                if self.free[(pz * self.nx + px) as usize] != 0 {
                    total -= 1;
                }
            }
        }
        self.gen += 1;
        let g = self.gen;
        let nx = self.nx;
        let out = move |p: i64| {
            let px = p % nx;
            let pz = (p - px) / nx;
            px < r[0] || px > r[2] || pz < r[1] || pz > r[3]
        };
        let start = if self.anchors.is_empty() {
            -1
        } else {
            self.near(self.anchors[0], |w, p| w.free[p] == 1 && out(p as i64))
        };
        if start < 0 {
            return (g, total, 0);
        }
        let n_all = self.nx * self.nz;
        let (mut n, mut top) = (0usize, 0usize);
        self.mark[start as usize] = g;
        self.todo[top] = start;
        top += 1;
        while n < top {
            let p = self.todo[n];
            n += 1;
            let px = p % nx;
            let mut take = |q: i64, w: &mut Walk| {
                let qu = q as usize;
                if w.free[qu] != 0 && w.mark[qu] != g && out(q) {
                    w.mark[qu] = g;
                    w.todo[top] = q;
                    top += 1;
                }
            };
            if px > 0 {
                take(p - 1, self);
            }
            if px < nx - 1 {
                take(p + 1, self);
            }
            if p >= nx {
                take(p - nx, self);
            }
            if p + nx < n_all {
                take(p + nx, self);
            }
        }
        (g, total, top as i64)
    }

    fn reached_by(&self, g: u32, pt: [f64; 2]) -> bool {
        self.near(pt, |w, q| w.mark[q] == g) >= 0
    }

    /// keeps: whether a piece of box `b` may stand (every anchor and need still reached, the free floor kept).
    fn keeps(&mut self, b: &Bx, needs: &[[f64; 2]]) -> bool {
        if self.anchors.is_empty() {
            return true;
        }
        let (g, total, reached) = self.reach(Some(b));
        if (reached as f64) < WALK_SHARE * total as f64 {
            return false;
        }
        self.anchors.iter().all(|&a| self.reached_by(g, a)) && needs.iter().all(|&a| self.reached_by(g, a))
    }

    /// reached: the generation of the floor a body reaches now.
    fn reached(&mut self) -> u32 {
        self.reach(None).0
    }
}

#[derive(Clone, Copy)]
struct Slot {
    i: i32,
    j: i32,
    s: usize,
    window: bool,
    used: bool,
}

/// A piece stood against a wall (atWall's answer).
#[derive(Clone, Copy)]
struct AtWall {
    s: usize,
    id: i32,
    turn: i32,
    x: f64,
    z: f64,
}

struct RoomState {
    r: usize,
    role: &'static str,
    cells: Vec<Cell>,
    in_room: HashSet<Cell>,
    walk: Walk,
    slots: Vec<Slot>,
}

/// What the rooms of a storey share as they are furnished.
struct Ctx<'a> {
    plan: &'a Plan,
    st: &'a Storey,
    y0: f64,
    rng: &'a mut dyn FnMut() -> f64,
    objs: &'a mut Vec<FabricObject>,
    occ: Vec<Bx>,
    placed: Vec<Bx>,
    blocked: HashSet<Cell>,
    busy: HashSet<Cell>,
    keeper: Option<Keeper>,
    beds: Vec<Bed>,
    shelves: &'static [i32],
}

impl Ctx<'_> {
    fn rnd(&mut self) -> f64 {
        (self.rng)()
    }

    fn room4(&self, rs: &RoomState, i: i32, j: i32) -> Bx {
        let w = measure::WALL_HALF;
        let e = |c: Cell| if rs.in_room.contains(&c) { KIT_CELL } else { 0.0 };
        [
            cell_x(i) - w - e([i - 1, j]),
            cell_z(j) - w - e([i, j - 1]),
            cell_x(i) + w + e([i + 1, j]),
            cell_z(j) + w + e([i, j + 1]),
        ]
    }

    #[allow(clippy::too_many_arguments)]
    fn stand(
        &mut self,
        rs: &mut RoomState,
        id: i32,
        x: f64,
        z: f64,
        turn: i32,
        i: i32,
        j: i32,
        needs: &[[f64; 2]],
    ) -> bool {
        let b = fabric_piece_box(id, turn as f64, x, z);
        let a = self.room4(rs, i, j);
        let within = b[0] >= a[0] && b[1] >= a[1] && b[2] <= a[2] && b[3] <= a[3];
        if !within || self.occ.iter().any(|o| overlaps(&b, o, 2.0)) || !rs.walk.keeps(&b, needs) {
            return false;
        }
        self.occ.push(b);
        self.placed.push(b);
        rs.walk.block(&b, BODY);
        self.objs.push(model(id, PROP_MODEL_TYPE, x, self.y0 + 2.0, z, turn as f64, [None; 3]));
        true
    }

    fn at_wall(&mut self, rs: &mut RoomState, id: i32, prefer_blind: bool) -> Option<AtWall> {
        let f = furn(id);
        let w = measure::WALL_HALF;
        let order: Vec<usize> = if prefer_blind && f.h > TALL {
            let n = rs.slots.len();
            (0..n).filter(|&k| !rs.slots[k].window).chain((0..n).filter(|&k| rs.slots[k].window)).collect()
        } else {
            (0..rs.slots.len()).collect()
        };
        for k in order {
            let sl = rs.slots[k];
            if sl.used {
                continue;
            }
            let bi = match f.back {
                Back::PlusZ => 2,
                Back::MinusX => 3,
                _ => 0,
            };
            let turn = SIDE_TURN[sl.s] - SIDE_TURN[bi];
            let ext = match bi {
                2 => f.z1,
                3 => -f.x0,
                _ => -f.z0,
            };
            let off = w - ext - 1.0;
            let (d, u) = (SIDE[sl.s], SIDE[(sl.s + 1) % 4]);
            let (cx, cz) = (cell_x(sl.i), cell_z(sl.j));
            let (bx, bz) = (cx + d[0] as f64 * off, cz + d[1] as f64 * off);
            let b0 = fabric_piece_box(id, turn as f64, bx, bz);
            let (lo, hi) = if u[0] != 0 {
                if u[0] > 0 {
                    (b0[0] - cx, b0[2] - cx)
                } else {
                    (cx - b0[2], cx - b0[0])
                }
            } else if u[1] > 0 {
                (b0[1] - cz, b0[3] - cz)
            } else {
                (cz - b0[3], cz - b0[1])
            };
            let slides =
                if self.rnd() < 0.5 { [0.0, w - 1.0 - hi, -w + 1.0 - lo] } else { [0.0, -w + 1.0 - lo, w - 1.0 - hi] };
            for t in slides {
                if t != 0.0 && (t > w - 1.0 - hi + 1e-6 || t < -w + 1.0 - lo - 1e-6 || t.abs() < 1.0) {
                    continue;
                }
                let (x, z) = (bx + u[0] as f64 * t, bz + u[1] as f64 * t);
                if self.stand(rs, id, x, z, turn, sl.i, sl.j, &[]) {
                    rs.slots[k].used = true;
                    return Some(AtWall { s: sl.s, id, turn, x, z });
                }
            }
        }
        None
    }

    fn floor_cells(&mut self, rs: &RoomState) -> Vec<Cell> {
        let mut free: Vec<Cell> = rs.cells.iter().copied().filter(|c| !self.blocked.contains(c)).collect();
        let mut n = free.len();
        while n > 1 {
            n -= 1;
            let m = (self.rnd() * (n + 1) as f64).floor() as usize;
            free.swap(n, m);
        }
        let (idle, busy): (Vec<Cell>, Vec<Cell>) = free.into_iter().partition(|c| !self.busy.contains(c));
        idle.into_iter().chain(busy).collect()
    }

    fn table_set(&mut self, rs: &mut RoomState) -> bool {
        let big = self.st.k == 0 && rs.cells.len() >= 4 && self.rnd() < 0.3;
        let id = pick(pieces_of(if big { "bigTable" } else { "table" }), self.rng);
        let along = if self.rnd() < 0.5 { 0 } else { 512 };
        let benches = rs.role == "taproom" && self.rnd() < 0.4;
        let seat = pick(pieces_of(if benches { "bench" } else { "chair" }), self.rng);
        let wobble = [round((self.rnd() - 0.5) * 60.0) as i32, round((self.rnd() - 0.5) * 60.0) as i32];
        for [i, j] in self.floor_cells(rs) {
            let (x, z) = (cell_x(i), cell_z(j));
            if !self.stand(rs, id, x, z, along, i, j, &[]) {
                continue;
            }
            self.blocked.insert([i, j]);
            let reach = furn(id).z1 + 15.0;
            for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
                let [ox, oz] = fabric_turned(along as f64, 0.0, side * reach);
                let face = modi((along + if side < 0.0 { 0 } else { 1024 }) as i64, 2048) as i32;
                if furn(seat).back == Back::MinusZ {
                    self.stand(rs, seat, x + ox, z + oz, face + wobble[n], i, j, &[]);
                } else {
                    self.stand(rs, seat, x + ox, z + oz, along, i, j, &[]);
                }
            }
            return true;
        }
        false
    }

    fn counter(&mut self, rs: &mut RoomState, n: u32) -> bool {
        let mut cand: Vec<Cell> = rs.cells.iter().copied().filter(|c| !self.blocked.contains(c)).collect();
        cand.sort_by(|a, b| {
            (b[1].cmp(&a[1]))
                .then(a[0].abs().cmp(&b[0].abs()))
                .then((self.busy.contains(a) as i32).cmp(&(self.busy.contains(b) as i32)))
        });
        let posed = |i: i32, j: i32, f: [i32; 2]| {
            let reach = 12.0 + 14.0 + BODY + 2.0;
            (
                cell_x(i) + f[0] as f64 * 12.0,
                cell_z(j) + f[1] as f64 * 12.0,
                if f[0] != 0 { 512 } else { 0 },
                [cell_x(i) + f[0] as f64 * reach, cell_z(j) + f[1] as f64 * reach],
            )
        };
        let counter_id = pieces_of("counter")[0];
        for f in [SIDE[0], SIDE[1], SIDE[3], SIDE[2]] {
            for &[i, j] in &cand {
                let (cx, cz, ct, front) = posed(i, j, f);
                if self.blocked.contains(&[i, j]) || !self.stand(rs, counter_id, cx, cz, ct, i, j, &[front]) {
                    continue;
                }
                self.blocked.insert([i, j]);
                if n > 1 {
                    let u = [f[1].abs(), f[0].abs()];
                    for m in [[i + u[0], j + u[1]], [i - u[0], j - u[1]]] {
                        if !rs.cells.contains(&m) || self.blocked.contains(&m) {
                            continue;
                        }
                        let (mx, mz, mt, mfront) = posed(m[0], m[1], f);
                        if self.stand(rs, counter_id, mx, mz, mt, m[0], m[1], &[mfront]) {
                            self.blocked.insert(m);
                            break;
                        }
                    }
                }
                let (fx, fz) = (f[0] as f64, f[1] as f64);
                let (kx, kz) = (cell_x(i) - fx * KEEPER_AT, cell_z(j) - fz * KEEPER_AT);
                let a0 = [cell_x(i) - fx * 4.0, cell_z(j) - fz * 4.0];
                let a1 = [cell_x(i) - fx * KEEPER_BACK, cell_z(j) - fz * KEEPER_BACK];
                self.occ.push(if f[0] != 0 {
                    [a0[0].min(a1[0]), kz - 16.0, a0[0].max(a1[0]), kz + 16.0]
                } else {
                    [kx - 16.0, a0[1].min(a1[1]), kx + 16.0, a0[1].max(a1[1])]
                });
                if self.keeper.is_none() {
                    self.keeper = Some(Keeper { k: self.st.k, x: kx, z: kz });
                }
                return true;
            }
        }
        false
    }

    fn bed(&mut self, rs: &mut RoomState) -> bool {
        let wealthy = rs.role == "bedroom" && self.plan.pool == "house1";
        let id = pick(pieces_of(if wealthy { "bedWealthy" } else { "bed" }), self.rng);
        let Some(b) = self.at_wall(rs, id, false) else { return false };
        let bx = fabric_piece_box(b.id, b.turn as f64, b.x, b.z);
        let (d, u) = (SIDE[b.s], SIDE[(b.s + 1) % 4]);
        let m = [(bx[0] + bx[2]) / 2.0, (bx[1] + bx[3]) / 2.0];
        let half = (if d[0] != 0 { bx[2] - bx[0] } else { bx[3] - bx[1] }) / 2.0;
        let wide = (if d[0] != 0 { bx[3] - bx[1] } else { bx[2] - bx[0] }) / 2.0;
        let g = rs.walk.reached();
        let by = |a: f64, c: f64| [m[0] - d[0] as f64 * a + u[0] as f64 * c, m[1] - d[1] as f64 * a + u[1] as f64 * c];
        let mut cands = vec![by(half + BODY + 4.0, 0.0), by(half + BODY + 14.0, 0.0)];
        for a in [0.0, half - 20.0] {
            cands.push(by(a, wide + BODY + 4.0));
            cands.push(by(a, -wide - BODY - 4.0));
        }
        let rest = cands.into_iter().find(|&p| {
            rs.walk.reached_by(g, p)
                && !self.placed.iter().any(|o| overlaps(&[p[0] - 12.0, p[1] - 12.0, p[0] + 12.0, p[1] + 12.0], o, 0.0))
        });
        if let Some(p) = rest {
            self.occ.push([p[0] - 14.0, p[1] - 14.0, p[0] + 14.0, p[1] + 14.0]);
            rs.walk.anchors.push(p);
        }
        self.beds.push(Bed { k: self.st.k, x: b.x, z: b.z, rest });
        true
    }
}

/// furnishStorey: a storey's furniture, room by room, each piece only where its room stays walkable. Answers the
/// keeper's spot and the beds; fills `spots` with the free floor a body reaches.
fn furnish_storey(
    plan: &Plan,
    st: &Storey,
    rng: &mut dyn FnMut() -> f64,
    objs: &mut Vec<FabricObject>,
    spots: &mut Vec<Spot>,
    need_bed: bool,
) -> (Option<Keeper>, Vec<Bed>) {
    let y0 = st.k as f64 * KIT_STOREY;
    let w = measure::WALL_HALF;
    let mut occ: Vec<Bx> = Vec::new();
    let (lad, hole, hatch, ways) = (ladder_of(st), hole_of(st), hatch_of(st), ways_of(st));
    let mut anchors: Vec<Vec<[f64; 2]>> = vec![Vec::new(); st.rooms.len()];
    let mut anchor = |c: Cell, pt: [f64; 2]| {
        if let Some(&r) = st.room_of.get(&c) {
            if r >= 0 {
                anchors[r as usize].push(pt);
            }
        }
    };
    for &(c, s, kind) in &ways {
        let d = SIDE[s];
        anchor(c, [cell_x(c[0]) + d[0] as f64 * (w - THRESHOLD), cell_z(c[1]) + d[1] as f64 * (w - THRESHOLD)]);
        occ.push(match kind {
            WayUse::Stair => side_box(c[0], c[1], s, KIT_INSET + MOUTH, w),
            WayUse::Door => side_box(c[0], c[1], s, KIT_INSET + SWING, DOOR_SPAN),
            WayUse::Exit => side_box(c[0], c[1], s, KIT_CELL / 2.0 + 20.0, DOOR_SPAN),
        });
        if kind == WayUse::Exit {
            anchor(c, [cell_x(c[0]), cell_z(c[1])]);
        }
    }
    if let Some(l) = lad {
        let d = SIDE[l.s];
        let a = ladder_at(&l);
        let (dx, dz) = (d[0] as f64, d[1] as f64);
        let near = [a.x - dx * 32.0, a.z - dz * 32.0];
        let far = [a.x - dx * (a.foot + 24.0), a.z - dz * (a.foot + 24.0)];
        occ.push(fabric_piece_box(KIT_LADDER, a.turn as f64, a.x, a.z));
        occ.push(if d[0] != 0 {
            [near[0].min(far[0]), a.z - DOOR_SPAN, near[0].max(far[0]), a.z + DOOR_SPAN]
        } else {
            [a.x - DOOR_SPAN, near[1].min(far[1]), a.x + DOOR_SPAN, near[1].max(far[1])]
        });
        anchor([l.i, l.j], [a.x - dx * a.foot, a.z - dz * a.foot]);
    }
    if let (Some(h), Some(dn)) = (hole, st.down) {
        let t = dn.top;
        let s = side_index(t, h);
        let p = [cell_x(t[0]) + SIDE[s][0] as f64 * 30.0, cell_z(t[1]) + SIDE[s][1] as f64 * 30.0];
        occ.push([p[0] - 20.0, p[1] - 20.0, p[0] + 20.0, p[1] + 20.0]);
        anchor(t, p);
    }
    let mut hatch_quarter: Option<Bx> = None;
    if let Some(h) = hatch {
        let (x, z) = (cell_x(h.i), cell_z(h.j));
        let [lx, lz] = hatch_landing(st);
        let hh = KIT_CELL / 2.0;
        let p = [x + lx as f64 * 30.0, z + lz as f64 * 30.0];
        let (qx, qz) = (x + h.q[0] as f64 * hh, z + h.q[1] as f64 * hh);
        let hq = [x.min(qx), z.min(qz), x.max(qx), z.max(qz)];
        hatch_quarter = Some(hq);
        occ.push(hq);
        occ.push([p[0] - 20.0, p[1] - 20.0, p[0] + 20.0, p[1] + 20.0]);
        anchor([h.i, h.j], p);
    }
    let mut busy: HashSet<Cell> = ways.iter().map(|w| w.0).collect();
    if let Some(l) = lad {
        busy.insert([l.i, l.j]);
    }
    if let Some(h) = hatch {
        busy.insert([h.i, h.j]);
    }
    let shelves = pool_shelves(&plan.pool).or_else(|| pool_shelves("house2")).unwrap_or(&[]);
    let mut ctx = Ctx {
        plan,
        st,
        y0,
        rng,
        objs,
        occ,
        placed: Vec::new(),
        blocked: HashSet::new(),
        busy,
        keeper: None,
        beds: Vec::new(),
        shelves,
    };
    let mut rooms: Vec<RoomState> = Vec::new();
    for (r, room) in st.rooms.iter().enumerate() {
        let cells: Vec<Cell> = room.cells.iter().copied().filter(|&c| Some(c) != hole).collect();
        let in_room: HashSet<Cell> = room.cells.iter().copied().collect();
        let mut walk = Walk::new(plan, st, &cells, std::mem::take(&mut anchors[r]));
        if let Some(l) = lad.filter(|l| in_room.contains(&[l.i, l.j])) {
            let a = ladder_at(&l);
            walk.block(&fabric_piece_box(KIT_LADDER, a.turn as f64, a.x, a.z), BODY);
        }
        if let (Some(hq), Some(h)) = (hatch_quarter, hatch) {
            if in_room.contains(&[h.i, h.j]) {
                walk.block(&hq, BODY);
            }
        }
        let mut slots: Vec<Slot> = Vec::new();
        for &[i, j] in &cells {
            for s in 0..4 {
                let kind = fabric_side_of(plan, st, i, j, s);
                if kind != Some(SideKind::Wall) && kind != Some(SideKind::Window) {
                    continue;
                }
                if lad.is_some_and(|l| l.i == i && l.j == j && l.s == s) {
                    continue;
                }
                slots.push(Slot { i, j, s, window: kind == Some(SideKind::Window), used: false });
            }
        }
        let mut n = slots.len();
        while n > 1 {
            n -= 1;
            let m = (ctx.rnd() * (n + 1) as f64).floor() as usize;
            slots.swap(n, m);
        }
        rooms.push(RoomState { r, role: room.role, cells, in_room, walk, slots });
    }
    let mut slept: HashSet<usize> = HashSet::new();
    if need_bed && ctx.beds.is_empty() {
        let sleep = |role: &str| match role {
            "bedroom" | "guestroom" | "cottage" => 0,
            "living" => 1,
            _ => 2,
        };
        let mut order: Vec<usize> = (0..rooms.len()).collect();
        order.sort_by_key(|&k| (sleep(rooms[k].role), rooms[k].r));
        for k in order {
            if ctx.bed(&mut rooms[k]) {
                slept.insert(k);
                break;
            }
        }
    }
    for (k, rs) in rooms.iter_mut().enumerate() {
        for &(part, count) in parts(rs.role) {
            for _ in 0..count {
                match part {
                    "counter" => {
                        ctx.counter(rs, 1);
                    }
                    "bar" => {
                        ctx.counter(rs, 2);
                    }
                    "table" => {
                        ctx.table_set(rs);
                    }
                    "shelf" => {
                        let id = pick(ctx.shelves, ctx.rng);
                        ctx.at_wall(rs, id, true);
                    }
                    "bed" => {
                        if !slept.remove(&k) {
                            ctx.bed(rs);
                        }
                    }
                    "hearth" => {
                        let id = pick(pieces_of("hearth"), ctx.rng);
                        ctx.at_wall(rs, id, true);
                    }
                    _ => {
                        let id = pick(pieces_of(part), ctx.rng);
                        ctx.at_wall(rs, id, part != "crate" && part != "chest" && part != "cabinet");
                    }
                }
            }
        }
        if rs.role == "shop" && !ctx.objs.iter().any(|o| ctx.shelves.contains(&o.model_id_num) && o.y == ctx.y0 + 2.0) {
            let id = ctx.shelves.iter().copied().find(|&m| furn(m).back == Back::Free).unwrap_or(41046);
            for [i, j] in ctx.floor_cells(rs) {
                if ctx.stand(rs, id, cell_x(i), cell_z(j), 0, i, j, &[]) {
                    ctx.blocked.insert([i, j]);
                    break;
                }
            }
        }
    }
    for rs in &mut rooms {
        let g = rs.walk.reached();
        for &[i, j] in &rs.cells {
            for [ox, oz] in [[0.0, 0.0], [-30.0, -30.0], [30.0, 30.0], [30.0, -30.0], [-30.0, 30.0]] {
                let (x, z) = (cell_x(i) + ox, cell_z(j) + oz);
                let b = [x - 12.0, z - 12.0, x + 12.0, z + 12.0];
                if rs.walk.reached_by(g, [x, z]) && !ctx.occ.iter().any(|o| overlaps(&b, o, 0.0)) {
                    let near = if ox != 0.0 || oz != 0.0 { 1 } else { 0 };
                    spots.push(Spot { k: st.k, x, z, room: rs.r, used: false, near });
                }
            }
        }
    }
    (ctx.keeper, ctx.beds)
}

// ---------------------------------------------------------------- the cast

const LIGHTS: u16 = 210;
const LAMP_UP: f64 = 80.0;

/// castInto: the donor's people, its quest, rest and treasure markers and its lights' pictures, stood again.
fn cast_into(
    plan: &Plan,
    cast: Option<&RmbBlockData>,
    rec: &mut FabricRecord,
    spots: &mut [Spot],
    keeper: Option<Keeper>,
    beds: &[Bed],
    rng: &mut dyn FnMut() -> f64,
) {
    let take_spot = |spots: &mut [Spot], pref: Option<&dyn Fn(&Spot) -> f64>| -> Option<Spot> {
        let mut order: Vec<Spot> = spots.iter().copied().filter(|s| !s.used).collect();
        dfo_js::sort_by(&mut order, |a, b| {
            let d = pref.map_or(0.0, |p| p(a) - p(b));
            if d != 0.0 && !d.is_nan() {
                d
            } else {
                f64::from(a.near.cmp(&b.near).then(a.k.cmp(&b.k)) as i8)
            }
        });
        let s = *order.first()?;
        for o in spots.iter_mut() {
            if o.k == s.k && js_hypot(&[o.x - s.x, o.z - s.z]) < 40.0 {
                o.used = true;
            }
        }
        Some(s)
    };
    let y_of = |k: i32| -(k as f64) * KIT_STOREY;
    let cast_flats: &[RmbBlockFlatObjectRecord] = cast.map_or(&[], |c| &c.block_flat_object_records);
    let mut light_records: Vec<u16> = Vec::new();
    for f in cast_flats.iter().filter(|f| f.texture_archive == LIGHTS) {
        if !light_records.contains(&f.texture_record) {
            light_records.push(f.texture_record);
        }
    }
    light_records.sort();
    let lights: Vec<u16> = if light_records.is_empty() { vec![13] } else { light_records };
    for st in &plan.storeys {
        let hole = hole_of(st);
        for room in &st.rooms {
            let lit: Vec<Cell> = room.cells.iter().copied().filter(|&c| Some(c) != hole).collect();
            let n = 1f64.max(round(lit.len() as f64 / 3.0)) as usize;
            let mut m = 0;
            while m < n && !lit.is_empty() {
                let [i, j] = lit[(((m as f64 + 0.5) * lit.len() as f64) / n as f64).floor() as usize];
                let rec_no = pick(&lights, rng);
                rec.flats.push(flat(LIGHTS, rec_no, cell_x(i), y_of(st.k) - LAMP_UP, cell_z(j)));
                rec.flat_cast_pos.push(None);
                m += 1;
            }
        }
    }
    let carried: Vec<&RmbBlockFlatObjectRecord> = cast_flats
        .iter()
        .filter(|f| {
            f.texture_archive == EDITOR_FLATS_ARCHIVE
                && [MARKER_REST, MARKER_TREASURE, 11, 18].contains(&f.texture_record)
        })
        .collect();
    let mut beds_left: Vec<Bed> = beds.to_vec();
    beds_left.sort_by_key(|b| if b.rest.is_some() { 0 } else { 1 });
    let mut beds_left = std::collections::VecDeque::from(beds_left);
    let mut rests: HashMap<usize, (i32, f64, f64)> = HashMap::new();
    for (n, f) in carried.iter().enumerate() {
        if f.texture_record != MARKER_REST || beds_left.is_empty() {
            continue;
        }
        let b = beds_left.pop_front().unwrap();
        let wh = match b.rest {
            Some(r) => Some((b.k, r[0], r[1])),
            None => {
                let pref = |s: &Spot| (if s.k == b.k { 0.0 } else { 1e6 }) + js_hypot(&[s.x - b.x, s.z - b.z]);
                take_spot(spots, Some(&pref)).map(|s| (s.k, s.x, s.z))
            }
        };
        if let Some(wh) = wh {
            rests.insert(n, wh);
        }
    }
    let default = (0, cell_x(0), cell_z(0));
    let people: &[RmbBlockFlatObjectRecord] = cast.map_or(&[], |c| &c.block_people_records);
    for (n, p) in people.iter().enumerate() {
        let spot = match (n, keeper) {
            (0, Some(k)) => Some((k.k, k.x, k.z)),
            (0, None) => {
                let pref = |s: &Spot| (s.k * 100) as f64 + s.room as f64;
                take_spot(spots, Some(&pref)).map(|s| (s.k, s.x, s.z))
            }
            _ => take_spot(spots, None).map(|s| (s.k, s.x, s.z)),
        };
        let (k, x, z) = spot.unwrap_or(default);
        let mut q = p.clone();
        q.x_pos = round(x) as i32;
        q.y_pos = y_of(k) as i32;
        q.z_pos = round(z) as i32;
        rec.people.push(q);
        rec.people_cast_pos.push([p.x_pos, p.y_pos, p.z_pos]);
    }
    for (n, f) in carried.iter().enumerate() {
        let wh = match rests.get(&n) {
            Some(&w) => Some(w),
            None => {
                let pref = |s: &Spot| -(s.room as f64) * 10.0 - s.k as f64;
                take_spot(spots, Some(&pref)).map(|s| (s.k, s.x, s.z))
            }
        };
        let (k, x, z) = wh.unwrap_or(default);
        let mut q = (*f).clone();
        q.x_pos = round(x) as i32;
        q.y_pos = y_of(k) as i32;
        q.z_pos = round(z) as i32;
        rec.flats.push(q);
        rec.flat_cast_pos.push(Some([f.x_pos, f.y_pos, f.z_pos]));
    }
}
