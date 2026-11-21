//! A carving at her stem (src/scenes/comeSailAway/shipFigurehead.js): where a figurehead stands on each hull. Her stem is
//! read by rays cast aft along her middle into her planking; the carving is fitted under what stands over her stem (her
//! bowsprit, a chaser): it crosses nothing solid of hers, and only its root leans on her planking. A rope's faces are no
//! obstacle. The highest place that fits wins, the largest size first; one mount a hull serves every carving.
//! The carvings' meshes are dfo-scene's `ships::figurehead`; which carving she wears is her Fleet record's.

use std::sync::OnceLock;

use dfo_scene::ships::figurehead::{carving_model, CARVING_BOX, CARVING_IDS};

use super::boats::{figure_size_of, mount_matrix};

/// The sizes tried, largest first, and how far down her stem a carving may stand (of its size, under her stem's head).
pub const FIGURE_SIZES: [f64; 6] = [1.0, 0.9, 0.8, 0.7, 0.6, 0.5];
pub const FIGURE_DROP: f64 = 1.4;
/// The leans tried after its own (radians, + further forward).
pub const FIGURE_LEANS: [f64; 4] = [0.0, 0.14, -0.14, 0.28];
/// A carving's root: its faces nearer her stem than this (its frame's z) may lean on her planking.
pub const FIGURE_ROOT_Z: f64 = 0.2;
/// The lowest a carving may reach over the water (metres).
pub const FIGURE_WATER: f64 = 0.3;
/// Her stem is in her bows: a hit this share of her length aft of her bow's end is no stem.
pub const STEM_SHARE: f64 = 0.3;
/// A face narrower than this (twice its area over its longest edge) is a rope's or a pole's.
pub const ROPE_M: f64 = 0.08;
/// A carving not drawn for this many of the pool's draws gives its mesh back.
pub const FIGURE_IDLE_DRAWS: u32 = 1800;
/// The rays read her stem a hair to starboard of her middle line.
const STEM_X: f64 = 1e-3;

/// A mesh as positions (x, y, z a vertex) and triangle indices.
pub type MeshRef<'a> = (&'a [f32], &'a [u32]);

/// A hull's build as the fit reads it: her bow's and stern's z, her deck's height and her top's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullBuild {
    pub bow_z: f64,
    pub aft_z: f64,
    pub deck: f64,
    pub top: f64,
}

/// The mount on a hull: the carving stood at `at` (her mesh's frame), leant `lean`, `size` its unit, and its matrix.
#[derive(Clone, Debug, PartialEq)]
pub struct Mount {
    pub at: [f64; 3],
    pub lean: f64,
    pub size: f64,
    pub matrix: [f32; 16],
    pub stem: (f64, f64),
}

/// Where segment P..Q crosses the triangle at `t[j..j + 9]`, as its share of the way (0..1), or -1.
#[allow(clippy::too_many_arguments)]
fn crossing(px: f64, py: f64, pz: f64, qx: f64, qy: f64, qz: f64, t: &[f64], j: usize) -> f64 {
    let (ax, ay, az) = (t[j], t[j + 1], t[j + 2]);
    let (e1x, e1y, e1z) = (t[j + 3] - ax, t[j + 4] - ay, t[j + 5] - az);
    let (e2x, e2y, e2z) = (t[j + 6] - ax, t[j + 7] - ay, t[j + 8] - az);
    let (dx, dy, dz) = (qx - px, qy - py, qz - pz);
    let (hx, hy, hz) = (dy * e2z - dz * e2y, dz * e2x - dx * e2z, dx * e2y - dy * e2x);
    let det = e1x * hx + e1y * hy + e1z * hz;
    if det.abs() < 1e-14 {
        return -1.0;
    }
    let f = 1.0 / det;
    let (sx, sy, sz) = (px - ax, py - ay, pz - az);
    let u = f * (sx * hx + sy * hy + sz * hz);
    if !(0.0..=1.0).contains(&u) {
        return -1.0;
    }
    let (cx, cy, cz) = (sy * e1z - sz * e1y, sz * e1x - sx * e1z, sx * e1y - sy * e1x);
    let v = f * (dx * cx + dy * cy + dz * cz);
    if v < 0.0 || u + v > 1.0 {
        return -1.0;
    }
    let t = f * (e2x * cx + e2y * cy + e2z * cz);
    if (0.0..=1.0).contains(&t) {
        t
    } else {
        -1.0
    }
}

