//! The circle's rock between the camera and the body dithered out (`src/scenes/eliteGates/egOcclude.js`): each frame in
//! third person a segment from the eye to the body's pivot and its chest, stopped short of the body, is tried against
//! every occluder piece's box and then its triangles; a piece it crosses dithers down to EG_OCCLUDE_KEEP and back.
//! The JS draws through renderer views; here [`Occluders::draw_plan`] answers the same draw as index ranges (the rest
//! of the mesh whole, each share's pieces at that share) for dfo-render's ordered dither.
// `!(x > 0)` keeps the JS's NaN arm: a NaN length tries nothing.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_scene::mesh::ModelMesh;

/// The share of an occluder's fragments kept while it stands between the camera and the body (4 of bayer4's 16).
pub const EG_OCCLUDE_KEEP: f64 = 0.25;
/// How long an occluder takes to dither out to its keep, and back (s).
pub const EG_OCCLUDE_FADE_S: f64 = 0.2;
/// How far short of the body's point the ray stops (m).
pub const EG_OCCLUDE_BODY_M: f64 = 0.3;
/// The body's second point over its feet (m): its chest.
pub const EG_OCCLUDE_CHEST_M: f64 = 0.9;

/// An occluder as the circle's model marks it: its box `[x0, y0, z0, x1, y1, z1]` and its runs of the mesh's indices,
/// each `[sub_mesh, start_index, triangles]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder {
    pub b: [f64; 6],
    pub r: Vec<[u32; 3]>,
}

/// A piece the ray tries: its box, its first triangle in the kept triangles and how many, its runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub b: [f64; 6],
    pub at: usize,
    pub n: usize,
    pub r: Vec<[u32; 3]>,
}

/// egSegTri: whether the segment from `o` along unit `d` for `len` crosses triangle `k` of `t` (nine floats a
/// triangle), from either face. Moller-Trumbore.
pub fn eg_seg_tri(o: [f64; 3], d: [f64; 3], len: f64, t: &[f32], k: usize) -> bool {
    let i = k * 9;
    let g = |j: usize| t[i + j] as f64;
    let (e1x, e1y, e1z) = (g(3) - g(0), g(4) - g(1), g(5) - g(2));
    let (e2x, e2y, e2z) = (g(6) - g(0), g(7) - g(1), g(8) - g(2));
    let (px, py, pz) = (d[1] * e2z - d[2] * e2y, d[2] * e2x - d[0] * e2z, d[0] * e2y - d[1] * e2x);
    let det = e1x * px + e1y * py + e1z * pz;
    if det.abs() < 1e-12 {
        return false;
    }
    let inv = 1.0 / det;
    let (sx, sy, sz) = (o[0] - g(0), o[1] - g(1), o[2] - g(2));
    let u = (sx * px + sy * py + sz * pz) * inv;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let (qx, qy, qz) = (sy * e1z - sz * e1y, sz * e1x - sx * e1z, sx * e1y - sy * e1x);
    let v = (d[0] * qx + d[1] * qy + d[2] * qz) * inv;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let tt = (e2x * qx + e2y * qy + e2z * qz) * inv;
    tt > 0.0 && tt < len
}

/// egSegBox: whether the segment from `o` along unit `d` for `len` meets box `b`. The slab test.
pub fn eg_seg_box(o: [f64; 3], d: [f64; 3], len: f64, b: &[f64; 6]) -> bool {
    let (mut t0, mut t1) = (0.0, len);
    for a in 0..3 {
        if d[a].abs() < 1e-12 {
            if o[a] < b[a] || o[a] > b[a + 3] {
                return false;
            }
            continue;
        }
        let (mut ta, mut tb) = ((b[a] - o[a]) / d[a], (b[a + 3] - o[a]) / d[a]);
        if ta > tb {
            std::mem::swap(&mut ta, &mut tb);
        }
        if ta > t0 {
            t0 = ta;
        }
        if tb < t1 {
            t1 = tb;
        }
        if t0 > t1 {
            return false;
        }
    }
    true
}

