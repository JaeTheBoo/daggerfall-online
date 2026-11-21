//! A laid-out block (or a town of blocks) turned into dfo-render's [`SceneData`] and the textures it draws, read from
//! ARENA2. The scene hosts' part of the JS, ported for what a picture needs:
//! - `src/scenes/dataPipeline.js` `uploadRecord`: a model's texture is opaque (no cutout index), a flat's cuts out
//!   palette index 0; every TEXTURE record decodes with `ART_PAL.COL`, the palette every JS scene loads.
//! - `src/scenes/dungeonContext.js`: model textures through the dungeon's texture table; flats keep their archives,
//!   and an RDB flat's pivot is its centre, so its batch stands half the sprite's height lower; point lights from
//!   `collectDungeonLights`, each its range and the lantern colour.
//! - `src/scenes/exterior.js`: model textures through `applyClimate`; flats from `collectBlockFlats` on the block's
//!   origin (`src/world/locationLayout.js`: block (x, y) at (x, y) * RMB_SIDE); the ground's tiles from the climate's ground
//!   archive at `GROUND_OFFSET`, each tile's picture turned as the terrain shader turns it (src/render/renderer.js TERRAIN_FS ROT
//!   and TRANS: transform = rotate + 2 * flip).
//! - The size a flat draws is `src/world/rmbFlats.js` `scaledBillboardSize` over the record's own size and scale.
//!
//! - A whole dungeon (`crate::dungeon`): each block at its origin, models through the dungeon's own texture table
//!   (src/scenes/dungeonContext.js `applyTextureTable(archive, textureTable, climateBaseType)`), the doors RemoveOverlappingDoors
//!   took out not drawn (DFU's SetActive(false)), the camera at the start marker.
//! - An interior (`crate::interior`, `src/scenes/interiorContext.js`): models through `applyClimate` in summer (an
//!   interior's season is always summer), its action doors closed, flats standing on their points, a light on each
//!   light flat, the camera where `interiorLanding` stands the player, facing into the room.
//!
//! Departures, each named: one block of a dungeon draws DFU's default texture table and a lone town block draws in a
//! temperate climate (neither has a location to pick them); the season is summer; no texture emission (windows,
//! lit lanterns) and no animation frames past the first; the town's ground is its tiles alone, without the terrain
//! round it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::baseimage::get_color32;
use dfo_assets::blocks::{BlocksFile, RMB_DIMENSION, SCALE_DIVISOR};
use dfo_assets::maps::MapsFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_render::{BillboardBatch, MeshData, MeshDraw, SceneData, TexKey};

use crate::climate::{self, Season};
use crate::dungeon::{self, DungeonLayout, DungeonSite, DungeonSize};
use crate::interior::{self, InteriorModel, INTERIOR_AMBIENT, INTERIOR_AMBIENT_ONLY};
use crate::makers;
use crate::makers::paint::{CAPITAL_ARCHIVE, CAPITAL_CUT_RECORDS};
use crate::mat::Mat4;
use crate::mesh::{model_doors, model_mesh, ModelDoor, ModelMesh};
use crate::outline::wall_bay_city;
use crate::own::OwnBake;
use crate::places::{arena_place_id, place_at, PlacesBake, Stand, Templates, TownGrid};
use crate::rdb::{layout_rdb_block, Flat, Light, Placed};
use crate::rmb::{layout_rmb_block, GroundTile, RmbLayout, GROUND_OFFSET, GROUND_TILE_DIM};
use crate::GLOBAL_SCALE;

/// An RMB block's side in metres (src/world/locationLayout.js RMB_SIDE).
pub const RMB_SIDE: f64 = RMB_DIMENSION as f64 * GLOBAL_SCALE;
/// The player's eye over their feet (src/player/motor.js EYE_HEIGHT).
pub const EYE_HEIGHT: f64 = 1.7;
/// The dungeon's lantern colour (src/world/dungeon/dungeonLights.js DUNGEON_LIGHT_COLOR).
pub const DUNGEON_LIGHT_INTENSITY: f32 = 0.8;
const EDITOR_FLATS_ARCHIVE: u16 = 199;
const START_MARKER_RECORD: u16 = 10;

/// A texture to upload: RGBA8, rows bottom-up (the JS's layout).
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTexture {
    pub key: TexKey,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Inside a dungeon or out in a town: the scene's lighting follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Dungeon,
    Exterior,
}

/// What the app shows: the scene, its textures, where the camera starts, and the dungeon's lights.
#[derive(Clone, Debug)]
pub struct Built {
    pub scene: SceneData,
    pub textures: Vec<SceneTexture>,
    pub place: Place,
    /// Eye position, yaw and pitch (dfo-render's camera convention: yaw 0 looks down +z).
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// World-space point lights (a dungeon's or a room's; none outside).
    pub lights: Vec<Light>,
    /// The scene's ambient light: a dungeon's, a room's, or daylight's.
    pub ambient: [f32; 3],
    /// The meshes (indices into `scene.meshes`) that are a dungeon's action doors: their colliders are the JS's door
    /// buckets (dungeonContext.js isDoorBucket), which the automap's reveal looks past.
    pub door_meshes: Vec<usize>,
    /// Each placed model's mesh and its model id (a searcher's kinds, a graveyard's headstones).
    pub model_meshes: Vec<(usize, u32)>,
    /// A town's street people, kept out of `scene.billboards` (their own lane draws them), feet in the scene's frame.
    pub people: Vec<TownPerson>,
    /// The same people as billboards, for a town whose people no lane takes (a ring neighbour's).
    pub people_billboards: Vec<BillboardBatch>,
}

