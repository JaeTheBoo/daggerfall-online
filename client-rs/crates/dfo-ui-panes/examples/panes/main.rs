//! `cargo run -p dfo-ui-panes --example panes -- <out-dir> [filter]`: each window with sample state, drawn offscreen
//! at 960x600 as `<out-dir>/uib-rs-panes-<name>.png` (a new `vN_` name when one exists). The Plus windows use the
//! vendored web faces and the kit's frame; the classic ones ARENA2's art (needs ARENA2_PATH).
use dfo_assets::fnt::FntFile;
use dfo_assets::palette::DfPalette;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::kit::{frame_rgba, Kit, KitArt, FRAME_N};
use dfo_ui_enhanced::sheet::{Fonts, View};
use dfo_ui_enhanced::skin::{Dress, Skin};
use dfo_ui_enhanced::webfont::WebFaces;

mod classic;
mod classic2;
mod plus;
mod plus2;

pub const W: u32 = 960;
pub const H: u32 = 600;

/// What every shot can reach: the GPU, the fonts, the classic art reader.
pub struct Ctx {
    pub gpu: Gpu,
    pub ui: UiRenderer,
    pub f3: Font,
    pub fonts: Fonts,
    pub kit: Kit,
    pub palette: DfPalette,
    pub arena2: String,
    pub dir: String,
    pub filter: String,
}

impl Ctx {
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let hit = std::fs::read_dir(&self.arena2)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
        std::fs::read(hit.path()).ok()
    }

    pub fn upload(&mut self, p: &UiImage) -> TexId {
        self.ui.upload(&self.gpu, p.width, p.height, &p.rgba)
    }

    pub fn img(&mut self, name: &str) -> dfo_ui::hud::Art {
        let bytes = self.read(name);
        let pal = self.palette.clone();
        let (gpu, ui) = (&self.gpu, &mut self.ui);
        load_img_art(&|_| bytes.clone(), &pal, name, &mut |p| ui.upload(gpu, p.width, p.height, &p.rgba))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    pub fn font(&mut self, name: &str) -> Font {
        let fnt = FntFile::load(&self.read(name).expect("font")).expect("font");
        let (w, h, rgba) = build_font_atlas(&fnt);
        Font { tex: self.ui.upload(&self.gpu, w, h, &rgba), fnt }
    }

    pub fn view(&self) -> View<'_> {
        View::new(W as f64, H as f64, Dress::new(Skin::EnhancedPlus, None), &self.fonts)
    }

    pub fn wants(&self, name: &str) -> bool {
        name.contains(&self.filter)
    }

    /// Draws `quads` over black and writes the next free name.
    pub fn save(&mut self, name: &str, quads: &Quads) -> Result<(), Box<dyn std::error::Error>> {
        let base = format!("uib-rs-panes-{name}.png");
        let mut path = format!("{}/{base}", self.dir);
        let mut v = 2;
        while std::path::Path::new(&path).exists() {
            path = format!("{}/v{v}_{base}", self.dir);
            v += 1;
        }
        let target = offscreen_target(&self.gpu, W, H);
        let view = target.create_view(&Default::default());
        self.ui.draw(&self.gpu, &view, W, H, quads, Some(dfo_render::wgpu::Color::BLACK));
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: panes <out-dir> [filter]")?;
    let filter = std::env::args().nth(2).unwrap_or_default();
    let arena2 = std::env::var("ARENA2_PATH").unwrap_or_else(|_| "/home/claude/dfdata/arena2".into());
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let mut font = |name: &str| -> Result<Font, Box<dyn std::error::Error>> {
        let fnt = FntFile::load(&std::fs::read(format!("{arena2}/{name}"))?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        Ok(Font { tex: ui.upload(&gpu, w, h, &rgba), fnt })
    };
    let f3 = font("FONT0003.FNT")?;
    let fonts = Fonts {
        title: (font("FONT0000.FNT")?, 2.0),
        body: (font("FONT0003.FNT")?, 2.0),
        small: (font("FONT0003.FNT")?, 1.0),
        web: Some(WebFaces::load(&mut |i| ui.upload(&gpu, i.width, i.height, &i.rgba))),
    };
    let n = FRAME_N as u32;
    let frame = ui.upload(&gpu, n, n, &frame_rgba());
    let kit = Kit::new(Dress::new(Skin::EnhancedPlus, None), Some(KitArt { frame }));
    let mut palette = DfPalette::default();
    palette.load(&std::fs::read(format!("{arena2}/ART_PAL.COL"))?, "ART_PAL.COL").map_err(|e| e.to_string())?;
    let mut ctx = Ctx { gpu, ui, f3, fonts, kit, palette, arena2, dir, filter };
    plus::shots(&mut ctx)?;
    plus2::shots(&mut ctx)?;
    classic::shots(&mut ctx)?;
    classic2::shots(&mut ctx)?;
    Ok(())
}
