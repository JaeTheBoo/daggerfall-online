//! A town on the world's ground: dfo-terrain's streaming grid about the camera (src/scenes/world.js's near ring), each
//! pixel's ground and nature flats, and the town flattened into its own pixel as DFU places a location. A pixel with
//! water has its ground carved into the water's bed and a water sheet over it (dfo-terrain's bed.rs). Each neighbour in
//! the ring stands its own town as well (src/scenes/pixelBuild.js builds every streamed pixel's place), built off the frame's
//! thread one at a time, nearest first, and dropped as its pixel leaves the ring.
//!
//! The scene's origin is the town pixel's corner and stays there: the source's pose is in that frame, so the stream's
//! floating origin is not applied.
// shortcut: no floating origin, so far from the town f32 loses precision; recentre when the seam carries a world
// position instead of a scene one.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use dfo_assets::baseimage::{get_color32, get_color32_default};
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, Location, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_hosts::sea::deep_host::DeepBuild;
use dfo_hosts::sea::ocean_holes::Pit;
use dfo_intent::world_pixel_key;
use dfo_render::lab_grass::{floor_records_of, grass_records_of, tile_mean_colour, Tile};
use dfo_render::{BillboardBatch, MeshData, PuddleMask, SceneData, TexKey, WaterSheet};
use dfo_scene::build::read_arena2;
use dfo_scene::own::OwnBake;
use dfo_terrain::bed::{body_color, pixel_bed, water_sheet};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::deepwaters::cap::CLIP_SENTINEL;
use dfo_terrain::location::{calc_avg_max_height, set_location_tiles_with, tile_origin, LocationRect};
use dfo_terrain::nature::{layout_nature, walk_ground_at};
use dfo_terrain::roads::RoadNet;
use dfo_terrain::sampler::{
    generate_samples, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE,
};
use dfo_terrain::snow::ground::surface_normal_at;
use dfo_terrain::stream::{Frame, StreamState, TERRAIN_DISTANCE};
use dfo_terrain::water::{puddle_masks, water_mask_table};
use dfo_terrain::{
    build_grid, build_location_pixel, build_pixel, build_pixel_with, pixel_mesh, HeightSource, PixelLocation, RoadJob,
    TERRAIN_SIZE,
};

use crate::places::{town_on, Loaded};
use crate::world::stream::budget::{frame_fit_budget, FrameFit};
use crate::world::stream::midring::MidRing;
use crate::world::stream::{BuiltPixel, PixelEvent};
use crate::world::TextureData;

/// Metres an RMB ground tile (a pixel is 128 of them).
const TILE: f64 = TERRAIN_SIZE / 128.0;
/// The town's own ground tiles sit this far over the flattened terrain, so they win the depth test.
const TOWN_LIFT: f32 = 0.05;

/// One pixel built: its ground mesh (placed), its nature flats (archive, record, base), its water sheet and its ground
/// archive.
struct Pixel {
    mesh: MeshData,
    flats: Vec<(u16, u32, [f32; 3])>,
    water: Option<WaterSheet>,
    archive: u16,
    /// Its heights (PixelTerrain's samples), its drawn grid's vertex normals and its tile bytes, for point queries.
    samples: Vec<f32>,
    normals: Vec<f32>,
    tiles: Vec<u8>,
    /// Deep Waters' bake of the pixel (its floor and surface), where it has sea.
    deep: Option<DeepBuild>,
    /// The ocean hole its floor opens, where it opens one.
    pit: Option<Pit>,
    // pkg-winrows-pairs
    /// The tiles the road painter wrote or marked (PixelTerrain's paths: the roads and the tracks), empty with no net.
    paths: Vec<u8>,
}

/// A ring neighbour asked of the town builder: its pixel, the scene origin's pixel and its ground archive's water.
struct Job {
    pixel: (i32, i32),
    origin: (i32, i32),
    water: Option<WaterLook>,
}

/// A ring neighbour's town built: its scene and textures, placed, and its pixel's ground flattened under it.
struct RingTown {
    scene: SceneData,
    textures: Vec<TextureData>,
    ground: Pixel,
    /// pkg-worldhosts: its merchant yards in the scene (pixelBuild.js `merchantYards` over every built town).
    yards: Vec<crate::world::yards_host::FolkSite>,
    /// Its headstones in the scene when it is a graveyard (pixelBuild.js pixelGraves over every built pixel).
    graves: Vec<crate::places::StoneBox>,
    /// Its port's shipyard and lighthouse in the scene, keyed `mapId:kind` (world.js townPlacesFor `ports`).
    ports: Vec<(String, dfo_worldrules::yards::YardSite)>,
}

/// A town's stamp on its pixel: the stamped tiles, the rect flattened and the level it is flattened to (None: the
/// pixel's own mean).
type Stamp = (Vec<u8>, LocationRect, Option<f64>);

/// A job's answer: its pixel and its town (None where no town stands).
type Done = ((i32, i32), Result<Option<RingTown>, String>);

/// The town builder's thread, one job at a time: jobs in, towns out.
struct Builder {
    jobs: Sender<Job>,
    done: Receiver<Done>,
}

/// A ground archive's water: its body colour (record 0's average) and its puddle masks.
type WaterLook = ([f32; 3], Vec<PuddleMask>);

/// A ground archive's grass: the records a blade stands on (src/render/labGrass.js grassRecordsOf) and each record's mean colour.
type GrassLook = (Vec<usize>, Vec<[f64; 3]>, Vec<usize>);

/// An archive read: each record's flat size, its textures, and a ground archive's water and grass.
type ArchiveRead = (Vec<[f32; 2]>, Vec<TextureData>, Option<(WaterLook, GrassLook)>);

/// The ground about the camera, rebuilt when the camera crosses into another map pixel.
pub struct Ground {
    arena2: PathBuf,
    woods: Arc<Vec<u8>>,
    maps: Arc<[Vec<u8>; 3]>,
    palette: DfPalette,
    continent: Arc<Continent>,
    /// The pixel whose corner is the scene's origin: the town's.
    town_pixel: (i32, i32),
    /// The town pixel's stamp; None for a pixel with no town on it.
    stamp: Option<Stamp>,
    /// No nature stands in this rect of the town pixel's tiles (layout_nature keeps a rect that meets the pixel's
    /// edge, as a capital slice's does, out of its own clearing).
    clear_rect: Option<LocationRect>,
    /// The town's own scene, already on its ground.
    town: SceneData,
    stream: StreamState,
    /// The pixel the last `follow` built about, built or not.
    centre: Option<(i32, i32)>,
    pixels: HashMap<(i32, i32), Pixel>,
    /// Archives read: each record's flat size (empty for a ground archive) when its textures went up, None when the
    /// archive would not load (it is not read again).
    archives: HashMap<u16, Option<Vec<[f32; 2]>>>,
    /// Each ground archive's water, read with its textures.
    waters: HashMap<u16, WaterLook>,
    /// Each ground archive's grass, read with its textures.
    grass: HashMap<u16, GrassLook>,
    /// The ring neighbours' towns landed, each on its own pixel's ground.
    towns: HashMap<(i32, i32), SceneData>,
    /// pkg-worldhosts: each ring town's yards, in the scene.
    ring_yards: HashMap<(i32, i32), Vec<crate::world::yards_host::FolkSite>>,
    ring_graves: HashMap<(i32, i32), Vec<crate::places::StoneBox>>,
    /// Each ring town's port places, in the scene.
    ring_ports: HashMap<(i32, i32), Vec<(String, dfo_worldrules::yards::YardSite)>>,
    /// The neighbours sent to the builder (in flight, landed, or with no town), not asked again while in the ring.
    asked: HashSet<(i32, i32)>,
    /// The neighbours still to ask, nearest first.
    queue: Vec<(i32, i32)>,
    /// The neighbour the builder is on: one at a time, as src/scenes/world.js's pump builds one pixel at a time.
    in_flight: Option<(i32, i32)>,
    builder: Option<Builder>,
    /// The ring's pixels still to build, nearest the centre first, and since when some have been owed.
    owed: Vec<(i32, i32)>,
    owed_since: Option<Instant>,
    /// The pixels built and let go since the hosts last took them.
    events: Vec<PixelEvent>,
    /// The middle ring past the near ring, once the screen starts it.
    mid: Option<MidRing>,
}

// pkg-worldhosts-passes
/// A held pixel for the snow: map pixel, scene corner, samples, normals, tile bytes, ground archive.
pub type SnowPixel<'a> = ((i32, i32), [f32; 2], &'a [f32], &'a [f32], &'a [u8], u16);

/// Whether pixel-local point (x, z) metres lies in `rect`'s tiles.
fn in_tiles(rect: Option<LocationRect>, x: f64, z: f64) -> bool {
    let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    rect.is_some_and(|r| (r.x_min..=r.x_max).contains(&tx) && (r.y_min..=r.y_max).contains(&tz))
}

/// The location's whole grid in its pixel's tiles, with a city's clearance (3 tiles).
pub(crate) fn grid_rect(loc: &Location) -> LocationRect {
    let (ox, oy) = tile_origin(loc);
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as i32 * 16, e.height as i32 * 16);
    // The terrain stamp's clearance: three tiles round a city, two round anything else.
    let c = if loc.map_table_data.location_type == 0 { 3 } else { 2 };
    LocationRect { x_min: ox - c, x_max: ox + w - 1 + c, y_min: oy - c, y_max: oy + h - 1 + c }
}

