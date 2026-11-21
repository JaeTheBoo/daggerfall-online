//! src/world/passiveFish.js `PassiveFishSchool` and `PassiveFish`: how a passive fish and its school swim - the school's
//! cruise and its three seconds of flight, a fish's wander, its dart from the player, its turn off an obstacle, and the
//! water it is held in. dfo-worldrules `fish` holds the rest of the file (the species, the pick, the placement) and left
//! these out as drawing; they are rule here: a fish is a loot container the player takes within reach, so where it
//! swims is where it can be caught, and every step draws from the same Unity stream the spawners roll from.

use std::cell::RefCell;
use std::rc::Rc;

use dfo_motor::jsmath::{cos, hypot3, max, sin};
use dfo_worldrules::fish::{normalized, range_float, range_int, reflect3, vector3_slerp, Column, WaterColumns};

type V3 = [f64; 3];
/// A roll: `Random.value`.
pub type Roll<'a> = &'a mut dyn FnMut() -> f64;

pub const SCHOOL_CRUISE_SPEED: f64 = 0.95;
pub const SCHOOL_DISRUPTED_SPEED: f64 = 1.45;
pub const SCHOOL_DIRECTION_HOLD: [f64; 2] = [2.2, 4.4];
pub const SCHOOL_DISRUPTED_MEMORY_SECONDS: f64 = 3.0;
pub const SCHOOL_SEAFLOOR_CLEARANCE: f64 = 1.2;
pub const SCHOOL_SURFACE_CLEARANCE: f64 = 1.4;
pub const MINIMUM_SWIM_DEPTH: f64 = 2.0;
pub const BASE_CRUISE_SPEED: f64 = 1.2;
pub const BASE_FLEE_SPEED: f64 = 3.5;
pub const FLEE_DISTANCE: f64 = 8.0;
pub const TURN_INTERVAL: [f64; 2] = [5.0, 9.0];
pub const CRUISE_TURN_SHARPNESS: f64 = 0.75;
pub const SCHOOL_CRUISE_TURN_SHARPNESS: f64 = 2.0;
pub const SCHOOL_COHESION_WEIGHT: f64 = 0.35;
pub const SCHOOL_RETURN_COHESION_WEIGHT: f64 = 1.25;
pub const FLEE_TURN_SHARPNESS: f64 = 9.0;
pub const FLEE_DART_ANGLE: [f64; 2] = [35.0, 75.0];
pub const FLEE_DART_VERTICAL_BIAS: f64 = 0.18;
pub const FISH_SEAFLOOR_CLEARANCE: f64 = 0.8;
pub const FISH_SURFACE_CLEARANCE: f64 = 1.4;
pub const WATER_COLUMN_REFRESH_INTERVAL: f64 = 0.25;
pub const DISTANT_UPDATE_DISTANCE: f64 = 160.0;
pub const DISTANT_UPDATE_INTERVAL: f64 = 0.25;
pub const OBSTACLE_PROBE_FRAME_INTERVAL: f64 = 5.0;
pub const OBSTACLE_PROBE_PLAYER_DISTANCE: f64 = 60.0;
pub const COLLISION_PROBE_DISTANCE: f64 = 0.6;
pub const COLLISION_PROBE_MARGIN: f64 = 0.15;

fn sqr_mag(v: V3) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn neg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// src/scenes/magicCandle.js `insideUnitSphere` (Random.insideUnitSphere): 32 tries by rejection, then the centre.
pub fn inside_unit_sphere(roll: Roll) -> V3 {
    for _ in 0..32 {
        let x = roll() * 2.0 - 1.0;
        let y = roll() * 2.0 - 1.0;
        let z = roll() * 2.0 - 1.0;
        if x * x + y * y + z * z <= 1.0 {
            return [x, y, z];
        }
    }
    [0.0; 3]
}

/// What a school and its fish ask of the world besides the water columns: Physics.Raycast (triggers ignored), the
/// hit's normal.
pub trait FishWorld: WaterColumns {
    fn raycast(&self, origin: V3, dir: V3, max_distance: f64) -> Option<V3>;
}

/// The frame a school and its fish read (PassiveFishBehaviour.PumpAll fills it once a frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishFrame {
    /// Time.time (s).
    pub time: f64,
    /// Time.deltaTime (s).
    pub dt: f64,
    /// Time.frameCount.
    pub frame: f64,
    pub player_pos: V3,
    /// UpdateDistanceVisibility's reach this frame.
    pub visible_distance: f64,
}

