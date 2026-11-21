//! Occluders between the camera and the body dither out (`src/scenes/eliteGates/egOcclude.js`): a camera ray from the
//! eye to the body's points is tried against each marked piece of a mesh (its box, then its own triangles); a piece it
//! crosses eases down to `EG_OCCLUDE_KEEP` of its fragments over `EG_OCCLUDE_FADE_S`, and back once the ray is clear.
//!
//! The JS draws through the renderer (meshView, setDissolve); here the pass answers a [`DitherDraw`] instead: the
//! sub-mesh ranges of the rest of the mesh and of each share's pieces. The app records the whole mesh's shadow (when
//! `shadow`), draws `rest`, then each share's ranges at that dissolve share, and sets the dissolve back to 1. While a
//! plan is answered the pass hides the mesh's own draw ([`Occluders::hides`]).

use dfo_scene::elite::ruin::Occluder;
use dfo_scene::mesh::{ModelMesh, SubMeshDraw};

use dfo_js::jsmath::hypot as js_hypot;

/// The share of an occluder's fragments kept while it stands between the camera and the body.
pub const EG_OCCLUDE_KEEP: f64 = 0.25;
/// How long an occluder takes to dither out to its keep, and back (s).
pub const EG_OCCLUDE_FADE_S: f64 = 0.2;
/// How far short of the body's point the ray stops (m): the ground it stands on is no occluder.
pub const EG_OCCLUDE_BODY_M: f64 = 0.3;
/// The body's second point over its feet (m): its chest.
pub const EG_OCCLUDE_CHEST_M: f64 = 0.9;
/// The most views the JS keeps for one mesh; kept for the app's own view cache.
pub const EG_OCCLUDE_VIEWS_MAX: usize = 64;

type V3 = [f64; 3];

