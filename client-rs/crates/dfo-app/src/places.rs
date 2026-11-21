//! A [`Place`] turned into what the renderer draws: an ARENA2 block, a town on its map pixel's ground, a whole
//! dungeon or a building's interior, laid out by dfo-scene and dfo-terrain. The camera's entry is where the JS puts
//! the player (a dungeon's start marker, a town's spawn, a room's door).

use std::path::Path;
use std::sync::OnceLock;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, Location, MapsFile};
use dfo_assets::sky::SkyFile;
use dfo_intent::{world_pixel_key, Place, Pose};
use dfo_render::lights::{dungeon_lighting, nearest_lights, player_torch_light, TORCH_OFFSET};
use dfo_render::{Fog, Lighting, PointLight, SceneData, SkyPanorama};
use dfo_scene::build::{all_locations, lay_grid_with, load_site, read_arena2, EYE_HEIGHT};
use dfo_scene::dungeon::{online_size, DungeonSite};
use dfo_scene::makers::townwall::add_town_wall;
use dfo_scene::own::{own_for, OwnBake};
use dfo_scene::places::{arena_place_id, place_at_with, PlacesBake, Stand, Templates, TownGrid};
use dfo_scene::Built;
use dfo_terrain::{in_bay, TERRAIN_SIZE};

use crate::exterior::Ground;
use crate::world::TextureData;

/// The renderer's point-light slots (src/render/renderer.js MAX_POINT_LIGHTS).
const MAX_POINT_LIGHTS: usize = dfo_render::renderer::MAX_POINT_LIGHTS;
/// dfo-scene's daylight ambient for a town (build.rs DAYLIGHT_AMBIENT), for bare ground past the Bay.
const DAYLIGHT_AMBIENT: f32 = 0.45;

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
    /// A town's blocks for its town map (M outdoors).
    pub town: Option<TownMap>,
    /// A dungeon's action-door meshes (`Built::door_meshes`), the automap reveal's door buckets.
    pub door_meshes: Vec<usize>,
    /// A graveyard's headstones (pixelBuild.js pixelGraves): each one's scene box, numbered in the build's order.
    pub graves: Vec<StoneBox>,
    /// Each placed model's mesh and id (`Built::model_meshes`).
    pub model_meshes: Vec<(usize, u32)>,
    /// pkg-worldhosts: a town's street people (`Built::people`), out of the scene's billboards.
    pub people: Vec<dfo_scene::build::TownPerson>,
    /// pkg-worldhosts: the same people as billboards, for a town no lane takes them from (`people_back`).
    pub people_flats: Vec<dfo_render::BillboardBatch>,
}

/// A town's map: each grid cell's 64x64 automap bytes (row-major, empty where no block stands) and where block
/// (0, 0)'s corner stands in the world (x, z metres).
#[derive(Clone, Debug, Default)]
pub struct TownMap {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<u8>>,
    pub origin: [f32; 2],
    /// pkg-worldhosts: the town's Stable and Wagon Yard (src/scenes/pixelBuild.js `merchantYards`, merchantYardSites.js
    /// yardSitesOf), in the location's frame about `origin`.
    pub yards: Vec<dfo_worldrules::yards::YardSite>,
    /// The Arena's block's corner (world/arena/arenaCity.js ARENA_BLOCK), in the location's frame about `origin`.
    pub arena: Option<[f64; 2]>,
    /// The Imperial City's slice this town is (exteriorAutomapToggle.js `imperialSlice`), else None. // pkg-panels-open
    pub ic_slice: Option<i32>, // pkg-panels-open
    /// pkg-worldhosts: whose town it is, for its keepers' looks (None: a town with no MAPS.BSA row).
    pub folk: Option<crate::world::yards_host::TownFolk>,
    /// A port town's shipyard and lighthouse (world.js townPlacesFor `ports`, portSites.js portSitesOn), on what the
    /// yards left, in the location's frame about `origin`, each keyed `mapId:kind` (the beams' phase).
    pub ports: Vec<(String, dfo_worldrules::yards::YardSite)>,
}

impl TownMap {
    /// The town map of `grid`: each cell's block as `lay_grid_with` resolves it (the port's own first, then
    /// BLOCKS.BSA), at the world origin. `port` is the sea's bearing and the town's pinned cells where it stands the
    /// port's places ([`port_of`]).
    pub fn of(
        blocks: &BlocksFile,
        grid: &TownGrid,
        own: Option<&OwnBake>,
        arch3d: Option<&[u8]>,
        port: Option<PortIn>,
    ) -> TownMap {
        let cell = |raw: &String| {
            if let Some(rmb) = own.and_then(|o| o.blocks.get(raw)) {
                return rmb.fld_header.auto_map_data.clone();
            }
            let name = blocks.check_name(raw);
            let block = if name.is_empty() { None } else { blocks.block_by_name(&name).ok() };
            block.and_then(|b| b.rmb_block.map(|r| r.fld_header.auto_map_data)).unwrap_or_default()
        };
        let cells = grid.block_names.iter().take(grid.width * grid.height).map(cell).collect();
        // pkg-worldhosts: the yards' law over the town's blocks (merchantYardSites.js yardSitesOf), measured as
        // world.js townPlacesFor measures them (merchantYardSites.js yardMeasuresOf).
        let rmb = |raw: &String| -> Option<dfo_assets::blocks::RmbBlock> {
            if let Some(r) = own.and_then(|o| o.blocks.get(raw)) {
                return Some(r.clone());
            }
            let name = blocks.check_name(raw);
            (!name.is_empty()).then(|| blocks.block_by_name(&name).ok()).flatten().and_then(|b| b.rmb_block)
        };
        let laid = grid.block_names.iter().take(grid.width * grid.height).enumerate().map(|(i, raw)| {
            let r = rmb(raw);
            let f = r.as_ref().map(|r| &r.fld_header);
            dfo_rulesj::town_yards_law::TownBlock {
                x: i % grid.width.max(1),
                y: i / grid.width.max(1),
                name: Some(raw.clone()),
                auto_map: f.map(|f| f.auto_map_data.clone()).filter(|a| !a.is_empty()),
                tiles: f.map(|f| {
                    let g = &f.ground_data.ground_tiles;
                    g.iter().map(|col| col.iter().map(|t| u32::from(t.texture_record)).collect()).collect()
                }),
            }
        });
        let layout =
            dfo_rulesj::town_yards_law::TownLayout { width: grid.width, height: grid.height, blocks: laid.collect() };
        let measured: Vec<_> = grid
            .block_names
            .iter()
            .take(grid.width * grid.height)
            .enumerate()
            .map(|(i, raw)| {
                let mut b = measured_block(i % grid.width.max(1), i / grid.width.max(1), raw, rmb(raw).as_ref());
                // pkg-winrows-mapyards: rmbLayout.js layoutRmbBlock `windmills` - Kamer's placed mills, never on a
                // block served from world data (the port's own)
                if !own.is_some_and(|o| o.blocks.contains_key(raw)) {
                    b.windmills = windmills_for(&blocks.check_name(raw));
                }
                // pkg-winrows-yards2
                lay_block_mills(
                    &mut b,
                    &blocks.check_name(raw),
                    own.is_some_and(|o| o.blocks.contains_key(raw)),
                    rmb(raw).as_ref(),
                );
                // pkg-winrows-yards2 end
                b
            })
            .collect();
        let mut host = ArchMeasures::new(arch3d);
        let measures = dfo_rulesj::town_yards_law::yard_measures(&measured, &mut host);
        // world.js townPlacesFor: one ground, the yards placed on it, then a port's two places on what they left
        let mut g = dfo_rulesj::town_yards_law::town_ground(&layout, &measures, None, None);
        let yards = g.as_mut().map_or_else(Vec::new, dfo_worldrules::yards::yard_sites_on);
        let ports = match (g.as_mut(), port) {
            (Some(g), Some(p)) => {
                use dfo_rulesn::port_sites::{port_sites_on, sea_field, town_sea_of};
                let b = Some(p.bearing);
                let field = sea_field(g.width, g.height, Some(&town_sea_of(&layout, b)), b);
                let sites = port_sites_on(g, &field, p.near.as_ref());
                sites.into_iter().map(|s| (format!("{}:{}", p.map_id, s.site.kind), s.site)).collect()
            }
            _ => Vec::new(),
        };
        // pixelBuild.js arenaOrigin: the colosseum's block's corner, in the town's frame about `origin`
        let side = dfo_scene::build::RMB_SIDE;
        let w = grid.width.max(1);
        let arena =
            grid.block_names.iter().take(grid.width * grid.height).position(|b| b.eq_ignore_ascii_case(ARENA_BLOCK));
        let arena = arena.map(|i| [(i % w) as f64 * side, (i / w) as f64 * side]);
        TownMap {
            width: grid.width,
            height: grid.height,
            cells,
            origin: [0.0; 2],
            yards,
            ic_slice: None,
            folk: None,
            arena,
            ports,
        }
    }
}

