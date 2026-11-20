//! `src/world/oceanHolesMiasma.js`: the abyss miasma over an ocean pit, OceanHoles.CreateSurfaceMiasma's particle
//! system simulated as Unity runs it: looping and prewarmed, a 30 s life, born uniform over the pit's disc, each puff
//! rising at its own pace with a small drift, its size up by 2% of its life and down over its last tenth.
//!
//! Unity's particle draws are its own and unseeded, so the caller hands the draws in (`roll`, 0..1).

use crate::makers::js::{cos, sin};
use std::f64::consts::PI;

/// src/world/oceanHoles.js SURFACE_MIASMA_MAX_PARTICLES, _LIFETIME, _EMISSION_RATE.
pub const SURFACE_MIASMA_MAX_PARTICLES: f64 = 72.0;
pub const SURFACE_MIASMA_LIFETIME: f64 = 30.0;
pub const SURFACE_MIASMA_EMISSION_RATE: f64 = 2.0;
/// ParticleSystem.MainModule.duration's default (the loop prewarm runs once).
pub const DEFAULT_DURATION: f64 = 5.0;
/// startSize's upper constant.
pub const START_SIZE_MAX: f64 = 6.0;
/// velocityOverLifetime's x and z reach (m/s).
pub const DRIFT: f64 = 0.12;
/// The size-over-lifetime curve's keys.
pub const SIZE_KEYS: [[f64; 2]; 4] = [[0.0, 0.0], [0.02, 1.0], [0.9, 1.0], [1.0, 0.0]];

fn f32r(x: f64) -> f64 {
    x as f32 as f64
}

/// AnimationCurve.Evaluate over keys with zero tangents: each span a flat-ended Hermite.
pub fn evaluate_size_curve(t: f64) -> f64 {
    if t <= SIZE_KEYS[0][0] {
        return SIZE_KEYS[0][1];
    }
    for w in SIZE_KEYS.windows(2) {
        let ([t0, v0], [t1, v1]) = (w[0], w[1]);
        if t <= t1 {
            let u = (t - t0) / (t1 - t0);
            return v0 + (v1 - v0) * (u * u * (3.0 - 2.0 * u));
        }
    }
    SIZE_KEYS[3][1]
}

/// One puff, in the system's local space (the disc's centre at the origin, y up).
#[derive(Clone, Debug, PartialEq)]
pub struct Puff {
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub size: f64,
    pub rot: f64,
    pub age: f64,
    pub life: f64,
}

/// One pit's miasma.
pub struct Miasma {
    pub particles: Vec<Puff>,
    pub rate: f64,
    pub max: f64,
    v: f64,
    radius: f64,
    accum: f64,
}

impl Miasma {
    /// createMiasma: `count` the slider's puffs, `height` the plume's, `radius` the disc's; prewarmed one loop in
    /// frame-long steps.
    pub fn new(count: f64, height: f64, radius: f64, roll: &mut dyn FnMut() -> f64) -> Miasma {
        let mut m = Miasma {
            particles: Vec::new(),
            rate: f32r(f32r(SURFACE_MIASMA_EMISSION_RATE * count) / SURFACE_MIASMA_MAX_PARTICLES),
            max: count.max(1.0),
            v: f32r(height / SURFACE_MIASMA_LIFETIME),
            radius,
            accum: 0.0,
        };
        let mut t = 0.0;
        while t < DEFAULT_DURATION {
            m.step(1.0 / 60.0, roll);
            t += 1.0 / 60.0;
        }
        m
    }

    fn emit(&mut self, roll: &mut dyn FnMut() -> f64) {
        let mut range = |a: f64, b: f64| a + (b - a) * roll();
        let a = range(0.0, 1.0) * PI * 2.0;
        let r = self.radius * range(0.0, 1.0).sqrt();
        let v = [range(-DRIFT, DRIFT), range(f32r(self.v * 0.85), self.v), range(-DRIFT, DRIFT)];
        let size = range(3.0, START_SIZE_MAX);
        let rot = range(0.0, PI * 2.0);
        self.particles.push(Puff {
            p: [cos(a) * r, 0.0, sin(a) * r],
            v,
            size,
            rot,
            age: 0.0,
            life: SURFACE_MIASMA_LIFETIME,
        });
    }

    /// Age and move every puff by `dt` seconds, drop the spent, then emit the frame's share.
    pub fn step(&mut self, dt: f64, roll: &mut dyn FnMut() -> f64) {
        if dt.is_nan() || dt <= 0.0 {
            return;
        }
        self.particles.retain_mut(|q| {
            q.age += dt;
            if q.age >= q.life {
                return false;
            }
            for i in 0..3 {
                q.p[i] += q.v[i] * dt;
            }
            true
        });
        self.accum += self.rate * dt;
        while self.accum >= 1.0 {
            self.accum -= 1.0;
            if (self.particles.len() as f64) < self.max {
                self.emit(roll);
            }
        }
    }

    /// The size a puff draws at now (its start size through the curve).
    pub fn size_of(q: &Puff) -> f64 {
        q.size * evaluate_size_curve(q.age / q.life)
    }
}

/// miasmaReach: the plume's local bounds [minX, minY, minZ, maxX, maxY, maxZ] - the disc and a life's drift out, the
/// whole rise up, the largest puff's half all round.
pub fn miasma_reach(height: f64, radius: f64) -> [f64; 6] {
    let half = START_SIZE_MAX / 2.0;
    let out = radius + DRIFT * SURFACE_MIASMA_LIFETIME + half;
    [-out, -half, -out, out, height + half, out]
}
