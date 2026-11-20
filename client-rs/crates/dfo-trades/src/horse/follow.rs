//! The following (src/systems/horse/horseFollow.js): the horse's breadcrumb path and its follow controller, the
//! trailing wagon's trail and grounded pose, and the shafts' law a hitched wagon hangs by - the motion the client
//! predicts for its own team, bit for bit with the JS on V8's math. The scene is asked through [`Phys`], as the JS
//! asks its physics seam.

use dfo_motor::jsmath::{atan2, cos, exp, sin, sqrt};
use dfo_travel::js::JsMath;

use super::law::{
    horizontal_distance, horizontal_forward, pick_ground, vadd, vdist, vdot, vlerp, vnorm, vscale, vsqr, vsub, Hit,
    GROUND_RAY_DISTANCE, GROUND_RAY_HEIGHT, MATHF_EPSILON, MAXIMUM_VISUAL_DISTANCE, NORMAL_GROUND_OFFSET,
    POSITION_SMOOTHING_RATE, RETAINED_TRAIL_DISTANCE, ROTATION_SMOOTHING_RATE, SAMPLE_DISTANCE, TELEPORT_DISTANCE, V3,
    V_FORWARD, V_ZERO, WAGON_FOLLOW_DISTANCE,
};
use super::quat::{self, Quat};

pub const CATCH_UP_START_DISTANCE: f64 = 6.0;
pub const STRONG_CATCH_UP_DISTANCE: f64 = 12.0;
pub const THREAT_CLEARANCE: f64 = 15.0;
pub const COMBAT_CLEAR_DELAY: f64 = 3.0;
pub const COMBAT_SCAN_INTERVAL: f64 = 0.25;
pub const COMBAT_TARGET_REFRESH: f64 = 0.4;
pub const STUCK_TIMEOUT: f64 = 4.5;
pub const RECOVERY_MIN_SEPARATION: f64 = 8.0;
pub const PROGRESS_DISTANCE: f64 = 0.5;
pub const RECOVERY_TRAIL_DISTANCE: f64 = 6.0;
pub const STOP_TARGET_DISTANCE: f64 = 0.18;
pub const GENTLE_SPEED: f64 = 1.25;
pub const NORMAL_SPEED: f64 = 2.8;
pub const CATCH_UP_SPEED: f64 = 5.0;
pub const STRONG_CATCH_UP_SPEED: f64 = 7.0;
pub const EVASION_SPEED: f64 = 6.0;
pub const FOLLOW_GROUND_PROBE_HEIGHT: f64 = 8.0;
pub const FOLLOW_GROUND_PROBE_DISTANCE: f64 = 40.0;
pub const MAXIMUM_STEP_HEIGHT_CHANGE: f64 = 1.5;
pub const BODY_PROBE_HEIGHT: f64 = 0.9;
pub const BODY_PROBE_RADIUS: f64 = 0.35;
pub const EVADE_COMFORT_DISTANCE: f64 = 8.0;
pub const ACCEL_MIN_CATCH_UP: f64 = 2.0;
pub const ACCEL_MAX_CATCH_UP: f64 = 12.0;
pub const ACCEL_CATCH_UP_GAIN: f64 = 0.75;
pub const ACCEL_MAX_SUBSTEP: f64 = 1.25;
pub const ACCEL_MAX_SUBSTEPS: u32 = 16;
pub const DETOUR_ANGLES: [f64; 7] = [0.0, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0];
pub const EVADE_RINGS: [f64; 6] = [6.0, 10.0, 15.0, 20.0, 25.0, 30.0];
pub const PATH_SAMPLE_DISTANCE: f64 = 0.08;
pub const PATH_RETAINED_DISTANCE: f64 = 45.0;
pub const PATH_DISCONTINUITY_DISTANCE: f64 = 20.0;
pub const PATH_SEED_BEHIND: f64 = 4.0;
const PI: f64 = std::f64::consts::PI;

/// The physics seam: the clock, every surface along a ray, a sphere's clear sweep, the foes that hunt the player.
pub trait Phys {
    /// Unscaled seconds.
    fn now(&self) -> f64;
    fn raycast_all(&mut self, origin: V3, dir: V3, max: f64) -> Vec<Hit>;
    fn sphere_cast_clear(&mut self, origin: V3, radius: f64, dir: V3, distance: f64) -> bool;
    fn threats(&mut self) -> Vec<V3>;
}
/// The standing horse the controller drives (src/systems/horse/horseCart.js StationaryHorseVisual's face).
pub trait FollowVisual {
    fn is_interactive(&self) -> bool;
    fn try_get_grounded_pose(&self) -> Option<(V3, V3)>;
    fn apply_following_pose(&mut self, position: V3, forward: V3, speed: f64);
}

fn rotate_y(v: V3, deg: f64) -> V3 {
    let r = (deg * PI) / 180.0;
    let (c, s) = (cos(r), sin(r));
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

/// A point behind on a path, and the way of travel there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Behind {
    pub target: V3,
    pub path_forward: V3,
}

