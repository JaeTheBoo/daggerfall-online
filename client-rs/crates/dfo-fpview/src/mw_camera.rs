//! The Morrowind camera machine (src/player/mwCamera.js): first or third person, the base distance and the wheel's
//! zoom law (camera.lua), the over-the-shoulder focal offset and its transition (camera.cpp), and the frame's eye
//! with the ceiling guard and the pull-in cast. Morrowind units convert to metres only at the eye. Also the helm's
//! zoom ratio (src/player/seaZoom.js), which both cameras use.

use dfo_mw::fp_tables::MW_UNITS_PER_METER;
use dfo_mw::jsmath::{hypot, hypot3, v8math};

pub const FOCAL_HEIGHT: f64 = 124.0;
pub const BASE_DISTANCE: f64 = 192.0;
pub const MIN_DISTANCE: f64 = 30.0;
pub const MAX_DISTANCE: f64 = 800.0;
pub const WHEEL_STEP: f64 = 10.0;
pub const CAMERA_OBSTACLE_LIMIT: f64 = 5.0;
pub const FOCAL_OBSTACLE_LIMIT: f64 = 10.0;
pub const SHOULDER_OFFSET: [f64; 2] = [30.0, -10.0];
pub const COMBAT_OFFSET: [f64; 2] = [0.0, 15.0];
pub const FOCAL_SPEED_COMBAT: f64 = 5.0;
pub const FOCAL_SPEED_NORMAL: f64 = 1.0;
pub const SHOULDER_SIDES: [&str; 3] = ["off", "right", "left"];
/// camera.cpp:323-331's pitch clamp.
pub const PITCH_LIMIT: f64 = std::f64::consts::FRAC_PI_2 - 0.000001;

/// src/player/seaZoom.js: a helm's zoom reach in hull half-extents, and one notch's ratio.
pub const SEA_ZOOM_REACH: f64 = 3.0;
pub const SEA_ZOOM_RATIO: f64 = 1.5;

pub fn sea_zoom_reach(half_extent: f64) -> f64 {
    if half_extent.is_finite() && half_extent > 0.0 {
        half_extent * SEA_ZOOM_REACH
    } else {
        0.0
    }
}

/// One notch past the foot's far end: the distance by the ratio, within [foot_far, far]; clicks > 0 is in.
pub fn sea_zoom_step(distance: f64, clicks: f64, foot_far: f64, far: f64) -> f64 {
    let d = distance * SEA_ZOOM_RATIO.powf(-clicks);
    far.min(foot_far.max(d))
}

/// camera.cpp:247-294: the focal point's transition, in MW units.
#[derive(Clone, Debug)]
pub struct FocalOffset {
    current: [f64; 2],
    target: [f64; 2],
    coef: f64,
    speed: [f64; 2],
    prev_speed: [f64; 2],
    prev_extra: [f64; 2],
    prev_influence: f64,
    skip: bool,
}

impl Default for FocalOffset {
    fn default() -> Self {
        Self {
            current: [0.0; 2],
            target: [0.0; 2],
            coef: 1.0,
            speed: [0.0; 2],
            prev_speed: [0.0; 2],
            prev_extra: [0.0; 2],
            prev_influence: 0.0,
            skip: true,
        }
    }
}

