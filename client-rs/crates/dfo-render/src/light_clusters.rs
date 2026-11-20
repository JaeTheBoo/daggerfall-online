//! Port of src/render/lightClusters.js: clustered lights (LC1). The view frustum is cut into CLUSTER_X x CLUSTER_Y
//! screen tiles by CLUSTER_Z exponential depth slices; once a frame every light's view-space box is binned into the
//! cells it can touch, and a fragment walks only its own cell's list. The grid is conservative: a fragment inside a
//! light's reach always finds the light in its cell, so it accelerates the plain loop and never changes what lights.
//! The grid goes to the GPU as two integer textures: the grid (offset, count a cell) and the list (light indices).
//! Not a DFU member: Daggerfall Unity culls its lights per object on Unity's forward renderer.

// JS's `!(a > b)` is kept as written: it is true for NaN, which a flipped comparison is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
/// The grid: 16 tiles across, 9 down, 24 depth slices.
pub const CLUSTER_X: usize = 16;
pub const CLUSTER_Y: usize = 9;
pub const CLUSTER_Z: usize = 24;
pub const CLUSTER_CELLS: usize = CLUSTER_X * CLUSTER_Y * CLUSTER_Z;
/// The view depths the slices span; slice k begins at NEAR * (FAR / NEAR)^(k / CLUSTER_Z).
pub const CLUSTER_NEAR: f64 = 0.25;
pub const CLUSTER_FAR: f64 = 256.0;
/// The list texture: CLUSTER_LIST_W wide, CLUSTER_LIST_ROWS tall, a light index a texel. A frame past the cap falls
/// back to the plain loop rather than to a wrong list.
pub const CLUSTER_LIST_W: usize = 256;
pub const CLUSTER_LIST_ROWS: usize = 256;
pub const CLUSTER_LIST_CAP: usize = CLUSTER_LIST_W * CLUSTER_LIST_ROWS;
/// The grid texture: a texel a cell at (x + y * CLUSTER_X, z).
pub const CLUSTER_GRID_W: usize = CLUSTER_X * CLUSTER_Y;
pub const CLUSTER_GRID_H: usize = CLUSTER_Z;
/// The textures carry three bands: the lanterns', the window lights' and the windows' far rows.
pub const CLUSTER_BANDS: usize = 3;
/// A box light's floats: its centre, then three half-axis vectors.
pub const LC_BOX: usize = 12;

/// The shader's z parameter: log(depth / NEAR) * this is the slice.
pub fn cluster_z_scale() -> f64 {
    CLUSTER_Z as f64 / (CLUSTER_FAR / CLUSTER_NEAR).ln()
}

/// `clustersOn`: the `?clusters=off` door. The native client reads it from its own settings.
pub fn clusters_on(param: Option<&str>) -> bool {
    param != Some("off")
}

/// `sliceOf`: the depth slice a view depth falls in, clamped to the grid at both ends.
pub fn slice_of(depth: f64) -> usize {
    if !(depth > CLUSTER_NEAR) {
        return 0;
    }
    let k = ((depth / CLUSTER_NEAR).ln() * cluster_z_scale()).floor();
    if k < 0.0 {
        0
    } else if k >= CLUSTER_Z as f64 {
        CLUSTER_Z - 1
    } else {
        k as usize
    }
}

/// `clusterCellOf`: the cell index of (tile x, tile y, slice z).
pub fn cluster_cell_of(x: usize, y: usize, z: usize) -> usize {
    x + y * CLUSTER_X + z * CLUSTER_X * CLUSTER_Y
}

/// `createClusterSpace`: the workspace a renderer keeps and the builder fills.
#[derive(Clone, Debug)]
pub struct ClusterSpace {
    pub counts: Vec<u16>,
    /// The grid texels: (offset, count) a cell.
    pub grid: Vec<u16>,
    pub list: Vec<u8>,
    /// List entries written.
    pub total: usize,
    /// Lights that touched the grid at all.
    pub lights: usize,
    /// List rows to upload.
    pub rows: usize,
    /// The entries the last build's lights asked for (over CLUSTER_LIST_CAP: it failed).
    pub need: usize,
    pub built: bool,
    max_lights: usize,
    boxes: Vec<i16>,
    slices: Vec<i16>,
    sphere: Vec<f64>,
}

