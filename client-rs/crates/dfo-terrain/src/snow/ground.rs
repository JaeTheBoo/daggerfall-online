//! The ground the snow stands on (src/systems/snowfall/snowGroundLaw.js): a built pixel's drawn height, normal and
//! bareness, over the pixel's own fields: its samples at its ring's stride (src/world/terrain/terrainSurface.js), its grass normals, the
//! bed carved under its water and the Deep Waters floor (no snow lies on the carved sea). `floors` is the host's Deep
//! Waters switch: off, a carved pixel reads as the terrain's own. Also the streaming world's frame the snow host
//! turns scene points with.

use crate::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use crate::seafloor::{carved_floor_local_y, FloorHeights};
use dfo_mw::jsmath::hypot;

/// The Deep Waters carve of a pixel: its hole mask and, when built, its floor.
#[derive(Clone, Debug, Default)]
pub struct SnowDeepWaters {
    pub holes: Option<Vec<u8>>,
    pub floor: Option<FloorHeights>,
}

/// What the ground laws read of a built pixel, and nothing else (snowGroundSnapshot's record).
#[derive(Clone, Debug, Default)]
pub struct SnowGround {
    /// The pixel's height samples, sample (x, z) at x * 129 + z, normalized.
    pub samples: Vec<f32>,
    /// The ring class the pixel is drawn at (`_stride`).
    pub stride: usize,
    /// The grass's stride-1 grid normals, vertex (xi, zi) at (zi * 129 + xi) * 3.
    pub ground_normals: Option<Vec<f32>>,
    /// The bed carved under the pixel's water, at its stride, x fastest.
    pub bed_depths: Option<Vec<f32>>,
    pub deep_waters: Option<SnowDeepWaters>,
}

fn carved(dw: &SnowDeepWaters, lx: f64, lz: f64) -> Option<f64> {
    carved_floor_local_y(dw.holes.as_deref()?, dw.floor.as_ref()?, lx, lz)
}

/// The drawn ground's y in a pixel's frame: the Deep Waters floor where it is drawn, else the ground the pixel draws
/// at its stride less the bed carved under its water.
pub fn snow_ground_height(p: &SnowGround, floors: bool, lx: f64, lz: f64) -> f64 {
    if floors {
        if let Some(f) = p.deep_waters.as_ref().and_then(|dw| carved(dw, lx, lz)) {
            return f;
        }
    }
    drawn_ground_at(&p.samples, lx, lz, p.stride.max(1), p.bed_depths.as_deref())
}

/// The drawn ground's unit normal there.
pub fn snow_ground_normal(p: &SnowGround, lx: f64, lz: f64) -> [f64; 3] {
    let stride = p.stride.max(1);
    match &p.ground_normals {
        Some(n) if stride == 1 => surface_normal_at(n, lx, lz),
        _ => surface_normal_from_samples(&p.samples, lx, lz, stride),
    }
}

/// The carved sea has no ground to lie on.
pub fn snow_ground_bare(p: &SnowGround, lx: f64, lz: f64) -> bool {
    p.deep_waters.as_ref().is_some_and(|dw| carved(dw, lx, lz).is_some())
}

/// The map pixel column under a scene x (`mx` the streaming world's map origin, `cx` its compensation, `size` a
/// pixel's side).
pub fn snow_pixel_x(mx: i32, cx: f64, size: f64, x: f64) -> i32 {
    mx + ((x - cx) / size).floor() as i32
}
/// The map pixel row under a scene z (rows run north to south).
pub fn snow_pixel_y(my: i32, cz: f64, size: f64, z: f64) -> i32 {
    my - ((z - cz) / size).floor() as i32
}
/// A scene point in global metres (WorldX / SceneMapRatio).
pub fn snow_global_of(mx: i32, my: i32, cx: f64, cz: f64, size: f64, x: f64, z: f64) -> [f64; 2] {
    [mx as f64 * size + (x - cx), (499 - my) as f64 * size + (z - cz)]
}

// ---- src/world/terrain/terrainSurface.js: the drawn surface at a stride, its normals and a grid's value on it ----

const H_DIM: usize = HEIGHTMAP_DIMENSION;

fn sample_at(data: &[f32], x: i64, z: i64) -> f64 {
    let d = H_DIM as i64;
    data[(x.clamp(0, d - 1) * d + z.clamp(0, d - 1)) as usize] as f64
}

/// The quad under (lx, lz) at `quad` world units and its last index, and the point's place in it.
fn quad_of(lx: f64, lz: f64, quad: f64, last: i64) -> (i64, i64, f64, f64) {
    let qx = ((lx / quad).floor()).clamp(0.0, last as f64) as i64;
    let qz = ((lz / quad).floor()).clamp(0.0, last as f64) as i64;
    (qx, qz, lx / quad - qx as f64, lz / quad - qz as f64)
}

/// The two planes of a quad cut on the (x, z)-(x+1, z+1) diagonal: az >= ax is the i0, i2, i3 half.
fn cut(v00: f64, v10: f64, v01: f64, v11: f64, ax: f64, az: f64) -> f64 {
    if az >= ax {
        v00 + az * (v01 - v00) + ax * (v11 - v01)
    } else {
        v00 + ax * (v10 - v00) + az * (v11 - v10)
    }
}

