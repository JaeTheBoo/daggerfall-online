//! The motor's client-only paths (src/player/motor.js): what the game server never replays because a client
//! decides it - levitation, the slow fall, the Jump spell's air control, water walking, a heavy pack, the swim's
//! speed scale, a blow's push, rattle and knockdown, a technique's flight, the freeze, the duel ring, a save's fall,
//! the floating origin, the time scale and the speed registries. `ClientState::default()` is the server's motor:
//! every path here then answers as the server's port does.

use crate::collider::Collider;
use crate::jsmath::{hypot2, max, min, sqrt};
use crate::motor::{
    HeightAction, Input, PlayerMotor, CAPSULE_RADIUS, EYE_HEIGHT, GRAVITY, STEP_OFFSET,
};

/// motor.js BLOW_PUSH_DECAY: a blow's push slows by this, m/s a second.
pub const BLOW_PUSH_DECAY: f64 = 12.0;
/// motor.js BLOW_PUSH_EDGE: a push never carries the body over a drop deeper than this.
pub const BLOW_PUSH_EDGE: f64 = 2.0;
/// motor.js SLOWFALL_VELOCITY: DFU's slow fall, slowFallSpeed times Unity's own 0.02 step.
pub const SLOWFALL_VELOCITY: f64 = 105.0 * 0.02;
/// motor.js LEVITATE_MOVE_SPEED.
pub const LEVITATE_MOVE_SPEED: f64 = 4.0;
/// motor.js OVER_ENCUMBERED_LIMIT: carried weight times 4 past this sinks a swimmer.
pub const OVER_ENCUMBERED_LIMIT: f64 = 250.0;
/// motor.js FALL_CARRY_MAX: MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, the tallest fall a save carries.
pub const FALL_CARRY_MAX: f64 = 1539.0 * 1.25;
/// motor.js TELEPORT_FREEZE_S: the freeze a teleport arms.
pub const TELEPORT_FREEZE_S: f64 = 0.5;

/// A host's answer read every step (a registry entry of motor.js).
pub type Answer = Box<dyn Fn() -> f64>;
/// A move cap: its answer now, or None where it holds nothing.
pub type CapFn = Box<dyn Fn() -> Option<MoveCap>>;
/// The fly hold: the climb or dive asked now, or None.
pub type HoldFn = Box<dyn Fn() -> Option<f64>>;
/// A ring's own clamp: the feet and the body's radius in, where to put the body ([x, z]) or None.
pub type ClampFn = Box<dyn Fn([f64; 3], f64) -> Option<[f64; 2]>>;
/// A move cap's answer: the most metres a second and the most jump multiplier, NaN where it names none.
#[derive(Clone, Copy, Debug)]
pub struct MoveCap {
    pub mps: f64,
    pub jump: f64,
}

/// motor.js's named registries, kept per motor. Each is ordered as a JS Map is (a name set again keeps its place),
/// and that order is the order of the float products.
#[derive(Default)]
pub struct Mods {
    run: Vec<(String, Answer)>,
    fly: Vec<(String, Answer)>,
    foot: Vec<(String, Answer)>,
    fly_sinks: Vec<(String, Answer)>,
    caps: Vec<(String, CapFn)>,
    fly_hold: Option<HoldFn>,
}

fn register<T>(list: &mut Vec<(String, T)>, name: &str, f: Option<T>) {
    let at = list.iter().position(|(n, _)| n == name);
    match (at, f) {
        (Some(i), Some(f)) => list[i].1 = f,
        (None, Some(f)) => list.push((name.to_string(), f)),
        (Some(i), None) => {
            list.remove(i);
        }
        (None, None) => {}
    }
}

fn product(list: &[(String, Answer)]) -> f64 {
    let mut k = 1.0;
    for (_, f) in list {
        let v = f();
        if v.is_finite() && v > 0.0 {
            k *= v;
        }
    }
    k
}

