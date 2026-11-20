//! Offline sample state for the DFO windows, from the crate's own example (examples/held.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_ui::image::UiImage;
use dfo_ui::travelmap::{pixel_color_index, Filters};
use dfo_ui::Quads;
use dfo_ui_world::canvas::{Canvas, Pt};
use dfo_ui_world::heldmap::{
    extend_cuffs, key_thumb_pixels, FindEntry, HeldMap, HeldMapState, HeldPick, TravelOpts, CUFF_BAND, HAND_CHROMA,
    PAPER, THUMB_GROW, THUMB_ZONES,
};
use dfo_ui_world::ink::{
    build_ink_model, ink_names, mark_kind, paint_caret, paint_ink_static, pen, to_paper, InkMark, InkModel, InkOpts,
    InkSource,
};
use dfo_ui_world::inkplan::{
    draw_floor_strip, floor_strip_layout, orbit_buttons_layout, paint_orbit_buttons, paint_orbit_glyphs, paint_plan,
    Floor, FloorMarks, Plan,
};
use dfo_ui_world::kit::upload_image;
use dfo_ui_world::mapui::{draw_strip, font_measure, strip_layout, MapContext, MapScale, SheetSlot};

pub struct Bay {
    pub model: InkModel,
    pub player: (f64, f64, f64),
    pub rows: Vec<FindEntry>,
}

impl HeldMapState for Bay {
    fn frame(&self) -> [f64; 4] {
        [0.0, 0.0, 1000.0, 500.0]
    }
    fn player(&self) -> Option<(f64, f64, f64)> {
        Some(self.player)
    }
    fn pick_at(&self, x: f64, y: f64, reach: f64) -> Option<HeldPick> {
        let d = |m: &&InkMark| (m.x - x).hypot(m.y - y);
        let m = self.model.marks.iter().filter(|m| d(m) < reach).min_by(|a, b| d(a).total_cmp(&d(b)))?;
        Some(HeldPick {
            name: m.name.clone(),
            region_name: "Daggerfall".into(),
            pixel: (m.x as i32, m.y as i32),
            coords: false,
            past_bay: false,
        })
    }
    fn hover_at(&self, x: f64, y: f64, reach: f64) -> Option<String> {
        self.pick_at(x, y, reach).map(|p| p.name)
    }
    fn find_rows(&self) -> Vec<FindEntry> {
        self.rows.clone()
    }
    fn trip_words(&self, _: &HeldPick, _: TravelOpts) -> Vec<String> {
        vec!["Trip time: 3 days".into(), "Cost: 120 gold".into()]
    }
    fn teleporting(&self) -> bool {
        false
    }
}

pub fn decode_png(path: &std::path::Path) -> Result<UiImage, Box<dyn std::error::Error>> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info()?;
    let mut buf = vec![0; r.output_buffer_size().ok_or("png size")?];
    let info = r.next_frame(&mut buf)?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => {
            buf[..info.buffer_size()].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        }
        _ => return Err("unexpected png colour type".into()),
    };
    Ok(UiImage { width: info.width, height: info.height, rgba })
}

/// A sub-rect of a picture scaled to `w x h` (nearest).
pub fn crop_scaled(img: &UiImage, r: [f64; 4], w: u32, h: u32) -> UiImage {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let sx = ((r[0] + (x as f64 + 0.5) / w as f64 * r[2]) as u32).min(img.width - 1);
            let sy = ((r[1] + (y as f64 + 0.5) / h as f64 * r[3]) as u32).min(img.height - 1);
            let i = ((sy * img.width + sx) * 4) as usize;
            rgba.extend_from_slice(&img.rgba[i..i + 4]);
        }
    }
    UiImage { width: w, height: h, rgba }
}
