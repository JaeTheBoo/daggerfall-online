//! A [`Place`] turned into what the renderer draws: an ARENA2 block, a town on its map pixel's ground, a whole
//! dungeon or a building's interior, laid out by dfo-scene and dfo-terrain. The camera's entry is where the JS puts
//! the player (a dungeon's start marker, a town's spawn, a room's door).

use std::path::Path;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, Location, MapsFile};
use dfo_assets::sky::SkyFile;
use dfo_intent::{world_pixel_key, Place, Pose};
use dfo_render::lights::{dungeon_lighting, nearest_lights, player_torch_light, TORCH_OFFSET};
use dfo_render::sky::{sky_frame_for_time, sky_index};
use dfo_render::{Fog, Lighting, PointLight, SceneData, SkyPanorama};
use dfo_scene::build::{load_site, read_arena2, EYE_HEIGHT};
use dfo_scene::dungeon::{online_size, DungeonSite};
use dfo_scene::Built;
use dfo_terrain::{in_bay, TERRAIN_SIZE};

use crate::exterior::Ground;
use crate::world::TextureData;

/// The renderer's point-light slots (renderer.js MAX_POINT_LIGHTS).
const MAX_POINT_LIGHTS: usize = dfo_render::renderer::MAX_POINT_LIGHTS;
/// dfo-scene's daylight ambient for a town (build.rs DAYLIGHT_AMBIENT), for bare ground past the Bay.
const DAYLIGHT_AMBIENT: f32 = 0.45;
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
    /// An exterior on the world's ground: the pixels about the camera, rebuilt as it crosses them.
    pub ground: Option<Ground>,
}