/// HorseFollowPath: the player's breadcrumbs, horizontal, 0.08 m apart, 45 m kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HorseFollowPath {
    pub points: Vec<V3>,
    pub last_player_position: V3,
    pub has_last_player_position: bool,
}
impl HorseFollowPath {
    pub fn offset(&mut self, d: V3) {
        for p in &mut self.points {
            *p = vadd(*p, d);
        }
        if self.has_last_player_position {
            self.last_player_position = vadd(self.last_player_position, d);
        }
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Seed: a point 4 m behind and the player.
    pub fn seed(&mut self, player: V3, forward: V3) {
        let f = horizontal_forward(forward);
        self.points = vec![vsub(player, vscale(f, PATH_SEED_BEHIND)), player];
        self.last_player_position = player;
        self.has_last_player_position = true;
    }
    /// Seed behind a leader: the trailing point then the leader.
    pub fn seed_behind(&mut self, leader: V3, trailing: V3) {
        self.points = vec![trailing, leader];
        self.last_player_position = leader;
        self.has_last_player_position = true;
    }
    /// Record: a jump past 20 m re-seeds (false); a step under 0.08 m is not a sample (true).
    pub fn record(&mut self, player: V3, forward: V3) -> bool {
        if self.has_last_player_position
            && horizontal_distance(player, self.last_player_position) > PATH_DISCONTINUITY_DISTANCE
        {
            self.seed(player, forward);
            return false;
        }
        self.last_player_position = player;
        let Some(&last) = self.points.last() else {
            self.seed(player, forward);
            return false;
        };
        if horizontal_distance(player, last) < PATH_SAMPLE_DISTANCE {
            return true;
        }
        self.points.push(player);
        self.prune();
        true
    }
    /// TryGetPointBehind: back along the path `desired` metres.
    pub fn try_get_point_behind(&self, current: V3, desired: f64) -> Option<Behind> {
        if self.points.len() < 2 || desired < 0.0 {
            return None;
        }
        let mut acc = 0.0;
        let mut cursor = current;
        for p in self.points.iter().rev() {
            let seg = [cursor[0] - p[0], 0.0, cursor[2] - p[2]];
            let len = sqrt(vsqr(seg));
            if len <= MATHF_EPSILON {
                cursor = *p;
                continue;
            }
            if acc + len >= desired {
                let remaining = desired - acc;
                return Some(Behind {
                    target: vlerp(cursor, *p, remaining / len),
                    path_forward: vscale(seg, 1.0 / len),
                });
            }
            acc += len;
            cursor = *p;
        }
        Some(Behind { target: self.points[0], path_forward: horizontal_forward(vsub(self.points[1], self.points[0])) })
    }
    fn prune(&mut self) {
        let mut retained = 0.0;
        let mut remove = self.points.len() - 1;
        for i in (1..self.points.len()).rev() {
            retained += horizontal_distance(self.points[i], self.points[i - 1]);
            remove = i - 1;
            if retained >= PATH_RETAINED_DISTANCE {
                break;
            }
        }
        if remove > 0 {
            self.points.drain(0..remove);
        }
    }
}

/// CalculateSpeed: the following horse's pace for its distances.
pub fn calculate_follow_speed(target_distance: f64, player_distance: f64, evading: bool, follow_distance: f64) -> f64 {
    if target_distance <= STOP_TARGET_DISTANCE {
        return 0.0;
    }
    if evading {
        return EVASION_SPEED;
    }
    if player_distance >= STRONG_CATCH_UP_DISTANCE {
        return STRONG_CATCH_UP_SPEED;
    }
    if player_distance >= CATCH_UP_START_DISTANCE {
        let t = 0.0_f64.js_max(1.0_f64.js_min(
            (player_distance - CATCH_UP_START_DISTANCE) / (STRONG_CATCH_UP_DISTANCE - CATCH_UP_START_DISTANCE),
        ));
        return CATCH_UP_SPEED + (STRONG_CATCH_UP_SPEED - CATCH_UP_SPEED) * t;
    }
    let t = 0.0_f64.js_max(1.0_f64.js_min(target_distance / 0.01_f64.js_max(follow_distance)));
    GENTLE_SPEED + (NORMAL_SPEED - GENTLE_SPEED) * t
}
/// CalculateObservedPlayerSpeed.
pub fn observed_player_speed(previous: V3, current: V3, dt: f64, continuous: bool) -> f64 {
    if !continuous || dt <= MATHF_EPSILON {
        0.0
    } else {
        horizontal_distance(previous, current) / dt
    }
}
/// CalculateAcceleratedFollowSpeed: the player's speed plus a catch-up, 2..12.
pub fn accelerated_follow_speed(ordinary: f64, player_speed: f64, player_distance: f64, follow_distance: f64) -> f64 {
    if player_speed <= MATHF_EPSILON {
        return ordinary;
    }
    let excess = 0.0_f64.js_max(player_distance - follow_distance);
    let catch_up =
        ACCEL_MIN_CATCH_UP.js_max(ACCEL_MAX_CATCH_UP.js_min(ACCEL_MIN_CATCH_UP + excess * ACCEL_CATCH_UP_GAIN));
    ordinary.js_max(player_speed + catch_up)
}
pub fn should_enter_combat_evasion(enabled: bool, count: usize) -> bool {
    enabled && count > 0
}
pub fn is_qualifying_threat_state(enemy: bool, hostile: bool, ally: bool, targets: bool, detected: bool) -> bool {
    enemy && hostile && !ally && targets && detected
}
/// TryFindGround: from 8 m up, 40 m down, the surface nearest the requested height.
pub fn try_find_ground(phys: &mut dyn Phys, requested: V3) -> Option<V3> {
    let hits = phys.raycast_all(
        vadd(requested, [0.0, FOLLOW_GROUND_PROBE_HEIGHT, 0.0]),
        [0.0, -1.0, 0.0],
        FOLLOW_GROUND_PROBE_DISTANCE,
    );
    pick_ground(&hits, requested[1]).map(|h| h.point)
}
/// IsStepClear: a 0.35 sphere from 0.9 up swept `distance + 0.05`.
pub fn is_step_clear(phys: &mut dyn Phys, start: V3, dir: V3, distance: f64) -> bool {
    phys.sphere_cast_clear(vadd(start, [0.0, BODY_PROBE_HEIGHT, 0.0]), BODY_PROBE_RADIUS, dir, distance + 0.05)
}
pub fn is_direct_path_clear(phys: &mut dyn Phys, start: V3, end: V3) -> bool {
    let d = [end[0] - start[0], 0.0, end[2] - start[2]];
    let len = sqrt(vsqr(d));
    if len <= MATHF_EPSILON {
        return true;
    }
    is_step_clear(phys, start, vscale(d, 1.0 / len), len)
}
/// TryChooseGroundedStep: the seven detours in order; a clear sweep and ground within 1.5 m of the start's height.
pub fn try_choose_grounded_step(phys: &mut dyn Phys, start: V3, intended: V3, distance: f64) -> Option<V3> {
    if distance <= MATHF_EPSILON {
        return None;
    }
    for deg in DETOUR_ANGLES {
        let dir = rotate_y(intended, deg);
        if !is_step_clear(phys, start, dir, distance) {
            continue;
        }
        let Some(g) = try_find_ground(phys, vadd(start, vscale(dir, distance))) else { continue };
        if (g[1] - start[1]).abs() > MAXIMUM_STEP_HEIGHT_CHANGE {
            continue;
        }
        return Some(g);
    }
    None
}

/// HorseFollowController: the following horse's state.
#[derive(Clone, Debug, PartialEq)]
pub struct HorseFollowController {
    pub path: HorseFollowPath,
    pub threats: Vec<V3>,
    pub position: V3,
    pub heading: V3,
    pub evade_target: V3,
    pub progress_reference: V3,
    pub previous_player_position: V3,
    pub next_combat_scan_time: f64,
    pub next_evade_target_time: f64,
    pub last_threat_time: f64,
    pub progress_reference_time: f64,
    pub initialized: bool,
    pub combat_evading: bool,
    pub has_evade_target: bool,
    pub has_previous_player_position: bool,
    pub actual_horizontal_speed: f64,
    pub recovered_this_tick: bool,
}
impl Default for HorseFollowController {
    fn default() -> Self {
        HorseFollowController {
            path: HorseFollowPath::default(),
            threats: Vec::new(),
            position: V_ZERO,
            heading: V_FORWARD,
            evade_target: V_ZERO,
            progress_reference: V_ZERO,
            previous_player_position: V_ZERO,
            next_combat_scan_time: 0.0,
            next_evade_target_time: 0.0,
            last_threat_time: f64::NEG_INFINITY,
            progress_reference_time: 0.0,
            initialized: false,
            combat_evading: false,
            has_evade_target: false,
            has_previous_player_position: false,
            actual_horizontal_speed: 0.0,
            recovered_this_tick: false,
        }
    }
}
impl HorseFollowController {
    pub fn new() -> Self {
        Self::default()
    }
    /// Begin.
    pub fn begin(&mut self, phys: &mut dyn Phys, horse: V3, heading: V3, player: V3, player_forward: V3) {
        self.position = horse;
        self.heading = horizontal_forward(heading);
        self.path.seed(player, player_forward);
        self.threats.clear();
        self.combat_evading = false;
        self.has_evade_target = false;
        self.next_combat_scan_time = 0.0;
        self.next_evade_target_time = 0.0;
        self.last_threat_time = f64::NEG_INFINITY;
        self.progress_reference = self.position;
        self.progress_reference_time = phys.now();
        self.previous_player_position = player;
        self.has_previous_player_position = true;
        self.actual_horizontal_speed = 0.0;
        self.initialized = true;
    }
    /// ResetTransient: the position, heading, evade target and progress marks are kept.
    pub fn reset_transient(&mut self) {
        self.path.clear();
        self.threats.clear();
        self.initialized = false;
        self.combat_evading = false;
        self.has_evade_target = false;
        self.actual_horizontal_speed = 0.0;
        self.next_combat_scan_time = 0.0;
        self.next_evade_target_time = 0.0;
        self.last_threat_time = f64::NEG_INFINITY;
        self.previous_player_position = V_ZERO;
        self.has_previous_player_position = false;
    }
    /// The floating origin moved the scene.
    pub fn offset(&mut self, d: V3) {
        self.position = vadd(self.position, d);
        self.evade_target = vadd(self.evade_target, d);
        self.progress_reference = vadd(self.progress_reference, d);
        self.previous_player_position = vadd(self.previous_player_position, d);
        for t in &mut self.threats {
            *t = vadd(*t, d);
        }
        self.path.offset(d);
    }
    /// ClearCombatEvasion: answers whether anything was active.
    pub fn clear_combat_evasion(&mut self, phys: &mut dyn Phys) -> bool {
        let was = self.combat_evading || self.has_evade_target || !self.threats.is_empty();
        self.threats.clear();
        self.combat_evading = false;
        self.has_evade_target = false;
        self.evade_target = V_ZERO;
        self.next_combat_scan_time = 0.0;
        self.next_evade_target_time = 0.0;
        self.last_threat_time = f64::NEG_INFINITY;
        if self.initialized {
            self.reset_progress(phys);
        }
        was
    }
    fn reset_progress(&mut self, phys: &mut dyn Phys) {
        self.progress_reference = self.position;
        self.progress_reference_time = phys.now();
    }

