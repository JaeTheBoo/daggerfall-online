//! The HUD over the frame (dfo-ui): the vitals, the compass and the crosshair from the world's HUD values, the
//! message stack from its notices, the quest tracker card from the quest lens's frame, the herald's news under the
//! card and the level and skill notices in the bottom column.

use std::path::Path;

use dfo_assets::fnt::FntFile;
use dfo_assets::palette::DfPalette;
use dfo_intent::{Hud, Tracker};
use dfo_render::{wgpu, Gpu};
use dfo_scene::build::read_arena2;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::{draw_hud, HudArt, HudState, HudText};
use dfo_ui::native::{native_metrics, Metrics};
use dfo_ui::quest::{draw_quest_tracker_at, tracker_top, Notices, TrackerFrame};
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
    pub tracker: Option<TrackerFrame>,
    pub herald: Notices,
    pub level: Notices,
    /// The next notice's id: each news is its own notice.
    next: u64,
}

/// The herald's band never rises closer than this (virtual pixels) under the tracker card.
const HERALD_GAP: f64 = 4.0;
/// The native picture's height (virtual pixels): the herald's stack stands at its middle.
const NATIVE_H: f64 = 200.0;
/// The herald's bands' right edge in Notices::draw's native frame.
const HERALD_RIGHT: f64 = 260.0;
/// The level notices' column ends here (virtual pixels), above the quickslots, and grows upward.
const LEVEL_BOTTOM: f64 = 150.0;

/// The quest lens's words as the tracker card takes them.
pub fn tracker_frame(t: &Tracker) -> TrackerFrame {
    TrackerFrame {
        title: t.title.clone(),
        main: t.main,
        pinned: t.pinned,
        opening: t.opening.clone(),
        where_: t.place.clone(),
        note: t.note.clone(),
        time: t.time.clone(),
        urgent: t.urgent,
    }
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
        Ok(HudLayer {
            ui,
            art,
            font,
            text: HudText::default(),
            values: HudValues::default(),
            tracker: None,
            herald: Notices::herald(),
            level: Notices::level(),
            next: 0,
        })
    }

    /// News for the herald (`level` false) or the level column.
    pub fn notice(&mut self, level: bool, lines: Vec<String>) {
        self.next += 1;
        let to = if level { &mut self.level } else { &mut self.herald };
        to.push(self.next, lines);
    }

    /// `dt` seconds of a showing HUD: the notices' clocks.
    pub fn tick(&mut self, dt: f64) {
        self.herald.tick(dt);
        self.level.tick(dt);
    }

    /// Draw over what the 3D pass left in `target`; `bars` the classic vitals, compass and quest card (the Enhanced
    /// skins draw their own).
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32, bars: bool) {
        let (w, h) = (width as f64, height as f64);
        let mut quads = Quads::new();
        if bars {
            draw_hud(&mut quads, &self.art, &self.values, w, h);
        }
        self.text.draw(&mut quads, w, h, &self.font);
        let top = tracker_top(w, h);
        // The Enhanced skins draw their own quest card (src/ui/quest/questTracker.js); this is the classic HUD's.
        let tracker = self.tracker.as_ref().filter(|_| bars);
        let bottom = draw_quest_tracker_at(&mut quads, tracker, w, h, &self.font, top).unwrap_or(2.0);
        let m = native_metrics(w, h);
        // The herald's toasts stand in the enhanced notice stack: at the picture's right edge, centred down it
        // (.notice-stack's `right: 0; top: 50%; translateY(-50%)`), clear of the HUD's words under the compass.
        // Notices::draw lays its bands from native x 60 to 260: the metrics' origin moves that edge to the window's.
        let tall: f64 = self.herald.rows.iter().map(|r| r.lines.len() as f64 * 9.0 + 5.0).sum::<f64>() - 2.0;
        let edge = Metrics { ox: w - HERALD_RIGHT * m.s, ..m };
        self.herald.draw(&mut quads, edge, &self.font, ((NATIVE_H - tall) / 2.0).max(bottom + HERALD_GAP));
        let tall: f64 = self.level.rows.iter().map(|r| r.lines.len() as f64 * 9.0 + 5.0).sum();
        self.level.draw(&mut quads, m, &self.font, LEVEL_BOTTOM - tall);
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
