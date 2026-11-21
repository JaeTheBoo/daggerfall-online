//! The horse cart runtime's rules (src/systems/horse/horseCart.js) and the trailing wagon's cached pose
//! (src/systems/horse/trailingPoseCache.js): how a parked wagon sits on its two wheels, how far behind the player a wagon is laid, the
//! wagon's run its distances are measured to, where a parked four-wheeler's horse stands, and where a dismount parks.
//! The runtime's state machine (its scene, items and windows) stays the host's.

use dfo_motor::jsmath::{hypot, max, min};

use super::follow::yawed;
use super::law::{
    horizontal_forward, vadd, vdot, vnorm, vscale, vsqr, vsub, DEPLOY_CLEARANCE, HITCHED_HORSE_LOCAL_Z, LOG_PREFIX,
    MATHF_EPSILON, TELEPORT_DISTANCE, V3, V_FORWARD, WAGON_FOLLOW_DISTANCE,
};
use super::quat::{cross, quat_from_basis, quat_rotate, Quat};

/// solveTwoWheelPose (TrySolveTwoWheelPose): the axle through the two contacts, the forward on its plane, the up
/// their cross (refused when it leans down), the wheel midpoint a radius above the contacts' midpoint.
pub fn solve_two_wheel_pose(left: V3, right: V3, heading: V3, wheel_mid_local: V3, radius: f64) -> Option<(V3, Quat)> {
    if radius <= MATHF_EPSILON {
        return None;
    }
    let axle = vsub(right, left);
    if vsqr(axle) <= MATHF_EPSILON {
        return None;
    }
    let axle = vnorm(axle);
    let fwd = vsub(heading, vscale(axle, vdot(heading, axle)));
    if vsqr(fwd) <= MATHF_EPSILON {
        return None;
    }
    let up = cross(vnorm(fwd), axle);
    if vsqr(up) <= MATHF_EPSILON {
        return None;
    }
    let up = vnorm(up);
    if vdot(up, [0.0, 1.0, 0.0]) <= 0.0 {
        return None;
    }
    let fwd = vnorm(cross(axle, up));
    let rotation = quat_from_basis(axle, up, fwd);
    let center = vscale(vadd(vadd(left, vscale(up, radius)), vadd(right, vscale(up, radius))), 0.5);
    Some((vsub(center, quat_rotate(rotation, wheel_mid_local)), rotation))
}

/// hitchZ: the wagon's own length ahead of its axle to its horse - the presentation's, else the mod's 3.1 m.
pub fn hitch_z(presented: Option<f64>) -> f64 {
    match presented {
        Some(z) if z.is_finite() && z > 0.0 => z,
        _ => HITCHED_HORSE_LOCAL_Z,
    }
}
/// deploySetback: how far behind the player a wagon laid fresh stands its axle - a long wagon its hitch and a
/// clearance more, the classic wagon the mod's 2.5 m.
pub fn deploy_setback(hitch_z: f64) -> f64 {
    if hitch_z > HITCHED_HORSE_LOCAL_Z {
        hitch_z + DEPLOY_CLEARANCE
    } else {
        WAGON_FOLLOW_DISTANCE
    }
}
/// hitchSetback: a hitched wagon re-laid behind its horse - its own hitch, as it trails.
pub fn hitch_setback(hitch_z: f64) -> f64 {
    if hitch_z > HITCHED_HORSE_LOCAL_Z {
        hitch_z
    } else {
        WAGON_FOLLOW_DISTANCE
    }
}
/// nearestOnWagon: the point of the wagon's run nearest `to` - from its anchor forward by as much as its hitch is
/// longer than the mod's; the classic wagon's run is its anchor alone.
pub fn nearest_on_wagon(hitch_z: f64, anchor: V3, forward: Option<V3>, to: Option<V3>) -> V3 {
    let run = hitch_z - HITCHED_HORSE_LOCAL_Z;
    let fl = forward.map_or(0.0, |f| hypot(&[f[0], f[2]]));
    let (Some(f), Some(to)) = (forward, to) else { return anchor };
    if !(run > 0.0) || !(fl > 0.0) {
        return anchor;
    }
    let (fx, fz) = (f[0] / fl, f[2] / fl);
    let t = min(run, max(0.0, (to[0] - anchor[0]) * fx + (to[2] - anchor[2]) * fz));
    [anchor[0] + fx * t, anchor[1], anchor[2] + fz * t]
}
/// poleEnd: a parked four-wheeler's hitched horse at the end of its pole as its bogie rests (`steer` degrees),
/// facing along it; no bogie, or resting straight, keeps the mod's place. Answers (at, forward).
pub fn pole_end(at: V3, forward: V3, hitch_z: f64, bogie_wheelbase: Option<f64>, steer: f64) -> (V3, V3) {
    let pole = hitch_z - bogie_wheelbase.unwrap_or(0.0);
    if bogie_wheelbase.is_none() || steer == 0.0 || steer.is_nan() || !(pole > 0.0) {
        return (at, forward);
    }
    let f = horizontal_forward(forward);
    let s = yawed(f, steer);
    (vadd(at, vscale(vsub(s, f), pole)), s)
}

