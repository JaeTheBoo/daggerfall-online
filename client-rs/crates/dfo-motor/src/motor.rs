//! The player motor (src/player/motor.js `PlayerMotor`) as the game server builds and drives it
//! (game-server/src/shadow.js), plus the classic climb a client's motor runs (`with_climbing`, crate::climb): no
//! parkour, mount, levitation, slow fall, knockdown, push, duel ring or ground cover, and the settings and registries
//! at their defaults. Those are the client's word, sent `free`.

use crate::collider::Collider;
use crate::jsmath::{cos, hypot2, min, sin};
use crate::ride::{
    is_riding, ride_base_for, ride_run_speed, ride_speed, Ride, TransportMode,
    HORSE_JUMP_MULTIPLIER, RIDE_EYE_HEIGHT,
};

#[path = "motor_parkour.rs"]
pub mod lane;

pub const CLASSIC_TO_UNITY_RATIO: f64 = 39.5;
pub const DF_WALK_BASE: f64 = 150.0;
pub const DF_CROUCH_BASE: f64 = 50.0;
pub const JUMP_SPEED: f64 = 4.5;
pub const GROUNDED_JUMP_GATE_S: f64 = 0.1;
/// One physics step (motor.js FIXED_DT).
pub const FIXED_DT: f64 = 1.0 / 60.0;
pub const ODOMETER_MAX_SPEED: f64 = 60.0;
/// The longest frame one update takes (Unity's maximumDeltaTime).
pub const MAX_FRAME_DT: f64 = 0.25;
pub const CROUCH_JUMP_DELTA: f64 = 0.8;
pub const JUMP_FWD_BOOST: f64 = 0.05;
pub const GRAVITY: f64 = 20.0;
pub const CAPSULE_HEIGHT: f64 = 1.8;
pub const CAPSULE_RADIUS: f64 = 0.35;
pub const STEP_OFFSET: f64 = 0.5;
pub const SLOPE_LIMIT_DEG: f64 = 70.0;
pub const EYE_HEIGHT: f64 = 1.7;
pub const CROUCH_HEIGHT: f64 = 0.9;
pub const CROUCH_EYE_HEIGHT: f64 = 0.8;
pub const CROUCH_TO_STAND_DIST: f64 = (CAPSULE_HEIGHT - CROUCH_HEIGHT) / 2.0;
pub const RIDE_HEIGHT: f64 = 2.6;
pub const HEIGHT_TIMER_FAST: f64 = 0.10;
pub const HEIGHT_TIMER_MEDIUM: f64 = 0.25;
pub const HEAD_DIP_RAY_DISTANCE: f64 = 0.5;
pub const HEAD_DIP_CLEARANCE: f64 = -0.28;
pub const HEAD_DIP_TOP_MARGIN: f64 = 0.25;
/// DFU's limitDiagonalSpeed, 0.7071 as it writes it: not 1/sqrt(2).
#[allow(clippy::approx_constant)]
pub const DIAGONAL_FACTOR: f64 = 0.7071;
/// How far under the surface the capsule's middle must be to swim (shadow.js SWIM_DEPTH).
pub const SWIM_DEPTH: f64 = 50.0 * 0.025 - 0.95;
const STEP_PROBE_RADIUS: f64 = 0.1;
const STEP_PROBE_DISPLACEMENT: f64 = 0.1;
const STEP_PROBE_RANGE: f64 = 2.1;

/// motor.js walkSpeed: metres a second on foot.
pub fn walk_speed(live: f64) -> f64 {
    let drag = 0.5 * (100.0 - (if live >= 30.0 { live } else { 30.0 }));
    (live + DF_WALK_BASE - drag) / CLASSIC_TO_UNITY_RATIO
}

/// motor.js runSpeed, on foot.
pub fn run_speed(live: f64, running: f64, crouching: bool) -> f64 {
    let base = (live
        + if crouching {
            DF_CROUCH_BASE
        } else {
            DF_WALK_BASE
        })
        / CLASSIC_TO_UNITY_RATIO;
    base * (1.35 + running / 200.0)
}

/// motor.js crouchSpeed.
pub fn crouch_speed(live: f64) -> f64 {
    (live + DF_CROUCH_BASE) / CLASSIC_TO_UNITY_RATIO
}

/// motor.js sneakSpeed.
pub fn sneak_speed(speed: f64) -> f64 {
    speed / 2.0 - 1.0 / CLASSIC_TO_UNITY_RATIO
}

/// motor.js swimSpeed.
pub fn swim_speed(base: f64, swimming: f64) -> f64 {
    base * (swimming / 200.0) + base / 4.0
}

/// The character's numbers the motor reads (the seat's stats on the server).
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    /// Live Speed.
    pub speed: f64,
    /// Running skill.
    pub running: f64,
    /// Swimming skill.
    pub swimming: f64,
    /// The Jumping boost (`jumpBoost`); None, 0 and NaN jump at 1.
    pub jump: Option<f64>,
}