/// One of a town's street people and the grid cell of its block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TownPerson {
    pub person: crate::rmb::StreetPerson,
    pub cell: [usize; 2],
}

/// ARENA2 files by name, case-insensitively (the data ships upper case).
pub fn read_arena2(arena2: &Path, name: &str) -> Result<Vec<u8>, String> {
    let entries = std::fs::read_dir(arena2).map_err(|e| format!("{}: {e}", arena2.display()))?;
    let hit: Option<PathBuf> = entries
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|e| e.path());
    let hit = hit.ok_or_else(|| format!("ARENA2 has no {name}"))?;
    std::fs::read(&hit).map_err(|e| format!("{}: {e}", hit.display()))
}

/// The TEXTURE archives, read once each with the scene's palette.
struct Textures<'p> {
    arena2: &'p Path,
    palette: DfPalette,
    bytes: HashMap<u16, Option<Vec<u8>>>,
}

impl Textures<'_> {
    /// `f` over the archive's file, or `None` when ARENA2 has no such archive or it does not load.
    fn with<R>(&mut self, archive: u16, f: impl FnOnce(&TextureFile) -> R) -> Option<R> {
        let arena2 = self.arena2;
        let bytes = self.bytes.entry(archive).or_insert_with(|| read_arena2(arena2, &tex_name(archive as u32)).ok());
        let file = TextureFile::load(bytes.as_ref()?, &tex_name(archive as u32), Some(self.palette.clone())).ok()?;
        Some(f(&file))
    }

    /// The record's width and height, if it exists.
    fn size(&mut self, archive: u16, record: u16) -> Option<(i32, i32)> {
        self.with(archive, |t| ((record as i32) < t.record_count()).then(|| t.size(record as i32))).flatten()
    }

    fn billboard_size(&mut self, archive: u16, record: u16) -> Option<[f64; 2]> {
        self.with(archive, |t| billboard_size(t, record)).flatten()
    }

    /// The record's first frame as RGBA; `cutout` makes palette index 0 clear.
    fn decode(&mut self, key: TexKey, cutout: bool) -> Option<SceneTexture> {
        let rgba = self.with(key.archive, |t| {
            let bitmap = t.bitmap(key.record as i32, key.frame as i32).ok().flatten()?;
            get_color32(&bitmap, &t.palette, cutout.then_some(0), 0, None, 255).ok()
        })??;
        (rgba.width > 0 && rgba.height > 0).then_some(SceneTexture {
            key,
            width: rgba.width as u32,
            height: rgba.height as u32,
            rgba: rgba.colors,
        })
    }
}

/// The world shader drops a texel under half alpha, but the JS cuts only a flat's picture and the capitals' sprays
/// (RW_MAIN_CUTOUT): any other own picture a mesh wears is drawn whole.
fn opaque_unless_cut(mut t: SceneTexture, cut: bool) -> SceneTexture {
    let spray = t.key.archive as u32 == CAPITAL_ARCHIVE && CAPITAL_CUT_RECORDS.contains(&(t.key.record as u32));
    if !cut && !spray {
        t.rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    }
    t
}

/// scaledBillboardSize: the record's size grown by its scale fields, in metres; `None` past the last record.
pub fn billboard_size(t: &TextureFile, record: u16) -> Option<[f64; 2]> {
    if record as i32 >= t.record_count() {
        return None;
    }
    let ((w, h), (sx, sy)) = (t.size(record as i32), t.scale(record as i32));
    let grow = |size: i32, scale: i16| (size as f64 * (scale as f64 / SCALE_DIVISOR as f64)).trunc();
    Some([(w as f64 + grow(w, sx)) * GLOBAL_SCALE, (h as f64 + grow(h, sy)) * GLOBAL_SCALE])
}

/// Collects a scene: placed models, flats and ground, then decodes what they draw.
struct Builder<'p> {
    arch: Vec<u8>,
    textures: Textures<'p>,
    meshes: Vec<MeshData>,
    /// Flats by texture, each base where its quad's bottom edge stands.
    flats: BTreeMap<TexKey, (Vec<[f32; 3]>, [f32; 2])>,
    /// Texture keys and whether they cut out (the first asker's choice, as the JS's first upload of a key wins).
    wanted: BTreeMap<TexKey, bool>,
    model_cache: HashMap<u32, Option<ModelMesh>>,
    door_cache: HashMap<u32, Vec<ModelDoor>>,
    /// The port's own pictures (`crate::own`), drawn in place of ARENA2's.
    own_textures: HashMap<TexKey, SceneTexture>,
    /// The port's own models whose pictures the climate never swaps.
    climate_free: HashSet<u32>,
    /// The meshes placed as action doors.
    door_meshes: Vec<usize>,
    model_meshes: Vec<(usize, u32)>,
    people: Vec<TownPerson>,
    people_flats: BTreeMap<TexKey, (Vec<[f32; 3]>, [f32; 2])>,
}

