//! `src/world/wagonModels.js`: Mac's three wagons (the bakes in `src/assets/wagons/*.json`, each in its wagon's
//! frame: metres, +x its right, +y up, +z the way it is pulled, the origin on the ground under its rear wheels'
//! centres) built into the parts the cart's presentation draws - the statics, each wheel on its own pivot and radius,
//! a four-wheeler's bogie (front axle and pole) on its kingpin, the body's box - every face wearing its picture, and
//! every part lifted down the mod's metre (NORMAL_GROUND_OFFSET), so the wheels meet the ground at y -1.
//!
//! The faces are laid on src/world/ships/galleonModel.js `benchPart`'s law (each triangle split at the part's corners on its edges,
//! a livery's faces worn on their height). A wagon's liveries are one slice each, so no face is cut at a slice's
//! height and the slabs of benchPart are not needed here.
//!
//! The rules beside the geometry are not here: the cargo (CARGO_DEFINITIONS), the passengers' seats, the door's step,
//! the driver's seat and the traces' roots are the wagon law's (systems/wagon), and the fetch and the icon's DF-LOOK
//! colours are the host's.

// `!(l2 > 1e-12)`: a NaN length is no edge, as the JS's own test reads.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::art::{tex, wagon_tile, CARAVAN_SIDE_WINDOW_U, SIDE_Y0, SIDE_Y1, WAGON_ARCHIVE};
use super::kit::{box_of_points, points_of};
use crate::makers::js::{atan2, cos, hypot, sin, PI};
use crate::makers::meshkit::{Model, Sub};
use crate::ships::bench::{
    add, box_, cross, dot, len, newell, norm, planar_uv, prism, scl, sub, BoxOpts, Geometry, MeshBench, PrismOpts, Uv,
    V3,
};
use serde::Deserialize;

/// How far down every part is lifted (src/systems/horse/horseCartLaw.js NORMAL_GROUND_OFFSET).
pub const LIFT: f64 = 1.0;
/// The bake's parts that turn with a four-wheeler's front wheels on its kingpin.
const BOGIE_ROLES: [&str; 1] = ["axleFront"];

/// One part of a wagon's bake: its points, its polygons (and their triangles), and its pivot.
#[derive(Clone, Debug, Deserialize)]
pub struct Part {
    pub role: String,
    pub positions: Vec<f64>,
    pub polygons: Vec<Vec<usize>>,
    pub triangles: Vec<usize>,
    #[serde(rename = "triangleOf")]
    pub triangle_of: Vec<usize>,
    pub origin: V3,
}

/// A wagon's bake (tools/bakeWagons.mjs).
#[derive(Clone, Debug, Deserialize)]
pub struct Bake {
    pub wagon: String,
    pub parts: Vec<Part>,
}

/// The bake of a kind (`cart`, `openWagon`, `caravan`), or None for another.
pub fn bake(kind: &str) -> Option<Bake> {
    let text = match kind {
        "cart" => include_str!("../../../../../src/assets/wagons/cart.json"),
        "openWagon" => include_str!("../../../../../src/assets/wagons/openWagon.json"),
        "caravan" => include_str!("../../../../../src/assets/wagons/caravan.json"),
        _ => return None,
    };
    serde_json::from_str(text).ok()
}

/// MEASURED: a kind's measures in its frame (before the lift).
struct Measured {
    axle_y: f64,
    floor_y: f64,
    side_x: f64,
    rear_z: f64,
    bed_front_z: f64,
    end_top_y: f64,
    front_axle: Option<V3>,
    bench: bool,
}