/// One frame's input, as gsWire.js inputOf builds it from a movement frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub forward: f64,
    pub strafe: f64,
    pub run: bool,
    pub auto_run: bool,
    pub back: bool,
    pub sneak: bool,
    pub jump: bool,
    pub up: bool,
    pub down: bool,
    pub crouch: bool,
}

impl Input {
    /// gsWire.js inputOf: the frame's bits in BITS order (run, autoRun, back, sneak, jump, up, down, crouch).
    pub fn of(forward: f64, strafe: f64, bits: u32) -> Input {
        let b = |i: u32| bits & (1 << i) != 0;
        Input {
            forward,
            strafe,
            run: b(0),
            auto_run: b(1),
            back: b(2),
            sneak: b(3),
            jump: b(4),
            up: b(5),
            down: b(6),
            crouch: b(7),
        }
    }
}

/// `x !== 0`: a NaN is not zero.
fn nonzero(x: f64) -> bool {
    x != 0.0
}

/// `!x`: zero, -0 and NaN are falsy.
fn falsy(x: f64) -> bool {
    x == 0.0 || x.is_nan()
}

/// PlayerMotor.heightAction on the paths here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeightAction {
    Crouch,
    Stand,
    /// The capsule sunk on exterior water, the eye following (exterior.rs).
    Sink,
    Unsink,
    /// DoMount / DoDismount: the eye rising to the saddle or falling from it.
    Mount,
    Dismount,
}

/// The player motor. Positions are singles, as the JS keeps them in a `Float32Array`.
pub struct PlayerMotor {
    pub stats: Stats,
    /// The feet.
    pub pos: [f32; 3],
    /// The feet before the last physics step.
    pub prev_pos: [f32; 3],
    pub vel_y: f64,
    pub grounded: bool,
    pub grounded_time: f64,
    pub jf_buf: f64,
    pub jf_air: f64,
    pub jf_was: bool,
    pub jumping: bool,
    pub falling: bool,
    pub cancel_movement: bool,
    pub fall_start: f64,
    /// Set for the update a fall lands: the drop in metres (the host applies damage).
    pub landed_fall_distance: f64,
    pub air_vel_x: f64,
    pub air_vel_z: f64,
    swimming: bool,
    pub is_player_swimming: bool,
    pub water_surface_y: Option<f64>,
    pub is_running: bool,
    pub move_forward: f64,
    pub move_strafe: f64,
    pub move_yaw: f64,
    pub move_speed: f64,
    pub is_sneaking: bool,
    pub crouching: bool,
    pub height_action: Option<HeightAction>,
    pub height_timer: f64,
    pub height_timer_max: f64,
    pub standing_height_adjustment: f64,
    pub forced_swim_crouch: bool,
    pub sneak_mode: bool,
    prev_sneak_held: bool,
    pub run_mode: bool,
    prev_run_held: bool,
    pub toggle_run: bool,
    pub autorun: bool,
    prev_auto_run_held: bool,
    prev_back_held: bool,
    auto_run_started: bool,
    back_started: bool,
    run_started: bool,
    pub moving_less_than_half_speed: bool,
    pub standing: bool,
    pub anti_bump_in_range: bool,
    pub speed: f64,
    /// Set for the update a jump starts.
    pub jumped: bool,
    /// The step clock: seconds not yet stepped.
    pub acc: f64,
    pub alpha: f64,
    pub odometer_h: f64,
    pub odometer_v: f64,
    pub travel: [f64; 3],
    pub travel_prev: [f64; 3],
    /// The bucket the feet stand on.
    pub ground_key: Option<usize>,
    /// PlayerMoveScanner.stepHitDistance.
    pub step_hit_distance: f64,
    /// What only a client decides (client.rs); its default is the game server's motor.
    pub client: crate::client::ClientState,
    /// The render eye's state (camera/eye.rs).
    pub view: crate::camera::eye::EyeView,
    /// `_spanStep`: the length of the last step taken, the span the eye's reads lerp across (None before one).
    pub span_step: Option<f64>,
    /// The ride (transport mode, pace, the dragon's flight): see crate::ride.
    pub ride: Ride,
    /// The classic climb's machine (`climb`): None for a motor built without climbing deps.
    pub climb: Option<crate::climb::ClimbingState>,
    /// myLedgeDirection (`_climbWallDir`): the wall's way, latched while a wall is in reach.
    pub climb_wall_dir: Option<[f64; 3]>,
    /// The enhanced climb's deps (scenes/shared.js parkourDeps); None, and the lane casts not one ray.
    pub parkour: Option<Box<dyn lane::ParkourDeps>>,
    /// The enhanced climb's state.
    pub pk: lane::Lane,
}

