//! Wall climbing, ported from `src/player/climbing.js` (the classic climb's check machine), the motor's climbing paths
//! in `src/player/motor.js` (`_climbWallProbe`, `_groundNear`, `_climbStep`, `climbTrackPos`, the body's turn to the
//! wall) and the climb's three readers under `src/player/climb/`: the camera's feel ([`feel`]), the body's pose
//! ([`pose`]) and the sounds' numbers ([`sounds`]).
//!
//! The host's answers (`climbingDeps` in `src/scenes/shared.js`, the travel switch and `Math.random`) come in through
//! [`ClimbDeps`], so a test can feed the JS's recorded answers back in the same order.

pub mod feel;
pub mod pose;
pub mod sounds;

use crate::collider::Collider;
use crate::jsmath::{atan2, cos, hypot2, max, min, sin, sq, sqrt};
use crate::motor::{Input, PlayerMotor, CAPSULE_RADIUS, GRAVITY};

/// motor.js SYSTEM_TIMER_UPDATES_DIVISOR: the seconds in one of DFU's system timer units.
pub const SYSTEM_TIMER_UPDATES_DIVISOR: f64 = 0.0549254;
pub const CONTINUE_CLIMBING_SKILL_CHECK_FREQUENCY: f64 = 15.0;
pub const REGAIN_HOLD_SKILL_CHECK_FREQUENCY: f64 = 5.0;
pub const REGAIN_HOLD_MIN_CHANCE: f64 = 20.0;
pub const START_CLIMB_MIN_CHANCE: f64 = 70.0;
pub const CONTINUE_CLIMB_MIN_CHANCE: f64 = 50.0;
pub const GRASP_WALL_MIN_CHANCE: f64 = 40.0;
pub const START_CLIMB_SKILL_CHECK_FREQUENCY: f64 = 14.0;
pub const START_CLIMB_HORIZONTAL_TOLERANCE: f64 = 0.12;
pub const KHAJIIT_CLIMBING_BONUS: f64 = 30.0;
/// The HUD line a climb says once an attempt.
pub const CLIMBING_MODE_TEXT: &str = "Climbing mode.";
/// motor.js CLIMB_SIDE_REACH: how far the wall probe reaches past the capsule's axis.
pub const CLIMB_SIDE_REACH: f64 = CAPSULE_RADIUS + 0.1;
/// motor.js CLIMB_GROUND_NEAR: the ground this close under the feet is too close to climb.
pub const CLIMB_GROUND_NEAR: f64 = 0.12;
/// skillSoftcap.js: the soft cap, the effective cap and what each effective point past the soft cap adds to the pace.
const SKILL_SOFT_CAP: f64 = 100.0;
const EFFECTIVE_SKILL_MAX: f64 = 140.0;
const CLIMB_OVERCAP_SPEED_PER_POINT: f64 = 0.01;

/// motor.js CLIMB_CAP_LOW: the height over the feet where the capsule's lower cap meets a wall it rests against.
pub fn climb_cap_low() -> f64 {
    CAPSULE_RADIUS - sqrt(sq(CLIMB_SIDE_REACH) - sq(CAPSULE_RADIUS))
}

/// What a climbing chance reads (climbingDeps `inputs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbInputs {
    /// Live Climbing.
    pub climbing: f64,
    /// Live Luck.
    pub luck: f64,
    pub khajiit: bool,
    /// Under the Climbing effect.
    pub enhanced: bool,
}

/// The host's half of the climb: the scenes' `climbingDeps`, the motor's `travelling` switch and `Math.random`.
pub trait ClimbDeps {
    /// The chance's reads.
    fn inputs(&mut self) -> ClimbInputs;
    /// One Climbing tally (every check).
    fn tally(&mut self);
    /// The HUD line, once an attempt.
    fn say(&mut self, line: &str);
    /// One `Math.random` draw: the check's roll.
    fn random(&mut self) -> f64;
    /// Whether a journey's pace runs (no climb then).
    fn travelling(&mut self) -> bool;
}