fn measured(kind: &str) -> Measured {
    match kind {
        "cart" => Measured {
            axle_y: 0.5445,
            floor_y: 0.69,
            side_x: 1.1589,
            rear_z: 0.0,
            bed_front_z: 2.2,
            end_top_y: 0.0,
            front_axle: None,
            bench: false,
        },
        "openWagon" => Measured {
            axle_y: 0.7811,
            floor_y: 1.0142,
            side_x: 1.36,
            rear_z: 0.0,
            bed_front_z: 5.0,
            end_top_y: 0.0,
            front_axle: Some([0.0, 0.824, 3.8659]),
            bench: true,
        },
        _ => Measured {
            axle_y: 0.7811,
            floor_y: 0.9425,
            side_x: 1.36,
            rear_z: -0.7077,
            bed_front_z: 5.1164,
            end_top_y: 3.5166,
            front_axle: Some([0.0, 0.824, 3.8659]),
            bench: true,
        },
    }
}

/// src/systems/wagon/wagonKinds.js: how far ahead of the rear axle a kind's horse is hitched (m).
fn hitch_of(kind: &str) -> f64 {
    match kind {
        "openWagon" => 7.1,
        "caravan" => 7.7,
        _ => 3.8,
    }
}

/// TEAM: the pair's pole, yoke and trees (a horse's frame, the bake's before the lift).
const TEAM_SIDE: f64 = 0.65;
const TEAM_COLLAR_X: f64 = 0.24;
const TREE_BACK: f64 = 1.55;
const TREE_Y: f64 = 0.92;
const TREE_HALF: f64 = 0.3;
const POLE_TIP: f64 = 0.5;
const YOKE_Y: f64 = 1.15;

// ── src/world/quat.js ──────────────────────────────────────────────────────────────────────────────────────────────────

fn quat_angle_axis(deg: f64, axis: V3) -> [f64; 4] {
    let l = hypot(&axis);
    let a = if l > 0.0 { [axis[0] / l, axis[1] / l, axis[2] / l] } else { [0.0; 3] };
    let h = (deg * PI) / 180.0 / 2.0;
    let s = sin(h);
    [a[0] * s, a[1] * s, a[2] * s, cos(h)]
}
fn quat_rotate(q: [f64; 4], v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let (uv, w) = (cross(u, v), q[3]);
    let uuv = cross(u, uv);
    [v[0] + 2.0 * (w * uv[0] + uuv[0]), v[1] + 2.0 * (w * uv[1] + uuv[1]), v[2] + 2.0 * (w * uv[2] + uuv[2])]
}

/// THE CART'S REST: its bottom's fall from its back edge to its front (degrees), as Mac drew it unhitched.
pub fn cart_rest_pitch_deg() -> f64 {
    let (f, b) = ([0.1452, 2.1778], [0.6201, -0.4852]);
    (atan2(b[0] - f[0], f[1] - b[1]) * 180.0) / PI
}

/// A point of the cart turned level about its axle (`about` its height; 0 turns a direction).
pub fn cart_level(p: V3, about: f64) -> V3 {
    let r = quat_rotate(quat_angle_axis(-cart_rest_pitch_deg(), [1.0, 0.0, 0.0]), [p[0], p[1] - about, p[2]]);
    [r[0], r[1] + about, r[2]]
}

/// A caravan side's u, laid from the body's middle so each window stands in the middle of its half of the side.
pub fn caravan_side_u(p: V3, n: V3) -> f64 {
    let m = measured("caravan");
    let mid = (m.rear_z + m.bed_front_z) / 2.0;
    planar_uv([p[0], p[1], p[2] - mid], n, [wagon_tile(tex::CARAVAN_SIDE)[0], 1.0])[0] + 0.5 + CARAVAN_SIDE_WINDOW_U
}

// ── the faces, textured ──────────────────────────────────────────────────────────────────────────────────────

/// How a face lies on its picture: a record and its uv, or a one-slice livery (SIDE_Y0..SIDE_Y1) and its u.
enum Skin {
    Tex(u32, Box<dyn Fn(V3) -> Uv>),
    Band(u32, Box<dyn Fn(V3) -> f64>),
}

