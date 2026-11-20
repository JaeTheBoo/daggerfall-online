//! `src/world/gate/gateModel.js`: the Oblivion gate's stone, laid off Mac's bake (`src/assets/gate/oblivionGate.json`,
//! the game's own data, read from the repo). Every face is flat-shaded and wears the gate's own pictures: the basalt
//! projected along the axis its face looks down most, seared round the opening, the spines' horn root to point. Also the
//! opening's profile the portal's fire is fitted to, the stone's closed pieces, and the flat-shaded face builder
//! (`faces`) and `spike` the Burning Court and the ketch are built with.
//!
//! The arithmetic runs in f64 in the JS's order and is kept f32 when packed, as the JS's Float32Arrays keep it.

use crate::makers::js::PI;
use crate::makers::js::{cos, sin};
use crate::makers::meshkit::{Model, Sub};
use crate::ships::bench::{cross, norm, sub, Uv, V3};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The gate's pseudo-archive and its records (src/world/gate/gateArt.js paints them).
pub const GATE_ARCHIVE: u32 = 38101;
pub const GATE_STONE_RECORD: u32 = 0;
pub const GATE_PLINTH_RECORD: u32 = 1;
pub const RITE_SIGIL_RECORD: u32 = 2;
pub const GATE_SPINE_RECORD: u32 = 3;
pub const GATE_RIM_RECORD: u32 = 4;
/// An Elite Breach's arch: the gate at 0.62 in marble, each record the gate's own record's twin.
pub const EG_ARCH_STONE_RECORD: u32 = 5;
pub const EG_ARCH_SPINE_RECORD: u32 = 6;
pub const EG_ARCH_RIM_RECORD: u32 = 7;

/// EG_ARCH_RECORD_OF: the arch's twin of a gate record, if it has one.
pub fn eg_arch_record_of(rec: u32) -> Option<u32> {
    match rec {
        GATE_STONE_RECORD => Some(EG_ARCH_STONE_RECORD),
        GATE_SPINE_RECORD => Some(EG_ARCH_SPINE_RECORD),
        GATE_RIM_RECORD => Some(EG_ARCH_RIM_RECORD),
        _ => None,
    }
}

/// The basalt's tile on the stone, metres.
pub const GATE_TILE_M: f64 = 5.0;
/// How far the feet run on under the ground, metres.
pub const GATE_FOOT_SINK: f64 = 1.2;
/// How many heights the opening is measured at (the membrane's mask).
pub const ARCH_PROFILE_N: usize = 24;
/// The opening's bottom: the ground.
pub const ARCH_Y0: f64 = 0.0;
/// How far past the opening's widest a rim face's middle may stand, metres.
pub const RIM_REACH_M: f64 = 0.5;

/// What a face belongs to (GATE_PART): the stone, or a spike.
pub const PART_STONE: u8 = 0;
pub const PART_SPIKE: u8 = 1;

/// The bake's one part, in the gate's own frame (metres, origin at the threshold's centre on the ground, +y up).
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub positions: Vec<f64>,
    pub polygons: Vec<Vec<usize>>,
    pub triangles: Vec<usize>,
    pub triangle_of: Vec<usize>,
}

#[derive(Deserialize)]
struct Bake {
    parts: Vec<Part>,
}

/// The bake's part, parsed once.
pub fn part() -> &'static Part {
    static P: OnceLock<Part> = OnceLock::new();
    P.get_or_init(|| {
        let b: Bake = serde_json::from_str(include_str!("../../../../../src/assets/gate/oblivionGate.json"))
            .expect("the gate's bake is JSON");
        b.parts.into_iter().next().expect("the bake has a part")
    })
}

fn corner_of(p: &Part, i: usize) -> V3 {
    [p.positions[i * 3], p.positions[i * 3 + 1], p.positions[i * 3 + 2]]
}
fn corner(i: usize) -> V3 {
    corner_of(part(), i)
}