impl FocalOffset {
    pub fn current(&self) -> [f64; 2] {
        self.current
    }
    pub fn target(&self) -> [f64; 2] {
        self.target
    }
    pub fn set_speed(&mut self, v: f64) {
        self.coef = v;
    }
    pub fn set_target(&mut self, v: [f64; 2]) {
        self.target = v;
        self.prev_speed = self.speed;
        self.prev_influence = 1.0;
    }
    pub fn instant(&mut self) {
        self.skip = true;
    }
    pub fn step(&mut self, dt: f64) -> [f64; 2] {
        if !(dt > 0.0) {
            return self.current;
        }
        if self.skip {
            self.skip = false;
            self.prev_extra = [0.0; 2];
            self.prev_influence = 0.0;
            self.current = self.target;
        }
        let old = self.current;
        if self.prev_influence > 0.0 {
            self.current = [self.current[0] - self.prev_extra[0], self.current[1] - self.prev_extra[1]];
            self.prev_extra = [
                self.prev_extra[0] / self.prev_influence + self.prev_speed[0] * dt,
                self.prev_extra[1] / self.prev_influence + self.prev_speed[1] * dt,
            ];
            self.prev_influence = (self.prev_influence - dt * self.coef).max(0.0);
            self.prev_extra = [self.prev_extra[0] * self.prev_influence, self.prev_extra[1] * self.prev_influence];
            self.current = [self.current[0] + self.prev_extra[0], self.current[1] + self.prev_extra[1]];
        }
        let delta = [self.target[0] - self.current[0], self.target[1] - self.current[1]];
        let dl = hypot(&delta);
        if dl > 0.0 {
            let k = (dt * (1.0 + 5.0 / dl) * self.coef * (1.0 - self.prev_influence)).min(1.0);
            self.current = [self.current[0] + delta[0] * k, self.current[1] + delta[1] * k];
        } else {
            self.prev_extra = [0.0; 2];
            self.prev_influence = 0.0;
        }
        self.speed = [(self.current[0] - old[0]) / dt, (self.current[1] - old[1]) / dt];
        self.current
    }
}

/// A sphere sweep: from, radius, direction, length; the hit distance.
pub type Spherecast<'a> = &'a dyn Fn([f64; 3], f64, [f64; 3], f64) -> Option<f64>;

/// One frame's inputs to [`MwCamera::eye`]. `spherecast` reports the swept sphere's own distance; `raycast` (the
/// fallback) takes the limit off the hit.
pub struct MwEyeIn<'a> {
    pub fp_eye: [f64; 3],
    pub feet: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub height_scale: f64,
    pub raycast: Option<crate::eotb::camera::Raycast<'a>>,
    pub spherecast: Option<Spherecast<'a>>,
    pub pivot_floor: Option<f64>,
}

/// The saved pose (camera.lua onSave, REC_CAM_).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MwCameraPose {
    pub first_person: bool,
    pub base_distance: f64,
}

#[derive(Clone, Debug)]
pub struct MwCamera {
    first_person: bool,
    base_distance: f64,
    sea_far: f64,
    camera_distance: f64,
    queued_first_person: Option<bool>,
    shoulder: &'static str,
    shoulder_state: Option<&'static str>,
    no_third_last: bool,
    focal: FocalOffset,
}

impl Default for MwCamera {
    fn default() -> Self {
        Self {
            first_person: true,
            base_distance: BASE_DISTANCE,
            sea_far: 0.0,
            camera_distance: 0.0,
            queued_first_person: None,
            shoulder: "off",
            shoulder_state: None,
            no_third_last: true,
            focal: FocalOffset::default(),
        }
    }
}

impl MwCamera {
    pub fn new() -> Self {
        Self::default()
    }
    fn set_first_person(&mut self, next: bool, ready: bool) {
        if next == self.first_person {
            self.queued_first_person = None;
            return;
        }
        if !ready {
            self.queued_first_person = Some(next);
            return;
        }
        self.first_person = next;
        self.queued_first_person = None;
    }

    fn zoom(&mut self, delta: f64, ready: bool) {
        if !self.first_person {
            let obstacle_delta = self.base_distance - self.camera_distance;
            if self.sea_far > MAX_DISTANCE && !(delta > 0.0 && self.base_distance == MIN_DISTANCE) {
                let notch = (delta / WHEEL_STEP).clamp(-1.0, 1.0);
                let from = if delta > 0.0 {
                    MIN_DISTANCE.max(self.base_distance - obstacle_delta.max(0.0))
                } else {
                    self.base_distance
                };
                if delta > 0.0 || obstacle_delta < self.base_distance * (SEA_ZOOM_RATIO - 1.0) {
                    self.base_distance = sea_zoom_step(from, notch, MIN_DISTANCE, self.sea_far);
                }
                return;
            }
            if delta > 0.0 && self.base_distance == MIN_DISTANCE {
                self.set_first_person(true, ready);
            } else if delta > 0.0 || obstacle_delta < -delta {
                self.base_distance = (self.base_distance - delta - obstacle_delta).clamp(MIN_DISTANCE, MAX_DISTANCE);
            }
        } else if delta < 0.0 {
            self.set_first_person(false, ready);
            self.base_distance = MIN_DISTANCE;
        }
    }

