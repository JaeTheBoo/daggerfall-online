//! arenaModel.js: the colosseum (model 864102), Kamer's "Daggerfall Arena" half read back off the vendored index and
//! binary (vendor/daggerfall-arena/Models/864102.json and .bin, not game data) plus the classic pieces it lists out of
//! the player's ARCH3D, composed one sub-mesh a picture; its stair runs and the collider-only ramps over them; and the
//! seal that cuts its T-junctions and sets back its coplanar overlaps.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::makers::js::round;
use crate::mesh::{js_hypot, ModelMesh, SubMeshDraw};

/// The prefab's id (DFARENA.RMB places it).
pub const ARENA_MODEL_ID: u32 = 864102;
/// A piece's turns: 0-3 a quarter turn about +Y each; 4-7 the same after a mirror in x.
pub const PIECE_TURNS: u32 = 8;

type V3 = [f64; 3];

/// pieceTransform: a point or normal under a piece's turn (the mirror first, then the quarter turns).
pub fn piece_transform(v: V3, turn: u32) -> V3 {
    let (x, y, z) = (if turn >= 4 { -v[0] } else { v[0] }, v[1], v[2]);
    match turn & 3 {
        0 => [x, y, z],
        1 => [-z, y, x],
        2 => [-x, y, -z],
        _ => [z, y, -x],
    }
}

fn f32_at(bin: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(bin[at..at + 4].try_into().unwrap())
}

fn num(v: &Value) -> u64 {
    v.as_u64().expect("a whole number")
}

