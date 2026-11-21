//! The Horse Cart and Cargo runtime's rule parts (src/systems/horse/horseCart.js, src/scenes/horseCartPool.js): the
//! parked wagon's and the standing horse's grounding over the host's rays, the two-wheel solve, the parked wagon's
//! box collider, and the park, hitch and throw rules the runtime runs over the save. The runtime's frame machine, its
//! presentation and its wheels' turning (dfo-hosts `cart`) are not here.

use dfo_travel::js::JsMath;
use dfo_travel::wagon::{cargo_tier, horse_mode, wagon_mode};

use super::follow::{yawed, FollowVisual, Phys};
use super::law::{
    angle_between, cast_world_coordinate, horizontal_forward, pick_ground, vadd, vdot, vnorm, vscale, vsqr, vsub, Hit,
    SaveData, DEPLOY_CLEARANCE, GROUND_RETRY_SECONDS, HITCHED_HORSE_LOCAL_Z, MATHF_EPSILON, POSE_ANGLE_TOLERANCE_DEG,
    POSE_POSITION_TOLERANCE_SQ, STATIONARY_PROBE_DISTANCE, STATIONARY_PROBE_HEIGHT, V3, WAGON_FOLLOW_DISTANCE,
    WAGON_SAVE_VERSION,
};
use super::quat::{forward as quat_forward, from_basis, look_rotation, rotate, Quat};
use crate::wagon::warden::{horse_thrown_with, thrown_to};

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn project_on_plane(v: V3, n: V3) -> V3 {
    vsub(v, vscale(n, vdot(v, n)))
}
fn probe(phys: &mut dyn Phys, origin: V3) -> Option<Hit> {
    let hits = phys.raycast_all(
        vadd(origin, [0.0, STATIONARY_PROBE_HEIGHT, 0.0]),
        [0.0, -1.0, 0.0],
        STATIONARY_PROBE_DISTANCE,
    );
    pick_ground(&hits, origin[1])
}

/// TrySolveTwoWheelPose: the axle through the two contacts, the forward on its plane, the up their cross (refused when
/// it leans down), the wheel midpoint a radius above the contacts' midpoint.
pub fn solve_two_wheel_pose(
    left: V3,
    right: V3,
    heading: V3,
    wheel_mid_local: V3,
    wheel_radius: f64,
) -> Option<(V3, Quat)> {
    if wheel_radius <= MATHF_EPSILON {
        return None;
    }
    let axle = vsub(right, left);
    if vsqr(axle) <= MATHF_EPSILON {
        return None;
    }
    let axle = vnorm(axle);
    let fwd = project_on_plane(heading, axle);
    if vsqr(fwd) <= MATHF_EPSILON {
        return None;
    }
    let fwd = vnorm(fwd);
    let up = cross(fwd, axle);
    if vsqr(up) <= MATHF_EPSILON {
        return None;
    }
    let up = vnorm(up);
    if vdot(up, [0.0, 1.0, 0.0]) <= 0.0 {
        return None;
    }
    let fwd = vnorm(cross(axle, up));
    let rotation = from_basis(axle, up, fwd);
    let center = vscale(vadd(vadd(left, vscale(up, wheel_radius)), vadd(right, vscale(up, wheel_radius))), 0.5);
    Some((vsub(center, rotate(rotation, wheel_mid_local)), rotation))
}

/// The wagon parts the grounding reads: the two rear wheels' pivots and their radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelParts {
    pub wheel_left_pivot: V3,
    pub wheel_right_pivot: V3,
    pub wheel_radius: f64,
}

pub const DEPLOYED_GROUNDING_WARNING: &str =
    "[TrailingWagon] deployed wagon grounding found no valid external surface; presentation will retry.";
pub const STATIONARY_GROUNDING_WARNING: &str =
    "[TrailingWagon] stationary horse grounding found no valid external surface; presentation will retry.";