    pub fn mode(&self) -> &'static str {
        if self.first_person {
            "first"
        } else {
            "third"
        }
    }
    pub fn third_person(&self) -> bool {
        !self.first_person
    }
    pub fn queued(&self) -> Option<bool> {
        self.queued_first_person
    }
    pub fn base_distance(&self) -> f64 {
        self.base_distance
    }
    pub fn camera_distance(&self) -> f64 {
        self.camera_distance
    }
    pub fn shoulder(&self) -> &'static str {
        self.shoulder
    }
    pub fn shoulder_state(&self) -> Option<&'static str> {
        self.shoulder_state
    }
    pub fn focal_offset(&self) -> [f64; 2] {
        self.focal.current()
    }

    /// Wheel notches: +1 a click in, -1 out; `ready` gates the first-person crossing.
    pub fn wheel(&mut self, clicks: i32, ready: bool) {
        if clicks == 0 {
            return;
        }
        self.zoom(clicks as f64 * WHEEL_STEP, ready);
    }

    pub fn set_shoulder(&mut self, side: &str) {
        let next = SHOULDER_SIDES.iter().copied().find(|s| *s == side).unwrap_or("off");
        if next != self.shoulder {
            self.shoulder = next;
            self.no_third_last = true;
        }
    }

    /// The frame's shoulder: third_person.lua M.update without its distance terms, then the focal transition.
    /// `stance`: "combat", "swimming" or None.
    pub fn step_shoulder(&mut self, dt: f64, stance: Option<&str>) {
        if self.first_person {
            self.no_third_last = true;
            self.focal.step(dt);
            return;
        }
        if self.shoulder == "off" {
            if self.no_third_last {
                self.focal.set_target([0.0, 0.0]);
                self.focal.instant();
                self.no_third_last = false;
            }
            self.shoulder_state = None;
            self.focal.step(dt);
            return;
        }
        let own = if self.shoulder == "left" { "left" } else { "right" };
        let old = self.shoulder_state;
        self.shoulder_state = Some(match stance {
            Some("combat") => "combat",
            Some("swimming") => "swimming",
            _ => own,
        });
        if old != self.shoulder_state || self.no_third_last {
            self.focal.set_speed(if old == Some("combat") || self.shoulder_state == Some("combat") {
                FOCAL_SPEED_COMBAT
            } else {
                FOCAL_SPEED_NORMAL
            });
            self.focal.set_target(match self.shoulder_state {
                Some("right") => SHOULDER_OFFSET,
                Some("left") => [-SHOULDER_OFFSET[0], SHOULDER_OFFSET[1]],
                _ => COMBAT_OFFSET,
            });
        }
        if self.no_third_last {
            self.focal.instant();
            self.no_third_last = false;
        }
        self.focal.step(dt);
    }

    /// camera.cpp:135: a queued view change lands once the upper body is ready.
    pub fn update(&mut self, ready: bool) {
        if let Some(q) = self.queued_first_person {
            if ready {
                self.set_first_person(q, true);
            }
        }
    }

    /// The helm's reach (m): the far end the wheel zooms to while sailing.
    pub fn set_sea_reach(&mut self, metres: f64) {
        self.sea_far = if metres.is_finite() && metres * MW_UNITS_PER_METER > MAX_DISTANCE {
            metres * MW_UNITS_PER_METER
        } else {
            0.0
        };
        let cap = MAX_DISTANCE.max(self.sea_far);
        if self.base_distance > cap {
            self.base_distance = cap;
        }
    }
    pub fn sea_far(&self) -> f64 {
        self.sea_far
    }

    pub fn state(&self) -> MwCameraPose {
        MwCameraPose { first_person: self.first_person, base_distance: self.base_distance.min(MAX_DISTANCE) }
    }
    /// Restore: `first_person` and a finite `base_distance` (clamped) where given.
    pub fn restore(&mut self, first_person: Option<bool>, base_distance: Option<f64>) {
        if let Some(f) = first_person {
            self.first_person = f;
        }
        if let Some(d) = base_distance.filter(|d| d.is_finite()) {
            self.base_distance = d.clamp(MIN_DISTANCE, MAX_DISTANCE);
        }
        self.queued_first_person = None;
    }

    /// The frame's eye (camera.cpp:160-209) in metres.
    pub fn eye(&mut self, e: &MwEyeIn) -> crate::eotb::camera::EyeOut {
        use crate::eotb::camera::EyeOut;
        if self.first_person {
            self.camera_distance = 0.0;
            return EyeOut { eye: e.fp_eye, third_person: false, distance: 0.0, focal: None, look: None };
        }
        let u = 1.0 / MW_UNITS_PER_METER;
        let (feet, yaw, pitch) = (e.feet, e.yaw, e.pitch);
        let mut focal = [
            feet[0],
            (feet[1] + FOCAL_HEIGHT * e.height_scale * u).max(e.pivot_floor.unwrap_or(f64::NEG_INFINITY)),
            feet[2],
        ];
        let sphere = e.spherecast;
        let ray = e.raycast;
        let has_cast = sphere.is_some() || ray.is_some();
        let cast = |o: [f64; 3], d: [f64; 3], m: f64, r: f64| -> Option<f64> {
            if let Some(s) = sphere {
                s(o, r, d, m)
            } else if let Some(rc) = ray {
                rc(o, d, m)
            } else {
                None
            }
        };
        let fo = self.focal.current();
        let shoulder_on = has_cast && (fo[0] != 0.0 || fo[1] != 0.0);
        if fo[0] != 0.0 || fo[1] != 0.0 {
            focal[0] += v8math::cos(yaw) * fo[0] * u;
            focal[1] += fo[1] * u;
            focal[2] -= v8math::sin(yaw) * fo[0] * u;
            if let Some(p) = e.pivot_floor {
                focal[1] = focal[1].max(p);
            }
        }
        if shoulder_on {
            let run = [v8math::cos(yaw) * fo[0] * u, (fo[1] + FOCAL_OBSTACLE_LIMIT) * u, -v8math::sin(yaw) * fo[0] * u];
            let len = hypot3(run[0], run[1], run[2]);
            let dir = [run[0] / len, run[1] / len, run[2] / len];
            let from = [focal[0] - run[0], focal[1] - run[1], focal[2] - run[2]];
            let hit = cast(from, dir, len, FOCAL_OBSTACLE_LIMIT * u);
            if let Some(h) = hit.filter(|&h| h < len) {
                let k = (if sphere.is_some() { h } else { h - FOCAL_OBSTACLE_LIMIT * u }).max(0.0);
                for i in 0..3 {
                    focal[i] = from[i] + dir[i] * k;
                }
            }
        } else if has_cast {
            let guard = FOCAL_OBSTACLE_LIMIT * u;
            if let Some(up) = cast([focal[0], focal[1] - guard, focal[2]], [0.0, 1.0, 0.0], guard * 2.0, guard) {
                if up < guard * 2.0 {
                    let ceiling_y = focal[1] - guard + up;
                    focal[1] = (focal[1] - guard).max(focal[1].min(ceiling_y - guard));
                }
            }
        }
        let cp = v8math::cos(pitch);
        let fwd = [v8math::sin(yaw) * cp, v8math::sin(pitch), v8math::cos(yaw) * cp];
        let mut dist = self.base_distance * u;
        if has_cast {
            let limit = CAMERA_OBSTACLE_LIMIT * u;
            if let Some(h) = cast(focal, [-fwd[0], -fwd[1], -fwd[2]], dist, limit) {
                if h < dist {
                    dist = (if sphere.is_some() { h } else { h - limit }).max(0.0);
                }
            }
        }
        self.camera_distance = dist * MW_UNITS_PER_METER;
        EyeOut {
            eye: [focal[0] - fwd[0] * dist, focal[1] - fwd[1] * dist, focal[2] - fwd[2] * dist],
            third_person: true,
            distance: dist,
            focal: Some(focal),
            look: None,
        }
    }
}
