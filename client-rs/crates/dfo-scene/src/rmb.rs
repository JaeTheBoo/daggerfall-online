//! An RMB town block laid out as the JS lays it out (DFU's RMBLayout.cs):
//! - models: `src/world/rmbLayout.js` `layoutRmbBlock` (each subrecord's buildings, then the misc models; the classic
//!   skin, so no windmills), `miscModelMatrix`, `modelScaleVector` (classic records carry no scale: 1);
//! - ground: `buildGroundTilemap`, over the tiles as `src/formats/blocksFile.js` `getBlock` serves them, puddles dried
//!   (`src/world/puddleDry.js` `dryPuddles`);
//! - flats: `src/world/rmbFlats.js` `collectBlockFlats` (misc flats, subrecord flats, ground scenery, with
//!   `heldFootprints` / `sceneryUnderRoof` and `src/ui/town/townQuarters.js` `quarterOf`), less the editor flats
//!   `src/scenes/exterior.js` never draws. Its crop fields (`src/world/flatFields.js`) are a mod's: no classic model sows one.

use dfo_assets::blocks::{RmbBlock, RmbBlock3dObjectRecord, RmbGroundTile, RMB_DIMENSION, ROTATION_DIVISOR};

use crate::mat::{multiply, trs, Mat4};
use crate::rdb::{Flat, Placed};
use crate::GLOBAL_SCALE;

/// RMBLayout.propsOffsetY: a misc model stands this far (native units) under its record.
const PROPS_OFFSET_Y: f64 = -4.0;
/// RMBLayout.blockFlatsOffsetY.
const BLOCK_FLATS_OFFSET_Y: f64 = -6.0;
/// RMBLayout.natureFlatsOffsetY.
const NATURE_FLATS_OFFSET_Y: f64 = -2.0;
const EDITOR_FLATS_ARCHIVE: u16 = 199;
const NATURE_ARCHIVES: std::ops::RangeInclusive<u16> = 500..=511;
/// A ground record at or past this is a random marker, drawn as grass (MeshReader.cs:487).
pub const GROUND_RECORD_LIMIT: u8 = 56;
pub const GROUND_TILE_DIM: usize = 16;
/// RMBLayout.GroundOffset: the ground plane sits this far (native units) under 0.
pub const GROUND_OFFSET: f64 = -1.0;

/// A ground tile as the tilemap draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroundTile {
    pub record: u8,
    pub rotated: bool,
    pub flipped: bool,
}

/// What a scene draws of one RMB block, block-local.
#[derive(Clone, Debug, PartialEq)]
pub struct RmbLayout {
    pub models: Vec<Placed>,
    /// `[y][x]`, y = 0 the block's south row (the JS's `groundTiles`).
    pub ground: Vec<[GroundTile; GROUND_TILE_DIM]>,
    pub flats: Vec<Flat>,
    /// The street's people (RMBLayout's StaticNPCs: a flat with a faction), out of `flats`, block-local feet.
    pub people: Vec<StreetPerson>,
}

/// One of a block's street people: the flat RMBLayout stands as a StaticNPC (a non-zero FactionID), its feet
/// block-local as the flat's billboard stands, and the record's own fields its identity reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StreetPerson {
    pub archive: u16,
    pub record: u16,
    pub pos: [f64; 3],
    pub faction_id: i16,
    pub flags: u8,
    pub position: u32,
    pub raw: [i32; 3],
}

/// miscModelMatrix: a misc model's matrix where its block stands it.
pub fn misc_model_matrix(obj: &RmbBlock3dObjectRecord) -> Mat4 {
    object_matrix(obj, PROPS_OFFSET_Y, RMB_DIMENSION as f64)
}

fn object_matrix(obj: &RmbBlock3dObjectRecord, y_offset: f64, z_offset: f64) -> Mat4 {
    trs(
        [
            obj.x_pos as f64 * GLOBAL_SCALE,
            (-(obj.y_pos as f64) + y_offset) * GLOBAL_SCALE,
            (obj.z_pos as f64 + z_offset) * GLOBAL_SCALE,
        ],
        -(obj.x_rotation as f64) / ROTATION_DIVISOR,
        -(obj.y_rotation as f64) / ROTATION_DIVISOR,
        -(obj.z_rotation as f64) / ROTATION_DIVISOR,
        [1.0; 3],
    )
}

