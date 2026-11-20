//! The cloak and what hangs round it, ported from src/formats/morrowind/mwCloakFit.js, over an assembled body:
//!
//! 1. fit_cloak_over: every point of the body behind the cloak's sheet eases the sheet back past it by
//!    CLOAK_CLEARANCE, held over CLOAK_FIT_POSES, each pose's push carried into the bind through the vertex's own
//!    blend. A point more than CLOAK_PUSH_LIMIT through is left through and counted.
//! 2. fit_stowed_gear: a holster bone's pieces as one, at rest. Slung gear (under the spine) is moved back over the
//!    cloak; hip gear is pitched forward under it by the least whole degree that clears.
//! 3. follow_cloak / apply_cloak_follow: each pose after, stowed gear turns about its bone (slung gear also slides)
//!    the least that keeps its rest gaps to the cloak, by cyclic projection over a linear law.
//!
//! The cloak's batch and the gear's sources are replaced, never written into.
use crate::affine::{Affine, Mat3};
use crate::gpuskin::{attach_of, Affine64, Assembly, Piece, PieceKind};
use crate::jsmath::hypot3;
use crate::jsmath::v8math;
use crate::nif::Ref;
use crate::place::{place_at_bone, place_normals_at_bone};
use crate::skin::{quat_to_mat33, skeleton_space_matrices, skin_batch, Local, Pose, Skeleton, GRAPH_ROOT};
use std::collections::{HashMap, HashSet};

pub const CLOAK_CLEARANCE: f64 = 1.0;
pub const CLOAK_PUSH_LIMIT: f64 = 10.0;
/// How far round a point through it the cloak eases back: (1 - (d / r)^2)^2 of the push.
pub const CLOAK_EASE_RADIUS: f64 = 8.0;
pub const HIP_PITCH_LIMIT: i32 = 60;
pub const SLUNG_PITCH_LIMIT: i32 = 15;
pub const SLUNG_MOVE_LIMIT: f64 = 15.0;
/// The spacing edges are sampled at: a long edge between two clear vertices can still cross a bowed sheet.
pub const SAMPLE_STEP: f64 = 1.0;
pub const SLUNG_UNDER: &str = "bip01 spine1";

/// A turn of a named bone (lower case) about one of its own axes ('x', 'y' or 'z'), degrees, over its rest.
pub type Turn = (&'static str, char, f64);

/// The poses fit 1 holds the cloak over: the rest, a stride each way with both arms back, the chest leant back.
pub const CLOAK_FIT_POSES: [&[Turn]; 4] = [
    &[],
    &[
        ("bip01 r thigh", 'z', 35.0),
        ("bip01 l thigh", 'z', -30.0),
        ("bip01 l calf", 'z', 45.0),
        ("bip01 l upperarm", 'z', 25.0),
        ("bip01 r upperarm", 'z', -25.0),
    ],
    &[
        ("bip01 l thigh", 'z', 35.0),
        ("bip01 r thigh", 'z', -30.0),
        ("bip01 r calf", 'z', 45.0),
        ("bip01 l upperarm", 'z', 25.0),
        ("bip01 r upperarm", 'z', -25.0),
    ],
    &[("bip01 spine2", 'z', -10.0)],
];

/// The follow's solve: rounds of the linear law, sweeps of each, a unit's slide priced as `slide_cost` radians,
/// the caps a pose, and the gear cell one contact stands for.
pub struct FollowParams {
    pub rounds: usize,
    pub sweeps: usize,
    pub slide_cost: f64,
    pub max_turn: f64,
    pub max_slide: f64,
    pub cell: f64,
}

pub const FOLLOW: FollowParams = FollowParams {
    rounds: 6,
    sweeps: 40,
    slide_cost: 0.1,
    max_turn: (25.0 * std::f64::consts::PI) / 180.0,
    max_slide: 8.0,
    cell: 2.0,
};

/// Math.round as JS rounds: half up.
fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

fn cell_key(i: f64, j: f64) -> i64 {
    ((i + 32768.0) * 65536.0 + (j + 32768.0)) as i64
}

/// A unit cell of the rig's (x, z) as one number.
pub fn sheet_cell_key(x: f64, z: f64) -> i64 {
    cell_key(js_round(x), js_round(z))
}

fn edge_key(a: u16, b: u16) -> i64 {
    let (a, b) = (a as i64, b as i64);
    if a < b {
        a * 1048576 + b
    } else {
        b * 1048576 + a
    }
}

/// A piece's surface as points: its vertices, then its edges' interiors every `step` units.
pub fn surface_samples(positions: &[f32], indices: &[u16], step: f64) -> Vec<f32> {
    let mut seen = HashSet::new();
    let mut edges = vec![];
    for t in (0..indices.len() / 3).map(|t| t * 3) {
        for e in 0..3 {
            let (a, b) = (indices[t + e], indices[t + (e + 1) % 3]);
            let k = edge_key(a, b);
            if !seen.insert(k) {
                continue;
            }
            let (a3, b3) = (a as usize * 3, b as usize * 3);
            let len = hypot3(
                positions[b3] as f64 - positions[a3] as f64,
                positions[b3 + 1] as f64 - positions[a3 + 1] as f64,
                positions[b3 + 2] as f64 - positions[a3 + 2] as f64,
            );
            edges.push((k, (len / step).floor() as usize));
        }
    }
    let mut out = positions.to_vec();
    for (k, n) in edges {
        if n == 0 {
            continue;
        }
        let (a, b) = ((k / 1048576) as usize * 3, (k % 1048576) as usize * 3);
        let (ax, ay, az) = (positions[a] as f64, positions[a + 1] as f64, positions[a + 2] as f64);
        let (dx, dy, dz) = (positions[b] as f64 - ax, positions[b + 1] as f64 - ay, positions[b + 2] as f64 - az);
        for i in 1..=n {
            let f = i as f64 / (n + 1) as f64;
            out.push((ax + dx * f) as f32);
            out.push((ay + dy * f) as f32);
            out.push((az + dz * f) as f32);
        }
    }
    out
}

/// surface_samples with a filter, in f64, the vertices first and then each edge's interior.
fn samples_where(positions: &[f32], edges: &[(u16, u16)], step: f64, keep: &dyn Fn(f64, f64, f64) -> bool) -> Vec<f64> {
    let p = |i: usize| positions[i] as f64;
    let mut out = vec![];
    for v in (0..positions.len() / 3).map(|v| v * 3) {
        if keep(p(v), p(v + 1), p(v + 2)) {
            out.extend([p(v), p(v + 1), p(v + 2)]);
        }
    }
    for &(a, b) in edges {
        let (a, b) = (a as usize * 3, b as usize * 3);
        let (ax, ay, az) = (p(a), p(a + 1), p(a + 2));
        let (dx, dy, dz) = (p(b) - ax, p(b + 1) - ay, p(b + 2) - az);
        let n = (hypot3(dx, dy, dz) / step).floor() as usize;
        for i in 1..=n {
            let f = i as f64 / (n + 1) as f64;
            let (x, y, z) = (ax + dx * f, ay + dy * f, az + dz * f);
            if keep(x, y, z) {
                out.extend([x, y, z]);
            }
        }
    }
    out
}

fn edges_of(indices: &[u16]) -> Vec<(u16, u16)> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for t in (0..indices.len() / 3).map(|t| t * 3) {
        for e in 0..3 {
            let (a, b) = (indices[t + e], indices[t + (e + 1) % 3]);
            if seen.insert(edge_key(a, b)) {
                out.push((a, b));
            }
        }
    }
    out
}

