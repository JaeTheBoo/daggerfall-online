//! Classic Daggerfall's random stream (src/formats/dfRandom.js, DFU's DFRandom.cs), and the faction draws that use
//! it. The JS keeps one module-wide stream; here the caller owns it, so whoever shares the JS stream passes the
//! same `DfRandom`.

/// The DFRandom state. Only the low 32 bits of DFU's ulong are ever observable, so a u32 is exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DfRandom {
    /// `next`: the state, `getSeed()`/`setSeed()` in the JS.
    pub seed: u32,
}

impl Default for DfRandom {
    /// The JS module starts at `next = 1`.
    fn default() -> Self {
        DfRandom { seed: 1 }
    }
}

impl DfRandom {
    /// `srand(seed)`: a negative int wraps through uint.
    pub fn srand(&mut self, seed: i64) {
        self.seed = seed as u32;
    }

    /// `bumpSeed(delta)`: `DFRandom.Seed += delta`, wrapping.
    pub fn bump_seed(&mut self, delta: i32) {
        self.seed = self.seed.wrapping_add(delta as u32);
    }

    /// `rand()`: the next value in 0..=0x7FFF.
    pub fn rand(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.seed >> 16) & 0x7fff
    }

    /// `randomRangeInclusive(min, max)`, the verbatim modulo form. An empty span reads NaN, as `x % 0` does in JS.
    pub fn random_range_inclusive(&mut self, min: f64, max: f64) -> f64 {
        (f64::from(self.rand()) % (max - min + 1.0)) + min
    }

    /// `randomRange(min, max)`: exclusive upper bound.
    pub fn random_range(&mut self, min: f64, max: f64) -> f64 {
        (f64::from(self.rand()) % (max - min)) + min
    }
}

/// A new ruler's draws (`setNewRulerData`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerDraws {
    /// `rulerPowerBonus`: 20..=70.
    pub power_bonus: f64,
    /// `rulerNameSeed`.
    pub name_seed: u32,
}

/// `setNewRulerData(dict, id)`'s three draws, in DFU's order: the power bonus, then the name seed's high half,
/// then its low half.
pub fn new_ruler_draws(r: &mut DfRandom) -> RulerDraws {
    let power_bonus = r.random_range_inclusive(0.0, 50.0) + 20.0;
    let high = r.rand() << 16;
    RulerDraws {
        power_bonus,
        name_seed: r.rand() | high,
    }
}
