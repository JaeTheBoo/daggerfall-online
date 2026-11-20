//! The film's gate as `conformance/shots/uia/intro-gate.js` shoots it (Begin disabled, Skip intro), and the film's sky
//! pass at three times of the score: `<dir>/uia-rs-intro-gate-<v>.png` and `<dir>/uia-rs-intro-sky<t>-<v>.png`.
mod common;

use common::Shots;
use dfo_ui::gpu::{offscreen_target, read_rgba};
use dfo_ui::Quads;
use dfo_ui_intro::intro_cue::{intro_camera_at, Land};
use dfo_ui_intro::intro_screen::{IntroArt, IntroScreen};
use dfo_ui_intro::intro_sky::{sky_uniforms, IntroSky};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let (w, h) = (common::W as f64, common::H as f64);
    let (gate, _) = IntroScreen::new(false, false, None);
    let mut q = Quads::new();
    gate.draw(&mut q, &shots.f3, &IntroArt::default(), w, h);
    shots.save(&format!("uia-rs-intro-gate-{v}"), &q)?;

    // the sky alone, at dawn over the city, in the ascent and over the map
    let sky = IntroSky::new(&shots.gpu, dfo_render::OFFSCREEN_FORMAT);
    // the continent the JS build hands the film (`tamrielCentre()`, `tamrielSpan()`)
    let land = Land { centre: [-76800.0, 0.0], span: [4177920.0, 2488320.0] };
    for t in [4.0, 6.0, 30.0, 44.0, 47.0] {
        let cam = intro_camera_at(land, t, w / h, false);
        let target = offscreen_target(&shots.gpu, common::W, common::H);
        sky.draw(&shots.gpu, &target.create_view(&Default::default()), &sky_uniforms(&cam, t, w, h, false));
        let rgba = read_rgba(&shots.gpu, &target);
        let path = format!("{}/uia-rs-intro-sky{t}-{v}.png", shots.dir);
        if std::path::Path::new(&path).exists() {
            return Err(format!("{path} exists: pick a new name").into());
        }
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), common::W, common::H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path}");
    }
    Ok(())
}
