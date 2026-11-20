//! A sea fight's smoke and spray (systems/naval/navalEffects.js): gun smoke that rides the wind, muzzle flashes,
//! splashes and their spouts and foam, splinters, canvas scraps, embers, a battery's glints, planks afloat, a battered
//! hull's smolder and a sinking one's boil, each load's own picture, all held under a particle budget. Particles as
//! numbers: [`NavalFx::draw_list`] is what the pass draws. The random source is the caller's, so a seed replays.

// 6.28 is the JS's own spin range, not TAU: the random rotations must match it.
#![allow(clippy::approx_constant)]

use dfo_mw::jsmath::{hypot, js_round, v8math};

/// navalEffects.js PARTICLE_BUDGET.
pub const PARTICLE_BUDGET: usize = 900;
pub const TIMBER_LIFE: f64 = 18.0;
pub const SMOLDER_RATE: f64 = 3.0;
/// SPOUT_UP: a heavy ball's spout and a light one's.
pub const SPOUT_UP: (f64, f64) = (14.0, 10.0);
pub const DRENCH_N: f64 = 16.0;
pub const BOIL_RATE: f64 = 14.0;
pub const SPATTER_M: f64 = 3.0;
/// The air's speed a unit of Come Sail Away's wind strength (m/s).
pub const WIND_MPS: f64 = 4.0;
pub const GUN_SMOKE_LIFE: [f64; 2] = [9.0, 14.0];
pub const GUN_SMOKE_SWELL: [f64; 2] = [6.0, 10.0];
const G: f64 = 9.81;

type V3 = [f64; 3];

/// A particle's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Smoke,
    Flash,
    Spray,
    Foam,
    Debris,
    Ember,
    Glint,
    Shred,
    Timber,
}

impl Kind {
    /// EVICT_RANK: what goes first past the budget.
    pub fn evict_rank(self) -> usize {
        match self {
            Kind::Spray | Kind::Foam | Kind::Glint => 0,
            Kind::Debris | Kind::Shred | Kind::Ember => 1,
            Kind::Flash | Kind::Timber => 2,
            Kind::Smoke => 3,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Smoke => "smoke",
            Kind::Flash => "flash",
            Kind::Spray => "spray",
            Kind::Foam => "foam",
            Kind::Debris => "debris",
            Kind::Ember => "ember",
            Kind::Glint => "glint",
            Kind::Shred => "shred",
            Kind::Timber => "timber",
        }
    }
}

/// The load a gun fires (SHOT-KINDS); None is round shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    Grape,
    Chain,
    Heated,
}

#[derive(Clone, Debug)]
struct Part {
    kind: Kind,
    pos: V3,
    vel: V3,
    age: f64,
    life: f64,
    size0: f64,
    size1: f64,
    drag: f64,
    lift: f64,
    gravity: f64,
    color: V3,
    alpha: f64,
    rot: f64,
    spin: f64,
    add: bool,
    flat: bool,
    solid: bool,
    aspect: f64,
}

impl Part {
    fn new(kind: Kind, pos: V3, vel: V3, life: f64) -> Self {
        Part {
            kind,
            pos,
            vel,
            age: 0.0,
            life,
            size0: 0.0,
            size1: 0.0,
            drag: 0.0,
            lift: 0.0,
            gravity: 0.0,
            color: [0.0; 3],
            alpha: 0.0,
            rot: 0.0,
            spin: 0.0,
            add: false,
            flat: false,
            solid: false,
            aspect: 1.0,
        }
    }
}

/// One particle as the pass draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub pos: V3,
    pub size: f64,
    pub color: [f64; 4],
    pub rot: f64,
    /// Additive (else alpha-blended).
    pub add: bool,
    /// Laid flat on the sea.
    pub flat: bool,
    pub solid: bool,
    pub kind: Kind,
    pub aspect: f64,
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.clamp(lo, hi)
}
/// Math.max(1, Number(scale) || 1).
fn at_least_one(scale: f64) -> f64 {
    let s = if scale == 0.0 || scale.is_nan() { 1.0 } else { scale };
    s.max(1.0)
}
fn unit(d: V3) -> V3 {
    let l = hypot(&d);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [d[0] / l, d[1] / l, d[2] / l]
}

