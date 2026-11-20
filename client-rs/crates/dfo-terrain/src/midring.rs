//! src/world/terrain/midRingGrid.js: the middle ring's ground past the streamed grid - the streamed kernel's own
//! heights at [`MID_SUB`] cells a pixel side, [`MID_RADIUS`] pixels round its base - and the far field past the far ring,
//! the heightmap a cell of [`FAR_CELL`] pixels at a time out to [`FAR_RADIUS`] cells. The ring leaves out a pixel's own
//! build (a town's flattening, a road's bed, the trees): it is the land.
//!
//! Without the landforms: the kernel is [`Kernel`]'s (no landforms' shaping) and a far cell's ground is the node's
//! ground with no lift (the JS's `landforms = null`, `relief = false`), until the landforms are ported.

use crate::continent::large_of_byte;
use crate::sampler::{
    Kernel, BASE_HEIGHT_SCALE, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, NOISE_MAP_SCALE, SCALED_OCEAN_ELEVATION,
    STREAMING_TERRAIN_SCALE, TERRAIN_SIZE,
};
use crate::surface::hypot;
use crate::HeightSource;

/// The middle ring's radius in map pixels round its base.
pub const MID_RADIUS: i32 = 14;
/// Cells a pixel side: a vertex every 102.4 m.
pub const MID_SUB: i32 = 8;
/// How far (pixels) the traveller drifts from the base before the ring is built again.
pub const MID_REBUILD_DRIFT: i32 = 3;

/// Vertices a side of a ring of `radius` pixels at `sub` cells a pixel.
pub fn mid_ring_side(radius: i32, sub: i32) -> usize {
    ((2 * radius + 1) * sub + 1) as usize
}

/// A pixel's own samples for the ring: (sub + 1)^2, row j (north) by column i (east), its kernel at whole samples
/// (i, j) x the step, in world units.
pub fn mid_ring_pixel(woods: &impl HeightSource, px: i32, py: i32, sub: i32) -> Vec<f32> {
    let span = HEIGHTMAP_DIMENSION as i32 - 1;
    // shortcut: whole steps only (sub divides 128, as MID_SUB does); a fractional step needs the kernel's f64 sample
    assert!(span % sub == 0, "sub {sub} must divide {span}");
    let (step, world, w) = (span / sub, MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, (sub + 1) as usize);
    let kernel = Kernel::new(woods, px, py);
    let mut out = vec![0f32; w * w];
    for j in 0..=sub {
        for i in 0..=sub {
            out[j as usize * w + i as usize] = (kernel.sample(i * step, j * step) * world) as f32;
        }
    }
    out
}

/// The vertex rows a band of the ring's pixel rows [pj0, pj1) holds.
pub fn mid_ring_band_rows(pj0: i32, pj1: i32, radius: i32, sub: i32) -> usize {
    ((pj1 - pj0) * sub + i32::from(pj1 == 2 * radius + 1)) as usize
}

/// buildMidRingHeights: the ring's values row by row from its south-west corner, vertex (gx, gz) the pixel
/// (baseX - radius + gx / sub, baseY + radius - gz / sub) at its own sample (gx % sub, gz % sub); each vertex read once,
/// from the pixel it opens. `rows` a band of pixel rows (all with None); `pixel` a pixel's (sub + 1)^2 samples
/// ([`mid_ring_pixel`], or a pixel's water flags laid the same way).
pub fn build_mid_ring<T: Copy + Default>(
    base_x: i32,
    base_y: i32,
    radius: i32,
    sub: i32,
    rows: Option<(i32, i32)>,
    mut pixel: impl FnMut(i32, i32) -> Vec<T>,
) -> Vec<T> {
    let n = 2 * radius + 1;
    let (side, w) = ((n * sub + 1) as usize, (sub + 1) as usize);
    let (pj0, pj1) = rows.unwrap_or((0, n));
    let mut out = vec![T::default(); mid_ring_band_rows(pj0, pj1, radius, sub) * side];
    for pj in pj0..pj1 {
        let py = base_y + radius - pj;
        for pi in 0..n {
            let own = pixel(base_x - radius + pi, py);
            let last_i = if pi == n - 1 { sub } else { sub - 1 };
            let last_j = if pj == n - 1 { sub } else { sub - 1 };
            for j in 0..=last_j {
                let row = ((pj - pj0) * sub + j) as usize * side + (pi * sub) as usize;
                for i in 0..=last_i as usize {
                    out[row + i] = own[j as usize * w + i];
                }
            }
        }
    }
    out
}