/// egSegTri: whether the segment from `o` along unit `d` for `len` crosses triangle `k` of `t` (nine floats a
/// triangle), from either face. Moller-Trumbore.
#[allow(clippy::manual_range_contains)] // a NaN `u` passes on, as the JS's
pub fn eg_seg_tri(o: &V3, d: &V3, len: f64, t: &[f32], k: usize) -> bool {
    let i = k * 9;
    let f = |j: usize| t[i + j] as f64;
    let (e1x, e1y, e1z) = (f(3) - f(0), f(4) - f(1), f(5) - f(2));
    let (e2x, e2y, e2z) = (f(6) - f(0), f(7) - f(1), f(8) - f(2));
    let (px, py, pz) = (d[1] * e2z - d[2] * e2y, d[2] * e2x - d[0] * e2z, d[0] * e2y - d[1] * e2x);
    let det = e1x * px + e1y * py + e1z * pz;
    if det.abs() < 1e-12 {
        return false; // the segment runs along the triangle's plane
    }
    let inv = 1.0 / det;
    let (sx, sy, sz) = (o[0] - f(0), o[1] - f(1), o[2] - f(2));
    let u = (sx * px + sy * py + sz * pz) * inv;
    if u < 0.0 || u > 1.0 {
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

/// egSegBox: whether the segment from `o` along unit `d` for `len` meets box `b` (`[x0, y0, z0, x1, y1, z1]`).
pub fn eg_seg_box(o: &V3, d: &V3, len: f64, b: &[f64; 6]) -> bool {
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

/// One marked piece: its box, its `n` triangles from triangle `at` of the pass's triangle list, and its runs of the
/// mesh's indices (`[sub-mesh, start index, triangles]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub b: [f64; 6],
    pub at: usize,
    pub n: usize,
    pub r: Vec<[usize; 3]>,
}

/// egOccludersHit: the pieces a segment from `eye` to any of `points` (each stopped `EG_OCCLUDE_BODY_M` short)
/// crosses, in the pieces' order, each once. `None` points are skipped, as the JS's holes.
pub fn eg_occluders_hit(pieces: &[Piece], t: &[f32], eye: &V3, points: &[Option<V3>]) -> Vec<usize> {
    let mut seen = vec![false; pieces.len()];
    for p in points.iter().flatten() {
        let (dx, dy, dz) = (p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]);
        let full = js_hypot(&[dx, dy, dz]);
        let len = full - EG_OCCLUDE_BODY_M;
        if len.is_nan() || len <= 0.0 {
            continue;
        }
        let d = [dx / full, dy / full, dz / full];
        for (i, q) in pieces.iter().enumerate() {
            if seen[i] || !eg_seg_box(eye, &d, len, &q.b) {
                continue;
            }
            seen[i] = (q.at..q.at + q.n).any(|k| eg_seg_tri(eye, &d, len, t, k));
        }
    }
    (0..pieces.len()).filter(|&i| seen[i]).collect()
}

/// egOccludeEase: a piece's share kept after `dt` (s), toward the keep while `hit`, toward whole when not.
pub fn eg_occlude_ease(k: f64, hit: bool, dt: f64) -> f64 {
    let dt = if dt.is_nan() { 0.0 } else { dt.max(0.0) };
    let step = ((1.0 - EG_OCCLUDE_KEEP) * dt) / EG_OCCLUDE_FADE_S;
    if hit {
        EG_OCCLUDE_KEEP.max(k - step)
    } else {
        1f64.min(k + step)
    }
}

/// egOccludeRanges: the runs of `ids`' pieces, merged where one ends where the next begins, as sub-meshes of `subs`;
/// `cut` true answers every sub-mesh's runs outside them instead (the rest of the mesh).
pub fn eg_occlude_ranges(subs: &[SubMeshDraw], pieces: &[Piece], ids: &[usize], cut: bool) -> Vec<SubMeshDraw> {
    let mut by: Vec<Vec<(u32, u32)>> = vec![Vec::new(); subs.len()];
    for &i in ids {
        for &[s, at, n] in &pieces[i].r {
            by[s].push((at as u32, n as u32 * 3));
        }
    }
    let mut out = Vec::new();
    let mut put = |s: usize, at: u32, len: u32| {
        if len > 0 {
            out.push(SubMeshDraw {
                archive: subs[s].archive,
                record: subs[s].record,
                start_index: at,
                index_count: len,
            });
        }
    };
    for (s, runs) in by.iter_mut().enumerate() {
        runs.sort_by_key(|r| r.0);
        let mut merged: Vec<(u32, u32)> = Vec::new();
        for &(at, len) in runs.iter() {
            match merged.last_mut() {
                Some(m) if m.0 + m.1 == at => m.1 += len,
                _ => merged.push((at, len)),
            }
        }
        if !cut {
            for &(at, len) in &merged {
                put(s, at, len);
            }
            continue;
        }
        let mut from = subs[s].start_index;
        let end = from + subs[s].index_count;
        for &(at, len) in &merged {
            put(s, from, at - from);
            from = at + len;
        }
        put(s, from, end - from);
    }
    out
}

/// A dithering frame's draw: the whole mesh's shadow recorded when `shadow`, `rest` drawn whole, then each share's
/// ranges at that dissolve share (in the JS's order).
#[derive(Clone, Debug, PartialEq)]
pub struct DitherDraw {
    pub shadow: bool,
    pub rest: Vec<SubMeshDraw>,
    pub shares: Vec<(f64, Vec<SubMeshDraw>)>,
}

/// What the pass holds and drew last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OccludeStats {
    pub pieces: usize,
    pub tris: usize,
    pub dithering: usize,
    pub gl_draws: usize,
    pub hidden: bool,
}

/// createEgOccluders: one mesh's dither pass.
#[derive(Debug, Default)]
pub struct Occluders {
    shadow: bool,
    mesh: bool,
    stood: bool,
    hid: bool,
    last_draws: usize,
    subs: Vec<SubMeshDraw>,
    pieces: Vec<Piece>,
    t: Vec<f32>,
    /// Each dithering piece's share kept (1 whole), in the order first hit, as the JS's Map.
    share: Vec<(usize, f64)>,
}

impl Occluders {
    /// `shadow` false for a mesh drawn with no shadow (the ruin's).
    pub fn new(shadow: bool) -> Self {
        Occluders { shadow, ..Default::default() }
    }

    /// The mesh stood: its sub-meshes and its occluders' own triangles kept for the ray. Answers the pieces.
    pub fn set(&mut self, model: &ModelMesh, occ: &[Occluder]) -> usize {
        self.hid = false;
        self.mesh = true;
        self.subs = model.draws.clone();
        self.share.clear();
        let (p, ix) = (&model.positions, &model.indices);
        let has = !p.is_empty() && !ix.is_empty();
        self.t.clear();
        self.pieces.clear();
        let mut at = 0;
        if has {
            for o in occ {
                let first = at;
                for &[_, s, c] in &o.r {
                    for &j in &ix[s..s + c * 3] {
                        let v = j as usize * 3;
                        self.t.extend_from_slice(&p[v..v + 3]);
                        at += 1;
                    }
                }
                self.pieces.push(Piece { b: o.b, at: first / 3, n: (at - first) / 3, r: o.r.clone() });
            }
        }
        self.pieces.len()
    }

