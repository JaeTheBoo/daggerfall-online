//! The UV editor's geometry (`src/poi/uv/uvMesh.js`): a mesh as its faces' corners, its seams and its islands.
//!
//! - The session ([`UvSession::new`]): the mesh's triangles, each corner with a UV of its own, and its vertices
//!   welded by position. An edge is a pair of welded vertices; it is a seam where its faces disagree on its UVs (or
//!   hold different submeshes). An island is the faces reached across edges that are not seams; [`uv_islands_of`]
//!   also parts them where the UVs part.
//! - UVs in glTF's order: u right, v down from the picture's top.
//! - The tools: corners moved, turned and sized; planar, box, cylindrical and spherical projections in metres; the
//!   unwrap by least-squares conformal maps ([`unwrap_lscm`], solved directly by [`super::sparse`]); the islands
//!   packed into the unit square; the texel density read and set.
//! - Back to a mesh ([`mesh_from_session`]): a vertex for each distinct (vertex, UV) a corner holds.

// The JS's loops and its NaN-aware tests (`!(x > y)`) are kept as written, so the port reads beside it.
#![allow(clippy::needless_range_loop, clippy::neg_cmp_op_on_partial_ord)]

use super::js::{hypot, round, sign};
use super::sparse::{cholesky, order_by_dissection, solve_cholesky, upper_csc, Csc};
use super::{PoiMesh, Submesh};
use std::collections::{HashMap, HashSet};

const EPS_UV: f64 = 1e-6;

/// A welded edge's key, the smaller vertex first.
pub fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// A mesh as the UV editor holds it.
#[derive(Debug, Clone)]
pub struct UvSession {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    /// Each face's three vertex indices, in the submeshes' order.
    pub tris: Vec<u32>,
    pub tri_sub: Vec<u16>,
    /// Two numbers a corner (face * 3 + side).
    pub corner_uv: Vec<f64>,
    /// Each vertex's welded vertex.
    pub weld: Vec<u32>,
    pub welded: usize,
    pub faces: usize,
    pub submeshes: usize,
    pub seams: HashSet<(u32, u32)>,
    /// Each face side's welded edge (-1 where its two ends weld together).
    pub side_edge: Vec<i32>,
    pub edge_key_of: Vec<(u32, u32)>,
    pub edge_faces_of: Vec<Vec<usize>>,
    pub edge_number: HashMap<(u32, u32), usize>,
}

impl UvSession {
    /// The session of a mesh, its vertices welded within `weld_eps` on every axis (uvSessionOf; 1e-5 by default).
    pub fn new(mesh: &PoiMesh, weld_eps: f64) -> UvSession {
        let v_count = mesh.positions.len() / 3;
        let t_count = mesh.indices.len() / 3;
        let mut tris = Vec::with_capacity(mesh.indices.len());
        let mut tri_sub = Vec::with_capacity(t_count);
        for (si, sm) in mesh.submeshes.iter().enumerate() {
            let mut k = sm.start;
            while k < sm.start + sm.count {
                tris.extend_from_slice(&mesh.indices[k..k + 3]);
                tri_sub.push(si as u16);
                k += 3;
            }
        }
        let faces = tri_sub.len();
        let mut corner_uv = vec![0f64; faces * 6];
        for c in 0..faces * 3 {
            let v = tris[c] as usize;
            corner_uv[c * 2] = mesh.uvs[v * 2] as f64;
            corner_uv[c * 2 + 1] = mesh.uvs[v * 2 + 1] as f64;
        }
        // the weld: each weld's first vertex stands in a cell twice weld_eps wide; a vertex looks in the cells its
        // reach overlaps for a weld whose first vertex is within reach, the lowest-numbered when there are two
        let p = &mesh.positions;
        let q = 1.0 / (2.0 * weld_eps);
        let mut cells: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
        let mut first: Vec<usize> = Vec::new();
        let mut weld = vec![0u32; v_count];
        for v in 0..v_count {
            let (x, y, z) = (p[v * 3] as f64, p[v * 3 + 1] as f64, p[v * 3 + 2] as f64);
            let mut id: i64 = -1;
            let range = |c: f64| ((c - weld_eps) * q).floor() as i64..=((c + weld_eps) * q).floor() as i64;
            for ix in range(x) {
                for iy in range(y) {
                    for iz in range(z) {
                        if let Some(list) = cells.get(&(ix, iy, iz)) {
                            for &w in list {
                                let r = first[w as usize] * 3;
                                if (id < 0 || (w as i64) < id)
                                    && (p[r] as f64 - x).abs() <= weld_eps
                                    && (p[r + 1] as f64 - y).abs() <= weld_eps
                                    && (p[r + 2] as f64 - z).abs() <= weld_eps
                                {
                                    id = w as i64;
                                }
                            }
                        }
                    }
                }
            }
            if id < 0 {
                id = first.len() as i64;
                first.push(v);
                let cell = ((x * q).floor() as i64, (y * q).floor() as i64, (z * q).floor() as i64);
                cells.entry(cell).or_default().push(id as u32);
            }
            weld[v] = id as u32;
        }
        let mut s = UvSession {
            positions: mesh.positions.clone(),
            normals: mesh.normals.clone(),
            tris,
            tri_sub,
            corner_uv,
            weld,
            welded: first.len(),
            faces,
            submeshes: mesh.submeshes.len(),
            seams: HashSet::new(),
            side_edge: vec![-1; faces * 3],
            edge_key_of: Vec::new(),
            edge_faces_of: Vec::new(),
            edge_number: HashMap::new(),
        };
        for f in 0..faces {
            for i in 0..3 {
                let a = s.weld[s.tris[f * 3 + i] as usize];
                let b = s.weld[s.tris[f * 3 + (i + 1) % 3] as usize];
                if a == b {
                    continue;
                }
                let k = edge_key(a, b);
                let e = match s.edge_number.get(&k) {
                    Some(&e) => e,
                    None => {
                        let e = s.edge_key_of.len();
                        s.edge_number.insert(k, e);
                        s.edge_key_of.push(k);
                        s.edge_faces_of.push(Vec::new());
                        e
                    }
                };
                s.edge_faces_of[e].push(f);
                s.side_edge[f * 3 + i] = e as i32;
            }
        }
        // the model's own seams: an edge whose faces disagree on its ends' UVs, or hold different materials
        for e in 0..s.edge_key_of.len() {
            let fs = &s.edge_faces_of[e];
            let (a, b) = s.edge_key_of[e];
            let seam = (1..fs.len()).any(|i| {
                s.tri_sub[fs[0]] != s.tri_sub[fs[i]]
                    || !same_uv_at(&s, fs[0], fs[i], a)
                    || !same_uv_at(&s, fs[0], fs[i], b)
            });
            if seam {
                s.seams.insert((a, b));
            }
        }
        s
    }

