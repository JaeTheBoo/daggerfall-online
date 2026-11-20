//! The port's own blocks past the Bay: the capitals' landmark blocks, the Imperial City's cells, a walled town's wall
//! carrier (TESW*) and the open cell (TESAOPEN), none of them in BLOCKS.BSA. Their models are procedural meshes and
//! their pictures are painted: `crate::makers` makes them natively, and [`own_for`] gathers a grid's share.
//! `conformance/assets/placesown.mjs` bakes the JS's own answer (the block records the world-data door serves, the
//! custom models' arrays, the painted texels) to `own.json` + `own.bin` beside the places bake: the conformance
//! reference the makers are held to in the tests; the client never reads it. [`OwnBake`] reads it back: each block
//! into an `RmbBlock` (laid by `rmb::layout_rmb_block` like any block), each model into a `ModelMesh`, each picture
//! into a texture.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use dfo_assets::blocks::{
    RmbBlock, RmbBlock3dObjectRecord, RmbBlockData, RmbBlockFlatObjectRecord, RmbBlockHeader, RmbFldHeader,
    RmbGroundData, RmbGroundScenery, RmbGroundTile, RmbSubRecord,
};
use dfo_render::TexKey;
use serde_json::Value;

use crate::build::SceneTexture;
use crate::mesh::{ModelMesh, SubMeshDraw};

/// The bake's shape version (placesown.mjs VERSION).
pub const OWN_VERSION: u64 = 1;

/// The bake's index: $DFO_OWN, else `own.json` beside the places bake (`crate::places::default_path`).
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("DFO_OWN") {
        return PathBuf::from(p);
    }
    crate::places::default_path().with_file_name("own.json")
}

/// A baked place: its pixel and its grid of block names (row-major, row 0 the south), as the JS synthesizes it.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnPlace {
    pub px: i32,
    pub py: i32,
    pub width: usize,
    pub height: usize,
    pub block_names: Vec<String>,
}

/// The JS's own blocks, models and pictures, read back.
#[derive(Clone, Debug, Default)]
pub struct OwnBake {
    pub places: Vec<OwnPlace>,
    pub blocks: HashMap<String, RmbBlock>,
    pub models: HashMap<u32, ModelMesh>,
    /// The models the hosts never swap the climate's pictures on (src/world/customModels.js isClimateFreeModel).
    pub climate_free: HashSet<u32>,
    pub textures: HashMap<TexKey, SceneTexture>,
}

impl OwnBake {
    /// The bake at `default_path()`.
    pub fn load_default() -> Result<Self, String> {
        Self::load(&default_path())
    }

    /// Reads `path` (the JSON index) and its `.bin` beside it.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let bin_path = path.with_extension("bin");
        let bin = std::fs::read(&bin_path).map_err(|e| format!("{}: {e}", bin_path.display()))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if v["version"].as_u64() != Some(OWN_VERSION) {
            return Err(format!("{}: bake version is not {OWN_VERSION}", path.display()));
        }
        let mut bake = OwnBake::default();
        for p in v["places"].as_array().into_iter().flatten() {
            bake.places.push(OwnPlace {
                px: int(p, "px") as i32,
                py: int(p, "py") as i32,
                width: int(p, "width") as usize,
                height: int(p, "height") as usize,
                block_names: p["blockNames"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|n| n.as_str().unwrap_or("").to_string())
                    .collect(),
            });
        }
        for (name, b) in v["blocks"].as_object().into_iter().flatten() {
            bake.blocks.insert(name.clone(), rmb_from_json(b));
        }
        let slice = |r: &Value| -> Result<&[u8], String> {
            let (at, len) = (r[0].as_u64().unwrap_or(0) as usize, r[1].as_u64().unwrap_or(0) as usize);
            bin.get(at..at + len).ok_or_else(|| "own.bin is shorter than its index".to_string())
        };
        let f32s = |b: &[u8]| b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        for (id, m) in v["models"].as_object().into_iter().flatten() {
            let id: u32 = id.parse().map_err(|_| format!("model id {id}"))?;
            let draws = m["subMeshes"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| SubMeshDraw {
                    archive: s[0].as_u64().unwrap_or(0) as u32,
                    record: s[1].as_u64().unwrap_or(0) as u32,
                    start_index: s[2].as_u64().unwrap_or(0) as u32,
                    index_count: s[3].as_u64().unwrap_or(0) as u32 * 3, // primitiveCount: triangles
                })
                .collect();
            let indices =
                slice(&m["indices"])?.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            bake.models.insert(
                id,
                ModelMesh {
                    positions: f32s(slice(&m["positions"])?),
                    normals: f32s(slice(&m["normals"])?),
                    uvs: f32s(slice(&m["uvs"])?),
                    indices,
                    draws,
                },
            );
            if m["climateFree"].as_bool() == Some(true) {
                bake.climate_free.insert(id);
            }
        }
        for (key, t) in v["textures"].as_object().into_iter().flatten() {
            let (a, r) = key.split_once('_').ok_or_else(|| format!("texture key {key}"))?;
            let key = TexKey::new(a.parse().map_err(|_| key.clone())?, r.parse().map_err(|_| key.clone())?, 0);
            let texture = SceneTexture {
                key,
                width: int(t, "width") as u32,
                height: int(t, "height") as u32,
                rgba: slice(&t["rgba"])?.to_vec(),
            };
            bake.textures.insert(key, texture);
        }
        Ok(bake)
    }
}

