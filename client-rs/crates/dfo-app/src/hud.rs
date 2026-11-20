//! The HUD over the frame (dfo-ui): the vitals, the compass and the crosshair from the world's HUD values, and the
//! message stack from its notices.

use std::path::Path;

use dfo_assets::fnt::FntFile;
use dfo_assets::palette::DfPalette;
use dfo_intent::Hud;
use dfo_render::{wgpu, Gpu};
use dfo_scene::build::read_arena2;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::{draw_hud, HudArt, HudState, HudText};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::Quads;

/// The values the HUD reads, refreshed at the HUD's rate.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HudValues {
    pub hud: Hud,
    /// The camera's yaw, radians.
    pub yaw: f32,
    /// The mouse is free: the crosshair hides.
    pub cursor: bool,
}

impl HudState for HudValues {
    fn health(&self) -> (f64, f64) {
        (self.hud.health.0 as f64, self.hud.health.1 as f64)
    }
    fn fatigue(&self) -> (f64, f64) {
        (self.hud.fatigue.0 as f64, self.hud.fatigue.1 as f64)
    }
    fn magicka(&self) -> (f64, f64) {
        (self.hud.magicka.0 as f64, self.hud.magicka.1 as f64)
    }
    /// Yaw 0 looks north (+z) and turns right, east, as it grows: a quarter turn is a quarter of the compass.
    fn heading01(&self) -> f64 {
        self.yaw as f64 / std::f64::consts::TAU
    }
    fn cursor_active(&self) -> bool {
        self.cursor
    }
}

pub struct HudLayer {
    ui: UiRenderer,
    art: HudArt,
    font: Font,
    pub text: HudText,
    pub values: HudValues,
}

impl HudLayer {
    /// The HUD's pictures and FONT0003 from ARENA2, drawn into `format` targets.
    pub fn load(gpu: &Gpu, format: wgpu::TextureFormat, arena2: &Path) -> Result<HudLayer, String> {
        let mut ui = UiRenderer::new(gpu, format);
        let palette = DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?;
        let art = HudArt::load(gpu, &mut ui, |name| read_arena2(arena2, name).ok(), &palette)?;
        let fnt = FntFile::load(&read_arena2(arena2, "FONT0003.FNT")?).map_err(|e| e.0)?;
        let (w, h, atlas) = build_font_atlas(&fnt);
        let font = Font { tex: ui.upload(gpu, w, h, &atlas), fnt };
        Ok(HudLayer { ui, art, font, text: HudText::default(), values: HudValues::default() })
    }

    /// Draw over what the 3D pass left in `target`.
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        let (w, h) = (width as f64, height as f64);
        let mut quads = Quads::new();
        draw_hud(&mut quads, &self.art, &self.values, w, h);
        self.text.draw(&mut quads, w, h, &self.font);
        self.ui.draw(gpu, target, width, height, &quads, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compass_turns_with_the_yaw() {
        let v = |yaw| HudValues { yaw, ..HudValues::default() };
        assert_eq!(v(0.0).heading01(), 0.0);
        assert!((v(std::f32::consts::FRAC_PI_2).heading01() - 0.25).abs() < 1e-6, "a quarter turn right is east");
    }
}
