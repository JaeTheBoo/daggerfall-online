//! The screen's tints: the damage flash (src/ui/damageFlash.js, DFU's ShowPlayerDamage), the HUD fade to and from
//! black (src/ui/fadeLayer.js, DFU's FadeBehaviour) and the underwater murk (src/render/underwaterFog.js, DFU's
//! UnderwaterFog), which is a fog, not a quad. Each answers what to draw this frame; the caller says when a blow
//! landed, when a fade starts and where the water is. Display only: nothing here decides a hit.

use crate::camera::GLOBAL_SCALE;
use crate::renderer::Fog;

/// ShowPlayerDamage: the alpha a flash starts at, the alpha it loses a real second, its colour.
pub const FLASH_ALPHA: f32 = 0.4;
pub const FLASH_FADE_SPEED: f32 = 0.7;
pub const FLASH_RGB: [f32; 3] = [1.0, 0.0, 0.0];
/// A bleed's flash: subtle, and never under a blow's still fading.
pub const BLEED_FLASH_ALPHA: f32 = 0.12;

/// The red flash a landed blow puts over the screen (createDamageFlash).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageFlash {
    alpha: f32,
    fading: bool,
}

impl DamageFlash {
    /// A blow landed: the flash restarts at 0.4 (two blows refill the fade, they do not stack).
    pub fn flash(&mut self) {
        self.alpha = FLASH_ALPHA;
        self.fading = true;
    }
    pub fn bleed(&mut self) {
        self.alpha = self.alpha.max(BLEED_FLASH_ALPHA);
        self.fading = true;
    }
    /// OnGUI's fade step on the real `dt`; answers the alpha to draw (0 draws nothing).
    pub fn tick(&mut self, dt: f32) -> f32 {
        if !self.fading {
            return 0.0;
        }
        self.alpha -= FLASH_FADE_SPEED * if dt > 0.0 { dt } else { 0.0 };
        // DFU tests `> 0` and draws nothing on the step that reaches zero.
        if self.alpha > 0.0 {
            return self.alpha;
        }
        self.alpha = 0.0;
        self.fading = false;
        0.0
    }
    /// The full-screen colour to draw, or None.
    pub fn tint(&self) -> Option<[f32; 4]> {
        (self.fading && self.alpha > 0.0).then_some([FLASH_RGB[0], FLASH_RGB[1], FLASH_RGB[2], self.alpha])
    }
}

/// FadeHUDToBlack / FadeHUDFromBlack's default duration, and TickFade's fixed step.
pub const DEFAULT_FADE_DURATION: f32 = 0.5;
pub const FADE_STEP: f32 = 0.02;
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const CLEAR: [f32; 4] = [0.0; 4];

/// FadeBehaviour: the HUD panel's background colour, lerped between clear and black in 0.02 s steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Fade {
    pub color: [f32; 4],
    in_progress: bool,
    timer: f32,
    total: f32,
    duration: f32,
    start: [f32; 4],
    end: [f32; 4],
}

impl Default for Fade {
    fn default() -> Self {
        Fade { color: CLEAR, in_progress: false, timer: 0.0, total: 0.0, duration: 0.0, start: CLEAR, end: CLEAR }
    }
}

impl Fade {
    pub fn smash_to_black(&mut self) {
        self.color = BLACK;
    }
    pub fn to_black(&mut self, duration: f32) {
        self.begin(CLEAR, BLACK, duration);
    }
    pub fn from_black(&mut self, duration: f32) {
        self.begin(BLACK, CLEAR, duration);
    }
    fn begin(&mut self, start: [f32; 4], end: [f32; 4], duration: f32) {
        self.start = start;
        self.end = end;
        self.duration = duration;
        self.color = start;
        self.in_progress = true;
    }
    /// ClearFade: the duration and the endpoints stand.
    pub fn clear(&mut self) {
        self.color = CLEAR;
        self.timer = 0.0;
        self.total = 0.0;
        self.in_progress = false;
    }
    /// TickFade on the frame's `dt`.
    pub fn tick(&mut self, dt: f32) {
        if !self.in_progress {
            return;
        }
        self.timer += dt;
        if self.timer > FADE_STEP {
            self.total += FADE_STEP;
            let k = (self.total / self.duration).clamp(0.0, 1.0);
            self.color = std::array::from_fn(|i| self.start[i] + (self.end[i] - self.start[i]) * k);
            self.timer = 0.0;
        }
        if self.total > self.duration {
            self.color = self.end;
            self.timer = 0.0;
            self.total = 0.0;
            self.in_progress = false;
        }
    }
    /// The full-screen colour to draw, or None.
    pub fn tint(&self) -> Option<[f32; 4]> {
        (self.color[3] > 0.0).then_some(self.color)
    }
}

