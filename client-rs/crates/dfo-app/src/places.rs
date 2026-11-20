//! A [`Place`] turned into what the renderer draws: an ARENA2 block, a town on its map pixel's ground, or a whole
//! dungeon, laid out by dfo-scene and dfo-terrain. The camera's entry is where the JS puts the player (a dungeon's
//! start marker, a town's spawn).

use std::path::Path;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_intent::{Place, Pose};
use dfo_render::{Fog, Lighting, PointLight, SceneData, SkyPanorama, TexKey};
use dfo_scene::build::{read_arena2, RDB_SIDE, RMB_SIDE};
use dfo_scene::climate::{ground_archive, Season};
use dfo_scene::rdb::Light;
use dfo_scene::Built;
use dfo_terrain::{build_grid, build_pixel, pixel_mesh, TERRAIN_SIZE};

use crate::world::TextureData;

/// The dungeon's ambient (dungeonLights.js DUNGEON_AMBIENT).
const DUNGEON_AMBIENT: f32 = 0.12;
/// The renderer's point-light slots (renderer.js MAX_POINT_LIGHTS).
const MAX_POINT_LIGHTS: usize = dfo_render::renderer::MAX_POINT_LIGHTS;
/// RMB ground tiles a block side (RMBLayout.RMBTilesPerBlock) and on a map pixel's side (WorldMapTileDim).
const TILES_PER_BLOCK: i32 = 16;
const TILES_PER_PIXEL: i32 = 128;
/// Metres round a town over which its levelled ground eases back to the sampled heights.
const BLEND: f32 = 64.0;

/// One place, loaded.
pub struct Loaded {
    pub textures: Vec<TextureData>,
    pub scene: SceneData,
    pub entry: Pose,
    pub dungeon: bool,
    /// A dungeon's point lights; the nearest are lit each turn.
    pub lights: Vec<Light>,
}

impl Loaded {
    fn from_built(b: Built) -> Loaded {
        Loaded {
            textures: b.textures.into_iter().map(|t| TextureData::plain(t.key, t.width, t.height, t.rgba)).collect(),
            scene: b.scene,
            entry: Pose { eye: b.eye, yaw: b.yaw, pitch: b.pitch },
            dungeon: b.place == dfo_scene::Place::Dungeon,
            lights: b.lights,
        }
    }

    /// Move everything by `t` metres.
    fn shift(&mut self, t: [f32; 3]) {
        shift_scene(&mut self.scene, t);
        add(&mut self.entry.eye, t);
        for l in &mut self.lights {
            for (p, d) in l.pos.iter_mut().zip(t) {
                *p += d as f64;
            }
        }
    }

    /// Take `other`'s meshes, flats, lights and the textures not held yet.
    fn absorb(&mut self, other: Loaded) {
        for t in other.textures {
            if !self.textures.iter().any(|h| h.key == t.key) {
                self.textures.push(t);
            }
        }
        self.scene.meshes.extend(other.scene.meshes);
        self.scene.billboards.extend(other.scene.billboards);
        self.lights.extend(other.lights);
    }

    /// A dungeon clears to black, as the JS's interior does (CameraClearManager): no sky in its gaps.
    pub fn sky(&self) -> Option<SkyPanorama> {
        self.dungeon.then(|| SkyPanorama {
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255],
            clear_color: [0.0; 3],
            fill_color: [0.0; 3],
        })
    }

    /// The lights and fog seen from `eye`: in a dungeon its 16 nearest lights, as dungeon.js hands the nearest to
    /// setPointLights.
    pub fn lighting(&self, eye: [f32; 3]) -> Lighting {
        if !self.dungeon {
            return exterior_lighting();
        }
        let eye = eye.map(|v| v as f64);
        let d2 = |p: &[f64; 3]| (0..3).map(|i| (p[i] - eye[i]).powi(2)).sum::<f64>();
        let mut near: Vec<&Light> = self.lights.iter().collect();
        near.sort_by(|a, b| d2(&a.pos).total_cmp(&d2(&b.pos)));
        let c = dfo_scene::build::DUNGEON_LIGHT_INTENSITY;
        Lighting {
            ambient: [DUNGEON_AMBIENT; 3],
            points: near
                .iter()
                .take(MAX_POINT_LIGHTS)
                .map(|l| PointLight { pos: l.pos.map(|v| v as f32), range: l.range as f32, color: [c; 3] })
                .collect(),
            // BB_FS uTint is the scene's ambient: a flat has no normal to take more.
            flat_tint: [DUNGEON_AMBIENT; 3],
            ..Lighting::default()
        }
    }
}

/// Add `t` to every mesh's placement and every flat's base. The models are affine, so a world move is their
/// translation column alone.
pub fn shift_scene(scene: &mut SceneData, t: [f32; 3]) {
    for m in &mut scene.meshes {
        for (v, d) in m.model[12..15].iter_mut().zip(t) {
            *v += d;
        }
    }
    for b in &mut scene.billboards {
        for base in &mut b.bases {
            add(base, t);
        }
    }
}

fn add(v: &mut [f32; 3], t: [f32; 3]) {
    for (v, d) in v.iter_mut().zip(t) {
        *v += d;
    }
}

