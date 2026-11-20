//! The trailing wagon's cached pose (src/systems/horse/trailingPoseCache.js): where a dismount parks the wagon, and
//! the log line when that park lands far from the player.

use dfo_items::js::to_fixed;
use dfo_motor::jsmath::hypot;

use super::law::{TELEPORT_DISTANCE, V_FORWARD};

/// A park: natives and a heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeploymentPose {
    pub wx: f64,
    pub wz: f64,
    pub heading: [f64; 3],
}

/// The four TrailingWagonRuntime fields, and when they were cached (seconds, the host's clock).
#[derive(Clone, Debug)]
pub struct TrailingPoseCache {
    x: f64,
    z: f64,
    heading: [f64; 3],
    has: bool,
    at: f64,
}
impl Default for TrailingPoseCache {
    fn default() -> Self {
        Self { x: 0.0, z: 0.0, heading: V_FORWARD, has: false, at: 0.0 }
    }
}
impl TrailingPoseCache {
    /// CacheMovingWorldPose's write: the trailing wagon's axle in natives, and its heading, at `now`.
    pub fn store(&mut self, world: [f64; 2], heading: [f64; 3], now: f64) {
        (self.x, self.z, self.heading, self.has, self.at) = (world[0], world[1], heading, true, now);
    }
    /// The cached pose no longer stands behind the player.
    pub fn forget(&mut self) {
        self.has = false;
    }
    /// CaptureBestAvailableDeploymentPose: the cached pose, else `behind_player`'s.
    pub fn capture_best_available_deployment_pose(
        &self,
        behind_player: impl FnOnce() -> DeploymentPose,
    ) -> DeploymentPose {
        if self.has {
            DeploymentPose { wx: self.x, wz: self.z, heading: self.heading }
        } else {
            behind_player()
        }
    }
    /// A dismount's park, and the warning to log when it lands past TELEPORT_DISTANCE from the player (`player` in
    /// natives, `ratio` natives a metre, `now` seconds).
    pub fn dismount_pose(
        &self,
        behind_player: impl FnOnce() -> DeploymentPose,
        player: [f64; 2],
        ratio: f64,
        now: f64,
    ) -> (DeploymentPose, Option<String>) {
        let cached_at = self.has.then_some(self.at);
        let p = self.capture_best_available_deployment_pose(behind_player);
        let metres = hypot(&[p.wx - player[0], p.wz - player[1]]) / ratio;
        if !(metres > TELEPORT_DISTANCE) {
            return (p, None);
        }
        let from = match cached_at {
            None => "behind the player".to_string(),
            Some(at) => format!("at the trailing pose cached {} s earlier", to_fixed(now - at, 1)),
        };
        (
            p,
            Some(format!(
                "[TrailingWagon] A dismount parked the wagon {} m from the player, {from}.",
                to_fixed(metres, 1)
            )),
        )
    }
}