/// The block laid out for a climate whose flora is `nature_archive`.
pub fn layout_rmb_block(rmb: &RmbBlock, nature_archive: u16) -> RmbLayout {
    let mut models = Vec::new();
    for sub in &rmb.sub_records {
        let sub_matrix = trs(
            [sub.x_pos as f64 * GLOBAL_SCALE, 0.0, (RMB_DIMENSION - sub.z_pos) as f64 * GLOBAL_SCALE],
            0.0,
            -(sub.y_rotation as f64) / ROTATION_DIVISOR,
            0.0,
            [1.0; 3],
        );
        for obj in &sub.exterior.block3d_object_records {
            models.push(Placed {
                model_id: obj.model_id_num as u32,
                matrix: multiply(&sub_matrix, &object_matrix(obj, 0.0, 0.0)),
            });
        }
    }
    for obj in &rmb.misc3d_object_records {
        models.push(Placed {
            model_id: obj.model_id_num as u32,
            matrix: object_matrix(obj, PROPS_OFFSET_Y, RMB_DIMENSION as f64),
        });
    }
    let mut tiles = rmb.fld_header.ground_data.ground_tiles.clone();
    dry_puddles(&mut tiles);
    let (flats, people) = block_flats(rmb, nature_archive);
    RmbLayout { models, ground: ground_tilemap(&tiles), flats, people }
}

/// The block's building doors (src/scenes/exterior.js's `buildingDoors`, block-local): every door face of each subrecord's
/// exterior models, each naming its subrecord, whose interior it opens (`crate::interior`). `doors_of` answers a
/// model's door faces.
pub fn building_doors(
    rmb: &RmbBlock,
    block_index: usize,
    mut doors_of: impl FnMut(u32) -> Vec<crate::mesh::ModelDoor>,
) -> Vec<crate::doors::StaticDoor> {
    let mut out = Vec::new();
    for (record_index, sub) in rmb.sub_records.iter().enumerate() {
        let sub_matrix = trs(
            [sub.x_pos as f64 * GLOBAL_SCALE, 0.0, (RMB_DIMENSION - sub.z_pos) as f64 * GLOBAL_SCALE],
            0.0,
            -(sub.y_rotation as f64) / ROTATION_DIVISOR,
            0.0,
            [1.0; 3],
        );
        for obj in &sub.exterior.block3d_object_records {
            let matrix = multiply(&sub_matrix, &object_matrix(obj, 0.0, 0.0));
            out.extend(crate::doors::static_doors(
                &doors_of(obj.model_id_num as u32),
                block_index,
                record_index,
                &matrix,
            ));
        }
    }
    out
}

/// buildGroundTilemap: `tiles[x][15 - y]`, a random marker reset to grass (record 2).
pub fn ground_tilemap(tiles: &[Vec<RmbGroundTile>]) -> Vec<[GroundTile; GROUND_TILE_DIM]> {
    let grass = GroundTile { record: 2, rotated: false, flipped: false };
    (0..GROUND_TILE_DIM)
        .map(|y| {
            std::array::from_fn(|x| match tiles.get(x).and_then(|c| c.get(GROUND_TILE_DIM - 1 - y)) {
                Some(t) if t.texture_record < GROUND_RECORD_LIMIT => {
                    GroundTile { record: t.texture_record, rotated: t.is_rotated, flipped: t.is_flipped }
                }
                _ => grass,
            })
        })
        .collect()
}

/// The ground records whose tile holds water (src/world/puddleDry.js `groundTileWet`, over `waterCorners`' table).
const WET_RECORDS: [u8; 29] =
    [0, 4, 5, 6, 7, 8, 9, 19, 20, 21, 22, 23, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 40, 41, 43, 44, 48, 49, 50];
/// The shallow-water art (src/world/puddleMask.js PUDDLE_RECORDS).
const PUDDLE_RECORDS: [u8; 7] = [8, 9, 23, 33, 34, 35, 36];

fn tile_wet(t: &RmbGroundTile) -> bool {
    t.texture_record < GROUND_RECORD_LIMIT && WET_RECORDS.contains(&(t.tile_bitfield & 0x3f))
}