/// egOccludersHit: the indices of `pieces` a segment from `eye` to any of `points` (stopped EG_OCCLUDE_BODY_M short)
/// crosses, in the pieces' order, each once.
pub fn eg_occluders_hit(pieces: &[Piece], t: &[f32], eye: [f64; 3], points: &[[f64; 3]]) -> Vec<usize> {
    let mut seen = vec![false; pieces.len()];
    for p in points {
        let (dx, dy, dz) = (p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]);
        let full = dfo_motor::jsmath::hypot(&[dx, dy, dz]);
        let len = full - EG_OCCLUDE_BODY_M;
        if !(len > 0.0) {
            continue;
        }
        let d = [dx / full, dy / full, dz / full];
        for (i, q) in pieces.iter().enumerate() {
            if seen[i] || !eg_seg_box(eye, d, len, &q.b) {
                continue;
            }
            seen[i] = (q.at..q.at + q.n).any(|k| eg_seg_tri(eye, d, len, t, k));
        }
    }
    (0..pieces.len()).filter(|&i| seen[i]).collect()
}

/// egOccludeEase: an occluder's share kept after `dt` (s), toward EG_OCCLUDE_KEEP while hit, toward whole when not.
pub fn eg_occlude_ease(k: f64, hit: bool, dt: f64) -> f64 {
    let dt = if dt.is_nan() { 0.0 } else { dt.max(0.0) };
    let step = ((1.0 - EG_OCCLUDE_KEEP) * dt) / EG_OCCLUDE_FADE_S;
    if hit {
        EG_OCCLUDE_KEEP.max(k - step)
    } else {
        (k + step).min(1.0)
    }
}

/// One index range of the circle's mesh to draw (a sub-mesh's picture, its first index, its triangles).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub archive: u32,
    pub record: u32,
    pub start_index: u32,
    pub primitive_count: u32,
}

/// egOccludeRanges: the runs of `ids`' pieces merged where one ends where the next begins, as ranges of `model`'s
/// sub-meshes; `cut` answers every sub-mesh's runs outside them instead (the rest of the mesh).
pub fn eg_occlude_ranges(model: &ModelMesh, pieces: &[Piece], ids: &[usize], cut: bool) -> Vec<Range> {
    let subs = &model.draws;
    let mut by: Vec<Vec<[u32; 2]>> = vec![Vec::new(); subs.len()];
    for &i in ids {
        for &[s, at, n] in &pieces[i].r {
            by[s as usize].push([at, n * 3]);
        }
    }
    let mut out = Vec::new();
    let mut put = |s: usize, at: u32, len: u32| {
        if len > 0 {
            out.push(Range {
                archive: subs[s].archive,
                record: subs[s].record,
                start_index: at,
                primitive_count: len / 3,
            });
        }
    };
    for (s, runs) in by.iter_mut().enumerate() {
        runs.sort_by_key(|r| r[0]);
        let mut merged: Vec<[u32; 2]> = Vec::new();
        for &[at, len] in runs.iter() {
            match merged.last_mut() {
                Some(m) if m[0] + m[1] == at => m[1] += len,
                _ => merged.push([at, len]),
            }
        }
        if !cut {
            for &[at, len] in &merged {
                put(s, at, len);
            }
            continue;
        }
        let mut from = subs[s].start_index;
        let end = from + subs[s].index_count;
        for &[at, len] in &merged {
            put(s, from, at.saturating_sub(from));
            from = at + len;
        }
        put(s, from, end.saturating_sub(from));
    }
    out
}

/// What the dither pass draws this frame: the rest of the mesh whole (and its whole shadow, unless the mesh is drawn
/// without one), then each share's pieces at that share.
#[derive(Clone, Debug, PartialEq)]
pub struct DitherPlan {
    pub shadow: bool,
    pub rest: Vec<Range>,
    pub shares: Vec<(f64, Vec<Range>)>,
}

/// createEgOccluders: the circle's occluders on this screen.
#[derive(Debug, Default)]
pub struct Occluders {
    model: Option<ModelMesh>,
    pieces: Vec<Piece>,
    t: Vec<f32>,
    /// Each dithering piece's share kept (1 whole), in the order the pieces first dithered.
    share: Vec<(usize, f64)>,
    shadow: bool,
}