/// decodeArenaModel: Kamer's half from the index (JSON) and binary, sub-meshes with no triangles dropped.
pub fn decode_arena_model(index: &Value, bin: &[u8]) -> ModelMesh {
    let a = &index["attributes"];
    let n = num(&index["vertexCount"]) as usize;
    let floats = |name: &str, k: usize| -> Vec<f32> {
        let off = num(&a[name]["offset"]) as usize;
        (0..n * k).map(|i| f32_at(bin, off + i * 4)).collect()
    };
    let (io, ic) = (num(&a["indices"]["offset"]) as usize, num(&a["indices"]["count"]) as usize);
    let indices = (0..ic).map(|i| u16::from_le_bytes([bin[io + i * 2], bin[io + i * 2 + 1]]) as u32).collect();
    let draws = index["submeshes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| num(&s["count"]) > 0)
        .map(|s| SubMeshDraw {
            archive: num(&s["archive"]) as u32,
            record: num(&s["record"]) as u32,
            start_index: num(&s["start"]) as u32,
            index_count: num(&s["count"]) as u32,
        })
        .collect();
    ModelMesh { positions: floats("position", 3), normals: floats("normal", 3), uvs: floats("uv0", 2), indices, draws }
}

/// One of the index's pieces: a classic model, its turn, where it stands, the triangles it keeps (None: all) and the
/// triangles it retextures.
#[derive(Clone, Debug)]
pub struct Piece {
    pub model: u32,
    pub turn: u32,
    pub at: V3,
    pub keep: Option<HashSet<u32>>,
    pub retexture: HashMap<u32, (u32, u32)>,
}

impl Piece {
    /// A piece of the index (`{ model, turn, at, keep: 'all' | [t], retexture?: { t: [archive, record] } }`).
    pub fn from_json(p: &Value) -> Piece {
        let at = p["at"].as_array().unwrap();
        Piece {
            model: num(&p["model"]) as u32,
            turn: num(&p["turn"]) as u32,
            at: [at[0].as_f64().unwrap(), at[1].as_f64().unwrap(), at[2].as_f64().unwrap()],
            keep: p["keep"].as_array().map(|l| l.iter().map(|t| num(t) as u32).collect()),
            retexture: p["retexture"].as_object().map_or_else(HashMap::new, |m| {
                m.iter().map(|(k, v)| (k.parse().unwrap(), (num(&v[0]) as u32, num(&v[1]) as u32))).collect()
            }),
        }
    }
}

/// The index's pieces.
pub fn arena_pieces(index: &Value) -> Vec<Piece> {
    index["pieces"].as_array().map_or_else(Vec::new, |l| l.iter().map(Piece::from_json).collect())
}

/// arenaPieceModel: the triangles a piece keeps out of its classic model, turned and placed (a mirrored piece's wound
/// back), grouped by picture in the order first met.
pub fn arena_piece_model(classic: &ModelMesh, piece: &Piece) -> ModelMesh {
    let mirrored = piece.turn >= 4;
    let mut groups: Vec<((u32, u32), Vec<u32>)> = Vec::new();
    for sm in &classic.draws {
        let (t0, n) = (sm.start_index / 3, sm.index_count / 3);
        for t in t0..t0 + n {
            if piece.keep.as_ref().is_some_and(|k| !k.contains(&t)) {
                continue;
            }
            let to = piece.retexture.get(&t).copied().unwrap_or((sm.archive, sm.record));
            match groups.iter_mut().find(|g| g.0 == to) {
                Some(g) => g.1.push(t),
                None => groups.push((to, vec![t])),
            }
        }
    }
    let mut m = ModelMesh::default();
    for ((archive, record), list) in groups {
        let start_index = m.indices.len() as u32;
        for &t in &list {
            let mut corners: Vec<usize> = (0..3).map(|c| classic.indices[t as usize * 3 + c] as usize).collect();
            if mirrored {
                corners.reverse();
            }
            for v in corners {
                let read = |a: &[f32]| [a[v * 3] as f64, a[v * 3 + 1] as f64, a[v * 3 + 2] as f64];
                let p = piece_transform(read(&classic.positions), piece.turn);
                let nn = piece_transform(read(&classic.normals), piece.turn);
                m.indices.push((m.positions.len() / 3) as u32);
                m.positions.extend([p[0] + piece.at[0], p[1] + piece.at[1], p[2] + piece.at[2]].map(|x| x as f32));
                m.normals.extend(nn.map(|x| x as f32));
                m.uvs.extend([classic.uvs[v * 2], classic.uvs[v * 2 + 1]]);
            }
        }
        m.draws.push(SubMeshDraw { archive, record, start_index, index_count: list.len() as u32 * 3 });
    }
    m
}

/// composeArenaModel: the parts end to end, one sub-mesh a picture (the pictures in the order first met, each picture's
/// triangles in the parts' order); an index no sub-mesh names kept at the tail.
pub fn compose_arena_model(parts: &[ModelMesh]) -> ModelMesh {
    let mut m = ModelMesh::default();
    struct Run {
        part: usize,
        start: u32,
        count: u32,
        v0: u32,
    }
    let mut by_picture: Vec<((u32, u32), Vec<Run>, u32)> = Vec::new();
    let mut v0 = 0u32;
    for (pi, p) in parts.iter().enumerate() {
        m.positions.extend_from_slice(&p.positions);
        m.normals.extend_from_slice(&p.normals);
        m.uvs.extend_from_slice(&p.uvs);
        for s in &p.draws {
            let k = (s.archive, s.record);
            let i = by_picture.iter().position(|g| g.0 == k).unwrap_or_else(|| {
                by_picture.push((k, Vec::new(), 0));
                by_picture.len() - 1
            });
            let g = &mut by_picture[i];
            g.1.push(Run { part: pi, start: s.start_index, count: s.index_count, v0 });
            g.2 += s.index_count / 3;
        }
        v0 += (p.positions.len() / 3) as u32;
    }
    let ni: usize = parts.iter().map(|p| p.indices.len()).sum();
    for ((archive, record), runs, n) in &by_picture {
        let start_index = m.indices.len() as u32;
        for r in runs {
            let src = &parts[r.part].indices;
            m.indices.extend((0..r.count).map(|i| src[(r.start + i) as usize] + r.v0));
        }
        m.draws.push(SubMeshDraw { archive: *archive, record: *record, start_index, index_count: n * 3 });
    }
    if m.indices.len() < ni {
        let mut base = 0u32;
        for p in parts {
            let mut named = vec![false; p.indices.len()];
            for s in &p.draws {
                named[s.start_index as usize..(s.start_index + s.index_count) as usize].fill(true);
            }
            m.indices.extend(p.indices.iter().zip(&named).filter(|(_, &n)| !n).map(|(&i, _)| i + base));
            base += (p.positions.len() / 3) as u32;
        }
    }
    m
}

/// buildArenaModel: Kamer's half and every piece out of the player's ARCH3D (`classic_of` None: that piece is not
/// drawn).
pub fn build_arena_model(index: &Value, bin: &[u8], mut classic_of: impl FnMut(u32) -> Option<ModelMesh>) -> ModelMesh {
    let mut parts = vec![decode_arena_model(index, bin)];
    for piece in arena_pieces(index) {
        if let Some(classic) = classic_of(piece.model) {
            parts.push(arena_piece_model(&classic, &piece));
        }
    }
    compose_arena_model(&parts)
}

// The stairs, walkable: every stair run of the mesh gets a collider-only ramp over its nosings.
pub const STAIR_RISER_MIN: f64 = 0.1;
pub const STAIR_RISER_MAX: f64 = 0.48;
pub const TREAD_MIN: f64 = 0.15;
pub const TREAD_MAX: f64 = 0.8;
pub const RUN_W_MIN: f64 = 0.5;
pub const RUN_MIN: usize = 3;
pub const RAMP_LIFT: f64 = 0.02;
pub const RAMP_BELOW: f64 = 0.6;

/// A riser's top edge: `s` along the way up, `y` its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nosing {
    pub s: f64,
    pub y: f64,
}

