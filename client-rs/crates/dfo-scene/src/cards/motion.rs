//! src/world/card/cardMotion.js: how a card and a chip move on the cloth. A dealt card flies, lands, slides to rest and spins down; a
//! card turns over on its edge or its middle; chips stand in columns and slide between places; the deck is gathered and
//! riffled. Every motion is a pure function of the clock.

use crate::makers::js::{cos, hypot, sin, PI};

pub const CARD_W: f64 = 0.063;
pub const CARD_L: f64 = 0.088;
pub const CARD_T: f64 = 0.001;
pub const DEAL_LIFT: f64 = 0.18;
pub const FLIGHT_SPEED: f64 = 2.4;
pub const FLIGHT_MIN_S: f64 = 0.18;
pub const ARC_HEIGHT: f64 = 0.06;
pub const SLIDE_DECEL: f64 = 3.2;
pub const SLIDE_MIN: f64 = 0.02;
pub const SLIDE_SPREAD: f64 = 0.05;
pub const SPIN_MAX: f64 = 3.5;
pub const REST_JITTER: f64 = 0.008;
pub const YAW_JITTER: f64 = 0.12;
pub const FLIP_S: f64 = 0.32;
pub const DEAL_STAGGER: f64 = 0.11;
pub const THROW_LAND_S: f64 = 0.7;
pub const CHIP_R: f64 = 0.0195;
pub const CHIP_T: f64 = 0.0033;
pub const CHIP_STACK_MAX: u32 = 20;
pub const PUSH_S: f64 = 0.45;
pub const SCOOP_LIFT: f64 = 0.03;
pub const CHIP_VALUES: [u32; 5] = [500, 100, 25, 5, 1];
pub const GATHER_S: f64 = 0.8;
pub const GATHER_LIFT: f64 = 0.02;
pub const DECK_PLATES: usize = 16;
pub const DECK_CARDS: usize = 52;
pub const RIFFLE_S: f64 = 0.8;
pub const RIFFLE_HALF: usize = 8;
pub const RIFFLE_PART: f64 = 0.05;

pub type V3 = [f64; 3];

/// hashSeed: FNV-1a over the integers (each taken as the JS's `(x | 0) >>> 0`), folded.
pub fn hash_seed(xs: &[i64]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &x in xs {
        h ^= x as u32;
        h = h.wrapping_mul(0x01000193);
        h ^= h >> 15;
    }
    h
}

/// seedUnits: `n` uniforms in [0, 1) from `seed` (mulberry32).
pub fn seed_units(seed: u32, n: usize) -> Vec<f64> {
    let mut r = crate::makers::paint::rng(seed);
    (0..n).map(|_| r()).collect()
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub(crate) fn smooth(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// A card's pose: where it is, its yaw and roll (PI face down), whether it moves, and whether it is still in the
/// dealer's hand (not drawn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pos: V3,
    pub yaw: f64,
    pub roll: f64,
    pub moving: bool,
    pub held: bool,
}

/// dealMotion's input. `from_yaw` set means the card lies at `from` already (a fold slid from the cloth).
#[derive(Clone, Copy, Debug)]
pub struct Deal {
    pub from: V3,
    pub to: V3,
    pub yaw: f64,
    pub roll: f64,
    pub t0: f64,
    pub seed: u32,
    pub from_yaw: Option<f64>,
    pub from_roll: f64,
}

/// dealMotion: a card thrown from `from` to land short of `to` and slide to rest there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DealMotion {
    pub t0: f64,
    pub land: f64,
    pub t1: f64,
    pub rest: V3,
    from: V3,
    roll: f64,
    from_yaw: Option<f64>,
    from_roll: f64,
    land_at: V3,
    dir: [f64; 2],
    flight: f64,
    v0: f64,
    spin: f64,
    yaw_rest: f64,
}

pub fn deal_motion(d: Deal) -> DealMotion {
    let j = seed_units(d.seed, 3);
    let (jx, jz, js) = (j[0], j[1], j[2]);
    let rest = [d.to[0] + (jx - 0.5) * 2.0 * REST_JITTER, d.to[1], d.to[2] + (jz - 0.5) * 2.0 * REST_JITTER];
    let (dx, dz) = (rest[0] - d.from[0], rest[2] - d.from[2]);
    let h = hypot(&[dx, dz]);
    let dist = if h == 0.0 || h.is_nan() { 1e-6 } else { h };
    let dir = [dx / dist, dz / dist];
    let slide = (dist * 0.5).min(SLIDE_MIN + js * SLIDE_SPREAD);
    let land_at = [rest[0] - dir[0] * slide, rest[1], rest[2] - dir[1] * slide];
    let flight = FLIGHT_MIN_S.max((dist - slide) / FLIGHT_SPEED);
    let v0 = (2.0 * SLIDE_DECEL * slide).sqrt();
    let slide_s = v0 / SLIDE_DECEL;
    let land = d.t0 + flight;
    DealMotion {
        t0: d.t0,
        land,
        t1: land + slide_s,
        rest,
        from: d.from,
        roll: d.roll,
        from_yaw: d.from_yaw,
        from_roll: d.from_roll,
        land_at,
        dir,
        flight,
        v0,
        spin: (js - 0.5) * 2.0 * SPIN_MAX,
        yaw_rest: d.yaw + (jx - jz) * YAW_JITTER,
    }
}