/// UnderwaterFog's colour (Color32(14, 25, 21)) and its density's range.
pub const WATER_FOG_COLOR: [f32; 3] = [14.0 / 255.0, 25.0 / 255.0, 21.0 / 255.0];
pub const WATER_FOG_DENSITY_MAX: f32 = 0.25;

/// UpdateFog's depth term: 0 dry, 1 fully under, ramped across a 0.02 band. `water_level` is the RDB block's short
/// (10000 is no water); `cam_y` the camera's world height.
pub fn underwater_t(water_level: f32, cam_y: f32) -> f32 {
    let cam = cam_y + 50.0 * GLOBAL_SCALE - 0.95;
    let entry = water_level * -GLOBAL_SCALE + 0.38;
    let exit = entry - 0.02;
    let c = cam.clamp(exit, entry);
    if entry - exit != 0.0 {
        1.0 - (c - exit) / (entry - exit)
    } else {
        0.0
    }
}

/// The fog to draw with: the green murk under water, else `dry` as it is. UnderwaterFog's backup and restore is the
/// caller keeping its own dry fog, which it hands here every frame.
pub fn underwater_fog(water_level: f32, cam_y: f32, dry: (Fog, [f32; 3])) -> (Fog, [f32; 3]) {
    let t = underwater_t(water_level, cam_y);
    if t > 0.0 {
        (Fog::Exp { density: WATER_FOG_DENSITY_MAX * t.min(1.0) }, WATER_FOG_COLOR)
    } else {
        dry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flash_fades_in_under_six_tenths_and_restarts() {
        let mut f = DamageFlash::default();
        assert_eq!(f.tint(), None);
        f.flash();
        assert!((f.tick(0.1) - 0.33).abs() < 1e-5);
        f.flash();
        assert!((f.tick(0.0) - 0.4).abs() < 1e-6);
        assert_eq!(f.tick(0.6), 0.0);
        assert_eq!(f.tint(), None);
        f.bleed();
        assert_eq!(f.tint(), Some([1.0, 0.0, 0.0, BLEED_FLASH_ALPHA]));
    }

    #[test]
    fn fade_to_black_steps_and_lands() {
        let mut f = Fade::default();
        f.to_black(0.1);
        assert_eq!(f.tint(), None);
        f.tick(0.03);
        assert!((f.color[3] - 0.2).abs() < 1e-5);
        for _ in 0..10 {
            f.tick(0.03);
        }
        assert_eq!(f.color, [0.0, 0.0, 0.0, 1.0]);
        f.from_black(0.5);
        assert_eq!(f.tint(), Some([0.0, 0.0, 0.0, 1.0]));
        f.clear();
        assert_eq!(f.tint(), None);
    }

    #[test]
    fn underwater_ramps_across_the_band() {
        // Water level 0: entry at 0.38, the camera's adjusted height is camY + 1.25 - 0.95.
        assert_eq!(underwater_t(0.0, 1.0), 0.0);
        assert_eq!(underwater_t(0.0, -1.0), 1.0);
        assert!((underwater_t(0.0, 0.07) - 0.5).abs() < 1e-3);
        assert_eq!(underwater_t(10000.0, 0.0), 0.0);
        let dry = (Fog::Exp { density: 0.005 }, [0.0; 3]);
        assert_eq!(underwater_fog(10000.0, 0.0, dry), dry);
        assert_eq!(underwater_fog(0.0, -1.0, dry), (Fog::Exp { density: 0.25 }, WATER_FOG_COLOR));
    }
}
