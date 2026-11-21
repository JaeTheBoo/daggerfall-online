//! Whether the terrain cell under a point of a map pixel is dry at all four corners (src/world/dryGround.js): the
//! pixel's kernel (dfo-terrain `sampler::Kernel`, landforms aside) read as the pixel stores its samples (f32), its
//! height the tile job's. The last `keep` pixels' kernels are kept.

use dfo_terrain::sampler::{Kernel, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_OCEAN_ELEVATION};
use dfo_terrain::HeightSource;
use indexmap::IndexMap;

/// createDryGround over a WOODS.
pub struct DryGround<G> {
    ground: G,
    keep: usize,
    kernels: IndexMap<(i64, i64), Kernel>,
}

/// sampleHeight then isWaterHeight on a stored (f32) sample.
fn wet(k: &Kernel, x: i32, y: i32) -> bool {
    let s = k.sample(x, y) as f32;
    let h = (f64::from(s) * MAX_TERRAIN_HEIGHT) as f32;
    f64::from(h) <= SCALED_OCEAN_ELEVATION
}

impl<G: HeightSource> DryGround<G> {
    pub fn new(ground: G, keep: usize) -> Self {
        Self { ground, keep, kernels: IndexMap::new() }
    }

    /// The point `fx` east and `fz` north across pixel (`px`, `py`): is its cell dry at all four corners.
    pub fn dry(&mut self, px: i64, py: i64, fx: f64, fz: f64) -> bool {
        let span = (HEIGHTMAP_DIMENSION - 1) as f64;
        if !self.kernels.contains_key(&(px, py)) {
            if self.kernels.len() >= self.keep {
                self.kernels.shift_remove_index(0);
            }
            let k = Kernel::new(&self.ground, px as i32, py as i32);
            self.kernels.insert((px, py), k);
        }
        let k = &self.kernels[&(px, py)];
        let x0 = (fx * span).floor().clamp(0.0, span - 1.0) as i32;
        let y0 = (fz * span).floor().clamp(0.0, span - 1.0) as i32;
        !wet(k, x0, y0) && !wet(k, x0 + 1, y0) && !wet(k, x0, y0 + 1) && !wet(k, x0 + 1, y0 + 1)
    }
}
