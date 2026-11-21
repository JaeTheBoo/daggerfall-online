//! The road's teams (src/world/road/roadTeams.js), the rule half: which of the passing wagons are drawn (the nearest
//! WAGONS_DRAWN), which horses go with them (a horse whose wagon is listed but not drawn is not), each wagon's pose
//! (facing its front, the ground's offset, its wheels' angle), the solid box a halted wagon stands in the world, and
//! the hitch's length. The horses' billboards and 3D bodies and the wagons' draw are the drawing thread's.

use indexmap::IndexMap;

use dfo_motor::jsmath::{cos, hypot3, sin};
use dfo_powers::mounts::quat::{quat_look_rotation, Quat};
use dfo_scene::mat::Mat4;
use dfo_scene::prefab::node::mat4_from_quat_pos;
use dfo_society::lw_trips::NATIVE_PER_M;
use dfo_society::lw_wagons::{wheel_angle_at, HITCH_N};
use dfo_trades::horse::law::NORMAL_GROUND_OFFSET;

/// The road's wagons' kind (never the driven one's).
pub const ROAD_WAGON_KIND: &str = "cart";
/// How many of the road's wagons are drawn at once, nearest first.
pub const WAGONS_DRAWN: usize = 6;

/// wagonBucket: a halted wagon's box's bucket in the world's collider.
pub fn wagon_bucket(key: &str) -> String {
    format!("lwWagon:{key}")
}

/// A passing wagon as the roads hand it.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadWagon {
    pub key: String,
    pub dist_m: f64,
    pub feet: [f64; 3],
    pub front: [f64; 3],
    pub yaw: f64,
    pub tier: f64,
    /// the distance it has walked (natives)
    pub s: f64,
    pub moving: bool,
    pub hitched: bool,
}

/// A drawn wagon's pose.
#[derive(Clone, Debug, PartialEq)]
pub struct WagonPose {
    pub position: [f64; 3],
    pub rotation: Quat,
    pub tier: f64,
    pub angle: f64,
    pub grow: f64,
    pub hitched: bool,
}

/// The wagon kind's parts as the drawing knows them: its wheels' radius and its box (min, max).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WagonParts {
    pub wheel_radius: f64,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// The drawn wagons: indices into `wagons`, nearest first (a stable sort by distance), WAGONS_DRAWN at most.
pub fn drawn_wagons(wagons: &[RoadWagon]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..wagons.len()).collect();
    dfo_js::sort_by(&mut idx, |a, b| wagons[*a].dist_m - wagons[*b].dist_m);
    idx.truncate(WAGONS_DRAWN);
    idx
}

/// Whether a horse is left out: its key `…:hN` names wagon `…:wN`, listed and not drawn.
pub fn horse_capped(key: &str, wagons: &[RoadWagon], drawn: &[usize]) -> bool {
    let Some(pos) = key.rfind(":h") else { return false };
    let n = &key[pos + 2..];
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let w = format!("{}:w{n}", &key[..pos]);
    wagons.iter().any(|x| x.key == w) && !drawn.iter().any(|i| wagons[*i].key == w)
}

/// A drawn wagon's pose: facing from its feet to its front (its yaw where the two meet), lifted by the ground's offset.
pub fn wagon_pose(w: &RoadWagon, parts: Option<&WagonParts>, grow: f64) -> WagonPose {
    let up = [w.front[0] - w.feet[0], w.front[1] - w.feet[1], w.front[2] - w.feet[2]];
    let len = hypot3(up[0], up[1], up[2]);
    let forward = if len > 1e-6 { [up[0] / len, up[1] / len, up[2] / len] } else { [sin(w.yaw), 0.0, cos(w.yaw)] };
    WagonPose {
        position: [w.feet[0], w.feet[1] + NORMAL_GROUND_OFFSET, w.feet[2]],
        rotation: quat_look_rotation(forward, [0.0, 1.0, 0.0]),
        tier: w.tier,
        angle: parts.map_or(0.0, |p| wheel_angle_at(w.s, p.wheel_radius)),
        grow,
        hitched: w.hitched,
    }
}

/// hitchN: the hitch's length (natives) off the kind's own, else the default.
pub fn hitch_n(hitch_of_kind: Option<f64>) -> f64 {
    match hitch_of_kind {
        Some(m) if m.is_finite() && m > 0.0 => m * NATIVE_PER_M,
        _ => HITCH_N,
    }
}

/// The halted wagons' boxes in the world's collider, by wagon key in the order stood.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoadTeamBoxes {
    pub boxes: IndexMap<String, Mat4>,
}

impl RoadTeamBoxes {
    /// sync's wagon half: the drawn wagons' poses, and each halted one's box stood (on the ground, at no grow, its
    /// parts known) - `stood(key, matrix)` called when it is new or moved; the rest taken down (`down(key)`).
    pub fn sync(
        &mut self,
        wagons: &[RoadWagon],
        parts: Option<&WagonParts>,
        ground: bool,
        grow: f64,
        mut stood: impl FnMut(&str, &Mat4),
        mut down: impl FnMut(&str),
    ) -> Vec<WagonPose> {
        let mut out = Vec::new();
        let mut stand: Vec<&str> = Vec::new();
        for i in drawn_wagons(wagons) {
            let w = &wagons[i];
            let pose = wagon_pose(w, parts, grow);
            if !w.moving && ground && grow <= 1.0 && parts.is_some() {
                stand.push(&w.key);
                let m = mat4_from_quat_pos(pose.rotation, pose.position);
                let moved = self
                    .boxes
                    .get(&w.key)
                    .is_none_or(|was| was.iter().zip(&m).any(|(a, b)| (f64::from(*a) - f64::from(*b)).abs() >= 5e-4));
                if moved {
                    stood(&w.key, &m);
                    self.boxes.insert(w.key.clone(), m);
                }
            }
            out.push(pose);
        }
        let gone: Vec<String> = self.boxes.keys().filter(|k| !stand.contains(&k.as_str())).cloned().collect();
        for k in gone {
            down(&k);
            self.boxes.shift_remove(&k);
        }
        out
    }
}
