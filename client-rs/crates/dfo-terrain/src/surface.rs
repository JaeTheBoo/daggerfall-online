//! The height grid and its indices: src/world/terrain/terrainSurface.js buildTerrainGrid / buildTerrainIndices, with
//! terrainGen.js restrideGrid's ghost rows for the edge normals. Stride 1 is the near grid (129 x 129); a larger
//! stride is the far ring's coarser grid plus a skirt hung TERRAIN_SKIRT_DEPTH under its edge.

use crate::sampler::{
    Ghost, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE,
};
use crate::HeightSource;

pub const TERRAIN_SKIRT_DEPTH: f64 = 40.0;

/// V8's Math.hypot (max-scaled, Kahan-summed), so a normal rounds as the JS's does.
fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    hypot(&[a, b, c])
}

/// V8's Math.hypot over any count of arguments (a zero argument is a step of its own, so the count matters).
pub(crate) fn hypot(args: &[f64]) -> f64 {
    // no Vec: the grid's normals call this per vertex
    let max = args.iter().map(|a| a.abs()).fold(0.0, f64::max);
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for x in args {
        let n = x.abs() / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

/// Positions and normals in the pixel's own frame: x and z in 0..819.2 m, y up.
pub struct Grid {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
}

/// restrideGrid without landforms, meets or a water bed: the grid at `stride` (1, 2, 4, 8, ...) over `samples`
/// (generateSamples' layout), its edge normals read off the neighbours' kernels.
pub fn build_grid(
    ground: &impl HeightSource,
    px: i32,
    py: i32,
    samples: &[f32],
    stride: usize,
) -> Grid {
    let h = HEIGHTMAP_DIMENSION as i32;
    let cell = TERRAIN_SIZE / (HEIGHTMAP_DIMENSION - 1) as f64;
    let world_height = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let mut ghost = Ghost::new(ground, px, py);
    let mut at = |x: i32, z: i32| {
        if x < 0 || x >= h || z < 0 || z >= h {
            return ghost.sample(x, z) * world_height;
        }
        samples[(x * h + z) as usize] as f64 * world_height
    };
    let s = stride as i32;
    let g = (h - 1) / s + 1;
    let skirt = if stride > 1 { g as usize * 4 } else { 0 };
    let n = g as usize * g as usize + skirt;
    let mut positions = Vec::with_capacity(n * 3);
    let mut normals = Vec::with_capacity(n * 3);
    for zi in 0..g {
        for xi in 0..g {
            let (x, z) = (xi * s, zi * s);
            positions.extend([
                (x as f64 * cell) as f32,
                at(x, z) as f32,
                (z as f64 * cell) as f32,
            ]);
            let nx = at(x - s, z) - at(x + s, z);
            let nz = at(x, z - s) - at(x, z + s);
            let ny = 2.0 * cell * stride as f64;
            let l = hypot3(nx, ny, nz);
            normals.extend([(nx / l) as f32, (ny / l) as f32, (nz / l) as f32]);
        }
    }
    if skirt > 0 {
        for e in 0..4 {
            for i in 0..g {
                let src = edge_vertex(e, i, g) as usize * 3;
                let p = [positions[src], positions[src + 1], positions[src + 2]];
                positions.extend([p[0], (p[1] as f64 - TERRAIN_SKIRT_DEPTH) as f32, p[2]]);
                let nm = [normals[src], normals[src + 1], normals[src + 2]];
                normals.extend(nm);
            }
        }
    }
    Grid { positions, normals }
}

/// The skirt's walk: south row, north row, west column, east column (corners twice).
pub(crate) fn edge_vertex(edge: usize, i: i32, g: i32) -> i32 {
    match edge {
        0 => i,
        1 => (g - 1) * g + i,
        2 => i * g,
        _ => i * g + (g - 1),
    }
}

/// buildTerrainIndices: two triangles a cell, diagonal (x, z) to (x + 1, z + 1); past stride 1 the skirt's quads in
/// both windings.
pub fn build_indices(stride: usize) -> Vec<u32> {
    let g = ((HEIGHTMAP_DIMENSION - 1) / stride + 1) as u32;
    let q = g - 1;
    let mut out = Vec::new();
    for z in 0..q {
        for x in 0..q {
            let i0 = z * g + x;
            let (i1, i2) = (i0 + 1, i0 + g);
            out.extend([i0, i2, i2 + 1, i0, i2 + 1, i1]);
        }
    }
    if stride > 1 {
        for e in 0..4 {
            let base = g * g + e as u32 * g;
            for i in 0..q {
                let (t0, t1) = (
                    edge_vertex(e, i as i32, g as i32) as u32,
                    edge_vertex(e, i as i32 + 1, g as i32) as u32,
                );
                let (b0, b1) = (base + i, base + i + 1);
                out.extend([t0, b0, b1, t0, b1, t1, t0, b1, b0, t0, t1, b1]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hypot_matches_plain_sqrt_on_easy_values() {
        assert_eq!(hypot3(3.0, 4.0, 0.0), 5.0);
        assert_eq!(hypot3(0.0, 0.0, 0.0), 0.0);
        assert_eq!(hypot3(-2.0, 3.0, 6.0), 7.0);
    }

    #[test]
    fn index_counts() {
        assert_eq!(build_indices(1).len(), 128 * 128 * 6);
        assert_eq!(build_indices(4).len(), 32 * 32 * 6 + 32 * 4 * 12);
    }
}
