//! The aim camera (src/scenes/naval/aimCamera.js): where the helm's eye stands while a battery is laid. A broadside eases
//! the eye out past the battery's ports, up over them and toward the stern; the bow chasers and the stern guns stand it
//! over that end, clear of her own canvas. The eye never stands inside a ship alongside. The aim itself (which side is
//! laid, the solution) is dfo-sea's.

use dfo_sea::ballistics::{flat_unit, segment_box_entry, to_box_local, OrientedBox};
use dfo_sea::gunnery::{battery_of, quat_rotate};

/// The broadside's eye: this far out past the ports, this far up and this far toward the stern (metres).
pub const AIM_CAM_OUT: f64 = 4.0;
pub const AIM_CAM_UP: f64 = 5.5;
pub const AIM_CAM_AFT: f64 = 3.0;
/// The ease's time constant (seconds).
pub const AIM_CAM_TAU: f64 = 0.22;
/// How far short of another ship's side the eye stops, and how far clear of her own canvas it stands.
pub const AIM_CAM_CLEAR: f64 = 1.2;
/// Over the bow chasers the eye stands at least this far past them along her keel.
pub const AIM_CAM_AHEAD: f64 = 4.0;

const UP: [f64; 3] = [0.0, 1.0, 0.0];

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How far along the unit direction `d` an oriented box reaches (`reachAlong`).
pub fn reach_along(b: &OrientedBox, d: [f64; 3]) -> f64 {
    dot(b.c, d) + dot(b.ax, d).abs() * b.h[0] + dot(b.ay, d).abs() * b.h[1] + dot(b.az, d).abs() * b.h[2]
}

fn inside(b: &OrientedBox, p: [f64; 3], pad: f64) -> bool {
    let l = to_box_local(b, p);
    (0..3).all(|k| l[k].abs() <= b.h[k] + pad)
}

/// The eye over an end (`endEye`), before a ship alongside is asked: `c` the battery's middle, `fwd` her keel's way
/// (flat, unit), `own` her hull's box and her canvas's.
pub fn end_eye(side: &str, c: [f64; 3], fwd: [f64; 3], own: &[OrientedBox]) -> [f64; 3] {
    if side == "bow" {
        let along = own.iter().map(|b| reach_along(b, fwd) + AIM_CAM_CLEAR).fold(dot(c, fwd) + AIM_CAM_AHEAD, f64::max);
        let k = along - dot(c, fwd);
        return [c[0] + fwd[0] * k, c[1] + AIM_CAM_UP, c[2] + fwd[2] * k];
    }
    let mut p = [c[0], c[1] + AIM_CAM_UP, c[2]];
    for _ in 0..=own.len() {
        let over: Vec<&OrientedBox> = own.iter().filter(|b| inside(b, p, AIM_CAM_CLEAR)).collect();
        if over.is_empty() {
            break;
        }
        p[1] = over.iter().map(|b| reach_along(b, UP) + AIM_CAM_CLEAR).fold(f64::NEG_INFINITY, f64::max);
    }
    p
}

/// What the aim camera reads of the frame.
pub struct AimFrame<'a> {
    /// The AimCamera setting, the attack held at an armed helm, her guns not silent: the side laid, else None.
    pub laid: Option<&'a str>,
    /// My boat at the helm: her hull, her root's place and rotation.
    pub boat: Option<(i64, [f64; 3], [f64; 4])>,
    /// Her own hull's box and her canvas's.
    pub own: &'a [OrientedBox],
    /// The hull boxes of the ships about her.
    pub alongside: &'a [OrientedBox],
}

/// The aim camera's ease (`createAimCamera`).
#[derive(Clone, Debug, Default)]
pub struct AimCamera {
    k: f64,
    side: Option<String>,
    local: Option<[f64; 3]>,
}

