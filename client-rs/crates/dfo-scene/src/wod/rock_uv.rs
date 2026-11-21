//! A stretched World of Daggerfall piece keeps its pebble's texel density (`src/world/worldOfDaggerfall/wodRockUv.js`).
//! The mod's Rocks and Mountains layouts scale ARCH3D's pebbles by hundreds on an axis, and the model's own UVs ride
//! the scale; a piece stretched past the threshold gets new UVs instead, each of its planes unfolded isometrically
//! along the texture's own rows, a rock pebble's held to no finer than a repeat per 8 m.

use std::collections::HashMap;

use crate::mesh::{js_hypot, ModelMesh};

/// A piece stretched by this much or more on any axis takes the unfolded UVs.
pub const WOD_ROCK_STRETCH_MIN: f64 = 4.0;
/// ARCH3D's pebbles the mod builds its rock from: unfolded from any real stretch.
pub const WOD_ROCK_MODELS: [u32; 12] =
    [60610, 60711, 60712, 60713, 60714, 60715, 60716, 60717, 60718, 60719, 60720, 41719];
pub const WOD_ROCK_PEBBLE_MIN: f64 = 1.05;
/// A rock pebble's face tiles no finer than one repeat per 8 m.
pub const WOD_ROCK_MAX_REPEATS_PER_M: f64 = 1.0 / 8.0;