/// wagonFaceSkin: the cart's faces (not its wheels) laid on its level frame.
fn wagon_face_skin(kind: &str, role: &str, n: V3, c: V3, pivot: Option<V3>, r: f64) -> Skin {
    if kind == "cart" && !role.starts_with("wheel") {
        let axle = measured("cart").axle_y;
        return match lay_face(kind, role, cart_level(n, 0.0), cart_level(c, axle), None, 1.0) {
            Skin::Tex(rec, uv) => Skin::Tex(rec, Box::new(move |p| uv(cart_level(p, axle)))),
            band => band,
        };
    }
    lay_face(kind, role, n, c, pivot, r)
}

fn lay_face(kind: &str, role: &str, n: V3, c: V3, pivot: Option<V3>, r: f64) -> Skin {
    let tiled = |rec: u32| {
        let tile = wagon_tile(rec);
        Skin::Tex(rec, Box::new(move |p| planar_uv(p, n, tile)))
    };
    let banded = |rec: u32| -> Skin {
        if rec == tex::CARAVAN_SIDE {
            Skin::Band(rec, Box::new(move |p| caravan_side_u(p, n)))
        } else {
            let tile = [wagon_tile(rec)[0], 1.0];
            Skin::Band(rec, Box::new(move |p| planar_uv(p, n, tile)[0]))
        }
    };
    let (up, down, side, end) = (n[1] > 0.7, n[1] < -0.7, n[0].abs() > 0.7, n[2].abs() > 0.7);
    if role.starts_with("wheel") {
        if !side {
            return tiled(tex::TYRE);
        }
        let pv = pivot.unwrap_or(c);
        return Skin::Tex(
            tex::WHEEL,
            Box::new(move |p| [0.5 + (p[2] - pv[2]) / (2.0 * r), 0.5 + (p[1] - pv[1]) / (2.0 * r)]),
        );
    }
    if role.starts_with("axle") || role.starts_with("shaft") {
        return tiled(tex::BEAM);
    }
    if role == "bench" || role == "step" {
        return tiled(if up { tex::BENCH } else { tex::BEAM });
    }
    let m = measured(kind);
    let inward = side && dot(n, sub([0.0, c[1], c[2]], c)) > 0.0;
    match kind {
        "cart" => {
            if down {
                tiled(tex::BEAM)
            } else if up && c[1] < 1.0 {
                tiled(tex::FLOOR)
            } else if up {
                tiled(tex::BEAM)
            } else {
                tiled(if inward || (end && c[2] < 0.0 && n[2] > 0.0) { tex::INNER } else { tex::SIDE })
            }
        }
        "openWagon" => {
            if down && c[1] < m.floor_y + 0.1 {
                tiled(tex::BEAM)
            } else if up && c[1] < m.floor_y + 0.1 {
                tiled(tex::FLOOR)
            } else if n[0].abs() > 0.95 && !inward && c[1] < 2.6 {
                banded(tex::OPEN_SIDE)
            } else if inward || down || (side && c[1] >= 2.6) {
                tiled(if c[1] < 1.62 && inward { tex::INNER } else { tex::TILT_INNER })
            } else if end {
                tiled(if c[1] < 2.6 { tex::SIDE } else { tex::TILT })
            } else {
                tiled(tex::TILT)
            }
        }
        _ => {
            if down {
                tiled(tex::BEAM)
            } else if end && c[1] > m.floor_y {
                let (rec, sign) = if n[2] > 0.0 { (tex::CARAVAN_FRONT, -1.0) } else { (tex::CARAVAN_REAR, 1.0) };
                Skin::Tex(
                    rec,
                    Box::new(move |p| {
                        [0.5 + (sign * p[0]) / (2.0 * m.side_x), (p[1] - m.floor_y) / (m.end_top_y - m.floor_y)]
                    }),
                )
            } else if n[0].abs() > 0.95 {
                banded(tex::CARAVAN_SIDE)
            } else {
                tiled(tex::CARAVAN_ROOF)
            }
        }
    }
}

