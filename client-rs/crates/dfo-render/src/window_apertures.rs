//! Port of src/render/windowApertures.js: a mesh's glass, tile by tile - what windowLight.js lights the street and the
//! floor through, measured once at a mesh's upload. Pure arithmetic on a mesh's arrays.
//!
//! Departure: the JS is a generator that yields between units of work (so a city's batch spreads over frames); this
//! runs one sub-mesh at once (windowAperturesOf), the caller choosing the thread.

use std::collections::HashMap;

use dfo_js::{imul, round};

/// An aperture's record: tile x, tile y, the tile's origin in the mesh's frame, the metres a whole tile of u and of v
/// spans, the surface's normal and the share of the tile the mesh covers (u0, v0, u1, v1).
pub const WL_REC: usize = 18;
/// The records are kept in cells of APERTURE_CELL metres by their centre: centre, radius, first record, count.
pub const APERTURE_CELL: f64 = 24.0;
pub const APERTURE_CELL_REC: usize = 6;
/// A share of a tile under this in u or v is a sliver and no window.
pub const APERTURE_MIN_COVER: f64 = 0.02;
/// Two records of one tile whose frames agree this closely (metres) are one window.
pub const APERTURE_MERGE: f64 = 0.02;

/// V8's Math.hypot (scaled by the largest, Kahan-summed squares).
fn hypot(values: &[f64]) -> f64 {
    let mut max = 0f64;
    let mut nan = false;
    for &v in values {
        if v.is_nan() {
            nan = true;
        } else if v.abs() > max {
            max = v.abs();
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0f64, 0f64);
    for &v in values {
        let n = v.abs() / max;
        let s = n * n - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * max
}

/// A polygon (flat [u, v, ...]) clipped to one side of an axis line.
fn clip_poly(poly: &[f64], axis: usize, at: f64, keep_greater: bool) -> Vec<f64> {
    let mut out = Vec::new();
    let n = poly.len() / 2;
    for i in 0..n {
        let (a0, a1) = (poly[i * 2], poly[i * 2 + 1]);
        let j = (i + 1) % n;
        let (b0, b1) = (poly[j * 2], poly[j * 2 + 1]);
        let (av, bv) = if axis == 1 { (a1, b1) } else { (a0, b0) };
        let ain = if keep_greater { av >= at } else { av <= at };
        let bin = if keep_greater { bv >= at } else { bv <= at };
        if ain {
            out.extend([a0, a1]);
        }
        if ain != bin {
            let t = (at - av) / (bv - av);
            out.extend([a0 + (b0 - a0) * t, a1 + (b1 - a1) * t]);
        }
    }
    out
}

struct Group {
    q: [i32; 12],
    o: [f64; 3],
    pu: [f64; 3],
    pv: [f64; 3],
    n: [f64; 3],
    tris: Vec<f64>,
}

/// An insertion-ordered map (the JS's Map iteration order).
struct Ordered<K, V> {
    at: HashMap<K, usize>,
    items: Vec<V>,
}

impl<K: std::hash::Hash + Eq, V> Ordered<K, V> {
    fn new() -> Self {
        Ordered { at: HashMap::new(), items: Vec::new() }
    }
    fn entry(&mut self, k: K, make: impl FnOnce() -> V) -> &mut V {
        let i = *self.at.entry(k).or_insert_with(|| {
            self.items.push(make());
            self.items.len() - 1
        });
        &mut self.items[i]
    }
}

fn bucket_key(x: f64, y: f64, z: f64) -> (i64, i64, i64) {
    (x as i64, y as i64, z as i64)
}

/// windowAperturesOf: one sub-mesh's apertures (`start`, `count` its indices): `(recs, cells)`, WL_REC and
/// APERTURE_CELL_REC floats each.
pub fn window_apertures_of(
    p: &[f32],
    n: &[f32],
    uv: &[f32],
    idx: &[u32],
    start: usize,
    count: usize,
) -> (Vec<f32>, Vec<f32>) {
    let (pp, nn, tt) = (|i: usize| p[i] as f64, |i: usize| n[i] as f64, |i: usize| uv[i] as f64);
    let mut groups: Ordered<i32, Vec<Group>> = Ordered::new();
    let mut k = start;
    while k + 2 < start + count {
        let (i0, i1, i2) = (idx[k] as usize, idx[k + 1] as usize, idx[k + 2] as usize);
        k += 3;
        let (u0, v0) = (tt(i0 * 2), tt(i0 * 2 + 1));
        let (du1, dv1) = (tt(i1 * 2) - u0, tt(i1 * 2 + 1) - v0);
        let (du2, dv2) = (tt(i2 * 2) - u0, tt(i2 * 2 + 1) - v0);
        let det = du1 * dv2 - du2 * dv1;
        if !(det.abs() > 1e-9) {
            continue;
        }
        let (ax, ay, az) = (pp(i1 * 3) - pp(i0 * 3), pp(i1 * 3 + 1) - pp(i0 * 3 + 1), pp(i1 * 3 + 2) - pp(i0 * 3 + 2));
        let (bx, by, bz) = (pp(i2 * 3) - pp(i0 * 3), pp(i2 * 3 + 1) - pp(i0 * 3 + 1), pp(i2 * 3 + 2) - pp(i0 * 3 + 2));
        if !(hypot(&[ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]) > 1e-8) {
            continue; // no area: no plane to light through
        }
        let (mut nx, mut ny, mut nz) = (nn(i0 * 3), nn(i0 * 3 + 1), nn(i0 * 3 + 2));
        let nl = hypot(&[nx, ny, nz]);
        if !(nl > 0.0) {
            continue;
        }
        nx /= nl;
        ny /= nl;
        nz /= nl;
        let pu = [(ax * dv2 - bx * dv1) / det, (ay * dv2 - by * dv1) / det, (az * dv2 - bz * dv1) / det];
        let pv = [(bx * du1 - ax * du2) / det, (by * du1 - ay * du2) / det, (bz * du1 - az * du2) / det];
        let o = [
            pp(i0 * 3) - pu[0] * u0 - pv[0] * v0,
            pp(i0 * 3 + 1) - pu[1] * u0 - pv[1] * v0,
            pp(i0 * 3 + 2) - pu[2] * u0 - pv[2] * v0,
        ];
        let r = |v: f64| dfo_js::to_int32(round(v));
        let q = [
            r(o[0] * 256.0),
            r(o[1] * 256.0),
            r(o[2] * 256.0),
            r(pu[0] * 256.0),
            r(pu[1] * 256.0),
            r(pu[2] * 256.0),
            r(pv[0] * 256.0),
            r(pv[1] * 256.0),
            r(pv[2] * 256.0),
            r(nx * 64.0),
            r(ny * 64.0),
            r(nz * 64.0),
        ];
        let mut h: i32 = 0x2545f491;
        for &c in &q {
            h = imul((h ^ c) as f64, 0x9e3779b1u32 as f64) ^ ((h as u32) >> 15) as i32;
        }
        let bucket = groups.entry(h, Vec::new);
        let gi = match bucket.iter().position(|b| b.q == q) {
            Some(i) => i,
            None => {
                bucket.push(Group { q, o, pu, pv, n: [nx, ny, nz], tris: Vec::new() });
                bucket.len() - 1
            }
        };
        bucket[gi].tris.extend([u0, v0, u0 + du1, v0 + dv1, u0 + du2, v0 + dv2]);
    }
    // each group's tiles: the share of each the group's triangles cover
    let mut raw: Vec<f32> = Vec::new();
    for bucket in &groups.items {
        for g in bucket {
            let t = &g.tris;
            let (mut umin, mut umax, mut vmin, mut vmax) =
                (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            for c in (0..t.len()).step_by(2) {
                umin = umin.min(t[c]);
                umax = umax.max(t[c]);
                vmin = vmin.min(t[c + 1]);
                vmax = vmax.max(t[c + 1]);
            }
            let (iu0, iu1) = ((umin + 1e-6).floor(), (umax - 1e-6).ceil());
            let (iv0, iv1) = ((vmin + 1e-6).floor(), (vmax - 1e-6).ceil());
            if (iu1 - iu0) * (iv1 - iv0) > 4096.0 {
                continue; // a picture tiled past reason is no window
            }
            let mut iu = iu0;
            while iu < iu1 {
                let mut iv = iv0;
                while iv < iv1 {
                    let (mut a0, mut b0, mut a1, mut b1) =
                        (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for tri in t.chunks(6) {
                        let mut poly = clip_poly(tri, 0, iu, true);
                        if !poly.is_empty() {
                            poly = clip_poly(&poly, 0, iu + 1.0, false);
                        }
                        if !poly.is_empty() {
                            poly = clip_poly(&poly, 1, iv, true);
                        }
                        if !poly.is_empty() {
                            poly = clip_poly(&poly, 1, iv + 1.0, false);
                        }
                        for c in (0..poly.len()).step_by(2) {
                            a0 = a0.min(poly[c] - iu);
                            a1 = a1.max(poly[c] - iu);
                            b0 = b0.min(poly[c + 1] - iv);
                            b1 = b1.max(poly[c + 1] - iv);
                        }
                    }
                    let (a0, b0, a1, b1) = (a0.max(0.0), b0.max(0.0), a1.min(1.0), b1.min(1.0));
                    if a1 - a0 >= APERTURE_MIN_COVER && b1 - b0 >= APERTURE_MIN_COVER {
                        let mut rec = [0f32; WL_REC];
                        rec[0] = iu as f32;
                        rec[1] = iv as f32;
                        for c in 0..3 {
                            rec[2 + c] = (g.o[c] + g.pu[c] * iu + g.pv[c] * iv) as f32;
                            rec[5 + c] = g.pu[c] as f32;
                            rec[8 + c] = g.pv[c] as f32;
                            rec[11 + c] = g.n[c] as f32;
                        }
                        rec[14] = a0 as f32;
                        rec[15] = b0 as f32;
                        rec[16] = a1 as f32;
                        rec[17] = b1 as f32;
                        raw.extend(rec);
                    }
                    iv += 1.0;
                }
                iu += 1.0;
            }
        }
    }
    // one tile's records that are one window, merged; then filed by cell
    let r = &mut raw;
    let n_rec = r.len() / WL_REC;
    let mut keep = vec![true; n_rec];
    let mut by_place: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    let near = |r: &[f32], a: usize, b: usize| -> bool {
        if r[a] != r[b] || r[a + 1] != r[b + 1] {
            return false; // one tile
        }
        if (2..11).any(|c| ((r[a + c] as f64) - (r[b + c] as f64)).abs() > APERTURE_MERGE) {
            return false; // one frame
        }
        let f = |c: usize| r[a + c] as f64 * r[b + c] as f64;
        f(11) + f(12) + f(13) > 0.999 // one face
    };
    const BK: f64 = 0.5;
    for i in 0..n_rec {
        let a = i * WL_REC;
        let (ox, oy, oz) = (r[a + 2] as f64, r[a + 3] as f64, r[a + 4] as f64);
        let mut into: Option<usize> = None;
        let span = |v: f64| ((v - APERTURE_MERGE) / BK).floor() as i64..=((v + APERTURE_MERGE) / BK).floor() as i64;
        'find: for bx in span(ox) {
            for by in span(oy) {
                for bz in span(oz) {
                    if let Some(list) = by_place.get(&(bx, by, bz)) {
                        if let Some(&j) = list.iter().find(|&&j| near(r, a, j * WL_REC)) {
                            into = Some(j * WL_REC);
                            break 'find;
                        }
                    }
                }
            }
        }
        let Some(into) = into else {
            by_place.entry(bucket_key((ox / BK).floor(), (oy / BK).floor(), (oz / BK).floor())).or_default().push(i);
            continue;
        };
        keep[i] = false;
        r[into + 14] = r[into + 14].min(r[a + 14]);
        r[into + 15] = r[into + 15].min(r[a + 15]);
        r[into + 16] = r[into + 16].max(r[a + 16]);
        r[into + 17] = r[into + 17].max(r[a + 17]);
    }
    let mut ctr = vec![0f64; 3 * n_rec];
    let mut cell_of: Ordered<(i64, i64, i64), Vec<usize>> = Ordered::new();
    let mut kept = 0;
    for i in 0..n_rec {
        if !keep[i] {
            continue;
        }
        let a = i * WL_REC;
        let cu = r[a + 14] as f64 + r[a + 16] as f64;
        let cv = r[a + 15] as f64 + r[a + 17] as f64;
        for c in 0..3 {
            ctr[3 * i + c] = r[a + 2 + c] as f64 + 0.5 * (r[a + 5 + c] as f64 * cu + r[a + 8 + c] as f64 * cv);
        }
        let key = bucket_key(
            (ctr[3 * i] / APERTURE_CELL).floor(),
            (ctr[3 * i + 1] / APERTURE_CELL).floor(),
            (ctr[3 * i + 2] / APERTURE_CELL).floor(),
        );
        cell_of.entry(key, Vec::new).push(i);
        kept += 1;
    }
    let mut recs = vec![0f32; kept * WL_REC];
    let mut cells = vec![0f32; cell_of.items.len() * APERTURE_CELL_REC];
    let mut w = 0;
    for (ci, list) in cell_of.items.iter().enumerate() {
        let (first, cnt) = (w, list.len());
        let nf = cnt as f64;
        let (mut cx, mut cy, mut cz, mut rad) = (0f64, 0f64, 0f64, 0f64);
        for &i in list {
            cx += ctr[3 * i] / nf;
            cy += ctr[3 * i + 1] / nf;
            cz += ctr[3 * i + 2] / nf;
        }
        for &i in list {
            rad = rad.max(hypot(&[ctr[3 * i] - cx, ctr[3 * i + 1] - cy, ctr[3 * i + 2] - cz]));
            recs[w * WL_REC..(w + 1) * WL_REC].copy_from_slice(&r[i * WL_REC..(i + 1) * WL_REC]);
            w += 1;
        }
        let o = ci * APERTURE_CELL_REC;
        cells[o..o + APERTURE_CELL_REC].copy_from_slice(&[
            cx as f32,
            cy as f32,
            cz as f32,
            rad as f32,
            first as f32,
            cnt as f32,
        ]);
    }
    (recs, cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quad_tiled_twice_is_two_windows() {
        // a wall 4 m wide, 2 m tall, its picture tiled twice across: two tiles, its two triangles one window each
        let p = [0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 4.0, 2.0, 0.0, 0.0, 2.0, 0.0];
        let n = [0.0, 0.0, 1.0f32].repeat(4);
        let uv = [0.0, 0.0, 2.0, 0.0, 2.0, 1.0, 0.0, 1.0];
        let (recs, cells) = window_apertures_of(&p, &n, &uv, &[0, 1, 2, 0, 2, 3], 0, 6);
        assert_eq!(recs.len(), 2 * WL_REC);
        assert_eq!(cells.len(), APERTURE_CELL_REC);
        assert_eq!(&recs[14..18], &[0.0, 0.0, 1.0, 1.0]);
    }
}
