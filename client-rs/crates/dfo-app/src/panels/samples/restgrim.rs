//! Offline sample state for the DFO windows, from the crate's own example (examples/restgrim.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use std::collections::BTreeMap;

use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, native_metrics};
use dfo_ui::text::{shadow_text, Label};
use dfo_ui::{Quad, Quads, FULL_UV, WHITE};
use dfo_ui_systems::grimoire::art::build_grimoire_art;
use dfo_ui_systems::icons;
use dfo_ui_systems::rest::{RestArt, RestMode, RestState, RestVitals, RestWindow};

pub struct Sample;
impl RestState for Sample {
    fn hours(&self) -> i64 {
        6
    }
    fn vitals(&self) -> Option<RestVitals> {
        Some(RestVitals { health: 54.0, max_health: 80.0, fatigue: 61.0, magicka: 33.0 })
    }
    fn world_clock(&self) -> Option<(u32, u32)> {
        Some((22, 40))
    }
    fn channel_fraction(&self) -> f64 {
        0.35
    }
}

pub fn decode_png(path: &std::path::Path) -> Option<UiImage> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(UiImage { width: info.width, height: info.height, rgba })
}

pub fn quad(t: dfo_ui::TexId, x: f64, y: f64, w: f64, h: f64) -> Quad {
    Quad { tex: Some(t), x, y, w, h, uv: FULL_UV, color: WHITE }
}