/// Stamp location `loc`'s tiles into world pixel `pixel` and move `town` (laid at its own origin) onto the rect
/// flattened there, in the pixel's frame; the stamped tiles and the rect. A capital's slice (`capital`, its centre
/// pixel) flattens its whole grid, as src/world/terrain/terrainTiles.js setLocationTiles gives a capital the pixel's rect and not its
/// stamped tiles' bounds, to its centre's level so the slices meet level (src/world/terrain/terrainGen.js flattenAt).
// shortcut: a shore capital's sea level and Solitude's relief (flattenAt's sea and relief) take the centre's mean too;
// port src/world/terrain/capitalSea.js and src/world/terrain/capitalRelief.js with the capitals' water.
fn stamp_town(
    ground: &GroundWoods,
    (x, y): (i32, i32),
    loc: &Location,
    blocks: &BlocksFile,
    own: Option<&OwnBake>,
    capital: Option<(i32, i32)>,
    town: &mut Loaded,
) -> Result<Stamp, String> {
    let mut tiles = vec![0u8; 128 * 128];
    // The port's own blocks stamp their ground as BSA blocks do, so the land under an own town's ground meshes
    // wears the same tiles. A grid that stamps nothing at all is flattened whole.
    let stamped = set_location_tiles_with(loc, blocks, own.map(|o| &o.blocks), &mut tiles);
    let rect = stamped.filter(|_| capital.is_none()).unwrap_or_else(|| grid_rect(loc));
    let level = capital.map(|(cx, cy)| calc_avg_max_height(&generate_samples(ground, cx, cy)).0);
    let samples = build_location_pixel(ground, x, y, tiles.clone(), &rect, level)?.samples;
    // The rect is flattened to one level: the sample at its middle is the town's ground.
    let mid = |lo: i32, hi: i32| ((lo + hi) / 2).clamp(0, HEIGHTMAP_DIMENSION as i32 - 1) as usize;
    let h = samples[mid(rect.x_min, rect.x_max) * HEIGHTMAP_DIMENSION + mid(rect.y_min, rect.y_max)] as f64
        * MAX_TERRAIN_HEIGHT
        * STREAMING_TERRAIN_SCALE;
    let (ox, oy) = tile_origin(loc);
    town.shift([(ox as f64 * TILE) as f32, h as f32 + TOWN_LIFT, (oy as f64 * TILE) as f32]);
    Ok((tiles, rect, level))
}

/// Where pixel (x, y)'s corner stands in the frame of pixel `origin`'s corner (x east, z north).
fn corner((x, y): (i32, i32), origin: (i32, i32)) -> [f32; 2] {
    [((x - origin.0) as f64 * TERRAIN_SIZE) as f32, ((origin.1 - y) as f64 * TERRAIN_SIZE) as f32]
}

fn road_net() -> Option<&'static RoadNet> {
    static NET: OnceLock<Option<RoadNet>> = OnceLock::new();
    NET.get_or_init(|| {
        RoadNet::load(&dfo_terrain::roads::default_dir())
            .map_err(|e| eprintln!("dfo-app: Basic Roads' net did not load ({e}); no roads are painted"))
            .ok()
    })
    .as_ref()
}

/// The roads laid past the Bay so far, read by every pixel built (the JS installs its layer's reader globally the
/// same way); the roads host's layer is set here as it lands, and its sweep rebuilds the pixels it reaches.
static PAST_ROADS: std::sync::RwLock<Option<Arc<dfo_terrain::arena_roads::ArenaLayer>>> = std::sync::RwLock::new(None);

/// The roads past the Bay every pixel built from now on paints.
pub fn set_past_roads(layer: Arc<dfo_terrain::arena_roads::ArenaLayer>) {
    *PAST_ROADS.write().unwrap_or_else(|e| e.into_inner()) = Some(layer);
}