impl PlayerMotor {
    /// A motor as shadow.js builds one: at the origin, at rest, not grounded.
    pub fn new(stats: Stats) -> Self {
        PlayerMotor {
            stats,
            pos: [0.0; 3],
            prev_pos: [0.0; 3],
            vel_y: 0.0,
            grounded: false,
            grounded_time: 0.0,
            jf_buf: f64::INFINITY,
            jf_air: f64::INFINITY,
            jf_was: false,
            jumping: false,
            falling: false,
            cancel_movement: false,
            fall_start: 0.0,
            landed_fall_distance: 0.0,
            air_vel_x: 0.0,
            air_vel_z: 0.0,
            swimming: false,
            is_player_swimming: false,
            water_surface_y: None,
            is_running: false,
            move_forward: 0.0,
            move_strafe: 0.0,
            move_yaw: f64::NAN,
            move_speed: 0.0,
            is_sneaking: false,
            crouching: false,
            height_action: None,
            height_timer: 0.0,
            height_timer_max: HEIGHT_TIMER_FAST,
            standing_height_adjustment: 0.0,
            forced_swim_crouch: false,
            sneak_mode: false,
            prev_sneak_held: false,
            run_mode: false,
            prev_run_held: false,
            toggle_run: false,
            autorun: false,
            prev_auto_run_held: false,
            prev_back_held: false,
            auto_run_started: false,
            back_started: false,
            run_started: false,
            moving_less_than_half_speed: true,
            standing: true,
            anti_bump_in_range: false,
            speed: walk_speed(stats.speed),
            jumped: false,
            acc: 0.0,
            alpha: 1.0,
            odometer_h: 0.0,
            odometer_v: 0.0,
            travel: [0.0; 3],
            travel_prev: [0.0; 3],
            ground_key: None,
            step_hit_distance: 0.0,
            client: crate::client::ClientState::default(),
            view: Default::default(),
            span_step: None,
            ride: Ride::new(),
            climb: None,
            climb_wall_dir: None,
            parkour: None,
            pk: lane::Lane::default(),
        }
    }

    /// Whether the body swims.
    pub fn swimming(&self) -> bool {
        self.swimming
    }

    /// The swim's setter: a change stops the body's movement on the next step (CancelMovement).
    pub fn set_swimming(&mut self, v: bool) {
        if v != self.swimming {
            self.swimming = v;
            self.cancel_movement = true;
        }
    }

    /// PlayerMotor.riding: whether the transport mode is a mount.
    pub fn riding(&self) -> bool {
        is_riding(self.ride.mode)
    }

    /// The levitating pace's multiplier: the dragon's registration, then the host's (client.rs).
    // shortcut: JS multiplies one registry in registration order; two factors here, so a third could round apart
    pub fn fly_mult(&self) -> f64 {
        self.ride.fly_mult() * self.client.mods.fly_mult()
    }

    /// The levitating ladder's sink: the dragon's plus the host's.
    pub fn fly_sink(&self) -> f64 {
        self.ride.fly_sink() + self.client.mods.fly_sink()
    }

    /// flyHold: one slot in the JS; a host's hold wins over the dragon's.
    pub fn fly_hold(&self) -> Option<f64> {
        self.client.mods.fly_hold().or_else(|| self.ride.fly_hold())
    }

    /// motor.js setTransportMode: a mount rises to the saddle over the medium clock and clears the crouch; a
    /// dismount falls over the fast one.
    pub fn set_transport_mode(&mut self, mode: TransportMode) {
        let was = self.riding();
        self.ride.mode = mode;
        self.ride.walking = false;
        if self.riding() == was {
            return;
        }
        let riding = self.riding();
        self.height_action = Some(if riding {
            HeightAction::Mount
        } else {
            HeightAction::Dismount
        });
        self.height_timer_max = if riding {
            HEIGHT_TIMER_MEDIUM
        } else {
            HEIGHT_TIMER_FAST
        };
        self.height_timer = 0.0;
        if riding {
            self.crouching = false;
        }
    }

    /// motor.js carryBy: a deck's or a mover's motion put on the body and both ends of its render span, the smoothed eye
    /// with it; a fall's start, a move in flight and a hold's lip ride with it, and the move's and the hold's movers are
    /// read afresh from `collider` (the deck's motion is carried here, not again by the next step). No motion state is
    /// touched.
    pub fn carry_by(&mut self, collider: &Collider, dx: f64, dy: f64, dz: f64) {
        for (i, d) in [dx, dy, dz].into_iter().enumerate() {
            self.pk.climb_carried[i] += d;
        }
        if let Some(m) = self.pk.mv.as_mut() {
            crate::parkour::offset_move(m, [dx, dy, dz]);
        }
        if let Some(y) = self.pk.wall.as_mut().and_then(|w| w.lip_y.as_mut()) {
            *y += dy;
        }
        self.reanchor(collider);
        for (i, d) in [dx, dy, dz].into_iter().enumerate() {
            self.pos[i] = (self.pos[i] as f64 + d) as f32;
            self.prev_pos[i] = (self.prev_pos[i] as f64 + d) as f32;
        }
        if let Some(y) = self.view.eye_feet_y.as_mut() {
            *y += dy;
        }
        if self.falling {
            self.fall_start += dy;
        }
    }