/// DeployedWagonVisual: the parked wagon's pose, grounded on the host's rays and retried every second until it lands.
/// `warnings` holds the log lines the host owes (one per run of failures).
#[derive(Clone, Debug)]
pub struct DeployedWagonVisual {
    pub parts: WheelParts,
    pub position: V3,
    pub rotation: Quat,
    pub grounded: bool,
    pub next_ground_retry_time: f64,
    pub grounding_failure_logged: bool,
    pub cargo_tier: u8,
    pub alive: bool,
    pub warnings: Vec<&'static str>,
}
impl DeployedWagonVisual {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        parts: WheelParts,
        position: V3,
        forward: V3,
        weight: f64,
        limit: f64,
        phys: &mut dyn Phys,
        now: f64,
    ) -> Self {
        let mut v = Self {
            parts,
            position,
            rotation: look_rotation(horizontal_forward(forward), [0.0, 1.0, 0.0]),
            grounded: false,
            next_ground_retry_time: 0.0,
            grounding_failure_logged: false,
            cargo_tier: cargo_tier(weight, limit),
            alive: true,
            warnings: Vec::new(),
        };
        v.try_apply_grounding(phys, position, forward, now);
        v
    }
    pub fn try_get_grounded_pose(&self) -> Option<(V3, V3)> {
        (self.alive && self.grounded).then(|| (self.position, horizontal_forward(quat_forward(self.rotation))))
    }
    pub fn tick(&mut self, phys: &mut dyn Phys, position: V3, forward: V3, weight: f64, limit: f64, now: f64) {
        self.cargo_tier = cargo_tier(weight, limit);
        if self.grounded || now < self.next_ground_retry_time {
            return;
        }
        if self.try_apply_grounding(phys, position, forward, now) {
            self.grounding_failure_logged = false;
        }
    }
    pub fn world_pivot(&self, local: V3) -> V3 {
        vadd(self.position, rotate(self.rotation, local))
    }
    /// TryApplyGrounding: both wheels on ground, the two-wheel solve; one, the height alone; none, retry in a second.
    pub fn try_apply_grounding(&mut self, phys: &mut dyn Phys, position: V3, forward: V3, now: f64) -> bool {
        if !self.alive {
            return false;
        }
        self.grounded = false;
        self.position = position;
        self.rotation = look_rotation(horizontal_forward(forward), [0.0, 1.0, 0.0]);
        let p = self.parts;
        let left = probe(phys, self.world_pivot(p.wheel_left_pivot));
        let right = probe(phys, self.world_pivot(p.wheel_right_pivot));
        let mut solved = false;
        match (left, right) {
            (Some(l), Some(r)) => {
                let mid = vscale(vadd(p.wheel_left_pivot, p.wheel_right_pivot), 0.5);
                if let Some((pos, rot)) =
                    solve_two_wheel_pose(l.point, r.point, horizontal_forward(forward), mid, p.wheel_radius)
                {
                    self.position = pos;
                    self.rotation = rot;
                    solved = true;
                }
            }
            (Some(_), None) | (None, Some(_)) => {
                let (pivot, hit) = match left {
                    Some(l) => (p.wheel_left_pivot, l),
                    None => {
                        (p.wheel_right_pivot, right.unwrap_or(Hit { point: [0.0; 3], distance: 0.0, normal: None }))
                    }
                };
                let pivot_y = self.world_pivot(pivot)[1];
                self.position[1] += (hit.point[1] + p.wheel_radius) - pivot_y;
                solved = true;
            }
            (None, None) => {}
        }
        if !solved {
            self.next_ground_retry_time = now + GROUND_RETRY_SECONDS;
            if !self.grounding_failure_logged {
                self.grounding_failure_logged = true;
                self.warnings.push(DEPLOYED_GROUNDING_WARNING);
            }
            return false;
        }
        self.grounded = true;
        self.next_ground_retry_time = 0.0;
        true
    }
    pub fn release(&mut self) {
        self.alive = false;
        self.grounded = false;
    }
    pub fn offset(&mut self, d: V3) {
        self.position = vadd(self.position, d);
    }
}