impl<'p> Builder<'p> {
    fn new(arena2: &'p Path) -> Result<Self, String> {
        let palette = DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?;
        Ok(Builder {
            arch: read_arena2(arena2, "ARCH3D.BSA")?,
            textures: Textures { arena2, palette, bytes: HashMap::new() },
            meshes: Vec::new(),
            flats: BTreeMap::new(),
            wanted: BTreeMap::new(),
            model_cache: HashMap::new(),
            door_cache: HashMap::new(),
            own_textures: HashMap::new(),
            climate_free: HashSet::new(),
            door_meshes: Vec::new(),
            model_meshes: Vec::new(),
            people: Vec::new(),
            people_flats: BTreeMap::new(),
        })
    }

    /// The port's own models and pictures (`crate::own`), answered before ARCH3D's and the TEXTURE files'.
    fn with_own(&mut self, own: &OwnBake) {
        self.model_cache.extend(own.models.iter().map(|(&id, m)| (id, Some(m.clone()))));
        self.own_textures.extend(own.textures.iter().map(|(&k, t)| (k, t.clone())));
        self.climate_free.extend(&own.climate_free);
    }

    /// The model's arrays (dfMeshToModel over its textures' own sizes), or `None` when ARCH3D has no such model:
    /// nothing stands there, as in the JS.
    fn model(&mut self, id: u32) -> Result<Option<ModelMesh>, String> {
        // the owner's chest stands for ARCH3D's three and is the coffer's (the model door's custom models first)
        if let std::collections::hash_map::Entry::Vacant(e) = self.model_cache.entry(id) {
            if let Some(m) = crate::makers::chest::model(id) {
                e.insert(Some(m.into_mesh()));
            }
        }
        // the colosseum (vendor/daggerfall-arena's 864102, arenaModel.js buildArenaModel) is made of ARCH3D's pieces
        if id == crate::arena::model::ARENA_MODEL_ID && !self.model_cache.contains_key(&id) {
            let made = self.colosseum()?;
            self.model_cache.insert(id, Some(made));
        }
        if !self.model_cache.contains_key(&id) {
            let mut arch = Arch3dFile::new(&self.arch).map_err(|e| e.0)?;
            let built = match arch.record_index(id) {
                Some(i) => {
                    let mut mesh = arch.mesh(i).map_err(|e| e.0)?;
                    crate::seams::patch_seams(id, &mut mesh);
                    let textures = &mut self.textures;
                    Some(model_mesh(&mesh, |a, r| {
                        textures.size(a as u16, r as u16).map_or((1.0, 1.0), |(w, h)| (w as f64, h as f64))
                    }))
                }
                None => None,
            };
            self.model_cache.insert(id, built);
        }
        Ok(self.model_cache[&id].clone())
    }

    fn colosseum(&mut self) -> Result<ModelMesh, String> {
        let index: serde_json::Value =
            serde_json::from_str(include_str!("../../../../vendor/daggerfall-arena/Models/864102.json"))
                .map_err(|e| e.to_string())?;
        let bin = include_bytes!("../../../../vendor/daggerfall-arena/Models/864102.bin");
        let mut arch = Arch3dFile::new(&self.arch).map_err(|e| e.0)?;
        let textures = &mut self.textures;
        let classic_of = |id: u32| -> Option<ModelMesh> {
            let mesh = arch.mesh(arch.record_index(id)?).ok()?;
            Some(model_mesh(&mesh, |a, r| {
                textures.size(a as u16, r as u16).map_or((1.0, 1.0), |(w, h)| (w as f64, h as f64))
            }))
        };
        Ok(crate::arena::model::build_arena_model(&index, bin, classic_of))
    }

    /// A model's door faces (none where ARCH3D has no such model).
    fn doors(&mut self, id: u32) -> Vec<ModelDoor> {
        if let Some(d) = self.door_cache.get(&id) {
            return d.clone();
        }
        let doors = Arch3dFile::new(&self.arch)
            .ok()
            .and_then(|mut a| a.record_index(id).and_then(|i| a.mesh(i).ok()))
            .map_or_else(Vec::new, |m| model_doors(&m));
        self.door_cache.insert(id, doors.clone());
        doors
    }

    /// One placed model, its textures through `remap`, moved by `origin`.
    fn place(&mut self, p: &Placed, origin: [f64; 2], remap: &dyn Fn(u32, u32) -> i32) -> Result<(), String> {
        let Some(m) = self.model(p.model_id)? else { return Ok(()) };
        let mut model: Mat4 = p.matrix;
        model[12] = (model[12] as f64 + origin[0]) as f32;
        model[14] = (model[14] as f64 + origin[1]) as f32;
        let draws = m
            .draws
            .iter()
            .map(|d| {
                let texture = TexKey::new(remap(d.archive, d.record) as u16, d.record as u16, 0);
                self.wanted.entry(texture).or_insert(false);
                MeshDraw { first_index: d.start_index, index_count: d.index_count, texture }
            })
            .collect();
        self.model_meshes.push((self.meshes.len(), p.model_id));
        self.meshes.push(MeshData {
            positions: m.positions,
            normals: m.normals,
            uvs: m.uvs,
            indices: m.indices,
            draws,
            model,
        });
        Ok(())
    }

    /// One flat at `origin`; `centred` lowers an RDB flat's centre pivot to its base.
    fn flat(&mut self, f: &Flat, origin: [f64; 2], centred: bool) {
        let Some(size) = self.textures.billboard_size(f.archive, f.record) else { return };
        let key = TexKey::new(f.archive, f.record, 0);
        let y = if centred { f.pos[1] - size[1] / 2.0 } else { f.pos[1] };
        let base = [(f.pos[0] + origin[0]) as f32, y as f32, (f.pos[2] + origin[1]) as f32];
        self.wanted.entry(key).or_insert(true);
        self.flats.entry(key).or_insert_with(|| (Vec::new(), size.map(|v| v as f32))).0.push(base);
    }