/// A port town's sea bearing, its pinned cells (portSites.js PORT_PLACES_NEAR's row) and its map id, for
/// [`TownMap::of`].
pub struct PortIn {
    pub bearing: [i64; 2],
    pub near: Option<dfo_rulesn::port_sites::PortNear>,
    pub map_id: u32,
}

/// world.js openSea's Bay half, read once for every town and every builder thread (None without the game's maps).
fn bay_sea(arena2: &Path) -> Option<&'static crate::hosts::exterior::bounty::BayGround> {
    static SEA: OnceLock<Option<crate::hosts::exterior::bounty::BayGround>> = OnceLock::new();
    SEA.get_or_init(|| crate::hosts::exterior::bounty::BayGround::load(arena2).ok()).as_ref()
}

/// world.js townPlacesFor's port: where `loc` stands the port's places (portOnSea, portSites.js portTownOnSea: a port
/// by its own data that the open sea bears on), the sea's bearing off the map and the town's pinned cells.
// shortcut: the open sea is the Bay's map's alone (bounty.rs BayGround), so past the Bay no town stands a shipyard or a
// lighthouse yet; read the continent's sea (world.js openSea past the map) when the rules crates carry it.
pub fn port_of(arena2: &Path, loc: &Location) -> Option<PortIn> {
    use dfo_rulesn::port_sites::{port_town_on_sea, sea_bearing, PortNear, PortTable, PortTownLoc};
    let sea = bay_sea(arena2)?;
    let is_sea = |x: f64, y: f64| sea.open_sea(x as i32, y as i32);
    let t = &loc.map_table_data;
    let id = t.map_id as u32;
    let map_id = f64::from(id);
    let at = PortTownLoc {
        table: Some(PortTable { map_id, longitude: f64::from(t.longitude), latitude: f64::from(t.latitude) }),
        port_town_and_unknown: Some(f64::from(loc.exterior.exterior_data.port_town_and_unknown)),
    };
    if !port_town_on_sea(&at, |m| dfo_rulesc::systems::travel::ports::has_port(Some(m)), is_sea) {
        return None;
    }
    let (x, y) = longitude_latitude_to_map_pixel(t.longitude as i32, t.latitude as i32);
    // BAY-OWN: PORT_PLACES_NEAR, Westhead Moor's shipyard in the classic layout the client lays
    let near = (map_id == 1_368_614_887.0).then_some(PortNear { shipyard: Some([156.0, 406.0]), lighthouse: None });
    Some(PortIn { bearing: sea_bearing(f64::from(x), f64::from(y), is_sea), near, map_id: id })
}

/// DFLocation.BuildingTypes.Palace (world.js palaceIn).
const PALACE_BUILDING: u8 = 0x18;
/// world/arena/arenaCity.js ARENA_BLOCK.
const ARENA_BLOCK: &str = "ARENADAG.RMB";

/// pkg-worldhosts: a town block as world.js townPlacesFor hands it to yardMeasuresOf - its models (a building's, by its
/// subrecord, `recordIndex`), its flats (collectBlockFlats) and whether it is left whole (`closedBlock`: the Arena's
/// block or a palace's, world.js palaceIn). Origin (x, y) * RMB_SIDE (locationLayout.js).
/// The mills are laid by `lay_block_mills`.
fn measured_block(
    x: usize,
    y: usize,
    raw: &str,
    rmb: Option<&dfo_assets::blocks::RmbBlock>,
) -> dfo_rulesj::town_yards_law::MeasuredBlock {
    use dfo_rulesj::town_yards_law::{LayoutModel, MeasuredBlock};
    let side = dfo_scene::build::RMB_SIDE;
    let mut b = MeasuredBlock {
        x: x as f64,
        y: y as f64,
        origin_x: x as f64 * side,
        origin_z: y as f64 * side,
        ..Default::default()
    };
    let Some(rmb) = rmb else { return b };
    let laid = dfo_scene::rmb::layout_rmb_block(rmb, 0);
    let mut owner = Vec::new();
    for (i, sub) in rmb.sub_records.iter().enumerate() {
        owner.extend(std::iter::repeat_n(Some(i as u32), sub.exterior.block3d_object_records.len()));
    }
    b.models = laid
        .models
        .iter()
        .enumerate()
        .map(|(k, m)| LayoutModel {
            model_id: m.model_id,
            matrix: m.matrix.map(f64::from),
            record_index: owner.get(k).copied().flatten(),
        })
        .collect();
    b.flats = laid.flats.iter().map(|f| [f.pos[0], f.pos[2]]).collect();
    let list = &rmb.fld_header.building_data_list;
    let n = list.len().min(rmb.sub_records.len());
    b.closed = raw.eq_ignore_ascii_case(ARENA_BLOCK) || list[..n].iter().any(|d| d.building_type == PALACE_BUILDING);
    b
}

// pkg-winrows-mapyards
/// rmbLayout.js `windmillsFor`: each of Kamer's mills placed on a block by name, its subrecord's frame times its own.
fn windmills_for(block: &str) -> Vec<[f64; 16]> {
    use dfo_assets::blocks::{RMB_DIMENSION, ROTATION_DIVISOR};
    use dfo_scene::mat::{multiply, trs};
    let gs = dfo_scene::GLOBAL_SCALE;
    dfo_scene::windmill::PLACEMENTS
        .iter()
        .filter(|p| p.block == block)
        .map(|p| {
            let sub = trs(
                [f64::from(p.sub_x) * gs, 0.0, f64::from(RMB_DIMENSION - p.sub_z) * gs],
                0.0,
                -f64::from(p.sub_rot) / ROTATION_DIVISOR,
                0.0,
                [1.0; 3],
            );
            let model = trs(
                [f64::from(p.x) * gs, -f64::from(p.y) * gs, f64::from(p.z) * gs],
                0.0,
                -f64::from(p.rot_y) / ROTATION_DIVISOR,
                0.0,
                [1.0; 3],
            );
            multiply(&sub, &model).map(f64::from)
        })
        .collect()
}

/// world.js townPlacesFor `millBox`: the mill body's box (windmillMesh.js BODY) under `at`.
fn mill_body_box(at: &dfo_scene::mat::Mat4) -> Option<[f64; 4]> {
    static BODY: std::sync::OnceLock<Vec<f64>> = std::sync::OnceLock::new();
    let p = BODY.get_or_init(|| dfo_scene::windmill::BODY.positions.iter().map(|&v| f64::from(v)).collect());
    dfo_rulesj::town_yards_law::placed_model_box(Some(p), None, &at.map(f64::from))
}
// pkg-winrows-mapyards end

// pkg-winrows-yards2
/// world.js townPlacesFor `custom`: a registered town model's own positions (customModels.js customModelFor over
/// townStandIns.js installTownStandIns: the paintings, Rosy's pieces and the RMB pack's pieces), None for any other id.
// shortcut: the capitals', chests' and city-wall fill's registered models are not measured by their geometry (they
// fall to ARCH3D's size); upgrade when dfo-app reads the whole custom-model registry.
fn custom_positions(id: u32) -> Option<Vec<f64>> {
    let m = dfo_scene::townstand::town_stand_in_model(id)?;
    Some(m.positions.iter().map(|&v| f64::from(v)).collect())
}

