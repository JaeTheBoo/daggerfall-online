//! A town on the world's ground: dfo-terrain's streaming grid about the camera (scenes/world.js's near ring), each
//! pixel's ground and nature flats, and the town flattened into its own pixel as DFU places a location.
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
use dfo_render::{BillboardBatch, MeshData, SceneData, TexKey};
use dfo_scene::build::read_arena2;
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::location::{set_location_tiles, tile_origin, LocationRect};
use dfo_terrain::nature::layout_nature;
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE};
use dfo_terrain::stream::{Frame, StreamState, TERRAIN_DISTANCE};
use dfo_terrain::{build_grid, build_location_pixel, build_pixel, pixel_mesh, HeightSource, TERRAIN_SIZE};

use crate::places::Loaded;
use crate::world::TextureData;

/// Metres an RMB ground tile (a pixel is 128 of them).
const TILE: f64 = TERRAIN_SIZE / 128.0;
/// The town's own ground tiles sit this far over the flattened terrain, so they win the depth test.
const TOWN_LIFT: f32 = 0.05;

/// One pixel built: its ground mesh (placed) and its nature flats (archive, record, base).
struct Pixel {
    mesh: MeshData,
    flats: Vec<(u16, u32, [f32; 3])>,
}

/// The ground about the camera, rebuilt when the camera crosses into another map pixel.
pub struct Ground {
    arena2: PathBuf,
    woods: Vec<u8>,
    maps: [Vec<u8>; 3],
    palette: DfPalette,
    continent: Continent,
    town_pixel: (i32, i32),
    /// The town pixel's stamped tiles and the location's rect.
    stamp: (Vec<u8>, LocationRect),
    /// The town's own scene, already on its ground.
    town: SceneData,
    stream: StreamState,
    pixels: HashMap<(i32, i32), Pixel>,
    /// Archives whose textures went up, with each record's flat size (empty for a ground archive).
    archives: HashMap<u16, Vec<[f32; 2]>>,
}

impl Ground {
    /// Location `loc`'s town `town` (dfo-scene's, at its own origin) on its pixel's ground: the town, its entry and
    /// lights are moved onto the flattened rect, and its scene is kept here (`follow` hands it back with the ground).
    pub fn new(arena2: &Path, loc: &Location, town: &mut Loaded) -> Result<Ground, String> {
        let continent = Continent::load_default()
            .map_err(|e| format!("no continent bake ({e}): `node conformance/run-all.mjs` writes it"))?;
        let frame =
            Frame { x0: continent.x0 as f64, y0: continent.y0 as f64, w: continent.w as f64, h: continent.h as f64 };
        let town_pixel =
            longitude_latitude_to_map_pixel(loc.map_table_data.longitude as i32, loc.map_table_data.latitude as i32);
        let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
        let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
        let mut tiles = vec![0u8; 128 * 128];
        let rect = set_location_tiles(loc, &blocks, &mut tiles).ok_or("the location stamps no ground tile")?;
        let mut g = Ground {
            arena2: arena2.to_path_buf(),
            woods: read_arena2(arena2, "WOODS.WLD")?,
            maps: [
                read_arena2(arena2, "MAPS.BSA")?,
                read_arena2(arena2, "CLIMATE.PAK")?,
                read_arena2(arena2, "POLITIC.PAK")?,
            ],
            palette: DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?,
            continent,
            town_pixel,
            stamp: (tiles, rect),
            town: SceneData::default(),
            stream: StreamState::new(TERRAIN_DISTANCE, Some(frame)),
            pixels: HashMap::new(),
            archives: HashMap::new(),
        };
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

    /// The town pixel's flattened samples.
    fn town_samples(&self) -> Result<Vec<f32>, String> {
        let woods = WoodsFile::new(&self.woods).map_err(|e| e.0)?;
        let ground = GroundWoods { bay: &woods, continent: &self.continent };
        let (x, y) = self.town_pixel;
        Ok(build_location_pixel(&ground, x, y, self.stamp.0.clone(), &self.stamp.1)?.samples)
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
        if !self.pixels.is_empty() && self.stream.current == at {
            return Ok(None);
        }
        let r = self.around(at).map(Some);
        if r.is_err() {
            // Built anew at the next call; the textures sent this time are sent again then.
            self.pixels.clear();
            self.archives.clear();
        }
        r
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
            let town = (x, y) == self.town_pixel;
            let rect = town.then_some(self.stamp.1);
            let built = if town {
                build_location_pixel(&ground, x, y, self.stamp.0.clone(), &self.stamp.1)
            } else {
                build_pixel(&ground, x, y)
            };
            // One pixel that will not build leaves a hole, not the last ring.
            let t = match built {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("dfo-app: pixel ({x}, {y}) did not build ({e})");
                    continue;
                }
            };
            let mut mesh = pixel_mesh(&build_grid(&ground, x, y, &t.samples, 1), &t.tilemap_bytes, archive);
            let o = [
                ((x - self.town_pixel.0) as f64 * TERRAIN_SIZE) as f32,
                ((self.town_pixel.1 - y) as f64 * TERRAIN_SIZE) as f32,
            ];
            mesh.model[12] = o[0];
            mesh.model[14] = o[1];
            let flats =
                layout_nature(&t.samples, &t.tilemap, x, y, ground.height(x, y), climate.climate_type, rect.as_ref())
                    .into_iter()
                    .map(|f| (nature, f.record, [f.x as f32 + o[0], f.y as f32, f.z as f32 + o[1]]))
                    .collect();
            // Its textures first: a pixel is held only once they went up.
            for (a, flat) in [(archive, false), (nature, true)] {
                if !self.archives.contains_key(&a) {
                    let (sizes, tex) = archive_textures(&self.arena2, &self.palette, a, flat)?;
                    self.archives.insert(a, sizes);
                    textures.extend(tex);
                }
            }
            self.pixels.insert((x, y), Pixel { mesh, flats });
        }
        Ok((self.scene(), textures))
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
            let Some(&size) = self.archives.get(&a).and_then(|s| s.get(r as usize)) else { continue };
            scene.billboards.push(BillboardBatch { texture: TexKey::new(a, r as u16, 0), size, bases });
        }
        scene
    }
}

/// Every record of TEXTURE.`archive`: a ground archive's as they are, a flat archive's with index 0 cut out and each
/// record's billboard size.
fn archive_textures(
    arena2: &Path,
    palette: &DfPalette,
    archive: u16,
    flat: bool,
) -> Result<(Vec<[f32; 2]>, Vec<TextureData>), String> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name)?;
    let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| e.0)?;
    let (mut sizes, mut out) = (Vec::new(), Vec::new());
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
        out.push(TextureData::plain(key, rgba.width as u32, rgba.height as u32, rgba.colors));
    }
    Ok((sizes, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Kind;

    /// Arkbridge's town on its ground, or None (and why) without ARENA2 or the continent's bake.
    fn arkbridge() -> Option<(Ground, SceneData, Vec<TextureData>)> {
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
        let mut g = Ground::new(&a, &loc, &mut town).unwrap();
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
        let (r, w) = (g.stamp.1, HEIGHTMAP_DIMENSION);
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
}