/// Shepperd's: a row-major rotation as [w, x, y, z].
fn quat_of(m: &[f64; 9]) -> [f64; 4] {
    let tr = m[0] + m[4] + m[8];
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        return [s / 4.0, (m[7] - m[5]) / s, (m[2] - m[6]) / s, (m[3] - m[1]) / s];
    }
    if m[0] > m[4] && m[0] > m[8] {
        let s = (1.0 + m[0] - m[4] - m[8]).sqrt() * 2.0;
        return [(m[7] - m[5]) / s, s / 4.0, (m[1] + m[3]) / s, (m[2] + m[6]) / s];
    }
    if m[4] > m[8] {
        let s = (1.0 + m[4] - m[0] - m[8]).sqrt() * 2.0;
        return [(m[2] - m[6]) / s, (m[1] + m[3]) / s, s / 4.0, (m[5] + m[7]) / s];
    }
    let s = (1.0 + m[8] - m[0] - m[4]).sqrt() * 2.0;
    [(m[3] - m[1]) / s, (m[2] + m[6]) / s, (m[5] + m[7]) / s, s / 4.0]
}

fn mul33(p: &[f64; 9], q: &[f64; 9]) -> [f64; 9] {
    let mut o = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = p[r * 3] * q[c] + p[r * 3 + 1] * q[3 + c] + p[r * 3 + 2] * q[6 + c];
        }
    }
    o
}

fn mul3v(m: &[f64; 9], x: f64, y: f64, z: f64) -> [f64; 3] {
    [m[0] * x + m[1] * y + m[2] * z, m[3] * x + m[4] * y + m[5] * z, m[6] * x + m[7] * y + m[8] * z]
}

fn det3(m: &[f64; 9]) -> f64 {
    m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6]) + m[2] * (m[3] * m[7] - m[4] * m[6])
}

/// m^-1 v by Cramer's rule, or None where m is singular.
fn solve3(m: &[f64; 9], v: [f64; 3]) -> Option<[f64; 3]> {
    let d = det3(m);
    if d.abs() < 1e-9 {
        return None;
    }
    let col = |k: usize| {
        let mut c = *m;
        c[k] = v[0];
        c[3 + k] = v[1];
        c[6 + k] = v[2];
        det3(&c) / d
    };
    Some([col(0), col(1), col(2)])
}

fn inv3(m: &[f64; 9]) -> [f64; 9] {
    let d = det3(m);
    [
        (m[4] * m[8] - m[5] * m[7]) / d,
        (m[2] * m[7] - m[1] * m[8]) / d,
        (m[1] * m[5] - m[2] * m[4]) / d,
        (m[5] * m[6] - m[3] * m[8]) / d,
        (m[0] * m[8] - m[2] * m[6]) / d,
        (m[2] * m[3] - m[0] * m[5]) / d,
        (m[3] * m[7] - m[4] * m[6]) / d,
        (m[1] * m[6] - m[0] * m[7]) / d,
        (m[0] * m[4] - m[1] * m[3]) / d,
    ]
}

fn axis_rotation(axis: char, deg: f64) -> [f64; 9] {
    let a = (deg * std::f64::consts::PI) / 180.0;
    let (c, s) = (v8math::cos(a), v8math::sin(a));
    match axis {
        'x' => [1.0, 0.0, 0.0, 0.0, c, -s, 0.0, s, c],
        'y' => [c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c],
        _ => [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0],
    }
}

fn f64s(m: &Mat3) -> [f64; 9] {
    m.map(|v| v as f64)
}

/// A pose of `turns` on this skeleton: each named bone turned over its rest, every other bone at rest. A bone the
/// skeleton lacks is left at rest.
pub fn pose_turned(sk: &Skeleton, turns: &[Turn]) -> Pose {
    let mut rots: Vec<(&str, [f64; 4])> = vec![];
    for &(name, axis, deg) in turns {
        let Some(node) = sk.by_name.get(name).and_then(|&r| sk.node(r)) else { continue };
        let q = quat_of(&mul33(&f64s(&node.rest.rotation), &axis_rotation(axis, deg)));
        match rots.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = q,
            None => rots.push((name, q)),
        }
    }
    let mut pose = Pose::new();
    for n in &sk.nodes {
        let key = n.name.to_lowercase();
        let local = match rots.iter().find(|(name, _)| *name == key) {
            Some((_, q)) => Local { rotation: quat_to_mat33(*q), translation: n.rest.translation, scale: n.rest.scale },
            None => n.rest,
        };
        pose.insert(n.node, local);
    }
    pose
}

struct PoseSet {
    pose: Pose,
    mats: HashMap<Ref, Affine>,
}

impl PoseSet {
    fn of(asm: &Assembly, turns: &[Turn]) -> PoseSet {
        let pose = pose_turned(&asm.skeleton, turns);
        let mats = skeleton_space_matrices(&asm.skeleton, &pose, GRAPH_ROOT);
        PoseSet { pose, mats }
    }
    /// A piece placed in this pose: skinned by `positions` (its batch's own when None), rigid at its bone.
    fn place(&self, asm: &Assembly, p: &Piece, positions: Option<Vec<f32>>) -> Vec<f32> {
        if p.kind == PieceKind::Skinned {
            let mut batch = p.batch.clone().expect("a skinned piece has a batch");
            if let Some(q) = positions {
                batch.positions = q;
            }
            batch.normals = None;
            return skin_batch(&batch, &asm.skeleton, &self.pose, &self.mats).0;
        }
        let src = p.source.as_deref().unwrap_or(&[]);
        place_at_bone(src, &attach_of(&self.mats, p.attach_ref), p.mirrored, p.bone_offset)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SheetCell {
    pub front: f64,
    pub front_tri: usize,
    pub back: f64,
    pub back_tri: usize,
}

/// The cloak as a height field over the rig's (x, z): per unit cell its triangles cover, the sheet's front (largest
/// y) and back, and the triangle (first index) each came from.
pub fn cloak_sheet(positions: &[f64], indices: &[u16]) -> HashMap<i64, SheetCell> {
    let mut cells: HashMap<i64, SheetCell> = HashMap::new();
    for t in (0..indices.len() / 3).map(|t| t * 3) {
        let (a, b, c) = (indices[t] as usize * 3, indices[t + 1] as usize * 3, indices[t + 2] as usize * 3);
        let (ax, ay, az) = (positions[a], positions[a + 1], positions[a + 2]);
        let (bx, by, bz) = (positions[b], positions[b + 1], positions[b + 2]);
        let (cx, cy, cz) = (positions[c], positions[c + 1], positions[c + 2]);
        let d = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
        if d.abs() < 1e-9 {
            continue; // edge-on in (x, z): its neighbours carry the sheet
        }
        let i0 = (ax.min(bx).min(cx) - 0.5).ceil() as i64;
        let i1 = (ax.max(bx).max(cx) + 0.5).floor() as i64;
        let j0 = (az.min(bz).min(cz) - 0.5).ceil() as i64;
        let j1 = (az.max(bz).max(cz) + 0.5).floor() as i64;
        for i in i0..=i1 {
            for j in j0..=j1 {
                let (fi, fj) = (i as f64, j as f64);
                let wa = ((bx - fi) * (cz - fj) - (cx - fi) * (bz - fj)) / d;
                let wb = ((cx - fi) * (az - fj) - (ax - fi) * (cz - fj)) / d;
                let wc = 1.0 - wa - wb;
                if wa < -1e-6 || wb < -1e-6 || wc < -1e-6 {
                    continue;
                }
                let y = wa * ay + wb * by + wc * cy;
                let k = cell_key(fi, fj);
                match cells.get_mut(&k) {
                    None => {
                        cells.insert(k, SheetCell { front: y, front_tri: t, back: y, back_tri: t });
                    }
                    Some(cell) => {
                        if y > cell.front {
                            cell.front = y;
                            cell.front_tri = t;
                        }
                        if y < cell.back {
                            cell.back = y;
                            cell.back_tri = t;
                        }
                    }
                }
            }
        }
    }
    cells
}

fn f64v(v: &[f32]) -> Vec<f64> {
    v.iter().map(|&x| x as f64).collect()
}

/// Each vertex's welded group (its first vertex at the same position to four decimals), so a seam moves as one.
fn weld_of(positions: &[f32]) -> Vec<usize> {
    let fx = |v: f32| crate::facematch::js_to_fixed(v as f64, 4);
    let mut first: HashMap<String, usize> = HashMap::new();
    (0..positions.len() / 3)
        .map(|v| {
            let k = format!("{},{},{}", fx(positions[v * 3]), fx(positions[v * 3 + 1]), fx(positions[v * 3 + 2]));
            *first.entry(k).or_insert(v)
        })
        .collect()
}

pub struct CloakOverOpts<'a> {
    pub is_cloak: &'a dyn Fn(&Piece) -> bool,
    pub is_under: &'a dyn Fn(&Piece) -> bool,
    pub clearance: f64,
    pub limit: f64,
    pub radius: f64,
    pub poses: &'a [&'a [Turn]],
}