impl ClusterSpace {
    pub fn new(max_lights: usize) -> Self {
        ClusterSpace {
            counts: vec![0; CLUSTER_CELLS],
            grid: vec![0; CLUSTER_CELLS * 2],
            list: vec![0; CLUSTER_LIST_CAP],
            total: 0,
            lights: 0,
            rows: 0,
            need: 0,
            built: false,
            max_lights,
            boxes: vec![0; 7 * max_lights],
            slices: vec![0; 4 * CLUSTER_Z * max_lights],
            sphere: vec![0.0; 4 * max_lights],
        }
    }

    /// `cellLights`: the lights a cell lists, the shader's own read.
    pub fn cell_lights(&self, x: usize, y: usize, z: usize) -> Vec<u8> {
        let c = cluster_cell_of(x, y, z);
        let (off, cnt) = (self.grid[c * 2] as usize, self.grid[c * 2 + 1] as usize);
        self.list[off..off + cnt].to_vec()
    }

    /// `meanListLength`: the mean list length over every cell.
    pub fn mean_list_length(&self) -> f64 {
        let sum: f64 = (0..CLUSTER_CELLS).map(|c| f64::from(self.grid[c * 2 + 1])).sum();
        sum / CLUSTER_CELLS as f64
    }
}

impl Default for ClusterSpace {
    fn default() -> Self {
        Self::new(64)
    }
}

/// A light's cells: [x0, x1, y0, y1, z0, z1, nearFull].
pub type CellBox = [i16; 7];

fn tile(n: f64, cells: usize) -> i16 {
    let t = ((n + 1.0) * 0.5 * cells as f64).floor();
    if t < 0.0 {
        0
    } else if t >= cells as f64 {
        cells as i16 - 1
    } else {
        t as i16
    }
}

const FULL_SLICE0: [i16; 6] = [0, CLUSTER_X as i16 - 1, 0, CLUSTER_Y as i16 - 1, 0, 0];

/// The clip-space hull of the eight corners of view box `x0..x1, y0..y1` at view depths `dn..df`, or `None` when a
/// corner is at or behind the eye's plane.
fn hull(x0: f64, x1: f64, y0: f64, y1: f64, dn: f64, df: f64, proj: &[f64; 16]) -> Option<[f64; 4]> {
    let (mut min_x, mut max_x, mut min_y, mut max_y) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for c in 0..8 {
        let x = if c & 1 != 0 { x1 } else { x0 };
        let y = if c & 2 != 0 { y1 } else { y0 };
        let z = if c & 4 != 0 { -df } else { -dn };
        let cw = proj[3] * x + proj[7] * y + proj[11] * z + proj[15];
        if !(cw > 1e-6) {
            return None;
        }
        let nx = (proj[0] * x + proj[4] * y + proj[8] * z + proj[12]) / cw;
        let ny = (proj[1] * x + proj[5] * y + proj[9] * z + proj[13]) / cw;
        min_x = min_x.min(nx);
        max_x = max_x.max(nx);
        min_y = min_y.min(ny);
        max_y = max_y.max(ny);
    }
    Some([min_x, max_x, min_y, max_y])
}

/// `cellsOfViewBox`: a view-space box's cells - x0..x1, y0..y1 and view depths d0..dFar (d0 the nearer) - or `None`
/// when it is wholly behind the eye or off-screen. A box that reaches inside the near band (d0 < CLUSTER_NEAR) takes
/// every tile of slice 0, the slice every fragment nearer than CLUSTER_NEAR lands in.
pub fn cells_of_view_box(vb: [f64; 6], proj: &[f64; 16]) -> Option<CellBox> {
    let [x0, x1, y0, y1, d0, d_far] = vb;
    if d_far <= 0.0 {
        return None;
    }
    let near_full = i16::from(d0 < CLUSTER_NEAR);
    let full = || {
        let mut b = [0i16; 7];
        b[..6].copy_from_slice(&FULL_SLICE0);
        b[6] = near_full;
        b
    };
    if d_far < CLUSTER_NEAR {
        return Some(full());
    }
    let d_near = d0.max(CLUSTER_NEAR);
    let [min_x, max_x, min_y, max_y] = hull(x0, x1, y0, y1, d_near, d_far, proj)?;
    if min_x > 1.0 || max_x < -1.0 || min_y > 1.0 || max_y < -1.0 {
        return if near_full != 0 { Some(full()) } else { None };
    }
    Some([
        tile(min_x, CLUSTER_X),
        tile(max_x, CLUSTER_X),
        tile(min_y, CLUSTER_Y),
        tile(max_y, CLUSTER_Y),
        slice_of(d_near) as i16,
        slice_of(d_far) as i16,
        near_full,
    ])
}