/// PassiveFishSchool.
#[derive(Debug, Clone, PartialEq)]
pub struct School {
    pub center: V3,
    pub radius: f64,
    pub cruise_speed_multiplier: f64,
    pub flee_speed_multiplier: f64,
    pub cruise_direction: V3,
    pub disrupted_direction: V3,
    pub next_direction_time: f64,
    pub disrupted_until: f64,
    pub last_update_frame: f64,
}

/// A school its fish share.
pub type SchoolRef = Rc<RefCell<School>>;

impl School {
    pub fn new(start_center: V3, school_radius: f64, cruise: f64, flee: f64, time: f64, roll: Roll) -> Self {
        let mut s = School {
            center: start_center,
            radius: max(0.1, school_radius),
            cruise_speed_multiplier: cruise,
            flee_speed_multiplier: flee,
            cruise_direction: [0.0, 0.0, 1.0],
            disrupted_direction: [0.0, 0.0, 1.0],
            next_direction_time: 0.0,
            disrupted_until: 0.0,
            last_update_frame: -1.0,
        };
        s.pick_cruise_direction(time, roll);
        s.disrupted_direction = s.cruise_direction;
        s
    }

    pub fn is_disrupted(&self, time: f64) -> bool {
        time < self.disrupted_until
    }

    pub fn current_direction(&self, time: f64) -> V3 {
        if self.is_disrupted(time) {
            self.disrupted_direction
        } else {
            self.cruise_direction
        }
    }

    /// ReportThreat: away from the player, flattened to a quarter of its climb, for three seconds.
    pub fn report_threat(&mut self, away: V3, time: f64) {
        let a = [away[0], away[1] * 0.25, away[2]];
        if sqr_mag(a) < 0.01 {
            return;
        }
        self.disrupted_direction = normalized(a);
        self.disrupted_until = time + SCHOOL_DISRUPTED_MEMORY_SECONDS;
    }

    /// GetFleeDirection: from the player, flattened likewise; else the disrupted heading; else the cruise.
    pub fn flee_direction(&self, fish_pos: V3, player_pos: V3) -> V3 {
        let v = [fish_pos[0] - player_pos[0], (fish_pos[1] - player_pos[1]) * 0.25, fish_pos[2] - player_pos[2]];
        if sqr_mag(v) > 0.01 {
            return normalized(v);
        }
        if sqr_mag(self.disrupted_direction) > 0.01 {
            self.disrupted_direction
        } else {
            self.cruise_direction
        }
    }

    /// Update: once a frame, whichever of its fish asks first.
    pub fn update(&mut self, w: &dyn FishWorld, f: &FishFrame, roll: Roll) {
        if self.last_update_frame == f.frame {
            return;
        }
        self.last_update_frame = f.frame;
        if !self.is_disrupted(f.time) && f.time >= self.next_direction_time {
            self.pick_cruise_direction(f.time, roll);
        }
        let dir = self.current_direction(f.time);
        if sqr_mag(dir) < 0.01 {
            return;
        }
        let speed = if self.is_disrupted(f.time) {
            SCHOOL_DISRUPTED_SPEED * self.flee_speed_multiplier
        } else {
            SCHOOL_CRUISE_SPEED * self.cruise_speed_multiplier
        };
        self.move_center(w, normalized(dir), speed, f);
    }

    /// PickCruiseDirection: insideUnitSphere flattened to 0.15 of its climb (forward when nothing is left), held 2.2 to
    /// 4.4 s.
    pub fn pick_cruise_direction(&mut self, time: f64, roll: Roll) {
        let mut c = inside_unit_sphere(roll);
        c[1] *= 0.15;
        self.cruise_direction = if sqr_mag(c) < 0.01 { [0.0, 0.0, 1.0] } else { normalized(c) };
        self.next_direction_time = time + range_float(SCHOOL_DIRECTION_HOLD[0], SCHOOL_DIRECTION_HOLD[1], roll);
    }

    /// MoveCenter: out of the sea or into water under 2 m, both headings turn about; else the step, kept off the floor
    /// and the surface.
    fn move_center(&mut self, w: &dyn FishWorld, d: V3, speed: f64, f: &FishFrame) {
        let mut next = [
            self.center[0] + d[0] * speed * f.dt,
            self.center[1] + d[1] * speed * f.dt,
            self.center[2] + d[2] * speed * f.dt,
        ];
        let col = w.column(next[0], next[2]);
        let Some(col) = col.filter(|c| c.depth.partial_cmp(&MINIMUM_SWIM_DEPTH) != Some(std::cmp::Ordering::Less))
        else {
            self.cruise_direction = neg(self.cruise_direction);
            self.disrupted_direction = neg(self.disrupted_direction);
            self.next_direction_time = f.time + 1.0;
            return;
        };
        let lo = w.rendered_seafloor_y(&col, next[0], next[2]) + SCHOOL_SEAFLOOR_CLEARANCE;
        let hi = col.ocean_y - SCHOOL_SURFACE_CLEARANCE;
        if next[1] < lo {
            next[1] = lo;
            self.cruise_direction[1] = self.cruise_direction[1].abs();
            self.disrupted_direction[1] = self.disrupted_direction[1].abs();
        } else if next[1] > hi {
            next[1] = hi;
            self.cruise_direction[1] = -self.cruise_direction[1].abs();
            self.disrupted_direction[1] = -self.disrupted_direction[1].abs();
        }
        self.center = next;
    }
}