/// StationaryHorseVisual: the standing horse, grounded at the spot asked of it, re-grounded when that spot moves; the
/// follow controller's pose is shown at once. Its walk clock is the presentation's.
#[derive(Clone, Debug)]
pub struct StationaryHorseVisual {
    pub wagon_owner: Option<String>,
    pub position: V3,
    pub forward: V3,
    pub requested_position: V3,
    pub requested_forward: V3,
    pub has_requested_pose: bool,
    pub grounded: bool,
    pub next_ground_retry_time: f64,
    pub grounding_failure_logged: bool,
    pub active: bool,
    pub alive: bool,
    pub motion_speed: f64,
    pub warnings: Vec<&'static str>,
}
impl StationaryHorseVisual {
    pub fn new(position: V3, forward: V3, wagon_owner: Option<String>, phys: &mut dyn Phys, now: f64) -> Self {
        let f = horizontal_forward(forward);
        let mut v = Self {
            wagon_owner,
            position,
            forward: f,
            requested_position: position,
            requested_forward: f,
            has_requested_pose: true,
            grounded: false,
            next_ground_retry_time: 0.0,
            grounding_failure_logged: false,
            active: false,
            alive: true,
            motion_speed: 0.0,
            warnings: Vec::new(),
        };
        v.try_apply_grounding(phys, now);
        v
    }
    pub fn tick(&mut self, phys: &mut dyn Phys, position: V3, forward: V3, wagon_owner: Option<String>, now: f64) {
        if !self.alive {
            return;
        }
        self.motion_speed = 0.0;
        let f = horizontal_forward(forward);
        let owner_changed = self.wagon_owner != wagon_owner;
        self.wagon_owner = wagon_owner;
        let mut needs = !self.has_requested_pose || owner_changed;
        if !needs {
            let dx = position[0] - self.requested_position[0];
            let dz = position[2] - self.requested_position[2];
            needs = dx * dx + dz * dz > POSE_POSITION_TOLERANCE_SQ
                || angle_between(f, self.requested_forward) > POSE_ANGLE_TOLERANCE_DEG;
        }
        if needs {
            self.requested_position = position;
            self.requested_forward = f;
            self.has_requested_pose = true;
            self.grounded = false;
            self.next_ground_retry_time = 0.0;
        }
        if self.grounded || now < self.next_ground_retry_time {
            return;
        }
        if self.try_apply_grounding(phys, now) {
            self.grounding_failure_logged = false;
        }
    }
    pub fn try_apply_grounding(&mut self, phys: &mut dyn Phys, now: f64) -> bool {
        if !self.alive || !self.has_requested_pose {
            return false;
        }
        self.grounded = false;
        self.active = false;
        self.position = self.requested_position;
        self.forward = self.requested_forward;
        let Some(best) = probe(phys, self.requested_position) else {
            self.next_ground_retry_time = now + GROUND_RETRY_SECONDS;
            if !self.grounding_failure_logged {
                self.grounding_failure_logged = true;
                self.warnings.push(STATIONARY_GROUNDING_WARNING);
            }
            return false;
        };
        self.position = [self.requested_position[0], best.point[1], self.requested_position[2]];
        self.grounded = true;
        self.next_ground_retry_time = 0.0;
        self.active = true;
        true
    }
    pub fn release(&mut self) {
        self.alive = false;
        self.active = false;
        self.grounded = false;
    }
    pub fn offset(&mut self, d: V3) {
        self.position = vadd(self.position, d);
        self.requested_position = vadd(self.requested_position, d);
    }
}
impl FollowVisual for StationaryHorseVisual {
    fn is_interactive(&self) -> bool {
        self.alive && self.grounded && self.active
    }
    fn try_get_grounded_pose(&self) -> Option<(V3, V3)> {
        self.is_interactive().then(|| (self.position, horizontal_forward(self.forward)))
    }
    fn apply_following_pose(&mut self, position: V3, forward: V3, speed: f64) {
        if !self.alive {
            return;
        }
        self.wagon_owner = None;
        self.requested_position = position;
        self.requested_forward = horizontal_forward(forward);
        self.has_requested_pose = true;
        self.grounded = true;
        self.next_ground_retry_time = 0.0;
        self.position = position;
        self.forward = self.requested_forward;
        self.active = true;
        self.motion_speed = 0.0_f64.js_max(speed);
    }
}

// ---- the parked wagon's box collider (src/scenes/horseCartPool.js) ----