/// rmbLayout.js layoutRmbBlock with `enhanced` and `windmills` on (townPlacesFor measures that layout): a 41600 the
/// block's own records place is a mill, not a model, and each of Kamer's placed mills brings its building, on the
/// subrecord attachWindmillRecord adds.
fn lay_block_mills(
    b: &mut dfo_rulesj::town_yards_law::MeasuredBlock,
    block: &str,
    served: bool,
    rmb: Option<&dfo_assets::blocks::RmbBlock>,
) {
    use dfo_assets::blocks::{RMB_DIMENSION, ROTATION_DIVISOR};
    use dfo_scene::mat::{multiply, trs};
    const WINDMILL_MODEL_ID: u32 = 41600;
    let mut own = Vec::new();
    b.models.retain(|m| {
        let mill = m.model_id == WINDMILL_MODEL_ID;
        if mill {
            own.push(m.matrix);
        }
        !mill
    });
    if served {
        b.windmills.clear();
    } else {
        let gs = dfo_scene::GLOBAL_SCALE;
        let attach = rmb.map_or(0, |r| r.sub_records.len() as u32);
        for p in dfo_scene::windmill::PLACEMENTS.iter().filter(|p| p.block == block) {
            let sub = trs(
                [f64::from(p.sub_x) * gs, 0.0, f64::from(RMB_DIMENSION - p.sub_z) * gs],
                0.0,
                -f64::from(p.sub_rot) / ROTATION_DIVISOR,
                0.0,
                [1.0; 3],
            );
            let w = &p.building;
            let at = trs(
                [f64::from(w.x) * gs, -f64::from(w.y) * gs, f64::from(w.z) * gs],
                0.0,
                -f64::from(w.rot_y) / ROTATION_DIVISOR,
                0.0,
                [1.0; 3],
            );
            b.models.push(dfo_rulesj::town_yards_law::LayoutModel {
                model_id: w.model_id,
                matrix: multiply(&sub, &at).map(f64::from),
                record_index: Some(attach),
            });
        }
    }
    b.windmills.extend(own);
}
// pkg-winrows-yards2 end

/// pkg-worldhosts: yardMeasuresOf's measures (world.js townPlacesFor): a model's box its ARCH3D size's
/// (merchantYardSites.js placedModelBox `classic`, world.js dfMeshSize), read once a model.
struct ArchMeasures<'a> {
    arch: Option<dfo_assets::arch3d::Arch3dFile<'a>>,
    sizes: std::collections::HashMap<u32, Option<[f64; 3]>>,
    // pkg-winrows-yards2
    customs: std::collections::HashMap<u32, Option<Vec<f64>>>,
}

impl<'a> ArchMeasures<'a> {
    fn new(bytes: Option<&'a [u8]>) -> Self {
        ArchMeasures {
            arch: bytes.and_then(|b| dfo_assets::arch3d::Arch3dFile::new(b).ok()),
            sizes: Default::default(),
            customs: Default::default(),
        }
    }
}

impl dfo_rulesj::town_yards_law::MeasureHost for ArchMeasures<'_> {
    fn box_of(&mut self, id: u32, at: &dfo_scene::mat::Mat4) -> Option<[f64; 4]> {
        // pkg-winrows-yards2
        if let Some(p) = self.customs.entry(id).or_insert_with(|| custom_positions(id)).as_deref() {
            return dfo_rulesj::town_yards_law::placed_model_box(Some(p), None, &at.map(f64::from));
        }
        let id = dfo_scene::townstand::town_bed_of(id).map_or(id, |(m, _)| m);
        // pkg-winrows-yards2 end
        let arch = &mut self.arch;
        let size = *self.sizes.entry(id).or_insert_with(|| {
            let a = arch.as_mut()?;
            let i = a.record_index(id)?;
            a.mesh(i).ok().map(|m| m.size.map(f64::from))
        });
        dfo_rulesj::town_yards_law::placed_model_box(None, size, &at.map(f64::from))
    }
    fn field_of(&self, id: u32) -> Option<dfo_rulesj::town_yards_law::FieldSpec> {
        // pkg-winrows-yards2: flatFields.js flatFieldFor over townStandIns.js TOWN_CROP_FIELDS
        let f = dfo_scene::townstand::TOWN_CROP_FIELDS.iter().find(|f| f.0 == id)?;
        Some(dfo_rulesj::town_yards_law::FieldSpec { range_x: f.1, range_z: f.2, noise: f.4 })
    }
    fn mill_box(&mut self, at: &dfo_scene::mat::Mat4) -> Option<[f64; 4]> {
        mill_body_box(at)
    }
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
            town: None,
            door_meshes: b.door_meshes,
            graves: Vec::new(),
            model_meshes: b.model_meshes,
            people: b.people,
            people_flats: b.people_billboards,
        }
    }

    /// pkg-worldhosts: a town whose street people no lane stands (a ring neighbour's) draws them as billboards.
    pub fn people_back(&mut self) {
        self.scene.billboards.append(&mut self.people_flats);
        self.people.clear();
    }

    /// Move everything by `t` metres.
    pub fn shift(&mut self, t: [f32; 3]) {
        shift_scene(&mut self.scene, t);
        add(&mut self.entry.eye, t);
        for l in &mut self.lights {
            add(&mut l.pos, t);
        }
        if let Some(m) = &mut self.town {
            m.origin = [m.origin[0] + t[0], m.origin[1] + t[2]];
        }
        for b in &mut self.people_flats {
            b.bases.iter_mut().for_each(|v| add(v, t));
        }
        for p in &mut self.people {
            p.person.pos = [0, 1, 2].map(|i| p.person.pos[i] + f64::from(t[i]));
        }
    }

    /// The renderer's clear inside (`Renderer::set_inside`): a dungeon and a room clear to black and draw no sky, as
    /// the JS's CameraClearManager does.
    pub fn inside(&self) -> Option<[f32; 3]> {
        (self.kind != Kind::Exterior).then_some([0.0; 3])
    }

    /// The lights and fog seen from `eye`, the player facing `yaw` with a white light of `torch` metres in hand (it
    /// rides first, before the place's own). A dungeon: src/scenes/dungeon.js's frame (its block lights round the eye, black
    /// fog). A room: src/scenes/worldModes.js's (its own lamps' colours, the nearest). Outside: the day's sun.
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

/// The classic sky SKY`index`.DAT's day `frame` (outdoor.rs `sky_pick` picks both).
// shortcut: no night sky (NITE??I0.IMG with its stars); the fallback sky draws at night.
pub fn classic_sky(arena2: &Path, index: i32, frame: i32) -> Option<SkyPanorama> {
    let name = SkyFile::index_to_file_name(index);
    let bytes = read_arena2(arena2, &name).ok()?;
    SkyPanorama::day(&SkyFile::load(&bytes, &name)?, frame)
}

