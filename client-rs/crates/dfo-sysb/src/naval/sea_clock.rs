//! The sea's clock (src/systems/naval/seaClock.js): a shared sea keeps real time, whatever the world's time scale.

use dfo_motor::jsmath::hypot2;

/// A peer's feet, `[x, y, z]`, where the JS has them (`p.feet`); `None` for a peer with none.
pub type Feet = Option<[f64; 3]>;

/// Whether the sea about `feet` is shared: a peer within `radius` metres on the water's plane (`sharedSea`).
pub fn shared_sea(peers: &[Feet], feet: [f64; 3], radius: f64) -> bool {
    peers.iter().flatten().any(|p| hypot2(p[0] - feet[0], p[2] - feet[2]) <= radius)
}

/// The sea's seconds for a frame of `dt` world seconds at time scale `scale` (`seaSeconds`): the world's own alone,
/// real time on a shared sea. Never negative; `dt` is `Number(dt) || 0`.
pub fn sea_seconds(dt: f64, scale: f64, shared: bool) -> f64 {
    let d = if dt.is_nan() { 0.0 } else { dfo_motor::jsmath::max(0.0, dt) };
    if shared && scale > 1.0 {
        d / scale
    } else {
        d
    }
}