    /// A street person's billboard, kept apart from the scene's flats.
    fn person_flat(&mut self, p: &crate::rmb::StreetPerson) {
        let Some(size) = self.textures.billboard_size(p.archive, p.record) else { return };
        let key = TexKey::new(p.archive, p.record, 0);
        self.wanted.entry(key).or_insert(true);
        let base = p.pos.map(|v| v as f32);
        self.people_flats.entry(key).or_insert_with(|| (Vec::new(), size.map(|v| v as f32))).0.push(base);
    }

    /// A block's ground tiles as one mesh, one draw per ground record.
    fn ground(&mut self, tiles: &[[GroundTile; GROUND_TILE_DIM]], archive: u16, origin: [f64; 2]) {
        let side = RMB_SIDE / GROUND_TILE_DIM as f64;
        let y = (GROUND_OFFSET * GLOBAL_SCALE) as f32;
        let mut m = MeshData {
            positions: vec![],
            normals: vec![],
            uvs: vec![],
            indices: vec![],
            draws: vec![],
            model: dfo_render::IDENTITY,
        };
        let mut by_record: BTreeMap<u8, Vec<(usize, usize, GroundTile)>> = BTreeMap::new();
        for (ty, row) in tiles.iter().enumerate() {
            for (tx, t) in row.iter().enumerate() {
                by_record.entry(t.record).or_default().push((tx, ty, *t));
            }
        }
        for (record, cells) in by_record {
            let first = m.indices.len() as u32;
            for (tx, ty, t) in cells {
                let (x0, z0) = (origin[0] + tx as f64 * side, origin[1] + ty as f64 * side);
                let base = (m.positions.len() / 3) as u32;
                // Corners (x, z) and their place in the tile (u along x, v along z).
                for (cx, cz) in [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)] {
                    m.positions.extend_from_slice(&[(x0 + cx * side) as f32, y, (z0 + cz * side) as f32]);
                    m.normals.extend_from_slice(&[0.0, 1.0, 0.0]);
                    m.uvs.extend_from_slice(&tile_uv(t, cx as f32, cz as f32));
                }
                m.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
            }
            let texture = TexKey::new(archive, record as u16, 0);
            self.wanted.entry(texture).or_insert(false);
            m.draws.push(MeshDraw { first_index: first, index_count: m.indices.len() as u32 - first, texture });
        }
        self.meshes.push(m);
    }

    fn finish(self, place: Place, eye: [f32; 3], yaw: f32, lights: Vec<Light>) -> Built {
        let ambient = match place {
            Place::Dungeon => DUNGEON_AMBIENT,
            Place::Exterior => DAYLIGHT_AMBIENT,
        };
        self.finish_lit(place, eye, yaw, lights, [ambient; 3])
    }

    fn finish_lit(mut self, place: Place, eye: [f32; 3], yaw: f32, lights: Vec<Light>, ambient: [f32; 3]) -> Built {
        let own = &self.own_textures;
        let textures = self
            .wanted
            .iter()
            .filter_map(|(&k, &cut)| {
                own.get(&k).cloned().map(|t| opaque_unless_cut(t, cut)).or_else(|| self.textures.decode(k, cut))
            })
            .collect();
        let billboards =
            self.flats.into_iter().map(|(texture, (bases, size))| BillboardBatch { texture, size, bases }).collect();
        Built {
            scene: SceneData { meshes: self.meshes, billboards },
            textures,
            place,
            eye,
            yaw,
            pitch: 0.0,
            lights,
            ambient,
            door_meshes: self.door_meshes,
            model_meshes: self.model_meshes,
            people: self.people,
            people_billboards: self
                .people_flats
                .into_iter()
                .map(|(texture, (bases, size))| BillboardBatch { texture, size, bases })
                .collect(),
        }
    }
}

/// The terrain shader's tile turn (src/render/renderer.js TERRAIN_FS: `ROT[t] * tileUV + TRANS[t]`, t = rotate + 2 * flip; the
/// GLSL matrices are column-major).
pub fn tile_uv(t: GroundTile, u: f32, v: f32) -> [f32; 2] {
    match u8::from(t.rotated) + 2 * u8::from(t.flipped) {
        0 => [u, v],
        1 => [v, 1.0 - u],
        2 => [1.0 - u, 1.0 - v],
        _ => [1.0 - v, u],
    }
}

/// One block by name: an RDB as a dungeon's starting block (its exit door stands), an RMB as a temperate town of one
/// block.
pub fn load_block(arena2: &Path, name: &str) -> Result<Built, String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let upper = name.to_ascii_uppercase();
    let block = blocks.block_by_name(&upper).map_err(|e| format!("{upper}: {}", e.0))?;
    let mut b = Builder::new(arena2)?;
    if let Some(rdb) = &block.rdb_block {
        return rdb_scene(b, rdb, 0.0);
    }
    let rmb = block.rmb_block.as_ref().ok_or_else(|| format!("{upper} is neither an RDB nor an RMB block"))?;
    let (climate_base, ground, nature) = TEMPERATE;
    let layout = layout_rmb_block(rmb, climate::nature_archive(nature, Season::Summer) as u16);
    town_block(&mut b, &layout, [0.0; 2], climate_base, climate::ground_archive(ground, climate_base, Season::Summer))?;
    Ok(b.finish(Place::Exterior, town_eye(1, 1), 0.0, vec![]))
}