impl Mods {
    /// registerRunSpeedMod; None removes it.
    pub fn register_run(&mut self, name: &str, f: Option<Answer>) {
        register(&mut self.run, name, f);
    }
    /// registerFlySpeedMod.
    pub fn register_fly(&mut self, name: &str, f: Option<Answer>) {
        register(&mut self.fly, name, f);
    }
    /// registerFootSpeedMod.
    pub fn register_foot(&mut self, name: &str, f: Option<Answer>) {
        register(&mut self.foot, name, f);
    }
    /// registerFlySink.
    pub fn register_fly_sink(&mut self, name: &str, f: Option<Answer>) {
        register(&mut self.fly_sinks, name, f);
    }
    /// registerMoveCap.
    pub fn register_cap(&mut self, name: &str, f: Option<CapFn>) {
        register(&mut self.caps, name, f);
    }
    /// registerFlyHold.
    pub fn register_fly_hold(&mut self, f: Option<HoldFn>) {
        self.fly_hold = f;
    }
    /// runSpeedMult: the product of every positive answer.
    pub fn run_mult(&self) -> f64 {
        product(&self.run)
    }
    /// flySpeedMult.
    pub fn fly_mult(&self) -> f64 {
        product(&self.fly)
    }
    /// footSpeedMult.
    pub fn foot_mult(&self) -> f64 {
        product(&self.foot)
    }
    /// flySink: the sum of every positive answer.
    pub fn fly_sink(&self) -> f64 {
        let mut k = 0.0;
        for (_, f) in &self.fly_sinks {
            let v = f();
            if v.is_finite() && v > 0.0 {
                k += v;
            }
        }
        k
    }
    /// flyHold: the hold in -1..1, or None.
    pub fn fly_hold(&self) -> Option<f64> {
        let hold = self.fly_hold.as_ref()?;
        let v = hold()?;
        if !v.is_finite() {
            return None;
        }
        Some(max(-1.0, min(1.0, v)))
    }
    /// moveCapNow: (mps, jump), Infinity where no cap holds.
    pub fn move_cap_now(&self) -> (f64, f64) {
        let (mut mps, mut jump) = (f64::INFINITY, f64::INFINITY);
        for (_, f) in &self.caps {
            if let Some(c) = f() {
                if c.mps > 0.0 {
                    mps = min(mps, c.mps);
                }
                if c.jump > 0.0 {
                    jump = min(jump, c.jump);
                }
            }
        }
        (mps, jump)
    }
    pub(crate) fn has_run(&self) -> bool {
        !self.run.is_empty()
    }
    pub(crate) fn has_foot(&self) -> bool {
        !self.foot.is_empty()
    }
    pub(crate) fn has_caps(&self) -> bool {
        !self.caps.is_empty()
    }
}

/// A walled floor the body is kept in (motor.js `arena`): a ring of `radius` about `centre`, or a host's own clamp.
pub struct Arena {
    pub centre: [f64; 3],
    pub radius: f64,
    /// Metres over the centre the body may not rise past; NaN for none.
    pub ceil_above: f64,
    /// The host's clamp, in place of the ring's.
    pub clamp: Option<ClampFn>,
}

/// What a save keeps of a fall (fallSnapshot's fall half).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallSnapshot {
    /// How far above the feet the fall began.
    pub above: f64,
    pub vel_y: f64,
}

/// The motor's client-only state. Defaults are the JS constructor's.
pub struct ClientState {
    pub(crate) levitating: bool,
    pub slow_falling: bool,
    pub water_walking: bool,
    /// PlayerEntity.IsEnhancedJumping, asked each airborne step.
    pub enhanced_jumping: Option<Box<dyn Fn() -> bool>>,
    /// PlayerEntity.CarriedWeight.
    pub carried_weight: Option<Answer>,
    pub swim_speed_scale: f64,
    pub levitate_motor_enabled: bool,
    pub paralyzed: bool,
    pub freeze_motor: f64,
    pub tech_flight: bool,
    pub push_x: f64,
    pub push_z: f64,
    pub rattle_left: f64,
    pub rattle_share: f64,
    pub down_left: f64,
    pub down_for: f64,
    pub down_drop: f64,
    /// controllerSink: the capsule at the swim height.
    pub sunk: bool,
    pub toggle_sink: bool,
    /// OnExteriorWater == Swimming, as the host writes it.
    pub on_exterior_water: bool,
    pub display_afloat_message: bool,
    pub cam_from: f64,
    pub cam_to: f64,
    pub arena: Option<Arena>,
    /// Every floating-origin shift, summed.
    pub origin: [f64; 3],
    pub slow_held: f64,
    pub slow_press: Option<[f64; 2]>,
    /// Time.timeScale: a journey's clock rate, which scales the frame and the step.
    pub time_scale: f64,
    pub mods: Mods,
}