impl DealMotion {
    fn spin_left(&self, v: f64) -> f64 {
        self.spin * 0.25 * if self.v0 > 0.0 { v / self.v0 } else { 0.0 }
    }

    pub fn at(&self, t: f64) -> Pose {
        let (from, land) = (self.from, self.land_at);
        if t <= self.t0 {
            return match self.from_yaw {
                Some(y) => Pose { pos: from, yaw: y, roll: self.from_roll, moving: false, held: false },
                None => Pose { pos: from, yaw: self.yaw_rest + self.spin, roll: self.roll, moving: false, held: true },
            };
        }
        if t < self.land {
            let u = (t - self.t0) / self.flight;
            let y = lerp(from[1], land[1], u) + ARC_HEIGHT * 4.0 * u * (1.0 - u);
            let turn = match self.from_yaw {
                Some(fy) => lerp(fy, self.yaw_rest + self.spin_left(self.v0), u),
                None => self.yaw_rest + self.spin * (1.0 - u) + self.spin_left(self.v0),
            };
            return Pose {
                pos: [lerp(from[0], land[0], u), y, lerp(from[2], land[2], u)],
                yaw: turn,
                roll: lerp(self.from_roll, self.roll, smooth(u)),
                moving: true,
                held: false,
            };
        }
        if t < self.t1 {
            let s = t - self.land;
            let v = self.v0 - SLIDE_DECEL * s;
            let d = self.v0 * s - 0.5 * SLIDE_DECEL * s * s;
            return Pose {
                pos: [land[0] + self.dir[0] * d, self.rest[1], land[2] + self.dir[1] * d],
                yaw: self.yaw_rest + self.spin_left(v),
                roll: self.roll,
                moving: true,
                held: false,
            };
        }
        Pose { pos: self.rest, yaw: self.yaw_rest, roll: self.roll, moving: false, held: false }
    }
}

/// flipMotion: a card turned over where it lies, about its edge (rolling across `across_yaw`'s right) or its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlipMotion {
    pub t0: f64,
    pub t1: f64,
    pos: V3,
    yaw: f64,
    from_roll: f64,
    edge: bool,
    across_yaw: f64,
}

pub fn flip_motion(pos: V3, yaw: f64, from_roll: f64, t0: f64, edge: bool, across_yaw: f64) -> FlipMotion {
    FlipMotion { t0, t1: t0 + FLIP_S, pos, yaw, from_roll, edge, across_yaw }
}

impl FlipMotion {
    pub fn at(&self, t: f64) -> Pose {
        let u = smooth((t - self.t0) / FLIP_S);
        let a = u * PI;
        let r = [cos(self.across_yaw), 0.0 - sin(self.across_yaw)];
        let lift = (CARD_W / 2.0) * sin(a);
        let across = if self.edge { (CARD_W / 2.0) * (1.0 - cos(a)) } else { 0.0 };
        let p = self.pos;
        Pose {
            pos: [p[0] + r[0] * across, p[1] + lift, p[2] + r[1] * across],
            yaw: self.yaw,
            roll: if self.edge { self.from_roll - a } else { self.from_roll + a },
            moving: u > 0.0 && u < 1.0,
            held: false,
        }
    }
}

/// flipShift: where a card turned over its edge must be thrown to come to rest on `to`.
pub fn flip_shift(to: V3, yaw: f64) -> V3 {
    [to[0] - cos(yaw) * CARD_W, to[1], to[2] + sin(yaw) * CARD_W]
}

/// chipStacks: an amount as (value, count), the largest chips first.
pub fn chip_stacks(amount: f64) -> Vec<(u32, u32)> {
    let a = amount.floor();
    let mut left = if a.is_nan() { 0.0 } else { a.max(0.0) };
    let mut out = Vec::new();
    for value in CHIP_VALUES {
        let count = (left / value as f64).floor();
        if count != 0.0 {
            out.push((value, count as u32));
            left -= count * value as f64;
        }
    }
    out
}

/// A chip on the cloth: its value and centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chip {
    pub value: u32,
    pub pos: V3,
}