impl Occluders {
    /// `shadow` false for a mesh drawn without a shadow (the ruin's).
    pub fn new(shadow: bool) -> Self {
        Occluders { shadow, ..Default::default() }
    }

    /// The circle stood: the model it was made from and its occluders; only their own triangles are kept for the ray.
    /// Answers how many pieces it holds.
    pub fn set(&mut self, model: ModelMesh, occ: &[Occluder]) -> usize {
        self.share.clear();
        self.t.clear();
        self.pieces.clear();
        let (p, idx) = (&model.positions, &model.indices);
        let mut at = 0usize;
        if !p.is_empty() && !idx.is_empty() {
            for o in occ {
                let first = at;
                for &[_, s, c] in &o.r {
                    for j in s..s + c * 3 {
                        let v = idx[j as usize] as usize * 3;
                        self.t.extend_from_slice(&p[v..v + 3]);
                        at += 1;
                    }
                }
                self.pieces.push(Piece { b: o.b, at: first / 3, n: (at - first) / 3, r: o.r.clone() });
            }
        }
        self.model = Some(model);
        self.pieces.len()
    }

    /// Gone: the model, the pieces and the shares let go.
    pub fn clear(&mut self) {
        self.model = None;
        self.pieces.clear();
        self.t.clear();
        self.share.clear();
    }

    /// The context's draw changed (a stand's, a swap's): every share starts whole.
    pub fn stand(&mut self) {
        self.share.clear();
    }

    /// One frame's ray (`eye` and the body's points; None in first person or for a witness) and every share eased by
    /// `dt`. Answers how many pieces dither.
    pub fn frame(&mut self, eye: Option<[f64; 3]>, points: &[[f64; 3]], dt: f64) -> usize {
        let ray = self.model.is_some() && eye.is_some() && !points.is_empty();
        if self.share.is_empty() && !ray {
            return 0;
        }
        let hit = match (ray, eye) {
            (true, Some(e)) => eg_occluders_hit(&self.pieces, &self.t, e, points),
            _ => Vec::new(),
        };
        for &i in &hit {
            match self.share.iter_mut().find(|e| e.0 == i) {
                Some(e) => e.1 = eg_occlude_ease(e.1, true, dt),
                None => self.share.push((i, eg_occlude_ease(1.0, true, dt))),
            }
        }
        self.share.retain_mut(|e| {
            if hit.contains(&e.0) {
                return true;
            }
            e.1 = eg_occlude_ease(e.1, false, dt);
            e.1 < 1.0
        });
        self.share.iter().filter(|e| e.1 < 1.0).count()
    }

    /// The frame's draw, or None while nothing dithers (the loop draws the circle whole).
    pub fn draw_plan(&self) -> Option<DitherPlan> {
        let model = self.model.as_ref()?;
        let act: Vec<(usize, f64)> = self.share.iter().copied().filter(|e| e.1 < 1.0).collect();
        if act.is_empty() {
            return None;
        }
        let mut ids: Vec<usize> = act.iter().map(|e| e.0).collect();
        ids.sort_unstable();
        let rest = eg_occlude_ranges(model, &self.pieces, &ids, true);
        let mut shares: Vec<(f64, Vec<usize>)> = Vec::new();
        for (i, k) in act {
            match shares.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(i),
                None => shares.push((k, vec![i])),
            }
        }
        let shares = shares
            .into_iter()
            .map(|(k, mut g)| {
                g.sort_unstable();
                (k, eg_occlude_ranges(model, &self.pieces, &g, false))
            })
            .collect();
        Some(DitherPlan { shadow: self.shadow, rest, shares })
    }

    /// Each dithering piece's share: `(piece, share)`.
    pub fn shares(&self) -> Vec<(usize, f64)> {
        self.share.iter().copied().filter(|e| e.1 < 1.0).collect()
    }

    /// How many pieces and triangles it holds.
    pub fn stats(&self) -> (usize, usize) {
        (self.pieces.len(), self.t.len() / 9)
    }
}