    fn pos(&self, v: u32) -> [f64; 3] {
        let v = v as usize * 3;
        [self.positions[v] as f64, self.positions[v + 1] as f64, self.positions[v + 2] as f64]
    }
    fn weld_of_corner(&self, c: usize) -> u32 {
        self.weld[self.tris[c] as usize]
    }
}

/// The corner of face `f` at welded vertex `w`.
pub fn corner_at(s: &UvSession, f: usize, w: u32) -> Option<usize> {
    (0..3).map(|i| f * 3 + i).find(|&c| s.weld_of_corner(c) == w)
}
fn same_uv(s: &UvSession, a: usize, b: usize) -> bool {
    (s.corner_uv[a * 2] - s.corner_uv[b * 2]).abs() < EPS_UV
        && (s.corner_uv[a * 2 + 1] - s.corner_uv[b * 2 + 1]).abs() < EPS_UV
}
fn same_uv_at(s: &UvSession, f: usize, g: usize, w: u32) -> bool {
    match (corner_at(s, f, w), corner_at(s, g, w)) {
        (Some(a), Some(b)) => same_uv(s, a, b),
        _ => false,
    }
}

/// Mark an edge a seam, or clear it; false where no edge joins the two.
pub fn set_seam(s: &mut UvSession, a: u32, b: u32, on: bool) -> bool {
    let k = edge_key(a, b);
    if !s.edge_number.contains_key(&k) {
        return false;
    }
    if on {
        s.seams.insert(k);
    } else {
        s.seams.remove(&k);
    }
    true
}

fn find(p: &mut [usize], mut x: usize) -> usize {
    while p[x] != x {
        p[x] = p[p[x]];
        x = p[x];
    }
    x
}
fn join(p: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(p, a), find(p, b));
    if ra != rb {
        p[rb] = ra;
    }
}
/// The groups of a union-find, in the order their first face stands.
fn groups_of(parent: &mut [usize], faces: impl Iterator<Item = usize>) -> Vec<Vec<usize>> {
    let mut at: HashMap<usize, usize> = HashMap::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for f in faces {
        let r = find(parent, f);
        match at.get(&r) {
            Some(&g) => out[g].push(f),
            None => {
                at.insert(r, out.len());
                out.push(vec![f]);
            }
        }
    }
    out
}
fn membership(s: &UvSession, within: Option<&[usize]>) -> Option<Vec<bool>> {
    within.map(|w| {
        let mut m = vec![false; s.faces];
        for &f in w {
            m[f] = true;
        }
        m
    })
}

/// The islands: the faces reached across edges that are not seams (within `within`, when given).
pub fn islands_of(s: &UvSession, within: Option<&[usize]>) -> Vec<Vec<usize>> {
    let ins = membership(s, within);
    let mut parent: Vec<usize> = (0..s.faces).collect();
    for (e, fs) in s.edge_faces_of.iter().enumerate() {
        if s.seams.contains(&s.edge_key_of[e]) {
            continue;
        }
        for i in 1..fs.len() {
            if let Some(m) = &ins {
                if !m[fs[0]] || !m[fs[i]] {
                    continue;
                }
            }
            join(&mut parent, fs[0], fs[i]);
        }
    }
    let ins_ref = &ins;
    groups_of(&mut parent, (0..s.faces).filter(|&f| ins_ref.as_ref().is_none_or(|m| m[f])))
}

/// The islands as the UVs hold them: also parted where two faces of one material disagree on an edge's UVs.
pub fn uv_islands_of(s: &UvSession, within: Option<&[usize]>) -> Vec<Vec<usize>> {
    let ins = membership(s, within);
    let inside = |f: usize| ins.as_ref().is_none_or(|m| m[f]);
    let mut parent: Vec<usize> = (0..s.faces).collect();
    for f in 0..s.faces {
        if !inside(f) {
            continue;
        }
        for k in 0..3 {
            let e = s.side_edge[f * 3 + k];
            if e < 0 || s.seams.contains(&s.edge_key_of[e as usize]) {
                continue;
            }
            let (ca, cb) = (f * 3 + k, f * 3 + (k + 1) % 3);
            for &g in &s.edge_faces_of[e as usize] {
                if g <= f || !inside(g) || s.tri_sub[g] != s.tri_sub[f] {
                    continue;
                }
                let ga = corner_at(s, g, s.weld_of_corner(ca));
                let gb = corner_at(s, g, s.weld_of_corner(cb));
                let agree = |c: usize, o: Option<usize>| o.is_some_and(|o| same_uv(s, c, o));
                if !agree(ca, ga) || !agree(cb, gb) {
                    continue;
                }
                join(&mut parent, f, g);
            }
        }
    }
    groups_of(&mut parent, (0..s.faces).filter(|&f| inside(f)))
}

/// The UV vertices of a set of faces, once (uvVertices): each face's island (-1 outside), each corner's UV vertex
/// (-1 outside), and each vertex's corners, `corners[start[v]..start[v + 1]]`.
#[derive(Debug, Clone, PartialEq)]
pub struct UvVertices {
    pub islands: Vec<Vec<usize>>,
    pub island_of: Vec<i32>,
    pub vert_of: Vec<i32>,
    pub start: Vec<usize>,
    pub corners: Vec<usize>,
}

