//! src/world/arena/arenaFloor.js: the colosseum's floor as a made level: its centre, the bout's banners hung on Kamer's hang points,
//! the made block (ARENADAG.RMB's models and light flats as an RDB block, from vendor/daggerfall-arena, not game data),
//! the city's ground under it with its collider-only walls, the ways out as exit doors, and the crowd's seats. The
//! location record and the stands' rail are rules and stay the rule thread's.

use std::sync::OnceLock;

use dfo_assets::blocks::{
    RdbActionResource, RdbBlock, RdbBlockHeader, RdbFlatResource, RdbLightResource, RdbModelReference,
    RdbModelResource, RdbObject, RdbObjectHeader, RdbObjectRoot, RdbResources,
};
use serde_json::Value;

use super::model::ARENA_MODEL_ID;
use crate::makers::js::{cos, round, sin, PI};
use crate::mesh::{ModelMesh, SubMeshDraw};
use crate::GLOBAL_SCALE;

pub const ARENA_FLOOR_BLOCK: &str = "ARENAFLR.RDB";
pub const ARENA_FLOOR_BLOCK_INDEX: u32 = 900101;
const RMB_SIDE: f64 = 4096.0;
const PROPS_Y: f64 = -4.0;
const FLATS_Y: f64 = -6.0;
const GROUND_Y: f64 = -1.0;
pub const SAND_Y_MODEL: f64 = -4.68;
pub const SAND_R: f64 = 19.2;
pub const RING_R: f64 = 14.0;
pub const TERRACE_UP: f64 = 6.9;
pub const SEAT_UP_MIN: f64 = 5.0;
pub const SEAT_UP_MAX: f64 = 14.5;
pub const SEAT_R_MIN: f64 = 20.6;
pub const SEAT_R_MAX: f64 = 37.0;
pub const KAMER_BANNERS: [u32; 3] = [42512, 42513, 42514];
/// ARENA_BANNER_MODEL: (red, blue).
pub const ARENA_BANNER_MODEL: (u32, u32) = (42557, 42558);
pub const HANG_HALF_M: f64 = 6.0;
/// GATE_MOUTH: x0, x1, z.
pub const GATE_MOUTH: (f64, f64, f64) = (-2.8, 3.66, 51.94);
pub const ARENA_GROUND_MODEL: u32 = 864103;
pub const ARENA_GROUND_ARCHIVE: u32 = 302;
pub const ARENA_EXIT_W: f64 = 3.2;
pub const ARENA_EXIT_H: f64 = 3.6;
pub const SEAT_FOOT_M: f64 = 0.35;
pub const SEAT_LEVEL_M: f64 = 0.15;

/// The vendored ARENADAG.RMB (its JSON).
pub fn arena_block_json() -> &'static Value {
    static BLOCK: OnceLock<Value> = OnceLock::new();
    BLOCK.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../vendor/daggerfall-arena/Arena/ARENADAG.RMB.json"))
            .expect("ARENADAG.RMB.json")
    })
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn colosseum_record(block: &Value) -> &Value {
    block["RmbBlock"]["Misc3dObjectRecords"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| n(&o["ModelIdNum"]) as u32 == ARENA_MODEL_ID)
        .expect("the colosseum's record")
}

/// floorCentre: the colosseum's place in the made level's frame (metres), its sand taken off.
pub fn floor_centre(block: &Value) -> [f64; 3] {
    let c = colosseum_record(block);
    [
        n(&c["XPos"]) * GLOBAL_SCALE,
        (-n(&c["YPos"]) + PROPS_Y) * GLOBAL_SCALE + SAND_Y_MODEL,
        (n(&c["ZPos"]) + RMB_SIDE) * GLOBAL_SCALE,
    ]
}

/// CITY_GROUND_UP: the city's ground over the sand, metres.
pub fn city_ground_up() -> f64 {
    GROUND_Y * GLOBAL_SCALE - floor_centre(arena_block_json())[1]
}

/// floorPoint: a point of the floor's frame (x, z from the centre, `up` over the sand) in the level's.
pub fn floor_point(x: f64, z: f64, up: f64, c: [f64; 3]) -> [f64; 3] {
    [c[0] + x, c[1] + up, c[2] + z]
}

/// A side's banner: red or blue (None: Kamer's own stays).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Banner {
    Red,
    Blue,
}

/// The bout's banners, west (side 0) and east (side 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Banners {
    pub west: Option<Banner>,
    pub east: Option<Banner>,
}