/// An RDB block's side in metres (src/world/rdbLayout.js RDB_SIDE).
pub const RDB_SIDE: f64 = dungeon::RDB_SIDE;
/// The dungeon's ambient (src/world/dungeon/dungeonLights.js DUNGEON_AMBIENT).
pub const DUNGEON_AMBIENT: f32 = 0.12;
/// The town's fixed daylight ambient (dfo-app's, until the sky drives it).
const DAYLIGHT_AMBIENT: f32 = 0.45;

/// Daggerfall's climate (climate type, ground archive, nature archive): a lone block's.
const TEMPERATE: (i32, i32, i32) = (300, 302, 504);

fn town_block(
    b: &mut Builder,
    layout: &RmbLayout,
    origin: [f64; 2],
    climate_base: i32,
    ground: i32,
) -> Result<(), String> {
    let remap = |a: u32, r: u32| climate::apply_climate(a as i32, r as i32, climate_base, Season::Summer);
    let same = |a: u32, _: u32| a as i32;
    for p in &layout.models {
        let free = b.climate_free.contains(&p.model_id);
        b.place(p, origin, if free { &same } else { &remap })?;
    }
    for f in &layout.flats {
        b.flat(f, origin, false);
    }
    let cell = [(origin[0] / RMB_SIDE) as usize, (origin[1] / RMB_SIDE) as usize];
    for p in &layout.people {
        let mut person = *p;
        person.pos = [p.pos[0] + origin[0], p.pos[1], p.pos[2] + origin[1]];
        b.people.push(TownPerson { person, cell });
        b.person_flat(&person);
    }
    b.ground(&layout.ground, ground as u16, origin);
    Ok(())
}

/// src/scenes/exterior.js's spawn: 46% across and halfway up the town, on the ground, at eye height.
fn town_eye(width: u8, height: u8) -> [f32; 3] {
    [
        (width as f64 * RMB_SIDE * 0.46) as f32,
        (GROUND_OFFSET * GLOBAL_SCALE + EYE_HEIGHT) as f32,
        (height as f64 * RMB_SIDE * 0.5) as f32,
    ]
}

/// One RDB block alone, in a temperate climate, its eye on its start marker facing `yaw`.
fn rdb_scene(mut b: Builder, rdb: &dfo_assets::blocks::RdbBlock, yaw: f32) -> Result<Built, String> {
    let layout = layout_rdb_block(rdb, true);
    let table = climate::DEFAULT_TEXTURE_TABLE;
    let remap = |a: u32, _r: u32| climate::apply_texture_table(a as i32, &table, TEMPERATE.0);
    for p in &layout.placements {
        b.place(p, [0.0; 2], &remap)?;
    }
    for p in &layout.action_doors {
        let at = b.meshes.len();
        b.place(p, [0.0; 2], &remap)?;
        if b.meshes.len() > at {
            b.door_meshes.push(at);
        }
    }
    for f in &layout.flats {
        b.flat(f, [0.0; 2], true);
    }
    // startSpawn drops the player from the marker to the floor under it: the marker's centre less half its
    // sprite is that floor.
    let eye = match layout.start_marker {
        Some(m) => {
            let half = b.textures.billboard_size(EDITOR_FLATS_ARCHIVE, START_MARKER_RECORD).map_or(0.0, |s| s[1] / 2.0);
            [m[0] as f32, (m[1] - half + EYE_HEIGHT) as f32, m[2] as f32]
        }
        // No start marker: the block's middle, at eye height over its 0.
        None => [(RDB_SIDE / 2.0) as f32, EYE_HEIGHT as f32, (RDB_SIDE / 2.0) as f32],
    };
    Ok(b.finish(Place::Dungeon, eye, yaw, layout.lights))
}

/// worldModes.js enterArenaFloor: the arena floor's made block of `kind` with the bout's `banners` hung (arenaFloorBlocks),
/// stood on its arrival marker facing as ARRIVE faces.
pub fn load_arena_floor(
    arena2: &Path,
    kind: crate::arena::floor::Arrive,
    banners: Option<crate::arena::floor::Banners>,
) -> Result<Built, String> {
    use crate::arena::floor as fl;
    let rdb = fl::arena_floor_block(kind, fl::arena_block_json(), banners);
    rdb_scene(Builder::new(arena2)?, &rdb, fl::arrive(kind).1 as f32)
}

/// A Bay town by region and location name: its exterior on its grid, in its own climate.
pub fn load_town(arena2: &Path, region: &str, location: &str) -> Result<Built, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    let r = maps.region_index(region).ok_or_else(|| format!("no region {region}"))?;
    let reg = maps.region(r).map_err(|e| e.0)?;
    let l = reg.location_by_name(location).ok_or_else(|| format!("no location {location} in {region}"))?;
    load_town_row(arena2, r, l)
}

/// A Bay town by its MAPS.BSA row (region and location index): its exterior on its grid, in its own climate.
pub fn load_town_row(arena2: &Path, region: usize, location: usize) -> Result<Built, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    lay_grid(arena2, &bay_town_grid(&maps.location(region, location).map_err(|e| e.0)?))
}

