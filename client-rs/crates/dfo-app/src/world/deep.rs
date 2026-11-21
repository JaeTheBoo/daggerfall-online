//! Deep Waters on this screen (scenes/deepWatersHost.js and src/scenes/world.js's DW-C draws): each Bay pixel's bake as the
//! ground builds it (src/world/deepWater/deepWatersPixel.js buildDeepWatersPixel: the floor, the surface and the cap that hides or clips
//! the pixel's own ground), its floor and surface on the GPU, the pass's frame from the camera, the world's fog and the
//! sea, the floors after the ground, the distance fog over the sky, the underside while the eye is under the sea and
//! the look under it. The pass binds its own group 0, so each of its draws comes last in its stage (the renderer binds
//! the frame's after).

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use dfo_assets::baseimage::get_color32_default;
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_hosts::sea::deep::{seafloor_ambient_boost, seafloor_palette, seafloor_texture, seafloor_texture_strength};
use dfo_hosts::sea::deep_host::DeepBuild;
use dfo_hosts::sea::ocean_holes::Pit;
use dfo_render::deep_waters::{surface_scroll_at, UnderLook};
use dfo_render::deep_waters::{DeepFrame, DeepMesh, DeepPixelGpu, DeepTexture, DeepWatersPass, FloorDraw, Palette};
use dfo_render::{wgpu, Camera, Fog, Gpu, Lighting};
use dfo_rulesu::deep_bakes::{
    location_rect_rows, nearby_local_y, neighbours_of, rects_fingerprint, rects_lookup, RectLocation, RectRow,
};
use dfo_scene::build::read_arena2;
use dfo_terrain::continent::GroundWoods;
use dfo_terrain::deepwaters::bake::{build_global, classify_pixel, DeepWatersBake, GlobalBake, PIXEL_MIXED};
use dfo_terrain::deepwaters::cache::{cached_global, fnv1a};
use dfo_terrain::deepwaters::cap::cap_decision;
use dfo_terrain::deepwaters::surface::{build_surface_mesh, should_have_surface, SurfaceInput};
use dfo_terrain::deepwaters::tile::DeepWaterTileData;
use dfo_terrain::location::set_location_tiles;
use dfo_terrain::seafloor::{build_floor_mesh, compute_hole_mask, dw_ocean_local_y, DW_TERRAIN_HEIGHT};
use dfo_terrain::underwater::look::{underwater_look_uniforms, LookFrame};
use dfo_terrain::{in_bay, PixelTerrain};

use crate::world::stream::ocean_holes::{default_settings, open_pit};

/// SURFACE_TEXTURE: the sea's surface wears TEXTURE.302's first record.
const SURFACE_TEXTURE: (i32, i32) = (302, 0);

/// The Bay's sea mask, built (or read from the cache) once a run.
static GLOBAL: OnceLock<GlobalBake> = OnceLock::new();
/// The location rects the Bay's bake reads, read once a run.
static RECTS: OnceLock<Vec<RectRow>> = OnceLock::new();

/// deepWatersLocationRects over the Bay's classic locations (MAPS.BSA's tables, BLOCKS.BSA's ground read once): a
/// location's rect is its stamped tiles' (terrainTiles.js locationRectReader). None when BLOCKS.BSA will not load.
// shortcut: no town reads as one the meets read (townMeetsHost.js meetsTown) and no outline rides a row (the Bay
// bake blends the rect alone, its own departure); both wait on the meets' towns in the bake.
fn location_rects(woods: &WoodsFile, maps: &MapsFile) -> Vec<RectRow> {
    let bytes = dfo_assets::arena2_path().and_then(|a| read_arena2(&a, "BLOCKS.BSA").ok());
    let Some(blocks) = bytes.as_deref().and_then(|b| BlocksFile::new(b).ok()) else {
        return Vec::new();
    };
    let mut rects = Vec::new();
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        for (i, e) in reg.map_table.iter().enumerate() {
            let (px, py) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
            // only a pixel the bound cannot settle keeps a row (location_rect_rows asks again); the rest go unread
            if !in_bay(px, py) || classify_pixel(woods, px, py) != PIXEL_MIXED {
                continue;
            }
            let Ok(loc) = maps.location_in(&reg, r, i) else { continue };
            let rect = set_location_tiles(&loc, &blocks, &mut [0u8; 128 * 128])
                .unwrap_or_else(|| crate::exterior::grid_rect(&loc));
            rects.push((px, py, move || (rect, None)));
        }
    }
    let locations = rects
        .iter()
        .map(|(px, py, rect_of)| Some(RectLocation { px: *px, py: *py, spawned: false, meets: false, rect_of }));
    location_rect_rows(locations, |x, y| classify_pixel(woods, x, y))
}