/// A stair run (arenaStairRuns' record).
#[derive(Clone, Debug, PartialEq)]
pub struct StairRun {
    pub up: [f64; 2],
    pub side: [f64; 2],
    pub t0: f64,
    pub t1: f64,
    pub nosings: Vec<Nosing>,
    pub foot: f64,
}

#[derive(Clone, Copy)]
struct Riser {
    hx: f64,
    hz: f64,
    dist: f64,
    ylo: f64,
    yhi: f64,
    t0: f64,
    t1: f64,
}

fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// arenaStairRuns: the stair runs read off the model's drawn triangles.
pub fn arena_stair_runs(model: &ModelMesh) -> Vec<StairRun> {
    let (p, ix) = (&model.positions, &model.indices);
    let pf = |i: usize| p[i] as f64;
    let near = |a: f64, b: f64, e: f64| (a - b).abs() <= e;
    let mut risers: Vec<Riser> = Vec::new();
    for sm in &model.draws {
        let mut t = sm.start_index as usize;
        while t < (sm.start_index + sm.index_count) as usize {
            let (a, b, c) = (ix[t] as usize * 3, ix[t + 1] as usize * 3, ix[t + 2] as usize * 3);
            t += 3;
            let e1 = [pf(b) - pf(a), pf(b + 1) - pf(a + 1), pf(b + 2) - pf(a + 2)];
            let e2 = [pf(c) - pf(a), pf(c + 1) - pf(a + 1), pf(c + 2) - pf(a + 2)];
            let n = cross(e1, e2);
            let l = js_hypot(&n);
            if l.is_nan() || l <= 1e-9 || (n[1] / l).abs() > 0.05 {
                continue;
            }
            let ylo = pf(a + 1).min(pf(b + 1)).min(pf(c + 1));
            let yhi = pf(a + 1).max(pf(b + 1)).max(pf(c + 1));
            if yhi - ylo < STAIR_RISER_MIN || yhi - ylo > STAIR_RISER_MAX {
                continue;
            }
            let hl = js_hypot(&[n[0], n[2]]);
            let (mut hx, mut hz) = (n[0] / hl, n[2] / hl);
            if hx < -1e-6 || (hx.abs() <= 1e-6 && hz < 0.0) {
                hx = -hx;
                hz = -hz;
            }
            let dist = pf(a) * hx + pf(a + 2) * hz;
            let ts = [a, b, c].map(|v| pf(v) * -hz + pf(v + 2) * hx);
            let (t0, t1) = (ts[0].min(ts[1]).min(ts[2]), ts[0].max(ts[1]).max(ts[2]));
            let same = risers.iter_mut().find(|r| {
                near(r.hx, hx, 0.01)
                    && near(r.hz, hz, 0.01)
                    && near(r.dist, dist, 0.02)
                    && near(r.ylo, ylo, 0.02)
                    && near(r.yhi, yhi, 0.02)
                    && t0 <= r.t1 + 0.02
                    && t1 >= r.t0 - 0.02
            });
            match same {
                Some(r) => {
                    r.t0 = r.t0.min(t0);
                    r.t1 = r.t1.max(t1);
                }
                None => risers.push(Riser { hx, hz, dist, ylo, yhi, t0, t1 }),
            }
        }
    }
    let wide: Vec<Riser> = risers.into_iter().filter(|r| r.t1 - r.t0 >= RUN_W_MIN).collect();
    // the riser standing on a's top, a tread on the way `sign` (0: either), sharing its width: (index, d, overlap)
    let next_of = |ai: usize, sign: f64| -> Option<(usize, f64, f64)> {
        let a = wide[ai];
        let mut best: Option<(usize, f64, f64)> = None;
        for (bi, b) in wide.iter().enumerate() {
            if bi == ai || !near(a.hx, b.hx, 0.01) || !near(a.hz, b.hz, 0.01) || !near(b.ylo, a.yhi, 0.03) {
                continue;
            }
            let d = b.dist - a.dist;
            if d.abs() < TREAD_MIN || d.abs() > TREAD_MAX || (sign != 0.0 && js_sign(d) != sign) {
                continue;
            }
            let ov = a.t1.min(b.t1) - a.t0.max(b.t0);
            if ov < RUN_W_MIN {
                continue;
            }
            if best.is_none_or(|bb| ov > bb.2) {
                best = Some((bi, d, ov));
            }
        }
        best
    };
    let taken: HashSet<usize> = (0..wide.len()).filter_map(|a| next_of(a, 0.0).map(|n| n.0)).collect();
    let mut runs = Vec::new();
    for ai in 0..wide.len() {
        if taken.contains(&ai) {
            continue;
        }
        let Some(first) = next_of(ai, 0.0) else { continue };
        let sign = js_sign(first.1);
        let mut chain = vec![ai];
        let mut n = Some(first);
        while let Some(nb) = n {
            if chain.contains(&nb.0) {
                break;
            }
            chain.push(nb.0);
            n = next_of(nb.0, sign);
        }
        if chain.len() < RUN_MIN {
            continue;
        }
        let t0 = chain.iter().map(|&r| wide[r].t0).fold(f64::NEG_INFINITY, f64::max);
        let t1 = chain.iter().map(|&r| wide[r].t1).fold(f64::INFINITY, f64::min);
        if t1 - t0 < RUN_W_MIN {
            continue;
        }
        let a = wide[ai];
        runs.push(StairRun {
            up: [sign * a.hx, sign * a.hz],
            side: [-a.hz, a.hx],
            t0,
            t1,
            nosings: chain.iter().map(|&r| Nosing { s: sign * wide[r].dist, y: wide[r].yhi }).collect(),
            foot: a.ylo,
        });
    }
    runs
}