    /// motor.js _reanchor: the move's and the hold's movers read afresh, each kept where its bucket has no pose now.
    fn reanchor(&mut self, collider: &Collider) {
        if let Some(m) = self.pk.mv.as_mut() {
            if m.carrier.is_some() {
                if let Some(p) = m.key.and_then(|k| collider.bucket_pose(k)) {
                    m.carrier = Some(p);
                }
            }
        }
        if let Some(w) = self.pk.wall.as_mut() {
            if w.carrier.is_some() {
                if let Some(p) = w.key.and_then(|k| collider.bucket_pose(k)) {
                    w.carrier = Some(p);
                }
            }
        }
    }

    /// motor.js pinFeet: the body put at (x, y, z), both ends of the span with it. A pin is a placement: the move, the
    /// hold, the late press, the flight and a carried hold are over, and the eye's smoothing primes afresh.
    pub fn pin_feet(&mut self, x: f64, y: f64, z: f64) {
        self.pk.mv = None;
        if self.pk.wall.is_some() {
            self.wall_end();
        }
        self.pk.off_edge = None;
        self.pk.leap = None;
        self.pk.restore = None;
        self.pos = [x as f32, y as f32, z as f32];
        self.prev_pos = self.pos;
        self.view.eye_feet_y = None;
    }

    /// motor.js carryTurn: a turn the world gave the body, counted.
    pub fn carry_turn(&mut self, rad: f64) {
        if rad.is_finite() {
            self.ride.carried_yaw += rad;
        }
    }

    /// The water at the body, as shadow.js `_water` sets it before each update: the surface (or none), and the swim.
    pub fn set_water(&mut self, surface: Option<f64>) {
        self.water_surface_y = surface;
        let swim =
            surface.is_some_and(|s| self.pos[1] as f64 + self.height() / 2.0 + SWIM_DEPTH < s);
        self.set_swimming(swim);
        self.is_player_swimming = swim;
    }

    /// The capsule's height.
    pub fn height(&self) -> f64 {
        if self.client.sunk {
            return crate::exterior::SWIM_HEIGHT
                + if self.riding() {
                    crate::camera::eye::SWIM_HORSE_DISPLACEMENT
                } else {
                    0.0
                };
        }
        if self.riding() {
            return RIDE_HEIGHT;
        }
        if self.crouching {
            CROUCH_HEIGHT
        } else {
            CAPSULE_HEIGHT + self.standing_height_adjustment
        }
    }

    /// shadow.js place: the feet and the last step's feet, nothing else.
    pub fn place(&mut self, p: [f64; 3]) {
        for (i, &v) in p.iter().enumerate() {
            self.pos[i] = v as f32;
            self.prev_pos[i] = v as f32;
        }
    }

    /// motor.js spawn: the body put down at rest.
    pub fn spawn(&mut self, x: f64, y: f64, z: f64) {
        self.pos = [x as f32, y as f32, z as f32];
        self.vel_y = 0.0;
        self.grounded = false;
        self.grounded_time = 0.0;
        self.jumping = false;
        self.falling = false;
        self.fall_start = y;
        self.air_vel_x = 0.0;
        self.air_vel_z = 0.0;
        self.acc = 0.0;
        self.placed();
        self.height_reset();
        self.jumped = false;
        self.landed_fall_distance = 0.0;
        self.pk_spawn();
    }

    /// motor.js _eyeLevel: the eye over the feet across the height actions.
    pub fn eye_level(&self) -> f64 {
        let t = min(self.height_timer / self.height_timer_max, 1.0);
        if let Some(e) = self.sink_eye(t) {
            return e;
        }
        match self.height_action {
            Some(HeightAction::Mount) => EYE_HEIGHT + (RIDE_EYE_HEIGHT - EYE_HEIGHT) * t,
            Some(HeightAction::Dismount) => RIDE_EYE_HEIGHT + (EYE_HEIGHT - RIDE_EYE_HEIGHT) * t,
            _ if self.riding() => RIDE_EYE_HEIGHT,
            Some(HeightAction::Crouch) => EYE_HEIGHT + (CROUCH_EYE_HEIGHT - EYE_HEIGHT) * t,
            Some(HeightAction::Stand) if !self.crouching => {
                CROUCH_EYE_HEIGHT + (EYE_HEIGHT - CROUCH_EYE_HEIGHT) * t
            }
            _ if self.crouching => CROUCH_EYE_HEIGHT,
            _ => EYE_HEIGHT + self.standing_height_adjustment / 2.0,
        }
    }

