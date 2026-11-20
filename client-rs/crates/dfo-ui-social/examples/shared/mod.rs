//! What every social example needs: ARENA2 files, a headless GPU, the UI renderer, the classic fonts and a PNG writer.
#![allow(dead_code)]
use dfo_assets::fnt::FntFile;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::image::UiImage;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};

pub const W: u32 = 960;
pub const H: u32 = 600;

pub struct Kit {
    pub gpu: Gpu,
    pub ui: UiRenderer,
    pub arena2: std::path::PathBuf,
    /// FONT0003 (the small classic font) and FONT0004 (the larger one).
    pub f3: Font,
    pub f4: Font,
}

impl Kit {
    pub fn new() -> Result<Kit, Box<dyn std::error::Error>> {
        let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
        let gpu = Gpu::headless()?;
        let ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
        let mut ui = ui;
        let f3 = load_font(&gpu, &mut ui, &arena2, "FONT0003.FNT")?;
        let f4 = load_font(&gpu, &mut ui, &arena2, "FONT0004.FNT")?;
        Ok(Kit { gpu, ui, arena2, f3, f4 })
    }

    /// An ARENA2 file by name, any case.
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        read_arena2(&self.arena2, name)
    }

    pub fn upload(&mut self, p: &UiImage) -> TexId {
        self.ui.upload(&self.gpu, p.width, p.height, &p.rgba)
    }

    pub fn font(&mut self, name: &str) -> Result<Font, Box<dyn std::error::Error>> {
        load_font(&self.gpu, &mut self.ui, &self.arena2, name)
    }

    /// Draws `quads` over black and writes `<path>`.
    pub fn shoot(&mut self, path: &str, quads: &Quads) -> Result<(), Box<dyn std::error::Error>> {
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

pub fn read_arena2(dir: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    let hit =
        std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

fn load_font(
    gpu: &Gpu,
    ui: &mut UiRenderer,
    dir: &std::path::Path,
    name: &str,
) -> Result<Font, Box<dyn std::error::Error>> {
    let fnt = FntFile::load(&read_arena2(dir, name).ok_or(name.to_string())?).map_err(|e| e.to_string())?;
    let (w, h, rgba) = build_font_atlas(&fnt);
    Ok(Font { tex: ui.upload(gpu, w, h, &rgba), fnt })
}