// ── src/world/ships/galleonModel.js benchPart ────────────────────────────────────────────────────────────────────────────────

/// A part's triangles `(polygon, [a, b, c])`, each split at every corner of the part lying inside one of its edges
/// (within 2e-5 m), so a corner one face has on a shared edge the face beside it has too.
fn split_at_corners(part: &Part, pts: &[V3]) -> Vec<(usize, [V3; 3])> {
    fn on_edge(p: V3, q: V3, v: V3) -> bool {
        let d = sub(q, p);
        let l2 = dot(d, d);
        if !(l2 > 1e-12) {
            return false;
        }
        let t = dot(sub(v, p), d) / l2;
        if t <= 1e-6 || t >= 1.0 - 1e-6 {
            return false;
        }
        len(sub(add(p, scl(d, t)), v)) < 2e-5
    }
    fn split(k: usize, tri: [V3; 3], pts: &[V3], out: &mut Vec<(usize, [V3; 3])>) {
        for e in 0..3 {
            let (p, q, r) = (tri[e], tri[(e + 1) % 3], tri[(e + 2) % 3]);
            if let Some(&v) = pts.iter().find(|&&v| on_edge(p, q, v)) {
                split(k, [p, v, r], pts, out);
                split(k, [v, q, r], pts, out);
                return;
            }
        }
        out.push((k, tri));
    }
    let mut out = Vec::new();
    for (t, &k) in part.triangle_of.iter().enumerate() {
        let tri = [0, 1, 2].map(|i| pts[part.triangles[t * 3 + i]]);
        split(k, tri, pts, &mut out);
    }
    out
}

/// benchPart: a baked part's faces onto `bench`, less `offset` (a wheel's pivot), each wearing `skin(n, centre)`.
fn bench_part(bench: &mut MeshBench, part: &Part, offset: V3, skin: &dyn Fn(V3, V3) -> Skin) {
    let pts: Vec<V3> = points_of(&part.positions).into_iter().map(|p| sub(p, offset)).collect();
    let faces: Vec<(V3, Skin)> = part
        .polygons
        .iter()
        .map(|poly| {
            let ring: Vec<V3> = poly.iter().map(|&i| pts[i]).collect();
            let n = norm(newell(&ring));
            let c = scl(ring.iter().fold([0.0; 3], |a, &p| add(a, p)), 1.0 / ring.len() as f64);
            (n, skin(n, add(c, offset)))
        })
        .collect();
    for (k, [a, b, c]) in split_at_corners(part, &pts) {
        let (n, skin) = &faces[k];
        let (n, nn) = (*n, Some([*n; 3]));
        match skin {
            Skin::Tex(rec, uv) => {
                let uv = |p: V3| uv(add(p, offset));
                bench.tri(*rec, a, b, c, uv(a), uv(b), uv(c), Some(n), nn);
            }
            Skin::Band(rec, u) => {
                // bandPiece, one slice: v up the livery's height, held at its ends.
                let h = SIDE_Y1 - SIDE_Y0;
                let y0 = SIDE_Y1 - h;
                let uv = |p: V3| {
                    let w = add(p, offset);
                    [u(w), ((w[1] - y0) / h).clamp(0.0, 1.0)]
                };
                bench.tri(*rec, a, b, c, uv(a), uv(b), uv(c), Some(n), nn);
            }
        }
    }
}

// ── the parts ────────────────────────────────────────────────────────────────────────────────────────────────

/// A finished geometry moved down the lift (its box with it); positions kept f32, as the JS's Float32Array.
fn lifted(mut g: Geometry) -> Geometry {
    for y in g.model.positions.iter_mut().skip(1).step_by(3) {
        *y = (*y as f64 - LIFT) as f32;
    }
    g.center[1] -= LIFT;
    g
}