/// hangingModel: the cloth a ring banner of Kamer's hangs for a bout.
pub fn hanging_model(o: &Value, banners: Option<Banners>, block: &Value) -> u32 {
    let id = n(&o["ModelIdNum"]) as u32;
    let Some(b) = banners.filter(|_| KAMER_BANNERS.contains(&id)) else { return id };
    let dx = (n(&o["XPos"]) - n(&colosseum_record(block)["XPos"])) * GLOBAL_SCALE;
    let side = if dx <= -HANG_HALF_M {
        b.west
    } else if dx >= HANG_HALF_M {
        b.east
    } else {
        None
    };
    match side {
        Some(Banner::Red) => ARENA_BANNER_MODEL.0,
        Some(Banner::Blue) => ARENA_BANNER_MODEL.1,
        None => id,
    }
}

/// Where a player arrives: ladder (side 0's mark), rival (side 1's), watch (the lower terrace's south side).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrive {
    Ladder,
    Rival,
    Watch,
}

/// ARRIVE: [x, z, up] in the floor's frame and the yaw.
pub fn arrive(kind: Arrive) -> ([f64; 3], f64) {
    match kind {
        Arrive::Ladder => ([-6.0, 0.0, 0.0], PI / 2.0),
        Arrive::Rival => ([6.0, 0.0, 0.0], -PI / 2.0),
        Arrive::Watch => ([0.0, -21.8, TERRACE_UP], 0.0),
    }
}

fn flat_half_h(archive: u32, record: u32) -> f64 {
    match (archive, record) {
        (210, 15) => 0.95,
        (210, 17) => 0.62,
        (210, 19) => 1.17,
        (210, 27) => 0.48,
        _ => 0.6,
    }
}

fn flat_light_r(archive: u32, record: u32) -> u16 {
    match (archive, record) {
        (210, 15) => 160,
        (210, 17) => 150,
        (210, 19) => 260,
        (210, 27) => 170,
        _ => 160,
    }
}

fn action0() -> RdbActionResource {
    RdbActionResource { next_object_offset: -1, previous_object_offset: -1, ..Default::default() }
}

fn res() -> RdbResources {
    RdbResources {
        model_resource: RdbModelResource { action_resource: action0(), ..Default::default() },
        flat_resource: RdbFlatResource { next_object_offset: -1, ..Default::default() },
        light_resource: RdbLightResource::default(),
    }
}

fn object(kind: u8, position: usize, index: usize, xyz: [i32; 3], resources: RdbResources) -> RdbObject {
    RdbObject {
        position,
        next: -1,
        previous: -1,
        index,
        x_pos: xyz[0],
        y_pos: xyz[1],
        z_pos: xyz[2],
        object_type: kind,
        resource_offset: 0,
        resources,
    }
}

fn reference(id: u32) -> RdbModelReference {
    RdbModelReference { model_id: id.to_string(), model_id_num: id, description: "ARN".into() }
}