pub fn uv_vertices(s: &UvSession, faces: Option<&[usize]>) -> UvVertices {
    let islands = uv_islands_of(s, faces);
    let mut island_of = vec![-1i32; s.faces];
    for (i, g) in islands.iter().enumerate() {
        for &f in g {
            island_of[f] = i as i32;
        }
    }
    let mut vert_of = vec![-1i32; s.faces * 3];
    let mut head = vec![-1i64; s.welded];
    let mut stamp = vec![-1i64; s.welded];
    let mut seed: Vec<usize> = Vec::new();
    let mut next: Vec<i64> = Vec::new();
    for (isl, g) in islands.iter().enumerate() {
        for &f in g {
            for k in 0..3 {
                let c = f * 3 + k;
                let w = s.weld_of_corner(c) as usize;
                if stamp[w] != isl as i64 {
                    stamp[w] = isl as i64;
                    head[w] = -1;
                }
                let mut v = head[w];
                while v >= 0 && !same_uv(s, seed[v as usize], c) {
                    v = next[v as usize];
                }
                if v < 0 {
                    v = seed.len() as i64;
                    seed.push(c);
                    next.push(head[w]);
                    head[w] = v;
                }
                vert_of[c] = v as i32;
            }
        }
    }
    let n = seed.len();
    let mut start = vec![0usize; n + 1];
    for &v in &vert_of {
        if v >= 0 {
            start[v as usize + 1] += 1;
        }
    }
    for v in 0..n {
        start[v + 1] += start[v];
    }
    let mut corners = vec![0usize; start[n]];
    let mut fill = start[..n].to_vec();
    for (c, &v) in vert_of.iter().enumerate() {
        if v >= 0 {
            corners[fill[v as usize]] = c;
            fill[v as usize] += 1;
        }
    }
    UvVertices { islands, island_of, vert_of, start, corners }
}

/// The corners of a set of faces.
pub fn corners_of(faces: &[usize]) -> Vec<usize> {
    faces.iter().flat_map(|&f| [f * 3, f * 3 + 1, f * 3 + 2]).collect()
}

/// Every corner sharing a UV vertex with corner `c`: the same welded vertex, in the same island (as the UVs hold it,
/// unless one is given), at the same UV.
pub fn uv_vertex_corners(s: &UvSession, c: usize, island: Option<&[usize]>) -> Vec<usize> {
    let w = s.weld_of_corner(c);
    let found;
    let faces = match island {
        Some(f) => f,
        None => {
            found = uv_islands_of(s, None).into_iter().find(|g| g.contains(&(c / 3))).unwrap_or_default();
            &found[..]
        }
    };
    faces.iter().filter_map(|&f| corner_at(s, f, w)).filter(|&k| same_uv(s, k, c)).collect()
}

/// The centre of a set of corners' UVs: the middle of their bounds.
pub fn uv_centre(s: &UvSession, corners: &[usize]) -> [f64; 2] {
    if corners.is_empty() {
        return [0.0, 0.0];
    }
    let [u0, v0, u1, v1] = uv_bounds(s, corners);
    [(u0 + u1) / 2.0, (v0 + v1) / 2.0]
}
/// The bounds of a set of corners' UVs: [u0, v0, u1, v1].
pub fn uv_bounds(s: &UvSession, corners: &[usize]) -> [f64; 4] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for &c in corners {
        let (u, v) = (s.corner_uv[c * 2], s.corner_uv[c * 2 + 1]);
        if u < b[0] {
            b[0] = u;
        }
        if u > b[2] {
            b[2] = u;
        }
        if v < b[1] {
            b[1] = v;
        }
        if v > b[3] {
            b[3] = v;
        }
    }
    b
}

/// A move, turn (degrees, counter-clockwise as the picture is seen) and size about a pivot (the selection's centre
/// when none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvTransform {
    pub mv: [f64; 2],
    pub turn: f64,
    pub scale: [f64; 2],
    pub pivot: Option<[f64; 2]>,
}

impl Default for UvTransform {
    fn default() -> Self {
        UvTransform { mv: [0.0, 0.0], turn: 0.0, scale: [1.0, 1.0], pivot: None }
    }
}

/// Move, turn and size a set of corners' UVs about the pivot, each corner once.
pub fn transform_corners(s: &mut UvSession, corners: &[usize], op: &UvTransform) {
    let p = op.pivot.unwrap_or_else(|| uv_centre(s, corners));
    let a = (op.turn * std::f64::consts::PI) / 180.0;
    let (cs, sn) = (libm::cos(a), libm::sin(a));
    let mut seen = HashSet::new();
    for &c in corners {
        if !seen.insert(c) {
            continue;
        }
        let u = (s.corner_uv[c * 2] - p[0]) * op.scale[0];
        let v = (s.corner_uv[c * 2 + 1] - p[1]) * op.scale[1];
        let ru = u * cs + v * sn;
        let rv = -u * sn + v * cs;
        s.corner_uv[c * 2] = p[0] + ru + op.mv[0];
        s.corner_uv[c * 2 + 1] = p[1] + rv + op.mv[1];
    }
}

// ── projections ──
type V3 = [f64; 3];
fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len3(a: V3) -> f64 {
    hypot(&a)
}
fn norm3(a: V3) -> V3 {
    let l = len3(a);
    if l > 0.0 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}
fn face_normal(s: &UvSession, f: usize) -> V3 {
    let a = s.pos(s.tris[f * 3]);
    let b = s.pos(s.tris[f * 3 + 1]);
    let c = s.pos(s.tris[f * 3 + 2]);
    cross3(sub3(b, a), sub3(c, a))
}

/// The picture's u and v on the plane square to `n`, seen from its front: u = n x up, v = n x u.
pub fn picture_axes(n: V3) -> [V3; 2] {
    let up = if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let u = norm3(cross3(n, up));
    let v = norm3(cross3(n, u));
    [u, v]
}
fn uv_signed(s: &UvSession, f: usize) -> f64 {
    let (a, u) = (f * 6, &s.corner_uv);
    (u[a + 2] - u[a]) * (u[a + 5] - u[a + 1]) - (u[a + 3] - u[a + 1]) * (u[a + 4] - u[a])
}
fn front_signed(s: &UvSession, f: usize) -> f64 {
    let n = norm3(face_normal(s, f));
    let [ua, va] = picture_axes(n);
    let p: Vec<[f64; 2]> = (0..3)
        .map(|k| {
            let p = s.pos(s.tris[f * 3 + k]);
            [dot3(p, ua), dot3(p, va)]
        })
        .collect();
    (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0])
}
/// Where most of the faces' area reads mirrored against each face seen from its front, u is turned over for them all.
fn keep_handedness(s: &mut UvSession, faces: &[usize]) {
    let mut agree = 0.0;
    for &f in faces {
        let fr = front_signed(s, f);
        agree += sign(uv_signed(s, f)) * fr.abs() * sign(fr);
    }
    if agree < 0.0 {
        for c in corners_of(faces) {
            s.corner_uv[c * 2] = -s.corner_uv[c * 2];
        }
    }
}