/// The pole a four-wheeler is drawn by: from its front axle to the pair's collars, the neck yoke, the doubletree and
/// a singletree for each horse, the hounds braced back to the axle, and its iron.
fn pole_geometry(bench: &mut MeshBench, kind: &str) {
    let ax = measured(kind).front_axle.unwrap();
    let hitch = hitch_of(kind);
    let tip = [0.0, YOKE_Y, hitch + POLE_TIP];
    let tz = hitch - TREE_BACK;
    let beam = PrismOpts { tile_v: wagon_tile(tex::BEAM)[1], ..PrismOpts::default() };
    let tile = BoxOpts { tile: wagon_tile(tex::BEAM), ..BoxOpts::default() };
    prism(bench, tex::BEAM, [0.0, ax[1], ax[2]], tip, 0.07, 0.05, 6, beam);
    box_(bench, tex::BEAM, [0.0, tip[1], tip[2]], [TEAM_SIDE - TEAM_COLLAR_X - 0.05, 0.025, 0.025], &tile);
    box_(bench, tex::BEAM, [0.0, TREE_Y, tz], [TEAM_SIDE, 0.03, 0.03], &tile);
    for s in [-1.0, 1.0] {
        box_(bench, tex::BEAM, [s * TEAM_SIDE, TREE_Y, tz - 0.04], [TREE_HALF, 0.025, 0.025], &tile);
    }
    for s in [-1.0, 1.0] {
        prism(bench, tex::BEAM, [s * 0.7, ax[1], ax[2] - 0.05], [0.0, 0.88, ax[2] + 1.0], 0.035, 0.035, 5, beam);
    }
    prism(bench, tex::IRON, tip, [0.0, tip[1], tip[2] + 0.2], 0.04, 0.025, 6, PrismOpts::default());
}

/// The radius a wheel rolls on: its pivot over its lowest corner.
fn roll_radius(part: &Part, pivot: V3) -> f64 {
    pivot[1] - part.positions.iter().skip(1).step_by(3).fold(f64::INFINITY, |lo, &y| lo.min(y))
}

/// The lock: how far a four-wheeler's front axle may turn on its kingpin (degrees, either way) before a front
/// wheel's rim cuts into a static part beside it.
pub fn steer_limit_of(bake: &Bake, kingpin: V3) -> f64 {
    let walls: Vec<(V3, V3)> = bake
        .parts
        .iter()
        .filter(|p| !p.role.starts_with("wheel") && !BOGIE_ROLES.contains(&p.role.as_str()))
        .map(|p| box_of_points(&points_of(&p.positions)))
        .collect();
    let mut lock = 90.0f64;
    for wheel in bake.parts.iter().filter(|p| p.role.starts_with("wheelFront")) {
        let pivot = wheel.origin;
        let (r, dz) = (roll_radius(wheel, pivot), pivot[2] - kingpin[2]);
        let inner = points_of(&wheel.positions).iter().fold(f64::INFINITY, |m, q| m.min(q[0].abs()));
        for &(lo, hi) in &walls {
            let wall = lo[0].abs().max(hi[0].abs());
            if wall >= inner || lo[1] >= pivot[1] + r {
                continue;
            }
            let c = if lo[1] > pivot[1] { (r * r - (lo[1] - pivot[1]) * (lo[1] - pivot[1])).sqrt() } else { r };
            for (reach, side) in [(c + dz, 1.0), (c - dz, -1.0)] {
                let a = libm::acos(wall / hypot(&[inner, reach])) - atan2(reach, inner);
                let z = kingpin[2] + side * (inner * sin(a) + reach * cos(a));
                if z >= lo[2] && z <= hi[2] {
                    lock = lock.min((a * 180.0) / PI);
                }
            }
        }
    }
    lock
}

/// A wheel built on its own pivot: its geometry (about the pivot), its pivot (lifted) and the radius it rolls on.
#[derive(Clone, Debug)]
pub struct Wheel {
    pub role: String,
    pub geometry: Geometry,
    pub pivot: V3,
    pub radius: f64,
}