impl Default for ClientState {
    fn default() -> Self {
        ClientState {
            levitating: false,
            slow_falling: false,
            water_walking: false,
            enhanced_jumping: None,
            carried_weight: None,
            swim_speed_scale: 1.0,
            levitate_motor_enabled: true,
            paralyzed: false,
            freeze_motor: 0.0,
            tech_flight: false,
            push_x: 0.0,
            push_z: 0.0,
            rattle_left: 0.0,
            rattle_share: 1.0,
            down_left: 0.0,
            down_for: 0.0,
            down_drop: 0.0,
            sunk: false,
            toggle_sink: false,
            on_exterior_water: false,
            display_afloat_message: false,
            cam_from: EYE_HEIGHT,
            cam_to: EYE_HEIGHT,
            arena: None,
            origin: [0.0; 3],
            slow_held: 0.0,
            slow_press: None,
            time_scale: 1.0,
            mods: Mods::default(),
        }
    }
}

impl ClientState {
    fn carried(&self) -> f64 {
        self.carried_weight.as_ref().map_or(0.0, |f| f())
    }
}

/// duelSession.js clampToRing: where feet outside the ring (less the body's radius) are put back, or None.
pub fn clamp_to_ring(
    pos: [f64; 3],
    centre: [f64; 3],
    radius: f64,
    body_r: f64,
) -> Option<[f64; 2]> {
    if !pos.iter().chain(centre.iter()).all(|v| v.is_finite()) {
        return None;
    }
    let lim = max(0.0, radius - body_r);
    let dx = pos[0] - centre[0];
    let dz = pos[2] - centre[2];
    let d = hypot2(dx, dz);
    if d <= lim {
        return None;
    }
    if d < 1e-9 {
        return Some([centre[0], centre[2]]);
    }
    let k = lim / d;
    Some([centre[0] + dx * k, centre[2] + dz * k])
}

/// motor.js FALL_CARRY_MAX_SPEED: that drop's speed from rest.
pub fn fall_carry_max_speed() -> f64 {
    sqrt(2.0 * GRAVITY * FALL_CARRY_MAX)
}

impl PlayerMotor {
    /// Whether the body levitates.
    pub fn levitating(&self) -> bool {
        self.client.levitating
    }

    /// The levitation's setter: a change stops the body's movement on the next step, as the swim's does.
    pub fn set_levitating(&mut self, v: bool) {
        if v != self.client.levitating {
            self.client.levitating = v;
            self.cancel_movement = true;
        }
    }

    /// blowPush: `vx`, `vz` m/s, decaying, along the collider.
    pub fn blow_push(&mut self, vx: f64, vz: f64) {
        self.client.push_x = vx;
        self.client.push_z = vz;
    }

    /// blowRattle: `seconds` at `share` of the walk.
    pub fn blow_rattle(&mut self, seconds: f64, share: f64) {
        self.client.rattle_left = max(self.client.rattle_left, seconds);
        self.client.rattle_share = share;
    }

    /// blowKnockDown: `seconds` with no move, the eye `drop` down; refused (false) to a swimmer or a levitator.
    pub fn blow_knock_down(&mut self, seconds: f64, drop: f64) -> bool {
        if self.swimming() || self.client.levitating {
            return false;
        }
        let c = &mut self.client;
        c.down_left = seconds;
        c.down_for = seconds;
        c.down_drop = drop;
        c.push_x = 0.0;
        c.push_z = 0.0;
        true
    }

    /// isDown: under a knockdown.
    pub fn is_down(&self) -> bool {
        self.client.down_left > 0.0
    }

    /// _downEye: the eye's drop under a knockdown now.
    pub fn down_eye(&self) -> f64 {
        let c = &self.client;
        if !(c.down_left > 0.0) {
            return 0.0;
        }
        let into = c.down_for - c.down_left;
        c.down_drop * min(min(1.0, into / 0.15), c.down_left / 0.3)
    }

    /// techniqueLaunch: a technique's leap or dash along the level unit `dir`; false where nothing leaps.
    pub fn technique_launch(&mut self, dir: [f64; 3], along: f64, up: f64) -> bool {
        let c = &self.client;
        if self.swimming() || c.levitating || (c.slow_falling && !self.grounded) {
            return false;
        }
        if self.is_down() || c.freeze_motor > 0.0 || c.paralyzed {
            return false;
        }
        if !(along.is_finite() && up.is_finite()) {
            return false;
        }
        self.vel_y = up;
        self.air_vel_x = dir[0] * along;
        self.air_vel_z = dir[2] * along;
        self.grounded = false;
        self.grounded_time = 0.0;
        self.ground_key = None;
        self.jumping = true;
        // a flight from the air leaves a fall under way where it began
        if !(self.falling && self.fall_start > self.pos[1] as f64) {
            self.falling = false;
            self.fall_start = self.pos[1] as f64;
        }
        self.client.tech_flight = true;
        true
    }