/// nosingHull: the upper hull of a run's nosings, `s` rising.
pub fn nosing_hull(nosings: &[Nosing]) -> Vec<Nosing> {
    let mut pts = nosings.to_vec();
    pts.sort_by(|p, q| p.s.partial_cmp(&q.s).unwrap_or(std::cmp::Ordering::Equal));
    let mut hull: Vec<Nosing> = Vec::new();
    for p in pts {
        while hull.len() >= 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            if (b.s - a.s) * (p.y - a.y) - (b.y - a.y) * (p.s - a.s) >= 0.0 {
                hull.pop();
            } else {
                break;
            }
        }
        hull.push(p);
    }
    hull
}

/// arenaStairRamps: the ramps' triangles (positions as f32, indices) and the runs.
pub fn arena_stair_ramps(model: &ModelMesh) -> (Vec<f32>, Vec<u32>, Vec<StairRun>) {
    let runs = arena_stair_runs(model);
    let (mut pos, mut idx) = (Vec::new(), Vec::new());
    for r in &runs {
        let hull = nosing_hull(&r.nosings);
        let (h0, h1) = (hull[0], hull[1]);
        let k = (h1.y - h0.y) / (h1.s - h0.s);
        let drop = h0.y - r.foot + RAMP_BELOW;
        let line: Vec<Nosing> = std::iter::once(Nosing { s: h0.s - drop / k, y: h0.y - drop })
            .chain(hull.iter().copied())
            .map(|p| Nosing { s: p.s, y: p.y + RAMP_LIFT })
            .collect();
        let at = |s: f64, t: f64| [r.up[0] * s + r.side[0] * t, r.up[1] * s + r.side[1] * t];
        let base = (pos.len() / 3) as u32;
        for p in &line {
            let (a, b) = (at(p.s, r.t0), at(p.s, r.t1));
            pos.extend([a[0], p.y, a[1], b[0], p.y, b[1]].map(|x| x as f32));
        }
        for i in 0..line.len().saturating_sub(1) as u32 {
            let v = base + i * 2;
            idx.extend([v, v + 1, v + 3, v, v + 3, v + 2]);
        }
    }
    (pos, idx, runs)
}