/// `cellsOfSphere`: a view-space sphere's cells (centre `v`, radius `r`).
pub fn cells_of_sphere(v: [f64; 3], r: f64, proj: &[f64; 16]) -> Option<CellBox> {
    cells_of_view_box([v[0] - r, v[0] + r, v[1] - r, v[1] + r, -v[2] - r, -v[2] + r], proj)
}

fn slice_lo(k: usize) -> f64 {
    if k == 0 {
        0.0
    } else {
        CLUSTER_NEAR * (k as f64 / cluster_z_scale()).exp() * 0.999
    }
}

fn slice_hi(k: usize) -> f64 {
    if k >= CLUSTER_Z - 1 {
        f64::INFINITY
    } else {
        CLUSTER_NEAR * ((k + 1) as f64 / cluster_z_scale()).exp() * 1.001
    }
}

/// `sphereSlice`: the view sphere `sph` (centre, radius) in slice `cz` - `out` (its box's tiles x0 x1 y0 y1)
/// narrowed to its cross-section there. False when the slab holds none of it.
pub fn sphere_slice(sph: [f64; 4], cz: usize, proj: &[f64; 16], out: &mut [i16; 4]) -> bool {
    let [vx, vy, vz, r] = sph;
    let (dc, lo, hi) = (-vz, slice_lo(cz), slice_hi(cz));
    let dz = if dc < lo {
        lo - dc
    } else if dc > hi {
        dc - hi
    } else {
        0.0
    };
    if dz >= r {
        return false;
    }
    let rs = (r * r - dz * dz).sqrt();
    let da = lo.max(dc - r).max(CLUSTER_NEAR);
    let db = hi.min(dc + r);
    if !(db > da) {
        return true;
    }
    let Some([min_x, max_x, min_y, max_y]) = hull(vx - rs, vx + rs, vy - rs, vy + rs, da, db, proj) else {
        return true;
    };
    if min_x > 1.0 || max_x < -1.0 || min_y > 1.0 || max_y < -1.0 {
        return false;
    }
    out[0] = out[0].max(tile(min_x, CLUSTER_X));
    out[1] = out[1].min(tile(max_x, CLUSTER_X));
    out[2] = out[2].max(tile(min_y, CLUSTER_Y));
    out[3] = out[3].min(tile(max_y, CLUSTER_Y));
    out[0] <= out[1] && out[2] <= out[3]
}