/// dryPuddles: every patch of wet tiles that is one puddle tile, or all puddle art, takes the ground most of its dry
/// neighbours wear (first seen wins a tie); the choices are made first and written after.
pub fn dry_puddles(tiles: &mut [Vec<RmbGroundTile>]) {
    const DIM: i32 = GROUND_TILE_DIM as i32;
    if tiles.len() != GROUND_TILE_DIM {
        return;
    }
    let at = |tiles: &[Vec<RmbGroundTile>], x: i32, y: i32| {
        if (0..DIM).contains(&x) && (0..DIM).contains(&y) {
            tiles[x as usize].get(y as usize).copied()
        } else {
            None
        }
    };
    let wet = |tiles: &[Vec<RmbGroundTile>], x, y| at(tiles, x, y).is_some_and(|t| tile_wet(&t));
    let mut seen = [false; GROUND_TILE_DIM * GROUND_TILE_DIM];
    let mut plan = Vec::new();
    for x in 0..DIM {
        for y in 0..DIM {
            if seen[(x * DIM + y) as usize] || !wet(tiles, x, y) {
                continue;
            }
            let (mut patch, mut stack) = (Vec::new(), vec![(x, y)]);
            seen[(x * DIM + y) as usize] = true;
            while let Some((cx, cy)) = stack.pop() {
                patch.push((cx, cy));
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if wet(tiles, nx, ny) && !seen[(nx * DIM + ny) as usize] {
                        seen[(nx * DIM + ny) as usize] = true;
                        stack.push((nx, ny));
                    }
                }
            }
            let all_puddle = patch
                .iter()
                .all(|&(px, py)| at(tiles, px, py).is_some_and(|t| PUDDLE_RECORDS.contains(&t.texture_record)));
            if patch.len() > 1 && !all_puddle {
                continue;
            }
            for &(px, py) in &patch {
                // Counted in first-seen order, so the first of equal counts wins, as the JS Map's walk does.
                let mut count: Vec<(u8, u32)> = Vec::new();
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let Some(n) = at(tiles, px + dx, py + dy) else { continue };
                    if n.texture_record >= GROUND_RECORD_LIMIT || tile_wet(&n) {
                        continue;
                    }
                    match count.iter_mut().find(|(b, _)| *b == n.tile_bitfield) {
                        Some((_, c)) => *c += 1,
                        None => count.push((n.tile_bitfield, 1)),
                    }
                }
                let mut best = None;
                let mut most = 0;
                for &(bits, n) in &count {
                    if n > most {
                        (most, best) = (n, Some(bits));
                    }
                }
                if let Some(bits) = best {
                    plan.push((px as usize, py as usize, bits));
                }
            }
        }
    }
    for (x, y, bits) in plan {
        let t = &mut tiles[x][y];
        t.tile_bitfield = bits;
        t.texture_record = bits & 0x3f;
        t.is_rotated = bits & 0x40 != 0;
        t.is_flipped = bits & 0x80 != 0;
    }
}

const AUTOMAP_SIDE: usize = 64;
const AUTOMAP_PER_TILE: usize = AUTOMAP_SIDE / 16;

/// src/ui/town/townQuarters.js `quarterOf(byte) !== null`: the automap bytes that are a building (temple, shop, tavern, house).
fn is_architecture(byte: u8) -> bool {
    (1..=24).contains(&byte)
}

/// heldFootprints: the automap's 4-connected building runs, and which of them a subrecord's origin stands in.
fn held_footprints(auto_map: &[u8], rmb: &RmbBlock) -> Option<(Vec<i32>, Vec<bool>)> {
    if auto_map.len() < AUTOMAP_SIDE * AUTOMAP_SIDE {
        return None;
    }
    let n = AUTOMAP_SIDE * AUTOMAP_SIDE;
    let mut run = vec![-1i32; n];
    let mut runs = 0;
    for i in 0..n {
        if run[i] >= 0 || !is_architecture(auto_map[i]) {
            continue;
        }
        let mut open = vec![i];
        run[i] = runs;
        while let Some(k) = open.pop() {
            let (r, c) = ((k / AUTOMAP_SIDE) as i32, (k % AUTOMAP_SIDE) as i32);
            for (rr, cc) in [(r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)] {
                if rr < 0 || cc < 0 || rr >= AUTOMAP_SIDE as i32 || cc >= AUTOMAP_SIDE as i32 {
                    continue;
                }
                let kk = rr as usize * AUTOMAP_SIDE + cc as usize;
                if run[kk] < 0 && is_architecture(auto_map[kk]) {
                    run[kk] = runs;
                    open.push(kk);
                }
            }
        }
        runs += 1;
    }
    let mut held = vec![false; runs as usize];
    for s in &rmb.sub_records {
        let (c, r) = (s.x_pos.div_euclid(64), s.z_pos.div_euclid(64));
        if (0..AUTOMAP_SIDE as i32).contains(&r) && (0..AUTOMAP_SIDE as i32).contains(&c) {
            let id = run[r as usize * AUTOMAP_SIDE + c as usize];
            if id >= 0 {
                held[id as usize] = true;
            }
        }
    }
    Some((run, held))
}