fn clamp_lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * min(1.0, max(0.0, t))
}

/// climbing.js climbingChance: FormulaHelper.CalculateClimbingChance.
pub fn climbing_chance(base: f64, i: &ClimbInputs) -> f64 {
    let mut skill = i.climbing
        + if i.khajiit {
            KHAJIIT_CLIMBING_BONUS
        } else {
            0.0
        };
    if i.enhanced {
        skill *= 2.0;
    }
    skill = min(95.0, max(5.0, skill));
    (clamp_lerp(base, 100.0, skill * 0.01) + clamp_lerp(0.0, 10.0, i.luck * 0.01)).trunc()
}

/// skillSoftcap.js overcapClimbSpeed: the climb's pace multiplier for a live Climbing value.
pub fn overcap_climb_speed(live: f64) -> f64 {
    let gain = min(EFFECTIVE_SKILL_MAX, live) - SKILL_SOFT_CAP;
    if gain > 0.0 {
        1.0 + gain * CLIMB_OVERCAP_SPEED_PER_POINT
    } else {
        1.0
    }
}

/// climbing.js climbingSpeed: the climb's rise in metres a second.
pub fn climbing_speed(base_speed: f64, enhanced: bool, live_climbing: f64) -> f64 {
    (base_speed / 3.0) * (if enhanced { 2.0 } else { 1.0 }) * overcap_climb_speed(live_climbing)
}

/// One step's reads for the check machine (climbing.js step's `c`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ClimbCheck {
    pub forward: bool,
    pub back: bool,
    pub any_move: bool,
    pub falling: bool,
    pub slow_falling: bool,
    pub grounded: bool,
    pub levitating: bool,
    pub riding: bool,
    pub travelling: bool,
    pub touching_sides: bool,
    pub horizontal_pos: [f64; 2],
}

/// climbing.js ClimbingState: the classic climb's check machine.
#[derive(Clone, Debug)]
pub struct ClimbingState {
    pub is_climbing: bool,
    pub was_climbing: bool,
    pub is_slipping: bool,
    pub start_timer: f64,
    pub continue_timer: f64,
    pub show_mode_message: bool,
    pub last_horizontal: Option<[f64; 2]>,
}

impl Default for ClimbingState {
    fn default() -> Self {
        Self::new()
    }
}

impl ClimbingState {
    pub fn new() -> Self {
        ClimbingState {
            is_climbing: false,
            was_climbing: false,
            is_slipping: false,
            start_timer: 0.0,
            continue_timer: 0.0,
            show_mode_message: true,
            last_horizontal: None,
        }
    }

    /// ClimbingSkillCheck: the tally first, then the roll; a failed roll is forgiven under water.
    fn skill_check(
        &mut self,
        base: f64,
        deps: &mut dyn ClimbDeps,
        water_forgiven: &mut dyn FnMut() -> bool,
    ) -> bool {
        deps.tally();
        let i = deps.inputs();
        let chance = climbing_chance(base, &i);
        if (deps.random() * 100.0).floor() >= chance && !water_forgiven() {
            return false;
        }
        true
    }

    /// The enhanced lane's hold on a wall: climbing, and not slipping.
    pub fn hold(&mut self) {
        self.is_climbing = true;
        self.is_slipping = false;
    }

    /// StopClimbing.
    pub fn stop(&mut self) {
        self.is_climbing = false;
        self.show_mode_message = true;
        self.start_timer = 0.0;
    }