/// buildDeepWatersPixel over a pixel the ground just built: None off the Bay (the bake's frame is the Bay's) or where
/// the pixel has no sea. The surface is always asked (the mod's spawnSurfaces default). `near` hands a built pixel's
/// height samples (None where none stands), the floor's neighbours (deepWatersHost.js `jobFor`).
pub fn bake_pixel<'n>(
    ground: &GroundWoods,
    woods_bytes: &[u8],
    maps: &MapsFile,
    (px, py): (i32, i32),
    t: &PixelTerrain,
    has_location: bool,
    near: &dyn Fn(i32, i32) -> Option<&'n [f32]>,
) -> Option<(DeepBuild, Option<Pit>)> {
    // BAY-OWN: DeepWatersBake's frame is WOODS.WLD's own grid. shortcut: the Eltheric's and the continent's bakes
    // (dfo-terrain ether_bake, tamriel_bake) stand apart, while the tile, the cap and the surface take the Bay's bake
    // type alone; route them (dfo-rulesu water_bake_of) once those take any bake.
    if !in_bay(px, py) {
        return None;
    }
    let woods = ground.bay;
    let rows = RECTS.get_or_init(|| location_rects(woods, maps));
    let global = GLOBAL.get_or_init(|| {
        let at = rects_lookup(rows);
        cached_global(fnv1a(woods_bytes), rects_fingerprint(rows), || {
            build_global(woods, &|x, y| at(x, y).map(|r| r.rect))
        })
    });
    let at = rects_lookup(rows);
    let bake = DeepWatersBake::new(woods, global.clone(), Box::new(move |x, y| at(x, y).map(|r| r.rect)));
    let climate_at = |x: i32, y: i32| ground.climate(maps, x, y);
    let climate_at: &dyn Fn(i32, i32) -> i32 = &climate_at;
    let tile =
        DeepWaterTileData::new((px, py), &t.samples, &t.tilemap, climate_at(px, py), Some(climate_at), Some(&bake));
    let m = tile.map_data();
    let mut out = DeepBuild {
        ocean: tile.is_ocean_connected,
        fallback: tile.uses_local_water_fallback,
        biome_climate_index: tile.biome_climate_index,
        ..DeepBuild::default()
    };
    if tile.is_ocean_connected && tile.has_distance_field() {
        if let Some((holes, true)) = compute_hole_mask(&m, &tile) {
            let ocean = dw_ocean_local_y();
            let nb = neighbours_of(px, py, near);
            let nearby = |lx: f64, lz: f64| nearby_local_y(&t.samples, &nb, lx, lz);
            out.floor = Some(build_floor_mesh(&m, &tile, Some(&holes), ocean, DW_TERRAIN_HEIGHT, None, Some(&nearby)));
            out.holes = Some(holes);
            let cap = cap_decision(px, py, &m, &t.tilemap_bytes, Some(&bake));
            (out.cap_hide, out.cap_tilemap) = (cap.hide, cap.tilemap);
        }
    }
    if should_have_surface(px, py, &m, Some(&bake)) {
        out.surface = build_surface_mesh(&SurfaceInput {
            map_pixel: (px, py),
            map_data: m,
            tilemap_bytes: Some(&t.tilemap_bytes),
            tile: Some(&tile),
            bake: Some(&bake),
        });
    }
    // The ocean hole its floor opens, cut as the floor is made (src/scenes/oceanHolesHost.js processTerrain).
    let pit = open_pit((px, py), &mut out, &bake, has_location, &default_settings());
    (out.floor.is_some() || out.surface.is_some()).then_some((out, pit))
}