fn past_roads() -> Option<Arc<dfo_terrain::arena_roads::ArenaLayer>> {
    PAST_ROADS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Pixel (x, y)'s ground in the frame of pixel `origin`'s corner: its mesh (its water's bed carved in), its nature
/// flats and its water sheet (`water`, its ground archive's look, already read). `stamp` flattens a town's rect and
/// keeps nature off it.
fn pixel_ground(
    ground: &GroundWoods,
    woods_bytes: &[u8],
    maps: &MapsFile,
    (x, y): (i32, i32),
    origin: (i32, i32),
    stamp: Option<&Stamp>,
    water: Option<&WaterLook>,
) -> Result<Pixel, String> {
    let climate = world_climate_settings(ground.climate(maps, x, y));
    let (archive, nature) = (climate.ground_archive as u16, climate.nature_archive as u16);
    let rect = stamp.map(|s| s.1);
    let location =
        stamp.map(|(tiles, rect, level)| PixelLocation { stamp: tiles.clone(), rect, shape: None, level: *level });
    // Basic Roads (on by default) paints its roads over the tiles: SmoothRoads on, RiversAndStreams off.
    let past = past_roads();
    let roads = road_net().map(|net| RoadJob { net, water: false, smooth: true, past: past.as_deref() });
    let t = build_pixel_with(ground, x, y, location, roads)?;
    // Water carves its bed into the ground drawn; the sheet lies over the ground as it stood.
    let grid = build_grid(ground, x, y, &t.samples, 1);
    let bed = pixel_bed(ground, x, y, &grid, &t.tilemap_bytes, 1);
    let drawn = bed.as_ref().map_or(&grid, |b| &b.ground);
    // Deep Waters' cap: a pure ocean pixel's ground hidden, a coast's clipped water tiles cut (their byte drops out of
    // every ground record), so the seafloor shows under the sea.
    let (deep, pit) = crate::world::deep::bake_pixel(ground, woods_bytes, maps, (x, y), &t, stamp.is_some()).unzip();
    let pit = pit.flatten();
    let hidden = deep.as_ref().is_some_and(|d| d.cap_hide).then(|| vec![CLIP_SENTINEL; t.tilemap_bytes.len()]);
    let cut = hidden.as_ref().or(deep.as_ref().and_then(|d| d.cap_tilemap.as_ref()));
    let mut mesh = pixel_mesh(drawn, cut.unwrap_or(&t.tilemap_bytes), archive);
    let normals = drawn.normals.clone();
    let o = corner((x, y), origin);
    mesh.model[12] = o[0];
    mesh.model[14] = o[1];
    let flats = layout_nature(&t.samples, &t.tilemap, x, y, ground.height(x, y), climate.climate_type, rect.as_ref())
        .into_iter()
        .filter(|f| !in_tiles(rect, f.x, f.z))
        .map(|f| (nature, f.record, [f.x as f32 + o[0], f.y as f32, f.z as f32 + o[1]]))
        .collect();
    let water = water.and_then(|(body, puddles)| {
        water_sheet(&grid, bed.as_ref(), &t.tilemap_bytes, 1, mesh.model, *body, puddles.clone())
    });
    Ok(Pixel {
        mesh,
        flats,
        water,
        archive,
        normals,
        tiles: t.tilemap_bytes,
        samples: t.samples,
        deep,
        pit,
        paths: t.paths,
    })
}

impl Builder {
    /// The town builder's thread, holding its own share of the ground's data; None (and why) when it will not start.
    fn spawn(
        arena2: &Path,
        woods: &Arc<Vec<u8>>,
        maps: &Arc<[Vec<u8>; 3]>,
        continent: &Arc<Continent>,
    ) -> Option<Self> {
        let (jobs, inbox) = channel::<Job>();
        let (outbox, done) = channel::<Done>();
        let (arena2, woods, maps, continent) = (arena2.to_path_buf(), woods.clone(), maps.clone(), continent.clone());
        let run = move || {
            let bytes = read_arena2(&arena2, "BLOCKS.BSA");
            let blocks = bytes.as_ref().map_err(Clone::clone).and_then(|b| BlocksFile::new(b).map_err(|e| e.0));
            for job in inbox {
                let town = (blocks.as_ref().map_err(Clone::clone))
                    .and_then(|b| ring_town(&arena2, b, &woods, &maps, &continent, &job));
                if outbox.send((job.pixel, town)).is_err() {
                    return;
                }
            }
        };
        match std::thread::Builder::new().name("dfo-ring-towns".into()).spawn(run) {
            Ok(_) => Some(Builder { jobs, done }),
            Err(e) => {
                eprintln!("dfo-app: no town builder ({e}): the ring stays bare ground");
                None
            }
        }
    }
}

/// A ring neighbour's town on its ground, in the scene origin's frame (the builder's job); None where no town stands.
fn ring_town(
    arena2: &Path,
    blocks: &BlocksFile,
    woods: &[u8],
    maps: &[Vec<u8>; 3],
    continent: &Continent,
    job: &Job,
) -> Result<Option<RingTown>, String> {
    let Some((mut town, loc, own, capital)) = town_on(arena2, blocks, job.pixel.0, job.pixel.1)? else {
        return Ok(None);
    };
    let woods_bytes = woods;
    let woods = WoodsFile::new(woods).map_err(|e| e.0)?;
    let [m, c, p] = maps;
    let maps = MapsFile::new(m, c, p).map_err(|e| e.0)?;
    let ground = GroundWoods { bay: &woods, continent };
    // pkg-worldhosts: the town's yards, carried with its shifts into the scene
    town.town = Some(crate::places::TownMap::of(
        blocks,
        &dfo_scene::build::bay_town_grid(&loc),
        Some(&own),
        read_arena2(arena2, "ARCH3D.BSA").ok().as_deref(),
        crate::places::port_of(arena2, &loc),
    ));
    let stamp = stamp_town(&ground, job.pixel, &loc, blocks, Some(&own), capital, &mut town)?;
    let px = pixel_ground(&ground, woods_bytes, &maps, job.pixel, job.origin, Some(&stamp), job.water.as_ref())?;
    let o = corner(job.pixel, job.origin);
    town.shift([o[0], 0.0, o[1]]);
    let yards = town.town.as_ref().map(|m| {
        let at = |y: &dfo_worldrules::yards::YardSite| dfo_worldrules::yards::YardSite {
            x: f64::from(m.origin[0]) + y.x,
            z: f64::from(m.origin[1]) + y.z,
            ..y.clone()
        };
        // BAY-OWN: a town on the Bay's own MAPS.BSA row names its folk; past it the row is a template's
        let folk = if dfo_terrain::in_bay(job.pixel.0, job.pixel.1) {
            Some(crate::world::yards_host::TownFolk::of(&loc))
        } else {
            crate::places::past_folk(job.pixel.0, job.pixel.1, loc.climate.people)
        };
        m.yards.iter().map(|y| (at(y), folk)).collect()
    });
    let ports = town.town.as_ref().map_or_else(Vec::new, |m| {
        let o = m.origin.map(f64::from);
        m.ports
            .iter()
            .map(|(k, s)| (k.clone(), dfo_worldrules::yards::YardSite { x: o[0] + s.x, z: o[1] + s.z, ..s.clone() }))
            .collect()
    });
    let graves = if loc.map_table_data.location_type == crate::places::GRAVEYARD {
        crate::places::tombstone_boxes(&town.scene, &town.model_meshes)
    } else {
        Vec::new()
    };
    Ok(Some(RingTown {
        scene: town.scene,
        textures: town.textures,
        ground: px,
        yards: yards.unwrap_or_default(),
        graves,
        ports,
    }))
}

impl Ground {
    /// The ring's graveyards: each one's pixel and its headstones in the scene.
    pub fn ring_graves(&self) -> impl Iterator<Item = ((i32, i32), &[crate::places::StoneBox])> {
        self.ring_graves.iter().map(|(&p, g)| (p, g.as_slice()))
    }

    /// The port places of the ring's towns built about the eye, in the scene, keyed `mapId:kind`.
    pub fn ring_ports(&self) -> impl Iterator<Item = &(String, dfo_worldrules::yards::YardSite)> {
        self.ring_ports.values().flatten()
    }

    /// pkg-worldhosts: the yards of the ring's towns built about the eye, in the scene.
    pub fn ring_yards(&self) -> impl Iterator<Item = &crate::world::yards_host::FolkSite> {
        self.ring_yards.values().flatten()
    }

    /// Location `loc`'s town `town` (dfo-scene's, at its own origin) on its pixel's ground: the town, its entry and
    /// lights are moved onto the flattened rect, and its scene is kept here (`follow` hands it back with the ground).
    /// `blocks` and `own` serve the grid's blocks (the port's own first), as they served the town.
    pub fn new(
        arena2: &Path,
        loc: &Location,
        blocks: &BlocksFile,
        own: Option<&OwnBake>,
        town: &mut Loaded,
    ) -> Result<Ground, String> {
        let town_pixel =
            longitude_latitude_to_map_pixel(loc.map_table_data.longitude as i32, loc.map_table_data.latitude as i32);
        Ground::stamped(arena2, town_pixel, loc, blocks, own, None, town)
    }

    /// As `new`, on world pixel `town_pixel`: `loc` gives only the town's blocks and its type (a place past the Bay
    /// is a row the world host makes up, as the JS stamps it). A capital's slice (`capital`, its centre pixel) is
    /// stamped as `stamp_town` stamps one.
    pub fn stamped(
        arena2: &Path,
        town_pixel: (i32, i32),
        loc: &Location,
        blocks: &BlocksFile,
        own: Option<&OwnBake>,
        capital: Option<(i32, i32)>,
        town: &mut Loaded,
    ) -> Result<Ground, String> {
        let mut g = Ground::open(arena2, town_pixel)?;
        let woods = WoodsFile::new(&g.woods).map_err(|e| e.0)?;
        let ground = GroundWoods { bay: &woods, continent: &g.continent };
        let stamp = stamp_town(&ground, town_pixel, loc, blocks, own, capital, town)?;
        g.clear_rect = Some(stamp.1);
        g.stamp = Some(stamp);
        g.town = std::mem::take(&mut town.scene);
        Ok(g)
    }

    /// The bare ground about world pixel `pixel`, with no town on it; the scene's origin is the pixel's corner.
    pub fn open(arena2: &Path, pixel: (i32, i32)) -> Result<Ground, String> {
        let continent = Continent::load_default()
            .map_err(|e| format!("no continent bake ({e}): `node conformance/run-all.mjs` writes it"))?;
        let frame =
            Frame { x0: continent.x0 as f64, y0: continent.y0 as f64, w: continent.w as f64, h: continent.h as f64 };
        Ok(Ground {
            arena2: arena2.to_path_buf(),
            woods: Arc::new(read_arena2(arena2, "WOODS.WLD")?),
            maps: Arc::new([
                read_arena2(arena2, "MAPS.BSA")?,
                read_arena2(arena2, "CLIMATE.PAK")?,
                read_arena2(arena2, "POLITIC.PAK")?,
            ]),
            palette: DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?,
            continent: Arc::new(continent),
            town_pixel: pixel,
            stamp: None,
            clear_rect: None,
            town: SceneData::default(),
            stream: StreamState::new(TERRAIN_DISTANCE, Some(frame)),
            centre: None,
            pixels: HashMap::new(),
            archives: HashMap::new(),
            waters: HashMap::new(),
            grass: HashMap::new(),
            towns: HashMap::new(),
            ring_yards: HashMap::new(),
            ring_ports: HashMap::new(),
            ring_graves: HashMap::new(),
            asked: HashSet::new(),
            queue: Vec::new(),
            in_flight: None,
            builder: None,
            owed: Vec::new(),
            owed_since: None,
            events: Vec::new(),
            mid: None,
        })
    }

    /// The town's scene back, off its ground, for a town that stands alone after all.
    pub fn into_town(self) -> SceneData {
        self.town
    }

    /// The world climate (groundClimateIndex) of the origin's pixel.
    pub fn climate(&self) -> Result<i32, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let [m, c, p] = &*self.maps;
        let maps = MapsFile::new(m, c, p).map_err(|e| e.0)?;
        let (x, y) = self.town_pixel;
        Ok(GroundWoods { bay: &woods, continent: &self.continent }.climate(&maps, x, y))
    }

    /// The ground's height, metres, at the middle of the origin's pixel with no town on it.
    pub fn middle_height(&self) -> Result<f64, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let (x, y) = self.town_pixel;
        let t = build_pixel(&GroundWoods { bay: &woods, continent: &self.continent }, x, y)?;
        let mid = HEIGHTMAP_DIMENSION / 2;
        Ok(t.samples[mid * HEIGHTMAP_DIMENSION + mid] as f64 * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE)
    }

    /// The town pixel's flattened samples.
    #[cfg(test)]
    fn town_samples(&self) -> Result<Vec<f32>, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let ground = GroundWoods { bay: &woods, continent: &self.continent };
        let (x, y) = self.town_pixel;
        let (tiles, rect, level) = self.stamp.as_ref().ok_or("no town on the pixel")?;
        Ok(build_location_pixel(&ground, x, y, tiles.clone(), rect, *level)?.samples)
    }

    /// Built pixel `p`'s heightmap samples and tile bytes, None while it is not held.
    pub fn pixel_terrain(&self, p: (i32, i32)) -> Option<(&[f32], &[u8])> {
        self.pixels.get(&p).map(|px| (px.samples.as_slice(), px.tiles.as_slice()))
    }

    // pkg-winrows-pairs
    /// Built pixel `p`'s road painter's tiles (terrainGen.js `paths`), None while it is not held or no net painted.
    pub fn pixel_paths(&self, p: (i32, i32)) -> Option<&[u8]> {
        self.pixels.get(&p).map(|px| px.paths.as_slice()).filter(|m| !m.is_empty())
    }

    /// Every held pixel and its heightmap samples (the motor's floor reads them).
    pub fn held_pixels(&self) -> impl Iterator<Item = ((i32, i32), &[f32])> {
        self.pixels.iter().map(|(&p, px)| (p, px.samples.as_slice()))
    }

    /// The town's own scene as the stamp stood it, before the ground joins it.
    pub fn town_scene(&self) -> &SceneData {
        &self.town
    }

    /// The towns' meshes (the town's own and the ring neighbours' landed), without the ground's: the motor's walls.
    pub fn town_meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.town.meshes.iter().chain(self.towns.values().flat_map(|t| t.meshes.iter()))
    }

    /// Built pixel `p`'s nature flats (archive, record, scene position), None while it is not held.
    pub fn pixel_flats(&self, p: (i32, i32)) -> Option<&[(u16, u32, [f32; 3])]> {
        self.pixels.get(&p).map(|px| px.flats.as_slice())
    }

    /// A flat archive the gathering nodes draw from (an item archive), read once: its textures, to send, the first
    /// time; none after, or where it will not load.
    pub fn flat_archive(&mut self, a: u16) -> Vec<TextureData> {
        if self.archives.contains_key(&a) {
            return Vec::new();
        }
        match archive_textures(&self.arena2, &self.palette, a, true) {
            Ok((sizes, tex, _)) => {
                self.archives.insert(a, Some(sizes));
                tex
            }
            Err(e) => {
                eprintln!("dfo-app: texture archive {a} did not load ({e})");
                self.archives.insert(a, None);
                Vec::new()
            }
        }
    }

    /// A nature flat's billboard size (archive, record), once its archive is read.
    pub fn flat_size(&self, archive: u16, record: u32) -> Option<[f32; 2]> {
        self.archives.get(&archive)?.as_ref()?.get(record as usize).copied()
    }

    /// Pixel `p`'s world climate (groundClimateIndex) and, on the Bay, its region (BAY-OWN: POLITIC.PAK is the Bay's).
    pub fn pixel_land(&self, p: (i32, i32)) -> Result<(i32, Option<i32>), String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let [m, c, pk] = &*self.maps;
        let maps = MapsFile::new(m, c, pk).map_err(|e| e.0)?;
        let climate = GroundWoods { bay: &woods, continent: &self.continent }.climate(&maps, p.0, p.1);
        Ok((climate, dfo_terrain::in_bay(p.0, p.1).then(|| maps.region_index_at(p.0, p.1))))
    }

    /// The continent's frame in Bay coordinates, as the lands read their neighbours.
    pub fn lands_frame(&self) -> dfo_rulesg::lands::Frame {
        let c = &self.continent;
        dfo_rulesg::lands::Frame { x0: c.x0 as f64, y0: c.y0 as f64, w: c.w as f64, h: c.h as f64 }
    }

    /// The town pixel's stamped rect in its tiles (inclusive), None with no town on it.
    pub fn town_rect(&self) -> Option<(i32, i32, LocationRect)> {
        self.stamp.as_ref().map(|s| (self.town_pixel.0, self.town_pixel.1, s.1))
    }

    /// The pixel whose corner is the scene's origin.
    pub fn origin(&self) -> (i32, i32) {
        self.town_pixel
    }

    /// The map pixel under scene position `eye`.
    pub fn pixel_at(&self, eye: [f32; 3]) -> (i32, i32) {
        let (tx, ty) = self.town_pixel;
        // a pixel's corner is at ((x - tx) * size, -(y - ty) * size) and the pixel runs +x, +z from it
        (tx + (eye[0] as f64 / TERRAIN_SIZE).floor() as i32, ty - (eye[2] as f64 / TERRAIN_SIZE).floor() as i32)
    }

    /// The pixel held under scene point (x, z) and the point in that pixel's own metres.
    fn held_at(&self, x: f64, z: f64) -> Option<(&Pixel, f64, f64)> {
        let (tx, ty) = self.town_pixel;
        let p = (tx + (x / TERRAIN_SIZE).floor() as i32, ty - (z / TERRAIN_SIZE).floor() as i32);
        let o = corner(p, self.town_pixel);
        Some((self.pixels.get(&p)?, x - o[0] as f64, z - o[1] as f64))
    }

    /// The drawn ground's height at scene point (x, z) (src/world/terrain/terrainSurface.js walkGroundAt), None off the pixels held.
    pub fn height_at(&self, x: f64, z: f64) -> Option<f64> {
        let (p, lx, lz) = self.held_at(x, z)?;
        Some(walk_ground_at(&p.samples, lx, lz))
    }

    /// The drawn ground's normal at scene point (x, z) (surfaceNormalAt over its grid's vertex normals).
    pub fn normal_at(&self, x: f64, z: f64) -> Option<[f64; 3]> {
        let (p, lx, lz) = self.held_at(x, z)?;
        Some(surface_normal_at(&p.normals, lx, lz))
    }

    /// The tile byte under scene point (x, z) and the pixel's ground archive's grass.
    fn grass_tile(&self, x: f64, z: f64) -> Option<(u8, &GrassLook, &Pixel, f64, f64)> {
        let (p, lx, lz) = self.held_at(x, z)?;
        let (tx, tz) = ((lx / TILE).floor() as usize, (lz / TILE).floor() as usize);
        let byte = *p.tiles.get(tz.min(127) * 128 + tx.min(127))?;
        Some((byte, self.grass.get(&p.archive)?, p, lx, lz))
    }

    /// src/scenes/world.js frameGrass `keep`: the ground's height where a blade stands at (x, z), None where none does (off a
    /// grass record, a tile with any water corner, under the sea plane).
    // shortcut: a puddle record's dry part, road painters' paths, winter and a star's or a rite's clearing are not
    // asked (the app builds no roads or seasons yet); add them with those.
    pub fn grass_at(&self, x: f64, z: f64) -> Option<f64> {
        self.keep_at(x, z, false)
    }

    /// src/scenes/world.js frameGrass `keep(x, z, true)`: the jungle floor's keep, on its records (labGrass.js
    /// floorRecordsOf: the dirt and the grass by their place, whatever their colour) and the meadow's other laws.
    pub fn floor_at(&self, x: f64, z: f64) -> Option<f64> {
        self.keep_at(x, z, true)
    }

    fn keep_at(&self, x: f64, z: f64, floor: bool) -> Option<f64> {
        static WATER: std::sync::OnceLock<[u8; 256]> = std::sync::OnceLock::new();
        let (byte, (grass, _, floors), p, lx, lz) = self.grass_tile(x, z)?;
        let records = if floor { floors } else { grass };
        let rec = (byte >> 2) as usize;
        let wet = WATER.get_or_init(|| water_mask_table(true))[byte as usize] != 0;
        if rec == 0 || wet || !records.contains(&rec) {
            return None;
        }
        let h = walk_ground_at(&p.samples, lx, lz);
        (h > SCALED_OCEAN_ELEVATION * STREAMING_TERRAIN_SCALE + 0.5).then_some(h)
    }

    /// src/scenes/world.js frameGrass `ground`: the mean colour of the tile under (x, z), for a blade's root.
    pub fn grass_colour(&self, x: f64, z: f64) -> Option<[f64; 3]> {
        let (byte, (_, means, _), ..) = self.grass_tile(x, z)?;
        means.get((byte >> 2) as usize).copied()
    }

    /// One frame of the stream about `eye` (the frame `fit`): a crossing into another pixel lets go of the pixels that
    /// left the ring and owes the new ones, nearest first; the pixels owed build a frame's slice at a time
    /// (src/systems/buildBreather.js), the first follow's (a boot, a teleport) whole. When anything was built, let go or
    /// landed: the scene about it and the textures not yet sent.
    pub fn follow(&mut self, eye: [f32; 3], fit: FrameFit) -> Result<Option<(SceneData, Vec<TextureData>)>, String> {
        let at = self.pixel_at(eye);
        let mut changed = false;
        let mut textures = Vec::new();
        // A centre that will not build is tried again only from another pixel, not at every tick.
        if self.centre != Some(at) {
            let first = self.centre.is_none();
            self.centre = Some(at);
            self.retarget(at);
            changed = true;
            if first {
                textures.extend(self.build_owed(None)?);
            }
        }
        if !self.owed.is_empty() {
            let since = *self.owed_since.get_or_insert_with(Instant::now);
            let streaming_ms = since.elapsed().as_secs_f64() * 1000.0;
            let n = self.pixels.len();
            textures.extend(self.build_owed(Some(frame_fit_budget(FrameFit { streaming_ms, ..fit })))?);
            changed |= self.pixels.len() != n;
        }
        if self.owed.is_empty() {
            self.owed_since = None;
        }
        self.ask();
        if let Some(t) = self.land(false) {
            textures.extend(t);
            changed = true;
        }
        if let Some(m) = self.mid.as_mut() {
            if m.follow(at, false) {
                textures.extend(m.take_texture());
                changed = true;
            }
        }
        // Pixels built or let go the hosts have not heard of yet (a boot's first ring) change their scene too.
        changed |= !self.events.is_empty();
        Ok(changed.then(|| (self.scene(), textures)))
    }

    /// Build every pixel still owed and wait for every neighbour's town still owed to land (a still picture's ground);
    /// the scene and the textures not yet sent, or None when nothing was owed.
    pub fn settle(&mut self) -> Option<(SceneData, Vec<TextureData>)> {
        let owed = !self.owed.is_empty();
        let mut textures = self.build_owed(None).unwrap_or_else(|e| {
            eprintln!("dfo-app: the ground owed did not build ({e})");
            Vec::new()
        });
        self.owed_since = None;
        let landed = self.land(true);
        let ring = match (self.mid.as_mut(), self.centre) {
            (Some(m), Some(c)) => m.follow(c, true).then(|| m.take_texture()).flatten(),
            _ => None,
        };
        if !owed && landed.is_none() && ring.is_none() {
            return None;
        }
        textures.extend(landed.unwrap_or_default());
        textures.extend(ring);
        Some((self.scene(), textures))
    }

    /// The towns the builder has finished, each put on its pixel unless the pixel left the ring while it was built,
    /// and the next neighbour asked; with `wait`, until none is owed. The landed towns' textures, or None.
    fn land(&mut self, wait: bool) -> Option<Vec<TextureData>> {
        let mut landed: Option<Vec<TextureData>> = None;
        loop {
            self.ask();
            let Some(b) = self.builder.as_ref().filter(|_| self.in_flight.is_some()) else { break };
            let got = if wait { b.done.recv().map_err(|_| TryRecvError::Disconnected) } else { b.done.try_recv() };
            let (p, r) = match got {
                Ok(d) => d,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    eprintln!("dfo-app: the ring's town builder stopped; it starts again at the next ask");
                    // The town it was on is asked again of the next builder.
                    if let Some(p) = self.in_flight.take() {
                        self.asked.remove(&p);
                        self.queue.insert(0, p);
                    }
                    self.builder = None;
                    break;
                }
            };
            self.in_flight = None;
            match r {
                Ok(Some(t)) if self.pixels.contains_key(&p) => {
                    self.pixels.insert(p, t.ground);
                    self.towns.insert(p, t.scene);
                    self.ring_yards.insert(p, t.yards);
                    self.ring_graves.insert(p, t.graves);
                    self.ring_ports.insert(p, t.ports);
                    // The pixel stands again with its town on it: its hosts stand theirs afresh.
                    self.events.push(PixelEvent::Built(p));
                    landed.get_or_insert_with(Vec::new).extend(t.textures);
                }
                Ok(_) => {}
                // shortcut: a town that will not build is not asked again (src/scenes/world.js retries on BUILD_RETRY_MS); its
                // pixel stays bare ground until it leaves the ring and comes back.
                Err(e) => eprintln!("dfo-app: the town at {p:?} did not build ({e})"),
            }
        }
        landed
    }

    /// Send the next neighbour to the builder when it is idle (started at the first ask).
    fn ask(&mut self) {
        if self.in_flight.is_some() || self.queue.is_empty() {
            return;
        }
        if self.builder.is_none() {
            self.builder = Builder::spawn(&self.arena2, &self.woods, &self.maps, &self.continent);
        }
        let Some(b) = &self.builder else { return };
        let p = self.queue.remove(0);
        let water = self.pixels.get(&p).and_then(|px| self.waters.get(&px.archive)).cloned();
        if b.jobs.send(Job { pixel: p, origin: self.town_pixel, water }).is_ok() {
            self.asked.insert(p);
            self.in_flight = Some(p);
        } else {
            // The builder is gone: asked again of a new one at the next ask.
            self.queue.insert(0, p);
            self.builder = None;
        }
    }

    /// The near ring about `centre` built whole (the stream's retarget and every pixel it owes).
    #[cfg(test)]
    fn around(&mut self, centre: (i32, i32)) -> Result<Vec<TextureData>, String> {
        self.retarget(centre);
        self.build_owed(None)
    }

    /// The near ring of pixels about `centre` (src/scenes/world.js's crossing): those that left it are let go, with
    /// their towns built or still queued, and those it lacks are owed nearest first (StreamState's load order).
    // shortcut: only the near ring (stride 1) is built, as pixel_mesh takes stride-1 grids; the far ring's LOD
    // meshes and towns come with dfo-terrain's.
    fn retarget(&mut self, centre: (i32, i32)) {
        let mut wanted: Vec<(i32, i32)> = (self.stream.init(centre.0, centre.1).into_iter())
            .filter(|&(x, y)| self.stream.stride_for(x, y) == 1)
            .collect();
        let gone: Vec<(i32, i32)> = self.pixels.keys().filter(|p| !wanted.contains(p)).copied().collect();
        for p in gone {
            self.pixels.remove(&p);
            self.events.push(PixelEvent::Unbuilt(p));
        }
        self.towns.retain(|p, _| wanted.contains(p));
        self.ring_yards.retain(|p, _| wanted.contains(p));
        self.ring_graves.retain(|p, _| wanted.contains(p));
        self.ring_ports.retain(|p, _| wanted.contains(p));
        self.asked.retain(|p| wanted.contains(p));
        // A neighbour that left the ring while it waited is never built.
        self.queue.retain(|p| wanted.contains(p));
        // The eye's own pixel first: it stands on it.
        let d = |&(x, y): &(i32, i32)| (x - centre.0).abs().max((y - centre.1).abs());
        wanted.sort_by_key(d);
        self.owed = wanted.into_iter().filter(|p| !self.pixels.contains_key(p)).collect();
    }

    /// Build the pixels owed, nearest first: all of them (`slice` None), or at least one and more while the slice's
    /// milliseconds last. The textures their archives sent up.
    fn build_owed(&mut self, slice: Option<f64>) -> Result<Vec<TextureData>, String> {
        let start = Instant::now();
        let woods_bytes = self.woods.clone();
        let woods = WoodsFile::new(&woods_bytes).map_err(|e| e.0)?;
        let maps_bytes = self.maps.clone();
        let [m, c, p] = &*maps_bytes;
        let maps = MapsFile::new(m, c, p).map_err(|e| e.0)?;
        let continent = self.continent.clone();
        let ground = GroundWoods { bay: &woods, continent: &continent };
        let mut textures = Vec::new();
        while !self.owed.is_empty() {
            let p = self.owed.remove(0);
            self.build_one(&ground, &maps, p, &mut textures);
            if slice.is_some_and(|ms| start.elapsed().as_secs_f64() * 1000.0 >= ms) {
                break;
            }
        }
        Ok(textures)
    }

    /// Pixel `(x, y)` built on its ground (its archives' textures first, into `textures`) and published; its town, if
    /// it is a neighbour's, asked of the builder.
    fn build_one(
        &mut self,
        ground: &GroundWoods,
        maps: &MapsFile,
        (x, y): (i32, i32),
        textures: &mut Vec<TextureData>,
    ) {
        let climate = world_climate_settings(ground.climate(maps, x, y));
        let (archive, nature) = (climate.ground_archive as u16, climate.nature_archive as u16);
        // Its textures first: a pixel is built only once its ground's went up. An archive that will not load
        // leaves a hole (its ground) or no flats (its nature), as a pixel that will not build does.
        let mut ground_up = true;
        for (a, flat) in [(archive, false), (nature, true)] {
            let up = match self.archives.get(&a) {
                Some(sizes) => sizes.is_some(),
                None => match archive_textures(&self.arena2, &self.palette, a, flat) {
                    Ok((sizes, tex, looks)) => {
                        textures.extend(tex);
                        if let Some((water, grass)) = looks {
                            self.waters.insert(a, water);
                            self.grass.insert(a, grass);
                        }
                        self.archives.insert(a, Some(sizes));
                        true
                    }
                    Err(e) => {
                        eprintln!("dfo-app: texture archive {a} did not load ({e})");
                        self.archives.insert(a, None);
                        false
                    }
                },
            };
            ground_up &= up || flat;
        }
        if !ground_up {
            return;
        }
        let stamp = self.stamp.as_ref().filter(|_| (x, y) == self.town_pixel);
        // One pixel that will not build leaves a hole, not the last ring.
        match pixel_ground(ground, &self.woods, maps, (x, y), self.town_pixel, stamp, self.waters.get(&archive)) {
            Ok(px) => {
                self.pixels.insert((x, y), px);
                self.events.push(PixelEvent::Built((x, y)));
                // One with no ground is not asked.
                if (x, y) != self.town_pixel && !self.asked.contains(&(x, y)) && !self.queue.contains(&(x, y)) {
                    self.queue.push((x, y));
                }
            }
            Err(e) => eprintln!("dfo-app: pixel ({x}, {y}) did not build ({e})"),
        }
    }

    /// The rebuild door (src/scenes/world.js markRebuild): held pixels built again behind their views, `near` at the
    /// queue's head and `far` at its back. A pixel already owed, or not held, is passed over; a neighbour's town on
    /// one is asked again, so it lands on the new ground.
    pub fn rebuild(&mut self, near: &[(i32, i32)], far: &[(i32, i32)]) {
        let wants = |g: &Ground, p: &(i32, i32)| g.pixels.contains_key(p) && !g.owed.contains(p);
        let near: Vec<(i32, i32)> = near.iter().filter(|p| wants(self, p)).copied().collect();
        for p in near.iter().rev() {
            self.owed.insert(0, *p);
        }
        for p in far {
            if wants(self, p) {
                self.owed.push(*p);
            }
        }
        for p in near.iter().chain(far) {
            self.asked.remove(p);
        }
    }

    /// Whether pixel `p` is owed a build (behind its view, or not yet standing).
    pub fn owes(&self, p: (i32, i32)) -> bool {
        self.owed.contains(&p)
    }

    /// The pixels owed a build, nearest first.
    pub fn owed(&self) -> &[(i32, i32)] {
        &self.owed
    }

    /// The pixels built and let go since the last call, in order.
    pub fn take_events(&mut self) -> Vec<PixelEvent> {
        std::mem::take(&mut self.events)
    }

    /// What the hosts read of built pixel `p`, None while it is not held.
    pub fn built(&self, p: (i32, i32)) -> Option<BuiltPixel<'_>> {
        let px = self.pixels.get(&p)?;
        Some(BuiltPixel { key: world_pixel_key(p.0, p.1), corner: corner(p, self.town_pixel), pit: px.pit.as_ref() })
    }

    /// The rebuild door (world.js `_reskin.mark`, the landform sites' and the sweeps' rebuild queue): held pixels built
    /// again behind their views, the old build shown until the new one publishes (a Built event, no Unbuilt). A pixel
    /// with a neighbour's town is asked of the builder again, which lands its ground and town together; the rest are
    /// owed first, in the order given. A pixel not held, or already owed or asked, is passed over.
    pub fn rebuild_pixels(&mut self, pixels: &[(i32, i32)]) {
        for &p in pixels.iter().rev() {
            let waiting = self.owed.contains(&p) || self.queue.contains(&p) || self.in_flight == Some(p);
            if !self.pixels.contains_key(&p) || waiting {
                continue;
            }
            if self.towns.contains_key(&p) {
                self.asked.remove(&p);
                self.queue.insert(0, p);
            } else {
                self.owed.insert(0, p);
            }
        }
    }

    /// Start the middle ring past the near ring: built off the frame's thread from the next follow on.
    pub fn start_mid_ring(&mut self) {
        if self.mid.is_none() {
            self.mid = Some(MidRing::new(self.woods.clone(), self.maps.clone(), self.continent.clone()));
        }
    }

    /// The middle ring's mesh with the near ring's built pixels cut out, None before its first build landed.
    pub fn mid_ring(&mut self) -> Option<MeshData> {
        use std::hash::{Hash, Hasher};
        let centre = self.centre?;
        let mut held: Vec<(i32, i32)> = self.pixels.keys().copied().collect();
        held.sort_unstable();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        held.hash(&mut h);
        let pixels = &self.pixels;
        self.mid.as_mut()?.mesh(self.town_pixel, centre, |x, y| pixels.contains_key(&(x, y)), h.finish())
    }

    // pkg-worldhosts-passes
    /// The ARENA2 folder the ground reads (the snow's settlements read the Bay's locations there).
    pub fn arena2(&self) -> &Path {
        &self.arena2
    }

    /// The pixels held as the snow reads them (src/scenes/snowGround.js): each map pixel, its south-west corner in the
    /// scene, its height samples, its grid normals, its tile bytes (row 0 south) and its ground archive.
    pub fn snow_pixels(&self) -> Vec<SnowPixel<'_>> {
        let held = self.pixels.iter();
        held.map(|(&k, p)| (k, corner(k, self.town_pixel), &p.samples[..], &p.normals[..], &p.tiles[..], p.archive))
            .collect()
    }

    /// The raw tile byte under scene point (x, z) (world.js groundSampleAt's `tile`), None off the held pixels.
    pub fn tile_at(&self, x: f64, z: f64) -> Option<u8> {
        let k = self.pixel_at([x as f32, 0.0, z as f32]);
        let p = self.pixels.get(&k)?;
        let [cx, cz] = corner(k, self.town_pixel);
        let tile = TERRAIN_SIZE / 128.0;
        let (u, v) = ((x - f64::from(cx)) / tile, (z - f64::from(cz)) / tile);
        if !(0.0..128.0).contains(&u) || !(0.0..128.0).contains(&v) {
            return None;
        }
        p.tiles.get(v.floor() as usize * 128 + u.floor() as usize).copied()
    }
    // pkg-worldhosts-passes end

    /// Deep Waters' bakes of the pixels held, each with its corner in the scene.
    pub fn deep_pixels(&self) -> Vec<crate::world::deep::DeepEntry<'_>> {
        let held = self.pixels.iter();
        held.filter_map(|(&k, p)| Some((k, corner(k, self.town_pixel), p.deep.as_ref()?))).collect()
    }

    /// The water sheets of the pixels held, for the renderer's water pass.
    pub fn water(&self) -> Vec<WaterSheet> {
        self.pixels.values().filter_map(|p| p.water.clone()).collect()
    }

    /// The town, the neighbours' towns and the pixels held, the nature flats batched by texture.
    fn scene(&self) -> SceneData {
        let mut scene = self.town.clone();
        for t in self.towns.values() {
            scene.meshes.extend(t.meshes.iter().cloned());
            scene.billboards.extend(t.billboards.iter().cloned());
        }
        let mut batches: HashMap<(u16, u32), Vec<[f32; 3]>> = HashMap::new();
        for p in self.pixels.values() {
            scene.meshes.push(p.mesh.clone());
            for &(a, r, base) in &p.flats {
                batches.entry((a, r)).or_default().push(base);
            }
        }
        for ((a, r), bases) in batches {
            let Some(&size) = self.archives.get(&a).and_then(|s| s.as_ref()?.get(r as usize)) else { continue };
            scene.billboards.push(BillboardBatch { texture: TexKey::new(a, r as u16, 0), size, bases });
        }
        scene
    }
}

