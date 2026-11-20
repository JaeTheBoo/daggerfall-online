//! Height samples for one map pixel: src/world/terrain/terrainSampler.js (DFU's DefaultTerrainSampler) and the
//! Perlin noise it reads (src/world/perlin.js). Every step is the JS's f64 arithmetic; a sample is stored as f32, as
//! the JS's Float32Array stores it.

use crate::HeightSource;

pub const HEIGHTMAP_DIMENSION: usize = 129;
pub const MAX_TERRAIN_HEIGHT: f64 = 1539.0;
/// The scale the game streams at (TERRAIN-SCALE1).
pub const STREAMING_TERRAIN_SCALE: f64 = 1.25;
const GLOBAL_SCALE: f64 = 0.025;
/// One map pixel's side in metres: WorldMapTerrainDim (32768) x GLOBAL_SCALE.
pub const TERRAIN_SIZE: f64 = 32768.0 * GLOBAL_SCALE;
const MAX_MAP_PIXEL_Y: i32 = 500;
pub(crate) const BASE_HEIGHT_SCALE: f64 = 8.0;
pub(crate) const NOISE_MAP_SCALE: f64 = 4.0;
pub(crate) const EXTRA_NOISE_SCALE: f64 = 10.0;
/// C#'s float `3.4f * 8`, as the JS's Math.fround keeps it.
pub const SCALED_OCEAN_ELEVATION: f64 = (3.4f32 * 8.0) as f64;
pub const SCALED_BEACH_ELEVATION: f64 = (5.0f32 * 8.0) as f64;

const PERM: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69,
    142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219,
    203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230,
    220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76,
    132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173,
    186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206,
    59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163,
    70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232,
    178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162,
    241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204,
    176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141,
    128, 195, 78, 66, 215, 61, 156, 180,
];

fn p(i: usize) -> usize {
    PERM[i & 255] as usize
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

fn grad(hash: usize, x: f64, y: f64) -> f64 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 {
        y
    } else if h == 12 || h == 14 {
        x
    } else {
        0.0
    };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// perlin.js perlinNoise: Ken Perlin's improved noise on z = 0, remapped to [0, 1].
pub fn perlin_noise(x: f64, y: f64) -> f64 {
    // JS's `Math.floor(x) & 255` is two's complement on int32; i64 agrees for every coordinate the world reaches.
    let xi = (x.floor() as i64 & 255) as usize;
    let yi = (y.floor() as i64 & 255) as usize;
    let x = x - x.floor();
    let y = y - y.floor();
    let (u, v) = (fade(x), fade(y));
    let a = p(xi) + yi;
    let b = p(xi + 1) + yi;
    let n = lerp(
        v,
        lerp(u, grad(p(a), x, y), grad(p(b), x - 1.0, y)),
        lerp(
            u,
            grad(p(a + 1), x, y - 1.0),
            grad(p(b + 1), x - 1.0, y - 1.0),
        ),
    );
    (n + 1.0) / 2.0
}

/// TerrainHelper.GetNoise's octave sum, before its clamp (0..1 for the sampler, -1..1 for the tiles).
pub(crate) fn octave_noise(
    x: f64,
    y: f64,
    mut frequency: f64,
    mut amplitude: f64,
    persistance: f64,
    octaves: u32,
    seed: f64,
) -> f64 {
    let mut v = 0.0;
    for _ in 0..octaves {
        v += perlin_noise(seed + x * frequency, seed + y * frequency) * amplitude;
        frequency *= 2.0;
        amplitude *= persistance;
    }
    v
}

/// TerrainHelper.CubicInterpolator.
pub(crate) fn cubic(v0: f64, v1: f64, v2: f64, v3: f64, frac: f64) -> f64 {
    let a = (v3 - v2) - (v0 - v1);
    let b = (v0 - v1) - a;
    let c = v2 - v0;
    a * (frac * frac * frac) + b * (frac * frac) + c * frac + v1
}

/// sampleKernel without landforms: one pixel's window reads done once, answering any (x, y) of its sample space as
/// the unrounded f64 the JS's closure returns.
pub struct Kernel {
    shm: Vec<u8>,
    lhm: Vec<u8>,
    px: i32,
    py: i32,
}

impl Kernel {
    pub fn new(ground: &impl HeightSource, px: i32, py: i32) -> Kernel {
        Kernel {
            shm: ground.small_window(px - 2, py - 2, 4),
            lhm: ground.large_window(px - 1, py, 3),
            px,
            py,
        }
    }

    fn shm(&self, r: usize, c: usize) -> f64 {
        self.shm[r + c * 4] as f64
    }

    fn lhm(&self, r: usize, c: usize) -> f64 {
        self.lhm[r + c * 9] as f64
    }

    fn base(&self, x: f64, y: f64) -> f64 {
        let span = (HEIGHTMAP_DIMENSION - 1) as f64;
        let (fx, fy) = (x / span, y / span);
        let row = |c| {
            cubic(
                self.shm(0, c),
                self.shm(1, c),
                self.shm(2, c),
                self.shm(3, c),
                fx,
            )
        };
        cubic(row(3), row(2), row(1), row(0), fy)
    }

    fn noise(&self, x: f64, y: f64) -> f64 {
        let div = (HEIGHTMAP_DIMENSION - 1) as f64 / 3.0;
        let (ix, iy) = ((x / div).floor(), (y / div).floor());
        let fx = (x - ix * div) / div;
        let fy = (y - iy * div) / div;
        let (ix, iy) = (ix as usize, iy as usize);
        let row = |j| {
            cubic(
                self.lhm(ix, iy + j),
                self.lhm(ix + 1, iy + j),
                self.lhm(ix + 2, iy + j),
                self.lhm(ix + 3, iy + j),
                fx,
            )
        };
        cubic(row(0), row(1), row(2), row(3), fy)
    }

    /// The normalized sample at (x, y), 0..1.
    pub fn sample(&self, x: i32, y: i32) -> f64 {
        let (fx, fy) = (x as f64, y as f64);
        let mut h = self.base(fx, fy) * BASE_HEIGHT_SCALE;
        h += self.noise(fx, fy) * NOISE_MAP_SCALE;
        let span = (HEIGHTMAP_DIMENSION - 1) as i32;
        let nx = (self.px * span + x) as f64;
        let ny = ((MAX_MAP_PIXEL_Y - self.py) * span + y) as f64;
        let low = octave_noise(nx, ny, 0.3, 0.5, 0.5, 1, 0.0).clamp(0.0, 1.0);
        let high = octave_noise(nx, ny, 0.9, 0.5, 0.5, 1, 0.0).clamp(0.0, 1.0);
        h += low * high * EXTRA_NOISE_SCALE;
        if h < SCALED_OCEAN_ELEVATION {
            h = SCALED_OCEAN_ELEVATION;
        }
        (h / MAX_TERRAIN_HEIGHT).clamp(0.0, 1.0)
    }
}

/// generateSamples: 129 x 129 samples, sample(x, y) at `[x * 129 + y]`.
pub fn generate_samples(ground: &impl HeightSource, px: i32, py: i32) -> Vec<f32> {
    let k = Kernel::new(ground, px, py);
    let d = HEIGHTMAP_DIMENSION as i32;
    (0..d)
        .flat_map(|x| (0..d).map(move |y| (x, y)))
        .map(|(x, y)| k.sample(x, y) as f32)
        .collect()
}

/// ghostSampler: a coordinate past the pixel's edge answered by the neighbour's kernel (map Y runs south, so y < 0
/// is the pixel to the south, py + 1). Neighbour kernels are built on first use.
pub struct Ghost<'a, G: HeightSource> {
    ground: &'a G,
    px: i32,
    py: i32,
    kernels: Vec<((i32, i32), Kernel)>,
}