/// The fish's own numbers at birth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishInit {
    pub position: V3,
    pub cruise_multiplier: f64,
    pub flee_multiplier: f64,
    pub dart_hold_min: f64,
    pub dart_hold_max: f64,
}

/// PassiveFishBehaviour.
#[derive(Debug, Clone)]
pub struct Fish {
    pub position: V3,
    /// How many items its loot holds (None: no loot container).
    pub loot_items: Option<usize>,
    pub cruise_speed_multiplier: f64,
    pub flee_speed_multiplier: f64,
    pub school: Option<SchoolRef>,
    pub flee_dart_hold_min: f64,
    pub flee_dart_hold_max: f64,
    pub swim_direction: V3,
    pub target_direction: V3,
    pub flee_dart_direction: V3,
    pub next_turn_time: f64,
    pub next_flee_dart_time: f64,
    pub school_offset: V3,
    pub last_safe_position: V3,
    pub has_last_safe_position: bool,
    pub cached_column: Option<Column>,
    pub next_water_column_refresh_time: f64,
    pub obstacle_probe_frame_offset: f64,
    pub next_distant_update_time: f64,
    pub visible: bool,
    pub destroyed: bool,
}

impl Fish {
    /// Initialize: `time` is Time.time at the spawn.
    pub fn new(o: FishInit, loot_items: Option<usize>, school: Option<SchoolRef>, time: f64, roll: Roll) -> Self {
        let hold_min = max(0.1, o.dart_hold_min);
        let school_offset = match &school {
            Some(s) => {
                let c = s.borrow().center;
                [o.position[0] - c[0], o.position[1] - c[1], o.position[2] - c[2]]
            }
            None => [0.0; 3],
        };
        let obstacle_probe_frame_offset = range_int(0.0, OBSTACLE_PROBE_FRAME_INTERVAL, roll);
        let next_distant_update_time = time + roll() * DISTANT_UPDATE_INTERVAL;
        let mut fish = Fish {
            position: o.position,
            loot_items,
            cruise_speed_multiplier: o.cruise_multiplier,
            flee_speed_multiplier: o.flee_multiplier,
            school,
            flee_dart_hold_min: hold_min,
            flee_dart_hold_max: max(hold_min, o.dart_hold_max),
            swim_direction: [0.0; 3],
            target_direction: [0.0; 3],
            flee_dart_direction: [0.0; 3],
            next_turn_time: 0.0,
            next_flee_dart_time: 0.0,
            school_offset,
            last_safe_position: o.position,
            has_last_safe_position: true,
            cached_column: None,
            next_water_column_refresh_time: 0.0,
            obstacle_probe_frame_offset,
            next_distant_update_time,
            visible: true,
            destroyed: false,
        };
        fish.pick_wander_direction(time, roll);
        fish
    }

