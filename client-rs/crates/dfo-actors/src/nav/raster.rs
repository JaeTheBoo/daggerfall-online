//! `src/ai/triRaster.js`: a triangle soup turned into the boxes the navmesh bake stamps. One box per (cell, merged
//! y-range), the cell's footprint, its top walkable only when the triangle that forms it is within the agent's slope.

use super::mesh::{Collider, AGENT};
use crate::shared::jsmath;

/// `FLAT_EPS`: a flat range's box bottom sits this far under its top, so a level floor on a voxel boundary still
/// quantises to one voxel.
pub const FLAT_EPS: f64 = 1e-4;

/// A triangle footprint wider than this many cells is skipped. The JS walks it cell by cell and stalls (or, for an
/// infinite corner, never ends); no real level holds one.
const MAX_TRI_CELLS: f64 = 1_048_576.0;

fn corner(positions: &[f64], idx: u32) -> [f64; 3] {
    let i = idx as usize * 3;
    let at = |k: usize| positions.get(i + k).copied().unwrap_or(f64::NAN);
    [at(0), at(1), at(2)]
}

/// `readTri`: the triangle's corners and its normal's |y| over its length, or -1 for a zero-area (or NaN) one.
fn read_tri(positions: &[f64], indices: &[u32], t: usize) -> ([f64; 3], [f64; 3], [f64; 3], f64) {
    let (a, b, c) =
        (corner(positions, indices[t]), corner(positions, indices[t + 1]), corner(positions, indices[t + 2]));
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let nl = jsmath::hypot3(nx, ny, nz);
    // JS `nl ? ... : -1`: zero and NaN are both falsy
    let cos = if nl != 0.0 && !nl.is_nan() { ny.abs() / nl } else { -1.0 };
    (a, b, c, cos)
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    jsmath::min(jsmath::min(a, b), c)
}
fn max3(a: f64, b: f64, c: f64) -> f64 {
    jsmath::max(jsmath::max(a, b), c)
}

#[derive(Clone, Copy)]
struct Range {
    y0: f64,
    y1: f64,
    walk: bool,
}

/// `trianglesToColliders(positions, indices, { cs, maxSlope })`: xyz triples (world space) and triangle indices in,
/// the boxes `build_nav` stamps out, in the JS's order (cells in first-touch order, ranges bottom up).
pub fn triangles_to_colliders(positions: &[f64], indices: &[u32], cs: f64, max_slope: f64) -> Vec<Collider> {
    let cos_max = 1.0 / jsmath::sqrt(1.0 + max_slope * max_slope);
    let mut keys: Vec<(i64, i64)> = Vec::new();
    let mut lists: Vec<Vec<Range>> = Vec::new();
    let mut at: std::collections::HashMap<(i64, i64), usize> = std::collections::HashMap::new();
    let mut t = 0;
    while t + 2 < indices.len() {
        let (a, b, c, cos_n) = read_tri(positions, indices, t);
        t += 3;
        if cos_n < 0.0 {
            continue;
        }
        let walk = cos_n >= cos_max;
        let ix0 = jsmath::floor(min3(a[0], b[0], c[0]) / cs);
        let ix1 = jsmath::floor(max3(a[0], b[0], c[0]) / cs);
        let iz0 = jsmath::floor(min3(a[2], b[2], c[2]) / cs);
        let iz1 = jsmath::floor(max3(a[2], b[2], c[2]) / cs);
        if !(ix0.is_finite() && ix1.is_finite() && iz0.is_finite() && iz1.is_finite()) {
            continue;
        }
        if (ix1 - ix0 + 1.0) * (iz1 - iz0 + 1.0) > MAX_TRI_CELLS {
            continue;
        }
        let mut iz = iz0;
        while iz <= iz1 {
            let mut ix = ix0;
            while ix <= ix1 {
                if let Some((lo, hi)) = clip_range_y(a, b, c, ix * cs, (ix + 1.0) * cs, iz * cs, (iz + 1.0) * cs) {
                    let key = (ix as i64, iz as i64);
                    let slot = *at.entry(key).or_insert_with(|| {
                        keys.push(key);
                        lists.push(Vec::new());
                        lists.len() - 1
                    });
                    lists[slot].push(Range { y0: lo, y1: hi, walk });
                }
                ix += 1.0;
            }
            iz += 1.0;
        }
    }
    let mut out = Vec::new();
    for (key, mut list) in keys.into_iter().zip(lists) {
        // stable, as V8's sort; y0 is never NaN here (a NaN corner made the normal NaN)
        list.sort_by(|p, q| p.y0.partial_cmp(&q.y0).unwrap_or(std::cmp::Ordering::Equal));
        let mut merged: Vec<Range> = Vec::new();
        for r in list {
            match merged.last_mut() {
                Some(last) if r.y0 <= last.y1 => {
                    if r.y1 >= last.y1 {
                        last.y1 = r.y1;
                        last.walk = r.walk;
                    }
                }
                _ => merged.push(r),
            }
        }
        let (x0, z0) = (key.0 as f64 * cs, key.1 as f64 * cs);
        for r in merged {
            out.push(Collider {
                x0,
                x1: x0 + cs,
                z0,
                z1: z0 + cs,
                top: r.y1,
                bottom: Some(jsmath::min(r.y0, r.y1 - FLAT_EPS)),
                no_nav_top: !r.walk,
                ..Collider::default()
            });
        }
    }
    out
}

/// `trianglesToColliders` with the default agent's cell and slope.
pub fn triangles_to_colliders_default(positions: &[f64], indices: &[u32]) -> Vec<Collider> {
    triangles_to_colliders(positions, indices, AGENT.cs, AGENT.max_slope)
}

/// `clipRangeY`: the y-range of a triangle clipped to an xz rectangle, or None when it misses.
fn clip_range_y(a: [f64; 3], b: [f64; 3], c: [f64; 3], x0: f64, x1: f64, z0: f64, z1: f64) -> Option<(f64, f64)> {
    let mut poly = vec![a, b, c];
    let lerp = |p: [f64; 3], q: [f64; 3], t: f64| {
        [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]
    };
    let clip =
        |poly: &Vec<[f64; 3]>, inside: &dyn Fn(&[f64; 3]) -> bool, cut: &dyn Fn([f64; 3], [f64; 3]) -> [f64; 3]| {
            let mut out = Vec::new();
            for i in 0..poly.len() {
                let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                let (pin, qin) = (inside(&p), inside(&q));
                if pin {
                    out.push(p);
                }
                if pin != qin {
                    out.push(cut(p, q));
                }
            }
            out
        };
    poly = clip(&poly, &|p| p[0] >= x0, &|p, q| lerp(p, q, (x0 - p[0]) / (q[0] - p[0])));
    if poly.is_empty() {
        return None;
    }
    poly = clip(&poly, &|p| p[0] <= x1, &|p, q| lerp(p, q, (x1 - p[0]) / (q[0] - p[0])));
    if poly.is_empty() {
        return None;
    }
    poly = clip(&poly, &|p| p[2] >= z0, &|p, q| lerp(p, q, (z0 - p[2]) / (q[2] - p[2])));
    if poly.is_empty() {
        return None;
    }
    poly = clip(&poly, &|p| p[2] <= z1, &|p, q| lerp(p, q, (z1 - p[2]) / (q[2] - p[2])));
    if poly.is_empty() {
        return None;
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in &poly {
        if p[1] < lo {
            lo = p[1];
        }
        if p[1] > hi {
            hi = p[1];
        }
    }
    Some((lo, hi))
}