/// withStairRamps: the model with its ramps' vertices (normal up, no uv) and triangles after every sub-mesh's, in no
/// sub-mesh: the collider stands on them, no host draws them. Also answers `colliderOnlyFrom` and the run count.
pub fn with_stair_ramps(model: &ModelMesh) -> (ModelMesh, usize, usize) {
    let (rp, ri, runs) = arena_stair_ramps(model);
    let (nv, nr) = (model.positions.len() / 3, rp.len() / 3);
    let mut m = model.clone();
    m.positions.extend_from_slice(&rp);
    m.normals.extend((0..nr).flat_map(|_| [0.0, 1.0, 0.0]));
    m.uvs.extend(std::iter::repeat_n(0.0, nr * 2));
    let from = model.indices.len();
    m.indices.extend(ri.iter().map(|i| i + nv as u32));
    (m, from, runs.len())
}

// The seal: T-junctions cut and coplanar overlaps settled.
pub const T_EPS: f64 = 0.004;
pub const SINK_M: f64 = 0.006;
pub const SEAL_UNIT: usize = 32;

/// sealArenaSeams' tallies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SealStats {
    pub tjunctions: usize,
    pub cut: usize,
    pub sunk: usize,
    pub dropped: usize,
    pub welded: usize,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm3(v: V3) -> V3 {
    let l = js_hypot(&v);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}
fn bbox(p: &[V3]) -> (V3, V3) {
    let mn = std::array::from_fn(|k| p.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min));
    let mx = std::array::from_fn(|k| p.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max));
    (mn, mx)
}
fn boxes_near(a: &[V3], b: &[V3], e: f64) -> bool {
    let ((an, ax), (bn, bx)) = (bbox(a), bbox(b));
    (0..3).all(|k| an[k] <= bx[k] + e && bn[k] <= ax[k] + e)
}

/// A seal triangle: its corners as ids into the point table (the JS's shared arrays: a welded corner is its
/// representative itself), their normals and uvs, its picture, plane and area, and how far it is set back.
struct Tri {
    p: [usize; 3],
    n: [V3; 3],
    uv: [[f64; 2]; 3],
    pic: usize,
    fn_: V3,
    d: f64,
    area: f64,
    sink: f64,
}

#[derive(Clone, Copy)]
struct Corner {
    p: usize,
    n: V3,
    uv: [f64; 2],
}

/// An insertion-ordered map of lists (the JS's Map of arrays).
struct Buckets<K> {
    keys: Vec<K>,
    at: HashMap<K, usize>,
    lists: Vec<Vec<usize>>,
}

