//! The bow's accuracy circle and its fast-shot stacks (`src/combat/bowBloom.js`). The JS keeps these in module
//! globals; here they are one `BowBloom` the caller owns.

use dfo_motor::jsmath;
use std::f64::consts::PI;

/// `BOW_BLOOM`: degrees a shot adds, the widest the circle grows, degrees a second it shrinks.
pub const BOW_BLOOM_STEP: f64 = 2.0;
/// `BOW_BLOOM.most`.
pub const BOW_BLOOM_MOST: f64 = 8.0;
/// `BOW_BLOOM.settle`.
pub const BOW_BLOOM_SETTLE: f64 = 3.0;

/// `BOW_FAST.cut`: per cent a stack takes off a shot's damage.
pub const BOW_FAST_CUT: f64 = 20.0;
/// `BOW_FAST.most`: the most stacks.
pub const BOW_FAST_MOST: f64 = 4.0;
/// `BOW_FAST.within`: a shot this soon after the last adds a stack, seconds.
pub const BOW_FAST_WITHIN: f64 = 1.0;

/// A kind of bow: how soon a shot is fast, how quickly the circle closes, and the shot's pull.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowKind {
    /// A shot within this many seconds of the last adds a stack.
    pub within: f64,
    /// Degrees a second the circle closes.
    pub settle: f64,
    /// The damage multiplier.
    pub pull: f64,
}

/// The Short Bow's (template 129).
pub const SHORT_BOW: BowKind = BowKind { within: 0.75, settle: 4.0, pull: 1.0 };
/// The Long Bow's (template 130).
pub const LONG_BOW: BowKind = BowKind { within: 1.25, settle: 3.0, pull: 1.5 };
/// Any other bow's (`BOW_PLAIN`).
pub const BOW_PLAIN: BowKind = BowKind { within: BOW_FAST_WITHIN, settle: BOW_BLOOM_SETTLE, pull: 1.0 };

/// `bowKindOf`: by the bow's template index (None for no weapon).
pub fn bow_kind_of(template_index: Option<i64>) -> BowKind {
    match template_index {
        Some(129) => SHORT_BOW,
        Some(130) => LONG_BOW,
        _ => BOW_PLAIN,
    }
}

/// `bowFastStacks`: the stacks of a shot loosed `since` seconds after one that carried `stacks`.
pub fn bow_fast_stacks(stacks: f64, since: f64, kind: Option<&BowKind>) -> f64 {
    if since < kind.map_or(BOW_FAST_WITHIN, |k| k.within) {
        jsmath::min(BOW_FAST_MOST, stacks + 1.0)
    } else {
        0.0
    }
}

/// `bowFastDamage`: `dmg` after a shaft's stacks (`fast`) and pull, at least 1 where it was over 0. The shaft's
/// fields are given as the JS reads them: `fast` any number (NaN for none), `pull` any number (NaN for none).
pub fn bow_fast_damage(fast: f64, pull: f64, dmg: f64) -> f64 {
    let t = if fast.is_nan() { 0.0 } else { fast.trunc() };
    let k = jsmath::max(0.0, jsmath::min(BOW_FAST_MOST, t));
    let pull = if pull > 0.0 { pull } else { 1.0 };
    if (k > 0.0 || pull != 1.0) && dmg > 0.0 {
        jsmath::max(1.0, js_round((dmg * pull * (100.0 - BOW_FAST_CUT * k)) / 100.0))
    } else {
        dmg
    }
}

fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// What a shot from a bow carries: its stacks and its bow's pull (`bowShotStamp`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotStamp {
    /// The fast-shot stacks.
    pub fast: f64,
    /// The bow's pull.
    pub pull: f64,
}

/// The bow's circle and stacks, one per player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowBloom {
    /// The circle's radius at `at`, degrees.
    pub deg: f64,
    /// When it was last widened, seconds.
    pub at: f64,
    /// How fast it closes now, degrees a second.
    pub settle: f64,
    /// The last shot's stacks.
    pub stacks: f64,
    /// When the last shot was loosed (-Infinity before any).
    pub last: f64,
}

impl Default for BowBloom {
    fn default() -> Self {
        BowBloom { deg: 0.0, at: 0.0, settle: BOW_BLOOM_SETTLE, stacks: 0.0, last: f64::NEG_INFINITY }
    }
}

impl BowBloom {
    /// `bowBloomNow`: the circle's radius at `now`, degrees.
    pub fn now(&self, now: f64) -> f64 {
        jsmath::max(0.0, self.deg - self.settle * jsmath::max(0.0, now - self.at))
    }

    /// `bowBloomShot`: where a shot along unit `dir` flies inside the circle, and the circle widened. `rand` gives
    /// the two rolls in order (the radius, then the turn).
    pub fn shot(&mut self, dir: [f64; 3], now: f64, rand: &mut dyn FnMut() -> f64, kind: Option<&BowKind>) -> [f64; 3] {
        let r = self.now(now);
        self.deg = jsmath::min(BOW_BLOOM_MOST, r + BOW_BLOOM_STEP);
        self.at = now;
        self.settle = kind.map_or(BOW_BLOOM_SETTLE, |k| k.settle);
        if r.is_nan() || r <= 0.0 {
            return dir;
        }
        let off = (r * rand().sqrt() * PI) / 180.0;
        let turn = rand() * 2.0 * PI;
        let up = if dir[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let u = norm(cross(dir, up));
        let v = cross(dir, u);
        let s = jsmath::sin(off);
        let c = jsmath::cos(off);
        let a = jsmath::cos(turn) * s;
        let b = jsmath::sin(turn) * s;
        norm([dir[0] * c + u[0] * a + v[0] * b, dir[1] * c + u[1] * a + v[1] * b, dir[2] * c + u[2] * a + v[2] * b])
    }

    /// `bowFastShot`: a shot loosed at `now` from a bow of `kind`; answers its stacks.
    pub fn fast_shot(&mut self, now: f64, kind: Option<&BowKind>) -> f64 {
        self.stacks = bow_fast_stacks(self.stacks, now - self.last, kind);
        self.last = now;
        self.stacks
    }

    /// `bowShotStamp`: what a shot from a bow of template `template_index` carries, loosed at `now`.
    pub fn shot_stamp(&mut self, template_index: Option<i64>, now: f64) -> ShotStamp {
        let kind = bow_kind_of(template_index);
        ShotStamp { fast: self.fast_shot(now, Some(&kind)), pull: kind.pull }
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = jsmath::hypot3(a[0], a[1], a[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
