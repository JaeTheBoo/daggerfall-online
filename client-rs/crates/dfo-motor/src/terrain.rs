//! The ground under the meshes: the Collider's `heightAt` / `surfaceAt` paths (src/player/collider.js `restFloor`,
//! the terrain floor at the end of `_moveStep`, `surfaceHit`, `groundNormal`) and the ground rays of
//! src/player/groundRay.js.
//!
//! The world's height source is a trait, so a terrain crate can hand the collider its sampler. A collider with none
//! answers -Infinity everywhere, the game server's ground, and every path here then leaves the meshes alone.

use crate::collider::{Collider, Feet, MoveOut, RayHit, SKIN};
use crate::jsmath::{hypot2, hypot3, max, min, sqrt, tan};
use crate::motor::{CAPSULE_RADIUS, SLOPE_LIMIT_DEG, STEP_OFFSET};

/// The world's ground, as a host samples it.
pub trait HeightSource {
    /// collider.js `heightAt`: the floor beneath everything at (x, z); -Infinity (or NaN) where there is none.
    fn height_at(&self, x: f64, z: f64) -> f64;
    /// collider.js `surfaceAt`: the ground as it is drawn. A host that draws none keeps the default, which is
    /// `heightAt` itself, as the JS's `surfaceAt ?? heightAt` reads.
    fn surface_at(&self, x: f64, z: f64) -> f64 {
        self.height_at(x, z)
    }
}

/// What `surfaceHit` answers: the nearer of a mesh's hit and the ground's, with the face's or the slope's unit
/// normal facing the ray (None where nothing was hit) and the mesh's bucket (None on the ground).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceHit {
    pub dist: f64,
    pub bucket: Option<usize>,
    pub normal: Option<[f64; 3]>,
}

/// collider.js GROUND_NORMAL_STEP: the half-width of groundNormal's central difference.
pub const GROUND_NORMAL_STEP: f64 = 0.5;
/// groundRay.js GROUND_MARCH_STEP: the stride of the ground ray's march.
pub const GROUND_MARCH_STEP: f64 = 0.25;
const GROUND_MARCH_REFINE: usize = 10;
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];

/// collider.js minmod: the smaller of two one-sided grades that agree in sign, else 0.
pub fn minmod(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else if a.abs() < b.abs() {
        a
    } else {
        b
    }
}

/// `x || 0`: -0 and NaN read as 0.
fn or_zero(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        0.0
    } else {
        x
    }
}

impl Collider {
    /// A collider standing on `ground` (collider.js `new Collider(heightAt, surfaceAt)`).
    pub fn with_ground(ground: Box<dyn HeightSource>) -> Self {
        let mut c = Collider::new();
        c.ground = Some(ground);
        c
    }

    /// Hands the collider a ground (or takes it away: -Infinity everywhere).
    pub fn set_ground(&mut self, ground: Option<Box<dyn HeightSource>>) {
        self.ground = ground;
    }

    /// `heightAt(x, z)`.
    pub fn height_at(&self, x: f64, z: f64) -> f64 {
        self.ground
            .as_ref()
            .map_or(f64::NEG_INFINITY, |g| g.height_at(x, z))
    }

    /// `(surfaceAt ?? heightAt)(x, z)`: the drawn ground.
    pub fn surface_at(&self, x: f64, z: f64) -> f64 {
        self.ground
            .as_ref()
            .map_or(f64::NEG_INFINITY, |g| g.surface_at(x, z))
    }

    /// collider.js restFloor: where a capsule's feet rest on the terrain at (x, z) - its lower sphere sits on the
    /// grade, each axis taking the gentler of its one-sided grades, so a step in the sampler is no slope.
    pub fn rest_floor(&self, x: f64, z: f64) -> f64 {
        let h = self.height_at(x, z);
        if !h.is_finite() {
            return h;
        }
        let r = CAPSULE_RADIUS;
        let hx0 = self.height_at(x - r, z);
        let hx1 = self.height_at(x + r, z);
        let hz0 = self.height_at(x, z - r);
        let hz1 = self.height_at(x, z + r);
        if !(hx0.is_finite() && hx1.is_finite() && hz0.is_finite() && hz1.is_finite()) {
            return h;
        }
        let gx = minmod((hx1 - h) / r, (h - hx0) / r);
        let gz = minmod((hz1 - h) / r, (h - hz0) / r);
        h + r * (sqrt(1.0 + gx * gx + gz * gz) - 1.0)
    }

    /// collider.js surfaceHit: the nearer of the meshes along the ray and, on the way down, the drawn ground.
    pub fn surface_hit(
        &self,
        origin: [f64; 3],
        dir: [f64; 3],
        max_dist: f64,
        bodies: bool,
    ) -> SurfaceHit {
        let hit = self.raycast_hit(origin, dir, max_dist, bodies);
        let mesh = SurfaceHit {
            dist: hit.dist,
            bucket: hit.bucket,
            normal: self.ray_normal(&hit, dir),
        };
        if !(dir[1] < 0.0) {
            return mesh;
        }
        let floor = self.surface_at(origin[0], origin[2]);
        if !floor.is_finite() {
            return mesh;
        }
        let d = (origin[1] - floor) / -dir[1];
        if !(d >= 0.0) || d > max_dist {
            return mesh;
        }
        if mesh.dist.is_finite() && mesh.dist <= d {
            return mesh;
        }
        SurfaceHit {
            dist: d,
            bucket: None,
            normal: Some(self.ground_normal(origin[0], origin[2])),
        }
    }