/// sceneryUnderRoof: a scenery cell whose foot is the shared corner of four building pixels of one held footprint.
fn scenery_under_roof(auto_map: &[u8], x: usize, y: usize, held: &Option<(Vec<i32>, Vec<bool>)>) -> bool {
    let Some((run, held)) = held else { return false };
    let col = AUTOMAP_PER_TILE * x;
    let row = AUTOMAP_SIDE as i64 - (AUTOMAP_PER_TILE * (y + 1)) as i64;
    if col < 1 || row < 1 || col >= AUTOMAP_SIDE || row >= AUTOMAP_SIDE as i64 {
        return false;
    }
    let row = row as usize;
    for r in [row - 1, row] {
        for c in [col - 1, col] {
            if !is_architecture(auto_map[r * AUTOMAP_SIDE + c]) {
                return false;
            }
        }
    }
    let id = run[row * AUTOMAP_SIDE + col];
    id >= 0 && held[id as usize]
}

/// collectBlockFlats less the editor flats: the flats the exterior draws, block-local, bottom-anchored.
fn block_flats(rmb: &RmbBlock, nature_archive: u16) -> (Vec<Flat>, Vec<StreetPerson>) {
    let mut flats = Vec::new();
    let mut people = Vec::new();
    // RMBLayout.cs AddMiscBlockFlats and AddExteriorBlockFlats: a flat with a non-zero FactionID is a StaticNPC; only a
    // person's picture (RDBLayout.NPCFlatArchives) leaves the billboards, so a lamp with a faction keeps its own
    let person = |obj: &dfo_assets::blocks::RmbBlockFlatObjectRecord, pos: [f64; 3]| StreetPerson {
        archive: obj.texture_archive,
        record: obj.texture_record,
        pos,
        faction_id: obj.faction_id,
        flags: obj.flags,
        position: obj.position as u32,
        raw: [obj.x_pos, obj.y_pos, obj.z_pos],
    };
    let flat_y = |y: i32| (-(y as f64) + BLOCK_FLATS_OFFSET_Y) * GLOBAL_SCALE;
    let flat_z = |z: i32| (z as f64 + RMB_DIMENSION as f64) * GLOBAL_SCALE;
    for obj in &rmb.misc_flat_object_records {
        if obj.texture_archive == EDITOR_FLATS_ARCHIVE {
            continue;
        }
        let pos = [obj.x_pos as f64 * GLOBAL_SCALE, flat_y(obj.y_pos), flat_z(obj.z_pos)];
        if obj.faction_id != 0 && crate::castles::is_npc_flat(obj.texture_archive) {
            people.push(person(obj, pos));
            continue;
        }
        flats.push(Flat { archive: obj.texture_archive, record: obj.texture_record, pos });
    }
    for sub in &rmb.sub_records {
        let (sub_x, sub_z) = (sub.x_pos as f64 * GLOBAL_SCALE, -(sub.z_pos as f64) * GLOBAL_SCALE);
        for obj in &sub.exterior.block_flat_object_records {
            if obj.texture_archive == EDITOR_FLATS_ARCHIVE {
                continue;
            }
            if obj.faction_id != 0 && crate::castles::is_npc_flat(obj.texture_archive) {
                let pos = [obj.x_pos as f64 * GLOBAL_SCALE + sub_x, flat_y(obj.y_pos), flat_z(obj.z_pos) + sub_z];
                people.push(person(obj, pos));
                continue;
            }
            let mut archive = obj.texture_archive;
            let mut z = flat_z(obj.z_pos) + sub_z;
            if NATURE_ARCHIVES.contains(&archive) {
                archive = nature_archive;
                // Verbatim DFU: the nature flat's z is natureFlatsOffsetY, unscaled.
                z = NATURE_FLATS_OFFSET_Y;
            }
            flats.push(Flat {
                archive,
                record: obj.texture_record,
                pos: [obj.x_pos as f64 * GLOBAL_SCALE + sub_x, flat_y(obj.y_pos), z],
            });
        }
    }
    let scenery = &rmb.fld_header.ground_data.ground_scenery;
    let auto_map = &rmb.fld_header.auto_map_data;
    let held = held_footprints(auto_map, rmb);
    for y in 0..GROUND_TILE_DIM {
        for x in 0..GROUND_TILE_DIM {
            let Some(item) = scenery.get(x).and_then(|c| c.get(GROUND_TILE_DIM - 1 - y)) else { continue };
            if item.texture_record < 1 || scenery_under_roof(auto_map, x, y, &held) {
                continue;
            }
            flats.push(Flat {
                archive: nature_archive,
                record: item.texture_record as u16,
                pos: [
                    (x * 256) as f64 * GLOBAL_SCALE,
                    NATURE_FLATS_OFFSET_Y * GLOBAL_SCALE,
                    (y * 256 + 256) as f64 * GLOBAL_SCALE,
                ],
            });
        }
    }
    (flats, people)
}