/// surfaceHeightAt: the height of the drawn triangles at a pixel-local point, at the ring's stride.
pub fn surface_height_at(data: &[f32], lx: f64, lz: f64, stride: usize) -> f64 {
    let world_height = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let quad = (TERRAIN_SIZE / (H_DIM - 1) as f64) * stride as f64;
    let last = ((H_DIM - 1) / stride) as i64 - 1;
    let (qx, qz, ax, az) = quad_of(lx, lz, quad, last);
    let s = stride as i64;
    let (x0, z0) = (qx * s, qz * s);
    let (x1, z1) = (x0 + s, z0 + s);
    let h =
        cut(sample_at(data, x0, z0), sample_at(data, x1, z0), sample_at(data, x0, z1), sample_at(data, x1, z1), ax, az);
    h * world_height
}

/// drawnGroundAt: the ground a built pixel draws at its ring class, less the bed carved under its water.
pub fn drawn_ground_at(data: &[f32], lx: f64, lz: f64, stride: usize, carve: Option<&[f32]>) -> f64 {
    let h = surface_height_at(data, lx, lz, stride);
    let Some(carve) = carve else { return h };
    let g = (H_DIM - 1) / stride + 1;
    h - grid_value_at(carve, g, g, (TERRAIN_SIZE / (H_DIM - 1) as f64) * stride as f64, lx, lz)
}

/// surfaceNormalAt: the stride-1 grid's vertex normals interpolated over the triangle under (lx, lz), normalised.
pub fn surface_normal_at(normals: &[f32], lx: f64, lz: f64) -> [f64; 3] {
    let g = H_DIM;
    let quad = TERRAIN_SIZE / (g - 1) as f64;
    let (qx, qz, ax, az) = quad_of(lx, lz, quad, g as i64 - 2);
    let i00 = (qz as usize * g + qx as usize) * 3;
    let (i10, i01) = (i00 + 3, i00 + g * 3);
    let i11 = i01 + 3;
    let n = |i: usize| normals[i] as f64;
    let mut out = [0.0; 3];
    let mut l2 = 0.0;
    for (c, o) in out.iter_mut().enumerate() {
        let v = cut(n(i00 + c), n(i10 + c), n(i01 + c), n(i11 + c), ax, az);
        *o = v;
        l2 += v * v;
    }
    normalise(out, l2)
}

fn normalise(mut out: [f64; 3], l2: f64) -> [f64; 3] {
    let l = l2.sqrt();
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    for o in &mut out {
        *o /= l;
    }
    out
}

/// surfaceNormalFromSamples: surfaceNormalAt's interpolation over the vertex normals the grid makes at the stride
/// (central differences at the stride's own span, the pixel's edge one-sided), for a pixel that keeps none.
pub fn surface_normal_from_samples(data: &[f32], lx: f64, lz: f64, stride: usize) -> [f64; 3] {
    let cell = TERRAIN_SIZE / (H_DIM - 1) as f64;
    let lift = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let quad = cell * stride as f64;
    let last = ((H_DIM - 1) / stride) as i64 - 1;
    let (qx, qz, ax, az) = quad_of(lx, lz, quad, last);
    let ny = 2.0 * cell * stride as f64;
    let s = stride as i64;
    let mut vn = [0.0f64; 12];
    for c in 0..4 {
        let x = (qx + (c & 1)) * s;
        let z = (qz + (c >> 1)) * s;
        let nx = sample_at(data, x - s, z) * lift - sample_at(data, x + s, z) * lift;
        let nz = sample_at(data, x, z - s) * lift - sample_at(data, x, z + s) * lift;
        let l = hypot(&[nx, ny, nz]);
        let c = c as usize;
        vn[c * 3] = nx / l;
        vn[c * 3 + 1] = ny / l;
        vn[c * 3 + 2] = nz / l;
    }
    let mut out = [0.0; 3];
    let mut l2 = 0.0;
    for (c, o) in out.iter_mut().enumerate() {
        let v = cut(vn[c], vn[3 + c], vn[6 + c], vn[9 + c], ax, az);
        *o = v;
        l2 += v * v;
    }
    normalise(out, l2)
}

/// gridValueAt: a per-vertex value of a grid in the terrain's order (x fastest, `gx` vertices a row, `cell` world
/// units apart) read on the triangle under (lx, lz).
pub fn grid_value_at(values: &[f32], gx: usize, gz: usize, cell: f64, lx: f64, lz: f64) -> f64 {
    let qx = (lx / cell).floor().clamp(0.0, gx as f64 - 2.0) as usize;
    let qz = (lz / cell).floor().clamp(0.0, gz as f64 - 2.0) as usize;
    let (ax, az) = (lx / cell - qx as f64, lz / cell - qz as f64);
    let i = qz * gx + qx;
    let v = |k: usize| values[k] as f64;
    cut(v(i), v(i + 1), v(i + gx), v(i + gx + 1), ax, az)
}
