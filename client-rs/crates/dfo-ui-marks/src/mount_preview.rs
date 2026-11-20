//! A mount look tried on, ported from `src/ui/mountPreview.js`: the side-view horse in the look, scaled by whole
//! pixels, with the look's beat drawn over it (embers off the hooves, light off a ghost, sun motes, sparks).
//!
//! Departures: dyeing the picture (`recolorHorse`, `withMountLook`) is the horse law's and loading it the host's; the
//! host hands in the dyed picture's texture. The JS adds the motes ('lighter'); here they are drawn over with alpha.
//! The random source is handed in.

use crate::draw::{fill, hex};
use dfo_ui::{Quad, Quads, TexId, FULL_UV};

pub const MOUNT_PREVIEW_FILE: &str = "horse3.png";
pub const MOUNT_PREVIEW_SCALE: f64 = 2.0;
/// Where on the picture (shares of its size) the hooves strike, the ground is, the mane runs and the chest is.
pub const HOOVES: [f64; 4] = [0.2, 0.33, 0.7, 0.83];
pub const GROUND: f64 = 0.94;
pub const MANE: (f64, f64) = (0.18, 0.2);
pub const CHEST: (f64, f64) = (0.24, 0.5);

/// Where a beat's motes start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeatFrom {
    Hooves,
    Body,
    Mane,
    Chest,
}

/// A look's beat: motes a second, where from, their colours, how fast they rise and how long they live.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beat {
    pub rate: f64,
    pub from: BeatFrom,
    pub c: &'static [&'static str],
    pub rise: f64,
    pub life: f64,
}

/// `MOUNT_PREVIEW_BEAT`.
pub fn mount_beat(key: &str) -> Option<Beat> {
    let (rate, from, c, rise, life): (f64, BeatFrom, &'static [&'static str], f64, f64) = match key {
        "warhorse" => (26.0, BeatFrom::Hooves, &["#ff9a3c", "#d2280a", "#3a2a2a"], 40.0, 1.0),
        "spectral" => (16.0, BeatFrom::Body, &["#cfeeff", "#7fb8ff"], 12.0, 1.4),
        "dawnfire" => (22.0, BeatFrom::Mane, &["#fff2a8", "#ffb42e", "#ff6a14"], 30.0, 0.8),
        "automaton" => (14.0, BeatFrom::Chest, &["#eef2f5", "#ffd27a", "#7fd8ff"], 18.0, 1.2),
        _ => return None,
    };
    Some(Beat { rate, from, c, rise, life })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mote {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub age: f64,
    pub life: f64,
    pub c: &'static str,
    pub s: f64,
}

/// The preview's state: the look, its motes and the motes owed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MountPreview {
    pub beat: Option<Beat>,
    pub motes: Vec<Mote>,
    owed: f64,
}

impl MountPreview {
    /// `set`: a look (an unknown one is the horse as drawn); the motes go.
    pub fn set(&mut self, key: Option<&str>) {
        self.beat = key.and_then(mount_beat);
        self.motes.clear();
        self.owed = 0.0;
    }

    fn emit(&mut self, b: Beat, w: f64, h: f64, r: &mut dyn FnMut() -> f64) {
        let hoof = |r: &mut dyn FnMut() -> f64| (HOOVES[((r() * 4.0) as usize).min(3)] * w, GROUND * h);
        let (x, y) = match b.from {
            BeatFrom::Hooves => hoof(r),
            BeatFrom::Mane => {
                let p = ((MANE.0 + r() * 0.16) * w, (MANE.1 + r() * 0.08) * h);
                if r() < 0.4 {
                    hoof(r)
                } else {
                    p
                }
            }
            BeatFrom::Chest => {
                if r() < 0.5 {
                    hoof(r)
                } else {
                    (CHEST.0 * w, CHEST.1 * h)
                }
            }
            BeatFrom::Body => ((0.15 + r() * 0.75) * w, (0.2 + r() * 0.5) * h),
        };
        let vx = (r() - 0.5) * 14.0 + if b.from == BeatFrom::Body { 10.0 } else { 0.0 };
        let vy = -b.rise * (0.5 + r());
        let life = b.life * (0.6 + 0.8 * r());
        let c = b.c[((r() * b.c.len() as f64) as usize).min(b.c.len() - 1)];
        let s = 1.0 + r() * 2.2;
        self.motes.push(Mote { x, y, vx, vy, age: 0.0, life, c, s });
    }

    /// One frame of `dt` seconds (capped at 0.05) on a `w` x `h` canvas; `still` (less motion) emits none.
    pub fn step(&mut self, dt: f64, w: f64, h: f64, still: bool, r: &mut dyn FnMut() -> f64) {
        let dt = dt.clamp(0.0, 0.05);
        if let (Some(b), false) = (self.beat, still) {
            self.owed += dt * b.rate;
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                self.emit(b, w, h, r);
            }
        }
        for m in &mut self.motes {
            m.age += dt;
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.vy *= 0.985;
        }
        self.motes.retain(|m| m.age < m.life);
    }

    /// The picture (`tex`, `pw` x `ph` art pixels) at `(x, y)`, scaled, and the motes over it.
    pub fn draw(&self, out: &mut Quads, tex: Option<TexId>, pw: f64, ph: f64, x: f64, y: f64) {
        if let Some(t) = tex {
            let (w, h) = (pw * MOUNT_PREVIEW_SCALE, ph * MOUNT_PREVIEW_SCALE);
            out.push(Quad { tex: Some(t), x, y, w, h, uv: FULL_UV, color: [1.0; 4] });
        }
        for m in &self.motes {
            let a = (1.0 - m.age / m.life).max(0.0) * 0.9;
            fill(out, x + m.x.round(), y + m.y.round(), m.s.ceil(), m.s.ceil(), hex(m.c, a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beat_emits_at_its_rate_and_motes_rise_and_die() {
        let mut p = MountPreview::default();
        p.set(Some("warhorse"));
        let mut r = || 0.5;
        for _ in 0..10 {
            p.step(0.05, 200.0, 100.0, false, &mut r);
        }
        // 26 a second for half a second (the sum of the steps may fall a hair short of the 13th)
        assert!((12..=13).contains(&p.motes.len()), "{}", p.motes.len());
        assert!(p.motes.iter().all(|m| m.y < 94.0 && m.x == 0.7 * 200.0));
        for _ in 0..21 {
            p.step(0.05, 200.0, 100.0, true, &mut r);
        }
        assert!(p.motes.is_empty());
        p.set(Some("nonesuch"));
        assert!(p.beat.is_none() && p.motes.is_empty());
    }
}
