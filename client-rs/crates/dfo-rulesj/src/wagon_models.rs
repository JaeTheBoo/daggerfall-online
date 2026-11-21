//! The wagons' rules beside their geometry (src/world/wagonModels.js): each kind's measures, the cart's tilt on its
//! axle, the team's sides and the traces' roots, the driver's bench seat, the passengers' seats, the caravan's door,
//! the cargo a wagon's fullness shows, a driven rig's grow under the overworld, and a point under the cart's hitched
//! tilt. The geometry, the pictures and the icon are dfo-scene `wagons::model`'s (DRAWING); the bakes' fetch is WIRING.

use dfo_actors::player::seat::SEATED_HIP_HEIGHT;
use dfo_motor::jsmath::{cos, hypot3, sin};
use dfo_scene::prefab::node::{quat_multiply, quat_rotate};
use dfo_scene::wagons::model::cart_rest_pitch_deg;
use dfo_trades::horse::wagon_parts::CARGO_DEFINITIONS;
use dfo_travel::wagon::{valid_wagon_kind, WAGON_KINDS};

type V3 = [f64; 3];
type Quat = [f64; 4];

/// LIFT: every part lifted down the mod's metre (NORMAL_GROUND_OFFSET).
pub const LIFT: f64 = 1.0;

/// MEASURED: a kind's measures in its frame (metres, before the lift).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub axle_y: f64,
    pub floor_y: f64,
    pub inner_x: f64,
    pub side_x: f64,
    pub bed_z: [f64; 2],
    pub front_z: f64,
    /// the cart's bottom, front and back (y, z)
    pub bottom: Option<([f64; 2], [f64; 2])>,
    pub front_axle: Option<V3>,
    pub rear_z: Option<f64>,
    pub end_top_y: Option<f64>,
    /// the driver's hips on the front bench (y, z)
    pub bench: Option<[f64; 2]>,
}

/// MEASURED[kind].
// the cart's front is 3.14 m, measured, not pi
#[allow(clippy::approx_constant)]
pub fn measured(kind: &str) -> Option<Measured> {
    let four = |floor_y, bed_z, front_z, rear_z, end_top_y, bench| Measured {
        axle_y: 0.7811,
        floor_y,
        inner_x: 1.2,
        side_x: 1.36,
        bed_z,
        front_z,
        bottom: None,
        front_axle: Some([0.0, 0.824, 3.8659]),
        rear_z,
        end_top_y,
        bench: Some(bench),
    };
    match kind {
        "cart" => Some(Measured {
            axle_y: 0.5445,
            floor_y: 0.69,
            inner_x: 1.0543,
            side_x: 1.1589,
            bed_z: [-0.37, 2.2],
            front_z: 3.14,
            bottom: Some(([0.1452, 2.1778], [0.6201, -0.4852])),
            front_axle: None,
            rear_z: None,
            end_top_y: None,
            bench: None,
        }),
        "openWagon" => Some(four(1.0142, [-0.6, 5.0], 5.65, None, None, [1.54, 5.28])),
        "caravan" => Some(four(0.9425, [-0.7077, 5.1164], 6.25, Some(-0.7077), Some(3.5166), [2.476, 5.49])),
        _ => None,
    }
}

/// TEAM: a horse's frame for the pair's pole, yoke and trees, and the cart's traces.
pub const TEAM_SIDE: f64 = 0.65;
pub const TEAM_COLLAR: V3 = [0.24, 1.35, 0.75];
pub const TEAM_BIT: V3 = [0.0, 1.7, 1.3];
pub const TREE_BACK: f64 = 1.55;
pub const TREE_Y: f64 = 0.92;
pub const TREE_HALF: f64 = 0.3;
pub const CART_TRACE: V3 = [0.57, 0.62, 2.2];
pub const POLE_TIP: f64 = 0.5;
pub const YOKE_Y: f64 = 1.15;
/// DRIVER_HANDS_TOP: the reins' hands a hand's breadth over the seated lap.
pub const DRIVER_HANDS_TOP: f64 = SEATED_HIP_HEIGHT + 0.11;
/// SHELL_CLEAR_M: how far over a bench wagon's top the third-person camera's pivot stands.
pub const SHELL_CLEAR_M: f64 = 0.35;
/// RIG_READ_M: how long a driven rig reads, grown by the traveller's grow.
pub const RIG_READ_M: f64 = 4.0;