    /// Tick: one frame of following. `player` is (position, forward). False when the controller could not run.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        phys: &mut dyn Phys,
        player: Option<(V3, V3)>,
        visual: Option<&mut dyn FollowVisual>,
        follow_distance: f64,
        avoid_combat: bool,
        accelerated: bool,
        dt: f64,
    ) -> bool {
        self.recovered_this_tick = false;
        let (Some((pp, pf)), Some(visual)) = (player, visual) else {
            self.actual_horizontal_speed = 0.0;
            return false;
        };
        if !self.initialized || !visual.is_interactive() {
            self.actual_horizontal_speed = 0.0;
            return false;
        }
        if let Some((gp, gf)) = visual.try_get_grounded_pose() {
            if horizontal_distance(gp, self.position) > TELEPORT_DISTANCE {
                self.position = gp;
                self.heading = gf;
                self.path.seed(pp, pf);
                self.reset_progress(phys);
            }
        }
        let recorded = self.path.record(pp, pf);
        if !recorded {
            self.reset_progress(phys);
        }
        let step = 0.0_f64.js_max(dt);
        let player_speed = observed_player_speed(
            self.previous_player_position,
            pp,
            step,
            recorded && self.has_previous_player_position,
        );
        self.previous_player_position = pp;
        self.has_previous_player_position = true;
        if avoid_combat && !accelerated {
            self.update_combat_state(phys, pp, pf);
        } else {
            self.clear_combat_evasion(phys);
        }
        let (target, target_forward) = if self.combat_evading {
            let t = self.select_or_retain_evade_target(phys, pp);
            (t, horizontal_forward(vsub(t, self.position)))
        } else {
            match self.path.try_get_point_behind(pp, follow_distance) {
                Some(b) => (b.target, b.path_forward),
                None => {
                    self.actual_horizontal_speed = 0.0;
                    visual.apply_following_pose(self.position, self.heading, 0.0);
                    return true;
                }
            }
        };
        let start = self.position;
        let target_distance = horizontal_distance(self.position, target);
        let player_distance = horizontal_distance(self.position, pp);
        let mut speed = calculate_follow_speed(target_distance, player_distance, self.combat_evading, follow_distance);
        if accelerated && recorded && !self.combat_evading {
            speed = accelerated_follow_speed(speed, player_speed, player_distance, follow_distance);
        }
        if speed > 0.0 && step > MATHF_EPSILON {
            let step_distance = target_distance.js_min(speed * step);
            if accelerated {
                self.move_grounded_in_substeps(phys, target, step_distance);
            } else {
                let dir = horizontal_forward(vsub(target, self.position));
                if let Some(g) = try_choose_grounded_step(phys, self.position, dir, step_distance) {
                    self.position = g;
                }
            }
            let delta = [self.position[0] - start[0], 0.0, self.position[2] - start[2]];
            if vsqr(delta) > 1e-6 {
                self.heading = vnorm(delta);
            }
        }
        self.actual_horizontal_speed =
            if step > MATHF_EPSILON { horizontal_distance(start, self.position) / step } else { 0.0 };
        if !self.combat_evading {
            if let Some(r) = self.update_stuck_recovery(phys, pp, pf, target_forward, speed) {
                self.position = r;
                self.recovered_this_tick = true;
                self.actual_horizontal_speed = 0.0;
            }
        }
        visual.apply_following_pose(self.position, self.heading, self.actual_horizontal_speed);
        true
    }
    fn update_combat_state(&mut self, phys: &mut dyn Phys, pp: V3, pf: V3) {
        let now = phys.now();
        if now < self.next_combat_scan_time {
            return;
        }
        self.next_combat_scan_time = now + COMBAT_SCAN_INTERVAL;
        self.threats = phys.threats();
        if should_enter_combat_evasion(true, self.threats.len()) {
            self.last_threat_time = now;
            if self.combat_evading {
                return;
            }
            self.combat_evading = true;
            self.has_evade_target = false;
            self.next_evade_target_time = 0.0;
            self.reset_progress(phys);
            return;
        }
        if self.combat_evading && now - self.last_threat_time >= COMBAT_CLEAR_DELAY {
            self.combat_evading = false;
            self.has_evade_target = false;
            self.path.seed(pp, pf);
            self.reset_progress(phys);
        }
    }
    /// IsThreatSafe: no threat within 15 m.
    pub fn is_threat_safe(&self, c: V3) -> bool {
        self.threats.iter().all(|t| {
            let (dx, dz) = (c[0] - t[0], c[2] - t[2]);
            !(dx * dx + dz * dz < THREAT_CLEARANCE * THREAT_CLEARANCE)
        })
    }
    fn select_or_retain_evade_target(&mut self, phys: &mut dyn Phys, pp: V3) -> V3 {
        let now = phys.now();
        if self.is_threat_safe(self.position) && horizontal_distance(self.position, pp) <= EVADE_COMFORT_DISTANCE {
            self.evade_target = self.position;
            self.has_evade_target = true;
            return self.evade_target;
        }
        if self.has_evade_target && now < self.next_evade_target_time && self.is_threat_safe(self.evade_target) {
            return self.evade_target;
        }
        self.next_evade_target_time = now + COMBAT_TARGET_REFRESH;
        let mut best = V_ZERO;
        let mut found = false;
        for radius in EVADE_RINGS {
            if found {
                break;
            }
            let mut best_dist = f64::INFINITY;
            for i in 0..16 {
                let angle = (f64::from(i) * PI * 2.0) / 16.0;
                let c = vadd(pp, vscale([cos(angle), 0.0, sin(angle)], radius));
                let Some(g) = try_find_ground(phys, c) else { continue };
                if !self.is_threat_safe(g) || !is_direct_path_clear(phys, self.position, g) {
                    continue;
                }
                let d = horizontal_distance(self.position, g);
                if d < best_dist {
                    best_dist = d;
                    best = g;
                    found = true;
                }
            }
        }
        if !found {
            let mut away = V_ZERO;
            for t in &self.threats {
                away = vadd(away, horizontal_forward(vsub(self.position, *t)));
            }
            away = horizontal_forward(away);
            best = try_find_ground(phys, vadd(self.position, vscale(away, EVADE_COMFORT_DISTANCE)))
                .unwrap_or(self.position);
        }
        self.evade_target = best;
        self.has_evade_target = true;
        best
    }
    fn update_stuck_recovery(
        &mut self,
        phys: &mut dyn Phys,
        pp: V3,
        pf: V3,
        target_forward: V3,
        desired: f64,
    ) -> Option<V3> {
        let now = phys.now();
        let player_distance = horizontal_distance(self.position, pp);
        if desired <= 0.0 || player_distance < RECOVERY_MIN_SEPARATION {
            self.reset_progress(phys);
            return None;
        }
        if horizontal_distance(self.position, self.progress_reference) >= PROGRESS_DISTANCE {
            self.reset_progress(phys);
            return None;
        }
        if now - self.progress_reference_time < STUCK_TIMEOUT {
            return None;
        }
        let Some(behind) = self.path.try_get_point_behind(pp, RECOVERY_TRAIL_DISTANCE) else {
            self.reset_progress(phys);
            return None;
        };
        let Some(g) = try_find_ground(phys, behind.target) else {
            self.reset_progress(phys);
            return None;
        };
        self.heading = horizontal_forward(target_forward);
        self.path.seed(pp, pf);
        self.reset_progress(phys);
        Some(g)
    }
    fn move_grounded_in_substeps(&mut self, phys: &mut dyn Phys, target: V3, total: f64) {
        let mut remaining = total;
        let mut substeps = 0;
        while remaining > MATHF_EPSILON {
            let before = horizontal_distance(self.position, target);
            let step = remaining.js_min(ACCEL_MAX_SUBSTEP);
            let dir = horizontal_forward(vsub(target, self.position));
            let Some(g) = try_choose_grounded_step(phys, self.position, dir, step) else { return };
            let moved = horizontal_distance(self.position, g);
            self.position = g;
            if moved <= MATHF_EPSILON {
                return;
            }
            remaining -= moved;
            if horizontal_distance(self.position, target) > before + 0.01 {
                return;
            }
            substeps += 1;
            if substeps >= ACCEL_MAX_SUBSTEPS {
                return;
            }
        }
    }
}

