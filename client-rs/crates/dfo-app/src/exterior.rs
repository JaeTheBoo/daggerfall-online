//! A town on the world's ground: dfo-terrain's streaming grid about the camera (scenes/world.js's near ring), each
//! pixel's ground and nature flats, and the town flattened into its own pixel as DFU places a location. A pixel with
//! water has its ground carved into the water's bed and a water sheet over it (dfo-terrain's bed.rs).
//!
//! The scene's origin is the town pixel's corner and stays there: the source's pose is in that frame, so the stream's
//! floating origin is not applied.
// shortcut: no floating origin, so far from the town f32 loses precision; recentre when the seam carries a world
// position instead of a scene one.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_assets::baseimage::{get_color32, get_color32_default};
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, Location, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_render::{BillboardBatch, MeshData, PuddleMask, SceneData, TexKey, WaterSheet};
use dfo_scene::build::read_arena2;
use dfo_scene::own::OwnBake;
use dfo_terrain::bed::{body_color, pixel_bed, water_sheet};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::location::{set_location_tiles_with, tile_origin, LocationRect};
use dfo_terrain::nature::layout_nature;
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE};
use dfo_terrain::stream::{Frame, StreamState, TERRAIN_DISTANCE};
use dfo_terrain::water::puddle_masks;
use dfo_terrain::{build_grid, build_location_pixel, build_pixel, pixel_mesh, HeightSource, TERRAIN_SIZE};

use crate::places::Loaded;
use crate::world::TextureData;

/// Metres an RMB ground tile (a pixel is 128 of them).
const TILE: f64 = TERRAIN_SIZE / 128.0;
/// The town's own ground tiles sit this far over the flattened terrain, so they win the depth test.
const TOWN_LIFT: f32 = 0.05;

/// One pixel built: its ground mesh (placed), its nature flats (archive, record, base) and its water sheet.
struct Pixel {
    mesh: MeshData,
    flats: Vec<(u16, u32, [f32; 3])>,
    water: Option<WaterSheet>,
}

/// A ground archive's water: its body colour (record 0's average) and its puddle masks.
type WaterLook = ([f32; 3], Vec<PuddleMask>);

/// An archive read: each record's flat size, its textures, and a ground archive's water.
type ArchiveRead = (Vec<[f32; 2]>, Vec<TextureData>, Option<WaterLook>);

/// The ground about the camera, rebuilt when the camera crosses into another map pixel.
pub struct Ground {
    arena2: PathBuf,
    woods: Vec<u8>,
    maps: [Vec<u8>; 3],
    palette: DfPalette,
    continent: Continent,
    /// The pixel whose corner is the scene's origin: the town's.
    town_pixel: (i32, i32),
    /// The town pixel's stamped tiles and the location's rect; None for a pixel with no town on it.
    stamp: Option<(Vec<u8>, LocationRect)>,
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
}

/// Whether pixel-local point (x, z) metres lies in `rect`'s tiles.
fn in_tiles(rect: Option<LocationRect>, x: f64, z: f64) -> bool {
    let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    rect.is_some_and(|r| (r.x_min..=r.x_max).contains(&tx) && (r.y_min..=r.y_max).contains(&tz))
}

/// The location's whole grid in its pixel's tiles, with a city's clearance (3 tiles).
fn grid_rect(loc: &Location) -> LocationRect {
    let (ox, oy) = tile_origin(loc);
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as i32 * 16, e.height as i32 * 16);
    // The terrain stamp's clearance: three tiles round a city, two round anything else.
    let c = if loc.map_table_data.location_type == 0 { 3 } else { 2 };
    LocationRect { x_min: ox - c, x_max: ox + w - 1 + c, y_min: oy - c, y_max: oy + h - 1 + c }
}