    /// The eye (motor.js `eye`, the head bob at rest).
    pub fn eye(&self) -> [f64; 3] {
        [
            self.pos[0] as f64 + 0.0,
            self.pos[1] as f64 + self.eye_level() + 0.0,
            self.pos[2] as f64 + 0.0,
        ]
    }

    fn height_reset(&mut self) {
        self.height_action = None;
        self.height_timer = 0.0;
        self.height_timer_max = HEIGHT_TIMER_FAST;
    }

    fn capture_input_actions(&mut self, input: &Input) {
        self.auto_run_started = input.auto_run && !self.prev_auto_run_held;
        self.prev_auto_run_held = input.auto_run;
        self.run_started = input.run && !self.prev_run_held;
        self.prev_run_held = input.run;
        self.prev_sneak_held = input.sneak;
        self.back_started = input.back && !self.prev_back_held;
        self.prev_back_held = input.back;
        if input.back {
            self.autorun = false;
        }
    }

    fn height_action_step(&mut self, collider: &Collider, dt: f64, input: &Input) {
        if !self.crouching {
            self.pk.crouch_restore = false;
        }
        if self.sink_arms() || self.riding() || self.pk_height_arm(input) {
            // a rider toggles no crouch (setTransportMode owns the mount's actions); a parkour move or hold owns
            // the stance
        } else if input.crouch && (!self.swimming || self.grounded) {
            self.pk.crouch_restore = false;
            self.height_action = Some(if self.crouching {
                HeightAction::Stand
            } else {
                HeightAction::Crouch
            });
            self.height_timer_max = HEIGHT_TIMER_FAST;
            self.forced_swim_crouch = false;
        } else if self.pk_restore_arm(collider) {
        } else if self.climb.as_ref().is_some_and(|c| c.is_climbing) {
            // a climber is stood up on the medium clock
            self.height_timer_max = HEIGHT_TIMER_MEDIUM;
            if self.crouching {
                self.height_action = Some(HeightAction::Stand);
            }
            self.forced_swim_crouch = false;
        } else if self.swimming && !self.forced_swim_crouch && !self.grounded {
            if !self.crouching {
                self.height_action = Some(HeightAction::Crouch);
                self.height_timer_max = HEIGHT_TIMER_MEDIUM;
            }
            self.forced_swim_crouch = true;
        } else if !self.swimming && self.forced_swim_crouch {
            if self.crouching {
                self.height_action = Some(HeightAction::Stand);
                self.height_timer_max = HEIGHT_TIMER_MEDIUM;
            }
            self.forced_swim_crouch = false;
        }
        let Some(action) = self.height_action else {
            return;
        };
        self.height_timer += dt;
        let mx = self.height_timer_max;
        if self.sink_clock(action, mx) {
        } else if action == HeightAction::Crouch {
            if self.height_timer >= mx {
                self.standing_height_adjustment = 0.0;
                self.crouching = true;
                self.height_reset();
            }
        } else if !collider
            .sphere_cast(
                [
                    self.pos[0] as f64,
                    self.pos[1] as f64 + self.height() / 2.0,
                    self.pos[2] as f64,
                ],
                CAPSULE_RADIUS,
                [0.0, 1.0, 0.0],
                CROUCH_TO_STAND_DIST,
            )
            .dist
            .is_finite()
            && self.stand_head_clear(collider)
        {
            if self.crouching {
                self.standing_height_adjustment = 0.0;
            }
            self.crouching = false;
            if self.height_timer >= mx {
                self.height_reset();
            }
        } else if self.height_timer >= mx {
            self.height_reset();
        }
    }

    /// motor.js standHeadClear: no face over the head that a standing body would reach.
    fn stand_head_clear(&self, collider: &Collider) -> bool {
        let height = self.height();
        let rise = CAPSULE_HEIGHT - height;
        if !(rise > 0.0) {
            return true;
        }
        !collider
            .raycast(
                [
                    self.pos[0] as f64,
                    self.pos[1] as f64 + height - CAPSULE_RADIUS,
                    self.pos[2] as f64,
                ],
                [0.0, 1.0, 0.0],
                rise,
                false,
            )
            .is_finite()
    }

    fn capture_speed_adjustment(&mut self, input: &Input) {
        if !self.toggle_run {
            self.run_mode = input.run;
        } else if self.run_started {
            self.run_mode = !self.run_mode;
        }
        // Controls/ToggleSneak is off (its default): the sneak mode is the held key
        self.sneak_mode = input.sneak;
        if self.auto_run_started && !input.back {
            self.autorun = !self.autorun;
            self.toggle_run = self.autorun;
            if self.toggle_run && !self.is_running {
                self.run_mode = !self.run_mode;
            }
        }
        if self.back_started {
            self.toggle_run = false;
        }
    }

    fn refresh_walk_speed(&self) -> f64 {
        walk_speed(self.stats.speed) * self.swim_scale()
    }