/// The trailing wagon's trail: 3-D distances, 0.08 m samples, 7 m kept, the point 2.5 m behind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WagonTrail {
    pub points: Vec<V3>,
    pub last_observed: Option<V3>,
}
impl WagonTrail {
    pub fn offset(&mut self, d: V3) {
        for p in &mut self.points {
            *p = vadd(*p, d);
        }
        if let Some(l) = &mut self.last_observed {
            *l = vadd(*l, d);
        }
    }
    pub fn seed(&mut self, player: V3, forward: V3) {
        let f = horizontal_forward(forward);
        self.points = vec![vsub(player, vscale(f, RETAINED_TRAIL_DISTANCE)), player];
        self.last_observed = Some(player);
    }
    /// IsDiscontinuity: no observation yet, a jump past 20 m, or the wagon past 30 m from the player.
    pub fn is_discontinuity(&self, player: V3, wagon: Option<V3>) -> bool {
        let Some(l) = self.last_observed else { return true };
        if vdist(player, l) > TELEPORT_DISTANCE {
            return true;
        }
        wagon.is_some_and(|w| vdist(player, w) > MAXIMUM_VISUAL_DISTANCE)
    }
    pub fn record(&mut self, player: V3, forward: V3) {
        self.last_observed = Some(player);
        let Some(&last) = self.points.last() else {
            self.seed(player, forward);
            return;
        };
        if vdist(player, last) < SAMPLE_DISTANCE {
            return;
        }
        self.points.push(player);
        let mut retained = 0.0;
        let mut remove = self.points.len() - 1;
        for i in (1..self.points.len()).rev() {
            retained += vdist(self.points[i], self.points[i - 1]);
            remove = i - 1;
            if retained >= RETAINED_TRAIL_DISTANCE {
                break;
            }
        }
        if remove > 0 {
            self.points.drain(0..remove);
        }
    }
    /// TryGetTrailingPoint: 2.5 m back along the trail.
    pub fn trailing_point(&self, current: V3) -> Option<Behind> {
        if self.points.len() < 2 {
            return None;
        }
        let mut acc = 0.0;
        let mut cursor = current;
        for p in self.points.iter().rev() {
            let seg = vsub(cursor, *p);
            let len = sqrt(vsqr(seg));
            if len <= MATHF_EPSILON {
                cursor = *p;
                continue;
            }
            if acc + len >= WAGON_FOLLOW_DISTANCE {
                let remaining = WAGON_FOLLOW_DISTANCE - acc;
                return Some(Behind {
                    target: vlerp(cursor, *p, remaining / len),
                    path_forward: vscale(seg, 1.0 / len),
                });
            }
            acc += len;
            cursor = *p;
        }
        let pf = vnorm(vsub(self.points[1], self.points[0]));
        if !(vsqr(pf) > MATHF_EPSILON) {
            return None;
        }
        Some(Behind { target: self.points[0], path_forward: pf })
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// A moving wagon's pose state (groundedPoseStep's and hitchedPoseStep's).
#[derive(Clone, Debug, PartialEq)]
pub struct WagonPose {
    pub position: V3,
    pub rotation: Quat,
    pub active: bool,
    pub last_valid_position: V3,
    pub last_valid_rotation: Quat,
    pub has_last_valid: bool,
    /// The eased ground normal.
    pub up: Option<V3>,
    /// The point it hangs from.
    pub hitch: Option<V3>,
    /// Where its wheels stand on the ground.
    pub axle: Option<V3>,
    /// A four-wheeler's bogie, degrees.
    pub steer: f64,
}
impl Default for WagonPose {
    fn default() -> Self {
        WagonPose {
            position: V_ZERO,
            rotation: quat::IDENTITY,
            active: false,
            last_valid_position: V_ZERO,
            last_valid_rotation: quat::IDENTITY,
            has_last_valid: false,
            up: None,
            hitch: None,
            axle: None,
            steer: 0.0,
        }
    }
}

fn smoothing(dt: f64) -> (f64, f64) {
    (1.0 - exp(-POSITION_SMOOTHING_RATE * dt), 1.0 - exp(-ROTATION_SMOOTHING_RATE * dt))
}

/// ApplyGroundedPose's arithmetic: the wagon a metre up the ground's normal under the path point, facing the path,
/// snapped the first time and smoothed after.
pub fn grounded_pose_step(
    phys: &mut dyn Phys,
    w: &WagonPose,
    path_position: V3,
    path_forward: V3,
    dt: f64,
) -> WagonPose {
    let mut next = w.clone();
    let hits =
        phys.raycast_all(vadd(path_position, [0.0, GROUND_RAY_HEIGHT, 0.0]), [0.0, -1.0, 0.0], GROUND_RAY_DISTANCE);
    if let Some(best) = pick_ground(&hits, path_position[1]) {
        let n = best.normal.unwrap_or([0.0, 1.0, 0.0]);
        let normal = if vsqr(n) <= MATHF_EPSILON { [0.0, 1.0, 0.0] } else { vnorm(n) };
        let project = |v: V3| vsub(v, vscale(normal, vdot(v, normal)));
        let mut fwd = project(path_forward);
        if vsqr(fwd) <= MATHF_EPSILON {
            fwd = project(quat::forward(w.rotation));
        }
        if vsqr(fwd) > MATHF_EPSILON {
            next.last_valid_position = vadd(best.point, vscale(normal, NORMAL_GROUND_OFFSET));
            next.last_valid_rotation = quat::look_rotation(vnorm(fwd), normal);
            next.has_last_valid = true;
        }
    }
    if !next.has_last_valid {
        next.active = false;
        return next;
    }
    if !w.active {
        next.position = next.last_valid_position;
        next.rotation = next.last_valid_rotation;
        next.active = true;
        return next;
    }
    let (pos_t, rot_t) = smoothing(dt);
    next.position = vlerp(w.position, next.last_valid_position, pos_t);
    next.rotation = quat::slerp(w.rotation, next.last_valid_rotation, rot_t);
    next
}

/// The fastest a hitch may honestly move, metres a second of game time.
pub const HITCH_JUMP_SPEED: f64 = 30.0;
/// How far a hitch may move in a step of `dt` game seconds before it is a jump.
pub fn hitch_jump_reach(dt: f64) -> f64 {
    TELEPORT_DISTANCE + HITCH_JUMP_SPEED * 0.0_f64.js_max(if dt.is_finite() { dt } else { 0.0 })
}
/// WagonHitch: where the hitch stood last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WagonHitch {
    pub last: Option<V3>,
}
impl WagonHitch {
    pub fn offset(&mut self, d: V3) {
        if let Some(l) = &mut self.last {
            *l = vadd(*l, d);
        }
    }
    /// Where the hitch stands this frame; whether it jumped there.
    pub fn observe(&mut self, hitch: V3, reach: f64) -> bool {
        let jumped = self.last.is_none_or(|l| horizontal_distance(hitch, l) > reach);
        self.last = Some(hitch);
        jumped
    }
    pub fn clear(&mut self) {
        self.last = None;
    }
}

/// hitchAxle: the axle `length` from `hitch` on the line from `from`, and the way it faces.
pub fn hitch_axle(from: V3, hitch: V3, length: f64, fallback: V3) -> (V3, V3) {
    let to = [hitch[0] - from[0], 0.0, hitch[2] - from[2]];
    let dir = if vsqr(to) > 1e-8 { vnorm(to) } else { horizontal_forward(fallback) };
    ([hitch[0] - dir[0] * length, hitch[1], hitch[2] - dir[2] * length], dir)
}
/// yawBetween: the signed turn in degrees from `from` to `to` about +y.
pub fn yaw_between(from: V3, to: V3) -> f64 {
    (atan2(from[2] * to[0] - from[0] * to[2], from[0] * to[0] + from[2] * to[2]) * 180.0) / PI
}
/// yawed: `v` turned `deg` degrees about +y.
pub fn yawed(v: V3, deg: f64) -> V3 {
    let a = (deg * PI) / 180.0;
    let (c, s) = (cos(a), sin(a));
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}
pub fn clamp_steer(steer: f64, limit: f64) -> f64 {
    (-limit).js_max(limit.js_min(steer))
}
/// A four-wheeler's bogie, as the model measures it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bogie {
    pub wheelbase: f64,
    pub steer_limit: f64,
}
/// bogieAxle's answer: the rear axle, the kingpin, the body's facing, the steer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BogieTurn {
    pub axle: V3,
    pub kingpin: V3,
    pub dir: V3,
    pub steer: f64,
}
/// bogieAxle: the two-stage trailer law - the kingpin follows the hitch on the pole, the rear axle the kingpin on the
/// wheelbase, the steer held to the lock.
pub fn bogie_axle(
    axle_from: V3,
    kingpin_from: Option<V3>,
    hitch: V3,
    length: f64,
    bogie: &Bogie,
    fallback: V3,
) -> BogieTurn {
    let wb = bogie.wheelbase;
    let pole = length - wb;
    let Some(kf) = kingpin_from else {
        let (axle, dir) = hitch_axle(axle_from, hitch, length, fallback);
        return BogieTurn {
            axle,
            kingpin: [hitch[0] - dir[0] * pole, hitch[1], hitch[2] - dir[2] * pole],
            dir,
            steer: 0.0,
        };
    };
    let (k_axle, k_dir) = hitch_axle(kf, hitch, pole, fallback);
    let (a_axle, a_dir) = hitch_axle(axle_from, k_axle, wb, k_dir);
    let steer = yaw_between(a_dir, k_dir);
    let held = clamp_steer(steer, bogie.steer_limit);
    if held == steer {
        return BogieTurn { axle: a_axle, kingpin: k_axle, dir: a_dir, steer };
    }
    let dir = yawed(k_dir, -held);
    BogieTurn { axle: [k_axle[0] - dir[0] * wb, k_axle[1], k_axle[2] - dir[2] * wb], kingpin: k_axle, dir, steer: held }
}
/// steerToward: a four-wheeler's steer toward `hitch` from its body at `axle` facing `forward`.
pub fn steer_toward(axle: V3, forward: V3, hitch: V3, bogie: &Bogie) -> f64 {
    let f = horizontal_forward(forward);
    let to = [hitch[0] - (axle[0] + f[0] * bogie.wheelbase), 0.0, hitch[2] - (axle[2] + f[2] * bogie.wheelbase)];
    if vsqr(to) > 1e-8 {
        clamp_steer(yaw_between(f, to), bogie.steer_limit)
    } else {
        0.0
    }
}