/// src/scenes/shared.js buildPanorama's night branch: NITE??I0.IMG through its palette, the stars laid on the index
/// bitmap from the sky's one `stars` sequence before the colours, across both halves. None when the file is missing.
pub fn night_sky(arena2: &Path, index: i32, stars: &mut dfo_render::NetRandom) -> Option<SkyPanorama> {
    use dfo_assets::baseimage::get_color32;
    let name = dfo_render::sky::night_sky_image_name(index);
    let mut img = dfo_assets::img::ImgFile::load(&read_arena2(arena2, &name).ok()?, &name, None).ok()?;
    let pal = img.palette_name();
    img.palette = dfo_assets::palette::DfPalette::from_file(&read_arena2(arena2, pal).ok()?, pal).ok()?;
    let mut bitmap = img.bitmap(0, 0)?.clone();
    dfo_render::sky::apply_night_stars(&mut bitmap.data, stars);
    let c = get_color32(&bitmap, &img.palette, None, 0, None, 255).ok()?;
    Some(SkyPanorama::night(c.width as u32, c.height as u32, &c.colors))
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
/// (`--town`). A place of the world is found by its world pixel (src/world/worldWide/worldPlaces.js): on the Bay the game's own row on it,
/// past the Bay its lair or its bare ground.
pub fn load(arena2: &Path, place: &Place, ground: bool) -> Result<Loaded, String> {
    match place {
        Place::Block { name } => {
            // pkg-dungeon-arena: the arena floor's made level (hosts/arena floor_of)
            if let Some((kind, banners)) = crate::hosts::arena::floor_of(name) {
                return Ok(Loaded::from_built(
                    dfo_scene::build::load_arena_floor(arena2, kind, banners)?,
                    Kind::Dungeon,
                ));
            }
            // pkg-dungeon-arena end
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
/// the last, as the game's location index keeps the last row it sets on a pixel). None past the Bay or on a pixel with
/// no row.
pub(crate) fn bay_row(arena2: &Path, place: &Place) -> Result<Option<Location>, String> {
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
    let (mut last, mut last_kind) = (None, None);
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        for (l, e) in reg.map_table.iter().enumerate() {
            let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
            if world_pixel_key(x, y) != key {
                continue;
            }
            if kind.is_some_and(|k| k == e.location_type) {
                last_kind = Some((r, l));
            }
            last = Some((r, l));
        }
    }
    let Some((r, l)) = last_kind.or(last) else { return Ok(None) };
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
    // One BLOCKS.BSA parse and one own bake serve both the town and its map.
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let (mut town, laid, grid, own) = bay_town(arena2, &blocks, loc)?;
    let arch3d = read_arena2(arena2, "ARCH3D.BSA").ok();
    town.town = Some(TownMap::of(&blocks, &grid, Some(&own), arch3d.as_deref(), port_of(arena2, loc)));
    // pkg-worldhosts: the town's folk for its keepers
    if let Some(t) = town.town.as_mut() {
        t.folk = Some(crate::world::yards_host::TownFolk::of(loc));
    }
    if ground {
        match Ground::new(arena2, &laid, &blocks, Some(&own), &mut town) {
            Ok(g) => {
                // the stones as the stamp stood them on the ground (the town's meshes, in their own order)
                if !town.graves.is_empty() {
                    town.graves = tombstone_boxes(g.town_scene(), &town.model_meshes);
                }
                stand_on(&mut town, g)
            }
            Err(e) => eprintln!("dfo-app: {} stands alone, with no ground ({e})", loc.name),
        }
    }
    Ok(town)
}

/// A headstone's box in the scene (min, max).
pub type StoneBox = ([f64; 3], [f64; 3]);

/// DFRegion.LocationTypes.Graveyard.
pub const GRAVEYARD: u32 = 12;

/// pixelBuild.js pixelGraves: each headstone model's box in the scene, in the build's order.
pub fn tombstone_boxes(scene: &SceneData, models: &[(usize, u32)]) -> Vec<StoneBox> {
    let mut out = Vec::new();
    for &(i, id) in models {
        if !dfo_rulesf::systems::searchables::is_tombstone_model(f64::from(id)) {
            continue;
        }
        let Some(m) = scene.meshes.get(i) else { continue };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in m.positions.chunks_exact(3) {
            let t = &m.model;
            for a in 0..3 {
                let v = f64::from(t[a] * p[0] + t[4 + a] * p[1] + t[8 + a] * p[2] + t[12 + a]);
                lo[a] = lo[a].min(v);
                hi[a] = hi[a].max(v);
            }
        }
        if lo[0] <= hi[0] {
            out.push((lo, hi));
        }
    }
    out
}

/// A Bay town laid from its row: the town, the row as it was laid for the stamp to read (a walled city's ring already
/// swapped, as wallBayCity does before setLocationTiles, not MAPS.BSA's row), its grid and its own blocks.
fn bay_town(
    arena2: &Path,
    blocks: &BlocksFile,
    loc: &Location,
) -> Result<(Loaded, Location, TownGrid, OwnBake), String> {
    let grid = dfo_scene::build::bay_town_grid(loc);
    let own = own_for(&grid.block_names);
    let mut town = Loaded::from_built(lay_grid_with(arena2, blocks, &grid, Some(&own))?, Kind::Exterior);
    town.sky_base = Some(loc.climate.sky_base);
    // SEARCH1: a Graveyard's headstones are searched (DFRegion LocationTypes.Graveyard, 12)
    if loc.map_table_data.location_type == GRAVEYARD {
        town.graves = tombstone_boxes(&town.scene, &town.model_meshes);
    }
    let mut laid = loc.clone();
    laid.exterior.exterior_data.block_names = grid.block_names.clone();
    Ok((town, laid, grid, own))
}

/// A town on world pixel (px, py) laid, for a neighbour in the ground's ring (src/scenes/pixelBuild.js builds each streamed
/// pixel's place): the town, the row its stamp reads, its own blocks and a capital slice's centre pixel. None where no
/// town stands.
pub(crate) fn town_on(arena2: &Path, blocks: &BlocksFile, px: i32, py: i32) -> Result<Option<RingPlace>, String> {
    if !in_bay(px, py) {
        let past = town_past_the_bay(arena2, blocks, px, py)?;
        return Ok(past.map(|(built, loc, _, own, capital)| {
            let mut town = Loaded::from_built(built, Kind::Exterior);
            town.people_back();
            (town, loc, own, capital)
        }));
    }
    let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
    let Some(loc) = bay_row(arena2, &place)? else { return Ok(None) };
    let (mut town, laid, _, own) = bay_town(arena2, blocks, &loc)?;
    town.people_back();
    Ok(Some((town, laid, own, None)))
}

/// A ring neighbour's town: laid, the row its stamp reads, its own blocks and a capital slice's centre pixel.
pub(crate) type RingPlace = (Loaded, Location, OwnBake, Option<(i32, i32)>);

/// A pixel the game's rows leave empty: an exterior is the town the world host stands past the Bay (a capital's slice,
/// an Arena place, the countryside's) on its ground, else its bare ground; a dungeon past the Bay is the lair of its
/// kind on the pixel's lair cell (lairs stand past the Bay only, src/scenes/tamrielPlacesHost.js lairAt).
/// A capital's centre's dungeon is its castle (capital_castle_site). Otherwise a capital, an Arena place or a
/// country place has no dungeon under it: their templates hold none
/// (arenaLocations.js arenaTemplates, tamrielCountry.js countryTemplates, tamrielCapitals.js), and a lair stands only
/// where none of them does (tamrielPlacesHost.js lairFree, spawnStandHost.js _locationToBuild's order).
fn load_off_row(arena2: &Path, place: &Place, (px, py): (i32, i32), ground: bool) -> Result<Loaded, String> {
    if matches!(place, Place::Dungeon { .. }) && in_bay(px, py) {
        return Err(format!("no dungeon on the Bay's pixel ({px}, {py})"));
    }
    let g = Ground::open(arena2, (px, py))?;
    if let Place::Dungeon { kind, .. } = place {
        // pkg-worldhosts: a capital's centre stands its castle's halls (capitalCastles.js), any other pixel its lair
        live_bake(arena2);
        if let Some(site) = capital_castle_site(px, py, g.climate()?) {
            let built = load_site(arena2, &site, online_size(&site, false))?;
            return Ok(Loaded::from_built(built, Kind::Dungeon));
        }
        // pkg-winrows-mapyards: the town past the Bay takes its pixel before a lair
        if town_stands_past(arena2, px, py)? {
            return Err(format!("the town at ({px}, {py}) has no dungeon"));
        }
        // pkg-winrows-mapyards end
        let built = dfo_scene::build::load_lair(arena2, px, py, *kind as u32, g.climate()?)?;
        return Ok(Loaded::from_built(built, Kind::Dungeon));
    }
    // townsPastTheBay is asked only off the Bay, as the JS's _locationToBuild checks !onTheBay first.
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    // src/scenes/spawnStandHost.js _locationToBuild: the order a pixel's place is asked in. A capital, an Arena place or
    // the countryside are asked past the Bay only.
    // shortcut: offline order only (no Hollow, zone hall or spawned dungeon stands here); upgrade when the world sends
    // those places' rows.
    let order = crate::hosts::windows::spawn::SpawnHosts::build_order(false, !in_bay(px, py), false);
    let past = if order.contains(&crate::hosts::windows::spawn::Source::Capital) {
        town_past_the_bay(arena2, &blocks, px, py)?
    } else {
        None
    };
    if let Some((built, loc, map, own, capital)) = past {
        let mut town = Loaded::from_built(built, Kind::Exterior);
        town.sky_base = Some(loc.climate.sky_base);
        town.town = Some(map);
        if ground {
            match Ground::stamped(arena2, (px, py), &loc, &blocks, Some(&own), capital, &mut town) {
                Ok(g) => stand_on(&mut town, g),
                Err(e) => eprintln!("dfo-app: the town at ({px}, {py}) stands alone, with no ground ({e})"),
            }
        }
        return Ok(town);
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
        town: None,
        door_meshes: Vec::new(),
        graves: Vec::new(),
        model_meshes: Vec::new(),
        people: Vec::new(),
        people_flats: Vec::new(),
    };
    stand_on(&mut out, g);
    match out.ground {
        Some(_) => Ok(out),
        None => Err(format!("the ground at ({px}, {py}) did not build")),
    }
}

/// pkg-worldhosts: the bake with its Arena places stood live on the Tamriel trace (world/tamriel_places.rs); the
/// bake's own when the trace will not load.
fn live_arena(arena2: &Path, bake: PlacesBake) -> PlacesBake {
    match crate::world::tamriel_trace::TamrielTrace::load(arena2) {
        Ok(t) => {
            // the capitals' pins first: the Arena places pin on them and keep off their spans
            let mut bake = bake;
            bake.capitals = crate::world::tamriel_places::capital_pins(&t, &bake);
            let live = crate::world::tamriel_places::arena_places(&t, &bake);
            // the countryside's live roll keeps the trace for its provinces' town looks
            let t: &'static _ = Box::leak(Box::new(t));
            if let Some(templates) = place_templates(arena2) {
                let _ = LIVE_COUNTRY.set(crate::world::tamriel_places::CountryLive::new(arena2, t, templates));
            }
            bake.with_arena(live)
        }
        Err(e) => {
            eprintln!("dfo-app: the Arena places stand as baked ({e})");
            bake
        }
    }
}

/// src/world/capitalCastles.js: the Bay castles whose halls a capital borrows (palace blocks, then borders) and
/// whose each capital (CAPITALS' order) borrows (CAPITAL_CASTLE_HALLS).
/// A castle's halls (block, x, z) and its border blocks.
type Halls = (&'static [(&'static str, i32, i32)], &'static [&'static str]);
const CASTLE_HALLS: [Halls; 3] = [
    (
        &[("S0000160.RDB", 0, 0)],
        &[
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
            "B0000003.RDB",
            "B0000004.RDB",
            "B0000005.RDB",
        ],
    ),
    (
        &[("S0000040.RDB", 0, 0), ("S0000041.RDB", -1, 0)],
        &[
            "B0000005.RDB",
            "B0000006.RDB",
            "B0000007.RDB",
            "B0000008.RDB",
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
        ],
    ),
    (
        &[("S0000080.RDB", 0, 0), ("S0000081.RDB", -1, 0)],
        &[
            "B0000006.RDB",
            "B0000007.RDB",
            "B0000008.RDB",
            "B0000009.RDB",
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
        ],
    ),
];
/// CAPITAL_CASTLE_HALLS by capital: 0 Daggerfall's, 1 Sentinel's, 2 Wayrest's.
const CAPITAL_CASTLE: [usize; 7] = [2, 1, 2, 0, 0, 1, 0];
/// capitalCastles.js CASTLE_DUNGEON_TYPE: the crown castles' (HumanStronghold).
const CASTLE_DUNGEON_TYPE: u8 = 2;