impl AimCamera {
    /// The frame's eye: `own_eye` eased toward the laid battery's own while one is laid, and home after.
    pub fn eye(&mut self, own_eye: [f64; 3], dt: f64, f: &AimFrame) -> [f64; 3] {
        let want = f.boat.and(f.laid);
        if let Some(s) = want {
            self.side = Some(s.to_string());
        }
        let step = 1.0 - (-dt.max(0.0) / AIM_CAM_TAU).exp();
        self.k += (if want.is_some() { 1.0 } else { 0.0 } - self.k) * step;
        if want.is_none() && self.k < 1e-3 {
            *self = AimCamera::default();
        }
        let (Some((hull, position, rotation)), Some(side)) = (f.boat, self.side.clone()) else { return own_eye };
        if self.k <= 0.0 {
            return own_eye;
        }
        let Some((_, muzzles)) = battery_of(hull, &side) else { return own_eye };
        let to_world = |p: [f64; 3]| {
            let r = quat_rotate(rotation, p);
            [position[0] + r[0], position[1] + r[1], position[2] + r[2]]
        };
        let n = muzzles.len() as f64;
        let c = muzzles
            .iter()
            .map(|m| to_world(*m))
            .fold([0.0; 3], |a, m| [a[0] + m[0] / n, a[1] + m[1] / n, a[2] + m[2] / n]);
        let side_dir = match side.as_str() {
            "starboard" => [1.0, 0.0, 0.0],
            "port" => [-1.0, 0.0, 0.0],
            "bow" => [0.0, 0.0, 1.0],
            _ => [0.0, 0.0, -1.0],
        };
        let fire = flat_unit(quat_rotate(rotation, side_dir)).unwrap_or([1.0, 0.0, 0.0]);
        let fwd = flat_unit(quat_rotate(rotation, [0.0, 0.0, 1.0])).unwrap_or([0.0, 0.0, 1.0]);
        let mut at = if side == "bow" || side == "stern" {
            end_eye(&side, c, fwd, f.own)
        } else {
            [
                c[0] + fire[0] * AIM_CAM_OUT - fwd[0] * AIM_CAM_AFT,
                c[1] + AIM_CAM_UP,
                c[2] + fire[2] * AIM_CAM_OUT - fwd[2] * AIM_CAM_AFT,
            ]
        };
        let clear = f
            .alongside
            .iter()
            .filter_map(|b| segment_box_entry(c, at, b, AIM_CAM_CLEAR).map(|h| h.0))
            .fold(1.0, f64::min);
        if clear < 1.0 {
            at = [c[0] + (at[0] - c[0]) * clear, c[1] + (at[1] - c[1]) * clear, c[2] + (at[2] - c[2]) * clear];
        }
        // from one battery's place to the next, eased in her own frame
        let inv = [-rotation[0], -rotation[1], -rotation[2], rotation[3]];
        let local = quat_rotate(inv, [at[0] - position[0], at[1] - position[1], at[2] - position[2]]);
        let eased = match self.local {
            Some(l) => {
                [l[0] + (local[0] - l[0]) * step, l[1] + (local[1] - l[1]) * step, l[2] + (local[2] - l[2]) * step]
            }
            None => local,
        };
        self.local = Some(eased);
        let at = to_world(eased);
        let k = self.k * self.k * (3.0 - 2.0 * self.k);
        [
            own_eye[0] + (at[0] - own_eye[0]) * k,
            own_eye[1] + (at[1] - own_eye[1]) * k,
            own_eye[2] + (at[2] - own_eye[2]) * k,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box(c: [f64; 3], h: [f64; 3]) -> OrientedBox {
        OrientedBox { c, ax: [1.0, 0.0, 0.0], ay: [0.0, 1.0, 0.0], az: [0.0, 0.0, 1.0], h }
    }

    #[test]
    fn the_bow_eye_clears_her_canvas() {
        let own = [unit_box([0.0, 5.0, 10.0], [1.0, 1.0, 3.0])];
        // her bowsprit reaches 13 m: the eye stands 14.2 m along, 5.5 m up
        let e = end_eye("bow", [0.0, 2.0, 8.0], [0.0, 0.0, 1.0], &own);
        assert_eq!(e, [0.0, 7.5, 14.2]);
        // the stern: straight over the rail, lifted over a sail it would stand in
        let sail = [unit_box([0.0, 7.0, -8.0], [2.0, 2.0, 2.0])];
        let e = end_eye("stern", [0.0, 2.0, -8.0], [0.0, 0.0, 1.0], &sail);
        assert_eq!(e, [0.0, 10.2, -8.0]);
    }

    #[test]
    fn the_eye_eases_out_and_home() {
        let mut cam = AimCamera::default();
        let boat = Some((2, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]));
        let laid = AimFrame { laid: Some("starboard"), boat, own: &[], alongside: &[] };
        let home = [0.0, 3.0, 0.0];
        let mut e = home;
        for _ in 0..200 {
            e = cam.eye(home, 0.05, &laid);
        }
        // the Small Ship's starboard battery: the eye out past her ports and up over them
        assert!(e[0] > AIM_CAM_OUT, "{e:?}");
        let idle = AimFrame { laid: None, boat, own: &[], alongside: &[] };
        for _ in 0..200 {
            e = cam.eye(home, 0.05, &idle);
        }
        assert_eq!(e, home);
    }

    #[test]
    fn the_eased_eye_matches_the_js() {
        // createAimCamera over the Small Ship turned 0.6 rad at (5, 0, -3), ten frames of 0.05 s, from Node
        let mut cam = AimCamera::default();
        let rot = [0.0, 0.3f64.sin(), 0.0, 0.3f64.cos()];
        let f = AimFrame { laid: Some("starboard"), boat: Some((2, [5.0, 0.0, -3.0], rot)), own: &[], alongside: &[] };
        let mut e = [0.0; 3];
        for _ in 0..10 {
            e = cam.eye([0.0, 3.0, 0.0], 0.05, &f);
        }
        let want = [10.802959848580512, 7.602814316885589, -11.309516172776316];
        for k in 0..3 {
            assert!((e[k] - want[k]).abs() < 1e-12, "{e:?}");
        }
    }
}