/// createNavalEffects: the field, its random source and the wind (where the air blows to, Come Sail Away's units).
pub struct NavalFx<R: FnMut() -> f64, W: Fn() -> V3> {
    parts: Vec<Part>,
    random: R,
    wind: W,
}

impl<R: FnMut() -> f64, W: Fn() -> V3> NavalFx<R, W> {
    pub fn new(random: R, wind: W) -> Self {
        NavalFx { parts: Vec::new(), random, wind }
    }
    fn r(&mut self) -> f64 {
        (self.random)()
    }
    fn j(&mut self, s: f64) -> f64 {
        (self.r() - 0.5) * 2.0 * s
    }

    /// A puff of gun smoke along `dir` (unit); `hang` a broadside's own, else a hit's short puff.
    pub fn smoke(&mut self, pos: V3, dir: V3, scale: f64, n: usize, hang: bool) {
        for _ in 0..n {
            let out = 1.5 + self.r() * 5.5;
            let life = if hang {
                GUN_SMOKE_LIFE[0] + self.r() * (GUN_SMOKE_LIFE[1] - GUN_SMOKE_LIFE[0])
            } else {
                4.0 + self.r() * 4.5
            };
            let swell = if hang {
                GUN_SMOKE_SWELL[0] + self.r() * (GUN_SMOKE_SWELL[1] - GUN_SMOKE_SWELL[0])
            } else {
                5.0 + self.r() * 3.0
            };
            let p = [pos[0] + self.j(0.4), pos[1] + self.j(0.3), pos[2] + self.j(0.4)];
            let v = [
                dir[0] * out * scale + self.j(0.6),
                dir[1] * out * 0.4 + 0.25 + self.r() * 0.4,
                dir[2] * out * scale + self.j(0.6),
            ];
            let color = [0.78 + self.j(0.05), 0.77 + self.j(0.05), 0.74 + self.j(0.05)];
            let rot = self.r() * 6.28;
            let spin = self.j(0.25);
            self.parts.push(Part {
                size0: 1.1 * scale,
                size1: swell * scale,
                drag: 1.4,
                lift: 0.18,
                color,
                alpha: 0.62,
                rot,
                spin,
                ..Part::new(Kind::Smoke, p, v, life)
            });
        }
    }

    /// A muzzle's flash.
    pub fn flash(&mut self, pos: V3, dir: V3, scale: f64) {
        let rot = self.r() * 6.28;
        self.parts.push(Part {
            size0: 2.2 * scale,
            size1: 3.1 * scale,
            color: [1.0, 0.78, 0.42],
            alpha: 1.0,
            rot,
            add: true,
            ..Part::new(Kind::Flash, pos, [0.0; 3], 0.11)
        });
        let p = [pos[0] + dir[0] * 1.3 * scale, pos[1] + dir[1] * 1.3 * scale, pos[2] + dir[2] * 1.3 * scale];
        let rot = self.r() * 6.28;
        self.parts.push(Part {
            size0: 1.6 * scale,
            size1: 2.4 * scale,
            color: [1.0, 0.6, 0.25],
            alpha: 0.9,
            rot,
            add: true,
            ..Part::new(Kind::Flash, p, [dir[0] * 6.0, dir[1] * 6.0, dir[2] * 6.0], 0.08)
        });
    }

    /// A muzzle: its flash, and its smoke down the shot.
    pub fn muzzle(&mut self, pos: V3, dir: V3, scale: f64) {
        let d = unit(dir);
        self.flash(pos, d, scale);
        self.smoke(pos, d, scale, js_round(5.0 + 3.0 * scale) as usize, true);
    }