/// GATE_HEIGHT: the lintel's crown over the ground.
pub fn gate_height() -> f64 {
    part().positions.iter().skip(1).step_by(3).fold(0.0, |m, &v| f64::max(m, v))
}
/// GATE_HALF_W: how far the stone reaches across x either side, its spines' points included.
pub fn gate_half_w() -> f64 {
    part().positions.iter().step_by(3).fold(0.0, |m, &v| f64::max(m, v.abs()))
}

/// gatePieces: the bake's polygons gathered by the corners they share, each piece's polygon indices.
pub fn gate_pieces(p: &Part) -> Vec<Vec<usize>> {
    let mut up: Vec<usize> = (0..p.polygons.len()).collect();
    fn find(up: &mut [usize], mut k: usize) -> usize {
        while up[k] != k {
            up[k] = up[up[k]];
            k = up[k];
        }
        k
    }
    let mut owner: BTreeMap<usize, usize> = BTreeMap::new();
    for (k, poly) in p.polygons.iter().enumerate() {
        for &v in poly {
            if let Some(&o) = owner.get(&v) {
                let a = find(&mut up, k);
                let b = find(&mut up, o);
                up[a] = b;
            } else {
                owner.insert(v, k);
            }
        }
    }
    let mut pieces: Vec<(usize, Vec<usize>)> = Vec::new();
    for k in 0..p.polygons.len() {
        let r = find(&mut up, k);
        match pieces.iter_mut().find(|(root, _)| *root == r) {
            Some((_, ks)) => ks.push(k),
            None => pieces.push((r, vec![k])),
        }
    }
    pieces.into_iter().map(|(_, ks)| ks).collect()
}

/// A spine: its polygons and the corner they all share.
#[derive(Clone, Debug, PartialEq)]
pub struct Spine {
    pub polygons: Vec<usize>,
    pub tip: usize,
}

/// gateSpines: the pieces that are cones, three faces or more meeting at one point.
pub fn gate_spines(p: &Part) -> Vec<Spine> {
    let mut out = Vec::new();
    for ks in gate_pieces(p) {
        let tip = p.polygons[ks[0]].iter().copied().find(|v| ks.iter().all(|&k| p.polygons[k].contains(v)));
        if let (true, Some(tip)) = (ks.len() >= 3, tip) {
            out.push(Spine { polygons: ks, tip });
        }
    }
    out
}

/// One record's flat-shaded faces, each triangle tagged with its part.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub p: Vec<f64>,
    pub n: Vec<f64>,
    pub uv: Vec<f64>,
    pub parts: Vec<u8>,
}

/// `faces()`: a builder of flat-shaded triangles, gathered by texture record (packed in record order).
#[derive(Clone, Debug, Default)]
pub struct Faces {
    pub by_rec: BTreeMap<u32, Group>,
    part: u8,
}