/// A built pixel's bake as the ground hands it: its key, its corner in the scene and the bake.
pub type DeepEntry<'a> = ((i32, i32), [f32; 2], &'a DeepBuild);

/// One pixel's GPU half and how its floor is drawn.
struct Standing {
    gpu: DeepPixelGpu,
    corner: [f32; 2],
    texture: Option<(i32, i32)>,
    strength: f32,
    palette: Palette,
}

pub struct Deep {
    /// The pass's draws make their small uniform buffers as they record, so the frame's handles are kept here.
    gpu: Gpu,
    pass: DeepWatersPass,
    under: bool,
    fog: bool,
    arena2: Option<std::path::PathBuf>,
    palette: Option<DfPalette>,
    pixels: HashMap<(i32, i32), Standing>,
    textures: HashMap<(i32, i32), Option<DeepTexture>>,
    surface_texture: bool,
    boost: f32,
}

/// A TEXTURE record as the mod reads it (GetTexture2D), RGBA; None when the archive will not load.
fn record_rgba(arena2: &Path, palette: &DfPalette, (archive, record): (i32, i32)) -> Option<(u32, u32, Vec<u8>)> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name).ok()?;
    let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).ok()?;
    let bmp = tex.bitmap(record, 0).ok()??;
    let c = get_color32_default(&bmp, palette).ok()?;
    Some((c.width as u32, c.height as u32, c.colors))
}

impl Deep {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Deep {
        let arena2 = dfo_assets::arena2_path();
        let palette = arena2
            .as_ref()
            .and_then(|a| DfPalette::from_file(&read_arena2(a, "ART_PAL.COL").ok()?, "ART_PAL.COL").ok());
        let handles = Gpu {
            instance: gpu.instance.clone(),
            adapter: gpu.adapter.clone(),
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
        };
        Deep {
            gpu: handles,
            pass: DeepWatersPass::new(gpu, format),
            under: false,
            fog: false,
            arena2,
            palette,
            pixels: HashMap::new(),
            textures: HashMap::new(),
            surface_texture: false,
            boost: 1.0,
        }
    }

    fn texture(&mut self, key: (i32, i32)) -> Option<&DeepTexture> {
        if !self.textures.contains_key(&key) {
            let rgba = self.arena2.as_ref().zip(self.palette.as_ref()).and_then(|(a, p)| record_rgba(a, p, key));
            let t = rgba.map(|(w, h, c)| self.pass.texture(&self.gpu, w, h, &c));
            self.textures.insert(key, t);
        }
        self.textures.get(&key)?.as_ref()
    }

    /// The ground's baked pixels: a new one goes up (its floor's look by its biome), one gone is let go.
    pub fn stand(&mut self, built: &[DeepEntry]) {
        self.pixels.retain(|k, s| built.iter().any(|(b, c, _)| b == k && *c == s.corner));
        for &(key, corner, b) in built {
            if self.pixels.contains_key(&key) {
                continue;
            }
            let floor = b.floor.as_ref().map(|f| DeepMesh {
                positions: &f.positions,
                colors: Some(&f.colors),
                uvs: &f.uvs,
                indices: &f.indices,
            });
            let surface = b.surface.as_ref().map(|s| DeepMesh {
                positions: &s.positions,
                colors: None,
                uvs: &s.uvs,
                indices: &s.indices,
            });
            let gpu = self.pass.create(&self.gpu, floor.as_ref(), surface.as_ref());
            let climate = b.biome_climate_index;
            // world.js: on the snow lane (Dynamic Snow, on by default) the floor wears its summer set as the ground
            // does. shortcut: the classic lane's winter floor waits on a season for the ground (dfo-scene builds
            // every ground on Season::Summer); upgrade the two together.
            let ground = world_climate_settings(climate).ground_archive;
            let texture = seafloor_texture(climate, ground, false);
            let has = self.texture(texture).is_some();
            let [sand, mid, deep, swamp] = seafloor_palette(climate);
            let standing = Standing {
                gpu,
                corner,
                texture: has.then_some(texture),
                strength: seafloor_texture_strength(climate) as f32,
                palette: Palette { sand, mid, deep, swamp },
            };
            self.pixels.insert(key, standing);
        }
    }