fn xf(m: &[f64; 16], x: f64, y: f64, z: f64) -> [f64; 3] {
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

/// `buildLightClusters`: bins `lights` ([x, y, z, range] a light, the first `count`) for the frame's `view` and
/// `proj`. False when the lists would overflow: the shader then walks every light.
pub fn build_light_clusters(
    lights: &[f64],
    count: usize,
    view: &[f64; 16],
    proj: &[f64; 16],
    space: &mut ClusterSpace,
) -> bool {
    bin_lights(false, lights, count, view, proj, space)
}

/// `buildLightClusterBoxes`: bins lights bounded by world boxes (LC_BOX floats a light: centre, three half-axes).
pub fn build_light_cluster_boxes(
    boxes: &[f64],
    count: usize,
    view: &[f64; 16],
    proj: &[f64; 16],
    space: &mut ClusterSpace,
) -> bool {
    bin_lights(true, boxes, count, view, proj, space)
}

fn sphere_light_cells(
    lights: &[f64],
    i: usize,
    view: &[f64; 16],
    proj: &[f64; 16],
    space: &mut ClusterSpace,
) -> Option<CellBox> {
    let r = lights[i * 4 + 3];
    if !(r > 0.0) {
        return None;
    }
    let v = xf(view, lights[i * 4], lights[i * 4 + 1], lights[i * 4 + 2]);
    space.sphere[i * 4..i * 4 + 4].copy_from_slice(&[v[0], v[1], v[2], r]);
    cells_of_sphere(v, r, proj)
}

fn box_light_cells(boxes: &[f64], i: usize, view: &[f64; 16], proj: &[f64; 16]) -> Option<CellBox> {
    let o = i * LC_BOX;
    let v = xf(view, boxes[o], boxes[o + 1], boxes[o + 2]);
    let (mut ex, mut ey, mut ez) = (0.0f64, 0.0f64, 0.0f64);
    for k in (o + 3..o + LC_BOX).step_by(3) {
        let (ax, ay, az) = (boxes[k], boxes[k + 1], boxes[k + 2]);
        ex += (view[0] * ax + view[4] * ay + view[8] * az).abs();
        ey += (view[1] * ax + view[5] * ay + view[9] * az).abs();
        ez += (view[2] * ax + view[6] * ay + view[10] * az).abs();
    }
    if !(ex + ey + ez > 0.0) {
        return None;
    }
    cells_of_view_box([v[0] - ex, v[0] + ex, v[1] - ey, v[1] + ey, -v[2] - ez, -v[2] + ez], proj)
}

fn bin_lights(
    boxes: bool,
    src: &[f64],
    count: usize,
    view: &[f64; 16],
    proj: &[f64; 16],
    space: &mut ClusterSpace,
) -> bool {
    space.counts.fill(0);
    space.total = 0;
    space.lights = 0;
    space.rows = 0;
    space.built = false;
    let n = count.min(space.max_lights).min(255); // a list entry is one byte
    let (mut total, mut touched) = (0usize, 0usize);
    for i in 0..n {
        let at = i * 7;
        let cells =
            if boxes { box_light_cells(src, i, view, proj) } else { sphere_light_cells(src, i, view, proj, space) };
        let Some(b) = cells else {
            space.boxes[at] = -1;
            continue;
        };
        space.boxes[at..at + 7].copy_from_slice(&b);
        touched += 1;
        for cz in b[4]..=b[5] {
            let s = (i * CLUSTER_Z + cz as usize) * 4;
            let near = cz == 0 && b[6] != 0;
            let mut t4 = if near {
                [FULL_SLICE0[0], FULL_SLICE0[1], FULL_SLICE0[2], FULL_SLICE0[3]]
            } else {
                [b[0], b[1], b[2], b[3]]
            };
            if !boxes && !near {
                let sph =
                    [space.sphere[i * 4], space.sphere[i * 4 + 1], space.sphere[i * 4 + 2], space.sphere[i * 4 + 3]];
                if !sphere_slice(sph, cz as usize, proj, &mut t4) {
                    space.slices[s] = -1;
                    continue;
                }
            }
            space.slices[s..s + 4].copy_from_slice(&t4);
            let [x0, x1, y0, y1] = t4.map(|v| v as usize);
            total += (x1 - x0 + 1) * (y1 - y0 + 1);
            for cy in y0..=y1 {
                let row = cy * CLUSTER_X + cz as usize * CLUSTER_X * CLUSTER_Y;
                for cx in x0..=x1 {
                    space.counts[row + cx] += 1;
                }
            }
        }
    }
    space.lights = touched;
    space.need = total;
    if total > CLUSTER_LIST_CAP {
        return false;
    }
    // the offsets: a prefix sum over the cells; the count is reset to serve as the write cursor
    let mut off = 0usize;
    for c in 0..CLUSTER_CELLS {
        space.grid[c * 2] = off as u16;
        space.grid[c * 2 + 1] = space.counts[c];
        off += space.counts[c] as usize;
        space.counts[c] = 0;
    }
    for i in 0..n {
        let at = i * 7;
        if space.boxes[at] < 0 {
            continue;
        }
        for cz in space.boxes[at + 4]..=space.boxes[at + 5] {
            let s = (i * CLUSTER_Z + cz as usize) * 4;
            if space.slices[s] < 0 {
                continue;
            }
            let [x0, x1, y0, y1] = [0, 1, 2, 3].map(|k| space.slices[s + k] as usize);
            for cy in y0..=y1 {
                let row = cy * CLUSTER_X + cz as usize * CLUSTER_X * CLUSTER_Y;
                for cx in x0..=x1 {
                    let c = row + cx;
                    space.list[space.grid[c * 2] as usize + space.counts[c] as usize] = i as u8;
                    space.counts[c] += 1;
                }
            }
        }
    }
    space.total = total;
    space.rows = CLUSTER_LIST_ROWS.min(total.div_ceil(CLUSTER_LIST_W));
    space.built = true;
    true
}

/// `cellOfPoint`: the cell a world point falls in, the shader's own arithmetic; `None` behind the eye or off-screen.
pub fn cell_of_point(wp: [f64; 3], view: &[f64; 16], proj: &[f64; 16], viewport: [f64; 4]) -> Option<[usize; 3]> {
    let [vx, vy, vz] = xf(view, wp[0], wp[1], wp[2]);
    let cw = proj[3] * vx + proj[7] * vy + proj[11] * vz + proj[15];
    if !(cw > 1e-6) {
        return None;
    }
    let nx = (proj[0] * vx + proj[4] * vy + proj[8] * vz + proj[12]) / cw;
    let ny = (proj[1] * vx + proj[5] * vy + proj[9] * vz + proj[13]) / cw;
    if !(-1.0..=1.0).contains(&nx) || !(-1.0..=1.0).contains(&ny) {
        return None;
    }
    let (px, py) = ((nx + 1.0) * 0.5 * viewport[2], (ny + 1.0) * 0.5 * viewport[3]);
    let tx = (CLUSTER_X - 1).min(((px * CLUSTER_X as f64) / viewport[2]).floor() as usize);
    let ty = (CLUSTER_Y - 1).min(((py * CLUSTER_Y as f64) / viewport[3]).floor() as usize);
    Some([tx, ty, slice_of(-vz)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(b: impl IntoIterator<Item = u8>) -> u64 {
        b.into_iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3))
    }

    const PROJ: [f64; 16] = [
        -0.8222039702314325,
        0.0,
        0.0,
        0.0,
        0.0,
        1.4616959470781021,
        0.0,
        0.0,
        0.0,
        0.0,
        -1.0002000200020003,
        -1.0,
        0.0,
        0.0,
        -0.10001000100010002,
        0.0,
    ];
    const VIEW: [f64; 16] = [
        0.955336489125606,
        0.0,
        0.29552020666133955,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        -0.29552020666133955,
        0.0,
        0.955336489125606,
        0.0,
        1.5,
        -1.7,
        -2.0,
        1.0,
    ];

    fn grid_hash(s: &ClusterSpace) -> u64 {
        fnv(s.grid.iter().flat_map(|v| v.to_le_bytes()))
    }

    #[test]
    fn spheres_bin_as_js() {
        // node: conformance/render/light-clusters.pins.mjs (40 lights on sines, a mirrored persp(1.2, 16/9, 0.05, 500))
        let mut lights = vec![];
        for i in 0..40 {
            let f = i as f64;
            lights.extend([
                (f * 1.7).sin() * 30.0,
                (f * 0.9).cos() * 4.0,
                -(f * 2.3).sin().abs() * 80.0 + 5.0,
                2.0 + (i % 7) as f64 * 1.5,
            ]);
        }
        let mut sp = ClusterSpace::new(64);
        assert!(build_light_clusters(&lights, 40, &VIEW, &PROJ, &mut sp));
        assert_eq!((sp.total, sp.lights, sp.rows, sp.need), (2677, 39, 11, 2677));
        assert_eq!(grid_hash(&sp), 0x340944df3c61718f);
        assert_eq!(fnv(sp.list[..sp.total].iter().copied()), 0xbcffeca320240c6);
        assert_eq!(sp.mean_list_length(), 0.7745949074074074);
        assert_eq!(sp.cell_lights(8, 4, 10), vec![11, 26]);
        assert_eq!(cell_of_point([0.3, 1.0, -9.0], &VIEW, &PROJ, [0.0, 0.0, 1600.0, 900.0]), Some([5, 4, 12]));
    }

    #[test]
    fn boxes_bin_as_js() {
        let mut boxes = vec![];
        for i in 0..20 {
            let f = i as f64;
            boxes.extend([f.sin() * 20.0, 2.0, -10.0 - f * 3.0, 1.0, 0.0, 0.2, 0.0, 1.5, 0.0, 0.3 * f.cos(), 0.0, 4.0]);
        }
        let mut sp = ClusterSpace::new(64);
        assert!(build_light_cluster_boxes(&boxes, 20, &VIEW, &PROJ, &mut sp));
        assert_eq!((sp.total, sp.lights, sp.rows), (176, 18, 1));
        assert_eq!(grid_hash(&sp), 0x968d5b59df83a037);
        assert_eq!(fnv(sp.list[..sp.total].iter().copied()), 0xa84fbc32ebc52aa8);
    }

    #[test]
    fn spheres_slices_and_depths() {
        assert_eq!(cells_of_sphere([0.2, 0.1, -0.1], 0.5, &PROJ), Some([0, 15, 0, 8, 0, 3, 1]));
        assert_eq!(cells_of_sphere([40.0, 0.0, -5.0], 1.0, &PROJ), None);
        let mut out = [0, 15, 0, 8];
        assert!(sphere_slice([1.0, 0.5, -20.0, 3.0], 15, &PROJ, &mut out));
        assert_eq!(out, [6, 8, 3, 5]);
        let want = [0, 0, 4, 10, 15, 20, 23];
        for (d, w) in [0.0, 0.3, 1.0, 5.0, 20.0, 100.0, 300.0].iter().zip(want) {
            assert_eq!(slice_of(*d), w, "depth {d}");
        }
    }
}
