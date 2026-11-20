//! `cargo run -p dfo-terrain --example snapshot -- <px,py> <out.png>`: one map pixel's ground and its eight
//! neighbours, textured with their climates' ground records, drawn offscreen with dfo-render. Needs ARENA2.
//! Past the Bay the climate is temperate woodland: the continent's climates (tamrielGround.js) are not ported yet.

use dfo_assets::baseimage::get_color32_default;
use dfo_assets::maps::{world_climate_settings, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_assets::woods::WoodsFile;
use dfo_render::{Camera, Fog, Gpu, Lighting, Renderer, SceneData};
use dfo_terrain::{build_grid, build_pixel, in_bay, pixel_mesh, TERRAIN_SIZE};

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
        return Err("usage: snapshot <px,py> <out.png>".into());
    };
    let (px, py) = pixel.split_once(',').ok_or("pixel is px,py")?;
    let (px, py): (i32, i32) = (px.trim().parse()?, py.trim().parse()?);
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (set ARENA2_PATH)")?;
    let woods_bytes = read(&arena2, "WOODS.WLD")?;
    let woods = WoodsFile::new(&woods_bytes)?;
    let maps_bytes = read(&arena2, "MAPS.BSA")?;
    let maps = MapsFile::new(
        &maps_bytes,
        &read(&arena2, "CLIMATE.PAK")?,
        &read(&arena2, "POLITIC.PAK")?,
    )?;
    let palette = DfPalette::from_file(&read(&arena2, "ART_PAL.COL")?, "ART_PAL.COL")?;

    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let mut scene = SceneData::default();
    let mut archives = Vec::new();
    let mut centre_top = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (px + dx, py + dy);
            // BAY-OWN: CLIMATE.PAK is the Bay's own 1000 x 500
            let archive = if in_bay(x, y) {
                world_climate_settings(maps.climate_index(x, y)).ground_archive
            } else {
                302
            } as u16;
            let t = build_pixel(&woods, x, y)?;
            let grid = build_grid(&woods, x, y, &t.samples, 1);
            if (dx, dy) == (0, 0) {
                centre_top = grid.positions.chunks(3).map(|p| p[1]).fold(0.0, f32::max);
            }
            let mut mesh = pixel_mesh(&grid, &t.tilemap_bytes, archive);
            // map Y runs south: the pixel north of this one (dy = -1) is at +z
            mesh.model[12] = dx as f32 * TERRAIN_SIZE as f32;
            mesh.model[14] = -dy as f32 * TERRAIN_SIZE as f32;
            scene.meshes.push(mesh);
            if !archives.contains(&archive) {
                archives.push(archive);
            }
        }
    }
    for &archive in &archives {
        let name = tex_name(archive as u32);
        let bytes = read(&arena2, &name)?;
        let tex = TextureFile::load(&bytes, &name, Some(palette.clone()))?;
        for r in 0..tex.record_count() {
            if let Some(bmp) = tex.bitmap(r, 0)? {
                let rgba = get_color32_default(&bmp, &palette)?;
                let key = dfo_render::TexKey::new(archive, r as u16, 0);
                renderer.add_texture(
                    &gpu,
                    key,
                    rgba.width as u32,
                    rgba.height as u32,
                    &rgba.colors,
                    None,
                );
            }
        }
    }
    renderer.load_scene(&gpu, &scene)?;

    let (w, h) = (1280u32, 720u32);
    let mut cam = Camera::new(w as f32 / h as f32);
    let half = TERRAIN_SIZE as f32 / 2.0;
    // over the pixel's south edge, looking north (+z) across it and down a little
    cam.eye = [half, centre_top + 120.0, -40.0];
    cam.yaw = 0.0;
    cam.pitch = -0.32;
    cam.far = 4000.0;
    let d = [0.35f32, 0.8, 0.5];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let light = Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.75,
        ambient: [0.4; 3],
        fog: Fog::Exp2 { density: 0.0006 },
        fog_color: [0.72, 0.78, 0.86],
        ..Lighting::default()
    };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &light);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!(
        "wrote {out}: pixel ({px}, {py}), ground archives {archives:?}, on {}",
        gpu.adapter.get_info().name
    );
    Ok(())
}
