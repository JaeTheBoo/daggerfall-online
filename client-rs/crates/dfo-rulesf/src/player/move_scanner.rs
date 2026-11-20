//! The move scanner's probe sizes (`src/player/moveScanner.js`): `HEAD_HIT_RADIUS_FACTOR`, `HEAD_PROBE_RANGE` and
//! `IN_FRONT_REACH`. The scanner's step and stair rules are dfo-motor `motor`; its sphere and ray casts are the
//! collider's, which the host owns.

/// `HEAD_HIT_RADIUS_FACTOR`: the head probe's radius, a share of the body's.
pub const HEAD_HIT_RADIUS_FACTOR: f64 = 0.85;
/// `HEAD_PROBE_RANGE`: how far up the head probe reaches, in metres.
pub const HEAD_PROBE_RANGE: f64 = 2.0;
/// `IN_FRONT_REACH`: how far past the body the in-front ray reaches, in metres.
pub const IN_FRONT_REACH: f64 = 0.1;

/// The head probe's radius for a body of `radius` (the scanner's `headHitRadius`).
pub fn head_hit_radius(radius: f64) -> f64 {
    radius * HEAD_HIT_RADIUS_FACTOR
}