    /// raycastHit's normal: the face's unit normal turned to face the ray, None on a miss.
    pub fn ray_normal(&self, hit: &RayHit, dir: [f64; 3]) -> Option<[f64; 3]> {
        let [a, b, c] = *self.tri(hit.bucket?, hit.tri?);
        let mut nx = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        let mut ny = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        let mut nz = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let l = hypot3(nx, ny, nz);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        nx /= l;
        ny /= l;
        nz /= l;
        if nx * dir[0] + ny * dir[1] + nz * dir[2] > 0.0 {
            (nx, ny, nz) = (-nx, -ny, -nz);
        }
        Some([nx, ny, nz])
    }

    /// collider.js groundNormal: the drawn ground's unit normal at (x, z), straight up where it has no slope or
    /// no ground.
    pub fn ground_normal(&self, x: f64, z: f64) -> [f64; 3] {
        let h = GROUND_NORMAL_STEP;
        let c = self.surface_at(x, z);
        let xp = self.surface_at(x + h, z);
        let xm = self.surface_at(x - h, z);
        let zp = self.surface_at(x, z + h);
        let zm = self.surface_at(x, z - h);
        if !(xp - xm).is_finite() || !(zp - zm).is_finite() || !c.is_finite() {
            return [0.0, 1.0, 0.0];
        }
        let nx = or_zero(-minmod((xp - c) / h, (c - xm) / h));
        let nz = or_zero(-minmod((zp - c) / h, (c - zm) / h));
        let l = hypot3(nx, 1.0, nz);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        [nx / l, 1.0 / l, nz / l]
    }

    /// The end of collider.js _moveStep: the terrain floor's snap (a walk kept on a hill, within a step or the
    /// slope limit's fall over the step's run) and the floor beneath everything.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn terrain_floor<F: Feet>(
        &self,
        feet: &mut F,
        out: &mut MoveOut,
        before_x: f64,
        before_z: f64,
        dy: f64,
        height: f64,
        snap: bool,
    ) {
        let floor = self.rest_floor(feet.get(0), feet.get(2));
        let tan_slope_limit = tan((SLOPE_LIMIT_DEG * std::f64::consts::PI) / 180.0);
        let floor_reach = max(
            STEP_OFFSET,
            hypot2(feet.get(0) - before_x, feet.get(2) - before_z) * tan_slope_limit,
        );
        if snap
            && dy <= 0.0
            && !out.grounded
            && feet.get(1) > floor
            && feet.get(1) - floor <= floor_reach
        {
            let mut probe = [feet.get(0), floor, feet.get(2)];
            let mut probe_out = MoveOut::default();
            self.resolve_capsule(&mut probe, &mut probe_out, height, f64::INFINITY, false);
            if !probe_out.hit_ceiling
                && (probe[0] - feet.get(0)).abs() < 1e-6
                && (probe[2] - feet.get(2)).abs() < 1e-6
                && (probe[1] - floor).abs() < 1e-6
            {
                feet.set(1, floor);
                out.grounded = true;
            }
        }
        if feet.get(1) < floor + SKIN && !(dy > 0.0 && feet.get(1) >= floor) {
            if dy <= 0.0 {
                out.grounded = true;
            }
            feet.set(1, floor);
        }
    }

    /// groundRay.js groundAt: the drawn ground's height at (x, z), or NaN where there is none.
    pub fn ground_at(&self, x: f64, z: f64) -> f64 {
        let h = self.surface_at(x, z);
        if h.is_finite() {
            h
        } else {
            f64::NAN
        }
    }

    /// groundRay.js groundHit: how far along the unit `dir` the ray first meets the terrain within `max_dist`,
    /// marched and then halved down to the crossing; Infinity for none, where there is no terrain, and from under it.
    pub fn ground_hit(&self, origin: [f64; 3], dir: [f64; 3], max_dist: f64) -> f64 {
        if !self.ground_at(origin[0], origin[2]).is_finite() {
            return f64::INFINITY;
        }
        let above = |t: f64| {
            let g = self.ground_at(origin[0] + dir[0] * t, origin[2] + dir[2] * t);
            !g.is_finite() || origin[1] + dir[1] * t > g
        };
        if !above(0.0) {
            return f64::INFINITY;
        }
        let mut t = GROUND_MARCH_STEP;
        let mut prev = 0.0;
        while prev < max_dist {
            if above(t) {
                if t >= max_dist {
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
            t = min(max_dist, t + GROUND_MARCH_STEP);
        }
        f64::INFINITY
    }

    /// groundRay.js rayHit: the nearer of the meshes and the terrain along the unit `dir` within `max_dist`.
    pub fn ray_hit(&self, origin: [f64; 3], dir: [f64; 3], max_dist: f64) -> f64 {
        let mut best = f64::INFINITY;
        let m = self.raycast(origin, dir, max_dist, false);
        if m.is_finite() && m >= 0.0 {
            best = m;
        }
        min(best, self.ground_hit(origin, dir, min(max_dist, best)))
    }

    /// motor.js _pushStep's and _groundNear's ground below: `surfaceHit(o, down, d).dist`.
    pub fn ground_below(&self, origin: [f64; 3], max_dist: f64) -> f64 {
        self.surface_hit(origin, DOWN, max_dist, false).dist
    }
}