pub fn exterior_lighting() -> Lighting {
    let d = [0.4f32, 0.8, -0.45];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.7,
        ambient: [0.45; 3],
        flat_tint: [0.45; 3],
        flat_sun: [0.45; 3],
        fog: Fog::Linear { start: 150.0, end: 400.0 },
        fog_color: [196.0 / 255.0, 205.0 / 255.0, 224.0 / 255.0],
        ..Lighting::default()
    }
}

/// Load `place` from ARENA2. `ground` puts a town on its map pixel's terrain; without it the town stands alone
/// (`--town`).
pub fn load(arena2: &Path, place: &Place, ground: bool) -> Result<Loaded, String> {
    match place {
        Place::Block { name } => Ok(Loaded::from_built(dfo_scene::load_block(arena2, name)?)),
        Place::Exterior { region, location } => {
            let town = Loaded::from_built(dfo_scene::load_town(arena2, region, location)?);
            if ground {
                on_ground(arena2, region, location, town)
            } else {
                Ok(town)
            }
        }
        Place::Dungeon { region, location } => dungeon(arena2, region, location),
    }
}

fn location(maps: &MapsFile, region: &str, location: &str) -> Result<dfo_assets::maps::Location, String> {
    let r = maps.region_index(region).ok_or_else(|| format!("no region {region}"))?;
    let reg = maps.region(r).map_err(|e| e.0)?;
    let l = reg.location_by_name(location).ok_or_else(|| format!("no location {location} in {region}"))?;
    maps.location_in(&reg, r, l).map_err(|e| e.0)
}

fn maps_bytes(arena2: &Path) -> Result<[Vec<u8>; 3], String> {
    Ok([read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?])
}

/// A whole dungeon (dungeonLayout.js layoutDungeon): every block of its MAPS list at (x, z) blocks from the first.
// shortcut: each block goes through dfo-scene's one-block load, so every block keeps its exit door, takes the default
// texture table (not the location's RandomDungeonTextures pick) and no overlapping doors are removed; take
// dfo-scene's whole-dungeon load when it lands.
fn dungeon(arena2: &Path, region: &str, name: &str) -> Result<Loaded, String> {
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let loc = location(&maps, region, name)?;
    let blocks = loc.dungeon.blocks.filter(|b| !b.is_empty()).ok_or_else(|| format!("{name} has no dungeon"))?;
    let mut out: Option<Loaded> = None;
    let mut entry = None;
    for b in &blocks {
        let mut one = Loaded::from_built(dfo_scene::load_block(arena2, &b.block_name)?);
        one.shift([(b.x as f64 * RDB_SIDE) as f32, 0.0, (b.z as f64 * RDB_SIDE) as f32]);
        if b.is_starting_block && entry.is_none() {
            entry = Some(one.entry);
        }
        match &mut out {
            Some(all) => all.absorb(one),
            None => out = Some(one),
        }
    }
    let mut all = out.expect("a non-empty list");
    all.entry = entry.unwrap_or(all.entry);
    Ok(all)
}

/// The town on its map pixel's ground: the pixel's terrain, the town centred on it as DFU's terrain helper places a
/// location, both lifted so the town stands on the ground's height under it.
// shortcut: the ground under the town is levelled flat and eased back to the sampled heights over BLEND metres round
// it, not DFU's BlendLocationTerrain; no roads and no nature flats. Take dfo-terrain's location flattening when it
// lands.
fn on_ground(arena2: &Path, region: &str, name: &str, mut town: Loaded) -> Result<Loaded, String> {
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let loc = location(&maps, region, name)?;
    let (px, py) =
        longitude_latitude_to_map_pixel(loc.map_table_data.longitude as i32, loc.map_table_data.latitude as i32);
    let woods_bytes = read_arena2(arena2, "WOODS.WLD")?;
    let woods = WoodsFile::new(&woods_bytes).map_err(|e| e.0)?;
    let t = build_pixel(&woods, px, py)?;
    let mut grid = build_grid(&woods, px, py, &t.samples, 1);

    let ext = &loc.exterior.exterior_data;
    let tile = (TERRAIN_SIZE / TILES_PER_PIXEL as f64) as f32;
    let lo = [
        (TILES_PER_PIXEL - ext.width as i32 * TILES_PER_BLOCK) / 2,
        (TILES_PER_PIXEL - ext.height as i32 * TILES_PER_BLOCK) / 2,
    ]
    .map(|v| v as f32 * tile);
    let hi = [lo[0] + ext.width as f32 * RMB_SIDE as f32, lo[1] + ext.height as f32 * RMB_SIDE as f32];
    // How far a vertex lies outside the town's rectangle (0 inside).
    let out = |p: &[f32]| {
        let dx = (lo[0] - p[0]).max(p[0] - hi[0]).max(0.0);
        let dz = (lo[1] - p[2]).max(p[2] - hi[1]).max(0.0);
        dx.max(dz)
    };
    let heights: Vec<f32> = grid.positions.chunks(3).filter(|p| out(p) == 0.0).map(|p| p[1]).collect();
    let floor = heights.iter().sum::<f32>() / heights.len().max(1) as f32;
    for p in grid.positions.chunks_mut(3) {
        let t = (out(p) / BLEND).min(1.0);
        // Just under the town's own ground tiles, so they win the depth test; smoothstep out to the sampled ground.
        let k = t * t * (3.0 - 2.0 * t);
        p[1] = (floor - 0.05) + (p[1] - (floor - 0.05)) * k;
    }

    let archive = ground_archive(loc.climate.ground_archive, loc.climate.climate_type, Season::Summer) as u16;
    town.shift([lo[0], floor, lo[1]]);
    town.scene.meshes.push(pixel_mesh(&grid, &t.tilemap_bytes, archive));
    town.textures.extend(ground_textures(arena2, archive)?);
    Ok(town)
}

