//! Shared by the examples: ARENA2 files by name, the headless GPU, the classic fonts and the PNG writer.
#![allow(dead_code)]

use dfo_assets::fnt::FntFile;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::image::UiImage;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};

pub const W: u32 = 960;
pub const H: u32 = 600;

pub struct Shots {
    pub gpu: Gpu,
    pub ui: UiRenderer,
    pub arena2: std::path::PathBuf,
}

impl Shots {
    pub fn new() -> Result<Shots, Box<dyn std::error::Error>> {
        let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
        let gpu = Gpu::headless()?;
        let ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
        Ok(Shots { gpu, ui, arena2 })
    }

    /// An ARENA2 file by name, any case.
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let hit = std::fs::read_dir(&self.arena2)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
        std::fs::read(hit.path()).ok()
    }

    pub fn upload(&mut self, img: &UiImage) -> TexId {
        self.ui.upload(&self.gpu, img.width, img.height, &img.rgba)
    }

    /// FONT0000.FNT .. FONT0004.FNT as a [`Font`].
    pub fn font(&mut self, name: &str) -> Result<Font, Box<dyn std::error::Error>> {
        let fnt = FntFile::load(&self.read(name).ok_or(name.to_string())?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        let tex = self.upload(&UiImage { width: w, height: h, rgba });
        Ok(Font { fnt, tex })
    }

    /// Draws `quads` over black and writes `<path>`.
    pub fn save(&self, path: &str, quads: &Quads) -> Result<(), Box<dyn std::error::Error>> {
        let target = offscreen_target(&self.gpu, W, H);
        let view = target.create_view(&Default::default());
        self.ui.draw(&self.gpu, &view, W, H, quads, Some(dfo_render::wgpu::Color::BLACK));
        let rgba = read_rgba(&self.gpu, &target);
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), W, H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path} ({} quads)", quads.len());
        Ok(())
    }
}