impl<'a> CloakOverOpts<'a> {
    pub fn new(is_cloak: &'a dyn Fn(&Piece) -> bool, is_under: &'a dyn Fn(&Piece) -> bool) -> Self {
        CloakOverOpts {
            is_cloak,
            is_under,
            clearance: CLOAK_CLEARANCE,
            limit: CLOAK_PUSH_LIMIT,
            radius: CLOAK_EASE_RADIUS,
            poses: &CLOAK_FIT_POSES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloakOverFit {
    /// The cloak's (welded) vertices moved, the furthest, and the points left through.
    pub pushed: usize,
    pub most: f64,
    pub deep: usize,
}

fn is_cloak_piece(p: &Piece, is_cloak: &dyn Fn(&Piece) -> bool) -> bool {
    p.kind == PieceKind::Skinned && is_cloak(p)
}

/// Fit 1: the cloak eased back over every piece `is_under` names, in every pose. None when the body wears no cloak.
pub fn fit_cloak_over(asm: &mut Assembly, o: &CloakOverOpts) -> Option<CloakOverFit> {
    let cloaks: Vec<usize> = (0..asm.pieces.len()).filter(|&i| is_cloak_piece(&asm.pieces[i], o.is_cloak)).collect();
    if cloaks.is_empty() {
        return None;
    }
    let under_pieces: Vec<(usize, Vec<(u16, u16)>)> = (0..asm.pieces.len())
        .filter(|i| !cloaks.contains(i) && (o.is_under)(&asm.pieces[*i]))
        .map(|i| (i, edges_of(&asm.pieces[i].indices)))
        .collect();
    struct Set {
        ps: PoseSet,
        under: Option<Vec<Vec<f64>>>,
        jac: Option<(usize, Vec<f64>, Vec<f32>)>,
    }
    let mut sets: Vec<Set> =
        o.poses.iter().map(|turns| Set { ps: PoseSet::of(asm, turns), under: None, jac: None }).collect();
    let (mut pushed, mut most, mut deep) = (0usize, 0f64, 0usize);
    let (clearance, limit, radius) = (o.clearance, o.limit, o.radius);
    for &ci in &cloaks {
        let mut bind: Vec<f32> = asm.pieces[ci].batch.as_ref().unwrap().positions.clone();
        let cloak_indices = asm.pieces[ci].indices.clone();
        let n = bind.len() / 3;
        let rep = weld_of(&bind);
        let mut total = vec![0f64; n];
        let mut deep_seen = HashSet::new();
        // One pass clears every pose on the bodies dressed; more are for a pose whose step back another turns forward.
        for _pass in 0..12 {
            let mut moved = false;
            for set in &mut sets {
                // Skinning is affine in the bind position (J v + t per vertex), so each pose is measured once.
                if set.jac.as_ref().is_none_or(|j| j.0 != ci) {
                    let cloak = &asm.pieces[ci];
                    let at0 = set.ps.place(asm, cloak, Some(vec![0.0; bind.len()]));
                    let axes: Vec<Vec<f32>> = (0..3)
                        .map(|k| {
                            let mut q = vec![0f32; bind.len()];
                            for v in 0..n {
                                q[v * 3 + k] = 1.0;
                            }
                            set.ps.place(asm, cloak, Some(q))
                        })
                        .collect();
                    let mut jm = vec![0f64; n * 9];
                    for v in 0..n {
                        for r in 0..3 {
                            for k in 0..3 {
                                jm[v * 9 + r * 3 + k] = axes[k][v * 3 + r] as f64 - at0[v * 3 + r] as f64;
                            }
                        }
                    }
                    set.jac = Some((ci, jm, at0));
                }
                let (_, jm, t0) = set.jac.as_ref().unwrap();
                let mut posed = vec![0f64; bind.len()];
                for v in 0..n {
                    let (x, y, z, o9) = (bind[v * 3] as f64, bind[v * 3 + 1] as f64, bind[v * 3 + 2] as f64, v * 9);
                    for r in 0..3 {
                        posed[v * 3 + r] =
                            jm[o9 + r * 3] * x + jm[o9 + r * 3 + 1] * y + jm[o9 + r * 3 + 2] * z + t0[v * 3 + r] as f64;
                    }
                }
                if set.under.is_none() {
                    // Only a point inside the cloak's (x, z) and behind its foremost by less than the clearance can
                    // come through it, and the cloak only moves back: the rest of the body is set aside once.
                    let (mut x0, mut x1, mut z0, mut z1, mut y1) =
                        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for v in (0..posed.len() / 3).map(|v| v * 3) {
                        x0 = x0.min(posed[v]);
                        x1 = x1.max(posed[v]);
                        y1 = y1.max(posed[v + 1]);
                        z0 = z0.min(posed[v + 2]);
                        z1 = z1.max(posed[v + 2]);
                    }
                    let inside = |x: f64, y: f64, z: f64| {
                        x > x0 - 1.0 && x < x1 + 1.0 && z > z0 - 1.0 && z < z1 + 1.0 && y < y1 + clearance
                    };
                    let mut under = vec![];
                    for (pi, edges) in &under_pieces {
                        let p = &asm.pieces[*pi];
                        let placed = set.ps.place(asm, p, None);
                        let (mut lx, mut hx, mut lz, mut hz, mut ly) =
                            (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY);
                        for v in (0..placed.len() / 3).map(|v| v * 3) {
                            lx = lx.min(placed[v] as f64);
                            hx = hx.max(placed[v] as f64);
                            ly = ly.min(placed[v + 1] as f64);
                            lz = lz.min(placed[v + 2] as f64);
                            hz = hz.max(placed[v + 2] as f64);
                        }
                        if hx < x0 - 1.0 || lx > x1 + 1.0 || hz < z0 - 1.0 || lz > z1 + 1.0 || ly > y1 + clearance {
                            continue;
                        }
                        under.push(samples_where(&placed, edges, SAMPLE_STEP, &inside));
                    }
                    set.under = Some(under);
                }
                let sheet = cloak_sheet(&posed, &cloak_indices);
                let mut need = vec![0f64; n];
                let mut through: Vec<f64> = vec![];
                let mut deepest: HashMap<i64, usize> = HashMap::new();
                for u in set.under.as_ref().unwrap() {
                    for v in (0..u.len() / 3).map(|v| v * 3) {
                        let ck = sheet_cell_key(u[v], u[v + 2]);
                        let Some(cell) = sheet.get(&ck) else { continue };
                        let over = cell.front - (u[v + 1] - clearance);
                        if over <= 1e-4 {
                            continue;
                        }
                        // A point the cloak has no room left to clear is no body's: left through and counted.
                        let mut room = f64::INFINITY;
                        for k in 0..3 {
                            room = room.min(limit - total[rep[cloak_indices[cell.front_tri + k] as usize]]);
                        }
                        if over > room + 1e-6 {
                            deep_seen.insert(ck);
                            continue;
                        }
                        // One point a unit cell for the ease, the deepest.
                        match deepest.get(&ck) {
                            None => {
                                deepest.insert(ck, through.len());
                                through.extend([u[v], u[v + 2], over]);
                            }
                            Some(&at) if over > through[at + 2] => {
                                through[at] = u[v];
                                through[at + 1] = u[v + 2];
                                through[at + 2] = over;
                            }
                            _ => {}
                        }
                        // Its own triangle the whole way, so every pass makes headway.
                        for k in 0..3 {
                            let w = rep[cloak_indices[cell.front_tri + k] as usize];
                            if over > need[w] {
                                need[w] = over;
                            }
                        }
                    }
                }
                if through.is_empty() {
                    continue;
                }
                // The cloak round it eased, by distance in this pose's (x, z), the points kept in radius-wide buckets.
                let bkey = |x: f64, z: f64| cell_key((x / radius).floor(), (z / radius).floor());
                let mut buckets: HashMap<i64, Vec<usize>> = HashMap::new();
                for k in (0..through.len() / 3).map(|k| k * 3) {
                    buckets.entry(bkey(through[k], through[k + 1])).or_default().push(k);
                }
                let r2 = radius * radius;
                for v in 0..n {
                    if rep[v] != v {
                        continue;
                    }
                    let (x, z) = (posed[v * 3], posed[v * 3 + 2]);
                    let (bx, bz) = ((x / radius).floor(), (z / radius).floor());
                    for i in -1..=1 {
                        for j in -1..=1 {
                            let Some(list) = buckets.get(&cell_key(bx + i as f64, bz + j as f64)) else { continue };
                            for &k in list {
                                let (dx, dz) = (x - through[k], z - through[k + 1]);
                                let d2 = (dx * dx + dz * dz) / r2;
                                if d2 >= 1.0 {
                                    continue;
                                }
                                let e = 1.0 - d2;
                                let ease = through[k + 2] * (e * e);
                                if ease > need[v] {
                                    need[v] = ease;
                                }
                            }
                        }
                    }
                }
                // The step back in this pose carried into the bind through the vertex's own blend: J^-1 (0, -step, 0).
                for v in 0..n {
                    let step = need[rep[v]].min(limit - total[rep[v]]);
                    if step <= 0.0 {
                        continue;
                    }
                    let m: [f64; 9] = jm[v * 9..v * 9 + 9].try_into().unwrap();
                    let Some(d) = solve3(&m, [0.0, -step, 0.0]) else { continue };
                    for k in 0..3 {
                        bind[v * 3 + k] = (bind[v * 3 + k] as f64 + d[k]) as f32;
                    }
                    moved = true;
                }
                for v in 0..n {
                    if rep[v] == v {
                        total[v] += need[v].min(0f64.max(limit - total[v]));
                    }
                }
            }
            if !moved {
                break;
            }
        }
        deep += deep_seen.len();
        for v in 0..n {
            if rep[v] == v && total[v] > 0.0 {
                pushed += 1;
                most = most.max(total[v]);
            }
        }
        if total.iter().any(|&t| t > 0.0) {
            // The normals its new shape has, turned as the old ones faced.
            let cloak = &mut asm.pieces[ci];
            let batch = cloak.batch.as_mut().unwrap();
            batch.normals = batch.normals.as_ref().map(|old| face_as(vertex_normals(&bind, &cloak_indices, &rep), old));
            batch.positions = bind;
            cloak.batch_gen += 1;
            if let (Some(pose), Some(mats)) = (&asm.pose, &asm.mats) {
                let (pos, nrm) = skin_batch(cloak.batch.as_ref().unwrap(), &asm.skeleton, pose, mats);
                cloak.positions = pos;
                if cloak.normals.is_some() {
                    cloak.normals = nrm;
                }
            }
        }
    }
    Some(CloakOverFit { pushed, most, deep })
}

/// Area-weighted vertex normals, a welded group one normal, unit length.
fn vertex_normals(positions: &[f32], indices: &[u16], rep: &[usize]) -> Vec<f32> {
    let p = |i: usize| positions[i] as f64;
    let mut big_n = vec![0f64; positions.len()];
    for t in (0..indices.len() / 3).map(|t| t * 3) {
        let (a, b, c) = (indices[t] as usize * 3, indices[t + 1] as usize * 3, indices[t + 2] as usize * 3);
        let (e1x, e1y, e1z) = (p(b) - p(a), p(b + 1) - p(a + 1), p(b + 2) - p(a + 2));
        let (e2x, e2y, e2z) = (p(c) - p(a), p(c + 1) - p(a + 1), p(c + 2) - p(a + 2));
        let f = [e1y * e2z - e1z * e2y, e1z * e2x - e1x * e2z, e1x * e2y - e1y * e2x];
        for v in [indices[t], indices[t + 1], indices[t + 2]] {
            let w = rep[v as usize] * 3;
            for k in 0..3 {
                big_n[w + k] += f[k];
            }
        }
    }
    let mut out = vec![0f32; positions.len()];
    for v in 0..rep.len() {
        let w = rep[v] * 3;
        let h = hypot3(big_n[w], big_n[w + 1], big_n[w + 2]);
        let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        for k in 0..3 {
            out[v * 3 + k] = (big_n[w + k] / l) as f32;
        }
    }
    out
}

/// `fresh` turned to face as `old` does: the sum over the vertices decides.
fn face_as(mut fresh: Vec<f32>, old: &[f32]) -> Vec<f32> {
    let s: f64 = fresh.iter().zip(old).fold(0.0, |s, (&a, &b)| s + a as f64 * b as f64);
    if s < 0.0 {
        for v in &mut fresh {
            *v = -*v;
        }
    }
    fresh
}

/// Is `r` under the node named `name` (lower case)?
fn under(sk: &Skeleton, r: Ref, name: &str) -> bool {
    let mut at = sk.node(r).map(|n| n.parent);
    while let Some(a) = at.filter(|&a| a >= 0) {
        if sk.node(a).is_some_and(|n| n.name.to_lowercase() == name) {
            return true;
        }
        at = sk.node(a).map(|n| n.parent);
    }
    false
}

fn pitch(deg: f64) -> [f64; 9] {
    axis_rotation('x', deg)
}

/// The rigid stowed pieces `is_gear` names, by the bone they hang from, in first-seen order; a hanging or mirrored
/// part is no holster's.
fn gear_groups(asm: &Assembly, is_gear: &dyn Fn(&Piece) -> bool) -> Vec<(Option<Ref>, Vec<usize>)> {
    let mut groups: Vec<(Option<Ref>, Vec<usize>)> = vec![];
    for (i, p) in asm.pieces.iter().enumerate() {
        if p.kind != PieceKind::Rigid || p.mirrored || p.hang.is_some() || !is_gear(p) {
            continue;
        }
        match groups.iter_mut().find(|g| g.0 == p.attach_ref) {
            Some(g) => g.1.push(i),
            None => groups.push((p.attach_ref, vec![i])),
        }
    }
    groups
}

pub struct GearOpts<'a> {
    pub is_cloak: &'a dyn Fn(&Piece) -> bool,
    pub is_gear: &'a dyn Fn(&Piece) -> bool,
    pub clearance: f64,
    pub pitch_limit: i32,
    pub slung_limit: i32,
    pub move_limit: f64,
}

impl<'a> GearOpts<'a> {
    pub fn new(is_cloak: &'a dyn Fn(&Piece) -> bool, is_gear: &'a dyn Fn(&Piece) -> bool) -> Self {
        GearOpts {
            is_cloak,
            is_gear,
            clearance: CLOAK_CLEARANCE,
            pitch_limit: HIP_PITCH_LIMIT,
            slung_limit: SLUNG_PITCH_LIMIT,
            move_limit: SLUNG_MOVE_LIMIT,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GearRow {
    pub bone: Option<String>,
    pub slung: bool,
    /// "clear", "over", "pitched" or "unresolved".
    pub how: &'static str,
    pub by: f64,
    /// The turn an "over" row lies along the cloak's fall by, degrees.
    pub deg: Option<f64>,
}

/// Every point of `set` turned about the bone's translation `t` by `deg` about the rig's x; `visit` false stops.
fn each_turned(set: &[Vec<f32>], t: &[f64; 3], deg: f64, visit: &mut dyn FnMut(f64, f64, f64) -> bool) -> bool {
    let a = (deg * std::f64::consts::PI) / 180.0;
    let (c, s) = (v8math::cos(a), v8math::sin(a));
    for q in set {
        for v in (0..q.len() / 3).map(|v| v * 3) {
            let dy = q[v + 1] as f64 - t[1];
            let dz = q[v + 2] as f64 - t[2];
            if !visit(q[v] as f64, c * dy - s * dz + t[1], s * dy + c * dz + t[2]) {
                return false;
            }
        }
    }
    true
}

/// A gear group's move: (rotation, move, how, by, deg).
type GearMove = (Option<[f64; 9]>, [f64; 3], &'static str, f64, f64);

/// Fit 2: stowed gear against the cloak, at rest, a bone's pieces as one. None when the body wears no cloak.
pub fn fit_stowed_gear(asm: &mut Assembly, o: &GearOpts) -> Option<Vec<GearRow>> {
    let cloaks: Vec<usize> = (0..asm.pieces.len()).filter(|&i| is_cloak_piece(&asm.pieces[i], o.is_cloak)).collect();
    if cloaks.is_empty() {
        return None;
    }
    let rest = PoseSet::of(asm, &[]);
    let sheets: Vec<HashMap<i64, SheetCell>> = cloaks
        .iter()
        .map(|&c| cloak_sheet(&f64v(&rest.place(asm, &asm.pieces[c], None)), &asm.pieces[c].indices))
        .collect();
    let front = |x: f64, z: f64| {
        let mut y: Option<f64> = None;
        for s in &sheets {
            if let Some(c) = s.get(&sheet_cell_key(x, z)) {
                if y.is_none_or(|y| c.front > y) {
                    y = Some(c.front);
                }
            }
        }
        y
    };
    let back = |x: f64, z: f64| {
        let mut y: Option<f64> = None;
        for s in &sheets {
            if let Some(c) = s.get(&sheet_cell_key(x, z)) {
                if y.is_none_or(|y| c.back < y) {
                    y = Some(c.back);
                }
            }
        }
        y
    };
    let clearance = o.clearance;
    let mut rows = vec![];
    for (gref, pieces) in gear_groups(asm, o.is_gear) {
        let at = attach_of(&rest.mats, gref);
        // The search runs on the vertices, and each answer is held to every sample before it is taken.
        let corners: Vec<Vec<f32>> = pieces.iter().map(|&i| rest.place(asm, &asm.pieces[i], None)).collect();
        let posed: Vec<Vec<f32>> = corners
            .iter()
            .zip(&pieces)
            .map(|(q, &i)| surface_samples(q, &asm.pieces[i].indices, SAMPLE_STEP))
            .collect();
        let slung = gref.is_some_and(|r| under(&asm.skeleton, r, SLUNG_UNDER));
        let bone = asm.pieces[pieces[0]].bone.clone();
        let t = at.t;
        let mut reached = false;
        let mut mv: Option<GearMove> = None;
        if slung {
            // Over the cloak: back until the whole of it is behind the sheet's back, turned first within the limit to
            // lie along the cloak's fall; the least move back, a tie to the smaller turn (0, 1, -1, 2, -2 ...).
            let need_at = |set: &[Vec<f32>], deg: f64| {
                let mut need = 0f64;
                let mut here = false;
                each_turned(set, &t, deg, &mut |x, y, z| {
                    if let Some(s) = back(x, z) {
                        here = true;
                        need = need.max(y - (s - clearance));
                    }
                    true
                });
                here.then_some(need)
            };
            struct T {
                deg: f64,
                k: i32,
                low: f64,
            }
            let mut turns: Vec<T> = (0..=2 * o.slung_limit)
                .map(|k| {
                    let deg = if k % 2 != 0 { ((k + 1) / 2) as f64 } else { -(k as f64) / 2.0 };
                    T { deg, k, low: need_at(&corners, deg).unwrap_or(f64::NEG_INFINITY) }
                })
                .collect();
            // A NaN difference (two -Infinity lows) compares equal, as the JS comparator's does.
            turns.sort_by(|a, b| {
                let d = a.low - b.low;
                let first = if d.is_nan() || d == 0.0 {
                    std::cmp::Ordering::Equal
                } else if d < 0.0 {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                };
                first.then(a.k.cmp(&b.k))
            });
            let mut least = f64::INFINITY;
            let mut held: Vec<(f64, i32, f64)> = vec![];
            for turn in &turns {
                if turn.low > least + 1e-4 {
                    break;
                }
                let Some(need) = need_at(&posed, turn.deg) else { continue };
                held.push((turn.deg, turn.k, need));
                least = least.min(need);
            }
            if held.is_empty() {
                continue;
            }
            let best = held.iter().filter(|h| h.2 <= least + 1e-4).min_by_key(|h| h.1).copied().unwrap();
            if best.2 > o.move_limit {
                rows.push(GearRow { bone, slung, how: "unresolved", by: 0.0, deg: None });
                continue;
            }
            if best.2 > 1e-4 || best.0 != 0.0 {
                let rot = (best.0 != 0.0).then(|| pitch(best.0));
                mv = Some((rot, [0.0, -best.2, 0.0], "over", best.2, best.0));
            }
        } else {
            // Under it: the least whole degree forward that keeps every piece in front of the sheet's front.
            let mut clear_at = |set: &[Vec<f32>], deg: f64| {
                each_turned(set, &t, deg, &mut |x, y, z| match front(x, z) {
                    None => true,
                    Some(s) => {
                        reached = true;
                        // A NaN compares false and goes on, as `y < s + clearance` does in the JS.
                        y.partial_cmp(&(s + clearance)) != Some(std::cmp::Ordering::Less)
                    }
                })
            };
            let mut deg = 0;
            while deg <= o.pitch_limit && !clear_at(&corners, deg as f64) {
                deg += 1;
            }
            while deg <= o.pitch_limit && !clear_at(&posed, deg as f64) {
                deg += 1;
            }
            if deg > o.pitch_limit {
                rows.push(GearRow { bone, slung, how: "unresolved", by: 0.0, deg: None });
                continue;
            }
            if deg == 0 {
                if reached {
                    rows.push(GearRow { bone, slung, how: "clear", by: 0.0, deg: None });
                }
                continue;
            }
            mv = Some((Some(pitch(deg as f64)), [0.0; 3], "pitched", deg as f64, 0.0));
        }
        let Some((rot, d, how, by, deg)) = mv else {
            rows.push(GearRow { bone, slung, how: "clear", by: 0.0, deg: None });
            continue;
        };
        // The rig-space move about the bone, T(x) = R (x - t) + t + d, carried into each piece's own frame: the
        // source becomes a^-1 (R a w + d) - offset, w being source + offset.
        let a = f64s(&at.a);
        let ai = inv3(&a);
        let lin = rot.map(|r| mul33(&ai, &mul33(&r, &a)));
        let dl = mul3v(&ai, d[0], d[1], d[2]);
        for &pi in &pieces {
            let p = &mut asm.pieces[pi];
            let off = p.bone_offset.unwrap_or([0.0; 3]).map(|v| v as f64);
            let src0 = p.source.as_deref().unwrap_or(&[]);
            let mut src = vec![0f32; src0.len()];
            for v in (0..src.len() / 3).map(|v| v * 3) {
                let w = [src0[v] as f64 + off[0], src0[v + 1] as f64 + off[1], src0[v + 2] as f64 + off[2]];
                let r = lin.map_or(w, |l| mul3v(&l, w[0], w[1], w[2]));
                for k in 0..3 {
                    src[v + k] = (r[k] + dl[k] - off[k]) as f32;
                }
            }
            p.source = Some(src);
            p.source_gen += 1;
            if let (Some(l), Some(sn)) = (lin, &p.source_normals) {
                let mut nrm = vec![0f32; sn.len()];
                for v in (0..nrm.len() / 3).map(|v| v * 3) {
                    let r = mul3v(&l, sn[v] as f64, sn[v + 1] as f64, sn[v + 2] as f64);
                    let h = hypot3(r[0], r[1], r[2]);
                    let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
                    for k in 0..3 {
                        nrm[v + k] = (r[k] / len) as f32;
                    }
                }
                p.source_normals = Some(nrm);
            }
            if let Some(mats) = &asm.mats {
                let live = attach_of(mats, p.attach_ref);
                p.positions = place_at_bone(p.source.as_deref().unwrap(), &live, p.mirrored, p.bone_offset);
                if let (Some(_), Some(sn)) = (&p.normals, &p.source_normals) {
                    p.normals = Some(place_normals_at_bone(sn, &live, p.mirrored));
                }
            }
        }
        rows.push(GearRow { bone, slung, how, by, deg: (how == "over").then_some(deg) });
    }
    Some(rows)
}

/// One holster bone's pieces tied to the cloak: per contact the cloak triangle (first index) and where in it, the
/// gear's point in its bone's frame, which side it stood on and the gap it keeps. R, tr and A, t are the last pose's
/// turn, slide and placement.
#[derive(Clone, Debug)]
pub struct FollowGroup {
    pub gref: Option<Ref>,
    pub pieces: Vec<usize>,
    pub slide: bool,
    pub contacts: usize,
    pub tri: Vec<i32>,
    pub w: Vec<f32>,
    pub g: Vec<f32>,
    pub s: Vec<i8>,
    pub need: Vec<f32>,
    pub cons: Vec<f64>,
    pub r: [f64; 9],
    pub tr: [f64; 3],
    pub a: [f64; 9],
    pub t: [f64; 3],
}

#[derive(Clone, Debug)]
pub struct Follow {
    pub cloak: usize,
    pub groups: Vec<FollowGroup>,
}

pub struct FollowOpts<'a> {
    pub is_cloak: &'a dyn Fn(&Piece) -> bool,
    pub is_gear: &'a dyn Fn(&Piece) -> bool,
    pub clearance: f64,
}

/// Fit 3: ties each holster bone's pieces to the cloak at rest and sets the assembly's follow, run after every
/// pose (and now, when the assembly is posed). False, and the follow cleared, when there is no cloak or no gear
/// it reaches.
pub fn follow_cloak(asm: &mut Assembly, o: &FollowOpts) -> bool {
    asm.follow = None;
    for p in &mut asm.pieces {
        p.follow_at = None;
    }
    let Some(ci) = (0..asm.pieces.len()).find(|&i| is_cloak_piece(&asm.pieces[i], o.is_cloak)) else {
        return false;
    };
    let rest = PoseSet::of(asm, &[]);
    let big_c: Vec<f64> = f64v(&rest.place(asm, &asm.pieces[ci], None));
    let tris = asm.pieces[ci].indices.clone();
    let c = |i: usize| big_c[i];
    const B: f64 = 2.0;
    let mut buckets: HashMap<i64, Vec<usize>> = HashMap::new();
    for t in (0..tris.len() / 3).map(|t| t * 3) {
        let xs = [c(tris[t] as usize * 3), c(tris[t + 1] as usize * 3), c(tris[t + 2] as usize * 3)];
        let zs = [c(tris[t] as usize * 3 + 2), c(tris[t + 1] as usize * 3 + 2), c(tris[t + 2] as usize * 3 + 2)];
        let lo = |v: [f64; 3]| v[0].min(v[1]).min(v[2]);
        let hi = |v: [f64; 3]| v[0].max(v[1]).max(v[2]);
        for i in (lo(xs) / B).floor() as i64..=(hi(xs) / B).floor() as i64 {
            for j in (lo(zs) / B).floor() as i64..=(hi(zs) / B).floor() as i64 {
                buckets.entry(cell_key(i as f64, j as f64)).or_default().push(t);
            }
        }
    }
    struct Cell {
        t: usize,
        wa: f64,
        wb: f64,
        wc: f64,
        g: [f64; 3],
        gap: f64,
        x: f64,
        y: f64,
        z: f64,
    }
    let mut groups = vec![];
    for (gref, pieces) in gear_groups(asm, o.is_gear) {
        let at = attach_of(&rest.mats, gref);
        let ai = inv3(&f64s(&at.a));
        let cell = FOLLOW.cell;
        let mut cells: Vec<Cell> = vec![];
        let mut cell_at: HashMap<i64, usize> = HashMap::new();
        let mut side = 0f64;
        for &pi in &pieces {
            let p = &asm.pieces[pi];
            let samples = surface_samples(&rest.place(asm, p, None), &p.indices, cell);
            for v in (0..samples.len() / 3).map(|v| v * 3) {
                let (x, y, z) = (samples[v] as f64, samples[v + 1] as f64, samples[v + 2] as f64);
                let (mut bt, mut ba, mut bb, mut bc, mut by) = (None, 0.0, 0.0, 0.0, 0.0);
                for &t in buckets.get(&cell_key((x / B).floor(), (z / B).floor())).into_iter().flatten() {
                    let (a, b, cc) = (tris[t] as usize * 3, tris[t + 1] as usize * 3, tris[t + 2] as usize * 3);
                    let d = (c(b) - c(a)) * (c(cc + 2) - c(a + 2)) - (c(cc) - c(a)) * (c(b + 2) - c(a + 2));
                    if d.abs() < 1e-9 {
                        continue;
                    }
                    let wa = ((c(b) - x) * (c(cc + 2) - z) - (c(cc) - x) * (c(b + 2) - z)) / d;
                    let wb = ((c(cc) - x) * (c(a + 2) - z) - (c(a) - x) * (c(cc + 2) - z)) / d;
                    let wc = 1.0 - wa - wb;
                    if wa < -1e-6 || wb < -1e-6 || wc < -1e-6 {
                        continue;
                    }
                    let cy = wa * c(a + 1) + wb * c(b + 1) + wc * c(cc + 1);
                    if bt.is_none() || (cy - y).abs() < (by - y).abs() {
                        (bt, ba, bb, bc, by) = (Some(t), wa, wb, wc, cy);
                    }
                }
                let Some(bt) = bt else { continue };
                side += y - by;
                let k = cell_key((x / cell).floor(), (z / cell).floor());
                let fresh = Cell {
                    t: bt,
                    wa: ba,
                    wb: bb,
                    wc: bc,
                    g: mul3v(&ai, x - at.t[0], y - at.t[1], z - at.t[2]),
                    gap: (by - y).abs(),
                    x,
                    y,
                    z,
                };
                match cell_at.get(&k) {
                    None => {
                        cell_at.insert(k, cells.len());
                        cells.push(fresh);
                    }
                    Some(&i) if (by - y).abs() < cells[i].gap => cells[i] = fresh,
                    _ => {}
                }
            }
        }
        if cells.is_empty() {
            continue;
        }
        let n = cells.len();
        let mut g = FollowGroup {
            gref,
            pieces,
            slide: side < 0.0, // slung over the cloak: it may slide off the back as well as turn
            contacts: n,
            tri: vec![0; n],
            w: vec![0.0; n * 3],
            g: vec![0.0; n * 3],
            s: vec![0; n],
            need: vec![0.0; n],
            cons: vec![0.0; n * 7],
            r: [0.0; 9],
            tr: [0.0; 3],
            a: [0.0; 9],
            t: [0.0; 3],
        };
        for (i, k) in cells.iter().enumerate() {
            g.tri[i] = k.t as i32;
            g.w[i * 3] = k.wa as f32;
            g.w[i * 3 + 1] = k.wb as f32;
            g.w[i * 3 + 2] = k.wc as f32;
            for j in 0..3 {
                g.g[i * 3 + j] = k.g[j] as f32;
            }
            // The gap along the triangle's normal at rest, its sign the one that makes it positive.
            let (a, b, cc) = (tris[k.t] as usize * 3, tris[k.t + 1] as usize * 3, tris[k.t + 2] as usize * 3);
            let e1 = [c(b) - c(a), c(b + 1) - c(a + 1), c(b + 2) - c(a + 2)];
            let e2 = [c(cc) - c(a), c(cc + 1) - c(a + 1), c(cc + 2) - c(a + 2)];
            let nn = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let h = hypot3(nn[0], nn[1], nn[2]);
            let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
            let px = k.wa * c(a) + k.wb * c(b) + k.wc * c(cc);
            let py = k.wa * c(a + 1) + k.wb * c(b + 1) + k.wc * c(cc + 1);
            let pz = k.wa * c(a + 2) + k.wb * c(b + 2) + k.wc * c(cc + 2);
            let gap = ((k.x - px) * nn[0] + (k.y - py) * nn[1] + (k.z - pz) * nn[2]) / l;
            g.s[i] = if gap >= 0.0 { 1 } else { -1 };
            g.need[i] = o.clearance.min(gap.abs()) as f32;
        }
        groups.push(g);
    }
    if groups.is_empty() {
        return false;
    }
    asm.follow = Some(Follow { cloak: ci, groups });
    if asm.mats.is_some() {
        after_pose(asm);
    }
    true
}

/// The assembly's follow, if it has one, for the pose it was just given.
pub fn after_pose(asm: &mut Assembly) {
    if let Some(mut f) = asm.follow.take() {
        apply_cloak_follow(asm, &mut f);
        asm.follow = Some(f);
    }
}

/// The rotation of axis-angle `w` (its length the angle), row-major.
fn rotation_of(wx: f64, wy: f64, wz: f64) -> [f64; 9] {
    let t = hypot3(wx, wy, wz);
    if t < 1e-12 {
        return [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    }
    let (x, y, z, c, s) = (wx / t, wy / t, wz / t, v8math::cos(t), v8math::sin(t));
    let v = 1.0 - c;
    [
        c + x * x * v,
        x * y * v - z * s,
        x * z * v + y * s,
        y * x * v + z * s,
        c + y * y * v,
        y * z * v - x * s,
        z * x * v - y * s,
        z * y * v + x * s,
        c + z * z * v,
    ]
}

/// placeAtBone by an f64 placement (the follow's), its products as the JS takes them.
fn place_at_f64(positions: &[f32], at: &Affine64, mirror: bool, offset: Option<[f32; 3]>) -> Vec<f32> {
    let [ox, oy, oz] = offset.unwrap_or([0.0; 3]).map(|v| v as f64);
    let a = &at.a;
    let mut out = vec![0f32; positions.len()];
    for v in (0..positions.len() / 3).map(|i| i * 3) {
        let x = (if mirror { -positions[v] } else { positions[v] }) as f64 + ox;
        let y = positions[v + 1] as f64 + oy;
        let z = positions[v + 2] as f64 + oz;
        out[v] = (a[0] * x + a[1] * y + a[2] * z + at.t[0]) as f32;
        out[v + 1] = (a[3] * x + a[4] * y + a[5] * z + at.t[1]) as f32;
        out[v + 2] = (a[6] * x + a[7] * y + a[8] * z + at.t[2]) as f32;
    }
    out
}

fn place_normals_f64(normals: &[f32], at: &Affine64, mirror: bool) -> Vec<f32> {
    let a = &at.a;
    let mut out = vec![0f32; normals.len()];
    for v in (0..normals.len() / 3).map(|i| i * 3) {
        let x = (if mirror { -normals[v] } else { normals[v] }) as f64;
        let (y, z) = (normals[v + 1] as f64, normals[v + 2] as f64);
        let nx = a[0] * x + a[1] * y + a[2] * z;
        let ny = a[3] * x + a[4] * y + a[5] * z;
        let nz = a[6] * x + a[7] * y + a[8] * z;
        let h = hypot3(nx, ny, nz);
        let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        out[v] = (nx / len) as f32;
        out[v + 1] = (ny / len) as f32;
        out[v + 2] = (nz / len) as f32;
    }
    out
}

/// The follow, one pose: each group turned (and slid) the least that keeps its contacts' gaps, and re-placed. A
/// pose the GPU skins has the cloak alone skinned here for the contacts to read, and each turned piece's placement
/// left on it (`follow_at`) for the palette.
pub fn apply_cloak_follow(asm: &mut Assembly, follow: &mut Follow) {
    let Some(mats) = asm.mats.as_ref() else { return };
    let gpu = !asm.cpu_skinned;
    if gpu {
        let cloak = &asm.pieces[follow.cloak];
        let pos = skin_batch(cloak.batch.as_ref().unwrap(), &asm.skeleton, asm.pose.as_ref().unwrap(), mats).0;
        asm.pieces[follow.cloak].positions = pos;
    }
    let cloak = &asm.pieces[follow.cloak];
    let big_c: Vec<f64> = f64v(&cloak.positions);
    let tris = &cloak.indices;
    let FollowParams { rounds, sweeps, slide_cost, max_turn, max_slide, .. } = FOLLOW;
    let mut placements = vec![];
    for g in &mut follow.groups {
        let at = attach_of(mats, g.gref);
        let ata = f64s(&at.a);
        g.r = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        g.tr = [0.0; 3];
        for _round in 0..rounds {
            g.a = mul33(&g.r, &ata);
            let a = g.a;
            let mut m = 0;
            for i in 0..g.contacts {
                let (gx, gy, gz) = (g.g[i * 3] as f64, g.g[i * 3 + 1] as f64, g.g[i * 3 + 2] as f64);
                let rx = a[0] * gx + a[1] * gy + a[2] * gz;
                let ry = a[3] * gx + a[4] * gy + a[5] * gz;
                let rz = a[6] * gx + a[7] * gy + a[8] * gz;
                let px0 = rx + at.t[0] + g.tr[0];
                let py0 = ry + at.t[1] + g.tr[1];
                let pz0 = rz + at.t[2] + g.tr[2];
                let t = g.tri[i] as usize;
                let (ia, ib, ic) = (tris[t] as usize * 3, tris[t + 1] as usize * 3, tris[t + 2] as usize * 3);
                let c = |k: usize| big_c[k];
                let (wa, wb, wc) = (g.w[i * 3] as f64, g.w[i * 3 + 1] as f64, g.w[i * 3 + 2] as f64);
                let cx = wa * c(ia) + wb * c(ib) + wc * c(ic);
                let cy = wa * c(ia + 1) + wb * c(ib + 1) + wc * c(ic + 1);
                let cz = wa * c(ia + 2) + wb * c(ib + 2) + wc * c(ic + 2);
                let (e1x, e1y, e1z) = (c(ib) - c(ia), c(ib + 1) - c(ia + 1), c(ib + 2) - c(ia + 2));
                let (e2x, e2y, e2z) = (c(ic) - c(ia), c(ic + 1) - c(ia + 1), c(ic + 2) - c(ia + 2));
                let (mut nx, mut ny, mut nz) = (e1y * e2z - e1z * e2y, e1z * e2x - e1x * e2z, e1x * e2y - e1y * e2x);
                let h = hypot3(nx, ny, nz);
                let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
                let s = g.s[i] as f64 / l;
                // The normal, turned the way the rest gap was positive.
                nx *= s;
                ny *= s;
                nz *= s;
                let e = g.need[i] as f64 - ((px0 - cx) * nx + (py0 - cy) * ny + (pz0 - cz) * nz);
                if e <= 1e-4 {
                    continue;
                }
                // The gap's change with a turn w about the bone is w . (r x n); with a slide u / slideCost along n.
                let o = m * 7;
                g.cons[o] = ry * nz - rz * ny;
                g.cons[o + 1] = rz * nx - rx * nz;
                g.cons[o + 2] = rx * ny - ry * nx;
                g.cons[o + 3] = if g.slide { nx / slide_cost } else { 0.0 };
                g.cons[o + 4] = if g.slide { ny / slide_cost } else { 0.0 };
                g.cons[o + 5] = if g.slide { nz / slide_cost } else { 0.0 };
                g.cons[o + 6] = e;
                m += 1;
            }
            if m == 0 {
                break;
            }
            let mut w = [0f64; 6];
            for _it in 0..sweeps {
                let mut moved = false;
                for k in 0..m {
                    let cs = &g.cons[k * 7..k * 7 + 7];
                    let have = w[0] * cs[0] + w[1] * cs[1] + w[2] * cs[2] + w[3] * cs[3] + w[4] * cs[4] + w[5] * cs[5];
                    if have >= cs[6] {
                        continue;
                    }
                    let len =
                        cs[0] * cs[0] + cs[1] * cs[1] + cs[2] * cs[2] + cs[3] * cs[3] + cs[4] * cs[4] + cs[5] * cs[5];
                    if len < 1e-12 {
                        continue;
                    }
                    let f = (cs[6] - have) / len;
                    for j in 0..6 {
                        w[j] += f * cs[j];
                    }
                    moved = true;
                }
                if !moved {
                    break;
                }
            }
            // A round's step held to its share of the caps: the linear law is good only near where it was taken.
            let wt = hypot3(w[0], w[1], w[2]);
            let wl = max_turn / rounds as f64;
            if wt > wl {
                for x in &mut w[0..3] {
                    *x *= wl / wt;
                }
            }
            let ut = hypot3(w[3], w[4], w[5]) / slide_cost;
            let ul = max_slide / rounds as f64;
            if ut > ul {
                for x in &mut w[3..6] {
                    *x *= ul / ut;
                }
            }
            let step = rotation_of(w[0], w[1], w[2]);
            for k in 0..3 {
                g.tr[k] += w[3 + k] / slide_cost;
            }
            g.r = mul33(&step, &g.r);
        }
        g.a = mul33(&g.r, &ata);
        g.t = [at.t[0] + g.tr[0], at.t[1] + g.tr[1], at.t[2] + g.tr[2]];
        placements.push((g.pieces.clone(), Affine64 { a: g.a, t: g.t }));
    }
    for (pieces, at) in placements {
        for pi in pieces {
            let p = &mut asm.pieces[pi];
            p.follow_at = Some(at);
            if gpu {
                continue;
            }
            p.positions = place_at_f64(p.source.as_deref().unwrap_or(&[]), &at, p.mirrored, p.bone_offset);
            if let (Some(_), Some(sn)) = (&p.normals, &p.source_normals) {
                p.normals = Some(place_normals_f64(sn, &at, p.mirrored));
            }
        }
    }
}
