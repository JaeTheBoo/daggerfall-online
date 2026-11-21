//! `cargo run -p dfo-ui-intro --example film -- <out-dir> <version>`: the intro film's landscape alone at score times 6
//! and 44 (client-rs/conformance/shots/uia/intro-film.js), written as `<out-dir>/uia-rs-intro-film-t<t>-<version>.png`.
//! The film's data is built natively (dfo_ui_intro::film_build), so no dump is needed.
use dfo_render::{wgpu, Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba};
use dfo_ui_intro::film_build::build_film_data;
use dfo_ui_intro::intro_film::IntroFilm;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: film <out-dir> <version>")?;
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let data = build_film_data();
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
