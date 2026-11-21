//! Windfall's three particle systems on the CPU (src/render/windfallParticles.js ParticleSystemSim and the
//! WindfallParticles host half): the gust's leaves, the ambient falling leaves and the winter boughs' snow, run off the
//! flows [`crate::windfall_effects::WindfallEffects`] sets each outdoor frame. Each live particle is answered as a
//! [`WindfallInstance`] for dfo-render's `windfall_pass`.
//!
//! The JS keeps its particles in Float32Arrays and does the arithmetic in doubles; so does this (f32 storage, f64
//! steps). Unity's noise module is the JS's own departure (three channels of sines), kept as written.

use crate::windfall_effects::Flow;

/// A system's fixed shape (WINDFALL_PARTICLE_SYSTEMS): its cap, its lifetime, size and spin ranges, its sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub max_particles: usize,
    pub lifetime: [f64; 2],
    pub size: [f64; 2],
    pub spin: [f64; 2],
    pub sheet: Option<[u32; 2]>,
}

pub const LEAVES: Shape =
    Shape { max_particles: 800, lifetime: [4.0, 8.0], size: [0.16, 0.34], spin: [-4.0, 4.0], sheet: Some([8, 8]) };
pub const AMBIENT_LEAVES: Shape =
    Shape { max_particles: 300, lifetime: [5.0, 10.0], size: [0.14, 0.3], spin: [-4.0, 4.0], sheet: Some([8, 8]) };
pub const SNOW: Shape =
    Shape { max_particles: 1800, lifetime: [3.0, 7.0], size: [0.05, 0.14], spin: [-2.0, 2.0], sheet: None };

/// WINDFALL_EMITTER: the box about the system's place, the noise's frequency and scroll.
pub const EMITTER_BOX: [f64; 3] = [30.0, 10.0, 20.0];
pub const NOISE_FREQUENCY: f64 = 0.35;
pub const NOISE_SCROLL: f64 = 0.25;

const TAU: f64 = std::f64::consts::PI * 2.0;

/// One particle as the pass draws it: its place, size, turn and its sheet's tile (-1: none, the snow's flake).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindfallInstance {
    pub at: [f32; 3],
    pub size: f32,
    pub rot: f32,
    pub tile: f32,
}

/// ParticleSystemSim: one system's live particles.
#[derive(Clone, Debug)]
pub struct ParticleSystem {
    pub shape: Shape,
    pos: Vec<f32>,
    age: Vec<f32>,
    life: Vec<f32>,
    size: Vec<f32>,
    rot: Vec<f32>,
    spin: Vec<f32>,
    tile: Vec<f32>,
    pub count: usize,
    owed: f64,
}