/// quat.js quatAngleAxis on V8's sin and cos.
fn quat_angle_axis(deg: f64, axis: V3) -> Quat {
    let l = hypot3(axis[0], axis[1], axis[2]);
    let a = if l > 0.0 { [axis[0] / l, axis[1] / l, axis[2] / l] } else { [0.0; 3] };
    let h = (deg * std::f64::consts::PI) / 180.0 / 2.0;
    let s = sin(h);
    [a[0] * s, a[1] * s, a[2] * s, cos(h)]
}

/// teamSidesOf: each horse's x across the hitch (a pair either side, one on the pole's line).
pub fn team_sides_of(kind: &str) -> Vec<f64> {
    if valid_wagon_kind(kind).is_some_and(|k| k.horses == 2) {
        vec![-TEAM_SIDE, TEAM_SIDE]
    } else {
        vec![0.0]
    }
}

/// driverSeatFor: the driver's seat on a kind's front bench (the lifted frame); none where it has no bench.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub feet: V3,
    pub yaw: f64,
}
pub fn driver_seat_for(kind: &str) -> Option<Seat> {
    let [y, z] = measured(kind)?.bench?;
    Some(Seat { feet: [0.0, y - SEATED_HIP_HEIGHT - LIFT, z], yaw: 0.0 })
}

/// fromLevel: a point of the cart's level frame in its drawn (tipped) one; every other kind's frames are one.
fn from_level(kind: &str, p: V3) -> V3 {
    if kind != "cart" {
        return p;
    }
    let pivot_y = measured("cart").map_or(0.0, |m| m.axle_y) - LIFT;
    let q = quat_angle_axis(cart_rest_pitch_deg(), [1.0, 0.0, 0.0]);
    let r = quat_rotate(q, [p[0], p[1] - pivot_y, p[2]]);
    [r[0], r[1] + pivot_y, r[2]]
}

/// A trace's root: the team's horse, its side (-1 left, +1 right), where it meets the wagon, on the bogie or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceRoot {
    pub horse: usize,
    pub side: f64,
    pub point: V3,
    pub on_bogie: bool,
}

/// traceRootsOf: where each trace meets the wagon (the lifted frame).
pub fn trace_roots_of(kind: &str) -> Vec<TraceRoot> {
    let Some(k) = valid_wagon_kind(kind) else { return Vec::new() };
    let mut out = Vec::new();
    if kind == "cart" {
        let [x, y, z] = CART_TRACE;
        for s in [-1.0, 1.0] {
            out.push(TraceRoot { horse: 0, side: s, point: from_level(kind, [s * x, y - LIFT, z]), on_bogie: false });
        }
        return out;
    }
    for (i, hx) in team_sides_of(kind).into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            let point = [hx + s * TREE_HALF, TREE_Y - LIFT, k.hitch - TREE_BACK - 0.04];
            out.push(TraceRoot { horse: i, side: s, point, on_bogie: true });
        }
    }
    out
}

/// A cargo piece in a wagon's bed (the lifted frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CargoPiece {
    pub threshold: u32,
    pub model_id: u32,
    pub scale: V3,
    pub position: V3,
    pub rotation: Quat,
}

