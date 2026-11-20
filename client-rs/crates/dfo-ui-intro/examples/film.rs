//! `cargo run -p dfo-ui-intro --example film -- <out-dir> <version>`: the intro film's landscape alone at score times 6
//! and 44 (client-rs/conformance/shots/uia/intro-film.js), written as `<out-dir>/uia-rs-intro-film-t<t>-<version>.png`.
//! Needs the dump `node client-rs/conformance/intro-film.dump.mjs` writes to conformance/fixtures/assets/intro-film/.
use dfo_render::{wgpu, Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba};
use dfo_ui_intro::intro_cue::Land;
use dfo_ui_intro::intro_film::{FilmData, IntroFilm};
use serde_json::Value;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/intro-film");

fn f32s(b: Vec<u8>) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
fn u32s(b: Vec<u8>) -> Vec<u32> {
    b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
fn nums<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0))
}

fn load() -> Result<FilmData, Box<dyn std::error::Error>> {
    let read = |n: &str| std::fs::read(format!("{DATA}/{n}"));
    let m: Value = serde_json::from_slice(&read("meta.json")?)?;
    let lay = &m["layout"];
    Ok(FilmData {
        landmark_positions: f32s(read("landmark-positions.f32")?),
        landmark_normals: f32s(read("landmark-normals.f32")?),
        landmark_uvs: f32s(read("landmark-uvs.f32")?),
        landmark_material: read("landmark-material.u8")?,
        landmark_indices: u32s(read("landmark-indices.u32")?),
        buildings: f32s(read("buildings.f32")?),
        building_count: m["buildingCount"].as_u64().unwrap_or(0) as u32,
        trees: f32s(read("trees.f32")?),
        ground: read("ground.u8")?,
        plan: read("plan.u8")?,
        cells: lay["cells"].as_u64().unwrap_or(0) as u32,
        cell_m: lay["cellM"].as_f64().unwrap_or(0.0),
        ground_span: lay["groundSpan"].as_f64().unwrap_or(0.0),
        roofs: std::array::from_fn(|i| nums(&lay["roofs"][i])),
        field_w: m["field"]["w"].as_u64().unwrap_or(0) as u32,
        field_h: m["field"]["h"].as_u64().unwrap_or(0) as u32,
        field_rgba: read("field-rgba.u8")?,
        field_border: read("field-border.u8")?,
        far_ground: nums(&m["farGround"]),
        picture: nums(&m["picture"]),
        unit_m: m["unitM"].as_f64().unwrap_or(0.0),
        byte_m: m["byteM"].as_f64().unwrap_or(0.0),
        shore: m["shore"].as_f64().unwrap_or(0.0),
        ic: nums(&m["ic"]),
        rivers: m["rivers"].as_array().map(|a| a.iter().map(nums).collect()).unwrap_or_default(),
        cities: m["cities"].as_array().map(|a| a.iter().map(nums).collect()).unwrap_or_default(),
        land: Land { centre: nums(&m["centre"]), span: nums(&m["span"]) },
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: film <out-dir> <version>")?;
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let data = load().map_err(|e| format!("{DATA}: {e} (run conformance/intro-film.dump.mjs)"))?;
    let gpu = Gpu::headless()?;
    let film = IntroFilm::new(&gpu, &data, OFFSCREEN_FORMAT);
    let (w, h) = (960u32, 600u32);
    for t in [6.0, 44.0] {
        let path = format!("{dir}/uia-rs-intro-film-t{t}-{v}.png");
        if std::path::Path::new(&path).exists() {
            return Err(format!("{path} exists: pick a new name").into());
        }
        let target = offscreen_target(&gpu, w, h);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        film.draw(&gpu, &view, t, w as f64, h as f64, false);
        let mut rgba = read_rgba(&gpu, &target);
        rgba.chunks_mut(4).for_each(|p| p[3] = 255);
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path}");
    }
    Ok(())
}
