//! `cargo run -p dfo-terrain --example snapshot -- <px,py> <out.png> [yaw] [height]`: one map pixel's ground and its
//! neighbours three pixels out, drawn offscreen with dfo-render: each pixel's climate's ground records, Basic Roads'
//! roads, the near ring's nature flats as billboards and, on the Bay, a location flattened to its own outline with its
//! stamped tiles; past the near ring the far ring's stride-4 grid, textured. The Bay's data is repaired first as the
//! world host does (coastal climates, steep locations); the Eltheric Ocean's ground stands in its own box. `height` lifts the camera (metres over the centre's top).
//! Needs ARENA2 and the continent's bake (`node conformance/run-all.mjs` writes it).

use dfo_assets::baseimage::{get_color32, get_color32_default};
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_render::{BillboardBatch, Camera, Fog, Gpu, Lighting, Renderer, SceneData, TexKey};
use dfo_terrain::bay::{dilate_coastal_climate, location_pixels, smooth_location_neighbourhood};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::ether::{ether_climate, EtherWoods};
use dfo_terrain::nature::layout_nature_in;
use dfo_terrain::roads::{default_dir, RoadNet};
use dfo_terrain::town::set_town_tiles;
use dfo_terrain::{
    build_grid, build_pixel_with, in_bay, pixel_mesh, HeightSource, PixelLocation, RoadJob, TERRAIN_SIZE,
};

fn read(arena2: &std::path::Path, name: &str) -> Result<Vec<u8>, String> {
    let hit = std::fs::read_dir(arena2)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .ok_or(format!("ARENA2 has no {name}"))?;
    std::fs::read(hit.path()).map_err(|e| e.to_string())
}

