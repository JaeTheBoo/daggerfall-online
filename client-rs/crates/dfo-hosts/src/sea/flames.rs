//! The fires on a burning ship's deck (src/scenes/naval/navalFlames.js): the camp's fire flat (TEXTURE.210 record 1)
//! drawn bigger, each flame a billboard the naval host moves with her deck, hides and retires, its frames turned at
//! the lights' rate (src/render/flatAnimation.js).

use super::V3;

/// The camp fire's flat (src/systems/survival/camp.js FIRE_FLAT): archive, record.
pub const FIRE_FLAT: (u32, u32) = (210, 1);
/// A deck fire is this much the camp's.
pub const FLAME_SCALE: f64 = 1.8;
/// src/render/flatAnimation.js GENERAL_FPS, ANIMAL_FPS and LIGHT_FPS, by archive.
pub const GENERAL_FPS: f64 = 5.0;
pub const ANIMAL_FPS: f64 = 5.0;
pub const LIGHT_FPS: f64 = 12.0;

/// src/render/flatAnimation.js flatFps.
pub fn flat_fps(archive: u32, fps: f64) -> f64 {
    match archive {
        201 => ANIMAL_FPS,
        210 => LIGHT_FPS,
        _ => fps,
    }
}

/// src/render/flatAnimation.js FlatAnim: a flat's frame turned at its archive's rate, once or looping.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatAnim {
    pub frame_count: u32,
    pub one_shot: bool,
    pub fps: f64,
    pub current: u32,
    pub frame: u32,
    pub done: bool,
    acc: f64,
}

impl FlatAnim {
    pub fn new(archive: u32, frame_count: u32, one_shot: bool, fps: f64) -> Self {
        let mut a =
            Self { frame_count, one_shot, fps: flat_fps(archive, fps), current: 0, frame: 0, done: false, acc: 0.0 };
        a.step();
        a
    }
    fn step(&mut self) {
        if self.current >= self.frame_count {
            self.current = 0;
            if self.one_shot {
                self.done = true;
                return;
            }
        }
        self.frame = self.current;
        self.current += 1;
    }
    pub fn tick(&mut self, dt: f64) -> u32 {
        if self.done || dt.is_nan() || dt <= 0.0 {
            return self.frame;
        }
        self.acc += dt;
        let period = 1.0 / self.fps;
        let steps = (self.acc / period).floor();
        if steps < 1.0 {
            return self.frame;
        }
        self.acc = (self.acc - steps * period).max(0.0);
        let steps = steps as u64;
        let n = if self.one_shot {
            steps.min(u64::from(self.frame_count) + 1)
        } else {
            (steps - 1) % u64::from(self.frame_count.max(1)) + 1
        };
        for _ in 0..n {
            if self.done {
                break;
            }
            self.step();
        }
        self.frame
    }
}

/// One deck fire.
#[derive(Debug, Clone, PartialEq)]
pub struct Flame {
    pub pos: V3,
    pub hidden: bool,
    pub anim: Option<FlatAnim>,
}

/// The deck fires: each a billboard of the fire flat at `size` (its picture's size times GLOBAL_SCALE and
/// FLAME_SCALE, once the picture is in).
#[derive(Debug, Default)]
pub struct NavalFlames {
    pub flames: Vec<Option<Flame>>,
    /// The picture's frame count and drawn size (w, h), once loaded.
    pub art: Option<(u32, [f64; 2])>,
}

impl NavalFlames {
    /// The fire flat's picture is in: `frames` frames of `width` x `height` native pixels.
    pub fn art_loaded(&mut self, frames: u32, width: f64, height: f64) {
        let s = |v: f64| v * dfo_scene::GLOBAL_SCALE * FLAME_SCALE;
        self.art = Some((frames, [s(width), s(height)]));
        for f in self.flames.iter_mut().flatten() {
            f.anim = (frames > 1).then(|| FlatAnim::new(FIRE_FLAT.0, frames, false, GENERAL_FPS));
        }
    }
    /// A flame at `pos`: its handle.
    pub fn flame(&mut self, pos: V3) -> usize {
        let anim = self.art.and_then(|(n, _)| (n > 1).then(|| FlatAnim::new(FIRE_FLAT.0, n, false, GENERAL_FPS)));
        self.flames.push(Some(Flame { pos, hidden: false, anim }));
        self.flames.len() - 1
    }
    pub fn move_to(&mut self, id: usize, pos: V3) {
        if let Some(Some(f)) = self.flames.get_mut(id) {
            f.pos = pos;
        }
    }
    pub fn show(&mut self, id: usize, on: bool) {
        if let Some(Some(f)) = self.flames.get_mut(id) {
            f.hidden = !on;
        }
    }
    pub fn retire(&mut self, id: usize) {
        if let Some(f) = self.flames.get_mut(id) {
            *f = None;
        }
    }
    pub fn tick(&mut self, dt: f64) {
        for f in self.flames.iter_mut().flatten() {
            if let Some(a) = f.anim.as_mut() {
                a.tick(dt);
            }
        }
    }
    /// The billboards to draw: (place, frame, size), none before the picture is in.
    pub fn billboards(&self) -> Vec<(V3, u32, [f64; 2])> {
        let Some((_, size)) = self.art else { return Vec::new() };
        self.flames
            .iter()
            .flatten()
            .filter(|f| !f.hidden)
            .map(|f| (f.pos, f.anim.as_ref().map_or(0, |a| a.frame), size))
            .collect()
    }
    /// The floating origin moved by `o`.
    pub fn offset_all(&mut self, o: V3) {
        for f in self.flames.iter_mut().flatten() {
            for (p, d) in f.pos.iter_mut().zip(o) {
                *p += d;
            }
        }
    }
    pub fn clear(&mut self) {
        self.flames.clear();
    }
    pub fn count(&self) -> usize {
        self.flames.iter().flatten().count()
    }
}