    /// ClimbingCheck's classic arms, one fixed step. Answers whether the body climbs.
    pub fn step(
        &mut self,
        dt: f64,
        c: &ClimbCheck,
        deps: &mut dyn ClimbDeps,
        too_close_to_ground: &mut dyn FnMut() -> bool,
        water_forgiven: &mut dyn FnMut() -> bool,
    ) -> bool {
        let airborne_grasp_wall = !self.is_climbing && !self.is_slipping && c.falling;
        let input_abort = !c.forward;
        let last = *self.last_horizontal.get_or_insert(c.horizontal_pos);
        let horizontally_stationary =
            hypot2(c.horizontal_pos[0] - last[0], c.horizontal_pos[1] - last[1])
                < START_CLIMB_HORIZONTAL_TOLERANCE;
        let slipped_to_ground = self.is_slipping && c.grounded;
        let non_orthogonal_start = !self.is_climbing && c.forward && !horizontally_stationary;
        let climbing_or_forward_or_grasping = self.is_climbing || c.forward || airborne_grasp_wall;
        let too_close = ((self.is_climbing && (c.back || self.is_slipping)) || airborne_grasp_wall)
            && too_close_to_ground();
        self.was_climbing = self.is_climbing;
        if input_abort
            || !climbing_or_forward_or_grasping
            || !c.touching_sides
            || c.levitating
            || c.riding
            || c.travelling
            || (airborne_grasp_wall && c.slow_falling)
            || slipped_to_ground
            || too_close
            || non_orthogonal_start
        {
            self.stop();
            self.last_horizontal = Some(c.horizontal_pos);
        } else {
            if self.start_timer <= SYSTEM_TIMER_UPDATES_DIVISOR * START_CLIMB_SKILL_CHECK_FREQUENCY
            {
                self.start_timer += dt;
            } else if !self.is_climbing {
                if !airborne_grasp_wall {
                    if self.skill_check(START_CLIMB_MIN_CHANCE, deps, water_forgiven) {
                        self.is_climbing = true;
                    }
                } else if self.skill_check(GRASP_WALL_MIN_CHANCE, deps, water_forgiven) {
                    self.is_climbing = true;
                } else {
                    self.start_timer = 0.0;
                }
            }
            if self.is_climbing {
                let every = if self.is_slipping {
                    REGAIN_HOLD_SKILL_CHECK_FREQUENCY
                } else {
                    CONTINUE_CLIMBING_SKILL_CHECK_FREQUENCY
                };
                if self.continue_timer <= SYSTEM_TIMER_UPDATES_DIVISOR * every {
                    self.continue_timer += dt;
                } else {
                    self.continue_timer = 0.0;
                    if !c.any_move {
                        self.is_slipping = false;
                    } else if self.is_slipping {
                        self.is_slipping =
                            !self.skill_check(REGAIN_HOLD_MIN_CHANCE, deps, water_forgiven);
                    } else {
                        self.is_slipping =
                            !self.skill_check(CONTINUE_CLIMB_MIN_CHANCE, deps, water_forgiven);
                    }
                }
            }
        }
        if self.is_climbing {
            if self.show_mode_message {
                deps.say(CLIMBING_MODE_TEXT);
                self.show_mode_message = false;
            }
        } else {
            self.is_slipping = false;
        }
        self.is_climbing
    }
}

// ---- what the climb's readers see of a frame ---------------------------------------------------------------------

/// A move's kind (motor.js CLIMB_MOVE_KINDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Catch,
    Reach,
    Mantle,
    Vault,
    Lower,
    Corner,
    Leap,
    Wallrun,
}

/// A hold's mode: hanging from a lip, or climbing a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldMode {
    Hang,
    Climb,
}

/// A climb event's type (motor.js _pkEmit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventType {
    Move,
    Hold,
    Release,
    Launch,
    GripLow,
}

/// One climb event; every field the JS may leave out is an Option.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimbEvent {
    pub ty: EventType,
    pub kind: Option<MoveKind>,
    pub mode: Option<HoldMode>,
    pub dur: Option<f64>,
    pub rise: Option<f64>,
    pub split: Option<f64>,
    pub speed: Option<f64>,
    pub turn: Option<f64>,
    pub along: Option<f64>,
    pub up: Option<f64>,
    pub way: Option<[f64; 2]>,
    pub normal: Option<[f64; 3]>,
    pub dir: Option<[f64; 3]>,
}

