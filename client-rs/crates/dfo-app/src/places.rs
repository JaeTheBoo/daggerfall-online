//! A [`Place`] turned into what the renderer draws: an ARENA2 block, a town on its map pixel's ground, a whole
//! dungeon or a building's interior, laid out by dfo-scene and dfo-terrain. The camera's entry is where the JS puts
//! the player (a dungeon's start marker, a town's spawn, a room's door).

use std::path::Path;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::sky::SkyFile;
use dfo_assets::woods::WoodsFile;
use dfo_intent::{Place, Pose};
use dfo_render::lights::{dungeon_lighting, nearest_lights};
use dfo_render::sky::{sky_frame_for_time, sky_index};
use dfo_render::{Fog, Lighting, PointLight, SceneData, SkyPanorama, TexKey};
use dfo_scene::build::{read_arena2, RMB_SIDE};
use dfo_scene::climate::{ground_archive, Season};
use dfo_scene::Built;
use dfo_terrain::{build_grid, build_pixel, pixel_mesh, TERRAIN_SIZE};

use crate::world::TextureData;

/// The renderer's point-light slots (renderer.js MAX_POINT_LIGHTS).
const MAX_POINT_LIGHTS: usize = dfo_render::renderer::MAX_POINT_LIGHTS;
/// RMB ground tiles a block side (RMBLayout.RMBTilesPerBlock) and on a map pixel's side (WorldMapTileDim).
const TILES_PER_BLOCK: i32 = 16;
const TILES_PER_PIXEL: i32 = 128;
/// Metres round a town over which its levelled ground eases back to the sampled heights.
const BLEND: f32 = 64.0;
/// The calendar season the sky reads (Fall 0, Spring 1, Summer 2, Winter 3).
// shortcut: always summer, as dfo-scene's climate swaps are; take the world's date when the seam carries one.
const SUMMER: i32 = 2;

/// Out under the sky, in a dungeon, or inside a building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Exterior,
    Dungeon,
    Interior,
}

/// One place, loaded.
pub struct Loaded {
    pub textures: Vec<TextureData>,
    pub scene: SceneData,
    pub entry: Pose,
    pub kind: Kind,
    /// dfo-scene's ambient for the place: a dungeon's, a room's, or daylight's.
    pub ambient: [f32; 3],
    /// A dungeon's or a room's point lights; the nearest are lit each turn.
    pub lights: Vec<PointLight>,
    /// The climate's sky base (MAPS), for the classic sky over an exterior.
    pub sky_base: Option<i32>,
}

impl Loaded {
    fn from_built(b: Built, kind: Kind) -> Loaded {
        Loaded {
            textures: b.textures.into_iter().map(|t| TextureData::plain(t.key, t.width, t.height, t.rgba)).collect(),
            scene: b.scene,
            entry: Pose { eye: b.eye, yaw: b.yaw, pitch: b.pitch },
            kind,
            ambient: b.ambient,
            lights: b
                .lights
                .iter()
                .map(|l| PointLight { pos: l.pos.map(|v| v as f32), range: l.range as f32, color: l.color })
                .collect(),
            sky_base: None,
        }
    }

    /// Move everything by `t` metres.
    fn shift(&mut self, t: [f32; 3]) {
        shift_scene(&mut self.scene, t);
        add(&mut self.entry.eye, t);
        for l in &mut self.lights {
            add(&mut l.pos, t);
        }
    }

    /// The renderer's clear inside (`Renderer::set_inside`): a dungeon and a room clear to black and draw no sky, as
    /// the JS's CameraClearManager does.
    pub fn inside(&self) -> Option<[f32; 3]> {
        (self.kind != Kind::Exterior).then_some([0.0; 3])
    }

    /// The lights and fog seen from `eye`. A dungeon: dungeon.js's frame (its block lights round the eye, black fog).
    /// A room: its own lamps' colours, the nearest 16. Outside: the day's sun.
    pub fn lighting(&self, eye: [f32; 3]) -> Lighting {
        match self.kind {
            Kind::Exterior => exterior_lighting(self.ambient),
            // shortcut: no player torch yet; its light comes from the server's state of the player's hands.
            Kind::Dungeon => dungeon_lighting(self.ambient, &self.lights, eye, &[]),
            Kind::Interior => Lighting {
                ambient: self.ambient,
                points: nearest_lights(&self.lights, eye, MAX_POINT_LIGHTS, 0.0),
                // BB_FS uTint is the scene's ambient: a flat has no normal to take more.
                flat_tint: self.ambient,
                ..Lighting::default()
            },
        }
    }
}

