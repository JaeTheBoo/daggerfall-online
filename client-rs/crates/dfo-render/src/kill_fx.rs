//! The kill effects (src/render/killFx.js KillFx): what plays where a foe falls to a player who wears one. A burst is
//! a recipe of particles, rings, sigils and rifts; `step` flies them, `build` writes this frame's instances in two
//! layers (blended, added), which `fx.rs` draws with `shaders/kill_fx.wgsl`. Cosmetic: the server says who fell and
//! which look; this only draws it.
//!
//! Ported: the simulation, the four kill looks (ashen, voidrend, pyre, tonal) and every shape the pass draws.
//! Left out (named): the portal skins', the mount looks' and the season's recipes (their own features), and
//! src/render/effectStage.js, the storefront's preview card that shows these bursts in the shop.

use std::f32::consts::TAU;

/// The shapes the pass draws (KFX_SHAPE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Glow = 0,
    Spark = 1,
    Shard = 2,
    Flake = 3,
    Cog = 4,
    Smoke = 5,
    Ring = 6,
    Sigil = 7,
    Disc = 8,
    Rift = 9,
    Beam = 10,
}

/// The looks, by their effect key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KillLook {
    Ashen,
    Voidrend,
    Pyre,
    Tonal,
}

/// Floats an instance: centre xyz, size, turn, shape, rgb, alpha, dir xyz, seed, progress, heat.
pub const KFX_FLOATS: usize = 16;
pub const KFX_MAX_INSTANCES: usize = 3000;
/// The kills' pool cap; past it the oldest burst fades out over KFX_FADE_S.
pub const KFX_KILL_CAP: usize = 12;
pub const KFX_FADE_S: f32 = 0.25;
/// No burst begins past this from the eye; past KFX_DETAIL_M a burst throws half its particles.
pub const KFX_FAR_M: f32 = 45.0;
pub const KFX_DETAIL_M: f32 = 18.0;

impl KillLook {
    /// KFX_GHOST_S: how long the standing body burns away.
    pub fn ghost_s(self) -> f32 {
        [0.95, 0.7, 0.8, 0.6][self as usize]
    }
    /// KILL_FX_EDGE: the colour the standing body burns away in.
    pub fn edge(self) -> [f32; 3] {
        [[1.0, 0.55, 0.2], [0.72, 0.42, 1.0], [1.0, 0.32, 0.06], [0.5, 0.85, 1.0]][self as usize]
    }
    /// KFX_LIGHT: colour x level, reach (m), life (s).
    fn light(self) -> ([f32; 3], f32, f32) {
        match self {
            KillLook::Ashen => ([1.5, 0.75, 0.3], 5.0, 0.5),
            KillLook::Voidrend => ([1.1, 0.55, 1.8], 7.0, 1.3),
            KillLook::Pyre => ([2.2, 0.75, 0.2], 9.0, 1.6),
            KillLook::Tonal => ([0.6, 1.2, 2.0], 7.0, 0.8),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Swirl {
    c: [f32; 3],
    w: f32,
    pull: f32,
}

#[derive(Clone, Copy, Debug)]
struct Twin {
    s: f32,
    c: [f32; 3],
    a: f32,
    heat: f32,
}

#[derive(Clone, Debug)]
struct Part {
    p: [f32; 3],
    v: [f32; 3],
    age: f32,
    life: f32,
    s0: f32,
    s1: f32,
    rot: f32,
    spin: f32,
    shape: Shape,
    c0: [f32; 3],
    c1: [f32; 3],
    a0: f32,
    a1: f32,
    add: bool,
    g: f32,
    drag: f32,
    gy: f32,
    bounce: f32,
    rest: bool,
    streak: f32,
    seed: f32,
    heat: f32,
    swirl: Option<Swirl>,
    h0: f32,
    h1: f32,
    fade_in: f32,
    flutter: f32,
    twin: Option<Twin>,
}

impl Part {
    // The JS part()'s defaults; the seed is set by the caller.
    fn new(p: [f32; 3]) -> Part {
        Part {
            p,
            v: [0.0; 3],
            age: 0.0,
            life: 1.0,
            s0: 0.1,
            s1: 0.1,
            rot: 0.0,
            spin: 0.0,
            shape: Shape::Glow,
            c0: [1.0; 3],
            c1: [1.0; 3],
            a0: 1.0,
            a1: 0.0,
            add: true,
            g: 0.0,
            drag: 0.0,
            gy: f32::NEG_INFINITY,
            bounce: 0.0,
            rest: false,
            streak: 0.0,
            seed: 0.0,
            heat: 0.0,
            swirl: None,
            h0: 0.0,
            h1: 0.0,
            fade_in: 0.0,
            flutter: 0.0,
            twin: None,
        }
    }
}

struct Burst {
    parts: Vec<Part>,
    fade: f32, // -1 live, else seconds into its fade
}

struct Light {
    at: [f32; 3],
    color: [f32; 3],
    range: f32,
    life: f32,
    age: f32,
}

/// The light the live bursts throw this frame (the brightest): position, reach, colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KillLight {
    pub pos: [f32; 3],
    pub range: f32,
    pub color: [f32; 3],
}

/// This frame's instances: the blended layer (premultiplied over the world) and the added layer (light on top).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KillLayers {
    pub alpha: Vec<f32>,
    pub add: Vec<f32>,
}

/// THE SIMULATION: every live burst's parts and lights.
pub struct KillFx {
    rng: u32,
    /// Fewer and softer flashes where the player asks for less motion.
    pub reduced: bool,
    bursts: Vec<Burst>,
    lights: Vec<Light>,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn ease(u: f32) -> f32 {
    1.0 - (1.0 - u).powi(3)
}
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a recipe reads: the burst's feet, height, width, ground and detail.
struct Ctx {
    at: [f32; 3],
    h: f32,
    w: f32,
    gy: f32,
    half: bool,
}

impl Ctx {
    fn n(&self, k: u32) -> u32 {
        ((k as f32 * if self.half { 0.5 } else { 1.0 }).round() as u32).max(1)
    }
}

impl KillFx {
    /// `seed` drives the particles' scatter (the JS uses Math.random; any seed looks alike).
    pub fn new(seed: u32, reduced: bool) -> KillFx {
        KillFx { rng: seed.max(1), reduced, bursts: Vec::new(), lights: Vec::new() }
    }