impl ParticleSystem {
    pub fn new(shape: Shape) -> Self {
        let n = shape.max_particles;
        let z = |k: usize| vec![0.0f32; n * k];
        ParticleSystem {
            shape,
            pos: z(3),
            age: z(1),
            life: z(1),
            size: z(1),
            rot: z(1),
            spin: z(1),
            tile: z(1),
            count: 0,
            owed: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.count = 0;
        self.owed = 0.0;
    }

    /// emitOne: one in the emitter's box about `at`, while there is room.
    fn emit_one(&mut self, at: [f64; 3], r: &mut dyn FnMut() -> f64) {
        if self.count >= self.shape.max_particles {
            return;
        }
        let i = self.count;
        self.count += 1;
        let s = self.shape;
        for k in 0..3 {
            self.pos[i * 3 + k] = (at[k] + (r() - 0.5) * EMITTER_BOX[k]) as f32;
        }
        self.age[i] = 0.0;
        self.life[i] = (s.lifetime[0] + (s.lifetime[1] - s.lifetime[0]) * r()) as f32;
        self.size[i] = (s.size[0] + (s.size[1] - s.size[0]) * r()) as f32;
        self.rot[i] = (r() * TAU) as f32;
        self.spin[i] = (s.spin[0] + (s.spin[1] - s.spin[0]) * r()) as f32;
        self.tile[i] = match s.sheet {
            Some([w, h]) => (r() * 0.999 * (w * h) as f64).floor() as f32,
            None => -1.0,
        };
    }

    /// step: the clear or the burst owed, the rate's emission, every particle aged and moved by the flow's velocity
    /// and the noise; `t` the systems' clock (the noise's scroll).
    pub fn step(&mut self, flow: &mut Flow, dt: f64, t: f64, r: &mut dyn FnMut() -> f64) {
        if flow.clear {
            self.clear();
            flow.clear = false;
        }
        if flow.emit > 0 {
            let at = flow.emit_at.unwrap_or(flow.position);
            while flow.emit > 0 {
                self.emit_one(at, r);
                flow.emit -= 1;
            }
            flow.emit_at = None;
        }
        self.owed += flow.rate * dt;
        while self.owed >= 1.0 {
            self.emit_one(flow.position, r);
            self.owed -= 1.0;
        }
        if flow.rate <= 0.0 {
            self.owed = 0.0;
        }
        let [vx, vy, vz] = flow.velocity;
        let ns = flow.noise_strength;
        let (f, sc) = (NOISE_FREQUENCY, t * NOISE_SCROLL);
        let mut w = 0;
        for i in 0..self.count {
            let age = self.age[i] as f64 + dt;
            if age >= self.life[i] as f64 {
                continue; // gone: the survivors close up behind it
            }
            let (x, y, z) = (self.pos[i * 3] as f64, self.pos[i * 3 + 1] as f64, self.pos[i * 3 + 2] as f64);
            let (px, py, pz) = (x * f, y * f, z * f);
            let nx = (py * 1.7 + pz * 2.3 + sc * TAU).sin() * 0.6 + (px * 0.9 - pz * 1.3 + sc * 3.1).sin() * 0.4;
            let ny = (pz * 1.9 + px * 1.1 + sc * 4.3).sin() * 0.6 + (py * 1.4 - px * 0.7 + sc * 2.2).sin() * 0.4;
            let nz = (px * 2.1 + py * 1.5 + sc * 3.7).sin() * 0.6 + (pz * 0.8 - py * 1.6 + sc * 2.9).sin() * 0.4;
            self.pos[w * 3] = (x + (vx + nx * ns) * dt) as f32;
            self.pos[w * 3 + 1] = (y + (vy + ny * ns) * dt) as f32;
            self.pos[w * 3 + 2] = (z + (vz + nz * ns) * dt) as f32;
            self.age[w] = age as f32;
            self.life[w] = self.life[i];
            self.size[w] = self.size[i];
            self.rot[w] = (self.rot[i] as f64 + self.spin[i] as f64 * dt) as f32;
            self.spin[w] = self.spin[i];
            self.tile[w] = self.tile[i];
            w += 1;
        }
        self.count = w;
    }

    /// Shift every particle with the floating origin.
    pub fn offset(&mut self, o: [f64; 3]) {
        for p in self.pos[..self.count * 3].chunks_exact_mut(3) {
            for (v, d) in p.iter_mut().zip(o) {
                *v = (*v as f64 + d) as f32;
            }
        }
    }

    /// write: the live particles as instances.
    pub fn instances(&self, out: &mut Vec<WindfallInstance>) {
        out.extend((0..self.count).map(|i| WindfallInstance {
            at: [self.pos[i * 3], self.pos[i * 3 + 1], self.pos[i * 3 + 2]],
            size: self.size[i],
            rot: self.rot[i],
            tile: self.tile[i],
        }));
    }
}

/// WindfallParticles' simulation: the three systems and their clock. The flows are WindfallEffects' `flows`
/// (leaves, ambient leaves, snow).
#[derive(Clone, Debug)]
pub struct WindfallParticles {
    pub systems: [ParticleSystem; 3],
    pub clock: f64,
}

impl Default for WindfallParticles {
    fn default() -> Self {
        WindfallParticles {
            systems: [ParticleSystem::new(LEAVES), ParticleSystem::new(AMBIENT_LEAVES), ParticleSystem::new(SNOW)],
            clock: 0.0,
        }
    }
}

impl WindfallParticles {
    /// step: a frame's simulation off the effects' flows; a hitch is never more than a tenth of a second of leaves.
    pub fn step(&mut self, flows: &mut [Flow; 3], dt: f64, r: &mut dyn FnMut() -> f64) {
        let d = dt.clamp(0.0, 0.1);
        self.clock += d;
        for (s, f) in self.systems.iter_mut().zip(flows.iter_mut()) {
            s.step(f, d, self.clock, r);
        }
    }

    pub fn clear(&mut self) {
        self.systems.iter_mut().for_each(ParticleSystem::clear);
    }

    pub fn offset_origin(&mut self, o: [f64; 3]) {
        self.systems.iter_mut().for_each(|s| s.offset(o));
    }

    pub fn live(&self) -> usize {
        self.systems.iter().map(|s| s.count).sum()
    }