impl ClimbEvent {
    /// An event of `ty` with nothing else set.
    pub fn of(ty: EventType) -> Self {
        ClimbEvent {
            ty,
            kind: None,
            mode: None,
            dur: None,
            rise: None,
            split: None,
            speed: None,
            turn: None,
            along: None,
            up: None,
            way: None,
            normal: None,
            dir: None,
        }
    }
}

/// A move in flight (the motor's `climbMove`): its plan and its clock `t`. `id` stands for the JS object's identity.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimbMove {
    pub id: u64,
    pub kind: MoveKind,
    pub t: f64,
    pub dur: f64,
    pub speed: Option<f64>,
    pub split: Option<f64>,
    pub exit: bool,
    pub turn: Option<f64>,
    pub from: Option<[f64; 3]>,
    pub up: Option<[f64; 3]>,
    pub to: Option<[f64; 3]>,
    /// The hang it ends in: (normal, lipY).
    pub hang: Option<([f64; 3], Option<f64>)>,
    /// The face it ends on (a wall run's): its normal.
    pub wall: Option<[f64; 3]>,
}

/// What the feel, the pose and the sounds read of the climber in one frame.
#[derive(Clone, Debug)]
pub struct ClimbFrame<'a> {
    pub events: &'a [ClimbEvent],
    pub mv: Option<&'a ClimbMove>,
    pub on_wall: bool,
    pub hanging: bool,
    pub wall_normal: Option<[f64; 3]>,
    /// The hold's lip (`climbHold.lipY`), read only on the wall.
    pub lip_y: Option<f64>,
    /// A leap's flight: its way.
    pub flight_dir: Option<[f64; 3]>,
    pub grip: f64,
    pub vel_y: f64,
    /// The classic climb holds (`climb.isClimbing`).
    pub classic: bool,
    pub pos: [f64; 3],
    /// bodyFeetAt.
    pub feet: [f64; 3],
    /// climbTrackPos.
    pub track: [f64; 3],
    /// bodyYawFor's terms: the body's own yaw, else the view's plus this offset.
    pub body_yaw: Option<f64>,
    pub body_yaw_off: Option<f64>,
    /// climbPose.js floorGapAt.
    pub floor_gap: f64,
}

impl ClimbFrame<'_> {
    /// motor.js bodyYawFor.
    pub fn body_yaw_for(&self, view_yaw: f64) -> f64 {
        match (self.body_yaw, self.body_yaw_off) {
            (Some(y), _) => y,
            (None, None) => view_yaw,
            (None, Some(o)) => view_yaw + o,
        }
    }
}

/// climbPose.js floorGapAt: how far the floor (the meshes' or the ground's) is under `feet`, or Infinity with none within
/// a metre.
pub fn floor_gap_at(collider: &Collider, feet: [f64; 3]) -> f64 {
    let hit = collider.surface_hit(
        [feet[0], feet[1] + 0.05, feet[2]],
        [0.0, -1.0, 0.0],
        1.05,
        false,
    );
    if hit.dist.is_finite() {
        max(0.0, hit.dist - 0.05)
    } else {
        f64::INFINITY
    }
}

/// `Math.atan2(Math.sin(a), Math.cos(a))`: an angle wrapped to -PI..PI.
pub(crate) fn wrap(a: f64) -> f64 {
    atan2(sin(a), cos(a))
}

/// `Math.sign`: -0, +0 and NaN answer themselves.
pub(crate) fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

// ---- the motor's climbing paths --------------------------------------------------------------------------------------

struct Probe {
    touching: bool,
    wall_dir: Option<[f64; 3]>,
}

impl PlayerMotor {
    /// The climb's machine, as a motor built with climbing deps carries it.
    pub fn with_climbing(mut self) -> Self {
        self.climb = Some(ClimbingState::new());
        self
    }

