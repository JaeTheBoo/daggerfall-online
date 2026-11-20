//! Rain and snow, the classic lane of src/render/precipitation.js (PRECIP_VS + PRECIP_FS): a fixed particle volume
//! that wraps round the camera, animated in the shader. This file holds the profiles, the seed volume and the fall's
//! clock; `fx.rs` draws it with `shaders/precip.wgsl`.
//!
//! Left out (named): the enhanced lane's program (LAB_WX_VS/FS: 26,000 drops, the integrated wind, the building
//! shelters), Dynamic Skies' pixel snow and the snow-share mix (drawFall), all of which the classic lane never draws.

/// What falls. A storm shares the rain's look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrecipMode {
    Rain,
    Snow,
}

/// One profile: the wrap volume, the fall, the drift and slant, the quad size, the colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrecipProfile {
    pub count: u32,
    pub box_size: [f32; 3],
    pub fall: f32,
    pub drift: f32,
    pub slant: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

/// DFU's Rain_Particles_Splash cap, the one value of the profiles anchored in DFU.
pub const PRECIP_MAX_PARTICLES: u32 = 1000;
pub const RAIN: PrecipProfile = PrecipProfile {
    count: PRECIP_MAX_PARTICLES,
    box_size: [50.0, 30.0, 50.0],
    fall: 22.0,
    drift: 0.0,
    slant: [2.5, 1.2],
    size: [0.02, 0.45],
    color: [0.55, 0.62, 0.72, 0.35],
};
pub const SNOW: PrecipProfile = PrecipProfile {
    count: 800,
    box_size: [45.0, 28.0, 45.0],
    fall: 1.6,
    drift: 0.8,
    slant: [0.3, 0.2],
    size: [0.07, 0.07],
    color: [1.0, 1.0, 1.0, 0.85],
};

impl PrecipMode {
    pub fn profile(self) -> &'static PrecipProfile {
        match self {
            PrecipMode::Rain => &RAIN,
            PrecipMode::Snow => &SNOW,
        }
    }
}

/// The volume's vertices (seed xyz, corner xy; four a particle) and indices, from the JS's LCG, so the volume is
/// the JS's own on every load.
pub fn seed_volume() -> (Vec<f32>, Vec<u32>) {
    let n = RAIN.count.max(SNOW.count) as usize;
    const CORNERS: [[f32; 2]; 4] = [[-0.5, -0.5], [-0.5, 0.5], [0.5, 0.5], [0.5, -0.5]];
    let mut s: u32 = 1;
    let mut rand = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s as f64 / 4294967296.0) as f32
    };
    let mut verts = Vec::with_capacity(n * 20);
    let mut idx = Vec::with_capacity(n * 6);
    for i in 0..n {
        let seed = [rand(), rand(), rand()];
        for c in CORNERS {
            verts.extend_from_slice(&seed);
            verts.extend_from_slice(&c);
        }
        let b = (i * 4) as u32;
        idx.extend_from_slice(&[b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    (verts, idx)
}

/// After this long off the screen the next fall starts a fresh clock (PRECIP_REST_S).
pub const PRECIP_REST_S: f64 = 10.0;
/// A fall that never pauses re-origins here, before float32 time loses the drops' step (PRECIP_CLOCK_MAX_S).
pub const PRECIP_CLOCK_MAX_S: f64 = 3600.0;

/// The fall's own clock (PrecipitationRenderer.clock): the host's seconds counted from an origin that moves only
/// where nobody sees the field jump.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrecipClock {
    t0: Option<f64>,
    last: f64,
}

impl PrecipClock {
    pub fn seconds(&mut self, now: f64) -> f32 {
        let restart = match self.t0 {
            None => true,
            Some(t0) => now < self.last || now - self.last > PRECIP_REST_S || now - t0 >= PRECIP_CLOCK_MAX_S,
        };
        if restart {
            self.t0 = Some(now);
        }
        self.last = now;
        (now - self.t0.unwrap_or(now)) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_matches_the_js_lcg() {
        let (v, i) = seed_volume();
        assert_eq!(v.len(), 1000 * 20);
        assert_eq!(i.len(), 6000);
        // s = 1 * 1664525 + 1013904223 = 1015568748; / 2^32
        assert!((v[0] - 1015568748.0 / 4294967296.0).abs() < 1e-7);
        assert_eq!(&v[3..5], &[-0.5, -0.5]);
        assert_eq!(&i[..6], &[0, 2, 1, 0, 3, 2]);
    }

    #[test]
    fn clock_reorigins_after_a_rest() {
        let mut c = PrecipClock::default();
        assert_eq!(c.seconds(100.0), 0.0);
        assert_eq!(c.seconds(105.0), 5.0);
        assert_eq!(c.seconds(120.0), 0.0); // 15 s off the screen
        assert_eq!(c.seconds(119.0), 0.0); // a clock that ran backwards
        assert_eq!(c.seconds(119.0 + 3600.0 - 1.0), 0.0); // the jump is past the rest too
    }
}
