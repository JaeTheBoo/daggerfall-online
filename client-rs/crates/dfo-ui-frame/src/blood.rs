//! Blood on the screen when the player is struck hard (`src/ui/bloodScreen.js`): a few spatter drops from the blood
//! atlas, more the harder the hit, each holding, sliding a little and fading over 2.5 s. The atlas and its spatter
//! cells are combat's (src/combat/blood/bloodArt.js): the host picks each drop's cell and hands the atlas's texture to the draw.
//!
//! Departure: the JS turns each drop by its own angle (`rotate`); dfo-ui's quads are not turned, so the drops stand
//! upright (`turn` is kept for a renderer that turns).

use dfo_ui::{Quad, Quads, TexId};

/// Rolls a drop's tint from the shared roll.
pub type CellRoll<'a> = &'a mut dyn FnMut(&mut dyn FnMut() -> f64) -> [f64; 4];

pub const SCREEN_SPATTER_MIN: f64 = 0.1;
pub const SCREEN_DROPS_MAX: usize = 5;
pub const SCREEN_DROPS_AT: f64 = 0.5;
pub const SCREEN_DROPS_CAP: usize = 12;
pub const SCREEN_DROP_LIFE: f64 = 2.5;
pub const SCREEN_FADE_SHARE: f64 = 0.4;
pub const SCREEN_DROP_SIZE: (f64, f64) = (0.05, 0.11);
pub const SCREEN_DROP_SLIDE: f64 = 0.06;

/// `screenDrops(share)`: the drops a hit of `share` of the health throws.
pub fn screen_drops(share: f64) -> usize {
    if share.is_nan() || share < SCREEN_SPATTER_MIN {
        return 0;
    }
    let t = ((share - SCREEN_SPATTER_MIN) / (SCREEN_DROPS_AT - SCREEN_SPATTER_MIN)).clamp(0.0, 1.0);
    ((1.0 + t * (SCREEN_DROPS_MAX - 1) as f64).round() as usize).max(1)
}

/// `screenDropAlpha`: full for the first 60 % of its life, then fading.
pub fn screen_drop_alpha(age: f64, life: f64) -> f64 {
    if age.is_nan() || age < 0.0 || age >= life {
        return 0.0;
    }
    let hold = life * (1.0 - SCREEN_FADE_SHARE);
    if age <= hold {
        1.0
    } else {
        (1.0 - (age - hold) / (life - hold)).max(0.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Drop {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub turn: f64,
    pub age: f64,
    /// The atlas cell's UV (`[u0, v0, u1, v1]`), `None` when there was no atlas.
    pub cell: Option<[f64; 4]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BloodScreen {
    pub drops: Vec<Drop>,
}

impl BloodScreen {
    /// `spatter`: answers the drops thrown. `cell` picks a spatter cell (src/combat/blood/bloodArt.js `pickCell`) with the same roll.
    pub fn spatter(&mut self, share: f64, rng: &mut dyn FnMut() -> f64, cell: Option<CellRoll>) -> usize {
        let n = screen_drops(share);
        let mut cell = cell;
        for _ in 0..n {
            let x = 0.1 + rng() * 0.8;
            let y = 0.1 + rng() * 0.7;
            let size = SCREEN_DROP_SIZE.0 + rng() * (SCREEN_DROP_SIZE.1 - SCREEN_DROP_SIZE.0);
            let turn = rng() * std::f64::consts::TAU;
            let c = cell.as_mut().map(|f| f(rng));
            self.drops.push(Drop { x, y, size, turn, age: 0.0, cell: c });
        }
        if self.drops.len() > SCREEN_DROPS_CAP {
            self.drops.drain(..self.drops.len() - SCREEN_DROPS_CAP);
        }
        n
    }

    pub fn tick(&mut self, dt: f64) -> usize {
        if dt.is_nan() || dt <= 0.0 || self.drops.is_empty() {
            return 0;
        }
        for d in &mut self.drops {
            d.age += dt;
        }
        self.drops.retain(|d| d.age < SCREEN_DROP_LIFE);
        self.drops.len()
    }

    /// The drops over a `width` x `height` window from the atlas `tex`, tinted `base` (src/combat/blood/bloodArt.js `BLOOD_BASE`).
    pub fn draw(&self, out: &mut Quads, tex: TexId, base: [f64; 3], width: f64, height: f64) -> usize {
        let mut n = 0;
        for d in &self.drops {
            let Some(uv) = d.cell else { continue };
            let a = screen_drop_alpha(d.age, SCREEN_DROP_LIFE);
            if a <= 0.0 {
                continue;
            }
            let px = d.size * height;
            let slide = SCREEN_DROP_SLIDE * height * (d.age / SCREEN_DROP_LIFE);
            let (x, y) = (d.x * width - px / 2.0, d.y * height - px / 2.0 + slide);
            out.push(Quad { tex: Some(tex), x, y, w: px, h: px, uv, color: [base[0], base[1], base[2], a] });
            n += 1;
        }
        n
    }

    pub fn clear(&mut self) {
        self.drops.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drops_grow_with_the_hit_and_fade() {
        assert_eq!(screen_drops(0.05), 0);
        assert_eq!(screen_drops(0.1), 1);
        assert_eq!(screen_drops(0.3), 3);
        assert_eq!(screen_drops(0.9), 5);
        assert_eq!(screen_drop_alpha(1.0, 2.5), 1.0);
        assert!((screen_drop_alpha(2.0, 2.5) - 0.5).abs() < 1e-9);
        let mut b = BloodScreen::default();
        let mut r = || 0.5;
        for _ in 0..4 {
            b.spatter(0.9, &mut r, None);
        }
        assert_eq!(b.drops.len(), SCREEN_DROPS_CAP);
        assert_eq!(b.tick(3.0), 0);
    }
}