/// arenaFloorBlock: the made block of `kind`, the bout's `banners` hung (headers zero: only the model list and the
/// one root's objects are read).
pub fn arena_floor_block(kind: Arrive, block: &Value, banners: Option<Banners>) -> RdbBlock {
    let rmb = &block["RmbBlock"];
    let mut refs: Vec<RdbModelReference> = Vec::new();
    let mut objects: Vec<RdbObject> = Vec::new();
    let mut pos = 1;
    for o in rmb["Misc3dObjectRecords"].as_array().unwrap() {
        let id = hanging_model(o, banners, block);
        if id == 43600 {
            continue;
        }
        let mi = refs.iter().position(|r| r.model_id_num == id).unwrap_or_else(|| {
            refs.push(reference(id));
            refs.len() - 1
        });
        let mut r = res();
        r.model_resource.x_rotation = n(&o["XRotation"]) as i32;
        r.model_resource.y_rotation = n(&o["YRotation"]) as i32;
        r.model_resource.z_rotation = n(&o["ZRotation"]) as i32;
        r.model_resource.model_index = mi as u16;
        let xyz = [n(&o["XPos"]) as i32, (n(&o["YPos"]) - PROPS_Y) as i32, (n(&o["ZPos"]) + RMB_SIDE) as i32];
        objects.push(object(0x01, pos, objects.len(), xyz, r));
        pos += 1;
    }
    for f in rmb["MiscFlatObjectRecords"].as_array().unwrap() {
        let (archive, record) = (n(&f["TextureArchive"]) as u32, n(&f["TextureRecord"]) as u32);
        if archive != 210 {
            continue;
        }
        let base = (-n(&f["YPos"]) + FLATS_Y) * GLOBAL_SCALE;
        let centre = base + flat_half_h(archive, record);
        let y = round(-centre / GLOBAL_SCALE) as i32;
        let (x, z) = (n(&f["XPos"]) as i32, (n(&f["ZPos"]) + RMB_SIDE) as i32);
        let mut r = res();
        r.flat_resource.texture_archive = 210;
        r.flat_resource.texture_record = record as u16;
        objects.push(object(0x03, pos, objects.len(), [x, y, z], r));
        pos += 1;
        let mut r = res();
        r.light_resource.radius = flat_light_r(archive, record);
        objects.push(object(0x02, pos, objects.len(), [x, y - 20, z], r));
        pos += 1;
    }
    let (at, _) = arrive(kind);
    let m = floor_point(at[0], at[1], at[2] + 0.4, floor_centre(block));
    let mut r = res();
    r.flat_resource.texture_archive = 199;
    r.flat_resource.texture_record = 10;
    let xyz =
        [round(m[0] / GLOBAL_SCALE) as i32, round(-m[1] / GLOBAL_SCALE) as i32, round(m[2] / GLOBAL_SCALE) as i32];
    objects.push(object(0x03, pos, objects.len(), xyz, r));
    pos += 1;
    refs.push(reference(ARENA_GROUND_MODEL));
    let mut r = res();
    r.model_resource.model_index = (refs.len() - 1) as u16;
    objects.push(object(0x01, pos, objects.len(), [0, -GROUND_Y as i32, 0], r));
    RdbBlock {
        position: 0,
        header: RdbBlockHeader { unknown1: 0, width: 1, height: 1, object_root_offset: 0, unknown2: 0 },
        model_reference_list: refs,
        model_data_list: Vec::new(),
        object_header: RdbObjectHeader {
            unknown_offset: 0,
            unknown1: 0,
            unknown2: 0,
            unknown3: 0,
            length: 0,
            unknown4: Vec::new(),
            dagr: String::new(),
            unknown5: Vec::new(),
        },
        unknown_object_list: Vec::new(),
        object_root_list: vec![RdbObjectRoot { root_offset: 0, rdb_objects: Some(objects) }],
    }
}

/// A ground tile of the cell: its picture's record, and its lay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub record: u32,
    pub rotated: bool,
    pub flipped: bool,
}

/// The terrain shader's four lays of a tile (t = rotated + 2 x flipped).
fn lay(k: usize, s: f64, t: f64) -> [f64; 2] {
    match k {
        0 => [s, t],
        1 => [t, 1.0 - s],
        2 => [1.0 - s, 1.0 - t],
        _ => [1.0 - t, s],
    }
}