type V = [f64; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V) -> f64 {
    js_hypot(&a)
}
fn scaled(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// The longest column of a column-major matrix's upper 3x3: the piece's largest |scale|, whatever its rotation.
pub fn piece_stretch(m: &[f64; 16]) -> f64 {
    js_hypot(&m[0..3]).max(js_hypot(&m[4..7])).max(js_hypot(&m[8..11]))
}

struct Plane {
    n: V,
    d: f64,
    tris: Vec<usize>,
}

/// The UVs a WoD piece is drawn with: None (the model's own) below the stretch threshold, else the model with each
/// plane unfolded (a vertex two planes share is copied for the second). `matrix` is the piece's column-major
/// T * R * S; `model_id` its ARCH3D model.
pub fn wod_rock_uvs(cpu: &ModelMesh, matrix: &[f64; 16], model_id: Option<u32>) -> Option<ModelMesh> {
    let rock = model_id.is_some_and(|id| WOD_ROCK_MODELS.contains(&id));
    let min_stretch = if rock { WOD_ROCK_PEBBLE_MIN } else { WOD_ROCK_STRETCH_MIN };
    // a float32 matrix holds a scale of 4 as 3.9999998
    let s = piece_stretch(matrix) + 1e-4;
    if cpu.uvs.is_empty() || cpu.indices.is_empty() || s.is_nan() || s < min_stretch {
        return None;
    }
    let p = &cpu.positions;
    let uv = |k: usize| cpu.uvs[k] as f64;
    let ix = &cpu.indices;
    let n_v = p.len() / 3;
    let n_t = ix.len() / 3;
    let cap = if rock { WOD_ROCK_MAX_REPEATS_PER_M } else { f64::INFINITY };
    let pos = |v: usize| -> V { [p[v * 3] as f64, p[v * 3 + 1] as f64, p[v * 3 + 2] as f64] };
    let m = matrix;
    let lin = |d: V| -> V {
        [
            m[0] * d[0] + m[4] * d[1] + m[8] * d[2],
            m[1] * d[0] + m[5] * d[1] + m[9] * d[2],
            m[2] * d[0] + m[6] * d[1] + m[10] * d[2],
        ]
    };

    // the patches: triangles joined through a shared vertex
    let mut parent: Vec<usize> = (0..n_v).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for t in 0..n_t {
        let a = find(&mut parent, ix[t * 3] as usize);
        let b = find(&mut parent, ix[t * 3 + 1] as usize);
        let c = find(&mut parent, ix[t * 3 + 2] as usize);
        parent[b] = a;
        let rc = find(&mut parent, c);
        parent[rc] = a;
    }
    // the model's size, for the plane test's tolerance
    let ext = p.iter().fold(0f64, |e, &v| e.max((v as f64).abs()));
    let tol = ext.max(1e-6) * 1e-4;

    // the planes: within a patch, the triangles of one normal and one offset
    let mut planes: Vec<Plane> = Vec::new();
    let mut by_root: HashMap<usize, Vec<usize>> = HashMap::new();
    for t in 0..n_t {
        let pa = pos(ix[t * 3] as usize);
        let n0 = cross(sub(pos(ix[t * 3 + 1] as usize), pa), sub(pos(ix[t * 3 + 2] as usize), pa));
        let l = len(n0);
        let root = find(&mut parent, ix[t * 3] as usize);
        let list = by_root.entry(root).or_default();
        let g = if l > 0.0 {
            let n = scaled(n0, 1.0 / l);
            let d = dot(n, pa);
            let hit = list
                .iter()
                .copied()
                .find(|&k| dot(planes[k].n, n) > 1.0 - 1e-4 && (dot(planes[k].n, pa) - planes[k].d).abs() <= tol);
            hit.unwrap_or_else(|| {
                planes.push(Plane { n, d, tris: Vec::new() });
                list.push(planes.len() - 1);
                planes.len() - 1
            })
        } else if let Some(&first) = list.first() {
            first // a sliver draws nothing: it rides its patch's first plane
        } else {
            planes.push(Plane { n: [0.0; 3], d: 0.0, tris: Vec::new() });
            list.push(planes.len() - 1);
            planes.len() - 1
        };
        planes[g].tris.push(t);
    }

    // each plane's unfolding
    let (mut out_p, mut out_n, mut out_uv) = (Vec::<f32>::new(), Vec::<f32>::new(), Vec::<f32>::new());
    let mut uvs = cpu.uvs.clone();
    let mut indices: Option<Vec<u32>> = None;
    let mut owner: Vec<Option<usize>> = vec![None; n_v];
    let mut copy_of: HashMap<(usize, usize), usize> = HashMap::new();
    let mut next = n_v;
    for (g, plane) in planes.iter().enumerate() {
        let tris = &plane.tris;
        // the reference triangle: the largest one whose UVs span the plane
        let (mut reference, mut best) = (None, 0f64);
        for &t in tris {
            let (a, b, c) = (ix[t * 3] as usize, ix[t * 3 + 1] as usize, ix[t * 3 + 2] as usize);
            let area = len(cross(sub(pos(b), pos(a)), sub(pos(c), pos(a))));
            let det = (uv(b * 2) - uv(a * 2)) * (uv(c * 2 + 1) - uv(a * 2 + 1))
                - (uv(c * 2) - uv(a * 2)) * (uv(b * 2 + 1) - uv(a * 2 + 1));
            if area > best && det.abs() > 1e-12 {
                best = area;
                reference = Some(t);
            }
        }
        // the map: (ux, uy, vx, vy, u0, v0, pa, t1, b1), or None: the plane keeps its own UVs
        let mut map = None;
        if let Some(t) = reference {
            let (a, b, c) = (ix[t * 3] as usize, ix[t * 3 + 1] as usize, ix[t * 3 + 2] as usize);
            let pa = pos(a);
            let e1 = sub(pos(b), pa);
            let e2 = sub(pos(c), pa);
            // the frame along the texture's own rows (dP/du), not along e1
            let dt = (uv(b * 2) - uv(a * 2)) * (uv(c * 2 + 1) - uv(a * 2 + 1))
                - (uv(c * 2) - uv(a * 2)) * (uv(b * 2 + 1) - uv(a * 2 + 1));
            let rows =
                sub(scaled(e1, (uv(c * 2 + 1) - uv(a * 2 + 1)) / dt), scaled(e2, (uv(b * 2 + 1) - uv(a * 2 + 1)) / dt));
            let n0 = cross(e1, e2);
            let t0 = scaled(rows, 1.0 / len(rows));
            let b0 = cross(scaled(n0, 1.0 / len(n0)), t0);
            let (x1, y1, x2, y2) = (dot(e1, t0), dot(e1, b0), dot(e2, t0), dot(e2, b0));
            let (du1, dv1) = (uv(b * 2) - uv(a * 2), uv(b * 2 + 1) - uv(a * 2 + 1));
            let (du2, dv2) = (uv(c * 2) - uv(a * 2), uv(c * 2 + 1) - uv(a * 2 + 1));
            let k = x1 * y2 - x2 * y1;
            // the same frame on the scaled plane, along the image of the same rows
            let f1 = lin(rows);
            let m1 = cross(lin(e1), lin(e2));
            let (lf, lm) = (len(f1), len(m1));
            if k != 0.0 && lf > 0.0 && lm > 0.0 && (lf * lm).is_finite() {
                let (mut ux, mut uy) = ((du1 * y2 - du2 * y1) / k, (du2 * x1 - du1 * x2) / k);
                let (mut vx, mut vy) = ((dv1 * y2 - dv2 * y1) / k, (dv2 * x1 - dv1 * x2) / k);
                if cap < f64::INFINITY {
                    // the map's finest direction (its larger singular value) held to the cap
                    let s1 = ux * ux + uy * uy + vx * vx + vy * vy;
                    let s2 = (libm::pow(ux * ux + uy * uy - vx * vx - vy * vy, 2.0)
                        + 4.0 * libm::pow(ux * vx + uy * vy, 2.0))
                    .sqrt();
                    let fine = ((s1 + s2) / 2.0).sqrt();
                    if fine > cap {
                        let q = cap / fine;
                        ux *= q;
                        uy *= q;
                        vx *= q;
                        vy *= q;
                    }
                }
                let t1 = scaled(f1, 1.0 / lf);
                let b1 = cross(scaled(m1, 1.0 / lm), t1);
                map = Some((ux, uy, vx, vy, uv(a * 2), uv(a * 2 + 1), pa, t1, b1));
            }
        }
        // the plane's vertices: its own, or a copy where another plane holds one
        let mut verts: Vec<(usize, usize)> = Vec::new();
        for &t in tris {
            for j in 0..3 {
                let v = ix[t * 3 + j] as usize;
                match owner[v] {
                    None => {
                        owner[v] = Some(g);
                        verts.push((v, v));
                        continue;
                    }
                    Some(o) if o == g => continue,
                    _ => {}
                }
                let w = *copy_of.entry((g, v)).or_insert_with(|| {
                    let w = next;
                    next += 1;
                    out_p.extend_from_slice(&p[v * 3..v * 3 + 3]);
                    if cpu.normals.is_empty() {
                        out_n.extend([0.0; 3]);
                    } else {
                        out_n.extend_from_slice(&cpu.normals[v * 3..v * 3 + 3]);
                    }
                    out_uv.extend_from_slice(&cpu.uvs[v * 2..v * 2 + 2]);
                    verts.push((v, w));
                    w
                });
                indices.get_or_insert_with(|| ix.clone())[t * 3 + j] = w as u32;
            }
        }
        let Some((ux, uy, vx, vy, u0, v0, pa, t1, b1)) = map else { continue };
        // the new UVs, shifted by whole repeats to start near zero
        let got: Vec<(f64, f64)> = verts
            .iter()
            .map(|&(v, _)| {
                let d = lin(sub(pos(v), pa));
                let (x, y) = (dot(d, t1), dot(d, b1));
                (u0 + ux * x + uy * y, v0 + vx * x + vy * y)
            })
            .collect();
        let (mut min_u, mut min_v) = (f64::INFINITY, f64::INFINITY);
        for &(u, v) in &got {
            if u < min_u {
                min_u = u;
            }
            if v < min_v {
                min_v = v;
            }
        }
        let (su, sv) = (min_u.floor(), min_v.floor());
        for (&(_, w), &(u, v)) in verts.iter().zip(&got) {
            let (u, v) = ((u - su) as f32, (v - sv) as f32);
            if w < n_v {
                uvs[w * 2] = u;
                uvs[w * 2 + 1] = v;
            } else {
                out_uv[(w - n_v) * 2] = u;
                out_uv[(w - n_v) * 2 + 1] = v;
            }
        }
    }

    let mut model = ModelMesh { uvs, ..cpu.clone() };
    if next == n_v {
        return Some(model);
    }
    model.positions.extend(out_p);
    if !cpu.normals.is_empty() {
        model.normals.extend(out_n);
    }
    model.uvs.extend(out_uv);
    if let Some(ix) = indices {
        model.indices = ix;
    }
    Some(model)
}
