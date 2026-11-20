//! `src/player/bodyClamp.js` keepOffBodies: after the motor's step, the feet put back out of each flat's body they
//! stand in (to its edge from outside, no deeper than they stood from inside), and the airborne momentum into it
//! taken away. The bodies near the feet and the collider's move are the host's, handed in.

use crate::shared::jsmath;

/// One flat's body: its foot circle's radius `r`, height `h`, and its base `(cx, cy, cz)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropBody {
    pub r: f64,
    pub h: f64,
    pub cx: f64,
    pub cy: f64,
    pub cz: f64,
}

/// The motor's state the clamp reads and writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClampBody {
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub height: f64,
    /// `grounded && !jumping && !swimming && !levitating`: the move's ground snap.
    pub snap: bool,
    pub air_vel_x: f64,
    pub air_vel_z: f64,
}

/// The collider's move: `(pos, dx, dy, dz, height, snap)`.
pub type ColliderMove<'a> = dyn FnMut(&mut [f64; 3], f64, f64, f64, f64, bool) + 'a;

/// `keepOffBodies(m, radius)`. `held` is the JS's early out (no cover, a frozen motor, a climb, a wall, a parkour
/// move, a journey). `mv(pos, dx, dy, dz, height, snap)` is the collider's move, which may stop short at a wall.
pub fn keep_off_bodies(m: &mut ClampBody, radius: f64, held: bool, bodies: &[PropBody], mv: &mut ColliderMove) {
    if held {
        return;
    }
    let prev = m.prev;
    let feet = m.pos[1];
    let top = feet + m.height;
    for it in bodies {
        if it.cy >= top || it.cy + it.h <= feet {
            continue;
        }
        let rr = it.r + radius;
        let (dx, dz) = (m.pos[0] - it.cx, m.pos[2] - it.cz);
        let d = jsmath::hypot2(dx, dz);
        if d >= rr {
            continue;
        }
        let pd = jsmath::hypot2(prev[0] - it.cx, prev[2] - it.cz);
        let to = if pd >= rr { rr } else { jsmath::max(d, pd) };
        if d >= to {
            continue;
        }
        let (nx, nz) = if d > 1e-6 {
            (dx / d, dz / d)
        } else if pd > 1e-6 {
            ((prev[0] - it.cx) / pd, (prev[2] - it.cz) / pd)
        } else {
            (1.0, 0.0)
        };
        let push = to - d;
        mv(&mut m.pos, nx * push, 0.0, nz * push, m.height, m.snap);
        let into = m.air_vel_x * nx + m.air_vel_z * nz;
        if into < 0.0 {
            m.air_vel_x -= into * nx;
            m.air_vel_z -= into * nz;
        }
    }
}