fn int(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}

fn list<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    v[k].as_array().into_iter().flatten()
}

fn object3d(o: &Value) -> RmbBlock3dObjectRecord {
    RmbBlock3dObjectRecord {
        object_id1: int(o, "objectId1") as i16,
        object_id2: int(o, "objectId2") as u8,
        model_id: o["modelId"].as_str().unwrap_or("").to_string(),
        model_id_num: int(o, "modelIdNum") as i32,
        object_type: int(o, "objectType") as u8,
        unknown1: int(o, "unknown1") as u32,
        unknown2: int(o, "unknown2") as u32,
        unknown3: int(o, "unknown3") as u32,
        x_pos1: int(o, "xPos1") as i32,
        y_pos1: int(o, "yPos1") as i32,
        z_pos1: int(o, "zPos1") as i32,
        x_pos: int(o, "xPos") as i32,
        y_pos: int(o, "yPos") as i32,
        z_pos: int(o, "zPos") as i32,
        null_value2: int(o, "nullValue2") as u32,
        x_rotation: int(o, "xRotation") as i32,
        y_rotation: int(o, "yRotation") as i16,
        z_rotation: int(o, "zRotation") as i32,
        unknown4: int(o, "unknown4") as u16,
        unknown5: int(o, "unknown5") as u32,
    }
}

fn flat(o: &Value) -> RmbBlockFlatObjectRecord {
    RmbBlockFlatObjectRecord {
        position: int(o, "position") as usize,
        x_pos: int(o, "xPos") as i32,
        y_pos: int(o, "yPos") as i32,
        z_pos: int(o, "zPos") as i32,
        texture_bitfield: int(o, "textureBitfield") as u16,
        texture_archive: int(o, "textureArchive") as u16,
        texture_record: int(o, "textureRecord") as u16,
        faction_id: int(o, "factionID") as i16,
        flags: int(o, "flags") as u8,
    }
}

/// The outside of a building record: its models and flats (what the exterior lays; the rest is left empty).
fn block_data(o: &Value) -> RmbBlockData {
    RmbBlockData {
        header: RmbBlockHeader {
            position: 0,
            num3d_object_records: 0,
            num_flat_object_records: 0,
            num_section3_records: 0,
            num_people_records: 0,
            num_door_records: 0,
            unknown1: 0,
            unknown2: 0,
            unknown3: 0,
            unknown4: 0,
            unknown5: 0,
            unknown6: 0,
        },
        block3d_object_records: list(o, "block3dObjectRecords").map(object3d).collect(),
        block_flat_object_records: list(o, "blockFlatObjectRecords").map(flat).collect(),
        block_section3_records: Vec::new(),
        block_people_records: list(o, "blockPeopleRecords").map(flat).collect(),
        block_door_records: Vec::new(),
    }
}