    /// One frame: the eye `cam`, the frame's lighting, the sea's top `sea_y` (None: no sea here), the clock.
    pub fn step(&mut self, gpu: &Gpu, cam: &Camera, l: &Lighting, sea_y: Option<f32>, now_ms: f64) {
        let (fog_mode, fog_density, fog_range) = match l.fog {
            Fog::Off => (0, 0.0, [0.0; 2]),
            Fog::Linear { start, end } => (1, 0.0, [start, end]),
            Fog::Exp { density } => (2, density, [0.0; 2]),
            Fog::Exp2 { density } => (3, density, [0.0; 2]),
        };
        // shortcut: under the sea is the eye under its plane, not fogPresentation's column test; no floors or
        // surfaces are built yet (DeepHost's bake), so only the sky's fog and the look under the sea draw.
        let depth = sea_y.map_or(0.0, |y| (y - cam.eye[1]) as f64);
        self.under = depth > 0.0;
        self.fog = fog_mode != 0;
        let look = self.under.then(|| {
            let to_sun = l.light_dir.map(|v| v as f64);
            let sun_color = l.sun_color.map(|v| v as f64);
            let daylight = (l.sun_scale as f64).clamp(0.0, 1.0);
            let u = underwater_look_uniforms(&LookFrame {
                depth,
                daylight,
                to_sun,
                sun_color: &sun_color,
                sun_scale: l.sun_scale as f64,
            });
            let f = |v: [f64; 3]| v.map(|c| c as f32);
            UnderLook {
                keep: f(u.keep),
                body: f(u.body),
                sun_w: f(u.sun_w),
                shaft: f(u.shaft),
                sea_y: sea_y.unwrap_or(0.0),
                reach: dfo_terrain::underwater::look::SHAFT_REACH_M as f32,
                seconds: (now_ms / 1000.0) as f32,
            }
        });
        // UpdateLighting's boost by the daylight (the sun's share of the frame, as the look reads it)
        self.boost = seafloor_ambient_boost((l.sun_scale as f64).clamp(0.0, 1.0)) as f32;
        let frame = DeepFrame {
            view: cam.view(),
            proj: cam.proj(),
            cam_pos: cam.eye,
            fog_color: l.fog_color,
            fog_mode,
            fog_density,
            fog_range,
            sea_y: sea_y.unwrap_or(0.0),
            underwater: self.under,
            look,
            lift_y: dw_ocean_local_y() as f32 + dfo_terrain::deepwaters::surface::SURFACE_RENDER_Y_OFFSET as f32,
            surface_scroll: surface_scroll_at(now_ms / 1000.0),
            ..DeepFrame::default()
        };
        let surface = self.texture(SURFACE_TEXTURE).cloned();
        self.surface_texture = surface.is_some();
        self.pass.set_frame(gpu, &frame, surface.as_ref());
    }

    /// drawFloors: the seafloor, opaque, under the ground's holes.
    pub fn draw_floors(&self, pass: &mut wgpu::RenderPass<'_>) {
        let list: Vec<FloorDraw> = (self.pixels.values())
            .filter(|s| s.gpu.has_floor())
            .map(|s| {
                let origin = [s.corner[0], 0.0, s.corner[1]];
                let mut model = dfo_render::IDENTITY;
                (model[12], model[14]) = (origin[0], origin[2]);
                FloorDraw {
                    pixel: &s.gpu,
                    model,
                    origin,
                    texture: s.texture.and_then(|k| self.textures.get(&k)?.as_ref()),
                    strength: s.strength,
                    palette: s.palette,
                    ambient_boost: self.boost,
                }
            })
            .collect();
        if !list.is_empty() {
            self.pass.draw_floors(&self.gpu, pass, &list);
        }
    }