impl Loaded {
    pub fn from_built(b: Built, kind: Kind) -> Loaded {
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
            ground: None,
        }
    }

    /// Move everything by `t` metres.
    pub fn shift(&mut self, t: [f32; 3]) {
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

    /// The lights and fog seen from `eye`, the player facing `yaw` with a white light of `torch` metres in hand (it
    /// rides first, before the place's own). A dungeon: dungeon.js's frame (its block lights round the eye, black
    /// fog). A room: worldModes.js's (its own lamps' colours, the nearest). Outside: the day's sun.
    pub fn lighting(&self, eye: [f32; 3], yaw: f32, torch: f32) -> Lighting {
        let feet = [eye[0], eye[1] - EYE_HEIGHT as f32, eye[2]];
        let hand = player_torch_light(feet, yaw, torch, TORCH_OFFSET, [1.0; 3]);
        match self.kind {
            Kind::Exterior => exterior_lighting(self.ambient),
            // dungeon_lighting sets every light's colour to the dungeon's own.
            Kind::Dungeon => dungeon_lighting(self.ambient, &self.lights, eye, hand.as_slice()),
            Kind::Interior => {
                let mut points: Vec<PointLight> = hand.into_iter().collect();
                points.extend(nearest_lights(&self.lights, eye, MAX_POINT_LIGHTS, 0.0));
                points.truncate(MAX_POINT_LIGHTS);
                // BB_FS uTint is the scene's ambient: a flat has no normal to take more.
                Lighting { ambient: self.ambient, points, flat_tint: self.ambient, ..Lighting::default() }
            }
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
/// (`--town`). A place of the world is found by its world pixel (worldPlaces.js): on the Bay the game's own row on it,
/// past the Bay its lair or its bare ground.
pub fn load(arena2: &Path, place: &Place, ground: bool) -> Result<Loaded, String> {
    match place {
        Place::Block { name } => {
            let b = dfo_scene::load_block(arena2, name)?;
            let kind = if b.place == dfo_scene::Place::Dungeon { Kind::Dungeon } else { Kind::Exterior };
            Ok(Loaded::from_built(b, kind))
        }
        Place::Exterior { .. } | Place::Dungeon { .. } => match (bay_row(arena2, place)?, place.pixel()) {
            (Some(loc), _) => load_bay(arena2, &loc, place, ground),
            (None, Some(pixel)) => load_off_row(arena2, place, pixel, ground),
            (None, None) => Err(format!("no place stands at {place:?}")),
        },
        Place::Interior { block, record } => {
            Ok(Loaded::from_built(dfo_scene::load_interior(arena2, block, *record as usize)?, Kind::Interior))
        }
    }
}

/// The Bay's own location for a place of the world: the MAPS.BSA row on its pixel (a dungeon's own kind first, else
/// the first, as the game's location index keeps one a pixel). None past the Bay or on a pixel with no row.
fn bay_row(arena2: &Path, place: &Place) -> Result<Option<Location>, String> {
    let (Place::Exterior { region, location, .. } | Place::Dungeon { region, location, .. }) = place else {
        return Ok(None);
    };
    if place.pixel().is_some_and(|(px, py)| !in_bay(px, py)) {
        return Ok(None);
    }
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let Some((px, py)) = place.pixel() else {
        // BAY-OWN: a place with no world pixel (the viewer's `Region/Location`) is the Bay's by its names.
        return self::location(&maps, region, location).map(Some);
    };
    let key = world_pixel_key(px, py);
    let kind = match place {
        Place::Dungeon { kind, .. } => Some(*kind as u32),
        _ => None,
    };
    let mut first = None;
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        for (l, e) in reg.map_table.iter().enumerate() {
            let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
            if world_pixel_key(x, y) != key {
                continue;
            }
            if kind.is_none_or(|k| k == e.location_type) {
                return maps.location_in(&reg, r, l).map(Some).map_err(|e| e.0);
            }
            first = first.or(Some((r, l)));
        }
    }
    let Some((r, l)) = first else { return Ok(None) };
    maps.location_in(&maps.region(r).map_err(|e| e.0)?, r, l).map(Some).map_err(|e| e.0)
}

/// A place on the Bay: its town on its ground, or its dungeon at the online world's size (dungeonLocationFor's online
/// arm).
fn load_bay(arena2: &Path, loc: &Location, place: &Place, ground: bool) -> Result<Loaded, String> {
    if let Place::Dungeon { .. } = place {
        let site = DungeonSite::of_location(loc).ok_or_else(|| format!("{} has no dungeon", loc.name))?;
        let built = load_site(arena2, &site, online_size(&site, false))?;
        return Ok(Loaded::from_built(built, Kind::Dungeon));
    }
    // shortcut: dfo-scene lays a town by its names, so a second town of the same name in its region lays the first;
    // pass the row once dfo-scene takes a Location.
    let mut town = Loaded::from_built(dfo_scene::load_town(arena2, &loc.region_name, &loc.name)?, Kind::Exterior);
    town.sky_base = Some(loc.climate.sky_base);
    if ground {
        match Ground::new(arena2, loc, &mut town) {
            Ok(g) => stand_on(&mut town, g),
            Err(e) => eprintln!("dfo-app: {} stands alone, with no ground ({e})", loc.name),
        }
    }
    Ok(town)
}

/// A pixel the game's rows leave empty: an exterior is its bare ground, anywhere; a dungeon past the Bay is the lair of
/// its kind on the pixel's lair cell (lairs stand past the Bay only, tamrielPlacesHost.js lairAt).
// shortcut: a capital's, an Arena place's or the countryside's town and dungeon past the Bay are not laid out here
// (tamrielPlacesHost.js); only the lairs and the bare ground are. Add them when dfo-scene ports those builders.
fn load_off_row(arena2: &Path, place: &Place, (px, py): (i32, i32), ground: bool) -> Result<Loaded, String> {
    if matches!(place, Place::Dungeon { .. }) && in_bay(px, py) {
        return Err(format!("no dungeon on the Bay's pixel ({px}, {py})"));
    }
    let g = Ground::open(arena2, (px, py))?;
    if let Place::Dungeon { kind, .. } = place {
        let built = dfo_scene::build::load_lair(arena2, px, py, *kind as u32, g.climate()?)?;
        return Ok(Loaded::from_built(built, Kind::Dungeon));
    }
    if !ground {
        return Err("a pixel with no town has no blocks to stand alone: give its ground".into());
    }
    let half = (TERRAIN_SIZE / 2.0) as f32;
    let mut out = Loaded {
        textures: Vec::new(),
        scene: SceneData::default(),
        entry: Pose { eye: [half, (g.middle_height()? + EYE_HEIGHT) as f32, half], yaw: 0.0, pitch: 0.0 },
        kind: Kind::Exterior,
        ambient: [DAYLIGHT_AMBIENT; 3],
        lights: Vec::new(),
        sky_base: Some(world_climate_settings(g.climate()?).sky_base),
        ground: None,
    };
    stand_on(&mut out, g);
    match out.ground {
        Some(_) => Ok(out),
        None => Err(format!("the ground at ({px}, {py}) did not build")),
    }
}

/// Put `town` on ground `g` about its entry; when that ground will not build, the town stands alone.
pub fn stand_on(town: &mut Loaded, mut g: Ground) {
    match g.follow(town.entry.eye) {
        Ok(Some((scene, textures))) => {
            town.scene = scene;
            town.textures.extend(textures);
            town.ground = Some(g);
        }
        r => {
            let why = r.err().unwrap_or_else(|| "it built nothing".into());
            eprintln!("dfo-app: the place stands alone, with no ground ({why})");
            town.scene = g.into_town();
        }
    }
}

fn location(maps: &MapsFile, region: &str, location: &str) -> Result<dfo_assets::maps::Location, String> {
    let r = maps.region_index(region).ok_or_else(|| format!("no region {region}"))?;
    let reg = maps.region(r).map_err(|e| e.0)?;
    let l = reg.location_by_name(location).ok_or_else(|| format!("no location {location} in {region}"))?;
    maps.location_in(&reg, r, l).map_err(|e| e.0)
}

pub(crate) fn maps_bytes(arena2: &Path) -> Result<[Vec<u8>; 3], String> {
    Ok([read_arena2(arena2, "MAPS.BSA")?, read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::{BillboardBatch, MeshData, TexKey, IDENTITY};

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

    /// A Bay place by its pixel, as a server names it, and its names.
    fn bay_place(a: &Path, region: &str, location: &str, dungeon: bool) -> Place {
        let [m, c, p] = maps_bytes(a).unwrap();
        let loc = self::location(&MapsFile::new(&m, &c, &p).unwrap(), region, location).unwrap();
        let t = loc.map_table_data;
        let (px, py) = longitude_latitude_to_map_pixel(t.longitude as i32, t.latitude as i32);
        let (region, location) = (region.to_owned(), location.to_owned());
        match dungeon {
            true => Place::Dungeon { px, py, kind: t.location_type as u8, region, location },
            false => Place::Exterior { px, py, region, location },
        }
    }

    /// A lair's pixel past the Bay (its cell's one site) and a kind with templates.
    fn lair_past_the_bay() -> Place {
        let c = dfo_scene::dungeon::lair_cell_of(-300, 250).unwrap();
        let (px, py) = dfo_scene::dungeon::lair_site(c);
        assert!(!in_bay(px, py));
        Place::Dungeon { px, py, kind: 7, region: "Skyrim".into(), location: "a lair".into() }
    }

    #[test]
    fn a_dungeon_is_dfo_scenes_whole_dungeon_lit_by_its_rules() {
        let Some(a) = arena2() else { return };
        let place = bay_place(&a, "Daggerfall", "Privateer's Hold", true);
        let d = load(&a, &place, false).unwrap();
        let built = dfo_scene::load_dungeon(&a, "Daggerfall", "Privateer's Hold", true).unwrap();
        assert_eq!((d.kind, d.entry.eye, d.scene.meshes.len()), (Kind::Dungeon, built.eye, built.scene.meshes.len()));
        assert_eq!(d.inside(), Some([0.0; 3]), "no sky in a dungeon");
        let l = d.lighting(d.entry.eye, 0.0, 0.0);
        assert_eq!(l.ambient, built.ambient);
        assert!(matches!(l.fog, Fog::Exp { .. }) && !l.points.is_empty() && l.points.len() <= MAX_POINT_LIGHTS);
        // A lit torch rides first, at the left hand 1.2 m over the feet, turned with the player: facing east (+x),
        // forward is +x and the left hand is +z. The block lights follow it, the farthest cut.
        let e = d.entry.eye;
        let lit = d.lighting(e, std::f32::consts::FRAC_PI_2, 14.0);
        let t = lit.points[0];
        let want = [e[0] + TORCH_OFFSET.forward, e[1] - EYE_HEIGHT as f32 + TORCH_OFFSET.up, e[2] + TORCH_OFFSET.left];
        assert!(t.pos.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{:?} not {want:?}", t.pos);
        assert_eq!(t.range, 14.0);
        let block: Vec<_> = l.points.iter().map(|p| (p.pos, p.range)).collect();
        let after: Vec<_> = lit.points[1..].iter().map(|p| (p.pos, p.range)).collect();
        assert_eq!(after[..], block[..after.len()]);
    }

    #[test]
    fn a_room_is_lit_by_its_own_lamps() {
        let Some(a) = arena2() else { return };
        let room = load(&a, &Place::Interior { block: "TVRNAS03.RMB".into(), record: 0 }, false).unwrap();
        let built = dfo_scene::load_interior(&a, "TVRNAS03.RMB", 0).unwrap();
        assert_eq!(room.kind, Kind::Interior);
        assert!(room.inside().is_some());
        let l = room.lighting(room.entry.eye, 0.0, 0.0);
        assert_eq!(l.ambient, built.ambient);
        assert_eq!(l.points.len(), built.lights.len().min(MAX_POINT_LIGHTS));
        assert_eq!(
            room.lighting(room.entry.eye, 0.0, 14.0).points[0].color,
            [1.0; 3],
            "a held torch lights a room too"
        );
        assert!(l.points.iter().all(|p| built.lights.iter().any(|b| b.color == p.color)), "the lamps' own colours");
    }

    #[test]
    fn a_town_has_its_climates_sky_by_day_only() {
        let Some(a) = arena2() else { return };
        // BAY-OWN: the viewer's names alone, no world pixel.
        let named = Place::Exterior { px: i32::MAX, py: 0, region: "Daggerfall".into(), location: "Arkbridge".into() };
        let town = load(&a, &named, false);
        let base = town.unwrap().sky_base.expect("a town's climate has a sky");
        let noon = classic_sky(&a, base, 720).expect("a day sky at noon");
        assert_eq!(noon.width, 1024);
        assert!(classic_sky(&a, base, 0).is_none(), "no classic night sky yet");
        assert_ne!(sky_frame(720), sky_frame(9 * 60));
    }

    #[test]
    fn a_town_on_its_ground_stands_at_the_ground_height() {
        let Some(a) = arena2() else { return };
        if !dfo_terrain::continent::default_path().exists() {
            eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
            return;
        }
        let place = bay_place(&a, "Daggerfall", "Daggerfall", false);
        let bare = load(&a, &place, false).unwrap();
        let on = load(&a, &place, true).unwrap();
        assert_eq!(on.scene.meshes.len(), bare.scene.meshes.len() + 25, "plus the near ring's ground");
        let lift = on.entry.eye[1] - bare.entry.eye[1];
        assert!(lift > 0.0, "the town rose onto its ground: {lift}");
    }

    #[test]
    fn a_place_is_found_by_its_pixel_not_its_names() {
        let Some(a) = arena2() else { return };
        let Place::Dungeon { px, py, kind, .. } = bay_place(&a, "Daggerfall", "Privateer's Hold", true) else {
            unreachable!()
        };
        let renamed = Place::Dungeon { px, py, kind, region: "Wrong".into(), location: "Wrong".into() };
        let want = dfo_scene::load_dungeon(&a, "Daggerfall", "Privateer's Hold", true).unwrap();
        assert_eq!(load(&a, &renamed, false).unwrap().entry.eye, want.eye);
    }

    #[test]
    fn a_lair_past_the_bay_loads_as_dfo_scene_lays_it() {
        let Some(a) = arena2() else { return };
        if !dfo_terrain::continent::default_path().exists() {
            eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
            return;
        }
        let place = lair_past_the_bay();
        let Place::Dungeon { px, py, kind, .. } = place else { unreachable!() };
        let d = load(&a, &place, false).unwrap();
        let climate = Ground::open(&a, (px, py)).unwrap().climate().unwrap();
        let want = dfo_scene::build::load_lair(&a, px, py, kind as u32, climate).unwrap();
        assert_eq!((d.kind, d.entry.eye, d.scene.meshes.len()), (Kind::Dungeon, want.eye, want.scene.meshes.len()));
        // Its ground past the Bay, bare: no town blocks there to stand alone.
        let out = Place::Exterior { px, py, region: "Skyrim".into(), location: "a lair".into() };
        let e = load(&a, &out, true).unwrap();
        assert_eq!((e.kind, e.scene.meshes.len()), (Kind::Exterior, 25));
        assert!(e.ground.is_some() && e.sky_base.is_some() && e.entry.eye[1] > 0.0);
        assert!(load(&a, &out, false).is_err());
    }

    #[test]
    fn a_bay_pixel_with_no_town_is_bare_ground_not_a_name() {
        let Some(a) = arena2() else { return };
        if !dfo_terrain::continent::default_path().exists() {
            return;
        }
        let empty = || (String::new(), String::new());
        let ((region, location), (r2, l2)) = (empty(), empty());
        let wild = load(&a, &Place::Exterior { px: 500, py: 200, region, location }, true).unwrap();
        assert_eq!((wild.kind, wild.scene.meshes.len()), (Kind::Exterior, 25));
        assert!(load(&a, &Place::Dungeon { px: 500, py: 200, kind: 7, region: r2, location: l2 }, false).is_err());
    }
}