/// A Bay town's grid as the world-data door serves it: a city ringed by Daggerfall's walls walled on its outline
/// (src/world/townOutline.js wallBayCity).
pub fn bay_town_grid(loc: &dfo_assets::maps::Location) -> TownGrid {
    let ext = &loc.exterior.exterior_data;
    let (w, h) = (ext.width as usize, ext.height as usize);
    TownGrid {
        width: w,
        height: h,
        block_names: wall_bay_city(&ext.block_names, w, h, loc.map_table_data.map_id as u32),
        climate: loc.climate,
    }
}

/// A Bay town by its world pixel: the first MAPS.BSA row (regions, then locations, in order) whose map pixel it is.
pub fn load_town_at(arena2: &Path, px: i32, py: i32) -> Result<Built, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    let (r, l) = bay_row_at(&maps, px, py).ok_or_else(|| format!("no town on ({px}, {py})"))?;
    load_town_row(arena2, r, l)
}

/// The MAPS.BSA row on a Bay pixel (its map table's longitude and latitude), or None: the last in region and location
/// order, as the world host's location index keeps the last row it sets on a pixel.
pub fn bay_row_at(maps: &MapsFile, px: i32, py: i32) -> Option<(usize, usize)> {
    (0..maps.region_count()).rev().find_map(|r| {
        let reg = maps.region(r).ok()?;
        reg.map_table
            .iter()
            .rposition(|e| {
                dfo_assets::maps::longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32) == (px, py)
            })
            .map(|l| (r, l))
    })
}

/// BAY-OWN: the Bay's own grid (WOODS.WLD's 1000 x 500), whose places are MAPS.BSA's rows.
fn in_bay(px: i32, py: i32) -> bool {
    (0..1000).contains(&px) && (0..500).contains(&py)
}

/// THE PLACE ON A WORLD PIXEL (TAMRIEL-WIDE): on the Bay the MAPS.BSA town there; past it what the world host stands
/// (`crate::places::place_at`: a capital's slice, an Arena place, the countryside's) off the roll in `bake`. None where
/// no town stands (a lair or bare ground: the caller's).
pub fn load_place(arena2: &Path, bake: &PlacesBake, px: i32, py: i32) -> Result<Option<Built>, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    if in_bay(px, py) {
        return match bay_row_at(&maps, px, py) {
            Some((r, l)) => load_town_row(arena2, r, l).map(Some),
            None => Ok(None),
        };
    }
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let templates = Templates::new(&all_locations(&maps));
    match place_at(bake, &templates, &blocks, px, py) {
        // the port's own blocks, models and pictures, made natively (`crate::own::own_for`)
        Some((stand, grid)) => {
            let mut own = crate::own::own_for(&grid.block_names);
            if let (Stand::Arena { .. }, Some(p)) = (&stand, bake.arena_on(px, py)) {
                if let Some(t) = templates.arena_template(p) {
                    let names = &t.exterior.exterior_data.block_names;
                    makers::townwall::add_town_wall(arena2, &blocks, &grid, names, arena_place_id(p), &mut own)?;
                }
            }
            lay_grid_with(arena2, &blocks, &grid, Some(&own)).map(Some)
        }
        None => Ok(None),
    }
}

/// A town's grid laid out (src/world/locationLayout.js layoutLocation): each cell's block as the port's own makers or
/// BLOCKS.BSA serve it (a name that resolves nowhere stands nothing), in the grid's climate. A walled town's wall
/// needs its place: `load_place` lays it.
pub fn lay_grid(arena2: &Path, grid: &TownGrid) -> Result<Built, String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    lay_grid_with(arena2, &blocks, grid, Some(&crate::own::own_for(&grid.block_names)))
}

/// `lay_grid` with the port's own blocks (`own`) laid where the grid names them.
pub fn lay_grid_with(
    arena2: &Path,
    blocks: &BlocksFile,
    grid: &TownGrid,
    own: Option<&OwnBake>,
) -> Result<Built, String> {
    let c = grid.climate;
    let nature = climate::nature_archive(c.nature_archive, Season::Summer) as u16;
    let ground = climate::ground_archive(c.ground_archive, c.climate_type, Season::Summer);
    let mut b = Builder::new(arena2)?;
    if let Some(own) = own {
        b.with_own(own);
    }
    for y in 0..grid.height {
        for x in 0..grid.width {
            let Some(raw) = grid.block_names.get(y * grid.width + x) else { continue };
            let origin = [x as f64 * RMB_SIDE, y as f64 * RMB_SIDE];
            // the door's own block answers before BLOCKS.BSA (src/formats/blocksFile.js getBlockIndex: its assigned index first)
            if let Some(rmb) = own.and_then(|o| o.blocks.get(raw)) {
                town_block(&mut b, &layout_rmb_block(rmb, nature), origin, c.climate_type, ground)?;
                continue;
            }
            let name = blocks.check_name(raw);
            // "" is no block (the alternate search of "" matches every one); the port's own blocks check to it
            if name.is_empty() {
                continue;
            }
            let Ok(block) = blocks.block_by_name(&name) else { continue }; // unresolvable even after the alternate search
            let Some(rmb) = &block.rmb_block else { continue };
            let layout = layout_rmb_block(rmb, nature);
            town_block(&mut b, &layout, origin, c.climate_type, ground)?;
        }
    }
    Ok(b.finish(Place::Exterior, town_eye(grid.width as u8, grid.height as u8), 0.0, vec![]))
}

