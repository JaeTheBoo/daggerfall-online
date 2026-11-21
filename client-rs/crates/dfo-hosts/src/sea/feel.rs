//! A broadside's feel (src/scenes/naval/navalFeel.js): a ball whistling past my ship, a splash beside her drenching
//! her deck and shaking my view, the side a blow came from (the HUD's flash), a burning wreck's magazine going up a
//! moment after she sinks, and the smoke off my own ship's deck while her hull is low. All of it is shown, none of it
//! decided: the shots' hits and the hull's health come in from the naval law.

use super::V3;

/// A splash within this of my hull drenches her deck (m).
pub const NEAR_SPLASH_M: f64 = 6.0;
/// The view's shake at a splash's nearest.
pub const NEAR_SHAKE: f64 = 0.7;
/// A drench shakes my view only while my feet are this near her hull (m).
pub const DRENCH_FEET_M: f64 = 2.0;
/// The blow's side is shown this long (s).
pub const BLOW_S: f64 = 1.4;
/// A burning ship's magazine goes up this share of the time, this long after she starts to sink (s).
pub const MAGAZINE_CHANCE: f64 = 0.55;
pub const MAGAZINE_DELAY: [f64; 2] = [1.5, 4.5];
/// The magazine's blast shakes a view this near (m), at most this much.
pub const MAGAZINE_SHAKE_M: f64 = 160.0;
pub const MAGAZINE_SHAKE: f64 = 2.4;
/// My ship smokes below this share of her hull, along this share of her length.
pub const MY_SMOKE_FROM: f64 = 0.6;
pub const MY_SMOKE_SPAN: f64 = 0.6;
/// src/systems/naval/navalShots.js NEAR_MISS_M: a ball this near my ship whistles.
pub const NEAR_MISS_M: f64 = 8.0;
/// src/systems/naval/navalSounds.js NAVAL_SFX's keys.
pub const SFX_WHISTLE: &str = "naval:whistle";
pub const SFX_BLAST: &str = "naval:blast";

/// A seed's share for a salt, 0..1: the same on every client.
pub fn seed_share(seed: u32, salt: u32) -> f64 {
    let mut h = (seed ^ salt).wrapping_mul(0x9e3779b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    f64::from(h) / 4294967296.0
}

/// The side of my ship a blow along `dir` came from: bow, stern, starboard or port.
pub fn blow_side(fwd: V3, dir: V3) -> &'static str {
    let fl = dfo_motor::jsmath::hypot2(fwd[0], fwd[2]);
    let fl = if fl == 0.0 { 1.0 } else { fl };
    let f = [fwd[0] / fl, fwd[2] / fl];
    let from = [-dir[0], -dir[2]];
    let ahead = from[0] * f[0] + from[1] * f[1];
    let beam = from[0] * f[1] - from[1] * f[0];
    if ahead.abs() >= beam.abs() {
        if ahead >= 0.0 {
            "bow"
        } else {
            "stern"
        }
    } else if beam >= 0.0 {
        "starboard"
    } else {
        "port"
    }
}

/// When a burning ship's magazine goes up after she starts to sink (s), or None.
pub fn magazine_of(seed: u32) -> Option<f64> {
    if seed_share(seed, 0x6a91) >= MAGAZINE_CHANCE {
        return None;
    }
    Some(MAGAZINE_DELAY[0] + seed_share(seed, 0x2b7) * (MAGAZINE_DELAY[1] - MAGAZINE_DELAY[0]))
}

/// The smoke's line along my ship's deck: her pose (position, rotation) and build (deck, aft, bow).
pub fn deck_line(position: V3, rotation: [f64; 4], deck: f64, aft_z: f64, bow_z: f64) -> (V3, V3) {
    let f = dfo_scene::poi::edit::quat_rotate(rotation, [0.0, 0.0, 1.0]);
    let fl = dfo_motor::jsmath::hypot2(f[0], f[2]);
    let fl = if fl == 0.0 { 1.0 } else { fl };
    let fw = [f[0] / fl, f[2] / fl];
    let y = position[1] + deck + 0.5;
    let at = |z: f64| [position[0] + fw[0] * z * MY_SMOKE_SPAN, y, position[2] + fw[1] * z * MY_SMOKE_SPAN];
    (at(aft_z), at(bow_z))
}