    /// ManagedUpdate: false once the fish is gone (its loot emptied: the object destroyed).
    pub fn managed_update(&mut self, w: &dyn FishWorld, f: &FishFrame, roll: Roll) -> bool {
        if self.destroyed {
            return false;
        }
        if self.loot_items == Some(0) {
            self.destroyed = true;
            return false;
        }
        let mut away = [
            self.position[0] - f.player_pos[0],
            self.position[1] - f.player_pos[1],
            self.position[2] - f.player_pos[2],
        ];
        let sq = sqr_mag(away);
        let distant = !self.update_distance_visibility(f) || sq > DISTANT_UPDATE_DISTANCE * DISTANT_UPDATE_DISTANCE;
        if distant && f.time < self.next_distant_update_time {
            return true;
        }
        if distant {
            self.next_distant_update_time = f.time + DISTANT_UPDATE_INTERVAL + roll() * 0.05;
        }
        let mut speed = BASE_CRUISE_SPEED * self.cruise_speed_multiplier;
        let mut sharpness = CRUISE_TURN_SHARPNESS;
        let threat = sq < FLEE_DISTANCE * FLEE_DISTANCE;
        let school = self.school.clone();
        if let Some(s) = &school {
            if threat {
                s.borrow_mut().report_threat(away, f.time);
            }
            s.borrow_mut().update(w, f, roll);
        }
        let disrupted = school.as_ref().is_some_and(|s| s.borrow().is_disrupted(f.time));
        if threat || disrupted {
            away[1] *= 0.25;
            let mut flee = match &school {
                Some(s) => s.borrow().flee_direction(self.position, f.player_pos),
                None => away,
            };
            if sqr_mag(flee) > 0.01 {
                flee = normalized(flee);
                self.refresh_flee_dart(flee, f, roll);
                self.target_direction =
                    if sqr_mag(self.flee_dart_direction) > 0.01 { self.flee_dart_direction } else { flee };
            }
            speed = BASE_FLEE_SPEED * self.flee_speed_multiplier;
            sharpness = FLEE_TURN_SHARPNESS;
            self.next_turn_time = f.time + 1.0;
        } else {
            self.swim_with_school(f, roll);
            if school.is_some() {
                sharpness = SCHOOL_CRUISE_TURN_SHARPNESS;
            }
        }
        if sqr_mag(self.target_direction) > 0.01 {
            self.swim_direction = vector3_slerp(self.swim_direction, self.target_direction, f.dt * sharpness);
            self.swim_direction = if sqr_mag(self.swim_direction) > 0.01 {
                normalized(self.swim_direction)
            } else {
                self.target_direction
            };
        }
        let step = self.swim_direction.map(|c| c * speed * f.dt);
        if !self.try_avoid_obstacle(w, step, f) {
            for (p, s) in self.position.iter_mut().zip(step) {
                *p += s;
            }
        }
        self.clamp_to_water(w, f);
        true
    }

    /// UpdateDistanceVisibility: drawn and clickable within the frame's reach, flat distance.
    pub fn update_distance_visibility(&mut self, f: &FishFrame) -> bool {
        let dx = self.position[0] - f.player_pos[0];
        let dz = self.position[2] - f.player_pos[2];
        self.visible = dx * dx + dz * dz <= f.visible_distance * f.visible_distance;
        self.visible
    }

    /// TryAvoidObstacle: every fifth frame within 60 m, a ray ahead; a hit reflects the heading and the step is not
    /// taken.
    fn try_avoid_obstacle(&mut self, w: &dyn FishWorld, step: V3, f: &FishFrame) -> bool {
        if sqr_mag(step) < 1e-6 {
            return false;
        }
        let d = [
            self.position[0] - f.player_pos[0],
            self.position[1] - f.player_pos[1],
            self.position[2] - f.player_pos[2],
        ];
        if sqr_mag(d) > OBSTACLE_PROBE_PLAYER_DISTANCE * OBSTACLE_PROBE_PLAYER_DISTANCE {
            return false;
        }
        if (f.frame + self.obstacle_probe_frame_offset) % OBSTACLE_PROBE_FRAME_INTERVAL != 0.0 {
            return false;
        }
        let reach = max(COLLISION_PROBE_DISTANCE, hypot3(step[0], step[1], step[2]) * 5.0 + COLLISION_PROBE_MARGIN);
        let Some(normal) = w.raycast(self.position, self.swim_direction, reach) else { return false };
        let mut r = reflect3(self.swim_direction, normal);
        if sqr_mag(r) < 0.01 {
            r = neg(self.swim_direction);
        }
        self.swim_direction = normalized(r);
        self.target_direction = self.swim_direction;
        self.next_turn_time = f.time + 0.5;
        true
    }

    /// PickWanderDirection: insideUnitSphere flattened to a quarter of its climb, held 5 to 9 s.
    fn pick_wander_direction(&mut self, time: f64, roll: Roll) {
        let mut t = inside_unit_sphere(roll);
        t[1] *= 0.25;
        self.target_direction = if sqr_mag(t) < 0.01 { [0.0, 0.0, 1.0] } else { normalized(t) };
        if sqr_mag(self.swim_direction) < 0.01 {
            self.swim_direction = self.target_direction;
        }
        self.next_turn_time = time + range_float(TURN_INTERVAL[0], TURN_INTERVAL[1], roll);
    }

