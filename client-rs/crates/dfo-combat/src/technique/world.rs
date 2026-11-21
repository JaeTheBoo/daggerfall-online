//! What the technique laws ask of the world: the collider's mesh ray, its floor test and the terrain's height, and the
//! rays built on them (`src/player/groundRay.js` rayHit, groundHit, groundAt).

/// The host's collider as the technique laws read it.
pub trait World {
    /// `collider.raycast`: the distance along the unit `dir` to the first mesh within `max`, non-finite for none.
    fn raycast(&self, origin: [f64; 3], dir: [f64; 3], max: f64) -> f64;
    /// `collider.surfaceHit(...).dist`: the nearer of the meshes and the terrain; None where the collider has no
    /// surfaceHit or it answers nothing.
    fn surface_hit(&self, _origin: [f64; 3], _dir: [f64; 3], _max: f64) -> Option<f64> {
        None
    }
    /// groundAt: the drawn ground's height at (x, z), NaN where there is none (indoors, underground).
    fn ground_at(&self, _x: f64, _z: f64) -> f64 {
        f64::NAN
    }
}

/// The ground ray's stride (src/player/groundRay.js GROUND_MARCH_STEP).
pub const GROUND_MARCH_STEP: f64 = 0.25;
const GROUND_MARCH_REFINE: usize = 10;

/// groundHit: where a ray first meets the terrain within `max`, Infinity for none. The same law as
/// `dfo_motor::terrain`'s, over this module's trait.
pub fn ground_hit<W: World + ?Sized>(origin: [f64; 3], dir: [f64; 3], max: f64, w: &W) -> f64 {
    if !w.ground_at(origin[0], origin[2]).is_finite() {
        return f64::INFINITY;
    }
    let above = |t: f64| {
        let g = w.ground_at(origin[0] + dir[0] * t, origin[2] + dir[2] * t);
        !g.is_finite() || origin[1] + dir[1] * t > g
    };
    if !above(0.0) {
        return f64::INFINITY;
    }
    let (mut t, mut prev) = (GROUND_MARCH_STEP, 0.0);
    while prev < max {
        if above(t) {
            if t >= max {
                break;
            }
        } else {
            let (mut lo, mut hi) = (prev, t);
            for _ in 0..GROUND_MARCH_REFINE {
                let mid = (lo + hi) / 2.0;
                if above(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return hi;
        }
        prev = t;
        t = dfo_sheet::js::min(max, t + GROUND_MARCH_STEP);
    }
    f64::INFINITY
}

/// rayHit: the nearer of the meshes and the terrain along the unit `dir` within `max`, Infinity for neither.
pub fn ray_hit<W: World + ?Sized>(origin: [f64; 3], dir: [f64; 3], max: f64, w: &W) -> f64 {
    let m = w.raycast(origin, dir, max);
    let best = if m.is_finite() && m >= 0.0 { m } else { f64::INFINITY };
    dfo_sheet::js::min(best, ground_hit(origin, dir, dfo_sheet::js::min(max, best), w))
}