    /// drawSurfaces while the eye is under the sea: the underside. From above, the ground's own water sheets are the
    /// sea's top (src/scenes/world.js draws it with the water program over these sheets, WATER-NEXT 2).
    pub fn draw_surfaces(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.under || !self.surface_texture {
            return;
        }
        let list: Vec<(&DeepPixelGpu, dfo_render::camera::Mat4)> = (self.pixels.values())
            .filter(|s| s.gpu.has_surface())
            .map(|s| {
                let mut model = dfo_render::IDENTITY;
                (model[12], model[14]) = (s.corner[0], s.corner[1]);
                (&s.gpu, model)
            })
            .collect();
        self.pass.draw_surfaces(&self.gpu, pass, &list);
    }

    /// drawSkyFog, after the sky.
    pub fn draw_sky(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.fog {
            self.pass.draw_sky_fog(pass);
        }
    }

    /// drawUnderwaterLook, after the last world pass.
    pub fn draw_last(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.under {
            self.pass.draw_underwater_look(pass);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_terrain::continent::Continent;

    #[test]
    fn an_open_sea_pixel_bakes_its_floor_and_hides_its_ground_and_land_bakes_none() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let (Ok(woods_bytes), Ok(m), Ok(c), Ok(p)) = (
            read_arena2(&a, "WOODS.WLD"),
            read_arena2(&a, "MAPS.BSA"),
            read_arena2(&a, "CLIMATE.PAK"),
            read_arena2(&a, "POLITIC.PAK"),
        ) else {
            return;
        };
        let (woods, maps) = (WoodsFile::new(&woods_bytes).unwrap(), MapsFile::new(&m, &c, &p).unwrap());
        let Ok(continent) = Continent::load_default() else { return };
        let ground = GroundWoods { bay: &woods, continent: &continent };
        let at = |px, py| dfo_terrain::build_pixel(&ground, px, py).unwrap();
        // BAY-OWN: the Bay's open sea west of Daggerfall, and wild land inland
        let sea = bake_pixel(&ground, &woods_bytes, &maps, (360, 310), &at(360, 310), false, &|_, _| None)
            .expect("the sea bakes")
            .0;
        assert!(sea.cap_hide && sea.surface.is_some());
        let floor = sea.floor.unwrap();
        assert!(floor.positions.chunks(3).all(|v| (v[1] as f64) < dw_ocean_local_y()), "the floor lies under the sea");
        assert!(bake_pixel(&ground, &woods_bytes, &maps, (300, 150), &at(300, 150), false, &|_, _| None).is_none());
        assert!(
            bake_pixel(&ground, &woods_bytes, &maps, (-300, 250), &at(-300, 250), false, &|_, _| None).is_none(),
            "past the Bay"
        );
    }

    #[test]
    fn the_bake_reads_the_rects_of_the_bays_shore_places() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let (Ok(woods_bytes), Ok(m), Ok(c), Ok(p)) = (
            read_arena2(&a, "WOODS.WLD"),
            read_arena2(&a, "MAPS.BSA"),
            read_arena2(&a, "CLIMATE.PAK"),
            read_arena2(&a, "POLITIC.PAK"),
        ) else {
            return;
        };
        let (woods, maps) = (WoodsFile::new(&woods_bytes).unwrap(), MapsFile::new(&m, &c, &p).unwrap());
        let rows = location_rects(&woods, &maps);
        assert!(!rows.is_empty(), "a shore place the bound cannot settle");
        for r in &rows {
            // BAY-OWN: the rows are keyed by the Bay's own pixel id
            let (px, py) = (r.id % 1000, r.id / 1000);
            assert!(in_bay(px, py) && classify_pixel(&woods, px, py) == PIXEL_MIXED, "{px},{py}");
            assert!(r.rect.x_min <= r.rect.x_max && r.rect.y_min <= r.rect.y_max, "{px},{py}: {:?}", r.rect);
        }
    }
}