    #[allow(clippy::too_many_arguments)]
    fn spray(&mut self, pos: V3, vel: V3, life: f64, size: (f64, f64), drag: f64, color: V3, alpha: f64) -> Part {
        let rot = self.r() * 6.28;
        let spin = self.j(1.0);
        Part {
            size0: size.0,
            size1: size.1,
            drag,
            gravity: G,
            color,
            alpha,
            rot,
            spin,
            ..Part::new(Kind::Spray, pos, vel, life)
        }
    }
    fn foam(&mut self, pos: V3, life: f64, size: (f64, f64), color: V3, alpha: f64) -> Part {
        let rot = self.r() * 6.28;
        Part {
            size0: size.0,
            size1: size.1,
            color,
            alpha,
            rot,
            flat: true,
            ..Part::new(Kind::Foam, pos, [0.0; 3], life)
        }
    }

    /// A ball into the sea: a column of spray and a ring of foam; `scale` grows it for an eye far off.
    pub fn splash(&mut self, pos: V3, big: bool, scale: f64) {
        let k = at_least_one(scale);
        let q = k.sqrt();
        let n = js_round((if big { 22.0 } else { 12.0 }) * (0.5 + 0.5 * k)) as usize;
        let up = (if big { 9.0 } else { 6.5 }) * q;
        for _ in 0..n {
            let a = self.r() * 6.28;
            let s = self.r() * (if big { 2.2 } else { 1.4 }) * q;
            let p = [pos[0] + self.j(0.3), pos[1] + 0.05, pos[2] + self.j(0.3)];
            let v = [v8math::sin(a) * s, up * (0.55 + self.r() * 0.6), v8math::cos(a) * s];
            let life = 0.9 + self.r() * 0.8;
            let size = if big { (0.9 * k, 1.8 * k) } else { (0.6 * k, 1.2 * k) };
            let part = self.spray(p, v, life, size, 0.4, [0.9, 0.95, 1.0], 0.8);
            self.parts.push(part);
        }
        let size = if big { (1.6 * k, 9.0 * k) } else { (k, 5.5 * k) };
        let part =
            self.foam([pos[0], pos[1] + 0.04, pos[2]], if big { 3.2 } else { 2.4 }, size, [0.92, 0.96, 1.0], 0.7);
        self.parts.push(part);
    }

    /// The spout over a ball's fall.
    pub fn spout(&mut self, pos: V3, big: bool, scale: f64) {
        let k = at_least_one(scale);
        for _ in 0..(if big { 6 } else { 4 }) {
            let p = [pos[0] + self.j(0.15), pos[1] + 0.1, pos[2] + self.j(0.15)];
            let vx = self.j(0.35);
            let vy = (if big { SPOUT_UP.0 } else { SPOUT_UP.1 }) * k.sqrt() * (0.8 + self.r() * 0.3);
            let vz = self.j(0.35);
            let life = 1.6 + self.r() * 0.6;
            let rot = self.r() * 6.28;
            let spin = self.j(0.6);
            let size = if big { (k, 1.7 * k) } else { (0.7 * k, 1.2 * k) };
            self.parts.push(Part {
                size0: size.0,
                size1: size.1,
                drag: 0.2,
                gravity: G,
                color: [0.94, 0.97, 1.0],
                alpha: 0.85,
                rot,
                spin,
                ..Part::new(Kind::Spray, p, [vx, vy, vz], life)
            });
        }
    }