/// A four-wheeler's front axle and pole, turning on its kingpin (lifted).
#[derive(Clone, Debug)]
pub struct Bogie {
    pub geometry: Geometry,
    pub kingpin: V3,
    pub wheelbase: f64,
    pub steer_limit: f64,
    /// The front axle's own box (the parked box's; the pole left out).
    pub reach: (V3, V3),
}

/// wagonGeometry's answer.
#[derive(Clone, Debug)]
pub struct WagonGeometry {
    pub kind: String,
    pub statics: Geometry,
    pub wheels: Vec<Wheel>,
    pub wheel_radius: f64,
    pub bogie: Option<Bogie>,
    /// A bench wagon's body box: the third-person camera's wall.
    pub shell: Option<(V3, V3)>,
}

fn lift_box((min, max): (V3, V3)) -> (V3, V3) {
    ([min[0], min[1] - LIFT, min[2]], [max[0], max[1] - LIFT, max[2]])
}

/// A wagon's parts from its bake: every geometry built, its pictures laid, lifted down the mod's metre.
pub fn wagon_geometry(bake: &Bake) -> Result<WagonGeometry, String> {
    let kind = bake.wagon.as_str();
    if !["cart", "openWagon", "caravan"].contains(&kind) {
        return Err(format!("no wagon's bake ({kind})"));
    }
    let mut statics = MeshBench::new(WAGON_ARCHIVE);
    let mut front = (kind != "cart").then(|| MeshBench::new(WAGON_ARCHIVE));
    let (mut wheels, mut radius, mut rear, mut rear_z) = (Vec::new(), 0.0, 0, 0.0);
    let (mut kingpin, mut axle_box, mut shell_box) = (None, None, None);
    for part in &bake.parts {
        let role = part.role.as_str();
        if role.starts_with("wheel") {
            let pivot = part.origin;
            let r = roll_radius(part, pivot);
            let mut bench = MeshBench::new(WAGON_ARCHIVE);
            bench_part(&mut bench, part, pivot, &|n, c| wagon_face_skin(kind, role, n, c, Some(pivot), r));
            let geometry = bench.finish().ok_or(format!("the {kind}'s {role} built nothing"))?;
            wheels.push(Wheel {
                role: part.role.clone(),
                geometry,
                pivot: [pivot[0], pivot[1] - LIFT, pivot[2]],
                radius: r,
            });
            if role.starts_with("wheelRear") {
                radius += r;
                rear += 1;
                rear_z += pivot[2] / 2.0;
            }
        } else if let (Some(f), true) = (front.as_mut(), BOGIE_ROLES.contains(&role)) {
            bench_part(f, part, [0.0; 3], &|n, c| wagon_face_skin(kind, role, n, c, None, 1.0));
            kingpin = Some(part.origin);
            axle_box = Some(box_of_points(&points_of(&part.positions)));
        } else {
            bench_part(&mut statics, part, [0.0; 3], &|n, c| wagon_face_skin(kind, role, n, c, None, 1.0));
            if role == "body" && measured(kind).bench {
                shell_box = Some(box_of_points(&points_of(&part.positions)));
            }
        }
    }
    if rear != 2 {
        return Err(format!("the {kind} has {rear} rear wheels"));
    }
    let bogie = match front.as_mut() {
        None => None,
        Some(f) => {
            let kp = kingpin.ok_or(format!("the {kind} has no front axle"))?;
            pole_geometry(f, kind);
            Some(Bogie {
                geometry: lifted(f.finish().ok_or("the bogie built nothing")?),
                kingpin: [kp[0], kp[1] - LIFT, kp[2]],
                wheelbase: kp[2] - rear_z,
                steer_limit: steer_limit_of(bake, kp),
                reach: lift_box(axle_box.unwrap()),
            })
        }
    };
    Ok(WagonGeometry {
        kind: kind.to_string(),
        statics: lifted(statics.finish().ok_or("the statics built nothing")?),
        wheels,
        wheel_radius: radius / 2.0,
        bogie,
        shell: shell_box.map(lift_box),
    })
}

