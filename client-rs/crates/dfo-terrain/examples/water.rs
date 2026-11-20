//! `cargo run -p dfo-terrain --example water -- <px,py> <out.png> [yaw] [height] [seconds] [pitch]`: a pixel's coast and the 8
//! about it at stride 1, drawn offscreen with dfo-render: each pixel's ground carved into its water bed (bed.rs) and
//! textured with its climate's records, and over it the water sheet (the sheet's quads, the corner table, the bed's
//! depths, the climate's puddle masks and water colour) in the water pass. Needs ARENA2 and the continent's bake
//! (`node conformance/run-all.mjs` writes it).

use dfo_assets::baseimage::get_color32_default;
use dfo_assets::maps::{world_climate_settings, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_render::{Camera, Fog, Gpu, Lighting, Renderer, SceneData, ScenePasses, TexKey};
use dfo_terrain::bay::dilate_coastal_climate;
use dfo_terrain::bed::{body_color, pixel_bed, water_frame, water_sheet};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::ether::{ether_climate, EtherWoods};
use dfo_terrain::water::puddle_masks;
use dfo_terrain::{build_grid, build_pixel, pixel_mesh, TERRAIN_SIZE};

fn read(arena2: &std::path::Path, name: &str) -> Result<Vec<u8>, String> {
    let hit = std::fs::read_dir(arena2)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .ok_or(format!("ARENA2 has no {name}"))?;
    std::fs::read(hit.path()).map_err(|e| e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let (Some(pixel), Some(out)) = (args.get(1), args.get(2)) else {
        return Err("usage: water <px,py> <out.png> [yaw] [height] [seconds] [pitch]".into());
    };
    let arg = |i: usize, d: f32| -> Result<f32, Box<dyn std::error::Error>> {
        Ok(args.get(i).map(|s| s.parse()).transpose()?.unwrap_or(d))
    };
    let (yaw, lift, seconds, pitch) = (arg(3, 0.0)?, arg(4, 60.0)?, arg(5, 10.0)?, arg(6, -0.28)?);
    let (px, py) = pixel.split_once(',').ok_or("pixel is px,py")?;
    let (px, py): (i32, i32) = (px.trim().parse()?, py.trim().parse()?);
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (set ARENA2_PATH)")?;
    let woods_bytes = read(&arena2, "WOODS.WLD")?;
    let woods = WoodsFile::new(&woods_bytes)?;
    let continent = Continent::load_default()?;
    let maps_bytes = read(&arena2, "MAPS.BSA")?;
    let mut maps = MapsFile::new(&maps_bytes, &read(&arena2, "CLIMATE.PAK")?, &read(&arena2, "POLITIC.PAK")?)?;
    dilate_coastal_climate(&mut maps.climate_pak.buffer, 2);
    let land = GroundWoods { bay: &woods, continent: &continent };
    let ground = EtherWoods { under: &land };
    let palette = DfPalette::from_file(&read(&arena2, "ART_PAL.COL")?, "ART_PAL.COL")?;

    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let (mut scene, mut passes) = (SceneData::default(), ScenePasses::default());
    let mut loaded: Vec<(u16, [f32; 3], Vec<dfo_render::PuddleMask>)> = Vec::new();
    let (mut sea_level, mut beds) = (f32::MAX, 0);
    let mut centre_grid = None;
    for dy in -1..=1i32 {
        for dx in -1..=1i32 {
            let (x, y) = (px + dx, py + dy);
            let archive =
                world_climate_settings(ether_climate(x, y, || land.climate(&maps, x, y))).ground_archive as u16;
            if !loaded.iter().any(|l| l.0 == archive) {
                let name = tex_name(archive as u32);
                let bytes = read(&arena2, &name)?;
                let tex = TextureFile::load(&bytes, &name, Some(palette.clone()))?;
                let mut layers = Vec::new();
                for r in 0..tex.record_count() {
                    let Some(bmp) = tex.bitmap(r, 0)? else { continue };
                    let rgba = get_color32_default(&bmp, &palette)?;
                    let key = TexKey::new(archive, r as u16, 0);
                    renderer.add_texture(&gpu, key, rgba.width as u32, rgba.height as u32, &rgba.colors, None);
                    layers.push(rgba);
                }
                let body = body_color(layers.first().ok_or("a ground set with no record 0")?);
                loaded.push((archive, body, puddle_masks(&layers).unwrap_or_default()));
            }
            let (_, body, puddles) = loaded.iter().find(|l| l.0 == archive).unwrap();
            let t = build_pixel(&ground, x, y)?;
            let grid = build_grid(&ground, x, y, &t.samples, 1);
            if (dx, dy) == (0, 0) {
                centre_grid = Some(grid.positions.clone());
            }
            let bed = pixel_bed(&ground, x, y, &grid, &t.tilemap_bytes, 1);
            beds += bed.is_some() as usize;
            let mut mesh = pixel_mesh(bed.as_ref().map_or(&grid, |b| &b.ground), &t.tilemap_bytes, archive);
            // map Y runs south: the pixel north of this one (dy = -1) is at +z
            let (ox, oz) = (dx as f32 * TERRAIN_SIZE as f32, -dy as f32 * TERRAIN_SIZE as f32);
            mesh.model[12] = ox;
            mesh.model[14] = oz;
            let model = mesh.model;
            scene.meshes.push(mesh);
            if let Some(sheet) = water_sheet(&grid, bed.as_ref(), &t.tilemap_bytes, 1, model, *body, puddles.clone()) {
                sea_level = sea_level.min(sheet.positions.chunks(3).map(|p| p[1]).fold(f32::MAX, f32::min));
                passes.water.push(sheet);
            }
        }
    }
    renderer.load_scene(&gpu, &scene)?;
    renderer.load_passes(&gpu, &passes)?;
    renderer.set_water_frame(&gpu, &water_frame(seconds as f64, Some([0.012, 0.018]), 0.0, None, false));

    let (w, h) = (1280u32, 720u32);
    let mut cam = Camera::new(w as f32 / h as f32);
    let half = TERRAIN_SIZE as f32 / 2.0;
    let (s, c) = yaw.sin_cos();
    let base = if sea_level < f32::MAX { sea_level } else { 0.0 };
    let (ex, ez) = (half - 300.0 * s, half - 300.0 * c);
    // the ground under the eye (the centre pixel's nearest vertex): never below it
    let cell = TERRAIN_SIZE as f32 / 128.0;
    let (gx, gz) = ((ex / cell).round().clamp(0.0, 128.0) as usize, (ez / cell).round().clamp(0.0, 128.0) as usize);
    let under = centre_grid.map_or(base, |p| p[(gz * 129 + gx) * 3 + 1]);
    cam.eye = [ex, (base + lift).max(under + 20.0), ez];
    cam.yaw = yaw;
    cam.pitch = pitch;
    cam.far = 6000.0;
    let d = [0.35f32, 0.8, 0.5];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let light = Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.75,
        ambient: [0.4; 3],
        fog: Fog::Exp2 { density: 0.0003 },
        fog_color: [0.72, 0.78, 0.86],
        ..Lighting::default()
    };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &light);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!(
        "wrote {out}: pixel ({px}, {py}), {} water sheets, {beds} beds, sea at {base:.1}, sets {:?}, on {}",
        passes.water.len(),
        loaded.iter().map(|l| l.0).collect::<Vec<_>>(),
        gpu.adapter.get_info().name
    );
    Ok(())
}