    fn rand(&mut self) -> f32 {
        // xorshift32: 0..1
        let mut s = self.rng;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rng = s;
        (s as f64 / 4294967296.0) as f32
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }
    /// A direction out from the body's axis at a random bearing: its speed and rise drawn from these ranges.
    fn outward(&mut self, speed: (f32, f32), up: (f32, f32)) -> [f32; 3] {
        let (speed, up) = (self.r(speed.0, speed.1), self.r(up.0, up.1));
        let a = self.r(0.0, TAU);
        [a.cos() * speed, up, a.sin() * speed]
    }

    pub fn live(&self) -> bool {
        !self.bursts.is_empty()
    }

    /// Begin a burst of `look` at a fallen body: `at` its feet, `h` and `w` its height and width (m), `eye` the
    /// camera. False when it is too far to be seen.
    pub fn start(&mut self, look: KillLook, at: [f32; 3], h: f32, w: f32, eye: Option<[f32; 3]>) -> bool {
        if !at.iter().all(|v| v.is_finite()) {
            return false;
        }
        let far =
            eye.map_or(0.0, |e| ((at[0] - e[0]).powi(2) + (at[1] - e[1]).powi(2) + (at[2] - e[2]).powi(2)).sqrt());
        if far > KFX_FAR_M {
            return false;
        }
        let mut mine = self.bursts.iter().filter(|b| b.fade < 0.0).count();
        for b in self.bursts.iter_mut() {
            if mine < KFX_KILL_CAP {
                break;
            }
            if b.fade < 0.0 {
                b.fade = 0.0;
                mine -= 1;
            }
        }
        let c = Ctx {
            at,
            h: if h.is_finite() { h } else { 1.8 }.clamp(0.4, 8.0),
            w: if w.is_finite() { w } else { 0.8 }.clamp(0.3, 5.0),
            gy: at[1],
            half: far > KFX_DETAIL_M,
        };
        let mut parts = Vec::new();
        match look {
            KillLook::Ashen => self.ashen(&c, &mut parts),
            KillLook::Voidrend => self.voidrend(&c, &mut parts),
            KillLook::Pyre => self.pyre(&c, &mut parts),
            KillLook::Tonal => self.tonal(&c, &mut parts),
        }
        self.bursts.push(Burst { parts, fade: -1.0 });
        let (color, range, life) = look.light();
        let k = if self.reduced { 0.45 } else { 1.0 };
        self.lights.push(Light {
            at: [at[0], at[1] + c.h * 0.55, at[2]],
            color: color.map(|v| v * k),
            range,
            life,
            age: 0.0,
        });
        true
    }