/// Whether the triangles at `a[i..]` and `b[j..]` cross: an edge of either through the other.
fn triangles_cross(a: &[f64], i: usize, b: &[f64], j: usize) -> bool {
    for (p, pi, q, qi) in [(a, i, b, j), (b, j, a, i)] {
        for k in 0..3 {
            let (s, e) = (pi + k * 3, pi + ((k + 1) % 3) * 3);
            if crossing(p[s], p[s + 1], p[s + 2], p[e], p[e + 1], p[e + 2], q, qi) >= 0.0 {
                return true;
            }
        }
    }
    false
}

/// Every triangle of `meshes` as nine numbers.
fn flat_triangles(meshes: &[MeshRef]) -> Vec<f64> {
    let mut out = Vec::new();
    for (p, idx) in meshes {
        for &i in idx.iter() {
            let j = i as usize * 3;
            out.extend([p[j] as f64, p[j + 1] as f64, p[j + 2] as f64]);
        }
    }
    out
}

/// Each triangle's box `[x0, y0, z0, x1, y1, z1]`.
fn boxes_of(t: &[f64]) -> Vec<f64> {
    let mut b = Vec::with_capacity(t.len() / 9 * 6);
    for tri in t.chunks_exact(9) {
        let lo: [f64; 3] = std::array::from_fn(|k| tri[k].min(tri[3 + k]).min(tri[6 + k]));
        let hi: [f64; 3] = std::array::from_fn(|k| tri[k].max(tri[3 + k]).max(tri[6 + k]));
        b.extend(lo);
        b.extend(hi);
    }
    b
}

fn hyp3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

/// A sliver - a rope's or a pole's face: twice its area over its longest edge under [`ROPE_M`].
fn sliver(t: &[f64], i: usize) -> bool {
    let (ux, uy, uz) = (t[i + 3] - t[i], t[i + 4] - t[i + 1], t[i + 5] - t[i + 2]);
    let (vx, vy, vz) = (t[i + 6] - t[i], t[i + 7] - t[i + 1], t[i + 8] - t[i + 2]);
    let area2 = hyp3(uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let edge = hyp3(ux, uy, uz).max(hyp3(vx, vy, vz)).max(hyp3(vx - ux, vy - uy, vz - uz));
    edge > 0.0 && area2 / edge < ROPE_M
}

/// Her stem on her planking (`stemOf`): its face's z at a height, read by rays cast aft along her middle.
pub struct Stem {
    tris: Vec<f64>,
    from: f64,
    aft_most: f64,
    pub y_head: f64,
    pub z_head: f64,
}

impl Stem {
    /// Her stem's z at height `y`, or None where no stem is.
    pub fn z_at(&self, y: f64) -> Option<f64> {
        z_at(&self.tris, self.from, self.aft_most, y)
    }
}

fn z_at(t: &[f64], from: f64, aft_most: f64, y: f64) -> Option<f64> {
    let mut best = -1.0;
    for j in (0..t.len()).step_by(9) {
        let c = crossing(STEM_X, y, from, STEM_X, y, aft_most, t, j);
        if c >= 0.0 && (best < 0.0 || c < best) {
            best = c;
        }
    }
    (best >= 0.0).then_some(from + (aft_most - from) * best)
}

/// Her stem on planking mesh `m` (`stemOf`), or None for a bow the rays never meet.
pub fn stem_of(m: MeshRef, build: &HullBuild) -> Option<Stem> {
    let tris = flat_triangles(&[m]);
    let from = build.bow_z + 10.0;
    let aft_most = build.bow_z - STEM_SHARE * (build.bow_z - build.aft_z);
    let top = build.deck.max(build.top) + 2.0;
    let dy = (top / 240.0).max(0.02);
    let (mut head, mut miss) = (None, None);
    let mut y = 0.15;
    while y <= top {
        if z_at(&tris, from, aft_most, y).is_some() {
            head = Some(y);
        } else if head.is_some() {
            miss = Some(y);
            break;
        }
        y += dy;
    }
    let mut head = head?;
    if let Some(mut miss) = miss {
        for _ in 0..8 {
            let mid = (head + miss) / 2.0;
            if z_at(&tris, from, aft_most, mid).is_some() {
                head = mid;
            } else {
                miss = mid;
            }
        }
    }
    let z_head = z_at(&tris, from, aft_most, head)?;
    Some(Stem { tris, from, aft_most, y_head: head, z_head })
}

/// Every carving's triangles in one grid over CARVING_BOX, and which are roots.
struct Union {
    t: Vec<f64>,
    b: Vec<f64>,
    root: Vec<bool>,
    cells: std::collections::HashMap<i64, Vec<usize>>,
}

const GRID: f64 = 0.08;
const CELL_OFF: i64 = 32;

fn cell_key(x: i64, y: i64, z: i64) -> i64 {
    ((x + CELL_OFF) * 64 + (y + CELL_OFF)) * 64 + (z + CELL_OFF)
}

fn g(v: f64) -> i64 {
    (v / GRID).floor() as i64
}

fn carving_union() -> &'static Union {
    static U: OnceLock<Union> = OnceLock::new();
    U.get_or_init(|| {
        let models: Vec<_> = CARVING_IDS.iter().filter_map(|id| carving_model(id)).collect();
        let refs: Vec<MeshRef> = models.iter().map(|m| (&m.mesh.positions[..], &m.mesh.indices[..])).collect();
        let t = flat_triangles(&refs);
        let b = boxes_of(&t);
        let n = t.len() / 9;
        let mut cells: std::collections::HashMap<i64, Vec<usize>> = std::collections::HashMap::new();
        let mut root = vec![false; n];
        for i in 0..n {
            root[i] = b[i * 6 + 2] < FIGURE_ROOT_Z;
            for x in g(b[i * 6])..=g(b[i * 6 + 3]) {
                for y in g(b[i * 6 + 1])..=g(b[i * 6 + 4]) {
                    for z in g(b[i * 6 + 2])..=g(b[i * 6 + 5]) {
                        cells.entry(cell_key(x, y, z)).or_default().push(i);
                    }
                }
            }
        }
        Union { t, b, root, cells }
    })
}