/// buildBakedWagonParts' measures beside the models (the models are the geometry's own): the parked wagon's box
/// over every point (its bogie straight, by its axle's reach), the cart's hitched pitch and the rear axle's pivot.
#[derive(Clone, Debug)]
pub struct WagonFrame {
    pub bounds: (V3, V3),
    pub hitch_pitch: f64,
    pub axle_pivot: V3,
}

/// boundsOf, the hitch's pitch and the axle's pivot of a built wagon.
pub fn wagon_frame(geo: &WagonGeometry) -> WagonFrame {
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    let mut take = |p: &[f64], at: V3| {
        for q in p.chunks_exact(3) {
            for k in 0..3 {
                let v = q[k] + at[k];
                min[k] = min[k].min(v);
                max[k] = max[k].max(v);
            }
        }
    };
    let f64s = |p: &[f32]| p.iter().map(|&x| x as f64).collect::<Vec<_>>();
    take(&f64s(&geo.statics.model.positions), [0.0; 3]);
    if let Some(b) = &geo.bogie {
        take(&[b.reach.0, b.reach.1].concat(), [0.0; 3]);
    }
    for w in &geo.wheels {
        take(&f64s(&w.geometry.model.positions), w.pivot);
    }
    let pivot = |role: &str| geo.wheels.iter().find(|w| w.role == role).map(|w| w.pivot).unwrap_or([0.0; 3]);
    let (l, r) = (pivot("wheelRearLeft"), pivot("wheelRearRight"));
    WagonFrame {
        bounds: (min, max),
        hitch_pitch: if geo.kind == "cart" { cart_rest_pitch_deg() } else { 0.0 },
        axle_pivot: [0.0, (l[1] + r[1]) / 2.0, (l[2] + r[2]) / 2.0],
    }
}

/// wagonIconModel: the whole wagon as one model, its wheels in place, a sub-mesh per record in record order.
pub fn wagon_icon_model(geo: &WagonGeometry) -> Model {
    let mut parts: Vec<(&Model, V3)> = vec![(&geo.statics.model, [0.0; 3])];
    if let Some(b) = &geo.bogie {
        parts.push((&b.geometry.model, [0.0; 3]));
    }
    parts.extend(geo.wheels.iter().map(|w| (&w.geometry.model, w.pivot)));
    // a record's positions, normals and uvs
    type Group = (Vec<f32>, Vec<f32>, Vec<f32>);
    let mut groups: std::collections::BTreeMap<u32, Group> = Default::default();
    for (m, at) in parts {
        for s in &m.sub_meshes {
            let g = groups.entry(s.tex[1]).or_default();
            for &v in &m.indices[s.start_index as usize..(s.start_index + s.primitive_count * 3) as usize] {
                let v = v as usize;
                // the wheel moved into place, kept f32 (its Float32Array's map)
                g.0.extend((0..3).map(|k| (m.positions[v * 3 + k] as f64 + at[k]) as f32));
                g.1.extend_from_slice(&m.normals[v * 3..v * 3 + 3]);
                g.2.extend_from_slice(&m.uvs[v * 2..v * 2 + 2]);
            }
        }
    }
    let mut out = Model::default();
    for (rec, (p, n, uv)) in groups {
        let (start, base) = (out.indices.len() as u32, (out.positions.len() / 3) as u32);
        let count = (p.len() / 3) as u32;
        out.positions.extend(p);
        out.normals.extend(n);
        out.uvs.extend(uv);
        out.indices.extend(base..base + count);
        out.sub_meshes.push(Sub { tex: [WAGON_ARCHIVE, rec], start_index: start, primitive_count: count / 3 });
    }
    out
}