    /// SwimWithSchool: back toward the school past its radius, else with it and gently toward its own place in it;
    /// alone, a new heading when its time comes.
    fn swim_with_school(&mut self, f: &FishFrame, roll: Roll) {
        let Some(school) = self.school.clone() else {
            if f.time >= self.next_turn_time {
                self.pick_wander_direction(f.time, roll);
            }
            return;
        };
        let s = school.borrow();
        let to_place = [
            s.center[0] + self.school_offset[0] - self.position[0],
            (s.center[1] + self.school_offset[1] - self.position[1]) * 0.25,
            s.center[2] + self.school_offset[2] - self.position[2],
        ];
        let to_center =
            [s.center[0] - self.position[0], (s.center[1] - self.position[1]) * 0.25, s.center[2] - self.position[2]];
        let mut dir = s.current_direction(f.time);
        dir[1] *= 0.5;
        if sqr_mag(dir) < 0.01 {
            dir = if sqr_mag(self.swim_direction) > 0.01 { self.swim_direction } else { [0.0, 0.0, 1.0] };
        }
        let dir = normalized(dir);
        let v = if sqr_mag(to_center) > s.radius * s.radius {
            let n = normalized(to_place);
            [0, 1, 2].map(|i| dir[i] + n[i] * SCHOOL_RETURN_COHESION_WEIGHT)
        } else {
            let k = 1.0 / max(0.1, s.radius);
            [0, 1, 2].map(|i| dir[i] + to_place[i] * k * SCHOOL_COHESION_WEIGHT)
        };
        self.target_direction = if sqr_mag(v) > 0.01 { normalized(v) } else { dir };
    }

    /// RefreshFleeDart: when the last dart's hold is out, a new one 35 to 75 degrees off the line away, either side, a
    /// little up or down.
    fn refresh_flee_dart(&mut self, away: V3, f: &FishFrame, roll: Roll) {
        if f.time < self.next_flee_dart_time && sqr_mag(self.flee_dart_direction) > 0.01 {
            return;
        }
        let mut side = cross3([0.0, 1.0, 0.0], away);
        if sqr_mag(side) < 0.01 {
            side = [1.0, 0.0, 0.0];
        }
        side = normalized(side);
        if roll() < 0.5 {
            side = neg(side);
        }
        let angle = range_float(FLEE_DART_ANGLE[0], FLEE_DART_ANGLE[1], roll) * (std::f64::consts::PI / 180.0);
        let mut dart = [0, 1, 2].map(|i| away[i] * cos(angle) + side[i] * sin(angle));
        dart[1] += range_float(-FLEE_DART_VERTICAL_BIAS, FLEE_DART_VERTICAL_BIAS, roll);
        self.flee_dart_direction = if sqr_mag(dart) < 0.01 { normalized(away) } else { normalized(dart) };
        self.next_flee_dart_time = f.time + range_float(self.flee_dart_hold_min, self.flee_dart_hold_max, roll);
    }

    /// ClampToWater: out of the sea or over water under 2 m, back where it was and turned round; else kept off the
    /// floor and the surface.
    fn clamp_to_water(&mut self, w: &dyn FishWorld, f: &FishFrame) {
        let col = self.current_water_column(w, f);
        let Some(col) = col.filter(|c| c.depth.partial_cmp(&MINIMUM_SWIM_DEPTH) != Some(std::cmp::Ordering::Less))
        else {
            if self.has_last_safe_position {
                self.position = self.last_safe_position;
            }
            self.swim_direction = neg(self.swim_direction);
            return;
        };
        let lo = w.rendered_seafloor_y(&col, self.position[0], self.position[2]) + FISH_SEAFLOOR_CLEARANCE;
        let hi = col.ocean_y - FISH_SURFACE_CLEARANCE;
        if self.position[1] < lo {
            self.position[1] = lo;
            self.swim_direction[1] = self.swim_direction[1].abs();
        } else if self.position[1] > hi {
            self.position[1] = hi;
            self.swim_direction[1] = -self.swim_direction[1].abs();
        }
        self.last_safe_position = self.position;
        self.has_last_safe_position = true;
    }

    /// TryGetCurrentWaterColumn: the column under the fish, asked again a quarter-second on.
    fn current_water_column(&mut self, w: &dyn FishWorld, f: &FishFrame) -> Option<Column> {
        if self.cached_column.is_some() && f.time < self.next_water_column_refresh_time {
            return self.cached_column;
        }
        self.next_water_column_refresh_time = f.time + WATER_COLUMN_REFRESH_INTERVAL;
        self.cached_column = w.column(self.position[0], self.position[2]);
        self.cached_column
    }

    /// A recentre moved the world by `offset`: every world position the fish holds moves with it.
    pub fn shift(&mut self, offset: V3) {
        for (i, o) in offset.into_iter().enumerate() {
            self.position[i] += o;
            self.last_safe_position[i] += o;
        }
        self.cached_column = None;
    }
}