/// Planar projection along `normal`: a metre a unit of UV.
pub fn project_planar(s: &mut UvSession, faces: &[usize], normal: V3) {
    let [ua, va] = picture_axes(norm3(normal));
    for c in corners_of(faces) {
        let p = s.pos(s.tris[c]);
        s.corner_uv[c * 2] = dot3(p, ua);
        s.corner_uv[c * 2 + 1] = dot3(p, va);
    }
}
/// Box projection: each face planar along the axis its normal is nearest.
pub fn project_box(s: &mut UvSession, faces: &[usize]) {
    for &f in faces {
        let n = face_normal(s, f);
        let ax = [n[0].abs(), n[1].abs(), n[2].abs()];
        let i = if ax[0] >= ax[1] && ax[0] >= ax[2] {
            0
        } else if ax[1] >= ax[2] {
            1
        } else {
            2
        };
        let mut dir = [0.0; 3];
        let sg = sign(n[i]);
        dir[i] = if sg == 0.0 || sg.is_nan() { 1.0 } else { sg };
        let [ua, va] = picture_axes(dir);
        for k in 0..3 {
            let c = f * 3 + k;
            let p = s.pos(s.tris[c]);
            s.corner_uv[c * 2] = dot3(p, ua);
            s.corner_uv[c * 2 + 1] = dot3(p, va);
        }
    }
}

/// world/mat4.js wrapAngle: into (-pi, pi].
fn wrap_angle(a: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    let mut r = a % tau;
    if r > std::f64::consts::PI {
        r -= tau;
    }
    if r <= -std::f64::consts::PI {
        r += tau;
    }
    r
}

/// A face's three angles round an axis kept whole across the wrap; a corner on the axis takes the others' mean.
fn angles_round(ang: &mut [f64; 3], rho: [f64; 3], on_axis: f64) {
    let Some(rf) = (0..3).find(|&k| rho[k] > on_axis) else {
        return;
    };
    let (mut sum, mut off) = (0.0, 0.0);
    for k in 0..3 {
        if !(rho[k] > on_axis) {
            continue;
        }
        ang[k] = ang[rf] + wrap_angle(ang[k] - ang[rf]);
        sum += ang[k];
        off += 1.0;
    }
    for k in 0..3 {
        if !(rho[k] > on_axis) {
            ang[k] = sum / off;
        }
    }
}
const ON_AXIS: f64 = 1e-6;

/// Cylindrical projection about an axis through `centre`: u round it (a metre of arc at the mean radius), v along
/// it downward.
pub fn project_cylinder(s: &mut UvSession, faces: &[usize], axis: V3, centre: V3) {
    let a = norm3(axis);
    let [x, z] = picture_axes(a);
    let (mut r_sum, mut n) = (0.0, 0.0);
    for c in corners_of(faces) {
        let d = sub3(s.pos(s.tris[c]), centre);
        r_sum += hypot(&[dot3(d, x), dot3(d, z)]);
        n += 1.0;
    }
    let r = if n > 0.0 { r_sum / n } else { 1.0 };
    for &f in faces {
        let d3: [V3; 3] = std::array::from_fn(|k| sub3(s.pos(s.tris[f * 3 + k]), centre));
        let mut ang = d3.map(|d| libm::atan2(dot3(d, z), dot3(d, x)));
        angles_round(&mut ang, d3.map(|d| hypot(&[dot3(d, x), dot3(d, z)])), ON_AXIS * r);
        for k in 0..3 {
            let c = f * 3 + k;
            s.corner_uv[c * 2] = ang[k] * r;
            s.corner_uv[c * 2 + 1] = -dot3(d3[k], a);
        }
    }
    keep_handedness(s, faces);
}
/// Spherical projection about `centre`: longitude and latitude, a metre of arc at the mean radius.
pub fn project_sphere(s: &mut UvSession, faces: &[usize], centre: V3) {
    let (mut r_sum, mut n) = (0.0, 0.0);
    for c in corners_of(faces) {
        r_sum += len3(sub3(s.pos(s.tris[c]), centre));
        n += 1.0;
    }
    let r = if n > 0.0 { r_sum / n } else { 1.0 };
    for &f in faces {
        let d3: [V3; 3] = std::array::from_fn(|k| sub3(s.pos(s.tris[f * 3 + k]), centre));
        let mut lon = d3.map(|d| libm::atan2(d[2], d[0]));
        angles_round(&mut lon, d3.map(|d| hypot(&[d[0], d[2]])), ON_AXIS * r);
        for k in 0..3 {
            let c = f * 3 + k;
            let d = norm3(sub3(s.pos(s.tris[c]), centre));
            s.corner_uv[c * 2] = lon[k] * r;
            s.corner_uv[c * 2 + 1] = -libm::asin(d[1].clamp(-1.0, 1.0)) * r;
        }
    }
    keep_handedness(s, faces);
}

// ── the unwrap: least-squares conformal maps ──
const LIVE_AREA2: f64 = 1e-14;
/// A face is a triangle of the surface: three welded vertices and an area.
fn is_live(s: &UvSession, f: usize) -> bool {
    let a = s.weld_of_corner(f * 3);
    let b = s.weld_of_corner(f * 3 + 1);
    let c = s.weld_of_corner(f * 3 + 2);
    a != b && b != c && a != c && len3(face_normal(s, f)) > LIVE_AREA2
}

/// The conjugate-gradient fallback's bounds: at most `iterations` steps, to a relative residual of `tolerance`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnwrapOpts {
    pub iterations: usize,
    pub tolerance: f64,
}
impl Default for UnwrapOpts {
    fn default() -> Self {
        UnwrapOpts { iterations: 6000, tolerance: 1e-7 }
    }
}