    /// _pushStep: the push's step after the motor's own, stopped at an edge past BLOW_PUSH_EDGE.
    pub(crate) fn push_step(&mut self, collider: &Collider, dt: f64) {
        let (px, pz) = (self.client.push_x, self.client.push_z);
        let v = hypot2(px, pz);
        if !(v > 0.0) {
            return;
        }
        if self.client.freeze_motor > 0.0 {
            self.client.push_x = 0.0;
            self.client.push_z = 0.0;
            return;
        }
        let dx = px * dt;
        let dz = pz * dt;
        let o = [
            self.pos[0] as f64 + dx * 4.0,
            self.pos[1] as f64 + 0.5,
            self.pos[2] as f64 + dz * 4.0,
        ];
        if !collider.ground_below(o, BLOW_PUSH_EDGE + 0.5).is_finite() {
            self.client.push_x = 0.0;
            self.client.push_z = 0.0;
            return;
        }
        let snap = self.grounded && !self.jumping && !self.swimming() && !self.client.levitating;
        let height = self.height();
        let mut feet = self.pos;
        collider.move_feet(&mut feet, dx, 0.0, dz, height, snap);
        self.pos = feet;
        let nv = max(0.0, v - BLOW_PUSH_DECAY * dt);
        self.client.push_x *= nv / v;
        self.client.push_z *= nv / v;
    }

    /// stopAutorun: both run latches dropped.
    pub fn stop_autorun(&mut self) {
        self.autorun = false;
        self.toggle_run = false;
    }

    /// holdFrame: a frame the host holds the motor on reports nothing.
    pub fn hold_frame(&mut self) {
        self.jumped = false;
        self.pk.parkoured.clear();
        self.pk.events.clear();
        self.landed_fall_distance = 0.0;
    }

    /// forceStand: `HeightAction = DoStanding` from outside.
    pub fn force_stand(&mut self) {
        self.height_action = Some(HeightAction::Stand);
    }

    /// fallSnapshot's fall: how far above the feet the fall began and the speed, or None when there is none.
    pub fn fall_snapshot(&self) -> Option<FallSnapshot> {
        self.falling.then(|| FallSnapshot {
            above: self.fall_start - self.pos[1] as f64,
            vel_y: self.vel_y,
        })
    }

    /// restoreFall's fall half, after the load's spawn: the fall begun again against the feet, each bounded.
    pub fn restore_fall(&mut self, fall: Option<FallSnapshot>) {
        let Some(f) = fall else { return };
        if !f.above.is_finite() {
            return;
        }
        self.falling = true;
        self.fall_start = self.pos[1] as f64 + min(FALL_CARRY_MAX, max(-FALL_CARRY_MAX, f.above));
        if f.vel_y.is_finite() {
            let s = fall_carry_max_speed();
            self.vel_y = min(s, max(-s, f.vel_y));
        }
    }

    /// offsetOrigin: the world shifted under the body - both ends of its step span, the ring, the smoothed eye, a move
    /// in flight and a hold (its lip and its mover's remembered pose) with it.
    pub fn offset_origin(&mut self, offset: [f64; 3]) {
        for i in 0..3 {
            self.client.origin[i] += offset[i];
        }
        for i in 0..3 {
            self.pos[i] = (self.pos[i] as f64 + offset[i]) as f32;
            self.prev_pos[i] = (self.prev_pos[i] as f64 + offset[i]) as f32;
        }
        if let Some(a) = self.client.arena.as_mut() {
            for i in 0..3 {
                a.centre[i] += offset[i];
            }
        }
        if let Some(y) = self.view.eye_feet_y.as_mut() {
            *y += offset[1];
        }
        if let Some(m) = self.pk.mv.as_mut() {
            crate::parkour::offset_move(m, offset);
        }
        // a hold's lip, and a mover's remembered pose, move with the world: else the next step's carry takes the
        // recentre for the mover's own motion
        if let Some(y) = self.pk.wall.as_mut().and_then(|w| w.lip_y.as_mut()) {
            *y += offset[1];
        }
        let wall = self.pk.wall.as_mut().and_then(|w| w.carrier.as_mut());
        for c in [self.pk.mv.as_mut().and_then(|m| m.carrier.as_mut()), wall]
            .into_iter()
            .flatten()
        {
            for i in 0..3 {
                c.t[i] += offset[i];
            }
        }
    }