    // A part with the defaults and a fresh seed: the recipes' one door.
    fn part(&mut self, out: &mut Vec<Part>, p: [f32; 3], f: impl FnOnce(&mut Part)) {
        let mut q = Part::new(p);
        q.seed = self.rand();
        f(&mut q);
        out.push(q);
    }

    /// ASHEN SHATTER: the body crumbles from the feet up to ash; bone shards burst and fall; grey dust rolls out.
    fn ashen(&mut self, c: &Ctx, out: &mut Vec<Part>) {
        let (at, h, w, gy) = (c.at, c.h, c.w, c.gy);
        let ghost = KillLook::Ashen.ghost_s();
        let red = self.reduced;
        self.part(out, [at[0], at[1] + h * 0.55, at[2]], |p| {
            (p.life, p.s0, p.s1, p.c0, p.c1, p.a0, p.heat) =
                (0.3, w * 0.6, w * 1.2, [1.0, 0.86, 0.6], [1.0, 0.5, 0.2], if red { 0.4 } else { 0.9 }, 1.0);
        });
        let n = c.n(70);
        for i in 0..n {
            let t = (i as f32 / n as f32) * ghost;
            let y = at[1] + h * (t / ghost) * self.r(0.85, 1.05);
            let v = self.outward((0.2, 0.9), (0.4, 1.4));
            let grey = self.r(0.4, 0.62);
            let pos = [at[0] + self.r(-0.5, 0.5) * w, y, at[2] + self.r(-0.5, 0.5) * w];
            let (life, s0, spin, rot) = (self.r(1.4, 2.4), self.r(0.02, 0.045), self.r(-6.0, 6.0), self.r(0.0, TAU));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, -t, life, s0, 0.02, Shape::Flake);
                p.c0 = [grey, grey * 0.97, grey * 0.93];
                p.c1 = [grey * 0.45, grey * 0.43, grey * 0.4];
                (p.a0, p.a1, p.add, p.g, p.drag, p.gy, p.flutter, p.spin, p.rot) =
                    (0.95, 0.6, false, 0.6, 1.6, gy, 2.2, spin, rot);
            });
        }
        for _ in 0..c.n(16) {
            let v = self.outward((1.2, 3.2), (1.5, 4.0));
            let pos = [at[0], at[1] + h * self.r(0.3, 0.8), at[2]];
            let (age, life, s0, s1) = (-self.r(0.0, 0.25), self.r(1.8, 2.6), self.r(0.05, 0.1), self.r(0.04, 0.08));
            let (spin, rot) = (self.r(-14.0, 14.0), self.r(0.0, TAU));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, age, life, s0, s1, Shape::Shard);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.94, 0.9, 0.82], [0.6, 0.56, 0.5], 1.0, 0.85, false);
                (p.g, p.drag, p.gy, p.bounce, p.spin, p.rot) = (9.8, 0.4, gy, 0.35, spin, rot);
            });
        }
        for _ in 0..c.n(24) {
            let t = self.r(0.0, ghost);
            let pos = [at[0] + self.r(-0.4, 0.4) * w, at[1] + h * (t / ghost), at[2] + self.r(-0.4, 0.4) * w];
            let v = self.outward((0.1, 0.5), (0.8, 1.8));
            let (life, s0) = (self.r(0.7, 1.3), self.r(0.012, 0.022));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, -t, life, s0, 0.006, Shape::Spark);
                (p.c0, p.c1, p.a0, p.a1) = ([1.0, 0.8, 0.45], [0.8, 0.2, 0.03], 1.0, 0.4);
                (p.g, p.drag, p.streak, p.flutter, p.heat) = (-0.3, 1.2, 0.05, 1.5, 0.8);
            });
        }
        let n = c.n(12);
        for i in 0..n {
            let a = (i as f32 / n as f32) * TAU + self.r(-0.2, 0.2);
            let sp = self.r(0.9, 1.6);
            let pos = [at[0] + a.cos() * w * 0.3, gy + 0.15, at[2] + a.sin() * w * 0.3];
            let (age, life, rot, spin) = (-self.r(0.05, 0.35), self.r(1.5, 2.2), self.r(0.0, TAU), self.r(-0.5, 0.5));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) =
                    ([a.cos() * sp, 0.15, a.sin() * sp], age, life, w * 0.35, w * 0.9, Shape::Smoke);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.55, 0.53, 0.5], [0.42, 0.4, 0.38], 0.5, 0.0, false);
                (p.drag, p.fade_in, p.rot, p.spin) = (1.8, 0.15, rot, spin);
            });
        }
        self.part(out, [at[0], gy + 0.02, at[2]], |p| {
            (p.life, p.s0, p.s1, p.shape) = (0.6, w * 0.4, w * 2.6, Shape::Ring);
            (p.c0, p.c1, p.a0) = ([1.0, 0.7, 0.4], [0.6, 0.35, 0.2], if red { 0.25 } else { 0.55 });
        });
    }

    /// VOIDREND: a rift tears open in the chest; the body's shards spiral into it; it snaps shut in violet light.
    fn voidrend(&mut self, c: &Ctx, out: &mut Vec<Part>) {
        let (at, h, w, gy) = (c.at, c.h, c.w, c.gy);
        let mid = [at[0], at[1] + h * 0.58, at[2]];
        let shut = 0.95;
        let red = self.reduced;
        self.part(out, mid, |p| {
            (p.life, p.s0, p.s1, p.shape, p.h0, p.h1) =
                (shut + 0.05, w * 0.08, w * 0.34, Shape::Rift, h * 0.15, h * 0.95);
            (p.c0, p.c1, p.a0, p.a1, p.add, p.fade_in) =
                ([0.03, 0.0, 0.07], [0.02, 0.0, 0.05], 0.95, 0.95, false, 0.12);
            p.twin = Some(Twin { s: 1.25, c: [0.78, 0.48, 1.0], a: if red { 0.5 } else { 1.0 }, heat: 0.6 });
        });
        for _ in 0..c.n(30) {
            let a = self.r(0.0, TAU);
            let rr = w * self.r(0.25, 0.75);
            let y = at[1] + h * self.r(0.1, 1.0);
            let (age, life, s0, spin, rot) =
                (-self.r(0.05, 0.4), self.r(0.55, 0.85), self.r(0.06, 0.12), self.r(-10.0, 10.0), self.r(0.0, TAU));
            let sw = Swirl { c: mid, w: self.r(3.0, 5.0), pull: self.r(2.4, 3.6) };
            self.part(out, [mid[0] + a.cos() * rr, y, mid[2] + a.sin() * rr], |p| {
                (p.age, p.life, p.s0, p.s1, p.shape) = (age, life, s0, 0.01, Shape::Shard);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.28, 0.1, 0.45], [0.1, 0.02, 0.2], 1.0, 0.9, false);
                (p.spin, p.rot, p.swirl) = (spin, rot, Some(sw));
            });
        }
        for _ in 0..c.n(36) {
            let a = self.r(0.0, TAU);
            let rr = w * self.r(0.8, 1.6);
            let pos = [mid[0] + a.cos() * rr, mid[1] + self.r(-0.5, 0.5) * h, mid[2] + a.sin() * rr];
            let (age, life) = (-self.r(0.0, 0.6), self.r(0.3, 0.5));
            self.part(out, pos, |p| {
                (p.age, p.life, p.s0, p.s1, p.shape) = (age, life, 0.018, 0.006, Shape::Glow);
                (p.c0, p.c1, p.a0, p.a1, p.heat) = ([0.85, 0.65, 1.0], [0.5, 0.2, 0.9], 1.0, 0.6, 0.5);
                p.swirl = Some(Swirl { c: mid, w: 6.0, pull: 5.0 });
            });
        }
        self.part(out, mid, |p| {
            (p.age, p.life, p.s0, p.s1) = (-shut, 0.35, w * 0.3, w * 1.6);
            (p.c0, p.c1, p.a0, p.heat) = ([0.95, 0.85, 1.0], [0.6, 0.3, 1.0], if red { 0.35 } else { 1.0 }, 1.0);
        });
        for _ in 0..c.n(44) {
            let v = self.outward((1.5, 4.5), (-1.5, 2.5));
            let (life, s0) = (self.r(0.5, 1.0), self.r(0.015, 0.03));
            self.part(out, mid, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, -shut, life, s0, 0.005, Shape::Spark);
                (p.c0, p.c1, p.a0, p.a1) = ([0.9, 0.75, 1.0], [0.45, 0.15, 0.85], 1.0, 0.3);
                (p.drag, p.streak, p.heat) = (2.5, 0.06, 0.7);
            });
        }
        self.part(out, [at[0], gy + 0.02, at[2]], |p| {
            (p.age, p.life, p.s0, p.s1, p.shape) = (-shut, 0.7, w * 0.5, w * 3.4, Shape::Ring);
            (p.c0, p.c1, p.a0) = ([0.85, 0.6, 1.0], [0.4, 0.15, 0.8], if red { 0.3 } else { 0.8 });
        });
        self.part(out, [at[0], gy + 0.015, at[2]], |p| {
            (p.life, p.s0, p.s1, p.shape) = (2.6, w * 0.6, w * 1.0, Shape::Disc);
            (p.c0, p.c1, p.a0, p.a1, p.add, p.fade_in) = ([0.07, 0.0, 0.13], [0.05, 0.0, 0.09], 0.65, 0.4, false, 0.3);
        });
    }

    /// DAEDRIC PYRE: a sigil burns into the ground; a pillar of crimson fire takes the body; embers storm upward.
    fn pyre(&mut self, c: &Ctx, out: &mut Vec<Part>) {
        let (at, h, w, gy) = (c.at, c.h, c.w, c.gy);
        let r = (w * 1.25).max(0.8);
        let red = self.reduced;
        self.part(out, [at[0], gy + 0.025, at[2]], |p| {
            (p.life, p.s0, p.s1, p.shape) = (2.4, r * 0.2, r, Shape::Sigil);
            (p.c0, p.c1, p.a0, p.a1) = ([1.0, 0.36, 0.08], [0.7, 0.08, 0.02], 1.0, 0.7);
            (p.spin, p.fade_in, p.heat) = (0.35, 0.08, 0.3);
        });
        self.part(out, [at[0], gy + 0.02, at[2]], |p| {
            (p.age, p.life, p.s0, p.s1, p.shape) = (-0.5, 3.0, r, r, Shape::Sigil);
            (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.06, 0.02, 0.02], [0.04, 0.02, 0.02], 0.7, 0.4, false);
            (p.spin, p.rot, p.fade_in) = (0.35, 0.175, 0.6);
        });
        self.part(out, [at[0], gy, at[2]], |p| {
            (p.age, p.life, p.s0, p.s1, p.shape, p.h0, p.h1) =
                (-0.12, 1.25, w * 0.35, w * 0.6, Shape::Beam, h * 0.5, h * 2.4);
            (p.c0, p.c1, p.a0, p.a1) = ([1.0, 0.55, 0.18], [0.85, 0.12, 0.03], if red { 0.55 } else { 1.0 }, 0.4);
            (p.fade_in, p.heat) = (0.12, 0.7);
        });
        for _ in 0..c.n(32) {
            let pos = [at[0] + self.r(-0.4, 0.4) * w, gy + self.r(0.0, 0.4) * h, at[2] + self.r(-0.4, 0.4) * w];
            let v = [self.r(-0.3, 0.3), self.r(2.0, 4.0), self.r(-0.3, 0.3)];
            let (age, life, s0) = (-self.r(0.05, 0.9), self.r(0.45, 0.8), w * self.r(0.18, 0.3));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1) = (v, age, life, s0, w * 0.05);
                (p.c0, p.c1, p.a0, p.a1) = ([1.0, 0.65, 0.22], [0.7, 0.08, 0.02], 0.9, 0.2);
                (p.drag, p.flutter, p.heat) = (1.2, 3.0, 0.4);
            });
        }
        for _ in 0..c.n(64) {
            let a = self.r(0.0, TAU);
            let rr = w * self.r(0.3, 1.1);
            let up = self.r(2.5, 6.0);
            let pos = [at[0] + a.cos() * rr, gy + self.r(0.0, 0.6) * h, at[2] + a.sin() * rr];
            let v = [-a.sin() * 2.2 + a.cos() * 0.6, up, a.cos() * 2.2 + a.sin() * 0.6];
            let (age, life, s0) = (-self.r(0.1, 1.2), self.r(0.8, 1.6), self.r(0.014, 0.026));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, age, life, s0, 0.005, Shape::Spark);
                (p.c0, p.c1, p.a0, p.a1) = ([1.0, 0.82, 0.4], [0.85, 0.15, 0.02], 1.0, 0.3);
                (p.drag, p.g, p.streak, p.flutter, p.heat) = (0.9, -0.5, 0.045, 2.0, 0.8);
            });
        }
        for _ in 0..c.n(14) {
            let pos = [at[0] + self.r(-0.3, 0.3) * w, gy + h * self.r(0.4, 1.1), at[2] + self.r(-0.3, 0.3) * w];
            let v = [self.r(-0.25, 0.25), self.r(0.8, 1.5), self.r(-0.25, 0.25)];
            let (age, life, rot, spin) = (-self.r(0.4, 1.3), self.r(1.8, 2.8), self.r(0.0, TAU), self.r(-0.4, 0.4));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, age, life, w * 0.35, w * 1.3, Shape::Smoke);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.1, 0.05, 0.04], [0.06, 0.05, 0.05], 0.6, 0.0, false);
                (p.drag, p.fade_in, p.rot, p.spin) = (0.6, 0.25, rot, spin);
            });
        }
        self.part(out, [at[0], gy + 0.03, at[2]], |p| {
            (p.age, p.life, p.s0, p.s1, p.shape) = (-0.1, 0.55, r * 0.6, r * 3.0, Shape::Ring);
            (p.c0, p.c1, p.a0) = ([1.0, 0.5, 0.18], [0.7, 0.1, 0.03], if red { 0.3 } else { 0.9 });
        });
    }

    /// TONAL SHATTER: brass cogs and gear teeth burst out, steam jets, blue tonal rings roll over the ground.
    fn tonal(&mut self, c: &Ctx, out: &mut Vec<Part>) {
        let (at, h, w, gy) = (c.at, c.h, c.w, c.gy);
        let mid = [at[0], at[1] + h * 0.55, at[2]];
        let red = self.reduced;
        self.part(out, mid, |p| {
            (p.life, p.s0, p.s1, p.c0, p.c1, p.a0, p.heat) =
                (0.25, w * 0.5, w * 1.1, [0.85, 0.95, 1.0], [0.4, 0.75, 1.0], if red { 0.35 } else { 0.9 }, 1.0);
        });
        for i in 0..c.n(18) {
            let big = i < 4;
            let pos = [mid[0], mid[1] + self.r(-0.3, 0.3) * h, mid[2]];
            let v = self.outward((1.4, 3.8), (2.0, 5.0));
            let life = self.r(2.0, 2.8);
            let s0 = if big { self.r(0.14, 0.2) } else { self.r(0.06, 0.11) };
            let (spin, rot) = (self.r(-12.0, 12.0), self.r(0.0, TAU));
            self.part(out, pos, |p| {
                (p.v, p.life, p.s0, p.s1, p.shape) = (v, life, s0, if big { 0.14 } else { 0.07 }, Shape::Cog);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.86, 0.66, 0.3], [0.62, 0.46, 0.2], 1.0, 0.9, false);
                (p.g, p.drag, p.gy, p.bounce, p.spin, p.rot) = (9.8, 0.3, gy, 0.45, spin, rot);
            });
        }
        for _ in 0..c.n(22) {
            let v = self.outward((2.0, 5.0), (1.0, 4.0));
            let (life, s0, spin, rot) = (self.r(1.4, 2.2), self.r(0.025, 0.05), self.r(-18.0, 18.0), self.r(0.0, TAU));
            self.part(out, mid, |p| {
                (p.v, p.life, p.s0, p.s1, p.shape) = (v, life, s0, 0.03, Shape::Shard);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.9, 0.72, 0.36], [0.55, 0.4, 0.18], 1.0, 0.8, false);
                (p.g, p.drag, p.gy, p.bounce, p.spin, p.rot) = (9.8, 0.5, gy, 0.3, spin, rot);
            });
        }
        for _ in 0..c.n(12) {
            let v = self.outward((0.6, 1.4), (1.2, 2.4));
            let pos = [at[0] + v[0] * 0.15, at[1] + h * self.r(0.1, 0.7), at[2] + v[2] * 0.15];
            let (age, life, rot, spin) = (-self.r(0.0, 0.3), self.r(1.2, 1.9), self.r(0.0, TAU), self.r(-0.8, 0.8));
            self.part(out, pos, |p| {
                (p.v, p.age, p.life, p.s0, p.s1, p.shape) = (v, age, life, w * 0.2, w * 0.85, Shape::Smoke);
                (p.c0, p.c1, p.a0, p.a1, p.add) = ([0.9, 0.93, 0.95], [0.75, 0.8, 0.85], 0.42, 0.0, false);
                (p.drag, p.fade_in, p.rot, p.spin) = (1.4, 0.1, rot, spin);
            });
        }
        for _ in 0..c.n(28) {
            let v = self.outward((2.0, 6.0), (-1.0, 3.0));
            let life = self.r(0.3, 0.6);
            self.part(out, mid, |p| {
                (p.v, p.life, p.s0, p.s1, p.shape) = (v, life, 0.014, 0.004, Shape::Spark);
                (p.c0, p.c1, p.a0, p.a1) = ([0.85, 0.95, 1.0], [0.4, 0.7, 1.0], 1.0, 0.3);
                (p.drag, p.g, p.streak, p.heat) = (2.0, 4.0, 0.04, 0.8);
            });
        }
        for k in 0..3 {
            let kf = k as f32;
            self.part(out, [at[0], gy + 0.03 + kf * 0.01, at[2]], |p| {
                (p.age, p.life, p.s0, p.s1, p.shape) = (-kf * 0.18, 0.9, w * 0.4, w * (2.8 + kf * 0.4), Shape::Ring);
                (p.c0, p.c1) = ([0.6, 0.9, 1.0], [0.25, 0.55, 1.0]);
                p.a0 = if red { 0.35 } else { 0.85 } * (1.0 - kf * 0.2);
            });
        }
    }

    /// Fly every live part `dt` seconds (capped at 0.05 a step, as the JS).
    pub fn step(&mut self, dt: f32) {
        let d = if dt.is_finite() { dt.clamp(0.0, 0.05) } else { 0.0 };
        if d <= 0.0 {
            return;
        }
        self.bursts.retain_mut(|b| {
            if b.fade >= 0.0 {
                b.fade += d;
                if b.fade >= KFX_FADE_S {
                    return false;
                }
            }
            b.parts.retain_mut(|p| {
                p.age += d;
                if p.age < 0.0 {
                    return true;
                }
                if p.age >= p.life {
                    return false;
                }
                p.rot += p.spin * d;
                if p.rest {
                    return true;
                }
                if let Some(s) = p.swirl {
                    // drawn round and in toward the rift's heart: the radius shrinks, the turn quickens
                    let (dx, dy, dz) = (p.p[0] - s.c[0], p.p[1] - s.c[1], p.p[2] - s.c[2]);
                    let rr = dx.hypot(dz);
                    let ang = dz.atan2(dx) + s.w * d * (1.0 + 1.0 / rr.max(0.15));
                    let nr = rr * (-s.pull * d).exp();
                    p.p[0] = s.c[0] + ang.cos() * nr;
                    p.p[2] = s.c[2] + ang.sin() * nr;
                    p.p[1] = s.c[1] + dy * (-s.pull * d * 0.8).exp();
                    return true;
                }
                let k = (-p.drag * d).exp();
                for v in p.v.iter_mut() {
                    *v *= k;
                }
                p.v[1] -= p.g * d;
                if p.flutter != 0.0 {
                    let q = p.age * 5.0 + p.seed * 9.0;
                    p.v[0] += q.sin() * p.flutter * d;
                    p.v[2] += (q * 1.3).cos() * p.flutter * d;
                }
                for i in 0..3 {
                    p.p[i] += p.v[i] * d;
                }
                if p.p[1] <= p.gy && p.v[1] < 0.0 {
                    p.p[1] = p.gy;
                    if p.bounce > 0.0 {
                        p.v[1] = -p.v[1] * p.bounce;
                        p.v[0] *= 0.55;
                        p.v[2] *= 0.55;
                        p.spin *= 0.6;
                        p.bounce *= 0.45;
                        if p.v[1].abs() < 0.4 {
                            p.bounce = 0.0;
                        }
                    } else {
                        p.rest = true;
                        p.v = [0.0; 3];
                        p.spin = 0.0;
                    }
                }
                true
            });
            !b.parts.is_empty()
        });
        self.lights.retain_mut(|l| {
            l.age += d;
            l.age < l.life
        });
    }

    /// The floating origin moved: everything moves with it.
    pub fn shift(&mut self, o: [f32; 3]) {
        let mv = |p: &mut [f32; 3]| (0..3).for_each(|i| p[i] += o[i]);
        for b in &mut self.bursts {
            for p in &mut b.parts {
                mv(&mut p.p);
                if p.gy.is_finite() {
                    p.gy += o[1];
                }
                if let Some(s) = p.swirl.as_mut() {
                    mv(&mut s.c);
                }
            }
        }
        for l in &mut self.lights {
            mv(&mut l.at);
        }
    }

    pub fn clear(&mut self) {
        self.bursts.clear();
        self.lights.clear();
    }

    /// The brightest light the live bursts throw this frame, or None.
    pub fn light(&self) -> Option<KillLight> {
        let mut best: Option<(&Light, f32)> = None;
        let mut best_r = 0.0;
        for l in &self.lights {
            let u = l.age / l.life;
            let k = (1.0 - u).powf(1.6) * (l.age / 0.04 + 0.3).min(1.0);
            if k * l.range > best_r {
                best_r = k * l.range;
                best = Some((l, k));
            }
        }
        best.map(|(l, k)| KillLight { pos: l.at, range: l.range * (0.5 + 0.5 * k), color: l.color.map(|c| c * k) })
    }

    /// This frame's instances, the blended layer and the added layer.
    pub fn build(&self) -> KillLayers {
        let mut out = KillLayers::default();
        for b in &self.bursts {
            let fade = if b.fade >= 0.0 { 1.0 - b.fade / KFX_FADE_S } else { 1.0 };
            for p in &b.parts {
                if p.age < 0.0 {
                    continue;
                }
                let u = (p.age / p.life).min(1.0);
                let mut a = lerp(p.a0, p.a1, u) * (1.0 - smoothstep(0.78, 1.0, u)) * fade;
                if p.fade_in > 0.0 {
                    a *= (p.age / p.fade_in).min(1.0);
                }
                let s = lerp(p.s0, p.s1, ease(u));
                let dir = match p.shape {
                    Shape::Spark if !p.rest && p.streak > 0.0 => p.v.map(|v| v * p.streak),
                    Shape::Ring | Shape::Sigil | Shape::Disc => [0.0, 1.0, 0.0],
                    Shape::Rift | Shape::Beam => [lerp(p.h0, p.h1, ease(u)), 0.0, 0.0],
                    _ => [0.0; 3],
                };
                // the part, then its twin in the other layer (a rift's rim beside its void)
                let twin = p.twin.iter().map(|t| (!p.add, a * t.a, s * t.s, t.c, t.c, p.seed + 0.5, t.heat));
                for (add, aa, ss, c0, c1, seed, heat) in
                    std::iter::once((p.add, a, s, p.c0, p.c1, p.seed, p.heat)).chain(twin)
                {
                    let layer = if add { &mut out.add } else { &mut out.alpha };
                    if aa <= 0.003 || ss <= 0.0 || layer.len() >= KFX_MAX_INSTANCES * KFX_FLOATS {
                        continue;
                    }
                    layer.extend_from_slice(&[
                        p.p[0],
                        p.p[1],
                        p.p[2],
                        ss,
                        p.rot,
                        p.shape as u8 as f32,
                        lerp(c0[0], c1[0], u),
                        lerp(c0[1], c1[1], u),
                        lerp(c0[2], c1[2], u),
                        aa,
                        dir[0],
                        dir[1],
                        dir[2],
                        seed,
                        u,
                        heat,
                    ]);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_lives_and_ends() {
        let mut fx = KillFx::new(7, false);
        assert!(fx.start(KillLook::Pyre, [0.0, 0.0, 0.0], 1.8, 0.8, None));
        assert!(!fx.start(KillLook::Pyre, [100.0, 0.0, 0.0], 1.8, 0.8, Some([0.0; 3])));
        fx.step(0.05);
        // the scorch and the smoke come late: at first only the fire draws
        assert!(fx.build().alpha.is_empty());
        for _ in 0..12 {
            fx.step(0.05);
        }
        let l = fx.build();
        assert!(!l.add.is_empty() && !l.alpha.is_empty());
        assert_eq!(l.add.len() % KFX_FLOATS, 0);
        assert!(fx.light().is_some());
        for _ in 0..200 {
            fx.step(0.05);
        }
        assert!(!fx.live());
        assert!(fx.light().is_none());
    }

    #[test]
    fn the_rift_draws_its_void_and_its_rim() {
        let mut fx = KillFx::new(3, false);
        fx.start(KillLook::Voidrend, [0.0; 3], 1.8, 0.8, None);
        fx.step(0.05);
        let l = fx.build();
        let rift = |v: &Vec<f32>| v.chunks(KFX_FLOATS).filter(|c| c[5] == Shape::Rift as u8 as f32).count();
        assert_eq!(rift(&l.alpha), 1);
        assert_eq!(rift(&l.add), 1);
    }

    #[test]
    fn a_full_pool_fades_its_oldest() {
        let mut fx = KillFx::new(9, true);
        for _ in 0..=KFX_KILL_CAP {
            fx.start(KillLook::Ashen, [0.0; 3], 1.8, 0.8, None);
        }
        assert_eq!(fx.bursts.iter().filter(|b| b.fade >= 0.0).count(), 1);
        // a shard thrown up falls back to the ground and lies there
        for _ in 0..30 {
            fx.step(0.05);
        }
        assert!(fx.bursts.iter().flat_map(|b| &b.parts).filter(|p| p.shape == Shape::Shard).all(|p| p.p[1] >= -1e-4));
    }
}