/// What the feel asks of the view, the sound and the sea's effects.
#[derive(Debug, Clone, PartialEq)]
pub enum FeelCue {
    Sound { key: &'static str, at: V3, vol: f64 },
    Shake(f64),
    Drench { at: V3, hull: V3, k: f64 },
    Blast(V3),
}

/// The feel's clock, the last blow and the magazines waiting to go up.
#[derive(Debug, Default)]
pub struct NavalFeel {
    clock: f64,
    last_blow: Option<(&'static str, f64)>,
    magazines: Vec<(u64, f64)>,
}

impl NavalFeel {
    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// A ball went by `gap` metres off my ship at `point` (none of mine: `mine_shot`).
    pub fn passed(&self, mine_shot: bool, point: Option<V3>, gap: f64) -> Option<FeelCue> {
        let point = point.filter(|_| !mine_shot)?;
        let gap = if gap.is_finite() { gap } else { 0.0 };
        let k = (1.0 - gap / NEAR_MISS_M).max(0.0);
        Some(FeelCue::Sound { key: SFX_WHISTLE, at: point, vol: 0.55 + 0.45 * k })
    }

    /// A splash at `point`: `hulls` each of my hulls' centre and its gap to the splash, `feet_gap` my feet's gap to
    /// each. The nearest within NEAR_SPLASH_M drenches her deck; my view shakes when I stand on her.
    pub fn splashed(&self, point: V3, hulls: &[(V3, f64, f64)]) -> Vec<FeelCue> {
        let mut best: Option<&(V3, f64, f64)> = None;
        for h in hulls {
            if h.1 <= NEAR_SPLASH_M && best.is_none_or(|b| h.1 < b.1) {
                best = Some(h);
            }
        }
        let Some(&(c, gap, feet)) = best else { return Vec::new() };
        let k = 1.0 - gap / NEAR_SPLASH_M;
        let mut out = vec![FeelCue::Drench { at: point, hull: c, k }];
        if feet <= DRENCH_FEET_M {
            out.push(FeelCue::Shake(NEAR_SHAKE * (0.4 + 0.6 * k)));
        }
        out
    }

    /// A blow struck my ship: its side shown for BLOW_S.
    pub fn struck(&mut self, fwd: V3, dir: V3) {
        self.last_blow = Some((blow_side(fwd, dir), self.clock));
    }

    /// The side the last blow came from, while it is shown.
    pub fn blow(&self) -> Option<&'static str> {
        self.last_blow.filter(|(_, at)| self.clock - at < BLOW_S).map(|(s, _)| s)
    }

    /// A ship `entry` began to sink, `burning` or not: a burning one's magazine may go up later.
    pub fn sinking(&mut self, entry: u64, seed: u32, burning: bool) {
        if !burning || self.magazines.iter().any(|(e, _)| *e == entry) {
            return;
        }
        if let Some(after) = magazine_of(seed) {
            self.magazines.push((entry, self.clock + after));
        }
    }

    /// One frame: the magazines due go up where their ships are (`pos_of`), shaking a view near `feet`.
    pub fn frame(&mut self, dt: f64, feet: V3, pos_of: impl Fn(u64) -> Option<V3>) -> Vec<FeelCue> {
        self.clock += dt.max(0.0);
        let mut out = Vec::new();
        let clock = self.clock;
        let mut due = Vec::new();
        self.magazines.retain(|&(e, at)| {
            let go = clock >= at;
            if go {
                due.push(e);
            }
            !go
        });
        for e in due {
            let Some(p) = pos_of(e) else { continue };
            out.push(FeelCue::Blast(p));
            out.push(FeelCue::Sound { key: SFX_BLAST, at: p, vol: 1.0 });
            let d = dfo_motor::jsmath::hypot2(p[0] - feet[0], p[2] - feet[2]);
            if d < MAGAZINE_SHAKE_M {
                out.push(FeelCue::Shake(MAGAZINE_SHAKE * (1.0 - d / MAGAZINE_SHAKE_M)));
            }
        }
        out
    }

    /// How thick my fighting ship's smoke is at `hull` (0..1 share), or None above MY_SMOKE_FROM.
    pub fn smoke(hull: f64, fighting: bool) -> Option<f64> {
        let k = (MY_SMOKE_FROM - hull) / MY_SMOKE_FROM;
        (k > 0.0 && fighting).then(|| k.min(1.0))
    }

    pub fn clear(&mut self) {
        self.last_blow = None;
        self.magazines.clear();
    }
}