    /// motor.js _climbWallProbe: rays along the latched wall direction (else the facing) at four heights.
    fn climb_wall_probe(&mut self, collider: &Collider, yaw: f64, is_climbing: bool) -> Probe {
        let dir = self.climb_wall_dir.unwrap_or([sin(yaw), 0.0, cos(yaw)]);
        let h = self.height();
        for y in [h * 0.4, h * 0.8, CAPSULE_RADIUS, climb_cap_low()] {
            let o = [
                self.pos[0] as f64,
                self.pos[1] as f64 + y,
                self.pos[2] as f64,
            ];
            let hit = collider.raycast_hit(o, dir, CLIMB_SIDE_REACH, false);
            if hit.dist.is_finite() {
                if let Some(n) = collider.hit_normal(&hit, dir) {
                    let (nx, nz) = (-n[0], -n[2]);
                    let l = hypot2(nx, nz);
                    if l > 1e-4 {
                        self.climb_wall_dir = Some([nx / l, 0.0, nz / l]);
                    }
                }
                return Probe {
                    touching: true,
                    wall_dir: Some(self.climb_wall_dir.unwrap_or(dir)),
                };
            }
        }
        if !is_climbing {
            self.climb_wall_dir = None;
        }
        Probe {
            touching: false,
            wall_dir: None,
        }
    }

    /// motor.js _groundNear: ground within height/2 + CLIMB_GROUND_NEAR under the capsule's centre.
    pub(crate) fn ground_near(&self, collider: &Collider) -> bool {
        let h = self.height();
        let o = [
            self.pos[0] as f64,
            self.pos[1] as f64 + h / 2.0,
            self.pos[2] as f64,
        ];
        collider
            .surface_hit(o, [0.0, -1.0, 0.0], h / 2.0 + CLIMB_GROUND_NEAR, false)
            .dist
            .is_finite()
    }

    /// motor.js _climbStep: the check and, while climbing, the classic climb's movement. True when the climb owned
    /// this step.
    pub(crate) fn climb_step(
        &mut self,
        collider: &Collider,
        dt: f64,
        input: &Input,
        yaw: f64,
        deps: &mut dyn ClimbDeps,
    ) -> bool {
        let Some(mut climb) = self.climb.take() else {
            return false;
        };
        let forward = input.forward > 0.0;
        let probe = if climb.is_climbing || forward || self.falling {
            self.climb_wall_probe(collider, yaw, climb.is_climbing)
        } else {
            Probe {
                touching: false,
                wall_dir: None,
            }
        };
        let check = ClimbCheck {
            forward,
            back: input.forward < 0.0,
            any_move: input.forward != 0.0 || input.strafe != 0.0,
            falling: self.falling,
            slow_falling: self.client.slow_falling,
            grounded: self.grounded,
            levitating: self.levitating(),
            riding: self.riding(),
            travelling: deps.travelling(),
            touching_sides: probe.touching,
            horizontal_pos: [self.pos[0] as f64, self.pos[2] as f64],
        };
        let (water, feet_y) = (self.water_surface_y, self.pos[1] as f64);
        let climbing = climb.step(
            dt,
            &check,
            deps,
            &mut || self.ground_near(collider),
            &mut || water.is_some_and(|w| feet_y - 0.25 < w),
        );
        let slipping = climb.is_slipping;
        self.climb = Some(climb);
        if !climbing {
            return false;
        }
        self.air_vel_x = 0.0;
        self.air_vel_z = 0.0;
        self.jumping = false;
        if !slipping {
            self.falling = false;
            self.fall_start = self.pos[1] as f64;
            self.vel_y = 0.0;
            let wd = probe.wall_dir.unwrap_or([sin(yaw), 0.0, cos(yaw)]);
            let ci = deps.inputs();
            let r = self.move_pos(
                collider,
                wd[0] * self.speed * dt,
                climbing_speed(self.speed, ci.enhanced, ci.climbing) * dt,
                wd[2] * self.speed * dt,
                false,
            );
            self.grounded = r.grounded;
        } else {
            if !self.falling {
                self.falling = true;
                self.fall_start = self.pos[1] as f64;
                self.vel_y = 0.0;
            }
            // the slow fall rides the slip too: the flat pace, the fall re-anchored each step
            if self.client.slow_falling {
                self.fall_start = self.pos[1] as f64;
                self.vel_y = -crate::client::SLOWFALL_VELOCITY;
            } else {
                self.vel_y -= GRAVITY * dt;
            }
            let r = self.move_pos(collider, 0.0, self.vel_y * dt, 0.0, true);
            self.grounded = r.grounded;
            if r.grounded {
                self.vel_y = 0.0;
            }
        }
        self.standing = self.grounded;
        self.moving_less_than_half_speed = if self.grounded {
            true
        } else {
            self.half_speed_base() / 2.0 >= self.speed
        };
        true
    }