/// Every record of a ground archive, keyed as pixel_mesh draws them.
fn ground_textures(arena2: &Path, archive: u16) -> Result<Vec<TextureData>, String> {
    use dfo_assets::baseimage::get_color32_default;
    use dfo_assets::palette::DfPalette;
    use dfo_assets::texture::{tex_name, TextureFile};
    let palette = DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?;
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name)?;
    let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| e.0)?;
    let mut out = Vec::new();
    for r in 0..tex.record_count() {
        if let Some(bmp) = tex.bitmap(r, 0).map_err(|e| e.0)? {
            let rgba = get_color32_default(&bmp, &palette).map_err(|e| e.0)?;
            out.push(TextureData::plain(
                TexKey::new(archive, r as u16, 0),
                rgba.width as u32,
                rgba.height as u32,
                rgba.colors,
            ));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::{BillboardBatch, MeshData, IDENTITY};

    #[test]
    fn a_shift_moves_meshes_and_flats_alike() {
        let mut model = IDENTITY;
        model[12] = 1.0;
        let mesh = MeshData { positions: vec![], normals: vec![], uvs: vec![], indices: vec![], draws: vec![], model };
        let flats = BillboardBatch { texture: TexKey::new(1, 0, 0), size: [1.0, 1.0], bases: vec![[0.0, 0.0, 2.0]] };
        let mut scene = SceneData { meshes: vec![mesh], billboards: vec![flats] };
        shift_scene(&mut scene, [10.0, 5.0, -3.0]);
        assert_eq!(&scene.meshes[0].model[12..15], &[11.0, 5.0, -3.0]);
        assert_eq!(scene.meshes[0].model[0], 1.0, "the rotation stays");
        assert_eq!(scene.billboards[0].bases[0], [10.0, 5.0, -1.0]);
    }

    fn arena2() -> Option<std::path::PathBuf> {
        let a = dfo_assets::arena2_path();
        if a.is_none() {
            eprintln!("skipped: no ARENA2 (set ARENA2_PATH)");
        }
        a
    }

    #[test]
    fn a_dungeon_lays_every_block_out_from_maps() {
        let Some(a) = arena2() else { return };
        let one = load(&a, &Place::Block { name: "N0000000.RDB".into() }, false).unwrap();
        let place = Place::Dungeon { region: "Daggerfall".into(), location: "Privateer's Hold".into() };
        let d = load(&a, &place, false).unwrap();
        assert!(d.dungeon && d.scene.meshes.len() > one.scene.meshes.len());
        // The blocks spread over more than one block's side.
        let xs: Vec<f32> = d.scene.meshes.iter().map(|m| m.model[12]).collect();
        let span = xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min);
        assert!(span > RDB_SIDE as f32, "span {span}");
        let mut keys: Vec<_> = d.textures.iter().map(|t| t.key).collect();
        keys.sort_by_key(|k| (k.archive, k.record, k.frame));
        keys.dedup();
        assert_eq!(keys.len(), d.textures.len(), "each texture once");
        assert!(d.lighting(d.entry.eye).points.len() <= MAX_POINT_LIGHTS);
        // The entry is the starting block's marker, inside that block's square.
        let [m, c, p] = maps_bytes(&a).unwrap();
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let blocks = location(&maps, "Daggerfall", "Privateer's Hold").unwrap().dungeon.blocks.unwrap();
        let start = blocks.iter().find(|b| b.is_starting_block).unwrap();
        let side = RDB_SIDE as f32;
        let (x0, z0) = (start.x as f32 * side, start.z as f32 * side);
        let [ex, _, ez] = d.entry.eye;
        assert!((x0..x0 + side).contains(&ex) && (z0..z0 + side).contains(&ez), "{:?} vs block {start:?}", d.entry);
    }

    #[test]
    fn a_town_on_its_ground_stands_at_the_ground_height() {
        let Some(a) = arena2() else { return };
        let place = Place::Exterior { region: "Daggerfall".into(), location: "Daggerfall".into() };
        let bare = load(&a, &place, false).unwrap();
        let on = load(&a, &place, true).unwrap();
        assert_eq!(on.scene.meshes.len(), bare.scene.meshes.len() + 1, "plus the pixel's ground");
        let lift = on.entry.eye[1] - bare.entry.eye[1];
        assert!(lift > 0.0, "the town rose onto its ground: {lift}");
    }
}