/// Unwrap the islands of `faces` (seams cut them) by LSCM, each piece its triangles hold together laid alone, two
/// vertices pinned far apart, sized to its surface's area. A face of no area takes its welded neighbours' UVs.
/// Answers the pieces it laid.
pub fn unwrap_lscm(s: &mut UvSession, faces: &[usize], o: UnwrapOpts) -> Vec<Vec<usize>> {
    let mut local = vec![usize::MAX; s.faces];
    let mut laid = Vec::new();
    for isl in islands_of(s, Some(faces)) {
        laid.extend(unwrap_island(s, &isl, &mut local, o));
    }
    laid
}

fn unwrap_island(s: &mut UvSession, faces: &[usize], local: &mut [usize], o: UnwrapOpts) -> Vec<Vec<usize>> {
    let n = faces.len();
    for (i, &f) in faces.iter().enumerate() {
        local[f] = i;
    }
    let live: Vec<bool> = faces.iter().map(|&f| is_live(s, f)).collect();
    let mut cp: Vec<usize> = (0..n * 3).collect();
    let mut fp: Vec<usize> = (0..n).collect();
    let weld_of = |i: usize, k: usize| s.weld[s.tris[faces[i] * 3 + k] as usize];
    let join_at = |cp: &mut [usize], i: usize, j: usize, w: u32| {
        for a in 0..3 {
            if weld_of(i, a) == w {
                for b in 0..3 {
                    if weld_of(j, b) == w {
                        join(cp, i * 3 + a, j * 3 + b);
                    }
                }
            }
        }
    };
    let mut later: Vec<(usize, usize, u32, u32)> = Vec::new();
    for i in 0..n {
        for k in 0..3 {
            let e = s.side_edge[faces[i] * 3 + k];
            if e < 0 || s.seams.contains(&s.edge_key_of[e as usize]) {
                continue;
            }
            let (wa, wb) = (weld_of(i, k), weld_of(i, (k + 1) % 3));
            for &g in &s.edge_faces_of[e as usize] {
                let j = local[g];
                if j == usize::MAX || j <= i {
                    continue;
                }
                if live[i] && live[j] {
                    join(&mut fp, i, j);
                    join_at(&mut cp, i, j, wa);
                    join_at(&mut cp, i, j, wb);
                } else {
                    later.push((i, j, wa, wb));
                }
            }
        }
    }
    let mut vert = vec![usize::MAX; n * 3];
    for i in 0..n {
        if live[i] {
            for k in 0..3 {
                vert[i * 3 + k] = find(&mut cp, i * 3 + k);
            }
        }
    }
    for &(i, j, wa, wb) in &later {
        join_at(&mut cp, i, j, wa);
        join_at(&mut cp, i, j, wb);
    }
    let mut uv = vec![0f64; n * 6];
    let mut got = vec![usize::MAX; n * 3];
    let mut id_of = vec![usize::MAX; n * 3];
    let groups = groups_of(&mut fp, (0..n).filter(|&i| live[i]));
    let mut pieces: Vec<Vec<usize>> = Vec::new();
    for g in groups {
        lay_piece(s, faces, &g, &vert, &mut id_of, &mut uv, o);
        for &i in &g {
            for k in 0..3 {
                got[i * 3 + k] = pieces.len();
            }
        }
        pieces.push(g);
    }
    // a face of no area: each corner the UV of the first laid corner of its UV vertex, else the nearest laid corner of
    // its own face, until nothing more is reached
    let mut first_of = vec![usize::MAX; n * 3];
    for c in 0..n * 3 {
        if got[c] != usize::MAX {
            let r = find(&mut cp, c);
            if first_of[r] == usize::MAX {
                first_of[r] = c;
            }
        }
    }
    let mut more = true;
    while more {
        more = false;
        for i in 0..n {
            if live[i] {
                continue;
            }
            for k in 0..3 {
                let c = i * 3 + k;
                if got[c] != usize::MAX {
                    continue;
                }
                let r = find(&mut cp, c);
                let mut from = first_of[r];
                if from == usize::MAX {
                    let p = s.pos(s.tris[faces[i] * 3 + k]);
                    let mut best = f64::INFINITY;
                    for m in 0..3 {
                        if got[i * 3 + m] != usize::MAX {
                            let d = len3(sub3(s.pos(s.tris[faces[i] * 3 + m]), p));
                            if d < best {
                                best = d;
                                from = i * 3 + m;
                            }
                        }
                    }
                }
                if from == usize::MAX {
                    continue;
                }
                uv[c * 2] = uv[from * 2];
                uv[c * 2 + 1] = uv[from * 2 + 1];
                got[c] = got[from];
                if first_of[r] == usize::MAX {
                    first_of[r] = c;
                }
                more = true;
            }
        }
    }
    for i in 0..n {
        if !live[i] && got[i * 3] != usize::MAX {
            pieces[got[i * 3]].push(i);
        }
    }
    for c in 0..n * 3 {
        if got[c] != usize::MAX {
            let g = faces[c / 3] * 3 + c % 3;
            s.corner_uv[g * 2] = uv[c * 2];
            s.corner_uv[g * 2 + 1] = uv[c * 2 + 1];
        }
    }
    for &f in faces {
        local[f] = usize::MAX;
    }
    pieces.into_iter().map(|g| g.into_iter().map(|i| faces[i]).collect()).collect()
}