/// arenaGroundModel: the cell's 16 x 16 paving at the city's ground (one sub-mesh a picture), and after
/// `colliderOnlyFrom` (the second answer) the walls of the gate's mouth and the cell's edge, never drawn.
pub fn arena_ground_model(tiles: &[Tile], c: [f64; 3]) -> (ModelMesh, usize) {
    let s_side = RMB_SIDE * GLOBAL_SCALE;
    let tw = s_side / 16.0;
    let (mut pos, mut nor, mut uv) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
    let mut by_record: Vec<(u32, Vec<u32>)> = Vec::new();
    for ty in 0..16 {
        for tx in 0..16 {
            let tile = tiles[(15 - ty) * 16 + tx];
            let k = usize::from(tile.rotated) + if tile.flipped { 2 } else { 0 };
            let base = (pos.len() / 3) as u32;
            for (s, t) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                let [u, v] = lay(k, s, t);
                pos.extend([(tx as f64 + s) * tw, 0.0, (ty as f64 + t) * tw]);
                nor.extend([0.0, 1.0, 0.0]);
                uv.extend([u, v - 1.0]);
            }
            let list = match by_record.iter_mut().position(|g| g.0 == tile.record) {
                Some(i) => &mut by_record[i].1,
                None => {
                    by_record.push((tile.record, Vec::new()));
                    &mut by_record.last_mut().unwrap().1
                }
            };
            list.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }
    let mut m = ModelMesh::default();
    for (record, list) in &by_record {
        m.draws.push(SubMeshDraw {
            archive: ARENA_GROUND_ARCHIVE,
            record: *record,
            start_index: m.indices.len() as u32,
            index_count: list.len() as u32,
        });
        m.indices.extend_from_slice(list);
    }
    let collider_only_from = m.indices.len();
    let mut wall = |a: [f64; 2], b: [f64; 2], h: f64| {
        let base = (pos.len() / 3) as u32;
        for (x, z, y) in [(a[0], a[1], -1.0), (b[0], b[1], -1.0), (b[0], b[1], h), (a[0], a[1], h)] {
            pos.extend([x, y, z]);
            nor.extend([0.0, 1.0, 0.0]);
            uv.extend([0.0, 0.0]);
        }
        m.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    let (gx0, gx1, gz) = GATE_MOUTH;
    wall([c[0] + gx0 - 3.0, c[2] + gz], [c[0] + gx1 + 3.0, c[2] + gz], 12.0);
    wall([0.0, 0.0], [s_side, 0.0], 40.0);
    wall([s_side, 0.0], [s_side, s_side], 40.0);
    wall([s_side, s_side], [0.0, s_side], 40.0);
    wall([0.0, s_side], [0.0, 0.0], 40.0);
    m.positions = pos.iter().map(|&x| x as f32).collect();
    m.normals = nor.iter().map(|&x| x as f32).collect();
    m.uvs = uv.iter().map(|&x| x as f32).collect();
    (m, collider_only_from)
}

/// An exit door of the floor: its matrix (column-major, a translation), its box and the way it faces.
#[derive(Clone, Debug, PartialEq)]
pub struct ExitDoor {
    pub matrix: [f64; 16],
    pub centre: [f64; 3],
    pub size: [f64; 3],
    pub normal: [f64; 3],
}

/// arenaExitDoors: the ways out (the sand's north gate, the terrace's south stair, the gate passage's mouth).
pub fn arena_exit_doors(c: [f64; 3]) -> Vec<ExitDoor> {
    let (gx0, gx1, gz) = GATE_MOUTH;
    let ways = [
        ([0.0, 18.6, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -23.4, TERRACE_UP], [0.0, 0.0, 1.0]),
        ([(gx0 + gx1) / 2.0, gz - 0.5, city_ground_up()], [0.0, 0.0, -1.0]),
    ];
    ways.iter()
        .map(|(at, normal)| {
            let [x, y, z] = floor_point(at[0], at[1], at[2], c);
            ExitDoor {
                matrix: [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., x, y, z, 1.],
                centre: [0.0, ARENA_EXIT_H / 2.0, 0.0],
                size: [ARENA_EXIT_W, ARENA_EXIT_H, 1.0],
                normal: *normal,
            }
        })
        .collect()
}

/// A spectator's seat: where (the floor's frame, y over the sand) and whether it is one of the best.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub best: bool,
}

/// crowdSeats: seats on rings a body apart where the ground (`height_at`, None or non-finite: nothing) stands
/// SEAT_UP_MIN to SEAT_UP_MAX over the sand, level a stride wide.
pub fn crowd_seats(height_at: impl Fn(f64, f64) -> Option<f64>, step: f64) -> Vec<Seat> {
    let h_at = |x, z| height_at(x, z).filter(|h| h.is_finite());
    let footing = |x: f64, z: f64, a: f64, h: f64| {
        let (c, s) = (cos(a) * SEAT_FOOT_M, sin(a) * SEAT_FOOT_M);
        [(c, s), (-c, -s), (-s, c), (s, -c)]
            .iter()
            .all(|&(dx, dz)| h_at(x + dx, z + dz).is_some_and(|g| (g - h).abs() <= SEAT_LEVEL_M))
    };
    let mut out = Vec::new();
    let mut r = SEAT_R_MIN;
    while r <= SEAT_R_MAX {
        let n = 8.0f64.max(((2.0 * PI * r) / step).floor()) as usize;
        for i in 0..n {
            let a = (i as f64 / n as f64) * PI * 2.0 + r * 0.37;
            let (x, z) = (cos(a) * r, sin(a) * r);
            let Some(h) = h_at(x, z) else { continue };
            if !(SEAT_UP_MIN..=SEAT_UP_MAX).contains(&h) || !footing(x, z, a, h) {
                continue;
            }
            out.push(Seat { x, y: h, z, best: sin(a).abs() > 0.86 && r < SEAT_R_MIN + 6.0 });
        }
        r += step;
    }
    out
}

/// pickSeats: `n` of the seats by the seed's die (a Fisher-Yates shuffle, then the first n).
pub fn pick_seats(seats: &[Seat], n: usize, mut rng: impl FnMut() -> f64) -> Vec<Seat> {
    let mut a = seats.to_vec();
    for i in (1..a.len()).rev() {
        let j = (rng() * (i + 1) as f64).floor() as usize;
        a.swap(i, j);
    }
    a.truncate(n.min(a.len()));
    a
}