/// The classic sky (SKY##.DAT) over climate `sky_base` at `minute` of the day: the day frame for the time, in fair
/// weather. None at night.
// shortcut: no night sky (NITE??I0.IMG with its stars) and no weather; the fallback sky draws at night.
pub fn classic_sky(arena2: &Path, sky_base: i32, minute: u16) -> Option<SkyPanorama> {
    let frame = sky_frame_for_time(minute as i32, 0)?;
    let name = SkyFile::index_to_file_name(sky_index(sky_base, 0, SUMMER));
    let bytes = read_arena2(arena2, &name).ok()?;
    SkyPanorama::day(&SkyFile::load(&bytes, &name)?, frame)
}

/// The day frame `classic_sky` draws at `minute`, so a caller loads a new sky only when it changes.
pub fn sky_frame(minute: u16) -> Option<i32> {
    sky_frame_for_time(minute as i32, 0)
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

pub fn exterior_lighting(ambient: [f32; 3]) -> Lighting {
    let d = [0.4f32, 0.8, -0.45];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.7,
        ambient,
        flat_tint: ambient,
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
        Place::Block { name } => {
            let b = dfo_scene::load_block(arena2, name)?;
            let kind = if b.place == dfo_scene::Place::Dungeon { Kind::Dungeon } else { Kind::Exterior };
            Ok(Loaded::from_built(b, kind))
        }
        Place::Exterior { region, location } => {
            let [m, c, p] = maps_bytes(arena2)?;
            let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
            let loc = self::location(&maps, region, location)?;
            let mut town = Loaded::from_built(dfo_scene::load_town(arena2, region, location)?, Kind::Exterior);
            town.sky_base = Some(loc.climate.sky_base);
            if ground {
                on_ground(arena2, &loc, town)
            } else {
                Ok(town)
            }
        }
        // The online world's size for the dungeon (dungeonLocationFor's online arm), as the game lays it.
        Place::Dungeon { region, location } => {
            Ok(Loaded::from_built(dfo_scene::load_dungeon(arena2, region, location, true)?, Kind::Dungeon))
        }
        Place::Interior { block, record } => {
            Ok(Loaded::from_built(dfo_scene::load_interior(arena2, block, *record as usize)?, Kind::Interior))
        }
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

/// The town on its map pixel's ground: the pixel's terrain, the town centred on it as DFU's terrain helper places a
/// location, both lifted so the town stands on the ground's height under it.
// shortcut: the ground under the town is levelled flat and eased back to the sampled heights over BLEND metres round
// it, not DFU's BlendLocationTerrain; no roads and no nature flats. Take dfo-terrain's location flattening when it
// lands.
fn on_ground(arena2: &Path, loc: &dfo_assets::maps::Location, mut town: Loaded) -> Result<Loaded, String> {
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
    fn a_dungeon_is_dfo_scenes_whole_dungeon_lit_by_its_rules() {
        let Some(a) = arena2() else { return };
        let place = Place::Dungeon { region: "Daggerfall".into(), location: "Privateer's Hold".into() };
        let d = load(&a, &place, false).unwrap();
        let built = dfo_scene::load_dungeon(&a, "Daggerfall", "Privateer's Hold", true).unwrap();
        assert_eq!((d.kind, d.entry.eye, d.scene.meshes.len()), (Kind::Dungeon, built.eye, built.scene.meshes.len()));
        assert_eq!(d.inside(), Some([0.0; 3]), "no sky in a dungeon");
        let l = d.lighting(d.entry.eye);
        assert_eq!(l.ambient, built.ambient);
        assert!(matches!(l.fog, Fog::Exp { .. }) && !l.points.is_empty() && l.points.len() <= MAX_POINT_LIGHTS);
    }

    #[test]
    fn a_room_is_lit_by_its_own_lamps() {
        let Some(a) = arena2() else { return };
        let room = load(&a, &Place::Interior { block: "TVRNAS03.RMB".into(), record: 0 }, false).unwrap();
        let built = dfo_scene::load_interior(&a, "TVRNAS03.RMB", 0).unwrap();
        assert_eq!(room.kind, Kind::Interior);
        assert!(room.inside().is_some());
        let l = room.lighting(room.entry.eye);
        assert_eq!(l.ambient, built.ambient);
        assert_eq!(l.points.len(), built.lights.len().min(MAX_POINT_LIGHTS));
        assert!(l.points.iter().all(|p| built.lights.iter().any(|b| b.color == p.color)), "the lamps' own colours");
    }

    #[test]
    fn a_town_has_its_climates_sky_by_day_only() {
        let Some(a) = arena2() else { return };
        let town = load(&a, &Place::Exterior { region: "Daggerfall".into(), location: "Arkbridge".into() }, false);
        let base = town.unwrap().sky_base.expect("a town's climate has a sky");
        let noon = classic_sky(&a, base, 720).expect("a day sky at noon");
        assert_eq!(noon.width, 1024);
        assert!(classic_sky(&a, base, 0).is_none(), "no classic night sky yet");
        assert_ne!(sky_frame(720), sky_frame(9 * 60));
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
