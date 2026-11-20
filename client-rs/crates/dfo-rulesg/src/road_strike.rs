//! A swing at the road's travellers (`// src/scenes/livingWorld/roadStrike.js`): a swing that met nobody in the street is
//! offered to the living world's travellers on the road - the body on the look ray within the weapon's reach, no wall
//! before it. One the street's law spares stops the swing; any other is struck down for good.
//!
//! The port answers what the swing did ([`RoadStrike`]); the host lays the blood, the crime guilds' tally and the
//! civilian hit, as the JS does after the deed.
//!
//! CLIENT-DECIDES: src/scenes/livingWorld/roadStrike.js:46 `strikeRoad`: the page judges the swing and slays the
//! traveller (livingRoads.js slain, carried to a town as a Murder). Server: the game server would need the road's
//! travellers and the swing's ray to judge it.

use dfo_motor::jsmath::{hypot2, hypot3};

/// townTalk.js: a person's hit cylinder.
pub const PERSON_HIT_RADIUS: f64 = 0.45;
pub const PERSON_HIT_HEIGHT: f64 = 1.8;
/// playerWeapon.js WEAPON_REACH: the default reach and the sphere cast's radius.
pub const WEAPON_REACH: f64 = 2.25 + 0.25;

/// What a swing at the road did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RoadStrike {
    /// It met nobody (`false`).
    Missed,
    /// It stopped on a traveller the player spares (`ROAD_SPARED`).
    Spared,
    /// A traveller struck down (`ROAD_STRUCK`): `seat` the one struck, `at` where the blood is laid.
    Struck { seat: usize, at: [f64; 3] },
}

/// The ray's distance to a person's feet (`rayPersonDistance`), Infinity off the cylinder.
pub fn ray_person_distance(cam: [f64; 3], fwd: [f64; 3], feet: [f64; 3]) -> f64 {
    let (cx, cz) = (feet[0] - cam[0], feet[2] - cam[2]);
    let fl = hypot2(fwd[0], fwd[2]);
    let fl = if fl == 0.0 || fl.is_nan() { 1e-6 } else { fl };
    let (dx, dz) = (fwd[0] / fl, fwd[2] / fl);
    let t = cx * dx + cz * dz;
    if t <= 0.0 {
        return f64::INFINITY;
    }
    let (px, pz) = (cx - dx * t, cz - dz * t);
    if hypot2(px, pz) > PERSON_HIT_RADIUS {
        return f64::INFINITY;
    }
    let y = cam[1] + fwd[1] * (t / fl);
    if y < feet[1] - 0.1 || y > feet[1] + PERSON_HIT_HEIGHT + 0.1 {
        return f64::INFINITY;
    }
    t / fl * hypot3(fwd[0], fwd[1], fwd[2])
}

/// The person nearest along the ray (`nearestPerson`): its index and distance; None for none. A seat at Infinity is
/// never nearest.
pub fn nearest_person(cam: [f64; 3], fwd: [f64; 3], seats: &[[f64; 3]]) -> Option<(usize, f64)> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for (i, p) in seats.iter().enumerate() {
        let d = ray_person_distance(cam, fwd, *p);
        if d < best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best.map(|i| (i, best_d))
}

/// The road's strike (`strikeRoad`). `open` the roads' layer stands and a swing may meet one now; `seats` the
/// travellers' feet (the talk ray's seats); `wall(eye, dir, max)` the collider's ray (NaN or Infinity for none);
/// `spares(seat)` the street's law of who a blow passes by; `slain(seat)` the roads' deed, false where it refused.
pub fn strike_road(
    open: bool,
    eye: [f64; 3],
    dir: [f64; 3],
    seats: &[[f64; 3]],
    wall: impl Fn([f64; 3], [f64; 3], f64) -> f64,
    spares: impl Fn(usize) -> bool,
    mut slain: impl FnMut(usize) -> bool,
) -> RoadStrike {
    if !open {
        return RoadStrike::Missed;
    }
    let Some((seat, distance)) = nearest_person(eye, dir, seats) else { return RoadStrike::Missed };
    if distance > WEAPON_REACH {
        return RoadStrike::Missed;
    }
    let w = wall(eye, dir, distance);
    if w.is_finite() && w < distance - 1e-3 {
        return RoadStrike::Missed;
    }
    if spares(seat) {
        return RoadStrike::Spared;
    }
    if !slain(seat) {
        return RoadStrike::Missed;
    }
    let at = [eye[0] + dir[0] * distance, eye[1] + dir[1] * distance, eye[2] + dir[2] * distance];
    RoadStrike::Struck { seat, at }
}