/// cargoFor: WagonCargoVisual's twelve pieces moved into this wagon's bed; none in the caravan. The JS throws for a
/// kind it does not know; here that kind carries none.
pub fn cargo_for(kind: &str) -> Vec<CargoPiece> {
    let Some(m) = measured(kind).filter(|_| kind != "caravan") else { return Vec::new() };
    let (floor, classic_mid, classic_floor) = (m.floor_y - LIFT, -0.79, -0.0175);
    let [z0, z1] = if kind == "openWagon" { [2.1, 4.6] } else { m.bed_z };
    let mid = (z0 + z1) / 2.0;
    let stretch = if kind == "openWagon" { 1.6 } else { 1.3 };
    let tilt = (kind == "cart").then(|| quat_angle_axis(cart_rest_pitch_deg(), [1.0, 0.0, 0.0]));
    CARGO_DEFINITIONS
        .iter()
        .map(|d| CargoPiece {
            threshold: d.threshold,
            model_id: d.model_id,
            scale: d.scale,
            position: from_level(
                kind,
                [
                    d.position[0] * (m.inner_x / 0.95),
                    floor + (d.position[1] - classic_floor),
                    mid + (d.position[2] - classic_mid) * stretch,
                ],
            ),
            rotation: tilt.map_or(d.rotation, |t| quat_multiply(t, d.rotation)),
        })
        .collect()
}

/// seatsFor: where a passenger sits in the bed (the lifted frame), two a side along its back half, facing across.
pub fn seats_for(kind: &str) -> Vec<Seat> {
    let n = valid_wagon_kind(kind).map_or(0, |k| usize::from(k.seats));
    let Some(m) = measured(kind).filter(|_| n > 0) else { return Vec::new() };
    let (y, x) = (m.floor_y - LIFT, m.inner_x - 0.38);
    [[-x, 0.1, 90.0], [x, 0.1, -90.0], [-x, 1.2, 90.0], [x, 1.2, -90.0]]
        .iter()
        .take(n)
        .map(|[sx, z, yaw]| Seat { feet: [*sx, y, *z], yaw: *yaw })
        .collect()
}

/// doorFor: the caravan's door: the step before its rear end (the lifted frame), facing back.
pub fn door_for(kind: &str) -> Option<Seat> {
    let m = measured(kind).filter(|_| kind == "caravan")?;
    Some(Seat { feet: [0.0, -LIFT, m.rear_z? - 1.1], yaw: 180.0 })
}

/// rigLengthOf: a driven rig end to end (m): its hitch (`hitch` where it is a positive number, else the kind's), a
/// horse's half ahead of it, the rear wheels' radius behind the axle. A kind it does not know is the cart.
pub fn rig_length_of(kind: &str, hitch: Option<f64>) -> f64 {
    let k = valid_wagon_kind(kind).unwrap_or(&WAGON_KINDS[0]);
    let h = hitch.filter(|h| h.is_finite() && *h > 0.0).unwrap_or(k.hitch);
    h + 1.3 + if k.key == "cart" { 0.57 } else { 0.8 }
}

/// rigGrowOf: how many times a driven rig is drawn under a traveller grown `g` times.
pub fn rig_grow_of(g: f64, kind: &str, hitch: Option<f64>) -> f64 {
    if g > 1.0 {
        (g * (RIG_READ_M / rig_length_of(kind, hitch)).min(1.0)).max(1.0)
    } else {
        1.0
    }
}

/// pitchedPoint: `p` of the lifted frame under the cart's hitched tilt (`pitch` degrees nose up about `axle_pivot`).
pub fn pitched_point(axle_pivot: V3, p: V3, pitch: f64) -> V3 {
    if pitch == 0.0 || pitch.is_nan() {
        return p;
    }
    let q = quat_angle_axis(-pitch, [1.0, 0.0, 0.0]);
    let r = quat_rotate(q, [p[0] - axle_pivot[0], p[1] - axle_pivot[1], p[2] - axle_pivot[2]]);
    [r[0] + axle_pivot[0], r[1] + axle_pivot[1], r[2] + axle_pivot[2]]
}