/// How far a capsule must reach into the box before the box is not stood (m).
pub const CAPSULE_BOX_SKIN: f64 = 0.05;
/// EnsureUsableBoundsSize (src/systems/wagon/wagon41214.js usableBounds): an axis thinner than 10 cm stands 10 cm about its middle.
pub fn usable_bounds(min: V3, max: V3) -> (V3, V3) {
    let (mut lo, mut hi) = (min, max);
    for a in 0..3 {
        if hi[a] - lo[a] >= 0.1 {
            continue;
        }
        let c = (lo[a] + hi[a]) / 2.0;
        lo[a] = c - 0.05;
        hi[a] = c + 0.05;
    }
    (lo, hi)
}
/// The twelve triangles of a local box: its corners as f32 (the collider's), and their indices.
pub fn box_triangles(min: V3, max: V3) -> ([f32; 24], [u32; 36]) {
    let p = [
        min[0], min[1], min[2], max[0], min[1], min[2], max[0], max[1], min[2], min[0], max[1], min[2], min[0], min[1],
        max[2], max[0], min[1], max[2], max[0], max[1], max[2], min[0], max[1], max[2],
    ];
    let i =
        [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5];
    (p.map(|x| x as f32), i)
}
/// A body's capsule: its feet, radius and height (the JS's 0.35 and 1.8 when unsaid).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule {
    pub feet: V3,
    pub radius: Option<f64>,
    pub height: Option<f64>,
}
/// Whether a capsule stands in the box `bounds` at matrix `m` (column-major): its spine sampled foot to head, in when a
/// point is CAPSULE_BOX_SKIN past touching.
pub fn one_in_box(c: &Capsule, m: &[f64; 16], bounds: (V3, V3)) -> bool {
    let (lo, hi) = usable_bounds(bounds.0, bounds.1);
    let r = c.radius.unwrap_or(0.35);
    let h = (2.0 * r).js_max(c.height.unwrap_or(1.8));
    let reach = r - CAPSULE_BOX_SKIN;
    for i in 0..=4 {
        let y = c.feet[1] + r + ((h - 2.0 * r) * f64::from(i)) / 4.0;
        let d = [c.feet[0] - m[12], y - m[13], c.feet[2] - m[14]];
        let l = [
            m[0] * d[0] + m[1] * d[1] + m[2] * d[2],
            m[4] * d[0] + m[5] * d[1] + m[6] * d[2],
            m[8] * d[0] + m[9] * d[1] + m[10] * d[2],
        ];
        let mut q = 0.0;
        for k in 0..3 {
            let e = (lo[k] - l[k]).js_max(0.0).js_max(l[k] - hi[k]);
            q += e * e;
        }
        if q < reach * reach {
            return true;
        }
    }
    false
}
/// capsuleInBox: the player's capsule or any companion's in the box.
pub fn capsule_in_box(player: Option<&Capsule>, bodies: &[Capsule], m: &[f64; 16], bounds: (V3, V3)) -> bool {
    player.into_iter().chain(bodies).any(|c| one_in_box(c, m, bounds))
}

// ---- park, hitch and throw ----