/// A cell of FAR_CELL pixels a side.
pub const FAR_CELL: i32 = 8;
/// The far field's radius in cells round its base cell.
pub const FAR_RADIUS: i32 = 60;
/// How far (cells) the traveller drifts from the base cell before the far field is built again.
pub const FAR_REBUILD_DRIFT: i32 = 2;
/// The pixels of a cell its sea is read at, each way (nine a cell).
pub const FAR_SAMPLES: [i32; 3] = [1, 4, 6];
/// A cell's climate left to the main thread's own reader.
pub const FAR_CLIMATE_ASK: u8 = 255;

/// Vertices a side of the far field: a vertex a cell, on the cell's own centre.
pub fn far_field_side(radius: i32) -> usize {
    (2 * radius + 1) as usize
}

/// src/world/landforms.js nodeGround without the lift: the kernel's ground at a byte's own node (the large map by its law of
/// the small byte), held to the sea and to DFU's ceiling, kernel units.
pub fn node_ground(byte: f64) -> f64 {
    let h = byte * BASE_HEIGHT_SCALE + large_of_byte(byte) * NOISE_MAP_SCALE;
    h.clamp(SCALED_OCEAN_ELEVATION, MAX_TERRAIN_HEIGHT)
}

/// farFieldCell (relief off): [its vertex's byte, its samples at or under the sea's byte, its centre's climate, its
/// vertex's ground in world units]. `climate_at` answers the centre pixel's climate, or None.
pub fn far_field_cell(
    woods: &impl HeightSource,
    cx: i32,
    cy: i32,
    cell: i32,
    sea_byte: u8,
    climate_at: Option<&dyn Fn(i32, i32) -> Option<u8>>,
) -> (u8, u8, u8, f32) {
    let mut n = 0;
    for v in FAR_SAMPLES {
        for u in FAR_SAMPLES {
            if woods.height(cx * cell + u, cy * cell + v) <= sea_byte {
                n += 1;
            }
        }
    }
    let (nx, ny) = (cx * cell + cell / 2 - 1, cy * cell + cell / 2 - 1);
    let byte = woods.height(nx, ny);
    let c = climate_at.and_then(|f| f(cx * cell + cell / 2, cy * cell + cell / 2)).unwrap_or(FAR_CLIMATE_ASK);
    (byte, n, c, (node_ground(byte as f64) * STREAMING_TERRAIN_SCALE) as f32)
}

/// buildFarFieldBytes' arrays: each cell's vertex byte, sea count, climate and ground.
#[derive(Debug, Default, PartialEq)]
pub struct FarField {
    pub high: Vec<u8>,
    pub low: Vec<u8>,
    pub clim: Vec<u8>,
    pub ground: Vec<f32>,
}

/// buildFarFieldBytes: the far field's cells round (base_cx, base_cy), row by row from the north-west; `rows` a band
/// of the field's rows (all with None); `cell_at` a cell's answer ([`far_field_cell`], or a kept copy).
pub fn build_far_field(
    base_cx: i32,
    base_cy: i32,
    radius: i32,
    rows: Option<(i32, i32)>,
    mut cell_at: impl FnMut(i32, i32) -> (u8, u8, u8, f32),
) -> FarField {
    let side = far_field_side(radius) as i32;
    let (j0, j1) = rows.unwrap_or((0, side));
    let mut f = FarField::default();
    for j in j0..j1 {
        for i in 0..side {
            let (m, n, c, g) = cell_at(base_cx - radius + i, base_cy - radius + j);
            f.high.push(m);
            f.low.push(n);
            f.clim.push(c);
            f.ground.push(g);
        }
    }
    f
}

/// midRingNormals: the ring's normals off its heights by central differences at its own cell (one-sided at its rim),
/// the streamed grid's own law; rows [z0, z1) into `out` (side * side * 3).
pub fn mid_ring_normals(heights: &[f32], side: usize, sub: i32, out: &mut [f32], z0: usize, z1: usize) {
    let cell = TERRAIN_SIZE / sub as f64;
    let last = side as i64 - 1;
    let h = |x: i64, z: i64| heights[(z.clamp(0, last) * side as i64 + x.clamp(0, last)) as usize] as f64;
    for z in z0 as i64..z1 as i64 {
        for x in 0..side as i64 {
            let (nx, nz, ny) = (h(x - 1, z) - h(x + 1, z), h(x, z - 1) - h(x, z + 1), 2.0 * cell);
            let l = hypot(&[nx, ny, nz]);
            let o = (z as usize * side + x as usize) * 3;
            out[o] = (nx / l) as f32;
            out[o + 1] = (ny / l) as f32;
            out[o + 2] = (nz / l) as f32;
        }
    }
}