/// One piece laid: its live faces `g` (the island's numbers), their corners' UVs into `uv`.
fn lay_piece(
    s: &UvSession,
    faces: &[usize],
    g: &[usize],
    vert: &[usize],
    id_of: &mut [usize],
    uv: &mut [f64],
    o: UnwrapOpts,
) {
    let mut rep: Vec<usize> = Vec::new();
    for &i in g {
        for k in 0..3 {
            let r = vert[i * 3 + k];
            if id_of[r] == usize::MAX {
                id_of[r] = rep.len();
                rep.push(i * 3 + k);
            }
        }
    }
    let nv = rep.len();
    let pts: Vec<V3> = rep.iter().map(|&c| s.pos(s.tris[faces[c / 3] * 3 + c % 3])).collect();
    // the pins: the two vertices farthest apart
    let far = |from: usize| {
        let (mut best, mut bd) = (0usize, -1.0f64);
        for (i, p) in pts.iter().enumerate() {
            let d = hypot(&[p[0] - pts[from][0], p[1] - pts[from][1], p[2] - pts[from][2]]);
            if d > bd {
                bd = d;
                best = i;
            }
        }
        (best, bd)
    };
    let (p0, _) = far(0);
    let (p1, dist) = far(p0);
    let mut pinned: HashMap<usize, [f64; 2]> = HashMap::new();
    pinned.insert(p0, [0.0, 0.0]);
    pinned.insert(p1, [if dist != 0.0 && !dist.is_nan() { dist } else { 1.0 }, 0.0]);
    let mut free_idx = vec![usize::MAX; nv];
    let mut nf = 0usize;
    for (i, slot) in free_idx.iter_mut().enumerate() {
        if !pinned.contains_key(&i) {
            *slot = nf;
            nf += 1;
        }
    }
    // each triangle's row of the map, m_j = W_j / sqrt(2A)
    let nt = g.len();
    let mut tv = vec![0usize; nt * 3];
    let mut mr = vec![0f64; nt * 3];
    let mut mz = vec![0f64; nt * 3];
    let mut area3 = 0.0;
    for (t, &gi) in g.iter().enumerate() {
        let f = faces[gi];
        let a = s.pos(s.tris[f * 3]);
        let e1 = sub3(s.pos(s.tris[f * 3 + 1]), a);
        let e2 = sub3(s.pos(s.tris[f * 3 + 2]), a);
        let nn = cross3(e1, e2);
        let area2 = len3(nn);
        area3 += area2 / 2.0;
        let xa = norm3(e1);
        let ya = norm3(cross3(norm3(nn), xa));
        let q = [[0.0, 0.0], [len3(e1), 0.0], [dot3(e2, xa), dot3(e2, ya)]];
        let d = area2.sqrt();
        for j in 0..3 {
            tv[t * 3 + j] = id_of[vert[gi * 3 + j]];
            mr[t * 3 + j] = (q[(j + 2) % 3][0] - q[(j + 1) % 3][0]) / d;
            mz[t * 3 + j] = (q[(j + 2) % 3][1] - q[(j + 1) % 3][1]) / d;
        }
    }
    // the elimination order: a nested dissection of the free vertices
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); nf];
    let mut fpts = vec![[0.0; 3]; nf];
    for v in 0..nv {
        if free_idx[v] != usize::MAX {
            fpts[free_idx[v]] = pts[v];
        }
    }
    for t in 0..nt {
        for a in 0..3 {
            let fa = free_idx[tv[t * 3 + a]];
            if fa == usize::MAX {
                continue;
            }
            for b in 0..3 {
                let fb = free_idx[tv[t * 3 + b]];
                if b != a && fb != usize::MAX {
                    nb[fa].push(fb);
                }
            }
        }
    }
    let mut rank = vec![0usize; nf];
    for (r, v) in order_by_dissection(&fpts, &nb, 48).into_iter().enumerate() {
        rank[v] = r;
    }
    // the normal equations, triangle by triangle: H(a, b) += conj(m_a) m_b, the pins' part to the right-hand side
    let (mut ii, mut jj, mut vr, mut vz) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut br = vec![0f64; nf];
    let mut bz = vec![0f64; nf];
    for t in 0..nt {
        let (mut cr, mut cz) = (0.0, 0.0);
        for j in 0..3 {
            if let Some(pin) = pinned.get(&tv[t * 3 + j]) {
                let (ar, az) = (mr[t * 3 + j], mz[t * 3 + j]);
                cr -= ar * pin[0] - az * pin[1];
                cz -= ar * pin[1] + az * pin[0];
            }
        }
        for a in 0..3 {
            let fa = free_idx[tv[t * 3 + a]];
            if fa == usize::MAX {
                continue;
            }
            let (ra, ar, az) = (rank[fa], mr[t * 3 + a], mz[t * 3 + a]);
            br[ra] += ar * cr + az * cz;
            bz[ra] += ar * cz - az * cr;
            for b in a..3 {
                let fb = free_idx[tv[t * 3 + b]];
                if fb == usize::MAX {
                    continue;
                }
                let (rb, qr, qz) = (rank[fb], mr[t * 3 + b], mz[t * 3 + b]);
                let re = ar * qr + az * qz;
                let im = ar * qz - az * qr;
                if ra <= rb {
                    ii.push(ra);
                    jj.push(rb);
                    vz.push(im);
                } else {
                    ii.push(rb);
                    jj.push(ra);
                    vz.push(-im);
                }
                vr.push(re);
            }
        }
    }
    let h = upper_csc(nf, &ii, &jj, &vr, Some(&vz));
    let (zr, zz) = match cholesky(nf, &h) {
        Some(l) => solve_cholesky(&l, &br, Some(&bz)),
        None => {
            // a start from a planar projection along the piece's mean normal
            let mut mn = [0.0; 3];
            for &i in g {
                let fnn = face_normal(s, faces[i]);
                mn = [mn[0] + fnn[0], mn[1] + fnn[1], mn[2] + fnn[2]];
            }
            let [ua, va] = picture_axes(norm3(if len3(mn) > 0.0 { mn } else { [0.0, 1.0, 0.0] }));
            let mut zr = vec![0f64; nf];
            let mut zz = vec![0f64; nf];
            for v in 0..nv {
                if free_idx[v] == usize::MAX {
                    continue;
                }
                let d = sub3(pts[v], pts[p0]);
                zr[rank[free_idx[v]]] = dot3(d, ua);
                zz[rank[free_idx[v]]] = dot3(d, va);
            }
            pcg_hermitian(nf, &h, &br, &bz, &mut zr, &mut zz, o);
            (zr, zz)
        }
    };
    let mut u = vec![0f64; nv * 2];
    for v in 0..nv {
        if let Some(pin) = pinned.get(&v) {
            u[v * 2] = pin[0];
            u[v * 2 + 1] = pin[1];
        } else {
            let r = rank[free_idx[v]];
            u[v * 2] = zr[r];
            u[v * 2 + 1] = zz[r];
        }
    }
    // sized to its surface: about its first pin until its UV area is its surface's
    let mut area_uv = 0.0;
    for t in 0..nt {
        let (a, b, c) = (tv[t * 3] * 2, tv[t * 3 + 1] * 2, tv[t * 3 + 2] * 2);
        area_uv += ((u[b] - u[a]) * (u[c + 1] - u[a + 1]) - (u[b + 1] - u[a + 1]) * (u[c] - u[a])).abs() / 2.0;
    }
    if area_uv > 0.0 {
        let k = (area3 / area_uv).sqrt();
        for x in u.iter_mut() {
            *x *= k;
        }
    }
    for &i in g {
        for k in 0..3 {
            let c = i * 3 + k;
            let v = id_of[vert[c]];
            uv[c * 2] = u[v * 2];
            uv[c * 2 + 1] = u[v * 2 + 1];
        }
    }
}