    /// travelAt: the steps' own travel across the render span at `alpha` (the last update's when None).
    pub fn travel_at(&self, alpha: Option<f64>) -> [f64; 3] {
        let a = max(0.0, min(1.0, alpha.unwrap_or(self.alpha)));
        let (p, q) = (self.travel, self.travel_prev);
        [
            q[0] + (p[0] - q[0]) * a,
            q[1] + (p[1] - q[1]) * a,
            q[2] + (p[2] - q[2]) * a,
        ]
    }

    /// afloatMessageStep: whether the "too much to stay afloat" line shows this frame (the latch's one step).
    pub fn afloat_message_step(&mut self, water_walking: bool) -> bool {
        let over = self.client.carried() * 4.0 > OVER_ENCUMBERED_LIMIT;
        if over && self.swimming() && !self.client.display_afloat_message && !water_walking {
            self.client.display_afloat_message = true;
            return true;
        }
        if (!over || !self.swimming()) && self.client.display_afloat_message {
            self.client.display_afloat_message = false;
        }
        false
    }

    /// _keepInArena: the body kept in its ring (or the host's floor) after each step.
    pub(crate) fn keep_in_arena(&mut self) {
        let Some(a) = self.client.arena.as_ref() else {
            return;
        };
        if !(a.radius > 0.0) {
            return;
        }
        let c = a.centre;
        if a.ceil_above.is_finite() && self.pos[1] as f64 > c[1] + a.ceil_above {
            self.pos[1] = (c[1] + a.ceil_above) as f32;
            if self.vel_y > 0.0 {
                self.vel_y = 0.0;
            }
        }
        let feet = self.pos.map(|v| v as f64);
        let to = match &a.clamp {
            Some(f) => f(feet, CAPSULE_RADIUS),
            None => clamp_to_ring(feet, c, a.radius, CAPSULE_RADIUS),
        };
        self.put_back(to);
    }

    /// _putBack: the body put at `to` ([x, z]), its airborne momentum out of the floor taken away.
    pub fn put_back(&mut self, to: Option<[f64; 2]>) {
        let Some(to) = to else { return };
        let dx = self.pos[0] as f64 - to[0];
        let dz = self.pos[2] as f64 - to[1];
        let d = hypot2(dx, dz);
        let nx = if d > 1e-9 { dx / d } else { 1.0 };
        let nz = if d > 1e-9 { dz / d } else { 0.0 };
        self.pos[0] = to[0] as f32;
        self.pos[2] = to[1] as f32;
        let out = self.air_vel_x * nx + self.air_vel_z * nz;
        if out > 0.0 {
            self.air_vel_x -= out * nx;
            self.air_vel_z -= out * nz;
        }
    }

    /// _jumpBoostNow: the jump's multiplier under the move caps.
    pub(crate) fn jump_boost_now(&self, boost: f64) -> f64 {
        if self.client.mods.has_caps() {
            min(boost, self.client.mods.move_cap_now().1)
        } else {
            boost
        }
    }

    /// _refreshWalkSpeed's walk speed modifier: the swim's scale, 1 unless positive.
    pub(crate) fn swim_scale(&self) -> f64 {
        if self.client.swim_speed_scale > 0.0 {
            self.client.swim_speed_scale
        } else {
            1.0
        }
    }

    /// The freeze (PlayerMotor.FixedUpdate's): true when it holds this step; its last tick raises CancelMovement.
    pub(crate) fn freeze_step(&mut self, dt: f64) -> bool {
        if !(self.client.freeze_motor > 0.0) {
            return false;
        }
        // a freeze follows a placement: the move, the hold and a late leap are over
        self.pk.mv = None;
        if self.pk.wall.is_some() {
            self.wall_end();
        }
        self.pk.off_edge = None;
        self.pk.leap = None;
        self.client.freeze_motor -= dt;
        if self.client.freeze_motor <= 0.0 {
            self.client.freeze_motor = 0.0;
            self.cancel_movement = true;
        }
        true
    }

