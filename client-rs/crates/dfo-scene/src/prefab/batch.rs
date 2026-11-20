//! Static batches (`src/render/staticBatch.js` StaticBatchBuilder): models that never move merged once into one vertex
//! array, grouped by resolved texture, so they draw with one call a texture. The same triangles, textures and light:
//! positions and normals are carried through each model's matrix as they arrive. Bit for bit with the JS (f64
//! arithmetic, each element stored as an f32).
//!
//! Left out (no caller in the ported hosts yet): a merge's window apertures and per-model pieces (`windows`,
//! `pieces`), its spheres and its sliced form (`finishSliced`), and a town pixel's shadow columns
//! (`shadowColumnSteps`). The dungeon's shadow cells ([`shadow_cells`]) are here.

use std::collections::HashMap;

use dfo_render::{MeshData, MeshDraw, TexKey};

use crate::mat::Mat4;
use crate::poi::js::hypot;

/// One sub-mesh of a model: its texture and its index range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubMesh {
    pub archive: i64,
    pub record: i64,
    pub start_index: u32,
    pub primitive_count: u32,
}

/// A model on the CPU, in createMesh's shape.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BatchModel {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub sub_meshes: Vec<SubMesh>,
}

impl BatchModel {
    /// The renderer's mesh of it at `model`: a draw a sub-mesh (`TexKey` frame 0; a record past u16 is dropped).
    pub fn to_mesh_data(&self, model: Mat4) -> MeshData {
        MeshData {
            positions: self.positions.clone(),
            normals: self.normals.clone(),
            uvs: self.uvs.clone(),
            indices: self.indices.clone(),
            draws: self
                .sub_meshes
                .iter()
                .filter_map(|s| {
                    let (a, r) = (u16::try_from(s.archive).ok()?, u16::try_from(s.record).ok()?);
                    Some(MeshDraw {
                        first_index: s.start_index,
                        index_count: s.primitive_count * 3,
                        texture: TexKey::new(a, r, 0),
                    })
                })
                .collect(),
            model,
        }
    }
}

/// Shadow cells: the triangles sorted by cell, and each cell's `(start_index, primitive_count)`.
pub type ShadowCells = (Vec<u32>, Vec<(u32, u32)>);

/// The merge (`finish`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct Merged {
    pub model: BatchModel,
    pub vertex_count: usize,
    pub triangles: usize,
    pub models: usize,
    /// LA-AUDIT A1's shadow cells: the same triangles sorted by cell, and each cell's `(start_index, primitive_count)`.
    pub shadow: Option<ShadowCells>,
}

