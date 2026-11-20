//! Port of src/render/farLandmarks.js: a landmark on the horizon (a city's walls and towers at some 20 km), a low-poly
//! silhouette the far ring draws in its pass where the stream has not built the landmark's pixel. The far pass is
//! ordered by the painter's rule, so a landmark's triangles are written farthest first from the traveller
//! ([`LandmarkMesh::reorder`]).
// shortcut: the far ring (src/render/farRing.js) and its program are not ported, so the mesh is kept on the CPU here
// and nothing uploads or draws it yet; hand `order` to the far ring's index buffer when it is ported.

/// src/world/terrain/terrainSampler.js TERRAIN_SIZE (dfo-terrain's; dfo-render does not depend on that crate).
const TERRAIN_SIZE: f64 = 819.2;

/// landmarkDistance: a landmark's distance from the traveller, map pixels, its pixel's centre from theirs.
pub fn landmark_distance(px: f64, py: f64, cur_x: f64, cur_y: f64) -> f64 {
    (px - cur_x).hypot(py - cur_y)
}

/// landmarkNormals: a mesh's vertex normals where none is handed, each triangle's face normal (area-weighted) summed
/// at its corners, turned the sun's side up. f32 as the JS's Float32Array sums them.
pub fn landmark_normals(positions: &[f32], indices: &[u32]) -> Vec<f32> {
    let mut n = vec![0.0f32; positions.len()];
    let p = |i: usize| f64::from(positions[i]);
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0] as usize * 3, t[1] as usize * 3, t[2] as usize * 3];
        let (ux, uy, uz) = (p(b) - p(a), p(b + 1) - p(a + 1), p(b + 2) - p(a + 2));
        let (vx, vy, vz) = (p(c) - p(a), p(c + 1) - p(a + 1), p(c + 2) - p(a + 2));
        let f = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        for k in [a, b, c] {
            for j in 0..3 {
                n[k + j] = (f64::from(n[k + j]) + f[j]) as f32;
            }
        }
    }
    for v in n.chunks_exact_mut(3) {
        let [x, y, z] = [v[0], v[1], v[2]].map(f64::from);
        let l = (x * x + y * y + z * z).sqrt();
        let l = if l == 0.0 { 1.0 } else { l };
        for c in v.iter_mut() {
            *c = (f64::from(*c) / l) as f32;
        }
        if v[1] < 0.0 {
            for c in v.iter_mut() {
                *c = -*c;
            }
        }
    }
    n
}

/// LANDMARK_GREY: a landmark's grey where no colours are handed (0-255).
pub const LANDMARK_GREY: [u8; 3] = [178, 172, 160];

/// A landmark's mesh in pixel (px, py)'s own frame: x east and z north from its south-west corner, y up in the
/// world's heights; `indices` triangles (sequential when absent), `normals` and `colors` (rgb 0-255 a vertex).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandmarkInput {
    pub positions: Vec<f32>,
    pub indices: Option<Vec<u32>>,
    pub normals: Option<Vec<f32>>,
    pub colors: Option<Vec<u8>>,
}

/// One landmark (FarLandmark's CPU side): its pixel, key, triangles, normals and colours, and its triangles in the
/// painter's order for the traveller's pixel last asked.
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkMesh {
    pub px: i32,
    pub py: i32,
    pub key: String,
    pub positions: Vec<f32>,
    pub tris: Vec<u32>,
    pub normals: Vec<f32>,
    pub colors: Vec<u8>,
    pub order: Vec<u32>,
    order_key: Option<(i32, i32)>,
}

impl LandmarkMesh {
    pub fn new(px: i32, py: i32, mesh: LandmarkInput, key: Option<String>) -> Self {
        let count = mesh.positions.len() / 3;
        let tris = mesh.indices.unwrap_or_else(|| (0..count as u32).collect());
        let normals = mesh.normals.unwrap_or_else(|| landmark_normals(&mesh.positions, &tris));
        let colors = mesh.colors.unwrap_or_else(|| (0..count * 3).map(|i| LANDMARK_GREY[i % 3]).collect());
        LandmarkMesh {
            px,
            py,
            key: key.unwrap_or_else(|| format!("{px},{py}")),
            positions: mesh.positions,
            order: vec![0; tris.len()],
            tris,
            normals,
            colors,
            order_key: None,
        }
    }

    /// reorder: its triangles written farthest first from the traveller's pixel (cur_x, cur_y), each by its centre's
    /// distance in whole metres, then the mesh's own order. Only when that pixel moved; true when it did.
    pub fn reorder(&mut self, cur_x: i32, cur_y: i32) -> bool {
        if self.order_key == Some((cur_x, cur_y)) {
            return false;
        }
        let tx = (f64::from(cur_x - self.px) + 0.5) * TERRAIN_SIZE;
        let tz = (f64::from(self.py - cur_y) + 0.5) * TERRAIN_SIZE;
        let p = &self.positions;
        let mut keyed: Vec<(f64, usize)> = self
            .tris
            .chunks_exact(3)
            .enumerate()
            .map(|(k, t)| {
                let (mut cx, mut cz) = (0.0, 0.0);
                for &v in t {
                    cx += f64::from(p[v as usize * 3]);
                    cz += f64::from(p[v as usize * 3 + 2]);
                }
                (dfo_js::round((cx / 3.0 - tx).hypot(cz / 3.0 - tz)), k)
            })
            .collect();
        keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (k, &(_, s)) in keyed.iter().enumerate() {
            self.order[3 * k..3 * k + 3].copy_from_slice(&self.tris[3 * s..3 * s + 3]);
        }
        self.order_key = Some((cur_x, cur_y));
        true
    }
}

/// A box for landmarkBox: `w` x `d` metres (x east, z north) standing `h` over ground `y` at (x, z) of its pixel.
#[derive(Clone, Copy, Debug)]
pub struct LandmarkBox {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
    pub y: f64,
    pub h: f64,
    pub color: [u8; 3],
}

/// landmarkBox: a tower or a wall's run, ten triangles (its floor left open).
pub fn landmark_box(b: LandmarkBox) -> LandmarkInput {
    let (x0, x1, z0, z1, y1) = (b.x - b.w / 2.0, b.x + b.w / 2.0, b.z - b.d / 2.0, b.z + b.d / 2.0, b.y + b.h);
    let y = b.y;
    let positions = [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z1, x0, y1, z0, x1, y1, z0, x1, y1, z1, x0, y1, z1]
        .map(|v| v as f32)
        .to_vec();
    let indices = vec![0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7, 4, 5, 6, 4, 6, 7];
    LandmarkInput {
        positions,
        indices: Some(indices),
        normals: None,
        colors: Some((0..24).map(|i| b.color[i % 3]).collect()),
    }
}