    /// The input a knocked-down body steps with: no move, no jump, no float.
    pub(crate) fn move_input(&self, input: &Input) -> Input {
        if self.client.down_left > 0.0 {
            Input {
                forward: 0.0,
                strafe: 0.0,
                back: false,
                jump: false,
                auto_run: false,
                up: false,
                down: false,
                ..*input
            }
        } else {
            *input
        }
    }

    /// The blows' clocks, one step's worth.
    pub(crate) fn tick_blows(&mut self, step: f64) {
        let c = &mut self.client;
        if c.rattle_left > 0.0 {
            c.rattle_left = max(0.0, c.rattle_left - step);
        }
        if c.down_left > 0.0 {
            c.down_left = max(0.0, c.down_left - step);
        }
    }

    /// A placement's clears (spawn): no ring, push, knockdown or rattle carried with it.
    pub(crate) fn placed(&mut self) {
        let c = &mut self.client;
        c.arena = None;
        c.push_x = 0.0;
        c.push_z = 0.0;
        c.down_left = 0.0;
        c.rattle_left = 0.0;
    }

    /// The pace on foot after the speed registries: the burden's multiplier, then the move caps.
    pub(crate) fn foot_pace(&self, speed: f64) -> f64 {
        let m = &self.client.mods;
        let mut speed = speed;
        if m.has_foot() {
            speed *= m.foot_mult();
        }
        if m.has_caps() {
            speed = min(speed, m.move_cap_now().0);
        }
        speed
    }

    /// The run's registry multiplier (applied in the run's arm).
    pub(crate) fn run_pace(&self, speed: f64) -> f64 {
        if self.client.mods.has_run() {
            speed * self.client.mods.run_mult()
        } else {
            speed
        }
    }

    /// The over-encumbered swimmer's sink (LevitateMotor's first ladder arm).
    pub(crate) fn over_encumbered(&self) -> bool {
        self.client.carried() * 4.0 > OVER_ENCUMBERED_LIMIT && !self.client.levitating
    }

    /// CheckAirControl's Jump-spell arm: whether the airborne step steers from the input.
    pub(crate) fn air_control(&self) -> bool {
        // a leap's flight keeps its launch, and a technique's
        self.client.enhanced_jumping.as_ref().is_some_and(|f| f())
            && self.pk.leap.is_none()
            && !self.client.tech_flight
    }

    /// SLOW-PRESS: what a face spent of the steered velocity under the slow fall.
    pub(crate) fn slow_pressed(&self, vx: f64, vz: f64) -> (f64, f64) {
        let n = if self.client.slow_falling {
            self.client.slow_press
        } else {
            None
        };
        if let Some(n) = n {
            let d = vx * n[0] + vz * n[1];
            if d > 0.0 {
                return (vx - d * n[0], vz - d * n[1]);
            }
        }
        (vx, vz)
    }

    /// ApplyGravity on an airborne step, with the slow fall's arm.
    pub(crate) fn airborne_gravity(&mut self, dt: f64) {
        if self.client.slow_falling && self.falling && !(self.jumping && self.vel_y > 0.0) {
            self.fall_start = self.pos[1] as f64;
            if self.client.tech_flight && self.jumping {
                self.vel_y -= GRAVITY * dt;
            } else {
                self.vel_y = -SLOWFALL_VELOCITY;
            }
        } else {
            self.vel_y -= GRAVITY * dt;
        }
    }

    /// SLOW-PRESS after the move: the press a face held the gliding body up with is spent.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slow_press_after(
        &mut self,
        grounded: bool,
        start: [f64; 3],
        dy: f64,
        vx: f64,
        vz: f64,
        dt: f64,
    ) {
        if !(self.client.slow_falling && self.falling && !grounded) {
            self.client.slow_held = 0.0;
            self.client.slow_press = None;
            return;
        }
        let lift = self.pos[1] as f64 - (start[1] + dy);
        if lift > 1e-6 {
            self.client.slow_held += lift;
        } else {
            self.client.slow_held = 0.0;
            self.client.slow_press = None;
        }
        if self.client.slow_held > STEP_OFFSET {
            let ax = (self.pos[0] as f64 - start[0]) / dt;
            let az = (self.pos[2] as f64 - start[2]) / dt;
            let lx = vx - ax;
            let lz = vz - az;
            let l = hypot2(lx, lz);
            if l > 1e-3 {
                self.client.slow_press = Some([lx / l, lz / l]);
            }
            if ax * ax + az * az < vx * vx + vz * vz - 1e-6 {
                self.air_vel_x = ax;
                self.air_vel_z = az;
            }
        }
    }
}