/// Every record of TEXTURE.`archive`: a ground archive's as they are, with its water's look; a flat archive's with
/// index 0 cut out and each record's billboard size.
fn archive_textures(arena2: &Path, palette: &DfPalette, archive: u16, flat: bool) -> Result<ArchiveRead, String> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name)?;
    let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| e.0)?;
    let (mut sizes, mut out, mut layers) = (Vec::new(), Vec::new(), Vec::new());
    for (r, rec) in tex.records().iter().enumerate() {
        // scaledBillboardSize: the scale adds trunc(size * scale / 256) texels, at 0.025 m a texel
        let size = |n: i32, sc: i16| ((n as f64 + (n as f64 * (sc as f64 / 256.0)).trunc()) * 0.025) as f32;
        if flat {
            sizes.push([size(rec.width, rec.scale_x), size(rec.height, rec.scale_y)]);
        }
        let Some(bmp) = tex.bitmap(r as i32, 0).map_err(|e| e.0)? else { continue };
        let rgba =
            if flat { get_color32(&bmp, palette, Some(0), 0, None, 255) } else { get_color32_default(&bmp, palette) }
                .map_err(|e| e.0)?;
        let key = TexKey::new(archive, r as u16, 0);
        out.push(TextureData::plain(key, rgba.width as u32, rgba.height as u32, rgba.colors.clone()));
        if !flat {
            layers.push(rgba);
        }
    }
    let tiles: Vec<Tile> =
        layers.iter().map(|l| Tile { width: l.width as usize, height: l.height as usize, colors: &l.colors }).collect();
    let grass = (grass_records_of(&tiles), tiles.iter().map(tile_mean_colour).collect(), floor_records_of(&tiles));
    let water = layers.first().map(|w| (body_color(w), puddle_masks(&layers).unwrap_or_default()));
    Ok((sizes, out, water.map(|w| (w, grass))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Kind;

    /// Arkbridge's town on its ground before its first `follow` (the town's scene moved into the ground), or None
    /// (and why) without ARENA2 or the continent's bake.
    fn arkbridge_ground() -> Option<(Ground, Loaded)> {
        let Some(a) = dfo_assets::arena2_path() else {
            eprintln!("skipped: no ARENA2 (set ARENA2_PATH)");
            return None;
        };
        if !dfo_terrain::continent::default_path().exists() {
            eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
            return None;
        }
        let [m, c, p] = [read_arena2(&a, "MAPS.BSA"), read_arena2(&a, "CLIMATE.PAK"), read_arena2(&a, "POLITIC.PAK")]
            .map(Result::unwrap);
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let r = maps.region_index("Daggerfall").unwrap();
        let reg = maps.region(r).unwrap();
        let loc = maps.location_in(&reg, r, reg.location_by_name("Arkbridge").unwrap()).unwrap();
        let mut town = Loaded::from_built(dfo_scene::load_town(&a, "Daggerfall", "Arkbridge").unwrap(), Kind::Exterior);
        let bytes = read_arena2(&a, "BLOCKS.BSA").unwrap();
        let g = Ground::new(&a, &loc, &BlocksFile::new(&bytes).unwrap(), None, &mut town).unwrap();
        Some((g, town))
    }

    /// Arkbridge on its ground, its first `follow` made.
    fn arkbridge() -> Option<(Ground, SceneData, Vec<TextureData>)> {
        let (mut g, _) = arkbridge_ground()?;
        let (scene, tex) = g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().expect("the first call builds");
        Some((g, scene, tex))
    }

    /// The Rainforest's ground is the Swamp's (402): its grass is an olive mud the meadow's colour test refuses, so
    /// about the eye at pixel (903, 273) only the jungle floor's keep (its records by place) takes the ground.
    #[test]
    fn the_jungle_floor_keeps_the_swamp_grass_the_meadow_refuses() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        if !dfo_terrain::continent::default_path().exists() {
            return;
        }
        let mut g = Ground::open(&a, (903, 273)).unwrap();
        let mid = TERRAIN_SIZE / 2.0;
        g.follow([mid as f32, 0.0, mid as f32], FrameFit::default()).unwrap();
        let ring = |keep: &dyn Fn(f64, f64) -> Option<f64>| {
            (0..64)
                .filter(|i| {
                    let an = *i as f64 / 64.0 * std::f64::consts::TAU;
                    keep(mid + 10.0 * an.cos(), mid + 10.0 * an.sin()).is_some()
                })
                .count()
        };
        assert_eq!(ring(&|x, z| g.grass_at(x, z)), 0, "the meadow stands none on the swamp's grass");
        assert!(ring(&|x, z| g.floor_at(x, z)) > 48, "the floor takes the ground about the eye");
    }

    #[test]
    fn the_town_stands_on_its_flattened_ground_amid_the_near_ring() {
        let Some((g, scene, tex)) = arkbridge() else { return };
        assert_eq!(g.pixel_at([1.0, 0.0, 1.0]), g.town_pixel);
        assert_eq!(scene.meshes.len(), g.town.meshes.len() + 25, "the town and a 5 x 5 ring");
        assert!(scene.billboards.len() > g.town.billboards.len(), "nature flats about the town");
        let sent: Vec<TexKey> = tex.iter().map(|t| t.key).collect();
        let flats = &scene.billboards[g.town.billboards.len()..];
        assert!(flats.iter().all(|b| sent.contains(&b.texture)), "every nature flat's texture went up");
        // The town's own ground lies just over the terrain's flattened rect.
        let (r, w) = (g.stamp.as_ref().unwrap().1, HEIGHTMAP_DIMENSION);
        let i = ((r.x_min + r.x_max) / 2) as usize * w + ((r.y_min + r.y_max) / 2) as usize;
        let town_floor = g.town.meshes.iter().map(|m| m.model[13]).fold(f32::MAX, f32::min);
        let terrain = g.town_samples().unwrap();
        let level = terrain[i] as f64 * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
        assert!((town_floor as f64 - level - TOWN_LIFT as f64).abs() < 1e-3, "{town_floor} over {level}");
    }

    #[test]
    fn the_rebuild_door_builds_held_pixels_again_near_first() {
        let Some((mut g, _, _)) = arkbridge() else { return };
        g.settle();
        g.take_events();
        let (tx, ty) = g.town_pixel;
        let (near, far, gone) = ((tx + 1, ty), (tx - 1, ty), (tx + 50, ty));
        g.rebuild(&[near, gone], &[far]);
        assert_eq!(g.owed(), &[near, far], "near at the head, far at the back, an unheld pixel passed over");
        g.rebuild(&[far], &[]);
        assert_eq!(g.owed().len(), 2, "one already owed is not owed twice");
        g.settle();
        let ev = g.take_events();
        assert!(ev.contains(&PixelEvent::Built(near)) && ev.contains(&PixelEvent::Built(far)), "{ev:?}");
        assert!(!g.owes(near) && g.pixels.contains_key(&near), "it stands again");
    }

    #[test]
    fn a_step_east_moves_the_ring_and_past_the_bay_builds_too() {
        let Some((mut g, _, _)) = arkbridge() else { return };
        g.settle();
        g.take_events();
        assert!(g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().is_none(), "the same pixel: nothing new");
        let east = [400.0 + TERRAIN_SIZE as f32, 0.0, 400.0];
        g.follow(east, FrameFit::default()).unwrap().expect("a crossing rebuilds");
        let (tx, ty) = g.town_pixel;
        assert_eq!(g.stream.current, (tx + 1, ty));
        // The crossing let the west column go at once and owes the east one, the eye's own pixel built first.
        let ev = g.take_events();
        assert_eq!(ev.iter().filter(|e| matches!(e, PixelEvent::Unbuilt((x, _)) if *x == tx - 2)).count(), 5);
        assert!(g.owed.len() < 5 && !g.owed.contains(&(tx + 1, ty)), "a slice built, not the whole column");
        let (scene, _) = g.settle().expect("the rest owed builds");
        let later = g.take_events();
        let on_east = |e: &&PixelEvent| matches!(e, PixelEvent::Built((x, _)) if *x == tx + 3);
        assert!(ev.iter().chain(&later).filter(on_east).count() >= 5, "the east column stands: {later:?}");
        assert!(g.pixels.contains_key(&(tx + 3, ty)) && !g.pixels.contains_key(&(tx - 2, ty)));
        assert!(g.towns.keys().chain(&g.asked).chain(&g.queue).all(|&(x, _)| x > tx - 2), "the west column let go");
        let ring: usize = g.towns.values().map(|t| t.meshes.len()).sum();
        assert_eq!(scene.meshes.len(), g.town.meshes.len() + ring + 25);
        // TAMRIEL-WIDE: west of the Bay's edge the continent's ground streams in.
        g.around((-5, 250)).unwrap();
        assert_eq!(g.pixels.len(), 25);
        assert!(g.pixels.keys().all(|&(x, _)| x < 0), "every pixel past the Bay");
    }

    #[test]
    fn a_rebuild_builds_held_pixels_again_behind_their_views() {
        let Some((mut g, _, _)) = arkbridge() else { return };
        g.settle();
        g.take_events();
        let (tx, ty) = g.town_pixel;
        let town_near = *g.towns.keys().next().expect("a neighbour's town landed");
        let bare = (tx - 2, ty - 2);
        let bare = if g.towns.contains_key(&bare) { (tx + 2, ty + 2) } else { bare };
        g.rebuild_pixels(&[bare, (tx, ty), town_near, (tx + 40, ty)]);
        assert_eq!(&g.owed[..], &[bare, (tx, ty)], "owed first, in order; one not held passed over");
        assert_eq!(g.queue.first(), Some(&town_near), "a town's pixel asked of the builder again");
        assert!(g.pixels.contains_key(&bare), "still shown while it builds");
        g.rebuild_pixels(&[bare]);
        assert_eq!(g.owed.len(), 2, "already owed: not owed twice");
        g.settle().expect("the rebuilds publish");
        let built: Vec<(i32, i32)> =
            g.take_events().iter().filter_map(|e| if let PixelEvent::Built(p) = e { Some(*p) } else { None }).collect();
        for p in [bare, (tx, ty), town_near] {
            assert!(built.contains(&p), "{p:?} published again: {built:?}");
        }
        assert!(g.towns.contains_key(&town_near), "its town stands again");
    }

    #[test]
    fn a_texture_archive_that_will_not_load_leaves_holes_and_is_not_read_every_tick() {
        let Some((mut g, _)) = arkbridge_ground() else { return };
        g.arena2 = std::env::temp_dir().join("dfo-app-no-such-arena2");
        let (scene, tex) =
            g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().expect("the town, with holes about it");
        assert!(tex.is_empty() && g.pixels.is_empty(), "no ground without its textures");
        assert_eq!(scene.meshes.len(), g.town.meshes.len());
        assert!(!g.archives.is_empty() && g.archives.values().all(Option::is_none), "each tried once");
        assert!(
            g.follow([401.0, 0.0, 401.0], FrameFit::default()).unwrap().is_none(),
            "the same pixel is not built again"
        );
    }

    #[test]
    fn a_town_whose_ground_will_not_build_stands_alone() {
        let Some((mut g, mut town)) = arkbridge_ground() else { return };
        let blocks = g.town.meshes.len();
        g.woods = Arc::new(Vec::new());
        crate::places::stand_on(&mut town, g);
        assert!(town.ground.is_none());
        assert_eq!(town.scene.meshes.len(), blocks, "its own blocks, not an empty scene");
    }

    #[test]
    fn a_coast_has_its_water_sheets_on_the_bay_and_past_it() {
        let Some((g, _)) = arkbridge_ground() else { return };
        for coast in [(659, 206), (1335, -412)] {
            let mut g = Ground::open(&g.arena2, coast).unwrap();
            g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().unwrap();
            let sheets = g.water();
            assert!(!sheets.is_empty(), "{coast:?} has water");
            // Each sheet lies where its pixel's ground mesh does.
            for s in &sheets {
                assert!(g.pixels.values().any(|p| p.mesh.model == s.model), "placed with its pixel");
                assert!(!s.puddles.is_empty() && s.body_color.iter().any(|c| *c > 0.0), "its climate's look");
            }
        }
        assert!(g.water().is_empty(), "Arkbridge's ring before its first follow holds none");
    }

    #[test]
    fn a_pixel_past_the_bay_with_no_town_is_bare_ground() {
        let Some((g, _)) = arkbridge_ground() else { return };
        let mut g = Ground::open(&g.arena2, (-300, 250)).unwrap();
        assert!(g.middle_height().unwrap() >= 0.0 && g.climate().is_ok());
        let (scene, tex) = g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().unwrap();
        assert_eq!(scene.meshes.len(), 25, "the near ring and no town");
        assert!(!tex.is_empty());
    }

    #[test]
    fn the_ground_answers_its_drawn_height_normal_and_grass_at_a_point() {
        let Some((mut g, _, _)) = arkbridge() else { return };
        // TAMRIEL-WIDE: the Bay's own ring, and one east of its edge.
        for centre in [g.town_pixel, (1100, 200)] {
            g.around(centre).unwrap();
            assert!(g.height_at(1e7, 1e7).is_none(), "off the ring");
            // The drawn mesh's corners lie on the surface the query reads (dry land: water carves its bed).
            let (mut on, mut n, mut grass) = (0, 0, 0);
            for p in g.pixels.values() {
                let m = &p.mesh;
                for v in m.positions.chunks_exact(3).step_by(97) {
                    let (x, z) = ((v[0] + m.model[12]) as f64 + 0.01, (v[2] + m.model[14]) as f64 + 0.01);
                    let Some(h) = g.height_at(x, z).filter(|_| v[1] as f64 > SCALED_OCEAN_ELEVATION + 3.0) else {
                        continue;
                    };
                    n += 1;
                    on += ((h - v[1] as f64).abs() < 0.05) as usize;
                    grass += g.grass_at(x, z).is_some() as usize;
                    assert!(g.grass_colour(x, z).is_some());
                    let up = g.normal_at(x, z).unwrap();
                    assert!((up.iter().map(|c| c * c).sum::<f64>() - 1.0).abs() < 1e-6 && up[1] > 0.0);
                }
            }
            assert!(n > 100 && on * 10 >= n * 9, "{centre:?}: {on} of {n} corners on the queried surface");
            // Past the Bay this ring is high rock, which grows none.
            assert!(grass > 0 || centre != g.town_pixel, "{centre:?}: some dry land is grass");
        }
    }

    #[test]
    fn a_deep_sea_pixel_the_hash_picks_opens_its_pit_in_the_floor_and_a_town_never_does() {
        use dfo_terrain::ocean_holes::is_pit_pixel;
        use dfo_terrain::seafloor::sample_mesh_local_y;
        let Some((g, _)) = arkbridge_ground() else { return };
        let rate = crate::world::stream::ocean_holes::default_settings().pit_spawn_rate;
        // BAY-OWN: the Bay's open sea west of Daggerfall (Deep Waters' bake is the Bay's own).
        let picked =
            (330..400).flat_map(|x| (280..340).map(move |y| (x, y))).filter(|&(x, y)| is_pit_pixel(x, y, rate));
        let mut opened = 0;
        for p in picked.take(12) {
            let mut sea = Ground::open(&g.arena2, p).unwrap();
            sea.owed = vec![p];
            sea.build_owed(None).unwrap();
            let Some(b) = sea.built(p) else { continue };
            let Some(pit) = b.pit else { continue };
            opened += 1;
            let deep = sea.pixels[&p].deep.as_ref();
            let floor = deep.and_then(|d| d.floor.as_ref()).expect("a pit is cut in a floor");
            let y = sample_mesh_local_y(&floor.heights, pit.local_x, pit.local_z).unwrap();
            assert!(
                pit.core.y > y && (pit.opening_y - y).abs() < 30.0,
                "{p:?}: the core on the sea, the opening at its floor"
            );
            assert!(pit.black.y < pit.core.y - 60.0, "{p:?}: the pit's black lies deep under its core");
        }
        assert!(opened > 0, "some deep pixel opens a pit");
        // Arkbridge's own pixel stands its town: never a pit.
        let (mut g, _, _) = arkbridge().unwrap();
        g.settle();
        assert!(g.built(g.town_pixel).unwrap().pit.is_none());
    }

    #[test]
    fn the_ring_says_each_pixel_built_once_with_its_world_key_past_the_bay_too() {
        let Some((g, _)) = arkbridge_ground() else { return };
        // TAMRIEL-WIDE: past the Bay's west edge.
        let mut g = Ground::open(&g.arena2, (-5, 250)).unwrap();
        g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().expect("the first ring");
        let ev = g.take_events();
        assert_eq!(ev.len(), 25);
        let keys: HashSet<u32> = ev.iter().map(|e| e.key()).collect();
        assert_eq!(keys.len(), 25, "every pixel its own key");
        assert!(ev.iter().all(|e| matches!(e, PixelEvent::Built(_)) && g.built(e.pixel()).is_some()));
        assert!(g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap().is_none(), "told once");
    }

    #[test]
    fn the_mid_ring_lands_off_the_thread_with_the_near_ring_cut_out_of_it() {
        use dfo_terrain::midring::{mid_ring_side, MID_RADIUS, MID_SUB};
        let Some((g, _)) = arkbridge_ground() else { return };
        // TAMRIEL-WIDE: past the Bay's west edge, the continent's ground.
        let mut g = Ground::open(&g.arena2, (-5, 250)).unwrap();
        g.start_mid_ring();
        assert!(g.mid_ring().is_none(), "nothing before the first follow");
        g.follow([400.0, 0.0, 400.0], FrameFit::default()).unwrap();
        let (_, tex) = g.settle().expect("the ring lands");
        let ring = g.mid_ring().expect("a mesh");
        let side = mid_ring_side(MID_RADIUS, MID_SUB);
        assert_eq!(ring.positions.len(), side * side * 3);
        assert!(tex.iter().any(|t| t.key == ring.draws[0].texture && t.width as usize == side), "its colours went up");
        // Every cell drawn lies off the near ring's 5 x 5 pixels about the base, and the rest are drawn.
        let drawn: usize = ring.draws.iter().map(|d| d.index_count as usize).sum();
        let cells = |pixels: usize| pixels * (MID_SUB * MID_SUB) as usize * 6;
        let all = (2 * MID_RADIUS + 1) as usize;
        assert_eq!(drawn, cells(all * all - 25));
        assert_eq!([ring.model[12], ring.model[14]], [0.0, 0.0], "its base is the origin's pixel");
    }

    /// Whether the continent's and the places' bakes are there (and why not).
    fn bakes() -> bool {
        let ok = dfo_terrain::continent::default_path().exists() && dfo_scene::places::default_path().exists();
        if !ok {
            eprintln!("skipped: no continent or places bake (node conformance/run-all.mjs)");
        }
        ok
    }

    /// A town on its ground at world pixel `at`, its first follow made and its neighbours' towns landed.
    fn settled(a: &Path, (px, py): (i32, i32)) -> (Ground, SceneData) {
        let place = dfo_intent::Place::Exterior { px, py, region: String::new(), location: String::new() };
        let mut g = crate::places::load(a, &place, true).unwrap().ground.expect("a town on its ground");
        let (scene, _) = g.settle().expect("its neighbours' towns land");
        (g, scene)
    }

    #[test]
    fn a_neighbours_town_stands_on_its_own_pixel_and_leaves_with_it() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        if !bakes() {
            return;
        }
        let [m, c, p] = [read_arena2(&a, "MAPS.BSA"), read_arena2(&a, "CLIMATE.PAK"), read_arena2(&a, "POLITIC.PAK")]
            .map(Result::unwrap);
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let r = maps.region_index("Daggerfall").unwrap();
        let reg = maps.region(r).unwrap();
        let pixel = |t: &dfo_assets::maps::MapTableEntry| {
            longitude_latitude_to_map_pixel(t.longitude as i32, t.latitude as i32)
        };
        let near = |a: (i32, i32), b: (i32, i32)| a != b && (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= 2;
        // A Bay place with another in its ring (past the Bay: the Imperial City's test below).
        let pixels: Vec<_> = reg.map_table.iter().map(pixel).collect();
        let at = *pixels.iter().find(|&&p| pixels.iter().any(|&q| near(p, q))).expect("two places in one ring");
        let (mut g, scene) = settled(&a, at);
        assert!(!g.towns.is_empty(), "{at:?}: a neighbour stands a town");
        assert!(g.queue.is_empty() && g.in_flight.is_none(), "{at:?}: none still owed");
        let ring: usize = g.towns.values().map(|t| t.meshes.len()).sum();
        assert_eq!(scene.meshes.len(), g.town.meshes.len() + ring + 25, "{at:?}");
        for (&p, t) in &g.towns {
            assert!(p != g.town_pixel && g.pixels.contains_key(&p), "{p:?} is a neighbour on its ground");
            // Its blocks stand inside its own pixel's square, over the ground flattened there.
            let [x0, z0] = corner(p, g.town_pixel);
            let size = TERRAIN_SIZE as f32;
            for m in &t.meshes {
                let (x, z) = (m.model[12], m.model[14]);
                assert!(x >= x0 - 1.0 && x <= x0 + size + 1.0 && z >= z0 - 1.0 && z <= z0 + size + 1.0, "{p:?}");
            }
        }
        // Far away: every town let go with its pixel, and none of them landed again.
        let away = (at.0 + 40, at.1);
        g.around(away).unwrap();
        assert!(g.towns.is_empty() && g.asked.is_empty());
        assert!(g.queue.iter().all(|&(x, _)| (x - away.0).abs() <= 2));
    }

    #[test]
    fn a_landmark_cut_across_slices_is_whole_when_its_neighbours_stream() {
        use dfo_scene::makers::imperial::{model, part_model, slice_rect, whole, IMPERIAL_PART_SLOT};
        use dfo_scene::makers::meshkit::{landmark, model_part};
        use dfo_scene::places::{PlacesBake, CAPITALS};
        let Some(a) = dfo_assets::arena2_path() else { return };
        if !bakes() {
            return;
        }
        let bake = PlacesBake::load_default().unwrap();
        let (k, ..) = bake.capital_on(2069, 658).expect("the Imperial City's centre slice");
        let pin = bake.capitals[k].clone().unwrap();
        let d = CAPITALS[k].dims;
        let slice = |(px, py): (i32, i32)| (py - pin.py + d.my) * d.w + (px - pin.px + d.mx);
        let (g, scene) = settled(&a, (pin.px, pin.py));
        assert_eq!(g.towns.len(), 24, "every neighbour is a slice of the city");
        // The ring's square in the city's frame: its slices' squares together.
        let rects: Vec<_> = g.pixels.keys().map(|&p| slice_rect(slice(p))).collect();
        let ring = [0, 1, 2, 3].map(|i| {
            let v = rects.iter().map(|r| r[i]);
            if i < 2 {
                v.fold(f64::MAX, f64::min)
            } else {
                v.fold(f64::MIN, f64::max)
            }
        });
        let mut cut = 0;
        for id in [model::WHITE_GOLD_TOWER, model::IMPERIAL_PALACE, model::PALACE_GARDENS, model::DISTRICT_WALLS] {
            let slot = (id - model::WHITE_GOLD_TOWER) * IMPERIAL_PART_SLOT;
            let parts: Vec<_> = (g.pixels.keys())
                .filter_map(|&p| part_model(920000 + slot + slice(p) as u32).map(|m| (p, m)))
                .filter(|(_, m)| !m.indices.is_empty())
                .collect();
            let tris: usize = parts.iter().map(|(_, m)| m.indices.len()).sum();
            let want = model_part(&landmark(&whole(id).unwrap()), ring).indices.len();
            assert_eq!(tris, want, "{id}: its parts in the ring make it whole there");
            // Each part stands in the scene, its own slice's or a neighbour's, and all at one level.
            let mut levels = Vec::new();
            for (p, part) in &parts {
                let m = (scene.meshes.iter())
                    .find(|m| m.positions == part.positions)
                    .unwrap_or_else(|| panic!("{id}: the part of {p:?} stands"));
                levels.push(m.model[13]);
            }
            assert!(levels.iter().all(|y| (y - levels[0]).abs() < 1e-3), "{id}: the slices meet level: {levels:?}");
            cut += (parts.len() > 1) as usize;
        }
        assert!(cut > 0, "a landmark cut across slices");
    }
}
