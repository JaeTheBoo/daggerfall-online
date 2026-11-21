//! Cover: which flats stand as cover, their proxies, the ray against one, and a missile's step past it
//! (src/ai/cover.js). The broad-phase index (`createCoverIndex`) files these proxies by cell; a caller here asks each
//! proxy it holds and takes the nearest, which is the index's answer.

use crate::shared::jsmath;

pub const COVER_MIN_H: f64 = 1.2;
pub const COVER_MIN_W: f64 = 0.5;
pub const COVER_RADIUS_FRAC: f64 = 0.35;
pub const COVER_HEIGHT_FRAC: f64 = 0.9;
pub const NOT_COVER_ARCHIVES: [i64; 4] = [199, 201, 210, 216];
pub const COVER_CELL: f64 = 4.0;
pub const COVER_WIDE: f64 = 32.0;
pub const COVER_TRUNK_R: f64 = 0.3;
pub const COVER_CROWN_FROM: f64 = 0.45;
pub const COVER_MIDDLE_GRACE: f64 = 0.35;

/// `isCoverFlat(archive, record, size)`: tall and wide enough, and of no archive that is never cover. `size` is the
/// drawn (w, h); `None` reads 0 by 0.
pub fn is_cover_flat(archive: i64, size: Option<(f64, f64)>) -> bool {
    if NOT_COVER_ARCHIVES.contains(&archive) {
        return false;
    }
    let (w, h) = size.unwrap_or((0.0, 0.0));
    h >= COVER_MIN_H && w >= COVER_MIN_W
}

/// An upright cover cylinder: base `c`, radius, height and lift above the base. `no_cover` is a felled tree or a
/// person (`FELLED`, `c.noCover`): never cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Proxy {
    pub c: [f64; 3],
    pub r: f64,
    pub h: f64,
    pub lift: f64,
    pub no_cover: bool,
}

/// `coverProxies(base, size, { tree })`: one column, or a tree's trunk and crown.
pub fn cover_proxies(base: [f64; 3], w: f64, h: f64, tree: bool) -> Vec<Proxy> {
    let one = |r: f64, h: f64, lift: f64| Proxy { c: base, r, h, lift, no_cover: false };
    if !tree {
        return vec![one(w * COVER_RADIUS_FRAC, h * COVER_HEIGHT_FRAC, 0.0)];
    }
    let top = h * COVER_HEIGHT_FRAC;
    let from = h * COVER_CROWN_FROM;
    vec![
        one(jsmath::min(w * COVER_RADIUS_FRAC, COVER_TRUNK_R), from, 0.0),
        one(w * COVER_RADIUS_FRAC, top - from, from),
    ]
}

/// `rayCylinder(o, d, cyl, maxDist, endAt)` with a missile's struck bodies `holds` (rayUpright): the first distance
/// along the unit ray at which it meets the proxy, `INFINITY` for none.
pub fn ray_cylinder(
    o: [f64; 3],
    d: [f64; 3],
    p: &Proxy,
    max_dist: f64,
    end_at: Option<f64>,
    holds: &[[f64; 3]],
) -> f64 {
    if p.no_cover {
        return f64::INFINITY;
    }
    let (cx, cy, cz) = (p.c[0], p.c[1] + p.lift, p.c[2]);
    let top = cy + p.h;
    let rr = p.r * p.r;
    let ox = o[0] - cx;
    let oz = o[2] - cz;
    let a = d[0] * d[0] + d[2] * d[2];
    let mid = if a > 1e-12 { -(ox * d[0] + oz * d[2]) / a } else { f64::INFINITY };
    let mut end_in = false;
    if let Some(e) = end_at {
        let (ex, ey, ez) = (ox + d[0] * e, o[1] + d[1] * e, oz + d[2] * e);
        if ex * ex + ez * ez <= rr && ey >= cy && ey <= top {
            if !(e - mid > COVER_MIDDLE_GRACE) {
                return f64::INFINITY;
            }
            end_in = true;
        }
    }
    for h in holds {
        let (hx, hz, hy) = (h[0] - cx, h[2] - cz, h[1]);
        if hx * hx + hz * hz <= rr && hy >= cy && hy <= top {
            if !(((hx - ox) * d[0] + (hz - oz) * d[2]) / a - mid > COVER_MIDDLE_GRACE) {
                return f64::INFINITY;
            }
            end_in = true;
        }
    }
    let start_in = ox * ox + oz * oz <= rr && o[1] >= cy && o[1] <= top;
    let mut best = f64::INFINITY;
    if start_in || end_in {
        let y = o[1] + d[1] * mid;
        let mx = ox + d[0] * mid;
        let mz = oz + d[2] * mid;
        if !((!start_in || mid > COVER_MIDDLE_GRACE) && mid >= 0.0 && y >= cy && y <= top && mx * mx + mz * mz <= rr) {
            return f64::INFINITY;
        }
        let at = if end_in { jsmath::max(0.0, mid - COVER_MIDDLE_GRACE) } else { mid };
        if start_in {
            return if at <= max_dist { at } else { f64::INFINITY };
        }
        if at <= max_dist {
            best = at;
        }
    }
    if a > 1e-12 {
        let b = ox * d[0] + oz * d[2];
        let c = ox * ox + oz * oz - p.r * p.r;
        let disc = b * b - a * c;
        if disc >= 0.0 {
            let s = (-b - jsmath::sqrt(disc)) / a;
            if s >= 0.0 && s <= max_dist && s < best {
                let y = o[1] + d[1] * s;
                if y >= cy && y <= top {
                    best = s;
                }
            }
        }
    }
    if d[1].abs() > 1e-12 {
        for k in 0..2 {
            let s = ((if k == 1 { cy } else { top }) - o[1]) / d[1];
            if s < 0.0 || s > max_dist || s >= best {
                continue;
            }
            let (x, z) = (ox + d[0] * s, oz + d[2] * s);
            if x * x + z * z <= p.r * p.r {
                best = s;
            }
        }
    }
    best
}

/// A missile's step past cover (`coverStep`'s `{ stop, advance }`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub stop: f64,
    pub advance: f64,
}

/// `coverStep(cov, wall, reach, radius, stepLen, swept)`: where a missile stops on cover or a wall, and how much of
/// its step it takes.
pub fn cover_step(cov: f64, wall: f64, reach: f64, radius: f64, step_len: f64, swept: bool) -> Step {
    if swept {
        return cover_step(jsmath::min(cov, wall), f64::INFINITY, reach, radius, step_len, false);
    }
    let wall_in = wall.is_finite() && wall <= reach;
    if wall_in && !(cov < wall) {
        return Step { stop: wall, advance: 1.0 };
    }
    if !(cov <= reach) {
        return Step { stop: if wall_in { wall } else { f64::INFINITY }, advance: 1.0 };
    }
    if cov <= radius + 1e-6 {
        return Step { stop: cov, advance: 1.0 };
    }
    let advance = if step_len > 1e-9 { jsmath::min(1.0, (cov - radius) / step_len) } else { 1.0 };
    Step { stop: f64::INFINITY, advance }
}
