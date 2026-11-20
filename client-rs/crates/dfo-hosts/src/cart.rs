//! The horse cart and wagon as they are drawn (src/scenes/horseCartPool.js over src/systems/horse/horseCartLaw.js and
//! src/systems/horse/horseCart.js): the horse's eight-way billboard (five drawn views, three mirrored), its walk clock, and each wheel
//! rolled by its own contact's travel. Where the wagon and its horse stand is the motion's (the runtime and the
//! server); this module turns a pose it is handed into what the eye sees.

use dfo_js::round as js_round;

/// The horse art (the mod's 45 pictures) on the texture map: `hcc` archive, `h<view>` a standing view,
/// `w<view>#<frame>` a walk frame.
pub const HORSE_ARCHIVE: &str = "hcc";
/// The world's scale (src/world/meshReader.js GLOBAL_SCALE): metres a Daggerfall unit.
const GLOBAL_SCALE: f64 = 0.025;
/// StationaryHorseVisual's picture size, pixels; the walk set is one row taller.
pub const HORSE_SPRITE_WIDTH: f64 = 121.0;
pub const HORSE_SPRITE_HEIGHT: f64 = 94.0;
pub const HORSE_WALK_SPRITE_HEIGHT: f64 = 95.0;
pub const HORSE_WALK_FRAMES: u32 = 8;
pub const ORIENTATION_COUNT: i32 = 8;
pub const DEGREES_PER_ORIENTATION: f64 = 45.0;
pub const BASELINE_FPS: f64 = 6.0;
pub const MIN_MOVING_FPS: f64 = 4.0;
pub const MAX_MOVING_FPS: f64 = 9.0;
pub const IDLE_FPS: f64 = 2.0;
pub const IDLE_FRAME_A: u32 = 5;
pub const IDLE_FRAME_B: u32 = 6;
pub const BASELINE_MOVEMENT_SPEED: f64 = 2.8;
pub const START_WALKING_SPEED: f64 = 0.08;
pub const STOP_WALKING_SPEED: f64 = 0.03;
pub const WHEEL_ROTATION_SIGN: f64 = 1.0;
/// Unity's Mathf.Epsilon, the mod's own zero test.
const MATHF_EPSILON: f64 = 1.401298e-45;

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalized(v: V3) -> V3 {
    let l = dot(v, v).sqrt();
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// src/world/quat.js quatRotate: `v` turned by the unit quaternion `q` [x, y, z, w].
pub fn quat_rotate(q: [f64; 4], v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let uv = cross(u, v);
    let uuv = cross(u, uv);
    [0, 1, 2].map(|k| v[k] + 2.0 * (q[3] * uv[k] + uuv[k]))
}

/// src/systems/horse/horseFollow.js yawed: `v` turned `deg` degrees about the up axis.
pub fn yawed(v: V3, deg: f64) -> V3 {
    let (s, c) = (deg * std::f64::consts::PI / 180.0).sin_cos();
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

/// calculateHorseOrientation: 0 with the camera straight ahead of the horse, 4 behind; the cross's sign picks the side.
pub fn horse_orientation(camera: V3, horse: V3, forward: V3) -> i32 {
    let to_camera = [camera[0] - horse[0], 0.0, camera[2] - horse[2]];
    let fwd = [forward[0], 0.0, forward[2]];
    if dot(to_camera, to_camera) <= MATHF_EPSILON || dot(fwd, fwd) <= MATHF_EPSILON {
        return 0;
    }
    let (tc, f) = (normalized(to_camera), normalized(fwd));
    let d = (dot(tc, tc) * dot(f, f)).sqrt();
    let mut angle =
        if d > 1e-15 { (dot(tc, f) / d).clamp(-1.0, 1.0).acos() * 180.0 / std::f64::consts::PI } else { 0.0 };
    let cross_y = tc[2] * f[0] - tc[0] * f[2];
    if cross_y.abs() > MATHF_EPSILON {
        angle *= -cross_y.signum();
    } else if dot(tc, f) < 0.0 {
        angle = 180.0;
    }
    ((-js_round(angle / DEGREES_PER_ORIENTATION)) as i32 + ORIENTATION_COUNT) % ORIENTATION_COUNT
}

/// horseViewFor: the drawn view (0..4) for an orientation and whether it is mirrored.
pub fn horse_view(orientation: i32) -> Option<(u32, bool)> {
    match orientation {
        0..=4 => Some((orientation as u32, false)),
        5..=7 => Some(((8 - orientation) as u32, true)),
        _ => None,
    }
}

/// walkFramesPerSecond: the walk's rate at a ground speed (m/s).
pub fn walk_frames_per_second(speed: f64) -> f64 {
    (BASELINE_FPS * speed.max(0.0) / BASELINE_MOVEMENT_SPEED).clamp(MIN_MOVING_FPS, MAX_MOVING_FPS)
}

/// idleFrame: a standing horse's two frames, alternating at IDLE_FPS.
pub fn idle_frame(idle_seconds: f64) -> u32 {
    if ((idle_seconds.max(0.0) * IDLE_FPS).floor() as i64) & 1 != 0 {
        IDLE_FRAME_B
    } else {
        IDLE_FRAME_A
    }
}

/// The billboard's walk clock (StationaryHorseBillboard's state).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HorseWalk {
    pub walking: bool,
    pub animation_accumulator: f64,
    pub idle_accumulator: f64,
    pub frame: u32,
}

/// stepHorseWalk: the start/stop hysteresis, the frame advanced at the speed's rate, the idle alternation.
pub fn step_horse_walk(s: HorseWalk, speed: f64, dt: f64) -> HorseWalk {
    let was = s.walking;
    let walking = if was { speed > STOP_WALKING_SPEED } else { speed > START_WALKING_SPEED };
    let mut n = HorseWalk { walking, ..s };
    if walking {
        if !was {
            (n.animation_accumulator, n.frame, n.idle_accumulator) = (0.0, 0, 0.0);
        }
        let frame_duration = 1.0 / walk_frames_per_second(speed);
        n.animation_accumulator += dt;
        while n.animation_accumulator >= frame_duration {
            n.animation_accumulator -= frame_duration;
            n.frame = (n.frame + 1) % HORSE_WALK_FRAMES;
        }
    } else {
        n.animation_accumulator = 0.0;
        n.idle_accumulator = if was { 0.0 } else { n.idle_accumulator + dt };
        n.frame = idle_frame(n.idle_accumulator);
    }
    n
}

/// One horse billboard: its record name in HORSE_ARCHIVE and its size (m). A mirrored view is a negative width.
#[derive(Clone, Debug, PartialEq)]
pub struct HorseFlat {
    pub record: String,
    pub size: [f64; 2],
}

/// poseHorseBatch: the horse's picture as `camera` sees it. `look_suffix` is src/systems/horse/horseCoats.js lookSuffix (`~<code>` or
/// empty), `grow` the rig's grow under the Overworld.
pub fn horse_flat(
    camera: V3,
    horse: V3,
    forward: V3,
    walk: Option<u32>,
    look_suffix: &str,
    grow: f64,
) -> Option<HorseFlat> {
    let (view, flip) = horse_view(horse_orientation(camera, horse, forward))?;
    let (record, h) = match walk {
        Some(frame) => (format!("w{view}#{frame}{look_suffix}"), HORSE_WALK_SPRITE_HEIGHT),
        None => (format!("h{view}{look_suffix}"), HORSE_SPRITE_HEIGHT),
    };
    let w = HORSE_SPRITE_WIDTH * GLOBAL_SCALE;
    Some(HorseFlat { record, size: [if flip { -w } else { w } * grow, h * GLOBAL_SCALE * grow] })
}

/// One wheel on its wagon: its pivot in the wagon's frame, its radius, and whether it turns with the bogie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    pub pivot: V3,
    pub radius: f64,
    pub front: bool,
}