/// A park: native world coordinates and a heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeploymentPose {
    pub wx: f64,
    pub wz: f64,
    pub heading: V3,
}

/// The trailing wagon's cached world pose (src/systems/horse/trailingPoseCache.js), which a dismount parks from.
#[derive(Clone, Debug, PartialEq)]
pub struct TrailingPoseCache {
    pub pose: DeploymentPose,
    pub has: bool,
    /// When it was cached (the clock's seconds).
    pub at: f64,
}

impl Default for TrailingPoseCache {
    fn default() -> Self {
        TrailingPoseCache { pose: DeploymentPose { wx: 0.0, wz: 0.0, heading: V_FORWARD }, has: false, at: 0.0 }
    }
}

impl TrailingPoseCache {
    /// store (CacheMovingWorldPose's write).
    pub fn store(&mut self, world: [f64; 2], heading: V3, now: f64) {
        self.pose = DeploymentPose { wx: world[0], wz: world[1], heading };
        self.has = true;
        self.at = now;
    }
    /// forget: the next park is laid behind the player.
    pub fn forget(&mut self) {
        self.has = false;
    }
    /// captureBestAvailableDeploymentPose: the cached pose, else `behind_player()`'s.
    pub fn capture(&self, behind_player: impl FnOnce() -> DeploymentPose) -> DeploymentPose {
        if self.has {
            self.pose
        } else {
            behind_player()
        }
    }
    /// dismountPose: the capture, and the log's warning when it lands past TELEPORT_DISTANCE from the player
    /// (`player_world` natives, `ratio` natives a metre, `now` the clock).
    pub fn dismount_pose(
        &self,
        behind_player: impl FnOnce() -> DeploymentPose,
        player_world: [f64; 2],
        ratio: f64,
        now: f64,
    ) -> (DeploymentPose, Option<String>) {
        let cached_at = self.has.then_some(self.at);
        let p = self.capture(behind_player);
        let metres = hypot(&[p.wx - player_world[0], p.wz - player_world[1]]) / ratio;
        if !(metres > TELEPORT_DISTANCE) {
            return (p, None);
        }
        let from = match cached_at {
            None => "behind the player".to_string(),
            Some(at) => format!("at the trailing pose cached {} s earlier", to_fixed1(now - at)),
        };
        (p, Some(format!("{LOG_PREFIX} A dismount parked the wagon {} m from the player, {from}.", to_fixed1(metres))))
    }
}

/// `x.toFixed(1)`: a tie goes away from zero, where Rust's formatting goes to even.
pub fn to_fixed1(x: f64) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return crate::js::num_str(x);
    }
    let a = x.abs();
    let q = a * 4.0;
    // an exact tie at one decimal is an odd number of quarters; elsewhere Rust's exact formatting is the JS's
    let s = if q.fract() == 0.0 && q % 2.0 == 1.0 && a < 1e15 {
        format!("{:.1}", (a * 10.0 + 0.5) / 10.0)
    } else {
        format!("{a:.1}")
    };
    if x < 0.0 {
        format!("-{s}")
    } else {
        s
    }
}