impl<'a, G: HeightSource> Ghost<'a, G> {
    pub fn new(ground: &'a G, px: i32, py: i32) -> Self {
        Ghost {
            ground,
            px,
            py,
            kernels: Vec::new(),
        }
    }

    pub fn sample(&mut self, mut x: i32, mut y: i32) -> f64 {
        let span = (HEIGHTMAP_DIMENSION - 1) as i32;
        let (mut dx, mut dy) = (0, 0);
        if x < 0 {
            dx = -1;
            x += span;
        } else if x > span {
            dx = 1;
            x -= span;
        }
        if y < 0 {
            dy = 1;
            y += span;
        } else if y > span {
            dy = -1;
            y -= span;
        }
        let i = match self.kernels.iter().position(|(k, _)| *k == (dx, dy)) {
            Some(i) => i,
            None => {
                self.kernels.push((
                    (dx, dy),
                    Kernel::new(self.ground, self.px + dx, self.py + dy),
                ));
                self.kernels.len() - 1
            }
        };
        self.kernels[i].1.sample(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perlin_is_in_range_and_tiles_every_256() {
        for i in 0..200 {
            let (x, y) = (i as f64 * 0.375 - 70.0, i as f64 * 1.125 - 9.0); // exact binary fractions
            let n = perlin_noise(x, y);
            assert!((0.0..=1.0).contains(&n));
            assert_eq!(n, perlin_noise(x + 256.0, y - 512.0));
        }
        // whole lattice points are 0 noise, 0.5 after the remap
        assert_eq!(perlin_noise(3.0, -7.0), 0.5);
    }

    #[test]
    fn the_float_thresholds_are_csharps() {
        assert_eq!(SCALED_OCEAN_ELEVATION, 27.200000762939453);
        assert_eq!(SCALED_BEACH_ELEVATION, 40.0);
        assert_eq!(TERRAIN_SIZE, 819.2);
    }
}