/// hitchedPoseStep: the pose a hitched wagon takes this frame - its axle `length` from the hitch on its shafts, on the
/// ground found under it, the height and tilt eased. `seed` where an unplaced wagon already stands, `seed_forward` the
/// way its body faced; `bogie` a four-wheeler's.
#[allow(clippy::too_many_arguments)]
pub fn hitched_pose_step(
    phys: &mut dyn Phys,
    w: &WagonPose,
    hitch: V3,
    hitch_forward: V3,
    length: f64,
    dt: f64,
    seed: Option<V3>,
    bogie: Option<&Bogie>,
    seed_forward: Option<V3>,
) -> WagonPose {
    let mut next = w.clone();
    next.hitch = Some(hitch);
    let from = if w.active {
        w.axle.unwrap_or(w.position)
    } else {
        seed.unwrap_or_else(|| vsub(hitch, vscale(horizontal_forward(hitch_forward), length)))
    };
    let two = bogie.filter(|b| length > b.wheelbase);
    let body_from = if w.active {
        Some(quat::forward(w.rotation))
    } else if seed.is_some() {
        seed_forward
    } else {
        None
    };
    let (axle, dir) = match two {
        Some(b) => {
            let kingpin_from = body_from.map(|bf| vadd(from, vscale(horizontal_forward(bf), b.wheelbase)));
            let t = bogie_axle(from, kingpin_from, hitch, length, b, hitch_forward);
            next.steer = t.steer;
            (t.axle, t.dir)
        }
        None => {
            next.steer = 0.0;
            hitch_axle(from, hitch, length, hitch_forward)
        }
    };
    let hits = phys.raycast_all(vadd(axle, [0.0, GROUND_RAY_HEIGHT, 0.0]), [0.0, -1.0, 0.0], GROUND_RAY_DISTANCE);
    let mut ground = None;
    if let Some(best) = pick_ground(&hits, hitch[1]) {
        let n = best.normal.unwrap_or([0.0, 1.0, 0.0]);
        let g = if vsqr(n) <= MATHF_EPSILON { [0.0, 1.0, 0.0] } else { vnorm(n) };
        ground = Some(g);
        next.last_valid_position = vadd(best.point, vscale(g, NORMAL_GROUND_OFFSET));
        next.axle = Some([axle[0], best.point[1], axle[2]]);
        next.has_last_valid = true;
    } else if w.has_last_valid {
        next.last_valid_position = [axle[0], w.last_valid_position[1], axle[2]];
        let y = w.axle.map_or(w.last_valid_position[1] - NORMAL_GROUND_OFFSET, |a| a[1]);
        next.axle = Some([axle[0], y, axle[2]]);
    } else {
        next.axle = Some(axle);
    }
    if !next.has_last_valid {
        next.active = false;
        return next;
    }
    let was_up = w.up.unwrap_or([0.0, 1.0, 0.0]);
    let target_up = ground.unwrap_or(was_up);
    let (up, y) = if !w.active {
        next.active = true;
        (target_up, next.last_valid_position[1])
    } else {
        let (pos_t, rot_t) = smoothing(dt);
        let u = vlerp(was_up, target_up, rot_t);
        let up = if vsqr(u) > MATHF_EPSILON { vnorm(u) } else { target_up };
        (up, w.position[1] + (next.last_valid_position[1] - w.position[1]) * pos_t)
    };
    let mut fwd = vsub(dir, vscale(up, vdot(dir, up)));
    if vsqr(fwd) <= MATHF_EPSILON {
        fwd = dir;
    }
    next.up = Some(up);
    next.position = [next.last_valid_position[0], y, next.last_valid_position[2]];
    next.rotation = quat::look_rotation(vnorm(fwd), up);
    next.last_valid_rotation = next.rotation;
    next
}