    /// Whether the classic climb holds the body (`climb?.isClimbing`).
    pub fn climbing(&self) -> bool {
        self.climb.as_ref().is_some_and(|c| c.is_climbing)
    }

    /// motor.js climbFacing: into the wall held (a parkour hold, a move's hang or wall), along a move's way, into
    /// the classic climb's latched wall, or None.
    pub fn climb_facing(&self) -> Option<f64> {
        let m = self.pk.mv.as_ref();
        let n = self
            .pk
            .wall
            .as_ref()
            .map(|w| w.normal)
            .or_else(|| m.and_then(|m| m.hang.as_ref().map(|h| h.normal)))
            .or_else(|| m.and_then(|m| m.wall));
        if let Some(n) = n {
            return Some(atan2(-n[0], -n[2]));
        }
        let Some(m) = m else {
            let d = if self.climb.as_ref().is_some_and(|c| c.is_climbing) {
                self.climb_wall_dir
            } else {
                None
            };
            return d.map(|d| atan2(d[0], d[2]));
        };
        let (dx, dz) = (m.path.to[0] - m.path.from[0], m.path.to[2] - m.path.from[2]);
        (dx * dx + dz * dz > 1e-6).then(|| atan2(dx, dz))
    }

    /// The frame the climb's readers see of this motor after an update (what climbFeel, climbPose's climbRigInput and
    /// climbSounds read of it): the frame's events, the move in flight, the hold, a leap's flight, the grip, and the
    /// body's own way on the wall (climbTrackPos: bodyFeetAt less what a moving hold carried it).
    pub fn climb_frame(&mut self, collider: &Collider) -> ClimbFrame<'_> {
        let feet = self.body_feet_at();
        let c = self.pk.climb_carried;
        let id = self.pk.mv_id;
        self.pk.climb_mv = self.pk.mv.as_ref().map(|m| ClimbMove {
            id,
            kind: crate::motor::lane::climb_kind(m.kind),
            t: m.t,
            dur: m.dur,
            speed: Some(m.speed),
            split: Some(m.path.split),
            exit: m.exit.is_some(),
            turn: Some(m.turn),
            from: Some(m.path.from),
            up: Some(m.path.up),
            to: Some(m.path.to),
            hang: m.hang.map(|h| (h.normal, Some(h.lip_y))),
            wall: m.wall,
        });
        let w = self.pk.wall.as_ref();
        ClimbFrame {
            events: &self.pk.events,
            mv: self.pk.climb_mv.as_ref(),
            on_wall: w.is_some(),
            hanging: w.is_some_and(|w| w.mode == crate::motor::lane::WallMode::Hang),
            wall_normal: w.map(|w| w.normal),
            lip_y: w.and_then(|w| w.lip_y),
            flight_dir: self.pk.leap,
            grip: if self.pk.grip.is_finite() {
                self.pk.grip
            } else {
                1.0
            },
            vel_y: self.vel_y,
            classic: self.climb.as_ref().is_some_and(|c| c.is_climbing),
            pos: [self.pos[0] as f64, self.pos[1] as f64, self.pos[2] as f64],
            feet,
            track: [feet[0] - c[0], feet[1] - c[1], feet[2] - c[2]],
            body_yaw: self.view.body_yaw,
            body_yaw_off: self.view.body_yaw_off,
            floor_gap: floor_gap_at(collider, feet),
        }
    }
}