/// A whole dungeon by region and location name, laid out as the JS lays it: at the world's size for it when `online`
/// (dungeonLocationFor's online arm), else whole; in its own texture table and climate.
pub fn load_dungeon(arena2: &Path, region: &str, location: &str, online: bool) -> Result<Built, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    let r = maps.region_index(region).ok_or_else(|| format!("no region {region}"))?;
    let reg = maps.region(r).map_err(|e| e.0)?;
    let l = reg.location_by_name(location).ok_or_else(|| format!("no location {location} in {region}"))?;
    let loc = maps.location_in(&reg, r, l).map_err(|e| e.0)?;
    let site = DungeonSite::of_location(&loc).ok_or_else(|| format!("{location} has no dungeon"))?;
    let size = if online { dungeon::online_size(&site, false) } else { DungeonSize::Full };
    load_site(arena2, &site, size)
}

/// A dungeon past the Bay: the lair of kind `kind` (a LAIR_TYPES location type) on the lair cell of world pixel
/// (px, py), copying the template lairPick's hash takes of that kind and laid out to its own plan, in `world_climate`.
/// Whether a lair stands there at all is the world's roll (`crate::dungeon` docs).
pub fn load_lair(arena2: &Path, px: i32, py: i32, kind: u32, world_climate: i32) -> Result<Built, String> {
    let site = lair_site(arena2, px, py, kind, world_climate)?;
    let size = dungeon::online_size(&site, false);
    load_site(arena2, &site, size)
}

/// The lair of `kind` on world pixel (px, py) as a site (load_lair's site), for the hosts that read its layout.
pub fn lair_site(arena2: &Path, px: i32, py: i32, kind: u32, world_climate: i32) -> Result<DungeonSite, String> {
    let (maps_b, climate_b, politic_b) =
        (read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).map_err(|e| e.0)?;
    let rows = all_locations(&maps);
    let templates = dungeon::lair_templates(&rows);
    let pools = dungeon::lair_pools(&templates);
    let c = dungeon::lair_cell_of(px, py).ok_or("that pixel is off the lair grid")?;
    let template = dungeon::lair_template_at(&templates, kind, c).ok_or("no template of that kind")?;
    let base = dfo_assets::maps::world_climate_settings(world_climate).climate_type;
    dungeon::lair_site_of(template, &pools, c, world_climate, base).ok_or_else(|| "its kind lays no plan".into())
}

/// Every MAPS.BSA location (the lairs' templates read them all); a region or location that does not read is skipped,
/// as the JS's null.
pub fn all_locations(maps: &MapsFile) -> Vec<dfo_assets::maps::Location> {
    let mut rows = Vec::new();
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        rows.extend((0..reg.location_count as usize).filter_map(|l| maps.location_in(&reg, r, l).ok()));
    }
    rows
}

/// A dungeon site laid out at `size` and built.
pub fn load_site(arena2: &Path, site: &DungeonSite, size: DungeonSize) -> Result<Built, String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let mut b = Builder::new(arena2)?;
    let plan = dungeon::plan_dungeon(site, size, false);
    let laid = dungeon::layout_dungeon(&blocks, site, &plan.blocks, |id| b.doors(id))?;
    let (eye, lights) = dungeon_scene(&mut b, &laid, site.climate_base)?;
    // StartDungeonInterior faces north (yaw 0): the player did not come through a door.
    Ok(b.finish(Place::Dungeon, eye, 0.0, lights))
}

/// Every block of a laid dungeon into the builder; the eye and the world-space lights.
fn dungeon_scene(b: &mut Builder, laid: &DungeonLayout, climate_base: i32) -> Result<([f32; 3], Vec<Light>), String> {
    let table = laid.texture_table;
    let remap = |a: u32, _r: u32| climate::apply_texture_table(a as i32, &table, climate_base);
    let mut lights = Vec::new();
    for block in &laid.blocks {
        let l = &block.layout;
        for p in &l.placements {
            b.place(p, block.origin, &remap)?;
        }
        for (p, _) in l.action_doors.iter().zip(&l.door_info).filter(|(_, i)| !i.disabled) {
            let at = b.meshes.len();
            b.place(p, block.origin, &remap)?;
            if b.meshes.len() > at {
                b.door_meshes.push(at);
            }
        }
        for f in &l.flats {
            b.flat(f, block.origin, true);
        }
        let o = block.origin;
        lights.extend(
            l.lights.iter().map(|li| Light { pos: [li.pos[0] + o[0], li.pos[1], li.pos[2] + o[1]], ..li.clone() }),
        );
    }
    let eye = match laid.start_marker {
        Some(m) => {
            let half = b.textures.billboard_size(EDITOR_FLATS_ARCHIVE, START_MARKER_RECORD).map_or(0.0, |s| s[1] / 2.0);
            [m[0] as f32, (m[1] - half + EYE_HEIGHT) as f32, m[2] as f32]
        }
        None => [(RDB_SIDE / 2.0) as f32, EYE_HEIGHT as f32, (RDB_SIDE / 2.0) as f32],
    };
    Ok((eye, lights))
}