/// chipDiscs: an amount's chips in columns of at most CHIP_STACK_MAX, across `yaw`'s right - centred on `at`, or
/// (`outward`) starting there.
pub fn chip_discs(amount: f64, at: V3, yaw: f64, outward: bool) -> Vec<Chip> {
    let r = [cos(yaw), 0.0 - sin(yaw)];
    let mut columns = Vec::new();
    for (value, count) in chip_stacks(amount) {
        let mut left = count as i64;
        while left > 0 {
            columns.push((value, left.min(CHIP_STACK_MAX as i64)));
            left -= CHIP_STACK_MAX as i64;
        }
    }
    let mut out = Vec::new();
    let n = columns.len() as f64;
    for (i, &(value, count)) in columns.iter().enumerate() {
        let i = i as f64;
        let off = (if outward { i } else { i - (n - 1.0) / 2.0 }) * CHIP_R * 2.15;
        for k in 0..count {
            out.push(Chip { value, pos: [at[0] + r[0] * off, at[1] + CHIP_T * (k as f64 + 0.5), at[2] + r[1] * off] });
        }
    }
    out
}

/// pushAt: a pile slid from `from` to `to` over PUSH_S, lifted `lift` at its middle.
pub fn push_at(from: V3, to: V3, t0: f64, t: f64, lift: f64) -> V3 {
    let u = smooth((t - t0) / PUSH_S);
    [lerp(from[0], to[0], u), lerp(from[1], to[1], u) + lift * 4.0 * u * (1.0 - u), lerp(from[2], to[2], u)]
}

/// gatherMotion: a card slid face down from where it is to the deck at `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GatherMotion {
    pub t0: f64,
    pub t1: f64,
    pub rest: V3,
    from_pos: V3,
    from_yaw: f64,
    from_roll: f64,
    yaw: f64,
}

pub fn gather_motion(from: &Pose, to: V3, yaw: f64, t0: f64) -> GatherMotion {
    GatherMotion { t0, t1: t0 + GATHER_S, rest: to, from_pos: from.pos, from_yaw: from.yaw, from_roll: from.roll, yaw }
}

impl GatherMotion {
    pub fn at(&self, t: f64) -> Pose {
        let u = smooth((t - self.t0) / GATHER_S);
        let (f, to) = (self.from_pos, self.rest);
        Pose {
            pos: [lerp(f[0], to[0], u), lerp(f[1], to[1], u) + GATHER_LIFT * 4.0 * u * (1.0 - u), lerp(f[2], to[2], u)],
            yaw: lerp(self.from_yaw, self.yaw, u),
            roll: lerp(self.from_roll, PI, u),
            moving: t < self.t1,
            held: false,
        }
    }
}

/// riffleAt: the deck's 16 plates at `t` while the dealer riffles it (none outside the riffle): `(pos, yaw, roll)`.
pub fn riffle_at(t: f64, t0: f64, at: V3, yaw: f64) -> Vec<(V3, f64, f64)> {
    let u = (t - t0) / RIFFLE_S;
    if !(0.0..1.0).contains(&u) {
        return Vec::new();
    }
    let r = [cos(yaw), 0.0 - sin(yaw)];
    let n = RIFFLE_HALF * 2;
    let part = smooth((u / 0.25).min(1.0)) * (1.0 - smooth((u - 0.8) / 0.2));
    (0..n)
        .map(|k| {
            let side = if k % 2 == 1 { 1.0 } else { -1.0 };
            let fall = 0.25 + 0.55 * (k as f64 / n as f64);
            let fallen = smooth((u - fall) / 0.06);
            let off = side * RIFFLE_PART * part * (1.0 - fallen);
            let layer = if fallen > 0.5 { k } else { RIFFLE_HALF + k / 2 } as f64;
            (
                [
                    at[0] + r[0] * off,
                    at[1] + CARD_T * (0.5 + layer) + 0.012 * (1.0 - fallen) * part,
                    at[2] + r[1] * off,
                ],
                yaw,
                PI + side * 0.35 * part * (1.0 - fallen),
            )
        })
        .collect()
}

/// A card's motion of any kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Deal(DealMotion),
    Flip(FlipMotion),
    Gather(GatherMotion),
}

impl Motion {
    pub fn t0(&self) -> f64 {
        match self {
            Motion::Deal(m) => m.t0,
            Motion::Flip(m) => m.t0,
            Motion::Gather(m) => m.t0,
        }
    }
    pub fn t1(&self) -> f64 {
        match self {
            Motion::Deal(m) => m.t1,
            Motion::Flip(m) => m.t1,
            Motion::Gather(m) => m.t1,
        }
    }
    pub fn at(&self, t: f64) -> Pose {
        match self {
            Motion::Deal(m) => m.at(t),
            Motion::Flip(m) => m.at(t),
            Motion::Gather(m) => m.at(t),
        }
    }
}