impl Faces {
    pub fn new() -> Self {
        Self::default()
    }
    /// `as`: the part every following face belongs to.
    pub fn set_part(&mut self, part: u8) {
        self.part = part;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let part = self.part;
        let g = self.by_rec.entry(rec).or_default();
        g.parts.push(part);
        let n = norm(cross(sub(b, a), sub(c, a)));
        for (v, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend_from_slice(&v);
            g.n.extend_from_slice(&n);
            g.uv.extend_from_slice(&u);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv) {
        self.tri(rec, a, b, c, ua, ub, uc);
        self.tri(rec, a, c, d, ua, uc, ud);
    }

    /// The packed model (unindexed, an index a corner) and each triangle's part. `tex` answers a record's picture.
    pub fn pack(&self, mut tex: impl FnMut(u32) -> [u32; 2]) -> (Model, Vec<u8>) {
        let mut m = Model::default();
        let mut parts = Vec::new();
        for (&rec, g) in &self.by_rec {
            let v = (m.positions.len() / 3) as u32;
            let n = (g.p.len() / 3) as u32;
            m.positions.extend(g.p.iter().map(|&x| x as f32));
            m.normals.extend(g.n.iter().map(|&x| x as f32));
            m.uvs.extend(g.uv.iter().map(|&x| x as f32));
            parts.extend_from_slice(&g.parts);
            m.indices.extend(v..v + n);
            m.sub_meshes.push(Sub { tex: tex(rec), start_index: v, primitive_count: n / 3 });
        }
        (m, parts)
    }

    /// The packed model alone, each record's picture from `tex_of`.
    pub fn to_model(&self, tex_of: impl FnMut(u32) -> [u32; 2]) -> Model {
        self.pack(tex_of).0
    }

    /// assemble: every record a picture of the gate's archive.
    pub fn assemble(&self) -> Model {
        self.to_model(|rec| [GATE_ARCHIVE, rec])
    }
}

/// `spike`: a four-sided spike from a base square (centre `b`, half-size `w`) to `tip`, wound outward.
pub fn spike(f: &mut Faces, b: V3, w: f64, tip: V3) {
    f.set_part(PART_SPIKE);
    let ax = norm(sub(tip, b));
    let up = if ax[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let s1 = norm(cross(ax, up));
    let s2 = norm(cross(ax, s1));
    let q: Vec<V3> = (0..4)
        .map(|k| {
            let a = (k as f64 / 4.0) * PI * 2.0 + PI / 4.0;
            let (ca, sa) = (cos(a), sin(a));
            [
                b[0] + (s1[0] * ca + s2[0] * sa) * w,
                b[1] + (s1[1] * ca + s2[1] * sa) * w,
                b[2] + (s1[2] * ca + s2[2] * sa) * w,
            ]
        })
        .collect();
    for k in 0..4 {
        let (a, c) = (q[k], q[(k + 1) % 4]);
        let n = cross(sub(c, a), sub(tip, a));
        let mid = [
            (a[0] + c[0] + tip[0]) / 3.0 - b[0],
            (a[1] + c[1] + tip[1]) / 3.0 - b[1],
            (a[2] + c[2] + tip[2]) / 3.0 - b[2],
        ];
        if n[0] * mid[0] + n[1] * mid[1] + n[2] * mid[2] >= 0.0 {
            f.tri(GATE_STONE_RECORD, a, c, tip, [0.0, 0.0], [0.25, 0.0], [0.12, 0.8]);
        } else {
            f.tri(GATE_STONE_RECORD, a, tip, c, [0.0, 0.0], [0.12, 0.8], [0.25, 0.0]);
        }
    }
}

/// gateArchTop: the least height over 0.5 m at which a part's stone stands over the threshold's middle, or None (the
/// JS throws: no opening to hang the fire in).
pub fn gate_arch_top(p: &Part) -> Option<f64> {
    let mut top = f64::INFINITY;
    for t in p.triangles.chunks_exact(3) {
        let (a, b, c) = (corner_of(p, t[0]), corner_of(p, t[1]), corner_of(p, t[2]));
        let side = |p: V3, q: V3| (q[0] - p[0]) * (0.0 - p[2]) - (q[2] - p[2]) * (0.0 - p[0]);
        let (s1, s2, s3) = (side(a, b), side(b, c), side(c, a));
        if !((s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)) {
            continue;
        }
        let y = (s2 * a[1] + s3 * b[1] + s1 * c[1]) / (s1 + s2 + s3);
        if y > 0.5 && y < top {
            top = y;
        }
    }
    top.is_finite().then_some(top)
}
/// ARCH_Y1: the opening's top, the lintel's underside.
pub fn arch_y1() -> f64 {
    static Y: OnceLock<f64> = OnceLock::new();
    *Y.get_or_init(|| gate_arch_top(part()).expect("the gate has stone over its threshold"))
}
/// PORTAL_CENTRE_Y: half-way up the opening.
pub fn portal_centre_y() -> f64 {
    (ARCH_Y0 + arch_y1()) / 2.0
}

/// gateClearAt: the least |x| of the soup's section at height `y` (0 where stone spans the middle, infinity where
/// nothing is cut). `soup` is triangles, nine numbers each.
pub fn gate_clear_at(soup: &[f64], y: f64) -> f64 {
    let mut clear = f64::INFINITY;
    for t in soup.chunks_exact(9) {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for e in 0..3 {
            let (a, b) = (e * 3, ((e + 1) % 3) * 3);
            let (ya, yb) = (t[a + 1] - y, t[b + 1] - y);
            if (ya < 0.0 && yb < 0.0) || (ya > 0.0 && yb > 0.0) || ya == yb {
                continue;
            }
            let x = t[a] + (t[b] - t[a]) * (ya / (ya - yb));
            lo = lo.min(x);
            hi = hi.max(x);
        }
        if lo <= hi {
            clear = clear.min(if lo <= 0.0 && hi >= 0.0 { 0.0 } else { lo.abs().min(hi.abs()) });
        }
    }
    clear
}

fn bake_soup() -> Vec<f64> {
    part().triangles.iter().flat_map(|&v| corner(v)).collect()
}
/// The soup's corner heights inside the opening, a millimetre clear of its ends.
fn corner_heights(soup: &[f64]) -> Vec<f64> {
    let y1 = arch_y1();
    soup.iter().skip(1).step_by(3).copied().filter(|&y| y > ARCH_Y0 + 1e-3 && y < y1 - 1e-3).collect()
}
/// GATE_OPEN_HALF_W: the opening at its widest.
pub fn gate_open_half_w() -> f64 {
    static W: OnceLock<f64> = OnceLock::new();
    *W.get_or_init(|| {
        let soup = bake_soup();
        corner_heights(&soup)
            .into_iter()
            .map(|y| gate_clear_at(&soup, y))
            .filter(|c| c.is_finite())
            .fold(f64::NEG_INFINITY, f64::max)
    })
}

/// gateFaceUv: a point of a face of normal `n` on the basalt, projected along the axis the face looks down most.
pub fn gate_face_uv(p: V3, n: V3) -> Uv {
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    if ay >= ax && ay >= az {
        [p[0] / GATE_TILE_M, p[2] / GATE_TILE_M]
    } else if ax >= az {
        [p[2] / GATE_TILE_M, p[1] / GATE_TILE_M]
    } else {
        [p[0] / GATE_TILE_M, p[1] / GATE_TILE_M]
    }
}

/// `Math.sign`.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// gateRimFace: whether a face (middle `c`, normal `n`) looks into the opening, the frame the fire burns in.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // as the JS's: a NaN middle is no rim face
pub fn gate_rim_face(c: V3, n: V3) -> bool {
    if !(c[0].abs() < gate_open_half_w() + RIM_REACH_M) {
        return false;
    }
    if n[0] * sign(c[0]) < -0.5 && n[2].abs() < 0.5 {
        return true;
    }
    n[1] < -0.3 && c[1] > ARCH_Y0 + 1.0
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Spine,
    Stone,
    Sole,
    Wall,
}

struct Laid {
    k: usize,
    piece: usize,
    kind: Kind,
    tri: [V3; 3],
    ids: [usize; 3],
}

fn piece_of(p: &Part) -> Vec<usize> {
    let mut out = vec![0; p.polygons.len()];
    for (i, ks) in gate_pieces(p).iter().enumerate() {
        for &k in ks {
            out[k] = i;
        }
    }
    out
}

/// laidFaces: every face of the bake as the model lays it (a foot's sole sunk GATE_FOOT_SINK on walls).
fn laid_faces() -> Vec<Laid> {
    let p = part();
    let mut tris_of: Vec<Vec<[usize; 3]>> = vec![Vec::new(); p.polygons.len()];
    for (t, &k) in p.triangle_of.iter().enumerate() {
        tris_of[k].push([p.triangles[t * 3], p.triangles[t * 3 + 1], p.triangles[t * 3 + 2]]);
    }
    let spines = gate_spines(p);
    let is_spine = |k: usize| spines.iter().any(|s| s.polygons.contains(&k));
    let piece_of = piece_of(p);
    let mut out = Vec::new();
    let down = |q: V3| [q[0], q[1] - GATE_FOOT_SINK, q[2]];
    for (k, poly) in p.polygons.iter().enumerate() {
        let piece = piece_of[k];
        if is_spine(k) {
            for &ids in &tris_of[k] {
                out.push(Laid { k, piece, kind: Kind::Spine, tri: ids.map(corner), ids });
            }
            continue;
        }
        if poly.iter().all(|&v| corner(v)[1].abs() < 1e-3) {
            for i in 0..poly.len() {
                let (a, b) = (corner(poly[i]), corner(poly[(i + 1) % poly.len()]));
                out.push(Laid { k, piece, kind: Kind::Wall, tri: [a, b, down(b)], ids: [0; 3] });
                out.push(Laid { k, piece, kind: Kind::Wall, tri: [a, down(b), down(a)], ids: [0; 3] });
            }
            for &ids in &tris_of[k] {
                out.push(Laid { k, piece, kind: Kind::Sole, tri: ids.map(|v| down(corner(v))), ids });
            }
            continue;
        }
        for &ids in &tris_of[k] {
            out.push(Laid { k, piece, kind: Kind::Stone, tri: ids.map(corner), ids });
        }
    }
    out
}

/// The gate whole (buildGateModel): the model by record under GATE_ARCHIVE, and each triangle's part (the collider
/// takes the positions themselves, unindexed).
pub struct GateModel {
    pub model: Model,
    pub parts: Vec<u8>,
}

/// buildGateModel.
pub fn build_gate_model() -> GateModel {
    let p = part();
    let spines = gate_spines(p);
    let mut f = Faces::new();
    for l in laid_faces() {
        let [a, b, c] = l.tri;
        if l.kind == Kind::Spine {
            f.set_part(PART_SPIKE);
            let tip = spines.iter().find(|s| s.polygons.contains(&l.k)).expect("a spine's polygon").tip;
            let roots: Vec<usize> = p.polygons[l.k].iter().copied().filter(|&v| v != tip).collect();
            let uv_of = |v: usize| -> Uv {
                if v == tip {
                    [0.5, 1.0]
                } else if v == roots[0] {
                    [0.0, 0.0]
                } else {
                    [1.0, 0.0]
                }
            };
            f.tri(GATE_SPINE_RECORD, a, b, c, uv_of(l.ids[0]), uv_of(l.ids[1]), uv_of(l.ids[2]));
            continue;
        }
        f.set_part(PART_STONE);
        let n = norm(cross(sub(b, a), sub(c, a)));
        let mid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
        let rec = if gate_rim_face(mid, n) { GATE_RIM_RECORD } else { GATE_STONE_RECORD };
        f.tri(rec, a, b, c, gate_face_uv(a, n), gate_face_uv(b, n), gate_face_uv(c, n));
    }
    let (model, parts) = f.pack(|rec| [GATE_ARCHIVE, rec]);
    GateModel { model, parts }
}

/// gateArchProfile: the opening's half-width at ARCH_PROFILE_N heights, less `margin`, never below zero, lowered
/// where the line between two heights would run into the stone at a corner's height. Kept 32-bit, as the JS's.
pub fn gate_arch_profile(positions: &[f32], margin: f64) -> [f32; ARCH_PROFILE_N] {
    let soup: Vec<f64> = positions.iter().map(|&x| x as f64).collect();
    let y1 = arch_y1();
    let band = (y1 - ARCH_Y0) / (ARCH_PROFILE_N as f64 - 1.0);
    let at = |k: usize| (y1 - 1e-3).min((ARCH_Y0 + 1e-3).max(ARCH_Y0 + k as f64 * band));
    let mut out = [0f32; ARCH_PROFILE_N];
    for (k, o) in out.iter_mut().enumerate() {
        *o = gate_clear_at(&soup, at(k)) as f32;
    }
    for o in out.iter_mut() {
        *o = if o.is_finite() { 0f64.max(*o as f64 - margin) as f32 } else { 0.0 };
    }
    let bends = corner_heights(&soup);
    for k in 0..ARCH_PROFILE_N - 1 {
        let (y0, y1) = (ARCH_Y0 + k as f64 * band, ARCH_Y0 + (k + 1) as f64 * band);
        let mut over = 0f64;
        for &y in &bends {
            if !(y > y0 && y < y1) {
                continue;
            }
            let (ok, ok1) = (out[k] as f64, out[k + 1] as f64);
            let line = ok + (ok1 - ok) * ((y - y0) / band);
            over = over.max(line - (gate_clear_at(&soup, y) - margin));
        }
        if over > 0.0 {
            out[k] = 0f64.max(out[k] as f64 - over) as f32;
            out[k + 1] = 0f64.max(out[k + 1] as f64 - over) as f32;
        }
    }
    out
}

/// gateSolids: each piece of the stone as laid, closed (a spine's open root capped by its root corners), a soup each.
pub fn gate_solids() -> Vec<Vec<f64>> {
    let p = part();
    let mut by_piece: Vec<(usize, Vec<f64>)> = Vec::new();
    for l in laid_faces() {
        let i = match by_piece.iter().position(|(q, _)| *q == l.piece) {
            Some(i) => i,
            None => {
                by_piece.push((l.piece, Vec::new()));
                by_piece.len() - 1
            }
        };
        by_piece[i].1.extend(l.tri.iter().flatten());
    }
    let piece_of = piece_of(p);
    for s in gate_spines(p) {
        let mut roots: Vec<usize> = Vec::new();
        for &k in &s.polygons {
            for &v in &p.polygons[k] {
                if v != s.tip && !roots.contains(&v) {
                    roots.push(v);
                }
            }
        }
        let piece = piece_of[s.polygons[0]];
        let soup = &mut by_piece.iter_mut().find(|(q, _)| *q == piece).expect("the spine's piece").1;
        soup.extend(roots.iter().flat_map(|&v| corner(v)));
    }
    by_piece.into_iter().map(|(_, s)| s).collect()
}

/// insideGateStone: whether a point (the gate's frame) stands inside one of its closed pieces, by the parity of a
/// skew ray's crossings.
pub fn inside_gate_stone(p: V3) -> bool {
    static SOLIDS: OnceLock<Vec<Vec<f64>>> = OnceLock::new();
    let solids = SOLIDS.get_or_init(gate_solids);
    let d = norm([0.4813, 0.6127, 0.6271]);
    for t in solids {
        let mut hits = 0;
        for c in t.chunks_exact(9) {
            let e1 = [c[3] - c[0], c[4] - c[1], c[5] - c[2]];
            let e2 = [c[6] - c[0], c[7] - c[1], c[8] - c[2]];
            let h = cross(d, e2);
            let det = e1[0] * h[0] + e1[1] * h[1] + e1[2] * h[2];
            if det.abs() < 1e-12 {
                continue;
            }
            let s = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            let u = (s[0] * h[0] + s[1] * h[1] + s[2] * h[2]) / det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            if (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) / det > 0.0 {
                hits += 1;
            }
        }
        if hits % 2 == 1 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bake_has_an_opening_and_spines() {
        assert!(arch_y1() > 5.0 && arch_y1() < gate_height());
        assert!(!gate_spines(part()).is_empty());
        assert!(!inside_gate_stone([0.0, 2.0, 0.0]), "the threshold is open");
    }
}
