//! A struck foe's red flash and a puppet's hurt hold, the CPU half of src/systems/hitFlash.js. The client sees a
//! hit only as the server's health falling, so the flash keys off that drop; a stale reading (a foe out of view for
//! a while) never fires one.
//!
//! shortcut: the shader terms (hitFlashLit, the elite's rim, embers and warm glow, the tell's glint) are not in
//! dfo-render's billboard.wgsl, which uploads batches once; port them with a per-frame batch block there.

pub const HIT_FLASH_S: f64 = 0.3;
pub const HIT_FLASH_HOLD_S: f64 = 0.08;
pub const HIT_FLASH_PEAK: f64 = 0.85;
/// A health reading older than this does not count as the one before a drop.
const RESYNC_S: f64 = 0.5;
/// How long a puppet stays in its hurt pose if its mobile never shows one.
pub const PUPPET_HURT_HOLD_S: f64 = 0.35;
/// The tell's glint for a batch with no colour of its own: on, and all but invisible.
pub const TELL_GLINT_PAD: [f64; 4] = [0.001; 4];

/// The flash's strength `age` seconds after the hit: held at the peak, then a linear fade.
pub fn hit_flash_strength(age: f64) -> f64 {
    if !(0.0..HIT_FLASH_S).contains(&age) {
        return 0.0;
    }
    if age <= HIT_FLASH_HOLD_S {
        return HIT_FLASH_PEAK;
    }
    HIT_FLASH_PEAK * (1.0 - (age - HIT_FLASH_HOLD_S) / (HIT_FLASH_S - HIT_FLASH_HOLD_S))
}

/// What a foe's flash remembers between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitWatch {
    hp: Option<f64>,
    seen: Option<f64>,
    at: Option<f64>,
}

impl HitWatch {
    /// A foe's flash now, given the health the server last sent (None when it sent none).
    pub fn step(&mut self, health: Option<f64>, now: f64) -> f64 {
        if let Some(hp) = health.filter(|h| h.is_finite()) {
            let fresh = self.seen.is_some_and(|s| now - s <= RESYNC_S);
            if fresh && self.hp.is_some_and(|old| hp < old) {
                self.at = Some(now);
            }
            self.hp = Some(hp);
            self.seen = Some(now);
        }
        self.at.map_or(0.0, |at| hit_flash_strength(now - at))
    }
}

/// The batch's flash term: a strength, never below 0.
pub fn batch_hit_flash(k: f64) -> f64 {
    if k > 0.0 {
        k
    } else {
        0.0
    }
}

/// The batch's glint: none unless its alpha is on.
pub fn batch_glint(g: Option<[f64; 4]>) -> Option<[f64; 4]> {
    g.filter(|g| g[3] > 0.0)
}

/// A puppet's hurt hold: a hit starts it, the mobile showing its own hurt pose spends it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PuppetHurt {
    pub hurt: bool,
    hurt_until: f64,
}

impl PuppetHurt {
    /// Whether the puppet holds its hurt pose now; `mobile_hurt` is its mobile's state being 'hurt'.
    pub fn step(&mut self, mobile_hurt: bool, now: f64) -> bool {
        if self.hurt {
            self.hurt_until = now + PUPPET_HURT_HOLD_S;
            self.hurt = false;
        }
        if self.hurt_until != 0.0 && mobile_hurt {
            self.hurt_until = 0.0;
        }
        self.hurt_until != 0.0 && now < self.hurt_until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values from node on src/systems/hitFlash.js.
    #[test]
    fn the_flash_holds_then_fades() {
        let got: Vec<f64> =
            [-1.0, 0.0, 0.05, 0.08, 0.1, 0.2, 0.29, 0.3, f64::NAN].into_iter().map(hit_flash_strength).collect();
        let want = [0.0, 0.85, 0.85, 0.85, 0.7727272727272727, 0.3863636363636363, 0.0386363636363637, 0.0, 0.0];
        assert_eq!(got, want);
    }

    #[test]
    fn a_fresh_drop_flashes_a_stale_one_does_not() {
        let mut w = HitWatch::default();
        let steps = [(0.0, 10.0), (0.1, 8.0), (0.2, 8.0), (0.5, 8.0), (1.2, 5.0), (1.25, 5.0), (1.3, 4.0), (1.4, 4.0)];
        let got: Vec<f64> = steps.iter().map(|&(t, hp)| w.step(Some(hp), t)).collect();
        assert_eq!(got, [0.0, 0.85, 0.7727272727272727, 0.0, 0.0, 0.0, 0.85, 0.7727272727272733]);
    }

    #[test]
    fn the_puppet_holds_until_spent() {
        let mut p = PuppetHurt { hurt: true, ..Default::default() };
        assert_eq!([p.step(false, 1.0), p.step(false, 1.2), p.step(false, 1.4)], [true, true, false]);
        p.hurt = true;
        assert!(!p.step(true, 2.0));
        assert_eq!((batch_hit_flash(-0.2), batch_glint(Some([1.0, 0.0, 0.0, 0.0]))), (0.0, None));
    }
}