/// Where a wheel meets the ground and the way it rolls, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub p: V3,
    pub h: V3,
}

/// steeredLocal: `local` with the bogie turned `steer` degrees about its kingpin.
pub fn steered_local(kingpin: V3, local: V3, steer: f64) -> V3 {
    if steer == 0.0 {
        return local;
    }
    let d = yawed([local[0] - kingpin[0], 0.0, local[2] - kingpin[2]], steer);
    [kingpin[0] + d[0], local[1], kingpin[2] + d[2]]
}

/// wheelContacts: each wheel's contact (a radius under its pivot) and heading (the bogie's for a front wheel), for a
/// wagon drawn at `position` / `rotation` with its bogie (kingpin, if it has one) at `steer` degrees.
pub fn wheel_contacts(
    wheels: &[Wheel],
    kingpin: Option<V3>,
    position: V3,
    rotation: [f64; 4],
    steer: f64,
) -> Vec<Contact> {
    wheels
        .iter()
        .map(|wh| {
            let c = [wh.pivot[0], wh.pivot[1] - wh.radius, wh.pivot[2]];
            let turned = wh.front && kingpin.is_some();
            let local = match kingpin {
                Some(k) if turned => steered_local(k, c, steer),
                _ => c,
            };
            let r = quat_rotate(rotation, local);
            let fwd = if turned { yawed([0.0, 0.0, 1.0], steer) } else { [0.0, 0.0, 1.0] };
            Contact { p: [0, 1, 2].map(|k| position[k] + r[k]), h: quat_rotate(rotation, fwd) }
        })
        .collect()
}