    /// A ball's fall beside a ship thrown over her rail toward `toward`; `k` how near (1 alongside).
    pub fn drench(&mut self, pos: V3, toward: V3, k: f64) {
        let (dx, dz) = (toward[0] - pos[0], toward[2] - pos[2]);
        let l = hypot(&[dx, dz]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        let w = clamp(k, 0.0, 1.0);
        let n = js_round(DRENCH_N * (0.5 + 0.5 * w)) as usize;
        for _ in 0..n {
            let s = (2.5 + self.r() * 3.0) * (0.6 + 0.4 * w);
            let p = [pos[0] + self.j(0.6), pos[1] + 0.2, pos[2] + self.j(0.6)];
            let vx = (dx / l) * s + self.j(0.8);
            let vy = 6.0 + self.r() * 4.0;
            let vz = (dz / l) * s + self.j(0.8);
            let life = 1.3 + self.r() * 0.6;
            let part = self.spray(p, [vx, vy, vz], life, (0.8, 1.6), 0.3, [0.9, 0.95, 1.0], 0.8);
            self.parts.push(part);
        }
    }

    /// A ball into a hull: splinters along the shot, a puff, a small flash; `scale` grows the burst for an eye far
    /// off.
    pub fn hit(&mut self, pos: V3, dir: V3, heavy: bool, scale: f64) {
        let k = at_least_one(scale);
        let l = hypot(&[dir[0], dir[2]]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        let d = [dir[0] / l, 0.0, dir[2] / l];
        let n = js_round((if heavy { 16.0 } else { 10.0 }) * (0.5 + 0.5 * k)) as usize;
        for _ in 0..n {
            let s = (3.0 + self.r() * 7.0) * k.sqrt();
            let vx = d[0] * s + self.j(3.0);
            let vy = (2.0 + self.r() * 5.0) * k.sqrt();
            let vz = d[2] * s + self.j(3.0);
            let life = 1.2 + self.r() * 1.2;
            let size0 = (0.18 + self.r() * 0.22) * k;
            let color = [0.36 + self.j(0.06), 0.25 + self.j(0.04), 0.15];
            let rot = self.r() * 6.28;
            let spin = self.j(12.0);
            self.parts.push(Part {
                size0,
                size1: 0.18 * k,
                drag: 0.2,
                gravity: G,
                color,
                alpha: 1.0,
                rot,
                spin,
                solid: true,
                ..Part::new(Kind::Debris, pos, [vx, vy, vz], life)
            });
        }
        self.smoke(
            pos,
            [d[0] * 0.3, 0.5, d[2] * 0.3],
            (if heavy { 0.8 } else { 0.55 }) * k,
            if heavy { 5 } else { 3 },
            false,
        );
        let rot = self.r() * 6.28;
        self.parts.push(Part {
            size0: 1.2 * k,
            size1: 1.8 * k,
            color: [1.0, 0.7, 0.35],
            alpha: 0.8,
            rot,
            add: true,
            ..Part::new(Kind::Flash, pos, [0.0; 3], 0.08 * (0.5 + 0.5 * k))
        });
    }

    /// A fire barrel's or a magazine's burst: a fireball, a column of smoke, splinters, a big splash.
    pub fn blast(&mut self, pos: V3) {
        for _ in 0..10 {
            let p = [pos[0] + self.j(1.5), pos[1] + self.r() * 2.0, pos[2] + self.j(1.5)];
            let v = [self.j(3.0), 2.0 + self.r() * 4.0, self.j(3.0)];
            let life = 0.35 + self.r() * 0.35;
            let size0 = 3.0 + self.r() * 2.0;
            let size1 = 6.0 + self.r() * 3.0;
            let color = [1.0, 0.55 + self.r() * 0.2, 0.2];
            let rot = self.r() * 6.28;
            let spin = self.j(1.0);
            self.parts.push(Part {
                size0,
                size1,
                drag: 1.5,
                color,
                alpha: 1.0,
                rot,
                spin,
                add: true,
                ..Part::new(Kind::Flash, p, v, life)
            });
        }
        self.smoke(pos, [0.0, 1.0, 0.0], 1.6, 12, false);
        let d = [self.j(1.0), 0.0, self.j(1.0)];
        self.hit(pos, d, true, 1.0);
        self.splash(pos, true, 1.0);
    }

    /// A burning ship's breath at a fire, each frame: embers up, now and then a gout of smoke.
    pub fn burn(&mut self, pos: V3, dt: f64) {
        let k = clamp(dt, 0.0, 0.1);
        if self.r() < 14.0 * k {
            let p = [pos[0] + self.j(0.8), pos[1] + self.r() * 0.5, pos[2] + self.j(0.8)];
            let v = [self.j(0.6), 2.0 + self.r() * 2.5, self.j(0.6)];
            let life = 1.0 + self.r() * 1.2;
            self.parts.push(Part {
                size0: 0.22,
                size1: 0.05,
                drag: 0.5,
                lift: 0.4,
                color: [1.0, 0.55, 0.18],
                alpha: 1.0,
                add: true,
                ..Part::new(Kind::Ember, p, v, life)
            });
        }
        if self.r() < 5.0 * k {
            let p = [pos[0] + self.j(0.5), pos[1] + 1.0, pos[2] + self.j(0.5)];
            let v = [self.j(0.3), 1.6 + self.r(), self.j(0.3)];
            let life = 5.0 + self.r() * 3.0;
            let rot = self.r() * 6.28;
            let spin = self.j(0.2);
            self.parts.push(Part {
                size0: 1.6,
                size1: 7.0,
                drag: 0.6,
                lift: 0.3,
                color: [0.2, 0.19, 0.18],
                alpha: 0.55,
                rot,
                spin,
                ..Part::new(Kind::Smoke, p, v, life)
            });
        }
    }

    /// A battery's port running out, each step: `k` how far out (the glint brightens).
    pub fn glint(&mut self, pos: V3, k: f64, dt: f64) {
        if self.r() < clamp(dt, 0.0, 0.1) * 30.0 {
            let p = [pos[0] + self.j(0.15), pos[1] + self.j(0.1), pos[2] + self.j(0.15)];
            let life = 0.1 + self.r() * 0.08;
            let color = [1.0, 0.6 + 0.15 * self.r(), 0.26];
            let rot = self.r() * 6.28;
            self.parts.push(Part {
                size0: 1.1 + 0.6 * k,
                size1: 1.5 + 0.8 * k,
                color,
                alpha: 0.35 + 0.6 * clamp(k, 0.0, 1.0),
                rot,
                add: true,
                ..Part::new(Kind::Glint, p, [0.0; 3], life)
            });
        }
    }

    /// A ball through her canvas: pale scraps along the shot, fluttering down.
    pub fn tear(&mut self, pos: V3, dir: V3) {
        let d = unit(dir);
        for _ in 0..9 {
            let sp = 1.5 + self.r() * 3.0;
            let v = [d[0] * sp + self.j(1.2), d[1] * sp + self.j(0.8), d[2] * sp + self.j(1.2)];
            let life = 2.0 + self.r() * 1.5;
            let size0 = 0.3 + self.r() * 0.35;
            let color = [0.86 + self.j(0.04), 0.82 + self.j(0.04), 0.7];
            let rot = self.r() * 6.28;
            let spin = self.j(6.0);
            self.parts.push(Part {
                size0,
                size1: 0.25,
                drag: 1.6,
                gravity: 1.6,
                color,
                alpha: 0.95,
                rot,
                spin,
                solid: true,
                ..Part::new(Kind::Shred, pos, v, life)
            });
        }
    }

    /// A gun firing `shot`: grape's cone wider and lower, heated shot's flash red.
    pub fn shot_muzzle(&mut self, pos: V3, dir: V3, scale: f64, shot: Option<Shot>) {
        self.muzzle(pos, dir, scale);
        let d = unit(dir);
        if shot == Some(Shot::Grape) {
            self.smoke(pos, [d[0], d[1] * 0.4 - 0.1, d[2]], scale * 1.25, 4, true);
        }
        if shot == Some(Shot::Heated) {
            let rot = self.r() * 6.28;
            self.parts.push(Part {
                size0: 1.4 * scale,
                size1: 2.6 * scale,
                color: [1.0, 0.36, 0.1],
                alpha: 1.0,
                rot,
                add: true,
                ..Part::new(
                    Kind::Flash,
                    [pos[0] + d[0] * 0.8, pos[1] + d[1] * 0.8, pos[2] + d[2] * 0.8],
                    [d[0] * 9.0, d[1] * 9.0, d[2] * 9.0],
                    0.16,
                )
            });
        }
    }

    /// A ball of `shot` into the sea: grape a spatter of small spouts, heated shot's spout hissing.
    pub fn shot_splash(&mut self, pos: V3, big: bool, shot: Option<Shot>, scale: f64) {
        if shot == Some(Shot::Grape) {
            for _ in 0..6 {
                let a = self.r() * 6.28;
                let d = self.r() * SPATTER_M;
                let at = [pos[0] + v8math::sin(a) * d, pos[1], pos[2] + v8math::cos(a) * d];
                for _ in 0..3 {
                    let p = [at[0] + self.j(0.1), at[1] + 0.05, at[2] + self.j(0.1)];
                    let v = [self.j(0.6), 2.5 + self.r() * 2.0, self.j(0.6)];
                    let life = 0.5 + self.r() * 0.4;
                    let part = self.spray(p, v, life, (0.3, 0.55), 0.4, [0.9, 0.95, 1.0], 0.75);
                    self.parts.push(part);
                }
                let part = self.foam([at[0], at[1] + 0.04, at[2]], 1.4, (0.4, 1.8), [0.92, 0.96, 1.0], 0.55);
                self.parts.push(part);
            }
            return;
        }
        self.splash(pos, big, scale);
        self.spout(pos, big, scale);
        if shot == Some(Shot::Heated) {
            for _ in 0..4 {
                let p = [pos[0] + self.j(0.4), pos[1] + 0.3, pos[2] + self.j(0.4)];
                let v = [self.j(0.4), 2.2 + self.r() * 1.2, self.j(0.4)];
                let life = 1.6 + self.r();
                let rot = self.r() * 6.28;
                let spin = self.j(0.3);
                self.parts.push(Part {
                    size0: 0.8,
                    size1: 3.2,
                    drag: 0.8,
                    lift: 0.5,
                    color: [0.95, 0.95, 0.94],
                    alpha: 0.6,
                    rot,
                    spin,
                    ..Part::new(Kind::Smoke, p, v, life)
                });
            }
        }
    }

    /// A ball of `shot` into a hull: grape peppers her, heated shot throws embers.
    pub fn shot_hit(&mut self, pos: V3, dir: V3, heavy: bool, scale: f64, shot: Option<Shot>) {
        if shot == Some(Shot::Grape) {
            let k = at_least_one(scale);
            for _ in 0..16 {
                let at = [pos[0] + self.j(SPATTER_M * 0.5), pos[1] + self.j(0.8), pos[2] + self.j(SPATTER_M * 0.5)];
                let v = [self.j(3.0), 1.0 + self.r() * 3.0, self.j(3.0)];
                let life = 0.8 + self.r() * 0.8;
                let size0 = (0.08 + self.r() * 0.1) * k;
                let color = [0.4 + self.j(0.06), 0.28 + self.j(0.04), 0.17];
                let rot = self.r() * 6.28;
                let spin = self.j(14.0);
                self.parts.push(Part {
                    size0,
                    size1: 0.08 * k,
                    drag: 0.3,
                    gravity: G,
                    color,
                    alpha: 1.0,
                    rot,
                    spin,
                    solid: true,
                    ..Part::new(Kind::Debris, at, v, life)
                });
            }
            self.smoke(pos, [0.0, 0.5, 0.0], 0.4 * k, 2, false);
            return;
        }
        self.hit(pos, dir, heavy, scale);
        if shot == Some(Shot::Heated) {
            for _ in 0..10 {
                let p = [pos[0] + self.j(0.3), pos[1] + self.j(0.3), pos[2] + self.j(0.3)];
                let v = [self.j(3.0), 1.5 + self.r() * 3.5, self.j(3.0)];
                let life = 0.8 + self.r() * 1.1;
                let color = [1.0, 0.5 + self.r() * 0.2, 0.15];
                self.parts.push(Part {
                    size0: 0.26,
                    size1: 0.06,
                    drag: 0.6,
                    lift: 0.3,
                    color,
                    alpha: 1.0,
                    add: true,
                    ..Part::new(Kind::Ember, p, v, life)
                });
            }
        }
    }

    /// A ball of `shot` through her canvas: chain tears twice the scraps and cracks a spar; heated leaves embers.
    pub fn shot_tear(&mut self, pos: V3, dir: V3, shot: Option<Shot>) {
        self.tear(pos, dir);
        if shot == Some(Shot::Chain) {
            self.tear(pos, dir);
            self.hit(pos, dir, false, 0.6);
        }
        if shot == Some(Shot::Heated) {
            self.burn(pos, 0.1);
        }
    }

    /// Planks off a holed hull, `n` afloat about `pos`, laid long, drifting slow.
    pub fn timber(&mut self, pos: V3, n: usize) {
        for _ in 0..n {
            let a = self.r() * 6.28;
            let sp = 0.3 + self.r() * 0.5;
            let size = 0.8 + self.r() * 0.6;
            let aspect = 3.0 + self.r() * 2.0;
            let p = [pos[0] + self.j(2.0), pos[1] + 0.06, pos[2] + self.j(2.0)];
            let life = TIMBER_LIFE * (1.0 + self.r() * 0.5);
            let color = [0.3 + self.j(0.04), 0.2 + self.j(0.03), 0.12];
            let rot = self.r() * 6.28;
            let spin = self.j(0.1);
            self.parts.push(Part {
                size0: size,
                size1: size,
                drag: 0.25,
                color,
                alpha: 1.0,
                rot,
                spin,
                flat: true,
                solid: true,
                aspect,
                ..Part::new(Kind::Timber, p, [v8math::sin(a) * sp, 0.0, v8math::cos(a) * sp], life)
            });
        }
    }

    /// A battered hull's smoke along her deck, `a` to `b`; `k` her hurt.
    pub fn smolder(&mut self, a: V3, b: V3, dt: f64, k: f64) {
        if self.r() >= SMOLDER_RATE * clamp(k, 0.0, 1.0) * clamp(dt, 0.0, 0.1) {
            return;
        }
        let u = self.r();
        let p =
            [a[0] + (b[0] - a[0]) * u + self.j(1.2), a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u + self.j(1.2)];
        let v = [self.j(0.3), 1.1 + self.r() * 0.8, self.j(0.3)];
        let life = 4.0 + self.r() * 3.0;
        let rot = self.r() * 6.28;
        let spin = self.j(0.2);
        self.parts.push(Part {
            size0: 1.2,
            size1: 5.5,
            drag: 0.6,
            lift: 0.25,
            color: [0.36, 0.35, 0.34],
            alpha: 0.45,
            rot,
            spin,
            ..Part::new(Kind::Smoke, p, v, life)
        });
    }

    /// A sinking hull's last breath: foam where she goes under, and the air leaving her boiling up.
    pub fn founder(&mut self, pos: V3, dt: f64, spread: f64) {
        let k = clamp(dt, 0.0, 0.1);
        if self.r() < 10.0 * k {
            let p = [pos[0] + self.j(spread), pos[1] + 0.04, pos[2] + self.j(spread)];
            let part = self.foam(p, 2.4, (1.2, 4.0), [0.9, 0.95, 1.0], 0.6);
            self.parts.push(part);
        }
        if self.r() < BOIL_RATE * k {
            let at = [pos[0] + self.j(spread * 0.7), pos[1], pos[2] + self.j(spread * 0.7)];
            for _ in 0..3 {
                let p = [at[0] + self.j(0.2), at[1] + 0.05, at[2] + self.j(0.2)];
                let v = [self.j(0.5), 1.8 + self.r() * 1.6, self.j(0.5)];
                let life = 0.45 + self.r() * 0.3;
                let part = self.spray(p, v, life, (0.25, 0.5), 0.4, [0.92, 0.96, 1.0], 0.8);
                self.parts.push(part);
            }
            let part = self.foam([at[0], at[1] + 0.04, at[2]], 1.0, (0.3, 1.4), [0.92, 0.96, 1.0], 0.65);
            self.parts.push(part);
        }
    }

    /// One step: every particle moves, drags (smoke toward the wind's way), falls or rises, and ages out; past the
    /// budget the least of the picture goes first.
    pub fn step(&mut self, dt: f64) {
        let t = dt.max(0.0);
        if t == 0.0 {
            return;
        }
        let w = (self.wind)();
        let (ax, az) = (w[0] * WIND_MPS, w[2] * WIND_MPS);
        let mut keep = Vec::with_capacity(self.parts.len());
        for mut p in std::mem::take(&mut self.parts) {
            p.age += t;
            if p.age >= p.life {
                continue;
            }
            let drag = v8math::exp(-p.drag * t);
            if p.kind == Kind::Smoke {
                p.vel[0] = ax + (p.vel[0] - ax) * drag;
                p.vel[2] = az + (p.vel[2] - az) * drag;
            } else {
                p.vel[0] *= drag;
                p.vel[2] *= drag;
            }
            p.vel[1] = p.vel[1] * drag - p.gravity * t + p.lift * t;
            for i in 0..3 {
                p.pos[i] += p.vel[i] * t;
            }
            p.rot += p.spin * t;
            keep.push(p);
        }
        if keep.len() > PARTICLE_BUDGET {
            let mut n = keep.len() - PARTICLE_BUDGET;
            let mut by_rank: [Vec<usize>; 4] = Default::default();
            for (i, p) in keep.iter().enumerate() {
                by_rank[p.kind.evict_rank()].push(i);
            }
            let mut drop = vec![false; keep.len()];
            for idx in by_rank.iter_mut() {
                if n == 0 {
                    break;
                }
                if idx.len() > n {
                    // The JS's sort is stable: equal shares keep their order.
                    idx.sort_by(|&a, &b| {
                        let (ka, kb) = (keep[a].age / keep[a].life, keep[b].age / keep[b].life);
                        kb.partial_cmp(&ka).unwrap_or(std::cmp::Ordering::Equal)
                    });
                }
                for &i in idx.iter() {
                    if n == 0 {
                        break;
                    }
                    drop[i] = true;
                    n -= 1;
                }
            }
            keep = keep.into_iter().zip(drop).filter(|(_, d)| !d).map(|(p, _)| p).collect();
        }
        self.parts = keep;
    }

    /// What to draw: size and alpha by age.
    pub fn draw_list(&self) -> Vec<Drawn> {
        self.parts
            .iter()
            .map(|p| {
                let k = p.age / p.life;
                let size = p.size0 + (p.size1 - p.size0) * if p.kind == Kind::Smoke { k.sqrt() } else { k };
                let fade = match p.kind {
                    Kind::Flash | Kind::Glint => 1.0 - k,
                    Kind::Smoke => (k * 6.0).min(1.0) * (1.0 - k),
                    Kind::Debris | Kind::Shred => 1.0 - (k - 0.7).max(0.0) / 0.3,
                    Kind::Timber => 1.0 - (k - 0.8).max(0.0) / 0.2,
                    _ => 1.0 - k * k,
                };
                Drawn {
                    pos: p.pos,
                    size,
                    color: [p.color[0], p.color[1], p.color[2], p.alpha * fade],
                    rot: p.rot,
                    add: p.add,
                    flat: p.flat,
                    solid: p.solid,
                    kind: p.kind,
                    aspect: p.aspect,
                }
            })
            .collect()
    }

    /// A floating-origin shift.
    pub fn offset_all(&mut self, o: V3) {
        for p in &mut self.parts {
            for (v, d) in p.pos.iter_mut().zip(o) {
                *v += d;
            }
        }
    }
    pub fn clear(&mut self) {
        self.parts.clear();
    }
    pub fn count(&self) -> usize {
        self.parts.len()
    }
}