    /// The draw's two lists: both leaf systems (in the season's sheet), then the snow.
    pub fn instances(&self) -> (Vec<WindfallInstance>, Vec<WindfallInstance>) {
        let (mut leaves, mut snow) = (Vec::new(), Vec::new());
        self.systems[0].instances(&mut leaves);
        self.systems[1].instances(&mut leaves);
        self.systems[2].instances(&mut snow);
        (leaves, snow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed sequence, as the JS test's injected random.
    fn seq() -> impl FnMut() -> f64 {
        let mut i = 0u32;
        move || {
            i += 1;
            ((i * 37) % 100) as f64 / 100.0
        }
    }

    #[test]
    fn a_burst_lands_in_its_box_and_rides_the_flow() {
        let mut p = WindfallParticles::default();
        let mut r = seq();
        let mut flows = [Flow::default(), Flow::default(), Flow::default()];
        flows[0].emit = 3;
        flows[0].emit_at = Some([10.0, 5.0, -2.0]);
        flows[0].velocity = [2.0, -0.5, 0.0];
        flows[0].noise_strength = 0.0;
        p.step(&mut flows, 0.05, &mut r);
        assert_eq!((p.live(), flows[0].emit, flows[0].emit_at), (3, 0, None));
        let (leaves, snow) = p.instances();
        assert!(snow.is_empty());
        // the first: r = 0.37, 0.74, 0.11 for the box, then life, size, rot, spin, tile
        let a = leaves[0];
        let x = (10.0 + (0.37 - 0.5) * 30.0) as f32;
        assert!(((a.at[0] as f64) - (x as f64 + 2.0 * 0.05)).abs() < 1e-5);
        assert!(((a.size as f64) - (0.16 + 0.18 * 0.85)).abs() < 1e-6);
        assert_eq!(a.tile, (0.96 * 0.999 * 64.0f64).floor() as f32);
    }

    #[test]
    fn twenty_frames_match_a_node_run_of_the_js() {
        // src/render/windfallParticles.js WindfallParticles(null, { random: seq }) stepped 20 x 0.05 s on these flows
        let mut p = WindfallParticles::default();
        let mut r = seq();
        let mut flows = [Flow::default(), Flow::default(), Flow::default()];
        for f in &mut flows {
            f.position = [3.0, 4.0, 5.0];
        }
        flows[0].rate = 30.0;
        flows[0].velocity = [2.0, -0.35, 1.0];
        flows[0].noise_strength = 1.2;
        flows[2].rate = 12.0;
        for _ in 0..20 {
            p.step(&mut flows, 0.05, &mut r);
        }
        let s = &p.systems[0];
        assert_eq!((s.count, p.systems[2].count), (30, 12));
        let js = [1.905_877_470_970_153_8, 5.724_364_280_700_684, -2.003_570_079_803_467, 0.777_474_820_613_861_1];
        for (k, v) in js.iter().enumerate() {
            assert_eq!(s.pos[k], *v as f32, "pos[{k}]");
        }
        assert_eq!((s.rot[0], s.tile[0]), (2.102_300_882_339_477_5f64 as f32, 61.0));
        let sp = [-4.746_011_734_008_789, 5.238_255_023_956_299, 14.956_267_356_872_559];
        for (k, v) in sp.iter().enumerate() {
            assert_eq!(p.systems[2].pos[k], *v as f32, "snow pos[{k}]");
        }
    }

    #[test]
    fn a_rate_emits_over_frames_and_the_old_ones_go() {
        let mut p = WindfallParticles::default();
        let mut r = seq();
        let mut flows = [Flow::default(), Flow::default(), Flow::default()];
        flows[2].rate = 40.0;
        for _ in 0..10 {
            p.step(&mut flows, 0.1, &mut r);
        }
        assert_eq!(p.systems[2].count, 40, "a second at 40 a second, none old enough to go");
        assert!(p.instances().1.iter().all(|i| i.tile == -1.0), "the snow wears no sheet");
        flows[2].rate = 0.0;
        for _ in 0..80 {
            p.step(&mut flows, 0.1, &mut r);
        }
        assert_eq!(p.live(), 0, "seven seconds at most");
        flows[0].rate = 20.0;
        p.step(&mut flows, 1.0, &mut r);
        assert_eq!(p.systems[0].count, 2, "a hitch is a tenth of a second");
        flows[0].clear = true;
        p.step(&mut flows, 0.0, &mut r);
        assert_eq!(p.systems[0].count, 0);
    }
}