fn rotate_normal(m: &Mat4, x: f64, y: f64, z: f64) -> [f32; 3] {
    let m = |i: usize| m[i] as f64;
    let nx = m(0) * x + m(4) * y + m(8) * z;
    let ny = m(1) * x + m(5) * y + m(9) * z;
    let nz = m(2) * x + m(6) * y + m(10) * z;
    let l = hypot(&[nx, ny, nz]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [(nx / l) as f32, (ny / l) as f32, (nz / l) as f32]
}

fn det3(m: &Mat4) -> f64 {
    let m = |i: usize| m[i] as f64;
    m(0) * (m(5) * m(10) - m(9) * m(6)) - m(4) * (m(1) * m(10) - m(9) * m(2)) + m(8) * (m(1) * m(6) - m(5) * m(2))
}

/// WD1: the normal matrix of a matrix whose upper 3x3 scales unevenly (its cofactors, the determinant's sign kept so
/// a mirror's normals stay outward), or None when its columns are one length.
pub fn uneven_scale_normal_matrix(m: &Mat4) -> Option<Mat4> {
    let f = |i: usize| m[i] as f64;
    let l0 = f(0) * f(0) + f(1) * f(1) + f(2) * f(2);
    let l1 = f(4) * f(4) + f(5) * f(5) + f(6) * f(6);
    let l2 = f(8) * f(8) + f(9) * f(9) + f(10) * f(10);
    let (hi, lo) = (l0.max(l1).max(l2), l0.min(l1).min(l2));
    if lo.is_nan() || lo <= 0.0 || hi - lo <= hi * 1e-6 {
        return None;
    }
    let (a, b, c, d, e, ff, g, h, i) = (f(0), f(4), f(8), f(1), f(5), f(9), f(2), f(6), f(10));
    let s = if det3(m) < 0.0 { -1.0 } else { 1.0 };
    #[rustfmt::skip]
    let out = [
        s * (e * i - ff * h), -s * (b * i - c * h), s * (b * ff - c * e), 0.0,
        -s * (d * i - ff * g), s * (a * i - c * g), -s * (a * ff - c * d), 0.0,
        s * (d * h - e * g), -s * (a * h - b * g), s * (a * e - b * d), 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    Some(out.map(|v: f64| v as f32))
}

/// LA-AUDIT A1: the merge's triangles sorted by the grid cell their centroid falls in (cells of `size`, run y, then
/// z, then x), each cell's range. Within a cell the triangles keep the merge's order.
pub fn shadow_cells(positions: &[f32], indices: &[u32], size: f64) -> ShadowCells {
    let tris = indices.len() / 3;
    let mut at = vec![[0f64; 3]; tris];
    let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_z) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let p = |i: u32, d: usize| positions[i as usize * 3 + d] as f64;
    for t in 0..tris {
        let (a, b, c) = (indices[t * 3], indices[t * 3 + 1], indices[t * 3 + 2]);
        let cell = |d: usize| ((p(a, d) + p(b, d) + p(c, d)) / (3.0 * size)).floor();
        let (x, y, z) = (cell(0), cell(1), cell(2));
        at[t] = [x, y, z];
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        min_z = min_z.min(z);
        max_z = max_z.max(z);
    }
    let (nx, nz) = (max_x - min_x + 1.0, max_z - min_z + 1.0);
    let key: Vec<f64> = at.iter().map(|[x, y, z]| ((y - min_y) * nz + (z - min_z)) * nx + (x - min_x)).collect();
    let mut keys: Vec<f64> = Vec::new();
    let mut count: HashMap<u64, u32> = HashMap::new();
    for &k in &key {
        let e = count.entry(k.to_bits()).or_insert(0);
        if *e == 0 {
            keys.push(k);
        }
        *e += 1;
    }
    keys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (mut next, mut cells, mut start) = (HashMap::new(), Vec::new(), 0u32);
    for k in keys {
        let n = count[&k.to_bits()];
        next.insert(k.to_bits(), start);
        cells.push((start * 3, n));
        start += n;
    }
    let mut out = vec![0u32; indices.len()];
    for t in 0..tris {
        let s = next.get_mut(&key[t].to_bits()).expect("every key has a cell");
        out[*s as usize * 3..*s as usize * 3 + 3].copy_from_slice(&indices[t * 3..t * 3 + 3]);
        *s += 1;
    }
    (out, cells)
}

/// LA-AUDIT A1: the dungeon's cell side.
pub const SHADOW_CELL_SIZE: f64 = 16.0;

struct Chunk {
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
}

/// PERF4's builder: models added one at a time, merged by [`StaticBatchBuilder::finish`].
#[derive(Default)]
pub struct StaticBatchBuilder {
    chunks: Vec<Chunk>,
    /// Resolved texture key (`archive_record`) and its index runs, in first-met order (a JS Map's).
    groups: Vec<(String, Vec<Vec<u32>>)>,
    pub vertex_count: usize,
    pub triangles: usize,
    pub models: usize,
    /// LA-AUDIT A1's cell side; 0 builds no cells.
    pub shadow_cell: f64,
}

impl StaticBatchBuilder {
    pub fn new(shadow_cell: f64) -> Self {
        StaticBatchBuilder { shadow_cell, ..Default::default() }
    }

    /// One model into the batch at `local`, its sub-meshes' textures named by `resolve` (drawMesh's remap). A mirrored
    /// matrix reverses each triangle's winding; an unevenly scaled one lights through its inverse transpose.
    pub fn add(
        &mut self,
        cpu: &BatchModel,
        local: &Mat4,
        resolve: impl Fn(i64, i64) -> String,
        normal_matrix: Option<&Mat4>,
    ) {
        let uneven = uneven_scale_normal_matrix(local);
        let nm = normal_matrix.or(uneven.as_ref()).unwrap_or(local);
        let n = cpu.positions.len() / 3;
        if n == 0 || cpu.sub_meshes.is_empty() {
            return;
        }
        let mirrored = det3(local) < 0.0;
        let base = self.vertex_count as u32;
        let mut positions = vec![0f32; n * 3];
        let mut normals = vec![0f32; n * 3];
        let l = |i: usize| local[i] as f64;
        for i in 0..n {
            let (x, y, z) =
                (cpu.positions[i * 3] as f64, cpu.positions[i * 3 + 1] as f64, cpu.positions[i * 3 + 2] as f64);
            positions[i * 3] = (l(0) * x + l(4) * y + l(8) * z + l(12)) as f32;
            positions[i * 3 + 1] = (l(1) * x + l(5) * y + l(9) * z + l(13)) as f32;
            positions[i * 3 + 2] = (l(2) * x + l(6) * y + l(10) * z + l(14)) as f32;
            let r = rotate_normal(
                nm,
                cpu.normals[i * 3] as f64,
                cpu.normals[i * 3 + 1] as f64,
                cpu.normals[i * 3 + 2] as f64,
            );
            normals[i * 3..i * 3 + 3].copy_from_slice(&r);
        }
        self.chunks.push(Chunk { positions, normals, uvs: cpu.uvs.clone() });
        for sm in &cpu.sub_meshes {
            let count = sm.primitive_count as usize * 3;
            if count == 0 {
                continue;
            }
            let start = sm.start_index as usize;
            let mut run: Vec<u32> = cpu.indices[start..start + count].iter().map(|&i| i + base).collect();
            if mirrored {
                for t in run.chunks_exact_mut(3) {
                    t.swap(1, 2);
                }
            }
            let key = resolve(sm.archive, sm.record);
            match self.groups.iter_mut().find(|(k, _)| *k == key) {
                Some((_, g)) => g.push(run),
                None => self.groups.push((key, vec![run])),
            }
            self.triangles += sm.primitive_count as usize;
        }
        self.vertex_count += n;
        self.models += 1;
    }

    /// The merged mesh, or None when nothing was added. The builder's inputs are spent: a second finish answers None.
    pub fn finish(&mut self) -> Option<Merged> {
        if self.vertex_count == 0 || self.triangles == 0 {
            return None;
        }
        let mut model = BatchModel::default();
        for c in &self.chunks {
            model.positions.extend_from_slice(&c.positions);
            model.normals.extend_from_slice(&c.normals);
            model.uvs.extend_from_slice(&c.uvs);
        }
        for (key, runs) in &self.groups {
            let start = model.indices.len() as u32;
            for run in runs {
                model.indices.extend_from_slice(run);
            }
            // the resolved key is `${archive}_${record}`, drawMesh's own spelling
            let mut parts = key.split('_').map(|s| s.parse::<f64>().unwrap_or(f64::NAN));
            let (a, r) = (parts.next().unwrap_or(f64::NAN), parts.next().unwrap_or(f64::NAN));
            model.sub_meshes.push(SubMesh {
                archive: a as i64,
                record: r as i64,
                start_index: start,
                primitive_count: (model.indices.len() as u32 - start) / 3,
            });
        }
        let shadow = (self.shadow_cell > 0.0).then(|| shadow_cells(&model.positions, &model.indices, self.shadow_cell));
        let merged =
            Merged { model, vertex_count: self.vertex_count, triangles: self.triangles, models: self.models, shadow };
        let cell = self.shadow_cell;
        *self = StaticBatchBuilder::new(cell);
        Some(merged)
    }
}

/// drawMesh's key resolution over a pixel's remap.
pub fn resolve_key(remap: Option<&HashMap<String, String>>, archive: i64, record: i64) -> String {
    let key = format!("{archive}_{record}");
    remap.and_then(|m| m.get(&key).cloned()).unwrap_or(key)
}