/// signedLongitudinalTravel: the step along the mean of the two headings.
pub fn signed_longitudinal_travel(displacement: V3, previous: V3, current: V3) -> f64 {
    let mut axis = [0, 1, 2].map(|k| previous[k] + current[k]);
    if dot(axis, axis) <= MATHF_EPSILON {
        axis = if dot(current, current) > MATHF_EPSILON { current } else { previous };
    }
    if dot(axis, axis) <= MATHF_EPSILON {
        return 0.0;
    }
    dot(displacement, normalized(axis))
}

/// wheelRotationDegrees: the turn a travel rolls a wheel of this radius.
pub fn wheel_rotation_degrees(signed_distance: f64, radius: f64) -> f64 {
    if radius <= MATHF_EPSILON {
        0.0
    } else {
        WHEEL_ROTATION_SIGN * signed_distance / radius * (180.0 / std::f64::consts::PI)
    }
}

/// wrapWheelAngle: into -180..180.
pub fn wrap_wheel_angle(a: f64) -> f64 {
    let r = a + 180.0;
    r - (r / 360.0).floor() * 360.0 - 180.0
}

/// rolledAngles: each wheel's next angle off its own contact's travel along its own heading over its own radius (a
/// wheel with no contact last time keeps its angle).
pub fn rolled_angles(angles: &[f64], before: &[Contact], now: &[Contact], wheels: &[Wheel]) -> Vec<f64> {
    now.iter()
        .enumerate()
        .map(|(i, c)| {
            let a = angles.get(i).copied().unwrap_or(0.0);
            let (Some(b), Some(w)) = (before.get(i), wheels.get(i)) else { return a };
            let step = [0, 1, 2].map(|k| c.p[k] - b.p[k]);
            wrap_wheel_angle(a + wheel_rotation_degrees(signed_longitudinal_travel(step, b.h, c.h), w.radius))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V3, b: V3) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1e-12)
    }

    #[test]
    fn the_horse_faces_the_eye_in_eight_views() {
        // node: calculateHorseOrientation from these cameras, the horse at the origin facing +z.
        let cams =
            [[0.0, 0.0, 5.0], [5.0, 0.0, 0.0], [-5.0, 0.0, 0.0], [0.0, 0.0, -5.0], [3.0, 0.0, 3.0], [-3.0, 0.0, -3.2]];
        let got: Vec<i32> = cams.iter().map(|&c| horse_orientation(c, [0.0; 3], [0.0, 0.0, 1.0])).collect();
        assert_eq!(got, vec![0, 6, 2, 4, 7, 3]);
        assert_eq!(horse_view(6), Some((2, true)));
        assert_eq!(horse_view(3), Some((3, false)));
        let f = horse_flat([5.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], Some(3), "~2", 1.0).unwrap();
        assert_eq!(f.record, "w2#3~2");
        assert_eq!(f.size, [-121.0 * 0.025, 95.0 * 0.025]);
        assert_eq!(horse_flat([0.0, 0.0, 5.0], [0.0; 3], [0.0, 0.0, 1.0], None, "", 2.0).unwrap().record, "h0");
    }

    #[test]
    fn the_walk_clock_matches_the_js() {
        assert_eq!(walk_frames_per_second(2.8), 5.999999999999999);
        assert_eq!((walk_frames_per_second(1.0), walk_frames_per_second(10.0)), (4.0, 9.0));
        assert_eq!((idle_frame(0.6), idle_frame(1.1)), (6, 5));
        let s = step_horse_walk(HorseWalk { frame: 5, ..Default::default() }, 2.8, 0.4);
        assert_eq!((s.walking, s.frame), (true, 2));
        assert!((s.animation_accumulator - 0.06666666666666665).abs() < 1e-15);
        let s = step_horse_walk(
            HorseWalk { walking: true, animation_accumulator: 0.1, frame: 7, ..Default::default() },
            0.02,
            0.1,
        );
        assert_eq!(s, HorseWalk { walking: false, animation_accumulator: 0.0, idle_accumulator: 0.0, frame: 5 });
    }

    // The pinned numbers are the JS's own prints, not the std constants they sit next to.
    #[allow(clippy::approx_constant)]
    #[test]
    fn each_wheel_rolls_by_its_own_travel() {
        assert_eq!((wrap_wheel_angle(190.0), wrap_wheel_angle(-540.0)), (-170.0, -180.0));
        assert_eq!(wheel_rotation_degrees(1.0, 0.5), 114.59155902616465);
        assert_eq!(signed_longitudinal_travel([1.0, 0.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), 1.414213562373095);
        // node: wheelContacts and rolledAngles for the classic pair yawed 45 degrees, moved (0.1, 0, 0.2).
        let pair = [
            Wheel { pivot: [-0.6, 0.5, 0.0], radius: 0.5, front: false },
            Wheel { pivot: [0.6, 0.5, 0.0], radius: 0.5, front: false },
        ];
        let q = [0.0, (std::f64::consts::PI / 8.0).sin(), 0.0, (std::f64::consts::PI / 8.0).cos()];
        let b = wheel_contacts(&pair, None, [0.0; 3], q, 0.0);
        assert!(close(b[0].p, [-0.42426406871192845, 0.0, 0.4242640687119285]));
        assert!(close(b[0].h, [0.7071067811865476, 0.0, 0.7071067811865475]));
        let n = wheel_contacts(&pair, None, [0.1, 0.0, 0.2], q, 0.0);
        let a = rolled_angles(&[10.0, 170.0], &b, &n, &pair);
        assert!((a[0] - 34.30854053624188).abs() < 1e-12 && (a[1] + 165.69145946375818).abs() < 1e-12);
        // A four-wheeler's front wheel turns with the bogie about its kingpin.
        let four = [
            Wheel { pivot: [-0.7, 0.4, 1.5], radius: 0.4, front: true },
            Wheel { pivot: [0.7, 0.5, -1.0], radius: 0.5, front: false },
        ];
        let c = wheel_contacts(&four, Some([0.0, 0.4, 1.5]), [1.0, 0.0, 2.0], q, 20.0);
        assert!(close(c[0].p, [1.7648273885613317, 0.0, 3.695075622705476]));
        assert!(close(c[0].h, [0.90630778703665, 0.0, 0.4226182617406995]));
        assert!(close(c[1].p, [0.7878679656440356, 0.0, 0.7979184719828694]));
    }
}
