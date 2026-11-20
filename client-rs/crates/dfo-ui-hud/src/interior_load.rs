//! The building door's loading ring, ported from `src/ui/interiorLoadMark.js`: an 18 px spinning ring over the
//! hotbar while a building door loads, so the full loading screen stays aside. The ring waits the loading screen's
//! own delay, so a door that costs a frame does not blink. The app asks [`InteriorLoad::aside`] to hold the loading
//! screen back.

use dfo_ui::Quads;

use crate::kit::fill;

/// The loading screen's own delay before it shows (src/ui/loadingScreen.js `APPEAR_MS`).
pub const APPEAR_MS: f64 = 280.0;
/// One turn of the ring.
pub const SPIN_MS: f64 = 750.0;

/// The mark.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InteriorLoad {
    on: Option<f64>,
    aside: bool,
}

impl InteriorLoad {
    /// `markInteriorLoad`: the door raises it at `now` as it starts and lowers it as it finishes. Answers `next`.
    pub fn mark(&mut self, next: bool, now: f64) -> bool {
        self.on = next.then_some(now);
        if next {
            self.aside = true;
        }
        next
    }

    /// `syncInteriorLoad`: every world frame. A transition that ended drops the mark.
    pub fn sync(&mut self, transitioning: bool) {
        if !transitioning {
            self.on = None;
        }
        self.aside = transitioning && self.on.is_some();
    }

    pub fn on(&self) -> bool {
        self.on.is_some()
    }

    /// Whether the full loading screen stands aside for the interior.
    pub fn aside(&self) -> bool {
        self.aside
    }

    /// Draws the ring centred at `(cx, cy)` (the JS: over the hotbar, 108 px up at HUD scale 1) once `APPEAR_MS` has
    /// passed. A dim 2 px ring with its bright top quarter turning.
    pub fn draw(&self, out: &mut Quads, (cx, cy): (f64, f64), now: f64) {
        let Some(at) = self.on else { return };
        if now - at < APPEAR_MS {
            return;
        }
        let turn = ((now - at) / SPIN_MS).fract() * std::f64::consts::TAU;
        let dim = [201.0 / 255.0, 168.0 / 255.0, 90.0 / 255.0, 0.35];
        let lit = [240.0 / 255.0, 226.0 / 255.0, 182.0 / 255.0, 1.0];
        for i in 0..48 {
            let a = i as f64 / 48.0 * std::f64::consts::TAU;
            // the top quarter (border-top-color), turned
            let rel = (a - turn - std::f64::consts::FRAC_PI_4 * 5.0).rem_euclid(std::f64::consts::TAU);
            let ink = if rel < std::f64::consts::FRAC_PI_2 { lit } else { dim };
            fill(out, [cx + 8.0 * a.cos() - 1.0, cy + 8.0 * a.sin() - 1.0, 2.0, 2.0], ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_holds_the_screen_aside_until_the_door_ends() {
        let mut m = InteriorLoad::default();
        m.mark(true, 0.0);
        assert!(m.aside());
        m.sync(true);
        assert!(m.on() && m.aside());
        m.sync(false);
        assert!(!m.on() && !m.aside());
    }
}