    pub(crate) fn half_speed_base(&self) -> f64 {
        if self.crouching {
            walk_speed(self.stats.speed)
        } else if self.riding() {
            ride_speed(self.stats.speed, self.ride.base_now(self.run_mode)) * self.ride.scale()
        } else {
            self.refresh_walk_speed()
        }
    }

    fn track_half_speed(&mut self, input: &Input, applied: f64) {
        let standing = self.grounded && falsy(input.forward) && falsy(input.strafe);
        self.standing = standing;
        if standing {
            self.moving_less_than_half_speed = true;
            return;
        }
        self.moving_less_than_half_speed = self.half_speed_base() / 2.0 >= applied;
    }

    fn head_dip_handling(&mut self, collider: &Collider, s: f64, c: f64) {
        if self.crouching {
            return;
        }
        let dir = [s, 0.0, c];
        let centre_y = self.pos[1] as f64 + self.height() / 2.0;
        let head = collider.raycast_hit(
            [
                self.pos[0] as f64,
                centre_y + CAPSULE_HEIGHT / 2.0 + HEAD_DIP_TOP_MARGIN,
                self.pos[2] as f64,
            ],
            dir,
            HEAD_DIP_RAY_DISTANCE,
            false,
        );
        let eye_hit = collider
            .raycast(self.eye(), dir, HEAD_DIP_RAY_DISTANCE, false)
            .is_finite();
        let head_hit = head.dist.is_finite();
        let static_key = head.bucket.is_some_and(|b| {
            let k = collider.key(b);
            !k.starts_with("act:") && !k.starts_with("door:")
        });
        self.standing_height_adjustment = if head_hit && !eye_hit && static_key {
            HEAD_DIP_CLEARANCE
        } else {
            0.0
        };
    }

    pub(crate) fn move_pos(
        &mut self,
        collider: &Collider,
        dx: f64,
        dy: f64,
        dz: f64,
        snap: bool,
    ) -> crate::collider::MoveOut {
        let height = self.height();
        let mut feet = self.pos;
        let r = collider.move_feet(&mut feet, dx, dy, dz, height, snap);
        self.pos = feet;
        r
    }

    /// motor.js update: one frame of `dt` seconds, stepped in FIXED_DT steps; `yaw` and `pitch` in radians. It asks
    /// no climbing host, so a motor with a classic climb mounted steps through `update_with` instead.
    pub fn update(&mut self, collider: &Collider, dt: f64, input: &Input, yaw: f64, pitch: f64) {
        self.update_with(collider, dt, input, yaw, pitch, None);
    }

    /// `update` with the climb's host answers (a motor built `with_climbing`); None climbs nothing.
    pub fn update_with(
        &mut self,
        collider: &Collider,
        dt: f64,
        input: &Input,
        yaw: f64,
        pitch: f64,
        mut deps: Option<&mut dyn crate::climb::ClimbDeps>,
    ) {
        if let Some(d) = self.ride.dragon.as_mut() {
            let (mode, feet_y) = (self.ride.mode, self.pos[1] as f64);
            d.step(
                dt,
                mode,
                self.grounded,
                feet_y,
                self.water_surface_y,
                input.jump,
            );
        }
        self.jumped = false;
        self.pk.parkoured.clear();
        self.pk.events.clear();
        self.landed_fall_distance = 0.0;
        let frame_dt = min(dt, MAX_FRAME_DT) * self.client.time_scale;
        self.capture_input_actions(input);
        self.height_action_step(collider, frame_dt, input);
        if !self.levitating() {
            self.capture_speed_adjustment(input);
        }
        let step = FIXED_DT * self.client.time_scale;
        self.acc += frame_dt;
        if self.acc >= step {
            self.span_step = Some(step);
        }
        let move_input = self.move_input(input);
        while self.acc >= step {
            self.acc -= step;
            self.tick_blows(step);
            self.prev_pos = self.pos;
            self.travel_prev = self.travel;
            let d: Option<&mut dyn crate::climb::ClimbDeps> = match deps {
                Some(ref mut d) => Some(&mut **d),
                None => None,
            };
            self.step(collider, step, &move_input, yaw, pitch, d);
            self.push_step(collider, step);
            self.keep_in_arena();
            self.count_odometer(step);
        }
        self.alpha = min(1.0, self.acc / step);
        self.after_update_view(frame_dt, yaw);
    }

    fn count_odometer(&mut self, step: f64) {
        let (p, q) = (self.pos, self.prev_pos);
        let h = hypot2(p[0] as f64 - q[0] as f64, p[2] as f64 - q[2] as f64);
        let v = (p[1] as f64 - q[1] as f64).abs();
        if !(h + v <= ODOMETER_MAX_SPEED * step) {
            return;
        }
        self.odometer_h += h;
        self.odometer_v += v;
        for k in 0..3 {
            self.travel[k] += p[k] as f64 - q[k] as f64;
        }
    }

