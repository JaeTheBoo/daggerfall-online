//! Shared by the sysui examples: ARENA2's FONT0003/FONT0004 on a headless GPU, and a writer that draws a list of
//! quads offscreen to `<dir>/<name>.png`. Needs ARENA2 (`sh tools/fetch-data.sh`).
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
    pub f3: Font,
    pub f4: Font,
    pub dir: String,
}

pub fn read_arena2(name: &str) -> Option<Vec<u8>> {
    let arena2 = dfo_assets::arena2_path()?;
    let hit = std::fs::read_dir(&arena2)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

impl Shots {
    /// `<example> <out-dir>`.
    pub fn new() -> Result<Shots, Box<dyn std::error::Error>> {
        let dir = std::env::args().nth(1).ok_or("usage: <example> <out-dir>")?;
        let gpu = Gpu::headless()?;
        let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
        let mut font = |name: &str| -> Result<Font, String> {
            let fnt =
                FntFile::load(&read_arena2(name).ok_or(format!("{name}: no ARENA2"))?).map_err(|e| e.to_string())?;
            let (w, h, rgba) = build_font_atlas(&fnt);
            Ok(Font { tex: ui.upload(&gpu, w, h, &rgba), fnt })
        };
        let f3 = font("FONT0003.FNT")?;
        let f4 = font("FONT0004.FNT")?;
        Ok(Shots { gpu, ui, f3, f4, dir })
    }

    pub fn upload(&mut self, p: &UiImage) -> TexId {
        self.ui.upload(&self.gpu, p.width, p.height, &p.rgba)
    }

    /// Draws `quads` and writes `<dir>/<name>.png`; refuses to overwrite (every try takes a new name).
    pub fn save(&mut self, name: &str, quads: &Quads) -> Result<(), Box<dyn std::error::Error>> {
        let path = format!("{}/{name}.png", self.dir);
        if std::path::Path::new(&path).exists() {
            return Err(format!("{path} exists: pick a new name").into());
        }
        let target = offscreen_target(&self.gpu, W, H);
        let view = target.create_view(&Default::default());
        self.ui.draw(&self.gpu, &view, W, H, quads, Some(dfo_render::wgpu::Color::BLACK));
        // an opaque window, as the swapchain shows it
        let mut rgba = read_rgba(&self.gpu, &target);
        rgba.chunks_mut(4).for_each(|p| p[3] = 255);
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), W, H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path} ({} quads)", quads.len());
        Ok(())
    }
}