/// capitalCastles.js capitalCastleBlocks(k): the halls where the Bay lays them, the first the start, then each open side
/// (north, west, east, south) closed by the castle's border blocks in turn.
/// Departure (named): the halls are the Bay's own blocks, not the port's renamed copies with the Bay court stood down
/// and re-seated (castleKeeps, castleSeated); the copies' block registry is not in the app.
pub fn capital_castle_blocks(k: usize) -> Option<Vec<dfo_scene::dungeon::BlockRef>> {
    use dfo_scene::dungeon::BlockRef;
    let (halls, borders) = CASTLE_HALLS[*CAPITAL_CASTLE.get(k)?];
    let at: std::collections::HashSet<(i32, i32)> = halls.iter().map(|h| (h.1, h.2)).collect();
    let mut closed = std::collections::HashSet::new();
    let mut out: Vec<BlockRef> = (halls.iter().enumerate())
        .map(|(i, h)| BlockRef { name: h.0.into(), x: h.1, z: h.2, starting: i == 0 })
        .collect();
    let mut b = 0;
    for &(_, x, z) in halls {
        for (dx, dz) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            let key = (x + dx, z + dz);
            if at.contains(&key) || !closed.insert(key) {
                continue;
            }
            out.push(BlockRef { name: borders[b % borders.len()].into(), x: key.0, z: key.1, starting: false });
            b += 1;
        }
    }
    Some(out)
}

// pkg-worldhosts
/// The dungeon a place stands (load's): the Bay's MAPS.BSA row, else past the Bay a capital's castle or the lair of its
/// kind, with its region index and name (-1 and the place's own name past the Bay). None where none stands.
pub(crate) fn dungeon_site(arena2: &Path, place: &Place) -> Option<(dfo_scene::dungeon::DungeonSite, i64, String)> {
    let Place::Dungeon { px, py, kind, location, .. } = place else { return None };
    if let Some(loc) = bay_row(arena2, place).ok()? {
        let site = dfo_scene::dungeon::DungeonSite::of_location(&loc)?;
        return Some((site, loc.region_index as i64, loc.name.clone()));
    }
    if in_bay(*px, *py) {
        return None;
    }
    let climate = Ground::open(arena2, (*px, *py)).ok()?.climate().ok()?;
    live_bake(arena2);
    let site = match capital_castle_site(*px, *py, climate) {
        Some(site) => site,
        None if town_stands_past(arena2, *px, *py).ok()? => return None,
        None => dfo_scene::build::lair_site(arena2, *px, *py, u32::from(*kind), climate).ok()?,
    };
    Some((site, -1, location.clone()))
}

/// pkg-worldhosts: a capital's castle on its centre pixel past the Bay (tamrielCapitals.js synthesizeCapitalLocation's
/// `castle`, the centre slice's only), as a dungeon site; None off a capital's centre.
fn capital_castle_site(px: i32, py: i32, world_climate: i32) -> Option<dfo_scene::dungeon::DungeonSite> {
    let bake = places_bake()?;
    let (k, _, _, _) = bake.capital_on(px, py)?;
    let pin = bake.capitals.get(k)?.as_ref()?;
    if (pin.px, pin.py) != (px, py) {
        return None;
    }
    let map_id = dfo_rulesg::past_bay_rows::capital_place_id(k as f64, 0.0);
    Some(dfo_scene::dungeon::DungeonSite {
        map_id,
        location_id: map_id,
        world_climate,
        climate_base: dfo_assets::maps::world_climate_settings(world_climate).climate_type,
        dungeon_type: CASTLE_DUNGEON_TYPE,
        blocks: capital_castle_blocks(k)?,
        game_made: false,
        keep_whole: true,
    })
}

/// pkg-worldhosts: an Arena place's town folk past the Bay (world.js townPlacesFor: its map id, its province's region
/// - worldGrid.js, the Bay's 62 regions then a province's, BAY_AREA_COUNT - 1 + theatre - and its climate's people).
pub(crate) fn past_folk(px: i32, py: i32, people: i32) -> Option<crate::world::yards_host::TownFolk> {
    let bake = places_bake()?;
    let p = bake.arena_on(px, py)?;
    let t = dfo_society::town_tables::THEATRE_KEYS.iter().position(|k| *k == p.province)?;
    Some(crate::world::yards_host::TownFolk {
        map_id: f64::from(arena_place_id(p)),
        region: (61 + t) as f64,
        people: f64::from(people),
    })
}

/// pkg-worldhosts: the places bake with the capitals' pins and the Arena places stood live on the trace (live_arena),
/// read once under the game's data (seconds); the town builder past the Bay stands on it.
static LIVE_BAKE: OnceLock<Option<PlacesBake>> = OnceLock::new();
/// The countryside's live roll, set by [`live_arena`]; the bake's rows stand while it is None.
static LIVE_COUNTRY: OnceLock<Option<crate::world::tamriel_places::CountryLive>> = OnceLock::new();
fn live_bake(arena2: &Path) -> Option<&'static PlacesBake> {
    LIVE_BAKE
        .get_or_init(|| {
            PlacesBake::load_default()
                .map_err(|e| eprintln!("dfo-app: no towns past the Bay, only their ground ({e})"))
                .ok()
                .map(|b| live_arena(arena2, b))
        })
        .as_ref()
}

/// A town past the Bay laid: its build, its made-up row, its map, its own blocks and, for a capital's slice, the
/// capital's centre pixel.
type PastTheBay = (Built, Location, TownMap, OwnBake, Option<(i32, i32)>);

/// The places bake (dfo-scene `PlacesBake`: the world's roll past the Bay, the JS's `arenaPlaceOnPixel`,
/// `countryPlaceOnPixel` and the capitals' pins), read once for the whole client (seconds) and shared read-only by
/// every host that asks, from any thread, its Arena places stood live when the game's data reads. None without the
/// bake, said once.
pub fn places_bake() -> Option<&'static PlacesBake> {
    live_bake(&dfo_assets::arena2_path().unwrap_or_default())
}