/// H z = b by conjugate gradients from `z`, preconditioned by H's diagonal: the fallback where the factor fails.
fn pcg_hermitian(n: usize, h: &Csc, br: &[f64], bz: &[f64], xr: &mut [f64], xz: &mut [f64], o: UnwrapOpts) {
    let mut diag = vec![0f64; n];
    for j in 0..n {
        for p in h.ap[j]..h.ap[j + 1] {
            if h.ai[p] == j {
                diag[j] += h.ar[p];
            }
        }
    }
    for d in diag.iter_mut() {
        *d = if *d > 0.0 { 1.0 / *d } else { 1.0 };
    }
    let mul = |vr: &[f64], vz: &[f64], yr: &mut [f64], yz: &mut [f64]| {
        yr.fill(0.0);
        yz.fill(0.0);
        for j in 0..n {
            for p in h.ap[j]..h.ap[j + 1] {
                let (i, hr, hz) = (h.ai[p], h.ar[p], h.az[p]);
                yr[i] += hr * vr[j] - hz * vz[j];
                yz[i] += hr * vz[j] + hz * vr[j];
                if i != j {
                    yr[j] += hr * vr[i] + hz * vz[i];
                    yz[j] += hr * vz[i] - hz * vr[i];
                }
            }
        }
    };
    let (mut rr, mut rz, mut zr, mut zz) = (vec![0f64; n], vec![0f64; n], vec![0f64; n], vec![0f64; n]);
    let (mut pr, mut pz, mut qr, mut qz) = (vec![0f64; n], vec![0f64; n], vec![0f64; n], vec![0f64; n]);
    mul(xr, xz, &mut qr, &mut qz);
    let (mut bb, mut rho) = (0.0, 0.0);
    for i in 0..n {
        rr[i] = br[i] - qr[i];
        rz[i] = bz[i] - qz[i];
        zr[i] = rr[i] * diag[i];
        zz[i] = rz[i] * diag[i];
        pr[i] = zr[i];
        pz[i] = zz[i];
        bb += br[i] * br[i] + bz[i] * bz[i];
        rho += rr[i] * zr[i] + rz[i] * zz[i];
    }
    let stop = o.tolerance * o.tolerance * f64::max(bb, 1e-30);
    for _ in 0..o.iterations {
        let res: f64 = (0..n).map(|i| rr[i] * rr[i] + rz[i] * rz[i]).fold(0.0, |a, b| a + b);
        if res <= stop {
            break;
        }
        mul(&pr, &pz, &mut qr, &mut qz);
        let p_ap: f64 = (0..n).map(|i| pr[i] * qr[i] + pz[i] * qz[i]).fold(0.0, |a, b| a + b);
        if !(p_ap > 0.0) {
            break;
        }
        let alpha = rho / p_ap;
        let mut rho2 = 0.0;
        for i in 0..n {
            xr[i] += alpha * pr[i];
            xz[i] += alpha * pz[i];
            rr[i] -= alpha * qr[i];
            rz[i] -= alpha * qz[i];
            zr[i] = rr[i] * diag[i];
            zz[i] = rz[i] * diag[i];
            rho2 += rr[i] * zr[i] + rz[i] * zz[i];
        }
        let beta = rho2 / rho;
        rho = rho2;
        for i in 0..n {
            pr[i] = zr[i] + beta * pr[i];
            pz[i] = zz[i] + beta * pz[i];
        }
    }
}