impl<K: std::hash::Hash + Eq + Clone> Buckets<K> {
    fn new() -> Self {
        Self { keys: Vec::new(), at: HashMap::new(), lists: Vec::new() }
    }
    fn get(&self, k: &K) -> &[usize] {
        self.at.get(k).map_or(&[], |&i| &self.lists[i])
    }
    fn push(&mut self, k: K, v: usize) {
        let i = *self.at.entry(k.clone()).or_insert_with(|| {
            self.keys.push(k);
            self.lists.push(Vec::new());
            self.lists.len() - 1
        });
        self.lists[i].push(v);
    }
}

/// sealArenaSeams: the model with its T-junctions cut and coplanar overlaps settled (un-indexed, one sub-mesh a
/// picture kept), and its tallies.
pub fn seal_arena_seams(model: &ModelMesh) -> (ModelMesh, SealStats) {
    let rd3 = |a: &[f32], i: usize| [a[i * 3] as f64, a[i * 3 + 1] as f64, a[i * 3 + 2] as f64];
    let mut pts: Vec<V3> = Vec::new();
    let mut tris: Vec<Tri> = Vec::new();
    for (pic, sm) in model.draws.iter().enumerate() {
        let mut t = sm.start_index as usize;
        while t < (sm.start_index + sm.index_count) as usize {
            let v = [model.indices[t] as usize, model.indices[t + 1] as usize, model.indices[t + 2] as usize];
            t += 3;
            let p = v.map(|i| rd3(&model.positions, i));
            let c = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            let l = js_hypot(&c);
            if l.is_nan() || l <= 1e-9 {
                continue;
            }
            let fn_ = [c[0] / l, c[1] / l, c[2] / l];
            let ids = std::array::from_fn(|k| {
                pts.push(p[k]);
                pts.len() - 1
            });
            tris.push(Tri {
                p: ids,
                n: v.map(|i| rd3(&model.normals, i)),
                uv: v.map(|i| [model.uvs[i * 2] as f64, model.uvs[i * 2 + 1] as f64]),
                pic,
                fn_,
                d: dot(fn_, p[0]),
                area: l / 2.0,
                sink: 0.0,
            });
        }
    }
    // weld: each corner to the first representative within T_EPS
    let mut reps: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    let mut welded = 0;
    for t in &mut tris {
        for k in 0..3 {
            let q = pts[t.p[k]];
            let key = |x: f64| round(x / T_EPS) as i64;
            let (kx, ky, kz) = (key(q[0]), key(q[1]), key(q[2]));
            let mut hit = None;
            'find: for x in kx - 1..=kx + 1 {
                for y in ky - 1..=ky + 1 {
                    for z in kz - 1..=kz + 1 {
                        for &r in reps.get(&(x, y, z)).map_or(&[][..], |l| l) {
                            let rp = pts[r];
                            if js_hypot(&sub(rp, q)) <= T_EPS {
                                if rp != q {
                                    welded += 1;
                                }
                                hit = Some(r);
                                break 'find;
                            }
                        }
                    }
                }
            }
            t.p[k] = hit.unwrap_or_else(|| {
                reps.entry((kx, ky, kz)).or_default().push(t.p[k]);
                t.p[k]
            });
        }
    }
    let n_before = model.indices.len() / 3;
    tris.retain(|t| {
        let p = t.p.map(|i| pts[i]);
        js_hypot(&cross(sub(p[1], p[0]), sub(p[2], p[0]))) > 1e-9
    });
    let dropped = n_before - tris.len();
    let corners_of = |t: &Tri, pts: &[V3]| t.p.map(|i| pts[i]);
    let plane_area = |a: usize, tris: &[Tri], pts: &[V3]| -> HashMap<usize, f64> {
        let mut by = HashMap::new();
        let ap = corners_of(&tris[a], pts);
        for x in tris {
            if dot(tris[a].fn_, x.fn_) < 0.999 || (tris[a].d - x.d).abs() > 0.01 {
                continue;
            }
            if !boxes_near(&ap, &corners_of(x, pts), 6.0) {
                continue;
            }
            *by.entry(x.pic).or_insert(0.0) += x.area;
        }
        by
    };
    let g = 4.0;
    let mut grid: Buckets<(i64, i64)> = Buckets::new();
    for (i, t) in tris.iter().enumerate() {
        let (mn, mx) = bbox(&corners_of(t, &pts));
        for gx in (mn[0] / g).floor() as i64..=(mx[0] / g).floor() as i64 {
            for gz in (mn[2] / g).floor() as i64..=(mx[2] / g).floor() as i64 {
                grid.push((gx, gz), i);
            }
        }
    }
    let strictly_inside = |q: V3, t: &Tri, pts: &[V3]| {
        let p = corners_of(t, pts);
        let s = [0, 1, 2].map(|e| dot(cross(sub(p[(e + 1) % 3], p[e]), sub(q, p[e])), t.fn_));
        s.iter().all(|&v| v > 1e-6) || s.iter().all(|&v| v < -1e-6)
    };
    let centroid = |p: [V3; 3]| -> V3 { std::array::from_fn(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0) };
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut sunk = 0;
    for list in &grid.lists {
        for a in 0..list.len() {
            for b in a + 1..list.len() {
                let (i, j) = (list[a].min(list[b]), list[a].max(list[b]));
                if !seen.insert((i, j)) {
                    continue;
                }
                let (pa, pb) = (corners_of(&tris[i], &pts), corners_of(&tris[j], &pts));
                if dot(tris[i].fn_, tris[j].fn_) < 0.999
                    || (tris[i].d - tris[j].d).abs() > 0.01
                    || !boxes_near(&pa, &pb, 1e-3)
                {
                    continue;
                }
                if !(strictly_inside(centroid(pb), &tris[i], &pts) || strictly_inside(centroid(pa), &tris[j], &pts)) {
                    continue;
                }
                let mut loser = j;
                if tris[i].pic != tris[j].pic {
                    let by = plane_area(i, &tris, &pts);
                    let area = |p: usize| by.get(&p).copied().unwrap_or(0.0);
                    loser = if area(tris[i].pic) < area(tris[j].pic) { i } else { j };
                }
                if tris[loser].sink == 0.0 {
                    tris[loser].sink = SINK_M;
                    sunk += 1;
                }
            }
        }
    }
    for t in &mut tris {
        if t.sink != 0.0 {
            t.p = t.p.map(|i| {
                let q = pts[i];
                pts.push([q[0] - t.fn_[0] * t.sink, q[1] - t.fn_[1] * t.sink, q[2] - t.fn_[2] * t.sink]);
                pts.len() - 1
            });
        }
    }
    let cell = |x: f64| x.floor() as i64;
    let mut corners: Buckets<(i64, i64, i64)> = Buckets::new();
    for t in &tris {
        if t.sink != 0.0 {
            continue;
        }
        for &id in &t.p {
            let q = pts[id];
            let k = (cell(q[0]), cell(q[1]), cell(q[2]));
            let close = |o: usize| (0..3).all(|c| (pts[o][c] - q[c]).abs() < 1e-5);
            if !corners.get(&k).iter().any(|&o| close(o)) {
                corners.push(k, id);
            }
        }
    }
    let on_edge = |a: V3, b: V3, pts: &[V3]| -> Vec<(f64, usize)> {
        let d = sub(b, a);
        let l2 = dot(d, d);
        let mut out = Vec::new();
        if l2.is_nan() || l2 <= 1e-8 {
            return out;
        }
        let (mn, mx) = bbox(&[a, b]);
        for x in cell(mn[0] - T_EPS)..=cell(mx[0] + T_EPS) {
            for y in cell(mn[1] - T_EPS)..=cell(mx[1] + T_EPS) {
                for z in cell(mn[2] - T_EPS)..=cell(mx[2] + T_EPS) {
                    for &id in corners.get(&(x, y, z)) {
                        let q = pts[id];
                        let t = dot(sub(q, a), d) / l2;
                        if t * l2.sqrt() <= T_EPS || (1.0 - t) * l2.sqrt() <= T_EPS {
                            continue;
                        }
                        let f = [a[0] + d[0] * t - q[0], a[1] + d[1] * t - q[1], a[2] + d[2] * t - q[2]];
                        if js_hypot(&f) <= T_EPS {
                            out.push((t, id));
                        }
                    }
                }
            }
        }
        out.sort_by(|u, v| u.0.partial_cmp(&v.0).unwrap_or(std::cmp::Ordering::Equal));
        out
    };
    let (mut tjunctions, mut cut) = (0, 0);
    let mut out_by_pic: Vec<Vec<[Corner; 3]>> = model.draws.iter().map(|_| Vec::new()).collect();
    for t in &tris {
        let p = corners_of(t, &pts);
        let edges: [Vec<(f64, usize)>; 3] = std::array::from_fn(|e| on_edge(p[e], p[(e + 1) % 3], &pts));
        let n = edges.iter().map(Vec::len).sum::<usize>();
        let corner = |k: usize| Corner { p: t.p[k], n: t.n[k], uv: t.uv[k] };
        if n == 0 {
            out_by_pic[t.pic].push([corner(0), corner(1), corner(2)]);
            continue;
        }
        tjunctions += n;
        cut += 1;
        let mut ring: Vec<Corner> = Vec::new();
        for (e, list) in edges.iter().enumerate() {
            ring.push(corner(e));
            let (ca, cb) = (corner(e), corner((e + 1) % 3));
            for &(tt, q) in list {
                ring.push(Corner {
                    p: q,
                    n: norm3(std::array::from_fn(|k| ca.n[k] + (cb.n[k] - ca.n[k]) * tt)),
                    uv: [ca.uv[0] + (cb.uv[0] - ca.uv[0]) * tt, ca.uv[1] + (cb.uv[1] - ca.uv[1]) * tt],
                });
            }
        }
        let busy: Vec<bool> = edges.iter().map(|l| !l.is_empty()).collect();
        if busy.iter().filter(|&&b| b).count() == 1 {
            let e = busy.iter().position(|&b| b).unwrap();
            let apex = (e + 2) % 3;
            let start = ring.iter().position(|c| c.p == t.p[apex]).unwrap();
            let seq: Vec<Corner> = ring[start..].iter().chain(&ring[..start]).copied().collect();
            for k in 1..seq.len() - 1 {
                out_by_pic[t.pic].push([seq[0], seq[k], seq[k + 1]]);
            }
        } else {
            let w = [0, 1, 2].map(|k| js_hypot(&sub(p[(k + 1) % 3], p[(k + 2) % 3])));
            let ws = w[0] + w[1] + w[2];
            let mix3 =
                |f: [V3; 3]| -> V3 { std::array::from_fn(|i| (w[0] * f[0][i] + w[1] * f[1][i] + w[2] * f[2][i]) / ws) };
            let cp = mix3(p);
            let cn = norm3(mix3(t.n));
            let cuv = std::array::from_fn(|i| (w[0] * t.uv[0][i] + w[1] * t.uv[1][i] + w[2] * t.uv[2][i]) / ws);
            pts.push(cp);
            let c = Corner { p: pts.len() - 1, n: cn, uv: cuv };
            for k in 0..ring.len() {
                out_by_pic[t.pic].push([c, ring[k], ring[(k + 1) % ring.len()]]);
            }
        }
    }
    let mut m = ModelMesh::default();
    for (pic, list) in out_by_pic.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        let start_index = m.indices.len() as u32;
        for tri in list {
            for c in tri {
                m.indices.push((m.positions.len() / 3) as u32);
                m.positions.extend(pts[c.p].map(|x| x as f32));
                m.normals.extend(c.n.map(|x| x as f32));
                m.uvs.extend(c.uv.map(|x| x as f32));
            }
        }
        let sm = &model.draws[pic];
        m.draws.push(SubMeshDraw {
            archive: sm.archive,
            record: sm.record,
            start_index,
            index_count: list.len() as u32 * 3,
        });
    }
    (m, SealStats { tjunctions, cut, sunk, dropped, welded })
}