/// pkg-worldhosts: world.js `_townOfMapId`'s name for a map id: a Bay location's own (MAPS.BSA), else an Arena
/// place's past the Bay (the live bake's ids, dfo-scene `arena_place_id`). None while neither is read.
pub fn town_of_map_id(id: u32) -> Option<String> {
    static BAY: OnceLock<std::collections::HashMap<u32, String>> = OnceLock::new();
    let bay = BAY.get_or_init(|| {
        let Some(a) = dfo_assets::arena2_path() else { return Default::default() };
        let Ok([m, c, p]) = maps_bytes(&a) else { return Default::default() };
        let Ok(maps) = MapsFile::new(&m, &c, &p) else { return Default::default() };
        all_locations(&maps).into_iter().map(|l| (l.map_table_data.map_id as u32, l.name.clone())).collect()
    });
    if let Some(n) = bay.get(&id) {
        return Some(n.clone());
    }
    let bake = LIVE_BAKE.get()?.as_ref()?;
    bake.arena.iter().find(|p| arena_place_id(p) == id).map(|p| p.name.clone())
}

/// MAPS.BSA's templates the bake's places clone (dfo-scene `Templates`), read once under the game's data and shared
/// as [`places_bake`] is. None while MAPS.BSA will not read (asked again next time: a bad path is not kept).
pub fn place_templates(arena2: &Path) -> Option<&'static Templates> {
    static TEMPLATES: OnceLock<Templates> = OnceLock::new();
    if let Some(t) = TEMPLATES.get() {
        return Some(t);
    }
    let [m, c, p] = maps_bytes(arena2).ok()?;
    let maps = MapsFile::new(&m, &c, &p).ok()?;
    let t = Templates::new(&all_locations(&maps));
    Some(TEMPLATES.get_or_init(|| t))
}

// pkg-winrows-mapyards
/// Whether a capital's slice, an Arena place or a country place stands on (px, py) past the Bay
/// (tamrielPlacesHost.js standAt's first three), without laying it out.
fn town_stands_past(arena2: &Path, px: i32, py: i32) -> Result<bool, String> {
    if in_bay(px, py) {
        return Ok(false);
    }
    let (Some(bake), Some(templates)) = (live_bake(arena2), place_templates(arena2)) else { return Ok(false) };
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    Ok(place_at_with(bake, templates, &blocks, px, py, &country).is_some())
}

// pkg-winrows-mapyards end
/// The town the world host stands on pixel (px, py) past the Bay, laid out, and a row standing for it as the JS makes
/// one up (its blocks, climate and type), for its ground's stamp. None where no town stands or with no places bake.
/// Also answers the grid's own blocks and a capital slice's centre pixel, for the stamp.
fn town_past_the_bay(arena2: &Path, blocks: &BlocksFile, px: i32, py: i32) -> Result<Option<PastTheBay>, String> {
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let (Some(bake), Some(templates)) = (live_bake(arena2), place_templates(arena2)) else { return Ok(None) };
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let Some((stand, grid)) = place_at_with(bake, templates, blocks, px, py, &country) else { return Ok(None) };
    // load_place's own-block step, kept here so the bake and templates above are read once, not per town.
    let mut own = own_for(&grid.block_names);
    if let (Stand::Arena { .. }, Some(p)) = (&stand, bake.arena_on(px, py)) {
        if let Some(t) = templates.arena_template(p) {
            let names = &t.exterior.exterior_data.block_names;
            add_town_wall(arena2, blocks, &grid, names, arena_place_id(p), &mut own)?;
        }
    }
    let built = lay_grid_with(arena2, blocks, &grid, Some(&own))?;
    // past the Bay no port stands yet (port_of's shortcut)
    let mut map = TownMap::of(blocks, &grid, Some(&own), read_arena2(arena2, "ARCH3D.BSA").ok().as_deref(), None);
    map.ic_slice = crate::panels::imperial_open::slice_of(&stand); // pkg-panels-open
    let loc = past_row(&maps, &stand, grid)?;
    let capital = match stand {
        Stand::Capital { k, .. } => bake.capitals[k].as_ref().map(|c| (c.px, c.py)),
        _ => None,
    };
    Ok(Some((built, loc, map, own, capital)))
}

/// The row standing for a town past the Bay as the JS makes one up: its grid's size, blocks and climate, and its type.
fn past_row(maps: &MapsFile, stand: &Stand, grid: TownGrid) -> Result<Location, String> {
    let mut loc = maps.location(0, 0).map_err(|e| e.0)?;
    let ext = &mut loc.exterior.exterior_data;
    (ext.width, ext.height, ext.block_names) = (grid.width as u8, grid.height as u8, grid.block_names);
    loc.climate = grid.climate;
    // shortcut: a capital's slice and an Arena place clear as a city (3 tiles), and a capital's rim tiles shared with
    // the next slice are stamped as any other; take src/world/tamrielCapitals.js's rim rule when the seams show.
    loc.map_table_data.location_type = match *stand {
        Stand::Country { kind, .. } => kind,
        _ => 0,
    };
    Ok(loc)
}

/// world.js locationIndex's row for an exterior's pixel, anywhere in Tamriel: the Bay's own row, else the row made up
/// for the town the world host stands past the Bay. None for a pixel with no town.
pub(crate) fn town_row(arena2: &Path, place: &Place) -> Result<Option<Location>, String> {
    let Some((px, py)) = place.pixel() else { return bay_row(arena2, place) };
    if in_bay(px, py) {
        return bay_row(arena2, place);
    }
    if !matches!(place, Place::Exterior { .. }) {
        return Ok(None);
    }
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let (Some(bake), Some(templates)) = (live_bake(arena2), place_templates(arena2)) else { return Ok(None) };
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let Some((stand, grid)) = place_at_with(bake, templates, &blocks, px, py, &country) else { return Ok(None) };
    past_row(&maps, &stand, grid).map(Some)
}