    /// The mesh's draw stood in this context: the one this pass hides while pieces dither.
    pub fn stand(&mut self) {
        self.hid = false;
        self.stood = true;
        self.share.clear();
    }

    /// Gone: the mesh, its pieces and the shares let go.
    pub fn clear(&mut self) {
        let shadow = self.shadow;
        *self = Occluders::new(shadow);
    }

    /// Whether the mesh's own draw is hidden this frame (the pass draws it instead).
    pub fn hides(&self) -> bool {
        self.hid
    }

    /// This frame's ray (`eye` and the body's points; none tries nothing) and every share eased by `dt`. Answers how
    /// many pieces dither.
    pub fn frame(&mut self, eye: Option<V3>, points: &[Option<V3>], dt: f64) -> usize {
        if self.share.is_empty() && (!self.mesh || eye.is_none() || points.is_empty()) {
            return 0;
        }
        let hit = match eye {
            Some(e) if self.mesh => eg_occluders_hit(&self.pieces, &self.t, &e, points),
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

    /// The draw: `None` while no piece dithers (the mesh's own draw stands whole); else the plan, and the mesh's own
    /// draw hidden.
    pub fn draw(&mut self) -> Option<DitherDraw> {
        self.last_draws = 0;
        let act: Vec<(usize, f64)> = self.share.iter().copied().filter(|e| e.1 < 1.0).collect();
        if act.is_empty() || !self.stood || !self.mesh {
            self.hid = false;
            return None;
        }
        let mut ids: Vec<usize> = act.iter().map(|e| e.0).collect();
        ids.sort_unstable();
        let rest = eg_occlude_ranges(&self.subs, &self.pieces, &ids, true);
        self.hid = true;
        self.last_draws += rest.len();
        let mut by: Vec<(f64, Vec<usize>)> = Vec::new();
        for &(i, k) in &act {
            match by.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(i),
                None => by.push((k, vec![i])),
            }
        }
        let shares: Vec<(f64, Vec<SubMeshDraw>)> = by
            .into_iter()
            .map(|(k, mut g)| {
                g.sort_unstable();
                (k, eg_occlude_ranges(&self.subs, &self.pieces, &g, false))
            })
            .collect();
        self.last_draws += shares.iter().map(|s| s.1.len()).sum::<usize>();
        Some(DitherDraw { shadow: self.shadow, rest, shares })
    }

    /// Each dithering piece's share: `(piece, share)`.
    pub fn shares(&self) -> Vec<(usize, f64)> {
        self.share.iter().copied().filter(|e| e.1 < 1.0).collect()
    }

    pub fn stats(&self) -> OccludeStats {
        OccludeStats {
            pieces: self.pieces.len(),
            tris: self.t.len() / 9,
            dithering: self.share.iter().filter(|e| e.1 < 1.0).count(),
            gl_draws: self.last_draws,
            hidden: self.hid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: [f32; 18] = [0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 1.0, 1.0, 3.0, 3.0, 1.0, 3.0, 1.0, 3.0, 3.3];

    fn unit(v: V3) -> V3 {
        let l = js_hypot(&v);
        [v[0] / l, v[1] / l, v[2] / l]
    }

    fn sm(record: u32, start: u32, tris: u32) -> SubMeshDraw {
        SubMeshDraw { archive: 9, record, start_index: start, index_count: tris * 3 }
    }

    fn rows(v: &[SubMeshDraw]) -> Vec<[u32; 3]> {
        v.iter().map(|s| [s.record, s.start_index, s.index_count / 3]).collect()
    }

    // Pinned from a Node run of src/scenes/eliteGates/egOcclude.js on the same inputs.
    #[test]
    fn segment_tests_match_the_js() {
        let (o, d) = ([0.4, 0.3, -1.0], unit([0.1, 0.05, 1.0]));
        let tri = [
            eg_seg_tri(&o, &d, 5.0, &T, 0),
            eg_seg_tri(&o, &d, 0.5, &T, 0),
            eg_seg_tri(&[1.5, 1.5, -2.0], &[0.0, 0.0, 1.0], 10.0, &T, 1),
            eg_seg_tri(&[0.4, 0.3, 1.0], &[1.0, 0.0, 0.0], 10.0, &T, 0),
        ];
        assert_eq!(tri, [true, false, true, false]);
        let bx = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let boxes = [
            eg_seg_box(&o, &d, 5.0, &bx),
            eg_seg_box(&o, &d, 0.5, &bx),
            eg_seg_box(&[5.0, 5.0, 5.0], &[1.0, 0.0, 0.0], 10.0, &bx),
            eg_seg_box(&[0.5, 0.5, -3.0], &[0.0, 0.0, 1.0], 10.0, &bx),
        ];
        assert_eq!(boxes, [true, false, false, true]);
    }

    fn pieces() -> Vec<Piece> {
        vec![
            Piece { b: [0.0, 0.0, 0.0, 2.0, 2.0, 0.001], at: 0, n: 1, r: vec![] },
            Piece { b: [1.0, 1.0, 3.0, 3.0, 3.0, 3.3], at: 1, n: 1, r: vec![] },
        ]
    }

    #[test]
    fn the_ray_eases_and_ranges_match_the_js() {
        let p = pieces();
        let pts = [Some([0.5, 0.4, 4.0]), Some([1.6, 1.6, 6.0]), None];
        assert_eq!(eg_occluders_hit(&p, &T, &[0.4, 0.3, -1.0], &pts), vec![0, 1]);
        assert!(eg_occluders_hit(&p, &T, &[1.5, 1.5, -2.0], &[Some([1.5, 1.5, 3.1])]).is_empty());
        let ease = [
            eg_occlude_ease(1.0, true, 0.05),
            eg_occlude_ease(0.3, true, 0.1),
            eg_occlude_ease(0.5, false, 0.1),
            eg_occlude_ease(0.9, false, 1.0),
            eg_occlude_ease(0.7, true, f64::NAN),
        ];
        assert_eq!(ease, [0.8125, 0.25, 0.875, 1.0, 0.7]);
        let subs = [sm(1, 0, 10), sm(2, 30, 6)];
        let pr = vec![
            Piece { b: [0.0; 6], at: 0, n: 0, r: vec![[0, 3, 2], [1, 30, 1]] },
            Piece { b: [0.0; 6], at: 0, n: 0, r: vec![[0, 9, 1]] },
            Piece { b: [0.0; 6], at: 0, n: 0, r: vec![[0, 21, 3]] },
        ];
        assert_eq!(rows(&eg_occlude_ranges(&subs, &pr, &[2, 0, 1], false)), [[1, 3, 3], [1, 21, 3], [2, 30, 1]]);
        assert_eq!(rows(&eg_occlude_ranges(&subs, &pr, &[0, 1, 2], true)), [[1, 0, 1], [1, 12, 3], [2, 33, 5]]);
    }

    #[test]
    fn a_piece_in_the_way_dithers_and_comes_back() {
        // A quad across the ray at z 2 (two triangles, sub-mesh 0's indices 0..6), the rest of the mesh after it.
        let model = ModelMesh {
            positions: vec![-1.0, -1.0, 2.0, 1.0, -1.0, 2.0, 1.0, 1.0, 2.0, -1.0, 1.0, 2.0],
            indices: vec![0, 1, 2, 0, 2, 3, 0, 1, 2],
            draws: vec![sm(4, 0, 3)],
            ..Default::default()
        };
        let occ = [Occluder { b: [-1.0, -1.0, 2.0, 1.0, 1.0, 2.0], r: vec![[0, 0, 2]] }];
        let mut o = Occluders::new(false);
        assert_eq!(o.set(&model, &occ), 1);
        o.stand();
        assert!(o.draw().is_none() && !o.hides());
        let eye = Some([0.1, 0.2, -3.0]);
        let body = [Some([0.0, 0.0, 6.0])];
        assert_eq!(o.frame(eye, &body, 0.1), 1);
        let d = o.draw().expect("a dithering frame draws");
        assert!(o.hides() && !d.shadow);
        assert_eq!(rows(&d.rest), [[4, 6, 1]]);
        assert_eq!(d.shares.len(), 1);
        assert_eq!((d.shares[0].0, rows(&d.shares[0].1)), (0.625, vec![[4, 0, 2]]));
        assert_eq!(o.stats().gl_draws, 2);
        // the ray clear: back to whole in (1 - 0.625) / 3.75 s, then the mesh's own draw again
        assert_eq!(o.frame(eye, &[Some([0.0, 0.0, 1.0])], 0.05), 1);
        assert_eq!(o.frame(None, &[], 0.1), 0);
        assert!(o.draw().is_none() && !o.hides());
        // first person tries nothing
        assert_eq!(o.frame(None, &body, 0.1), 0);
    }
}