/// The first location whose map pixel is (x, y): (region, location).
fn location_at(maps: &MapsFile, x: i32, y: i32) -> Option<(usize, usize)> {
    (0..maps.region_count()).find_map(|r| {
        let reg = maps.region(r).ok()?;
        reg.map_table
            .iter()
            .position(|e| longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32) == (x, y))
            .map(|l| (r, l))
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let (Some(pixel), Some(out)) = (args.get(1), args.get(2)) else {
        return Err("usage: snapshot <px,py> <out.png> [yaw]".into());
    };
    let yaw: f32 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(0.0);
    let lift: f32 = args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(120.0);
    let (px, py) = pixel.split_once(',').ok_or("pixel is px,py")?;
    let (px, py): (i32, i32) = (px.trim().parse()?, py.trim().parse()?);
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (set ARENA2_PATH)")?;
    let woods_bytes = read(&arena2, "WOODS.WLD")?;
    let mut woods = WoodsFile::new(&woods_bytes)?;
    let continent = Continent::load_default()?;
    let maps_bytes = read(&arena2, "MAPS.BSA")?;
    let mut maps = MapsFile::new(&maps_bytes, &read(&arena2, "CLIMATE.PAK")?, &read(&arena2, "POLITIC.PAK")?)?;
    dilate_coastal_climate(&mut maps.climate_pak.buffer, 2);
    smooth_location_neighbourhood(&location_pixels(&maps), &mut woods.height_map, 20);
    let land = GroundWoods { bay: &woods, continent: &continent };
    let ground = EtherWoods { under: &land };
    let net = RoadNet::load(&default_dir())?;
    let roads = Some(RoadJob { net: &net, water: true, smooth: true, past: None });
    let blocks_bytes = read(&arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes)?;
    let palette = DfPalette::from_file(&read(&arena2, "ART_PAL.COL")?, "ART_PAL.COL")?;

    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let mut scene = SceneData::default();
    let (mut grounds, mut natures) = (Vec::new(), Vec::new());
    let mut flats_at: Vec<(u16, u32, [f32; 3])> = Vec::new();
    let mut centre_top = 0.0f32;
    let mut towns = Vec::new();
    for dy in -3..=3i32 {
        for dx in -3..=3i32 {
            let near = dx.abs() <= 1 && dy.abs() <= 1;
            let (x, y) = (px + dx, py + dy);
            let climate = world_climate_settings(ether_climate(x, y, || land.climate(&maps, x, y)));
            let (archive, nature) = (climate.ground_archive as u16, climate.nature_archive as u16);
            let town = if in_bay(x, y) { location_at(&maps, x, y) } else { None };
            let mut rect = None;
            let t = match town.and_then(|(r, l)| maps.location(r, l).ok()) {
                Some(loc) => {
                    let mut stamp = vec![0u8; 128 * 128];
                    match set_town_tiles(&loc, &blocks, &mut stamp) {
                        Some((r, shape)) => {
                            towns.push(loc.name.clone());
                            rect = Some(r);
                            build_pixel_with(
                                &ground,
                                x,
                                y,
                                Some(PixelLocation { stamp, rect: &r, shape, level: None }),
                                roads,
                            )?
                        }
                        None => build_pixel_with(&ground, x, y, None, roads)?,
                    }
                }
                None => build_pixel_with(&ground, x, y, None, roads)?,
            };
            let grid = build_grid(&ground, x, y, &t.samples, if near { 1 } else { 4 });
            if (dx, dy) == (0, 0) {
                centre_top = grid.positions.chunks(3).map(|p| p[1]).fold(0.0, f32::max);
            }
            let mut mesh = pixel_mesh(&grid, &t.tilemap_bytes, archive);
            // map Y runs south: the pixel north of this one (dy = -1) is at +z
            let (ox, oz) = (dx as f32 * TERRAIN_SIZE as f32, -dy as f32 * TERRAIN_SIZE as f32);
            mesh.model[12] = ox;
            mesh.model[14] = oz;
            scene.meshes.push(mesh);
            let flats = if near {
                let shape = t.town.as_ref().map(|s| s.shape.as_slice());
                let ct = climate.climate_type;
                layout_nature_in(&t.samples, &t.tilemap, x, y, ground.height(x, y), ct, rect.as_ref(), shape)
            } else {
                Vec::new()
            };
            for f in flats {
                flats_at.push((nature, f.record, [f.x as f32 + ox, f.y as f32, f.z as f32 + oz]));
            }
            if !grounds.contains(&archive) {
                grounds.push(archive);
            }
            if !natures.contains(&nature) {
                natures.push(nature);
            }
        }
    }
    for &archive in &grounds {
        let name = tex_name(archive as u32);
        let bytes = read(&arena2, &name)?;
        let tex = TextureFile::load(&bytes, &name, Some(palette.clone()))?;
        for r in 0..tex.record_count() {
            if let Some(bmp) = tex.bitmap(r, 0)? {
                let rgba = get_color32_default(&bmp, &palette)?;
                let key = TexKey::new(archive, r as u16, 0);
                renderer.add_texture(&gpu, key, rgba.width as u32, rgba.height as u32, &rgba.colors, None);
            }
        }
    }
    for &archive in &natures {
        let name = tex_name(archive as u32);
        let bytes = read(&arena2, &name)?;
        let tex = TextureFile::load(&bytes, &name, Some(palette.clone()))?;
        for (r, rec) in tex.records().iter().enumerate() {
            let Some(bmp) = tex.bitmap(r as i32, 0)? else { continue };
            // a flat's index 0 is its cut-out
            let rgba = get_color32(&bmp, &palette, Some(0), 0, None, 255)?;
            let key = TexKey::new(archive, r as u16, 0);
            renderer.add_texture(&gpu, key, rgba.width as u32, rgba.height as u32, &rgba.colors, None);
            let bases: Vec<[f32; 3]> =
                flats_at.iter().filter(|f| f.0 == archive && f.1 as usize == r).map(|f| f.2).collect();
            if bases.is_empty() {
                continue;
            }
            // scaledBillboardSize: the scale adds trunc(size * scale / 256) texels, at 0.025 m a texel
            let size = |n: i32, sc: i16| (n as f64 + (n as f64 * (sc as f64 / 256.0)).trunc()) * 0.025;
            let (w, h) = (size(rec.width, rec.scale_x), size(rec.height, rec.scale_y));
            scene.billboards.push(BillboardBatch { crack: None, texture: key, size: [w as f32, h as f32], bases });
        }
    }
    renderer.load_scene(&gpu, &scene)?;

    let (w, h) = (1280u32, 720u32);
    let mut cam = Camera::new(w as f32 / h as f32);
    let half = TERRAIN_SIZE as f32 / 2.0;
    // over the pixel's south edge, looking north (+z) across it and down a little; `yaw` turns about the centre
    let (s, c) = yaw.sin_cos();
    cam.eye = [half - 460.0 * s, centre_top + lift, half - 460.0 * c];
    cam.yaw = yaw;
    cam.pitch = -0.32;
    cam.far = 9000.0;
    let d = [0.35f32, 0.8, 0.5];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let light = Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.75,
        ambient: [0.4; 3],
        fog: Fog::Exp2 { density: 0.00025 },
        fog_color: [0.72, 0.78, 0.86],
        ..Lighting::default()
    };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &light);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!(
        "wrote {out}: pixel ({px}, {py}), ground {grounds:?}, nature {natures:?}, {} flats, towns {towns:?}, on {}",
        flats_at.len(),
        gpu.adapter.get_info().name
    );
    Ok(())
}