/// Put `town` on ground `g` about its entry; when that ground will not build, the town stands alone.
pub fn stand_on(town: &mut Loaded, mut g: Ground) {
    match g.follow(town.entry.eye, crate::world::stream::budget::FrameFit::default()) {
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

// pkg-winrows-livingwide
/// A town past the Bay as the world's registry holds it (src/world/worldWide/worldPlaces.js placeOfRow): its location
/// row, its region (a province's, 62..70), its area (worldGrid.js) and whether it is a port.
pub(crate) struct PastBayRow {
    pub loc: Location,
    pub region: i64,
    pub area: i64,
    pub port: bool,
}

// pkg-worldhosts
/// tamrielCapitals.js capitalSliceOrdinal: the centre slice is 0, the rest count up from 1 in slice order.
fn capital_slice_ordinal(k: usize, s: usize) -> usize {
    let cap = &dfo_scene::places::CAPITALS[k];
    let centre = (cap.dims.my * cap.dims.w + cap.dims.mx) as usize;
    if s == centre {
        0
    } else {
        1 + if s < centre { s } else { s - 1 }
    }
}

/// pkg-worldhosts: the town grid past the Bay on (px, py) and its map id (the far places' ids: capitalPlaceId,
/// arenaPlaceId, countryPlaceId), off the same live countryside roll as the living row. None on the Bay or where no
/// town stands.
pub(crate) fn far_town_grid(arena2: &Path, blocks: &BlocksFile, px: i32, py: i32) -> Option<(TownGrid, u32)> {
    if in_bay(px, py) {
        return None;
    }
    let bake = places_bake()?;
    let templates = place_templates(arena2)?;
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let (stand, grid) = place_at_with(bake, templates, blocks, px, py, &country)?;
    let id = match stand {
        Stand::Capital { k, s } => {
            dfo_rulesg::past_bay_rows::capital_place_id(k as f64, capital_slice_ordinal(k, s) as f64)
        }
        Stand::Arena { place, .. } => arena_place_id(&bake.arena[place]),
        Stand::Country { .. } => dfo_scene::places::country_place_id(dfo_scene::places::country_ordinal(px, py)?),
    };
    Some((grid, id))
}

/// The row the living world reads for the town on pixel (px, py) past the Bay (src/scenes/livingWorld/livingIndex.js
/// townAt over src/world/pastBayRows.js pastBayPlaceRows and tamrielPlacesHost.js countryLocationAt). `trace` names
/// the province under a place (worldGrid.js theatreAt); none leaves its area and region -1 and a country place
/// unnamed. None on the Bay, where no town stands, or with no places bake.
pub(crate) fn living_row_past_the_bay(
    maps: &MapsFile,
    blocks: &BlocksFile,
    trace: Option<&crate::world::tamriel_trace::TamrielTrace>,
    px: i32,
    py: i32,
) -> Result<Option<PastBayRow>, String> {
    use crate::world::stream::living_names::{capital_name, country_name, country_name_seed};
    use dfo_travel::world::{area_of_district, district_of, region_of_theatre, theatre_of_area};
    if in_bay(px, py) {
        return Ok(None);
    }
    let Some(bake) = places_bake() else { return Ok(None) };
    // the shared templates read off the game's data; else these MAPS.BSA rows
    let own;
    let templates = match dfo_assets::arena2_path().as_deref().and_then(place_templates) {
        Some(t) => t,
        None => {
            own = Templates::new(&all_locations(maps));
            &own
        }
    };
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let Some((stand, grid)) = place_at_with(bake, templates, blocks, px, py, &country) else { return Ok(None) };
    let mut loc = maps.location(0, 0).map_err(|e| e.0)?;
    // worldPlaces.js placeOfRow: a row's own area, else areaAt under the pixel.
    let area_here = || trace.map_or(-1, |t| crate::world::theatres::area_at(t, i64::from(px), i64::from(py)));
    let (map_id, name, kind, area, port) = match &stand {
        // tamrielCapitals.js capitalPlaceId, capitalSliceOrdinal and capitalSliceName; a capital is a TownCity (0).
        Stand::Capital { k, s } => {
            let cap = &dfo_scene::places::CAPITALS[*k];
            let centre = (cap.dims.my * cap.dims.w + cap.dims.mx) as usize;
            let so = capital_slice_ordinal(*k, *s);
            let (name, province) = capital_name(cap.key).unwrap_or((cap.key, ""));
            // pastBayRows.js: every slice in its capital's province's district.
            let t = dfo_society::town_tables::THEATRE_KEYS.iter().position(|q| *q == province).map_or(-1, |i| i as i64);
            let (cx, cy) = district_of(i64::from(px), i64::from(py));
            // tamrielCapitals.js capitalSlicePort: the centre is the harbour's slice but for the Imperial City's
            // Waterfront, a port where the place of its name pinned on it is one.
            let pin_port = bake.arena.iter().any(|p| p.bx == px && p.by == py && p.port);
            let port = *s == centre && *k != 0 && pin_port;
            // shortcut: a street is named as its capital (capitalSliceName's street names are not ported); the
            // living world reads a capital's centre alone, so upgrade when a reader stands on a street.
            let id = dfo_rulesg::past_bay_rows::capital_place_id(*k as f64, so as f64);
            (id, name.to_string(), 0, if t > 0 { area_of_district(t, cx, cy) } else { area_here() }, port)
        }
        Stand::Arena { place, .. } => {
            let p = &bake.arena[*place];
            (arena_place_id(p), p.name.clone(), 0, area_here(), p.port)
        }
        // tamrielPlacesHost.js countryRollAt: named off its province's bank (tamrielPeople.js provinceNameBank).
        Stand::Country { kind, .. } => {
            let bank = trace
                .and_then(|t| t.law.province_key_beyond_bay(&t.fit, px, py))
                .and_then(dfo_rulesg::tamriel_people::province_name_bank);
            // shortcut: no province under it (or no trace) leaves it unnamed, where the JS takes the clamp's
            // region's bank (getNameBankOfRegion); upgrade when MapsFile's region clamp past the Bay is read here.
            let name = bank.map_or_else(String::new, |b| country_name(*kind, b, country_name_seed(px, py)));
            let id = dfo_scene::places::country_place_id(dfo_scene::places::country_ordinal(px, py).unwrap_or(0));
            (id, name, *kind, area_here(), false)
        }
    };
    let ext = &mut loc.exterior.exterior_data;
    (ext.width, ext.height, ext.block_names) = (grid.width as u8, grid.height as u8, grid.block_names);
    loc.climate = grid.climate;
    loc.map_table_data.map_id = map_id as _;
    loc.map_table_data.location_type = kind as _;
    loc.name = name;
    loc.region_name = String::new();
    // worldPlaces.js placeOfRow, WW-R: past the Bay its province's region.
    let region = region_of_theatre(theatre_of_area(area as f64));
    Ok(Some(PastBayRow { loc, region, area, port }))
}
// pkg-winrows-livingwide end

// pkg-winrows-pastbay
/// The location a town past the Bay is read as (tamrielPlacesHost.js locationAt: arenaLocations.js
/// synthesizeArenaLocation, synthesizeCountryLocation): the template it clones, its buildings with it, under the
/// place's own name, map id and region (62..70). None on the Bay, where no town stands, or with no places bake.
// shortcut: the template's own grid and buildings, not townOutline.js outlineTownLocation's cut; a capital's slice
// keeps no buildings (tamrielCapitals.js plans not read). Upgrade when the outline is ported.
pub(crate) fn past_location(
    arena2: &Path,
    trace: Option<&crate::world::tamriel_trace::TamrielTrace>,
    px: i32,
    py: i32,
) -> Result<Option<(Location, i64)>, String> {
    if in_bay(px, py) {
        return Ok(None);
    }
    let [m, c, p] = maps_bytes(arena2)?;
    let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let Some(row) = living_row_past_the_bay(&maps, &blocks, trace, px, py)? else { return Ok(None) };
    let (Some(bake), Some(templates)) = (live_bake(arena2), place_templates(arena2)) else { return Ok(None) };
    let live = LIVE_COUNTRY.get().and_then(Option::as_ref);
    let country = |x: i32, y: i32| match live {
        Some(l) => l.at(templates, x, y),
        None => bake.country.get(&(x, y)).copied(),
    };
    let template = match place_at_with(bake, templates, &blocks, px, py, &country).map(|(s, _)| s) {
        Some(Stand::Arena { place, .. }) => templates.arena_template(&bake.arena[place]),
        Some(Stand::Country { kind, .. }) => templates.country_template(kind, px, py),
        _ => None,
    };
    let mut loc = row.loc;
    match template {
        Some(t) => {
            loc.exterior = t.exterior.clone();
        }
        None => loc.exterior.buildings.clear(),
    }
    loc.region_index = usize::try_from(row.region).unwrap_or(0);
    Ok(Some((loc, row.region)))
}

/// The province trace, read once for the readers past the Bay that have none of their own (None when it will not read).
pub(crate) fn past_trace(arena2: &Path) -> Option<&'static crate::world::tamriel_trace::TamrielTrace> {
    static ONE: OnceLock<Option<crate::world::tamriel_trace::TamrielTrace>> = OnceLock::new();
    ONE.get_or_init(|| crate::world::tamriel_trace::TamrielTrace::load(arena2).ok()).as_ref()
}

// pkg-winrows-pastbay end

#[cfg(test)]
mod tests {
    // pkg-winrows-mapyards
    #[test]
    fn kamers_mill_stands_in_a_yards_way() {
        let w = super::windmills_for("FARMAA00.RMB");
        assert_eq!(w.len(), 1);
        assert!(super::windmills_for("TVRNAL01.RMB").is_empty());
        let at = w[0].map(|v| v as f32);
        let b = super::mill_body_box(&at).expect("a mill's body");
        // inside the block's 102.4 m square, a body metres wide
        assert!(b[0] > 0.0 && b[2] < 102.4 && b[1] > 0.0 && b[3] < 102.4 && b[2] - b[0] > 2.0, "{b:?}");
    }
    #[test]
    fn a_town_past_the_bay_has_no_dungeon() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(bake) = dfo_scene::places::PlacesBake::load_default() else { return };
        let Some(p) = bake.arena.first() else { return };
        let (px, py) = (p.bx, p.by);
        assert!(!dfo_terrain::in_bay(px, py));
        if super::town_stands_past(&a, px, py).unwrap_or(false) {
            let place = super::Place::Dungeon { px, py, kind: 0, region: String::new(), location: String::new() };
            let e = super::load(&a, &place, true).err().expect("no dungeon under a town");
            assert!(e.contains("has no dungeon"), "{e}");
        }
        assert!(!super::town_stands_past(&a, 100, 100).unwrap(), "the Bay's own rows answer there");
    }
    // pkg-winrows-mapyards end

    use super::*;

    /// capitalCastles.js capitalCastleBlocks: Alinor (past the Bay) borrows Daggerfall's halls, closed on four sides;
    /// Solitude Sentinel's two, closed on six.
    #[test]
    fn a_capitals_castle_past_the_bay_is_its_bay_castles_halls_closed_round() {
        let a = capital_castle_blocks(3).unwrap();
        assert_eq!((a[0].name.as_str(), a[0].x, a[0].z, a[0].starting), ("S0000160.RDB", 0, 0, true));
        assert_eq!(a.len(), 5);
        assert_eq!((a[1].name.as_str(), a[1].x, a[1].z), ("B0000010.RDB", 0, -1));
        let s = capital_castle_blocks(1).unwrap();
        assert_eq!(s.len(), 8);
        assert_eq!((s[1].name.as_str(), s[1].x, s[1].z), ("S0000041.RDB", -1, 0));
        assert!(capital_castle_blocks(9).is_none());
    }
    use dfo_intent::WorldView;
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

    #[test]
    fn the_places_bake_and_templates_are_read_once_and_shared() {
        let Some(bake) = places_bake() else { return };
        assert!(std::ptr::eq(bake, places_bake().unwrap()), "one bake for every asker");
        let Some(a) = arena2() else { return };
        let t = place_templates(&a).expect("the templates");
        assert!(std::ptr::eq(t, place_templates(&a).unwrap()));
        let ports = bake.arena.iter().filter(|p| p.port && t.arena_template(p).is_some()).count();
        assert!(ports > 0, "the bake's ports clone MAPS templates");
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
    fn a_town_has_its_climates_sky_by_day_and_night() {
        let Some(a) = arena2() else { return };
        // BAY-OWN: the viewer's names alone, no world pixel.
        let named = Place::Exterior { px: i32::MAX, py: 0, region: "Daggerfall".into(), location: "Arkbridge".into() };
        let town = load(&a, &named, false);
        let base = town.unwrap().sky_base.expect("a town's climate has a sky");
        let at = |minute| WorldView { minute, season: 2, ..WorldView::default() };
        let (index, frame) = crate::outdoor::sky_pick(&at(720), base);
        let noon = classic_sky(&a, index, frame.expect("a day frame at noon")).expect("a day sky at noon");
        assert_eq!(noon.width, 1024);
        let (index, frame) = crate::outdoor::sky_pick(&at(0), base);
        assert_eq!(frame, None, "midnight takes the night sky");
        let night = night_sky(&a, index, &mut dfo_render::NetRandom::new(0)).expect("NITE??I0.IMG");
        assert_eq!((night.width, night.height), (1024, 219));
        assert_ne!(night.rgba, SkyPanorama::fallback().rgba, "the night is not the day's gradient");
        let lum = |p: &SkyPanorama| {
            p.rgba.chunks(4).map(|c| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2])).sum::<u32>()
        };
        assert!(lum(&night) * 2 < lum(&noon), "the night sky is darker than noon's");
        assert_ne!(crate::outdoor::sky_pick(&at(720), base), crate::outdoor::sky_pick(&at(9 * 60), base));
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
    fn a_graveyards_headstones_are_its_searchable_stones() {
        let Some(a) = arena2() else { return };
        let [m, c, p] = maps_bytes(&a).unwrap();
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let all = dfo_scene::build::all_locations(&maps);
        let yard = all.iter().find(|l| l.map_table_data.location_type == GRAVEYARD).expect("the Bay has graveyards");
        let place = bay_place(&a, &yard.region_name, &yard.name, false);
        let l = load(&a, &place, false).unwrap();
        assert!(!l.graves.is_empty(), "{} has headstones", yard.name);
        assert!(l.graves.iter().all(|(lo, hi)| (0..3).all(|i| lo[i] <= hi[i])));
        let town = all.iter().find(|l| l.map_table_data.location_type == dfo_scene::places::types::TOWN_CITY).unwrap();
        let city = load(&a, &bay_place(&a, &town.region_name, &town.name, false), false).unwrap();
        assert!(city.graves.is_empty(), "only a graveyard's stones are searched");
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
    fn a_town_past_the_bay_stands_on_its_ground() {
        let Some(a) = arena2() else { return };
        if !dfo_terrain::continent::default_path().exists() || !dfo_scene::places::default_path().exists() {
            eprintln!("skipped: no continent or places bake (node conformance/run-all.mjs)");
            return;
        }
        let bake = places_bake().unwrap();
        // Mournhold's slice, Solitude's, and a countryside town.
        for (px, py) in [(3293, 550), (1569, -430), (1592, -424)] {
            let want = dfo_scene::load_place(&a, bake, px, py).unwrap().expect("a town stands there");
            let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
            let alone = load(&a, &place, false).unwrap();
            assert_eq!((alone.kind, alone.entry.eye), (Kind::Exterior, want.eye), "({px}, {py})");
            assert_eq!(alone.scene.meshes.len(), want.scene.meshes.len());
            let on = load(&a, &place, true).unwrap();
            assert!(on.ground.is_some() && on.sky_base.is_some(), "({px}, {py}) on its ground");
            assert_eq!(on.scene.meshes.len(), want.scene.meshes.len() + 25, "plus the near ring's ground");
            let ground_y = on.ground.as_ref().unwrap().middle_height().unwrap() as f32;
            assert!(on.entry.eye[1] > ground_y - 50.0, "({px}, {py}) stands near its ground: {}", on.entry.eye[1]);
        }
    }

    #[test]
    fn a_town_past_the_bay_has_a_row_its_streets_count_settled_by() {
        let Some(a) = arena2() else { return };
        if !dfo_scene::places::default_path().exists() {
            eprintln!("skipped: no places bake (node conformance/run-all.mjs)");
            return;
        }
        use crate::hosts::combat::pvp::{settled_in, street_zone};
        let (px, py) = (1592, -424);
        let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
        let row = town_row(&a, &place).unwrap().expect("a row past the Bay");
        let zone = street_zone(px, py, &row);
        let r = zone.rect.unwrap();
        assert!(zone.has_exterior && r.max_x > r.min_x);
        let street = ((px, py), zone);
        let mid = [(r.min_x + r.max_x) / 2.0, 0.0, (r.min_z + r.max_z) / 2.0];
        assert!(settled_in(mid, Some(&street)), "its streets are settled");
        assert!(!settled_in([r.max_x + 9000.0, 0.0, r.max_z + 9000.0], Some(&street)), "the country is not");
        // the open sea past the Bay stands no town
        let sea = Place::Exterior { px: 3000, py: -900, region: String::new(), location: String::new() };
        assert!(town_row(&a, &sea).unwrap().is_none());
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

// pkg-winrows-yards2
#[cfg(test)]
mod yards2_tests {
    use super::*;
    use dfo_rulesj::town_yards_law::{LayoutModel, MeasureHost, MeasuredBlock};

    #[test]
    fn the_town_mods_registry_measures() {
        let mut h = ArchMeasures::new(None);
        assert_eq!(h.field_of(53212).map(|f| (f.range_x, f.range_z)), Some((35.0, 85.0)));
        assert!(h.field_of(118).is_none());
        let id = dfo_scene::townstand::RMBRP_STALLS[0].0;
        let at = dfo_scene::mat::trs([0.0; 3], 0.0, 0.0, 0.0, [1.0; 3]);
        assert!(h.box_of(id, &at).is_some(), "a pack stall is measured by its own geometry");
        assert!(h.box_of(7, &at).is_none(), "no ARCH3D, no box");
    }

    #[test]
    fn a_blocks_own_mill_is_a_mill() {
        let m = |id| LayoutModel { model_id: id, matrix: [0.0; 16], record_index: None };
        let mut b = MeasuredBlock { models: vec![m(41600), m(118)], ..Default::default() };
        lay_block_mills(&mut b, "NOT_A_FARM.RMB", false, None);
        assert_eq!((b.models.len(), b.windmills.len()), (1, 1));
        let farm = dfo_scene::windmill::PLACEMENTS[0].block;
        let mut b = MeasuredBlock::default();
        lay_block_mills(&mut b, farm, false, None);
        assert_eq!(b.models.len(), 1, "the placed mill's building");
        let mut b = MeasuredBlock { windmills: vec![[0.0; 16]], ..Default::default() };
        lay_block_mills(&mut b, farm, true, None);
        assert!(b.models.is_empty() && b.windmills.is_empty(), "a served block stands only its own");
    }
}
// pkg-winrows-yards2 end