impl Ground {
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
        Ground::stamped(arena2, town_pixel, loc, blocks, own, false, town)
    }

    /// As `new`, on world pixel `town_pixel`: `loc` gives only the town's blocks and its type (a place past the Bay
    /// is a row the world host makes up, as the JS stamps it). A capital's slice (`capital`) flattens its whole grid,
    /// as terrainTiles.js setLocationTiles gives a capital the pixel's rect and not its stamped tiles' bounds.
    pub fn stamped(
        arena2: &Path,
        town_pixel: (i32, i32),
        loc: &Location,
        blocks: &BlocksFile,
        own: Option<&OwnBake>,
        capital: bool,
        town: &mut Loaded,
    ) -> Result<Ground, String> {
        let mut tiles = vec![0u8; 128 * 128];
        // The port's own blocks stamp their ground as BSA blocks do, so the land under an own town's ground meshes
        // wears the same tiles. A grid that stamps nothing at all is flattened whole.
        let stamped = set_location_tiles_with(loc, blocks, own.map(|o| &o.blocks), &mut tiles);
        let rect = stamped.filter(|_| !capital).unwrap_or_else(|| grid_rect(loc));
        let mut g = Ground::open(arena2, town_pixel)?;
        g.clear_rect = Some(rect);
        g.stamp = Some((tiles, rect));
        // The rect is flattened to one level: the sample at its middle is the town's ground.
        let samples = g.town_samples()?;
        let mid = |lo: i32, hi: i32| ((lo + hi) / 2).clamp(0, HEIGHTMAP_DIMENSION as i32 - 1) as usize;
        let h = samples[mid(rect.x_min, rect.x_max) * HEIGHTMAP_DIMENSION + mid(rect.y_min, rect.y_max)] as f64
            * MAX_TERRAIN_HEIGHT
            * STREAMING_TERRAIN_SCALE;
        let (ox, oy) = tile_origin(loc);
        town.shift([(ox as f64 * TILE) as f32, h as f32 + TOWN_LIFT, (oy as f64 * TILE) as f32]);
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
            woods: read_arena2(arena2, "WOODS.WLD")?,
            maps: [
                read_arena2(arena2, "MAPS.BSA")?,
                read_arena2(arena2, "CLIMATE.PAK")?,
                read_arena2(arena2, "POLITIC.PAK")?,
            ],
            palette: DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?,
            continent,
            town_pixel: pixel,
            stamp: None,
            clear_rect: None,
            town: SceneData::default(),
            stream: StreamState::new(TERRAIN_DISTANCE, Some(frame)),
            centre: None,
            pixels: HashMap::new(),
            archives: HashMap::new(),
            waters: HashMap::new(),
        })
    }

    /// The town's scene back, off its ground, for a town that stands alone after all.
    pub fn into_town(self) -> SceneData {
        self.town
    }

    /// The world climate (groundClimateIndex) of the origin's pixel.
    pub fn climate(&self) -> Result<i32, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let [m, c, p] = &self.maps;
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
    fn town_samples(&self) -> Result<Vec<f32>, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let ground = GroundWoods { bay: &woods, continent: &self.continent };
        let (x, y) = self.town_pixel;
        let (tiles, rect) = self.stamp.as_ref().ok_or("no town on the pixel")?;
        Ok(build_location_pixel(&ground, x, y, tiles.clone(), rect)?.samples)
    }

    /// The map pixel under scene position `eye`.
    pub fn pixel_at(&self, eye: [f32; 3]) -> (i32, i32) {
        let (tx, ty) = self.town_pixel;
        // a pixel's corner is at ((x - tx) * size, -(y - ty) * size) and the pixel runs +x, +z from it
        (tx + (eye[0] as f64 / TERRAIN_SIZE).floor() as i32, ty - (eye[2] as f64 / TERRAIN_SIZE).floor() as i32)
    }

    /// When `eye` stands in another pixel than the last call's: the scene about it and the textures not yet sent.
    pub fn follow(&mut self, eye: [f32; 3]) -> Result<Option<(SceneData, Vec<TextureData>)>, String> {
        let at = self.pixel_at(eye);
        if self.centre == Some(at) {
            return Ok(None);
        }
        // A centre that will not build is tried again only from another pixel, not at every tick.
        self.centre = Some(at);
        self.around(at).map(Some)
    }

    /// The town and the near ring of pixels about `centre`.
    // shortcut: only the near ring (stride 1) is built, as pixel_mesh takes stride-1 grids; the far ring's LOD
    // meshes come with dfo-terrain's. All of it is built on the frame's thread at a crossing (a hitch).
    fn around(&mut self, centre: (i32, i32)) -> Result<(SceneData, Vec<TextureData>), String> {
        let wanted: Vec<(i32, i32)> = (self.stream.init(centre.0, centre.1).into_iter())
            .filter(|&(x, y)| self.stream.stride_for(x, y) == 1)
            .collect();
        self.pixels.retain(|p, _| wanted.contains(p));
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let [m, c, p] = &self.maps;
        let maps = MapsFile::new(m, c, p).map_err(|e| e.0)?;
        let ground = GroundWoods { bay: &woods, continent: &self.continent };
        let mut textures = Vec::new();
        for &(x, y) in &wanted {
            if self.pixels.contains_key(&(x, y)) {
                continue;
            }
            let climate = world_climate_settings(ground.climate(&maps, x, y));
            let (archive, nature) = (climate.ground_archive as u16, climate.nature_archive as u16);
            let stamp = self.stamp.as_ref().filter(|_| (x, y) == self.town_pixel);
            let rect = stamp.map(|s| s.1);
            let built = match stamp {
                Some((tiles, rect)) => build_location_pixel(&ground, x, y, tiles.clone(), rect),
                None => build_pixel(&ground, x, y),
            };
            // One pixel that will not build leaves a hole, not the last ring.
            let t = match built {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("dfo-app: pixel ({x}, {y}) did not build ({e})");
                    continue;
                }
            };
            // Water carves its bed into the ground drawn; the sheet lies over the ground as it stood.
            let grid = build_grid(&ground, x, y, &t.samples, 1);
            let bed = pixel_bed(&ground, x, y, &grid, &t.tilemap_bytes, 1);
            let mut mesh = pixel_mesh(bed.as_ref().map_or(&grid, |b| &b.ground), &t.tilemap_bytes, archive);
            let o = [
                ((x - self.town_pixel.0) as f64 * TERRAIN_SIZE) as f32,
                ((self.town_pixel.1 - y) as f64 * TERRAIN_SIZE) as f32,
            ];
            mesh.model[12] = o[0];
            mesh.model[14] = o[1];
            let flats =
                layout_nature(&t.samples, &t.tilemap, x, y, ground.height(x, y), climate.climate_type, rect.as_ref())
                    .into_iter()
                    .filter(|f| !in_tiles(self.clear_rect.filter(|_| (x, y) == self.town_pixel), f.x, f.z))
                    .map(|f| (nature, f.record, [f.x as f32 + o[0], f.y as f32, f.z as f32 + o[1]]))
                    .collect();
            // Its textures first: a pixel is held only once its ground's went up. An archive that will not load
            // leaves a hole (its ground) or no flats (its nature), as a pixel that will not build does.
            let mut ground_up = true;
            for (a, flat) in [(archive, false), (nature, true)] {
                let up = match self.archives.get(&a) {
                    Some(sizes) => sizes.is_some(),
                    None => match archive_textures(&self.arena2, &self.palette, a, flat) {
                        Ok((sizes, tex, water)) => {
                            textures.extend(tex);
                            self.waters.extend(water.map(|w| (a, w)));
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
                continue;
            }
            let water = self.waters.get(&archive).and_then(|(body, puddles)| {
                water_sheet(&grid, bed.as_ref(), &t.tilemap_bytes, 1, mesh.model, *body, puddles.clone())
            });
            self.pixels.insert((x, y), Pixel { mesh, flats, water });
        }
        Ok((self.scene(), textures))
    }

    /// The water sheets of the pixels held, for the renderer's water pass.
    pub fn water(&self) -> Vec<WaterSheet> {
        self.pixels.values().filter_map(|p| p.water.clone()).collect()
    }

    /// The town and the pixels held, the flats batched by texture.
    fn scene(&self) -> SceneData {
        let mut scene = self.town.clone();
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
    let water = layers.first().map(|w| (body_color(w), puddle_masks(&layers).unwrap_or_default()));
    Ok((sizes, out, water))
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
        let (scene, tex) = g.follow([400.0, 0.0, 400.0]).unwrap().expect("the first call builds");
        Some((g, scene, tex))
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
    fn a_step_east_moves_the_ring_and_past_the_bay_builds_too() {
        let Some((mut g, _, _)) = arkbridge() else { return };
        assert!(g.follow([400.0, 0.0, 400.0]).unwrap().is_none(), "the same pixel: nothing new");
        let east = [400.0 + TERRAIN_SIZE as f32, 0.0, 400.0];
        let (scene, _) = g.follow(east).unwrap().expect("a crossing rebuilds");
        let (tx, ty) = g.town_pixel;
        assert_eq!(g.stream.current, (tx + 1, ty));
        assert!(g.pixels.contains_key(&(tx + 3, ty)) && !g.pixels.contains_key(&(tx - 2, ty)));
        assert_eq!(scene.meshes.len(), g.town.meshes.len() + 25);
        // TAMRIEL-WIDE: west of the Bay's edge the continent's ground streams in.
        g.around((-5, 250)).unwrap();
        assert_eq!(g.pixels.len(), 25);
        assert!(g.pixels.keys().all(|&(x, _)| x < 0), "every pixel past the Bay");
    }

    #[test]
    fn a_texture_archive_that_will_not_load_leaves_holes_and_is_not_read_every_tick() {
        let Some((mut g, _)) = arkbridge_ground() else { return };
        g.arena2 = std::env::temp_dir().join("dfo-app-no-such-arena2");
        let (scene, tex) = g.follow([400.0, 0.0, 400.0]).unwrap().expect("the town, with holes about it");
        assert!(tex.is_empty() && g.pixels.is_empty(), "no ground without its textures");
        assert_eq!(scene.meshes.len(), g.town.meshes.len());
        assert!(!g.archives.is_empty() && g.archives.values().all(Option::is_none), "each tried once");
        assert!(g.follow([401.0, 0.0, 401.0]).unwrap().is_none(), "the same pixel is not built again");
    }

    #[test]
    fn a_town_whose_ground_will_not_build_stands_alone() {
        let Some((mut g, mut town)) = arkbridge_ground() else { return };
        let blocks = g.town.meshes.len();
        g.woods.clear();
        crate::places::stand_on(&mut town, g);
        assert!(town.ground.is_none());
        assert_eq!(town.scene.meshes.len(), blocks, "its own blocks, not an empty scene");
    }

    #[test]
    fn a_coast_has_its_water_sheets_on_the_bay_and_past_it() {
        let Some((g, _)) = arkbridge_ground() else { return };
        for coast in [(659, 206), (1335, -412)] {
            let mut g = Ground::open(&g.arena2, coast).unwrap();
            g.follow([400.0, 0.0, 400.0]).unwrap().unwrap();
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
        let (scene, tex) = g.follow([400.0, 0.0, 400.0]).unwrap().unwrap();
        assert_eq!(scene.meshes.len(), 25, "the near ring and no town");
        assert!(!tex.is_empty());
    }
}