// ── packing and density ──
/// The convex hull of 2D points (Andrew's monotone chain), counter-clockwise.
pub fn hull2(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p = pts.to_vec();
    p.sort_by(|a, b| {
        let d = a[0] - b[0];
        let d = if d != 0.0 && !d.is_nan() { d } else { a[1] - b[1] };
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    if p.len() < 3 {
        return p;
    }
    let cr = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut lo: Vec<[f64; 2]> = Vec::new();
    let mut up: Vec<[f64; 2]> = Vec::new();
    for &q in &p {
        while lo.len() >= 2 && cr(lo[lo.len() - 2], lo[lo.len() - 1], q) <= 0.0 {
            lo.pop();
        }
        lo.push(q);
    }
    for &q in p.iter().rev() {
        while up.len() >= 2 && cr(up[up.len() - 2], up[up.len() - 1], q) <= 0.0 {
            up.pop();
        }
        up.push(q);
    }
    lo.pop();
    up.pop();
    lo.extend(up);
    lo
}

/// The turn (degrees, transform_corners' sense) that lays a point set in its smallest axis-aligned box, lying down
/// preferred on a tie.
pub fn min_area_turn(pts: &[[f64; 2]]) -> f64 {
    let h = hull2(pts);
    let (mut best, mut best_area) = (0.0f64, f64::INFINITY);
    let mut try_angle = |a: f64| {
        let (cs, sn) = (libm::cos(a), libm::sin(a));
        let (mut u0, mut v0, mut u1, mut v1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for &[u, v] in &h {
            let ru = u * cs + v * sn;
            let rv = -u * sn + v * cs;
            u0 = js_min(u0, ru);
            u1 = js_max(u1, ru);
            v0 = js_min(v0, rv);
            v1 = js_max(v1, rv);
        }
        let mut area = (u1 - u0) * (v1 - v0);
        if v1 - v0 > u1 - u0 {
            area *= 1.0 + 1e-9;
        }
        if area < best_area * (1.0 - 1e-12) {
            best_area = area;
            best = a;
        }
    };
    try_angle(0.0);
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        try_angle(libm::atan2(b[1] - a[1], b[0] - a[0]));
    }
    (best * 180.0) / std::f64::consts::PI
}
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Pack islands into the unit square: each turned to its smallest box (when `rotate`), all scaled alike, shelved
/// tallest first, `margin` round each, the largest scale that fits. Answers the scale; 0 when nothing fits, and then
/// nothing has moved.
pub fn pack_islands(s: &mut UvSession, islands: &[Vec<usize>], margin: f64, rotate: bool) -> f64 {
    struct Item {
        corners: Vec<usize>,
        at: Vec<f64>,
        b: [f64; 4],
        w: f64,
        h: f64,
    }
    let mut items: Vec<Item> = Vec::new();
    for faces in islands {
        if faces.is_empty() {
            continue;
        }
        let mut seen = HashSet::new();
        let corners: Vec<usize> = corners_of(faces).into_iter().filter(|c| seen.insert(*c)).collect();
        let turn = if rotate {
            let pts: Vec<[f64; 2]> = corners.iter().map(|&c| [s.corner_uv[c * 2], s.corner_uv[c * 2 + 1]]).collect();
            min_area_turn(&pts)
        } else {
            0.0
        };
        let a = (turn * std::f64::consts::PI) / 180.0;
        let (cs, sn) = (libm::cos(a), libm::sin(a));
        let mut at = vec![0f64; corners.len() * 2];
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for (i, &c) in corners.iter().enumerate() {
            let (u, v) = (s.corner_uv[c * 2], s.corner_uv[c * 2 + 1]);
            let ru = u * cs + v * sn;
            let rv = -u * sn + v * cs;
            at[i * 2] = ru;
            at[i * 2 + 1] = rv;
            if ru < b[0] {
                b[0] = ru;
            }
            if ru > b[2] {
                b[2] = ru;
            }
            if rv < b[1] {
                b[1] = rv;
            }
            if rv > b[3] {
                b[3] = rv;
            }
        }
        items.push(Item { corners, at, b, w: b[2] - b[0], h: b[3] - b[1] });
    }
    if items.is_empty() {
        return 0.0;
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        let d = items[b].h - items[a].h;
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let fits = |k: f64| -> Option<Vec<[f64; 2]>> {
        let (mut x, mut y, mut row_h) = (margin, margin, 0.0f64);
        let mut at = vec![[0.0; 2]; items.len()];
        for &i in &order {
            let w = items[i].w * k + margin;
            let h = items[i].h * k + margin;
            if x + w > 1.0 + 1e-12 {
                x = margin;
                y += row_h;
                row_h = 0.0;
            }
            if x + w > 1.0 + 1e-12 || y + h > 1.0 + 1e-12 {
                return None;
            }
            at[i] = [x, y];
            x += w;
            row_h = js_max(row_h, h);
        }
        Some(at)
    };
    let total = items.iter().fold(0.0, |a, it| a + js_max(it.w * it.h, 1e-12));
    let mut hi = 1.0 / total.sqrt();
    let mut lo = 0.0;
    let mut place = fits(hi);
    if place.is_some() {
        lo = hi;
    } else {
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            match fits(mid) {
                Some(at) => {
                    lo = mid;
                    place = Some(at);
                }
                None => hi = mid,
            }
        }
    }
    let Some(place) = place else {
        return 0.0;
    };
    for (i, it) in items.iter().enumerate() {
        let [x, y] = place[i];
        for (j, &c) in it.corners.iter().enumerate() {
            s.corner_uv[c * 2] = x + (it.at[j * 2] - it.b[0]) * lo;
            s.corner_uv[c * 2 + 1] = y + (it.at[j * 2 + 1] - it.b[1]) * lo;
        }
    }
    lo
}

/// A set of faces' texel density: the picture's pixels a metre over them (`w` x `h` the picture), area-weighted.
pub fn texel_density(s: &UvSession, faces: &[usize], w: f64, h: f64) -> f64 {
    let (mut uv_a, mut area) = (0.0, 0.0);
    for &f in faces {
        area += len3(face_normal(s, f)) / 2.0;
        let p = |k: usize| [s.corner_uv[k * 2] * w, s.corner_uv[k * 2 + 1] * h];
        let (a, b, c) = (p(f * 3), p(f * 3 + 1), p(f * 3 + 2));
        uv_a += ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0;
    }
    if area > 0.0 {
        (uv_a / area).sqrt()
    } else {
        0.0
    }
}
/// Size each island about its own centre so its texel density is `target`.
pub fn set_texel_density(s: &mut UvSession, islands: &[Vec<usize>], target: f64, w: f64, h: f64) {
    for faces in islands {
        let d = texel_density(s, faces, w, h);
        if !(d > 0.0) {
            continue;
        }
        let k = target / d;
        transform_corners(s, &corners_of(faces), &UvTransform { scale: [k, k], ..Default::default() });
    }
}

/// The session as a POI mesh again: a vertex for each distinct (vertex, UV) a corner holds, in the submeshes' order.
pub fn mesh_from_session(s: &UvSession) -> PoiMesh {
    let mut key_of: HashMap<(u32, i64, i64), u32> = HashMap::new();
    let (mut pos, mut nor, mut uv) = (Vec::new(), Vec::new(), Vec::new());
    let mut by_sub: Vec<Vec<usize>> = vec![Vec::new(); s.submeshes];
    for f in 0..s.faces {
        by_sub[s.tri_sub[f] as usize].push(f);
    }
    let mut indices = Vec::new();
    let mut submeshes = Vec::new();
    for faces in &by_sub {
        let start = indices.len();
        for &f in faces {
            for k in 0..3 {
                let c = f * 3 + k;
                let v = s.tris[c];
                let (u, w) = (s.corner_uv[c * 2], s.corner_uv[c * 2 + 1]);
                let key = (v, round(u * 1e6) as i64, round(w * 1e6) as i64);
                let id = *key_of.entry(key).or_insert_with(|| {
                    let id = (pos.len() / 3) as u32;
                    let vi = v as usize * 3;
                    pos.extend_from_slice(&s.positions[vi..vi + 3]);
                    nor.extend_from_slice(&s.normals[vi..vi + 3]);
                    uv.push(u as f32);
                    uv.push(w as f32);
                    id
                });
                indices.push(id);
            }
        }
        submeshes.push(Submesh { start, count: indices.len() - start });
    }
    PoiMesh { positions: pos, normals: nor, uvs: uv, indices, submeshes }
}