/// A served block's `rmbBlock` (the JS's decoded shape, camelCase) as the crate's `RmbBlock`: everything the exterior's
/// layout reads (records' places, models, flats, ground, automap); headers' counts and the interiors' sections are not.
pub fn rmb_from_json(b: &Value) -> RmbBlock {
    let h = &b["fldHeader"];
    let g = &h["groundData"];
    RmbBlock {
        fld_header: RmbFldHeader {
            num_block_data_records: int(h, "numBlockDataRecords") as u8,
            num_misc3d_object_records: int(h, "numMisc3dObjectRecords") as u8,
            num_misc_flat_object_records: int(h, "numMiscFlatObjectRecords") as u8,
            block_positions: Vec::new(),
            building_data_list: Vec::new(),
            section2_unknown_data: Vec::new(),
            block_data_sizes: Vec::new(),
            ground_data: RmbGroundData {
                header: Vec::new(),
                ground_tiles: list(g, "groundTiles")
                    .map(|col| {
                        col.as_array()
                            .into_iter()
                            .flatten()
                            .map(|t| RmbGroundTile {
                                tile_bitfield: int(t, "tileBitfield") as u8,
                                texture_record: int(t, "textureRecord") as u8,
                                is_rotated: t["isRotated"].as_bool().unwrap_or(false),
                                is_flipped: t["isFlipped"].as_bool().unwrap_or(false),
                            })
                            .collect()
                    })
                    .collect(),
                ground_scenery: list(g, "groundScenery")
                    .map(|col| {
                        col.as_array()
                            .into_iter()
                            .flatten()
                            .map(|t| RmbGroundScenery {
                                tile_bitfield: int(t, "tileBitfield") as u8,
                                unknown1: int(t, "unknown1") as u8,
                                texture_record: int(t, "textureRecord") as i32,
                            })
                            .collect()
                    })
                    .collect(),
            },
            auto_map_data: list(h, "autoMapData").map(|x| x.as_u64().unwrap_or(0) as u8).collect(),
            name: h["name"].as_str().unwrap_or("").to_string(),
            other_names: Vec::new(),
        },
        sub_records: list(b, "subRecords")
            .map(|s| RmbSubRecord {
                x_pos: int(s, "xPos") as i32,
                z_pos: int(s, "zPos") as i32,
                y_rotation: int(s, "yRotation") as i32,
                exterior: block_data(&s["exterior"]),
                interior: block_data(&Value::Null),
            })
            .collect(),
        misc3d_object_records: list(b, "misc3dObjectRecords").map(object3d).collect(),
        misc_flat_object_records: list(b, "miscFlatObjectRecords").map(flat).collect(),
    }
}

/// THE OWN BLOCKS OF A GRID (`names`, its block names), made natively (`crate::makers`): each block a native maker
/// answers, every own model those blocks stand and, where any model stands, every painted picture. A name no maker
/// answers stands nothing.
pub fn own_for(names: &[String]) -> OwnBake {
    use crate::makers;
    let mut own = OwnBake::default();
    for name in names {
        if own.blocks.contains_key(name) {
            continue;
        }
        if let Some(b) = makers::own_block(name) {
            own.blocks.insert(name.clone(), b);
        }
    }
    if own.blocks.is_empty() {
        return own;
    }
    let ids: HashSet<u32> = own
        .blocks
        .values()
        .flat_map(|b| {
            let subs = b.sub_records.iter().flat_map(|s| s.exterior.block3d_object_records.iter());
            subs.chain(b.misc3d_object_records.iter()).map(|o| o.model_id_num as u32).collect::<Vec<_>>()
        })
        .collect();
    for id in ids {
        if let Some(m) = makers::own_model(id) {
            own.models.insert(id, m.into_mesh());
            own.climate_free.insert(id);
        }
    }
    if !own.models.is_empty() {
        own.textures = painted().clone();
    }
    own
}

/// Every painted picture (capital and urban), painted once: they depend on nothing a grid holds.
fn painted() -> &'static HashMap<TexKey, SceneTexture> {
    static PAINTED: std::sync::OnceLock<HashMap<TexKey, SceneTexture>> = std::sync::OnceLock::new();
    PAINTED.get_or_init(|| {
        use crate::makers::paint;
        let mut out = HashMap::new();
        for (archive, set) in
            [(paint::CAPITAL_ARCHIVE, paint::capital_art()), (paint::URBAN_ARCHIVE, paint::urban_pictures())]
        {
            for (record, p) in set {
                let key = TexKey::new(archive as u16, record as u16, 0);
                out.insert(key, SceneTexture { key, width: p.width, height: p.height, rgba: p.bottom_up() });
            }
        }
        out
    })
}