/// Whether the triangle `l` (the carving's frame) crosses a carving's; `planking`: only one past its root.
fn crosses_carving(l: &[f64; 9], planking: bool, seen: &mut Vec<u32>, mark: &mut u32) -> bool {
    let u = carving_union();
    let bx = CARVING_BOX;
    let lo: [f64; 3] = std::array::from_fn(|k| l[k].min(l[3 + k]).min(l[6 + k]));
    let hi: [f64; 3] = std::array::from_fn(|k| l[k].max(l[3 + k]).max(l[6 + k]));
    if hi[0] < bx[0] || lo[0] > bx[3] || hi[1] < bx[1] || lo[1] > bx[4] || hi[2] < bx[2] || lo[2] > bx[5] {
        return false;
    }
    if seen.len() != u.root.len() {
        *seen = vec![0; u.root.len()];
    }
    *mark += 1;
    for x in g(lo[0])..=g(hi[0]) {
        for y in g(lo[1])..=g(hi[1]) {
            for z in g(lo[2])..=g(hi[2]) {
                for &i in u.cells.get(&cell_key(x, y, z)).map_or(&[][..], |v| &v[..]) {
                    if seen[i] == *mark || (planking && u.root[i]) {
                        continue;
                    }
                    seen[i] = *mark;
                    let b = &u.b[i * 6..i * 6 + 6];
                    if b[0] > hi[0] || b[3] < lo[0] || b[1] > hi[1] || b[4] < lo[1] || b[2] > hi[2] || b[5] < lo[2] {
                        continue;
                    }
                    if triangles_cross(l, 0, &u.t, i * 9) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The mount on a hull (`fitCarving`): her surface meshes, which of them is her planking (src/scenes/comeSailAway/shipPlaque.js plankingOf's
/// answer, the caller's), and her build. None where no carving fits her stem (none is drawn there).
pub fn fit_carving(surface: &[MeshRef], planking: usize, build: &HullBuild) -> Option<Mount> {
    let stem = stem_of(*surface.get(planking)?, build)?;
    let full = figure_size_of(build.bow_z, build.aft_z);
    let reach = full * 1.6;
    let region = [
        -reach,
        stem.y_head - (FIGURE_DROP + 0.6) * full,
        stem.z_head - reach,
        reach,
        stem.y_head + reach,
        stem.z_head + reach * 1.2,
    ];
    let near = |t: Vec<f64>, ropes: bool| {
        let b = boxes_of(&t);
        let mut keep = Vec::new();
        for (i, bb) in (0..t.len()).step_by(9).zip(b.chunks_exact(6)) {
            if bb[3] < region[0]
                || bb[0] > region[3]
                || bb[4] < region[1]
                || bb[1] > region[4]
                || bb[5] < region[2]
                || bb[2] > region[5]
            {
                continue;
            }
            if !ropes || !sliver(&t, i) {
                keep.extend_from_slice(&t[i..i + 9]);
            }
        }
        let kb = boxes_of(&keep);
        (keep, kb)
    };
    let others: Vec<MeshRef> = surface.iter().enumerate().filter(|(i, _)| *i != planking).map(|(_, m)| *m).collect();
    let others = near(flat_triangles(&others), true);
    let planks = near(flat_triangles(&[surface[planking]]), false);
    let bx = CARVING_BOX;
    let (mut seen, mut mark) = (Vec::new(), 0u32);
    let mut fits = |at: [f64; 3], lean: f64, s: f64| {
        let (c, n) = (lean.cos(), lean.sin());
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for x in [bx[0], bx[3]] {
            for y in [bx[1], bx[4]] {
                for z in [bx[2], bx[5]] {
                    let p = [at[0] + s * x, at[1] + s * (y * c - z * n), at[2] + s * (y * n + z * c)];
                    for k in 0..3 {
                        lo[k] = lo[k].min(p[k]);
                        hi[k] = hi[k].max(p[k]);
                    }
                }
            }
        }
        if lo[1] < FIGURE_WATER {
            return false;
        }
        for (pl, (t, b)) in [(false, &others), (true, &planks)] {
            for (i, bb) in (0..t.len()).step_by(9).zip(b.chunks_exact(6)) {
                if bb[3] < lo[0] || bb[0] > hi[0] || bb[4] < lo[1] || bb[1] > hi[1] || bb[5] < lo[2] || bb[2] > hi[2] {
                    continue;
                }
                let mut l = [0.0; 9];
                for k in (0..9).step_by(3) {
                    let (dx, dy, dz) = (t[i + k] - at[0], t[i + k + 1] - at[1], t[i + k + 2] - at[2]);
                    l[k] = dx / s;
                    l[k + 1] = (dy * c + dz * n) / s;
                    l[k + 2] = (-dy * n + dz * c) / s;
                }
                if crosses_carving(&l, pl, &mut seen, &mut mark) {
                    return false;
                }
            }
        }
        true
    };
    for k in FIGURE_SIZES {
        let s = full * k;
        for lean in FIGURE_LEANS {
            let mut y = stem.y_head - 0.04 * s;
            while y >= stem.y_head - FIGURE_DROP * s {
                if let Some(z) = stem.z_at(y) {
                    let at = [0.0, y, z];
                    if fits(at, lean, s) {
                        return Some(Mount {
                            at,
                            lean,
                            size: s,
                            matrix: mount_matrix(at, lean, s),
                            stem: (stem.y_head, stem.z_head),
                        });
                    }
                }
                y -= 0.04 * s;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wedge bow: two sides from (+-1, y, 0) to (0, y, 10), 0..4 m high.
    fn wedge() -> (Vec<f32>, Vec<u32>) {
        let p = vec![
            1.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 4.0, 10.0, 1.0, 4.0, 0.0, //
            -1.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 4.0, 10.0, -1.0, 4.0, 0.0,
        ];
        (p, vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6])
    }

    const BUILD: HullBuild = HullBuild { bow_z: 10.0, aft_z: -10.0, deck: 3.0, top: 3.0 };

    #[test]
    fn her_stem_is_read_off_her_planking() {
        let (p, i) = wedge();
        let s = stem_of((&p, &i), &BUILD).unwrap();
        // the wedge's sides meet at z = 10; a hair to starboard the face stands a hundredth aft
        // stemOf from Node on the same wedge
        assert_eq!(s.z_head, 9.99);
        assert_eq!(s.y_head, 3.9999348958333445);
        assert_eq!(s.z_at(5.0), None);
        let up = HullBuild { bow_z: 10.0, aft_z: 9.0, deck: 3.0, top: 3.0 };
        assert!(stem_of((&p, &[]), &up).is_none());
    }

    #[test]
    fn a_carving_fits_her_bare_stem() {
        let (p, i) = wedge();
        let m = fit_carving(&[(&p, &i)], 0, &BUILD).unwrap();
        assert_eq!(m.size, 1.0);
        assert_eq!(m.lean, 0.0);
        // fitCarving from Node on the same wedge: the full size, upright, a step under her stem's head
        assert_eq!(m.at, [0.0, 3.9599348958333445, 9.99]);
    }
}