    fn step(
        &mut self,
        collider: &Collider,
        dt: f64,
        input: &Input,
        yaw: f64,
        pitch: f64,
        deps: Option<&mut dyn crate::climb::ClimbDeps>,
    ) {
        self.grounded_time = if self.grounded {
            self.grounded_time + dt
        } else {
            0.0
        };
        if self.cancel_movement {
            self.cancel_movement = false;
            self.air_vel_x = 0.0;
            self.air_vel_z = 0.0;
            self.standing = self.grounded;
            self.ground_key = None;
            self.falling = false;
            self.fall_start = self.pos[1] as f64;
            return;
        }
        if self.freeze_step(dt) {
            return;
        }
        if self.parkour_step(collider, dt, input, yaw) {
            return;
        }
        if let Some(d) = deps {
            if !self.pk.on && self.climb_step(collider, dt, input, yaw, d) {
                return;
            }
        }
        let s = sin(yaw);
        let c = cos(yaw);
        let factor = if nonzero(input.forward) && nonzero(input.strafe) {
            DIAGONAL_FACTOR
        } else {
            1.0
        };

        if self.swimming || self.levitating() {
            self.vel_y = 0.0;
            self.air_vel_x = 0.0;
            self.air_vel_z = 0.0;
            self.client.tech_flight = false;
            let lev = self.levitating();
            let cp = cos(pitch);
            let sp = sin(pitch);
            let mx = (s * cp * input.forward + c * input.strafe) * factor;
            let mut my = sp * input.forward * factor;
            let mz = (c * cp * input.forward - s * input.strafe) * factor;
            // a swimmer's look does not lift it: the float keys do
            if self.swimming && !lev {
                my = 0.0;
            }
            if self.swimming
                && self.over_encumbered()
                && !self.climbing()
                && !self.client.water_walking
            {
                my -= 1.0;
            } else if input.up {
                my += 1.0;
            } else if input.down {
                my -= 1.0;
            }
            if lev {
                if let Some(hold) = self.fly_hold() {
                    my = hold;
                }
                my -= self.fly_sink();
            }
            let speed;
            if self.swimming && self.client.water_walking {
                speed = self.speed;
            } else if self.swimming && !lev {
                if my > 0.0 {
                    if let Some(w) = self.water_surface_y {
                        if self.pos[1] as f64 + self.height() / 2.0 + 50.0 * 0.025 - 0.93 >= w {
                            my = 0.0;
                        }
                    }
                }
                speed = swim_speed(self.refresh_walk_speed(), self.stats.swimming);
            } else {
                speed = crate::client::LEVITATE_MOVE_SPEED * self.fly_mult();
            }
            self.moving_less_than_half_speed = if self.grounded {
                true
            } else {
                self.half_speed_base() / 2.0 >= self.speed
            };
            self.standing = self.grounded;
            if self.client.paralyzed || !self.client.levitate_motor_enabled {
                return;
            }
            let r = self.move_pos(
                collider,
                mx * speed * dt,
                my * speed * dt,
                mz * speed * dt,
                false,
            );
            self.ground_key = if r.grounded { r.ground_key } else { None };
            self.grounded = r.grounded;
            return;
        }

        if self.grounded {
            self.jumping = false;
            if self.falling {
                self.falling = false;
                self.landed_fall_distance = self.fall_start - self.pos[1] as f64;
            }
        } else if !self.falling {
            self.falling = true;
            self.fall_start = self.pos[1] as f64;
            if !self.jumping {
                self.vel_y = 0.0;
            }
        }

        if self.grounded {
            self.is_running =
                self.run_mode && self.ride.gates.can_run_unless_riding(self.ride.mode);
            self.is_sneaking = !self.is_running && (self.sneak_mode || self.crouching);
        }
        if self.is_running {
            self.sneak_mode = false;
        }
        let mut speed;
        // GetBaseSpeed tests the crouch before the ride
        let ride_base = (!self.crouching && self.riding()).then(|| ride_base_for(self.ride.mode));
        self.ride.walking = ride_base.is_some()
            && !self.is_running
            && self.ride.gates.ride_walks(self.ride.mode, self.run_mode);
        if self.is_running {
            speed = match ride_base {
                Some(b) => {
                    ride_run_speed(self.stats.speed, self.stats.running, b) * self.ride.scale()
                }
                None => self.run_pace(run_speed(
                    self.stats.speed,
                    self.stats.running,
                    self.crouching,
                )),
            };
        } else {
            speed = if ride_base.is_some() {
                ride_speed(self.stats.speed, self.ride.base_now(self.run_mode)) * self.ride.scale()
            } else if self.crouching {
                crouch_speed(self.stats.speed)
            } else {
                self.refresh_walk_speed()
            };
            if self.is_sneaking {
                speed = sneak_speed(speed);
            }
        }
        if ride_base.is_none() {
            speed = self.foot_pace(speed);
        }
        if self.is_player_swimming && !self.client.water_walking {
            speed = swim_speed(speed, self.stats.swimming);
        }
        if self.client.rattle_left > 0.0 {
            speed *= self.client.rattle_share;
        }
        self.speed = speed;
        self.track_half_speed(input, speed);
        self.move_forward = if falsy(input.forward) {
            0.0
        } else {
            input.forward
        };
        self.move_strafe = if falsy(input.strafe) {
            0.0
        } else {
            input.strafe
        };
        self.move_yaw = yaw;

        let (mut vx, mut vz);
        if self.grounded {
            self.client.tech_flight = false;
            vx = (s * input.forward + c * input.strafe) * factor * speed;
            vz = (c * input.forward - s * input.strafe) * factor * speed;
            if !self.client.paralyzed {
                self.head_dip_handling(collider, s, c);
            }
        } else if self.air_control() {
            vx = (s * input.forward + c * input.strafe) * factor * speed;
            vz = (c * input.forward - s * input.strafe) * factor * speed;
            (vx, vz) = self.slow_pressed(vx, vz);
        } else {
            vx = self.air_vel_x;
            vz = self.air_vel_z;
        }
        self.move_speed = hypot2(vx, vz);

        let j_fresh = input.jump && !self.jf_was;
        self.jf_was = input.jump;
        if j_fresh && !self.grounded {
            self.jf_buf = 0.0;
        } else if self.jf_buf != f64::INFINITY {
            self.jf_buf += dt;
        }
        if self.grounded {
            self.jf_air = 0.0;
        } else if self.jf_air != f64::INFINITY {
            self.jf_air += dt;
        }
        // a climb that ended this step lets the jump go at once
        let was_climbing = self.climb.as_ref().is_some_and(|c| c.was_climbing);
        if self.grounded
            && input.jump
            && (was_climbing || self.grounded_time >= GROUNDED_JUMP_GATE_S)
            && !self.pk.jump_latch
            && !self.client.on_exterior_water
            && self.ride.mode != TransportMode::Cart
        {
            // shadow.js installs jumpBoost only for a truthy stat, so 0 and NaN jump at 1
            let boost = if self.ride.mode == TransportMode::Horse {
                HORSE_JUMP_MULTIPLIER
            } else {
                self.jump_boost_now(
                    self.stats
                        .jump
                        .filter(|j| *j != 0.0 && !j.is_nan())
                        .unwrap_or(1.0),
                )
            };
            self.vel_y = JUMP_SPEED * boost;
            if self.crouching {
                self.vel_y *= CROUCH_JUMP_DELTA;
            }
            if nonzero(input.forward) || nonzero(input.strafe) {
                vx += s * JUMP_SPEED * JUMP_FWD_BOOST;
                vz += c * JUMP_SPEED * JUMP_FWD_BOOST;
            }
            self.grounded = false;
            self.grounded_time = 0.0;
            self.jumping = true;
            self.jumped = true;
            self.jf_buf = f64::INFINITY;
        }
        self.air_vel_x = vx;
        self.air_vel_z = vz;

        self.find_step(
            collider,
            [
                self.pos[0] as f64,
                self.pos[1] as f64 + self.height() / 2.0,
                self.pos[2] as f64,
            ],
            vx,
            vz,
        );

        if !self.grounded {
            self.airborne_gravity(dt);
        } else {
            self.vel_y = min(self.vel_y, 0.0);
        }
        if !self.climbing() {
            let min_range = self.height() / 2.0 - 0.15;
            self.anti_bump_in_range =
                self.step_hit_distance > min_range && self.step_hit_distance < min_range + 1.10;
        }
        let dy = self.vel_y * dt;
        let start = self.pos.map(|v| v as f64);
        let r = self.move_pos(collider, vx * dt, dy, vz * dt, !self.jumping);
        self.slow_press_after(r.grounded, start, dy, vx, vz, dt);
        self.ground_key = if r.grounded { r.ground_key } else { None };
        self.grounded = r.grounded;
        if r.grounded && self.vel_y < 0.0 {
            self.vel_y = 0.0;
        }
        if r.hit_ceiling && self.vel_y > 0.0 {
            self.vel_y = -self.vel_y;
        }
    }

    /// moveScanner.js findStep: how far below a point just ahead the ground is (0 for none, or while jumping).
    fn find_step(&mut self, collider: &Collider, position: [f64; 3], hx: f64, hz: f64) {
        let max_range = self.height() / 2.0 + STEP_PROBE_RANGE;
        let len = hypot2(hx, hz);
        let s = if len > 0.0 {
            STEP_PROBE_DISPLACEMENT / len
        } else {
            0.0
        };
        let origin = [position[0] + hx * s, position[1], position[2] + hz * s];
        let d = if self.jumping {
            f64::INFINITY
        } else {
            collider
                .sphere_cast(origin, STEP_PROBE_RADIUS, [0.0, -1.0, 0.0], max_range)
                .dist
        };
        self.step_hit_distance = if d.is_finite() { d } else { 0.0 };
    }
}