/// hitchZ: the wagon's own length ahead of its axle to its horse, the model's when it says one, else the mod's.
pub fn hitch_z(model: Option<f64>) -> f64 {
    match model {
        Some(z) if z.is_finite() && z > 0.0 => z,
        _ => HITCHED_HORSE_LOCAL_Z,
    }
}
/// deploySetback: how far behind the player a wagon laid fresh stands its axle - a longer wagon its hitch and a
/// clearance, its front clear of the capsule; the classic wagon the mod's own.
pub fn deploy_setback(hitch: f64) -> f64 {
    if hitch > HITCHED_HORSE_LOCAL_Z {
        hitch + DEPLOY_CLEARANCE
    } else {
        WAGON_FOLLOW_DISTANCE
    }
}
/// hitchSetback: a hitched wagon re-laid behind its horse.
pub fn hitch_setback(hitch: f64) -> f64 {
    if hitch > HITCHED_HORSE_LOCAL_Z {
        hitch
    } else {
        WAGON_FOLLOW_DISTANCE
    }
}
/// nearestOnWagon: the mod's reaches measured to the nearest point of the wagon's run (its anchor forward by as much as
/// its hitch is longer than the mod's); the classic wagon's run is its anchor alone.
pub fn nearest_on_wagon(hitch: f64, anchor: V3, forward: Option<V3>, to: Option<V3>) -> V3 {
    let run = hitch - HITCHED_HORSE_LOCAL_Z;
    let fl = forward.map_or(0.0, |f| dfo_motor::jsmath::hypot(&[f[0], f[2]]));
    let (Some(f), Some(to)) = (forward, to) else { return anchor };
    if !(run > 0.0) || !(fl > 0.0) {
        return anchor;
    }
    let (fx, fz) = (f[0] / fl, f[2] / fl);
    let t = run.js_min(0.0_f64.js_max((to[0] - anchor[0]) * fx + (to[2] - anchor[2]) * fz));
    [anchor[0] + fx * t, anchor[1], anchor[2] + fz * t]
}
/// poleEnd: a parked four-wheeler's hitched horse at the end of its pole as its bogie rests (`steer` degrees), facing
/// along it; no bogie, or one resting straight, keeps the mod's place.
pub fn pole_end(hitch: f64, bogie_wheelbase: Option<f64>, steer: f64, at: V3, forward: V3) -> (V3, V3) {
    let pole = hitch - bogie_wheelbase.unwrap_or(0.0);
    if bogie_wheelbase.is_none() || steer == 0.0 || steer.is_nan() || !(pole > 0.0) {
        return (at, forward);
    }
    let f = horizontal_forward(forward);
    let s = yawed(f, steer);
    (vadd(at, vscale(vsub(s, f), pole)), s)
}
/// commitDeployment's save half: the wagon parked at (wx, wz) facing `heading`, its horse as `horse`; a horse neither
/// standing loose nor following loses its own pose; the stable flags cleared as the park says.
pub fn commit_deployment(s: &mut SaveData, wx: f64, wz: f64, heading: V3, horse: i64) {
    let h = horizontal_forward(heading);
    s.version = WAGON_SAVE_VERSION as f64;
    s.mode = wagon_mode::DEPLOYED;
    s.world_x = wx;
    s.world_z = wz;
    s.heading_x = h[0];
    s.heading_z = h[2];
    s.horse_mode = horse;
    if horse != horse_mode::LOOSE_STATIONARY && horse != horse_mode::FOLLOWING_PLAYER {
        s.horse_world_x = 0.0;
        s.horse_world_z = 0.0;
        s.horse_heading_x = 0.0;
        s.horse_heading_z = 1.0;
    }
    s.wagon_stabled = false;
    if horse != horse_mode::WITH_PLAYER {
        s.horse_stabled = false;
    }
}
/// deploymentPoseBehindPlayer's scene point: `setback` metres behind the player along their level forward.
pub fn behind_player(player: V3, player_forward: V3, setback: f64) -> (V3, V3) {
    let h = horizontal_forward(player_forward);
    (vsub(player, vscale(h, setback)), h)
}
/// adoptYeet's save half: the parked wagon thrown from `from` to `to` (natives), its loose horse with it when it stood by
/// it. False when nothing parked is the team thrown. The host clears its presentations and interior access after.
pub fn adopt_yeet(s: &mut SaveData, persistence: bool, from: [f64; 2], to: [f64; 2]) -> bool {
    if !persistence || s.mode != wagon_mode::DEPLOYED {
        return false;
    }
    let Some(at) = thrown_to([s.world_x, s.world_z], from, to) else { return false };
    let (dx, dz) = (at[0] - s.world_x, at[1] - s.world_z);
    let hm = s.horse_mode;
    let loose = hm == horse_mode::LOOSE_STATIONARY
        && horse_thrown_with(Some([s.world_x, s.world_z]), Some([s.horse_world_x, s.horse_world_z]));
    let (hx, hz) = (s.horse_world_x + dx, s.horse_world_z + dz);
    let hh = horizontal_forward([s.horse_heading_x, 0.0, s.horse_heading_z]);
    let heading = horizontal_forward([s.heading_x, 0.0, s.heading_z]);
    let (Some(wx), Some(wz)) = (cast_world_coordinate(at[0]), cast_world_coordinate(at[1])) else { return false };
    commit_deployment(s, wx, wz, heading, hm);
    if loose {
        if let (Some(x), Some(z)) = (cast_world_coordinate(hx), cast_world_coordinate(hz)) {
            set_horse_loose(s, x, z, hh);
        }
    }
    true
}
/// setHorseLoose: the horse standing at (wx, wz), facing `heading` levelled.
pub fn set_horse_loose(s: &mut SaveData, wx: f64, wz: f64, heading: V3) {
    let h = horizontal_forward(heading);
    s.version = WAGON_SAVE_VERSION as f64;
    s.horse_mode = horse_mode::LOOSE_STATIONARY;
    s.horse_world_x = wx;
    s.horse_world_z = wz;
    s.horse_heading_x = h[0];
    s.horse_heading_z = h[2];
    s.horse_stabled = false;
}
