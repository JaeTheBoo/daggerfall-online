//! Port of src/world/chairSeat.js: which of a room's models are sat on (Daggerfall's wooden chair, benches and thrones,
//! by model id) and the seat on one - the first surface under the chair's box in its seat's band, the back (the side
//! whose probe stands over the seat; the sitter faces away from it, or the way they came from where none stands), and
//! the seated body's feet, eye and hands' table. The room's probe is handed in.

use super::seat::{SEATED_EYE_HEIGHT, SEATED_HIP_HEIGHT, SEAT_ANKLE};
use crate::shared::jsmath;

/// The models sat on, by id.
pub const CHAIR_MODELS: [u32; 6] = [41100, 41105, 41106, 41122, 41123, 43307];

pub fn is_chair_model(model_id: u32) -> bool {
    CHAIR_MODELS.contains(&model_id)
}

/// Which kind each is, for its name on the plaque.
pub fn chair_kind(model_id: u32) -> Option<&'static str> {
    Some(match model_id {
        41100 => "chair",
        41105 | 41106 | 43307 => "bench",
        41122 | 41123 => "throne",
        _ => return None,
    })
}

/// A seat's top over the chair's floor, metres: the probe's surface counts between these, the default where none.
pub const CHAIR_SEAT_MIN: f64 = 0.2;
pub const CHAIR_SEAT_MAX: f64 = 0.9;
pub const CHAIR_SEAT_DEFAULT: f64 = 0.45;
/// A side whose probe stands this far over the seat is the chair's back.
pub const CHAIR_BACK_RISE: f64 = 0.25;
/// How far toward a side the back is probed, of the box's half-width that way; the highest kept.
pub const CHAIR_BACK_REACHES: [f64; 3] = [0.5, 0.75, 0.95];
/// The hands' table over the feet: the lap.
pub const CHAIR_LAP_TOP: f64 = 0.64;
/// How far over the band's top and the box's top a probe starts, metres.
pub const CHAIR_PROBE_OVER: f64 = 0.05;
/// The most a chair's floor may stand above or below the sitter's feet.
pub const CHAIR_FLOOR_STEP: f64 = 0.6;

/// A world box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// chairProbeOver: over the room's `raycast(origin, dir, max)` (a distance, infinite for a miss), the height of the
/// first surface straight down through (x, z) from `from_y` to the chair's foot.
pub fn chair_probe_over<'a>(
    raycast: &'a dyn Fn([f64; 3], [f64; 3], f64) -> f64,
    aabb: Aabb,
) -> impl Fn(f64, f64, f64) -> Option<f64> + 'a {
    move |x, z, from_y| {
        let len = from_y - aabb.min[1] + CHAIR_PROBE_OVER;
        let d = raycast([x, from_y, z], [0.0, -1.0, 0.0], len);
        (d.is_finite() && d <= len).then_some(from_y - d)
    }
}

/// chairSeatOf's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChairSeat {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub top: f64,
    pub eye: [f64; 3],
    pub pitch: f64,
    pub seat_y: f64,
}

fn unit(x: f64, z: f64) -> Option<[f64; 2]> {
    let l = jsmath::hypot2(x, z);
    (l > 1e-6).then(|| [x / l, z / l])
}

/// chairSeatOf: the seat on a chair. `matrix` its model's (column-major 4x4; None reads as the identity's columns),
/// `probe(x, z, from_y)` the first surface straight down, `from` where the sitter stands.
pub fn chair_seat_of(
    aabb: &Aabb,
    matrix: Option<&[f64]>,
    probe: impl Fn(f64, f64, f64) -> Option<f64>,
    from: Option<[f64; 3]>,
) -> ChairSeat {
    let floor_y = aabb.min[1];
    let (cx, cz) = ((aabb.min[0] + aabb.max[0]) / 2.0, (aabb.min[2] + aabb.max[2]) / 2.0);
    let (hx, hz) = ((aabb.max[0] - aabb.min[0]) / 2.0, (aabb.max[2] - aabb.min[2]) / 2.0);
    let h = probe(cx, cz, floor_y + CHAIR_SEAT_MAX + CHAIR_PROBE_OVER).filter(|h| h.is_finite());
    let rise = h.map_or(f64::NAN, |h| h - floor_y);
    let seat_y = match h {
        Some(h) if rise >= CHAIR_SEAT_MIN && rise <= CHAIR_SEAT_MAX => h,
        _ => floor_y + CHAIR_SEAT_DEFAULT,
    };
    let m = |i: usize, d: f64| matrix.and_then(|m| m.get(i).copied()).unwrap_or(d);
    let ax = unit(m(0, 1.0), m(2, 0.0)).unwrap_or([1.0, 0.0]);
    let az = unit(m(8, 0.0), m(10, 1.0)).unwrap_or([0.0, 1.0]);
    let sides = [ax, [-ax[0], -ax[1]], az, [-az[0], -az[1]]];
    let (mut back, mut back_h) = (None, seat_y + CHAIR_BACK_RISE);
    let top_y = aabb.max[1] + CHAIR_PROBE_OVER;
    for s in sides {
        let half = s[0].abs() * hx + s[1].abs() * hz;
        for k in CHAIR_BACK_REACHES {
            if let Some(y) = probe(cx + s[0] * half * k, cz + s[1] * half * k, top_y).filter(|y| y.is_finite()) {
                if y > back_h {
                    back_h = y;
                    back = Some(s);
                }
            }
        }
    }
    let face = match back {
        Some(b) => [-b[0], -b[1]],
        None => {
            let (fx, fz) = from.map_or((cx, cz), |f| (f[0], f[2]));
            let to = unit(fx - cx, fz - cz).unwrap_or(az);
            let dot = |s: [f64; 2]| s[0] * to[0] + s[1] * to[1];
            sides.iter().skip(1).fold(sides[0], |best, &s| if dot(s) > dot(best) { s } else { best })
        }
    };
    let feet_y = (floor_y - SEAT_ANKLE).max(seat_y - SEATED_HIP_HEIGHT);
    ChairSeat {
        feet: [cx, feet_y, cz],
        yaw: jsmath::atan2(face[0], face[1]),
        top: CHAIR_LAP_TOP,
        eye: [cx, feet_y + SEATED_EYE_HEIGHT, cz],
        pitch: 0.0,
        seat_y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chair_with_a_back_faces_away_from_it() {
        let b = Aabb { min: [0.0, 0.0, 0.0], max: [0.5, 1.0, 0.5] };
        // seat at 0.45, a back on the +z side up to 1.0
        let probe = |_x: f64, z: f64, _from: f64| Some(if z > 0.4 { 1.0 } else { 0.45 });
        let s = chair_seat_of(&b, None, probe, None);
        assert_eq!(s.seat_y, 0.45);
        assert!((s.yaw.abs() - std::f64::consts::PI).abs() < 1e-12, "faces -z");
        let none = chair_seat_of(&b, None, |_, _, _| None, Some([5.0, 0.0, 0.25]));
        assert_eq!((none.seat_y, none.yaw), (CHAIR_SEAT_DEFAULT, std::f64::consts::FRAC_PI_2));
        assert!(is_chair_model(41122) && !is_chair_model(41101) && chair_kind(43307) == Some("bench"));
    }
}