/// A building's interior: subrecord `record` of RMB block `name`, in a temperate climate (a lone block has no
/// location to pick one; the season of an interior is always summer).
pub fn load_interior(arena2: &Path, name: &str, record: usize) -> Result<Built, String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let upper = name.to_ascii_uppercase();
    let index = blocks.block_index(&upper).ok_or_else(|| format!("no block {upper}"))?;
    let block = blocks.block(index).map_err(|e| e.0)?;
    let rmb = block.rmb_block.as_ref().ok_or_else(|| format!("{upper} is no RMB block"))?;
    let mut b = Builder::new(arena2)?;
    let laid = interior::layout_interior(rmb, index, record, |id| interior_model(&mut b, id))?;
    let climate_base = TEMPERATE.0;
    let remap = |a: u32, r: u32| climate::apply_climate(a as i32, r as i32, climate_base, Season::Summer);
    for p in laid.placements.iter().map(|p| &p.placed) {
        b.place(p, [0.0; 2], &remap)?;
    }
    // the room's action doors, each its own mesh, which the interior host swings
    for p in laid.action_doors.iter().map(|d| &d.placed) {
        let at = b.meshes.len();
        b.place(p, [0.0; 2], &remap)?;
        if b.meshes.len() > at {
            b.door_meshes.push(at);
        }
    }
    for f in &laid.flats {
        b.flat(f, [0.0; 2], false);
    }
    let lights = interior::interior_lights(&laid.flats, |r| b.textures.billboard_size(210, r));
    let ambient = if lights.is_empty() { INTERIOR_AMBIENT_ONLY } else { INTERIOR_AMBIENT };
    // interiorLanding from the room's own enter marker (no street door to come from), facing into the room. The
    // landing point is the capsule's middle; the motor drops the feet to the floor, so the eye is the capsule's half
    // height (0.9 m) under it plus the eye height.
    let (eye, yaw) =
        laid.landing(laid.enter_marker().unwrap_or_default()).map_or(([0.0, EYE_HEIGHT as f32, 0.0], 0.0), |(p, n)| {
            ([p[0] as f32, (p[1] - 0.9 + EYE_HEIGHT) as f32, p[2] as f32], n[0].atan2(n[2]) as f32)
        });
    Ok(b.finish_lit(Place::Dungeon, eye, yaw, lights, [ambient; 3]))
}

/// Made models (a made hall's arrays, each draw under its own TEXTURE archive and record) standing as they are, lit
/// by `ambient` and `lights`: the scene and the pictures they draw, the eye at `eye` facing `yaw`.
pub fn load_models(
    arena2: &Path,
    models: Vec<ModelMesh>,
    eye: [f32; 3],
    yaw: f32,
    lights: Vec<Light>,
    ambient: [f32; 3],
) -> Result<Built, String> {
    let mut b = Builder::new(arena2)?;
    for m in models {
        let draws = m
            .draws
            .iter()
            .map(|d| {
                let texture = TexKey::new(d.archive as u16, d.record as u16, 0);
                b.wanted.entry(texture).or_insert(false);
                MeshDraw { first_index: d.start_index, index_count: d.index_count, texture }
            })
            .collect();
        let (positions, normals, uvs, indices) = (m.positions, m.normals, m.uvs, m.indices);
        b.meshes.push(MeshData { positions, normals, uvs, indices, draws, model: dfo_render::IDENTITY });
    }
    Ok(b.finish_lit(Place::Dungeon, eye, yaw, lights, ambient))
}

/// What the interior layout reads of a model: its lowest y and its doors; `None` where ARCH3D has no such model.
fn interior_model(b: &mut Builder, id: u32) -> Option<InteriorModel> {
    let mesh = b.model(id).ok()??;
    Some(InteriorModel { lowest_y: interior::lowest_y(&mesh.positions), doors: b.doors(id) })
}

/// ARENA2's models, flat sizes and pictures one at a time, for a host that builds what it draws as it goes (Come Sail
/// Away's boats): a classic model's arrays, a flat record's size, one record's picture.
pub struct Arena2Kit<'p>(Builder<'p>);

impl<'p> Arena2Kit<'p> {
    pub fn new(arena2: &'p Path) -> Result<Self, String> {
        Builder::new(arena2).map(Arena2Kit)
    }

    /// The model's arrays, or `None` when ARCH3D has no such model.
    pub fn model(&mut self, id: u32) -> Option<ModelMesh> {
        self.0.model(id).ok().flatten()
    }

    /// scaledBillboardSize of a flat record, in metres.
    pub fn billboard_size(&mut self, archive: u16, record: u16) -> Option<[f64; 2]> {
        self.0.textures.billboard_size(archive, record)
    }

    /// One record's first frame as RGBA; `cut` keeps palette index 0 clear (a flat's), else the picture is whole.
    pub fn texture(&mut self, key: TexKey, cut: bool) -> Option<SceneTexture> {
        self.0.textures.decode(key, cut).map(|t| opaque_unless_cut(t, cut))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_cut_picture_keeps_its_clear_texels() {
        let t = |archive: u32, record: u32| SceneTexture {
            key: TexKey { archive: archive as u16, record: record as u16, frame: 0 },
            width: 1,
            height: 1,
            rgba: vec![9, 9, 9, 0],
        };
        let spray = CAPITAL_CUT_RECORDS[0];
        assert_eq!(opaque_unless_cut(t(CAPITAL_ARCHIVE, 0), false).rgba, [9, 9, 9, 255]);
        assert_eq!(opaque_unless_cut(t(CAPITAL_ARCHIVE, spray), false).rgba[3], 0);
        assert_eq!(opaque_unless_cut(t(CAPITAL_ARCHIVE, 0), true).rgba[3], 0);
    }
}
