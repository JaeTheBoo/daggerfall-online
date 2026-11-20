//! The motor's enhanced-climb lane (src/player/motor.js `_parkourStep` and the `_pk*`, `_wall*`, `_hang*`, `_fc*`
//! methods): the moves the parkour sensors plan, the hold on a wall, the hang, the shimmy, the free climb and the
//! leaps, step for step with the JS.
//!
//! The lane runs only when the host hands the motor `ParkourDeps`. The classic climb, the sink, levitation, riding,
//! travel, the slow fall and exterior water gate it as the JS's do. The Roleplay gate is the deps' answer. A hold or a
//! move on a bucket that rides a pose (`Collider::bucket_pose`) rides it, and the frame's climb events are kept for the
//! feel, the pose and the sounds (`climb_frame`).

use super::{HeightAction, Input, PlayerMotor, CAPSULE_HEIGHT, CAPSULE_RADIUS, CROUCH_HEIGHT};
use super::{
    DIAGONAL_FACTOR, GRAVITY, GROUNDED_JUMP_GATE_S, JUMP_FWD_BOOST, JUMP_SPEED, STEP_OFFSET,
};
use crate::climb::{ClimbEvent, EventType, HoldMode};
use crate::collider::Collider;
use crate::jsmath::{atan2, cos, hypot2, hypot3, max, min, sin};
use crate::parkour::{self as pk, Grip, LeapWay, Move, MoveKind, Opts, ParkourInputs, Pose};

/// motor.js SYSTEM_TIMER_UPDATES_DIVISOR and climbing.js CONTINUE_CLIMBING_SKILL_CHECK_FREQUENCY: the tally's cadence.
const SYSTEM_TIMER_UPDATES_DIVISOR: f64 = 0.0549254;
const CONTINUE_CLIMBING_SKILL_CHECK_FREQUENCY: f64 = 15.0;
/// climbing.js START_CLIMB_HORIZONTAL_TOLERANCE.
const START_CLIMB_HORIZONTAL_TOLERANCE: f64 = 0.12;
/// `Math.tan(Math.acos(PARKOUR_FACE_FOLLOW))` as V8 answers it (the crate has no acos): tan 30 degrees.
const TAN_ACOS_FACE_FOLLOW: f64 = f64::from_bits(0x3fe2_79a7_4590_331a);

/// What the host hands the lane (scenes/shared.js parkourDeps): the switch, the skills, and the lines it says.
pub trait ParkourDeps {
    /// The enhanced lane's switch.
    fn enabled(&mut self) -> bool;
    /// False where the place refuses the running leap (the made level's rule).
    fn leap(&mut self) -> bool {
        true
    }
    /// The skills and the body's state the moves read.
    fn inputs(&mut self) -> ParkourInputs;
    /// The Climbing tally, at the climb's continue cadence.
    fn tally(&mut self) {}
    /// A line for the player.
    fn say(&mut self, _line: &str) {}
    /// True while something under the look holds the free climb's walk-in start.
    /// motor.js `travelling`: a journey's pace, which no wall holds.
    fn travelling(&mut self) -> bool {
        false
    }
    fn hold(&mut self) -> bool {
        false
    }
    /// parkour.js parkourRefusal: the line a registered gate refuses a climb with.
    fn refusal(&mut self) -> Option<String> {
        None
    }
}

/// The tap catch: a fresh Jump's catch armed for its jump.
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub t: f64,
    pub air: bool,
}

/// The running leap's late press: the run's way, where it left the floor, and whether that was a real edge.
#[derive(Clone, Copy, Debug)]
pub struct OffEdge {
    pub t: f64,
    pub dir: [f64; 3],
    pub at: [f64; 3],
    pub ok: Option<bool>,
}

/// Forward held against a wall: where from and how long.
#[derive(Clone, Copy, Debug)]
pub struct FcStart {
    pub x: f64,
    pub z: f64,
    pub t: f64,
}

/// A free climber's sidestep round what stopped it going up.
#[derive(Clone, Copy, Debug)]
pub struct Sidestep {
    pub dir: f64,
    pub want: f64,
    pub gone: f64,
    pub y0: f64,
}

/// How the hands hold the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallMode {
    Hang,
    Climb,
}

/// The hold on a wall (motor.js `_wall`).
#[derive(Clone, Copy, Debug)]
pub struct WallHold {
    pub mode: WallMode,
    pub normal: [f64; 3],
    pub lip_y: Option<f64>,
    pub key: Option<usize>,
    pub warned: bool,
    pub up_refused: bool,
    pub look: Option<[f64; 3]>,
    pub corner_refused: f64,
    pub past: Option<f64>,
    pub seek: bool,
    pub down: bool,
    pub gap: Option<f64>,
    pub stuck: bool,
    pub sidestep: Option<Sidestep>,
    pub corner: Option<f64>,
    /// The pose of the bucket held, when it rides one: the hold rides it from there.
    pub carrier: Option<Pose>,
}

/// A hold a save carried, taken again on the first step it can be.
#[derive(Clone, Copy, Debug)]
pub struct Restore {
    pub mode: WallMode,
    pub normal: [f64; 3],
    pub lip_above: Option<f64>,
}

/// The lane's state on the motor.
#[derive(Clone, Debug)]
pub struct Lane {
    /// The move in flight.
    pub mv: Option<Move>,
    /// The kinds of the moves begun this frame (the fatigue and tally consumer).
    pub parkoured: Vec<&'static str>,
    pub jump_latch: bool,
    pub arm: Option<Arm>,
    pub jump_was: bool,
    pub said: bool,
    pub edge_said: bool,
    /// A leap's flight: the way it flew.
    pub leap: Option<[f64; 3]>,
    pub off_edge: Option<OffEdge>,
    pub quiet: i32,
    pub wall: Option<WallHold>,
    /// The grip, 0..1.
    pub grip: f64,
    pub drop_req: bool,
    pub fc_start: Option<FcStart>,
    pub wall_tally: f64,
    pub on: bool,
    pub left_wall: bool,
    /// Left or Right on the wall, fixed while the key is held: (key, way).
    pub side: Option<(f64, f64)>,
    pub restore: Option<Restore>,
    pub crouch_restore: bool,
    pub last_pos: Option<[f64; 3]>,
    pub pace: f64,
    pub look_now: Option<[f64; 3]>,
    /// The frame's climb events (motor.js `climbEvents`), cleared each update.
    pub events: Vec<ClimbEvent>,
    /// What a moving hold (a deck, a lift) carried the body, summed (motor.js `_climbCarried`).
    pub climb_carried: [f64; 3],
    /// The move in flight's identity: a new one for each move begun or chained on.
    pub mv_id: u64,
    /// The move in flight as the climb's readers see it (`climb_frame` fills it).
    pub climb_mv: Option<crate::climb::ClimbMove>,
}

impl Default for Lane {
    fn default() -> Self {
        Lane {
            mv: None,
            parkoured: Vec::new(),
            jump_latch: false,
            arm: None,
            jump_was: false,
            said: false,
            edge_said: false,
            leap: None,
            off_edge: None,
            quiet: 0,
            wall: None,
            grip: 1.0,
            drop_req: false,
            fc_start: None,
            wall_tally: 0.0,
            on: false,
            left_wall: false,
            side: None,
            restore: None,
            crouch_restore: false,
            last_pos: None,
            pace: 0.0,
            look_now: None,
            events: Vec::new(),
            climb_carried: [0.0; 3],
            mv_id: 0,
            climb_mv: None,
        }
    }
}

/// The climb readers' name for a move's kind.
pub(crate) fn climb_kind(k: MoveKind) -> crate::climb::MoveKind {
    use crate::climb::MoveKind as K;
    match k {
        MoveKind::Mantle => K::Mantle,
        MoveKind::Vault => K::Vault,
        MoveKind::Catch => K::Catch,
        MoveKind::Corner => K::Corner,
        MoveKind::Lower => K::Lower,
        MoveKind::Leap => K::Leap,
        MoveKind::Wallrun => K::Wallrun,
        MoveKind::Reach => K::Reach,
    }
}

/// The climb readers' name for a hold's mode.
pub(crate) fn hold_mode(m: WallMode) -> HoldMode {
    match m {
        WallMode::Hang => HoldMode::Hang,
        WallMode::Climb => HoldMode::Climb,
    }
}

/// `Math.sign`.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// `x || 0`.
fn or0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
fn neg(n: [f64; 3]) -> [f64; 3] {
    [-n[0], 0.0, -n[2]]
}

impl PlayerMotor {
    fn p(&self) -> [f64; 3] {
        [self.pos[0] as f64, self.pos[1] as f64, self.pos[2] as f64]
    }
    fn set_p(&mut self, p: [f64; 3]) {
        self.pos = [p[0] as f32, p[1] as f32, p[2] as f32];
    }
    fn deps_inputs(&mut self) -> ParkourInputs {
        self.parkour
            .as_mut()
            .map(|d| d.inputs())
            .unwrap_or_default()
    }
    fn deps_say(&mut self, line: &str) {
        if let Some(d) = self.parkour.as_mut() {
            d.say(line);
        }
    }
    fn deps_refusal(&mut self) -> Option<String> {
        self.parkour.as_mut().and_then(|d| d.refusal())
    }
    fn wall(&mut self) -> &mut WallHold {
        self.pk.wall.as_mut().expect("on the wall")
    }

    /// The lane's own arms of the height action, ahead of the crouch press: a move owns the stance; on the wall Crouch
    /// lets go and the body stands. True when one of them took the frame.
    pub(super) fn pk_height_arm(&mut self, input: &Input) -> bool {
        if !self.crouching {
            self.pk.crouch_restore = false;
        }
        if self.pk.mv.is_some() {
            return true;
        }
        if self.pk.wall.is_some() {
            if input.crouch {
                self.pk.drop_req = true;
            }
            self.height_timer_max = super::HEIGHT_TIMER_MEDIUM;
            if self.crouching {
                self.height_action = Some(HeightAction::Stand);
            }
            return true;
        }
        false
    }

    /// The crouched mantle's stance given back once the whole standing capsule fits.
    pub(super) fn pk_restore_arm(&mut self, collider: &Collider) -> bool {
        if self.pk.crouch_restore
            && !self.swimming
            && pk::capsule_fits(collider, self.p(), CAPSULE_HEIGHT)
        {
            self.pk.crouch_restore = false;
            self.height_action = Some(HeightAction::Stand);
            self.height_timer = 0.0;
            self.height_timer_max = super::HEIGHT_TIMER_FAST;
            return true;
        }
        false
    }

    /// spawn's half: a placement ends the move, the hold, the late press and the flight.
    pub(super) fn pk_spawn(&mut self) {
        self.pk.mv = None;
        self.pk.crouch_restore = false;
        if self.pk.wall.is_some() {
            self.wall_end();
        }
        self.pk.off_edge = None;
        self.pk.leap = None;
        self.pk.restore = None;
    }

    /// motor.js `_parkourStep`: the move in flight, the hold, or a move begun. True when the lane owned the step.
    pub(super) fn parkour_step(&mut self, c: &Collider, dt: f64, input: &Input, yaw: f64) -> bool {
        self.pk.on = false;
        self.pk.look_now = Some([sin(yaw), 0.0, cos(yaw)]);
        if self.parkour.is_none() {
            return false;
        }
        let pos = self.p();
        self.pk.pace = match self.pk.last_pos {
            Some(w) if dt > 0.0 => hypot2(pos[0] - w[0], pos[2] - w[2]) / dt,
            _ => 0.0,
        };
        self.pk.last_pos = Some(pos);
        let pressed = input.jump && !self.pk.jump_was;
        self.pk.jump_was = input.jump;
        if pressed {
            self.pk.arm = Some(Arm {
                t: 0.0,
                air: !self.grounded,
            });
        } else if let Some(a) = self.pk.arm.as_mut() {
            a.t += dt;
            if !self.grounded {
                a.air = true;
            } else if a.air || a.t > pk::PARKOUR_ARM_GRACE_S {
                self.pk.arm = None;
            }
        }
        if !input.jump {
            self.pk.jump_latch = false;
            if self.pk.arm.is_none() {
                self.pk.said = false;
            }
        }
        if self.pk.mv.is_some() {
            self.pk.on = true;
            self.parkour_advance(c, dt, false);
            return true;
        }
        if self.grounded {
            self.pk.off_edge =
                if self.is_running && input.forward > 0.0 && !self.crouching && self.pk_at_pace() {
                    Some(OffEdge {
                        t: 0.0,
                        dir: [sin(yaw), 0.0, cos(yaw)],
                        at: pos,
                        ok: None,
                    })
                } else {
                    None
                };
        } else if let Some(mut o) = self.pk.off_edge {
            if o.ok.is_none() {
                o.ok = Some(
                    !self.jumping
                        && pk::sense_drop(c, o.at, o.dir, CAPSULE_RADIUS, pk::PARKOUR_RUNLEAP_EDGE),
                );
            }
            let gone = o.ok != Some(true) || self.jumping || {
                o.t += dt;
                o.t > pk::PARKOUR_COYOTE_S
            };
            self.pk.off_edge = if gone { None } else { Some(o) };
        }
        let sunk = self.client.sunk;
        if self.grounded || self.swimming || sunk || self.pk.wall.is_some() {
            self.pk.leap = None;
        }
        let on = self.parkour.as_mut().is_some_and(|d| d.enabled());
        // nothing holds a wall from these
        let unheld = self.levitating()
            || self.riding()
            || self.client.paralyzed
            || self.parkour.as_mut().is_some_and(|d| d.travelling());
        self.pk.on = on;
        if let Some(r) = self.pk.restore.take() {
            if on && !unheld && self.pk.wall.is_none() {
                self.pk_retake(c, r);
            }
        }
        if self.pk.wall.is_some() {
            if !on || unheld {
                self.wall_end();
                return false;
            }
            return self.wall_step(c, dt, input, yaw);
        }
        self.pk.drop_req = false;
        if (self.grounded || self.swimming || sunk) && self.pk.grip < 1.0 {
            self.pk.grip = min(1.0, self.pk.grip + dt / pk::PARKOUR_GRIP_REGEN_S);
        }
        // the hands let go last step: a Jump goes at once, as off the classic climb
        if on {
            if let Some(cl) = self.climb.as_mut() {
                cl.was_climbing = self.pk.left_wall;
            }
        }
        self.pk.left_wall = false;
        if !on {
            return false;
        }
        // the free climb takes the classic climb's place on this lane; a classic climb under way ends
        if let Some(cl) = self.climb.as_mut() {
            if cl.is_climbing {
                cl.stop();
            }
        }
        if unheld {
            self.pk.fc_start = None;
            return false;
        }
        let mut air = None;
        if !self.swimming && !sunk && (input.jump || self.pk.arm.is_some()) && !self.pk.jump_latch {
            if !self.grounded {
                air = Some(true);
            } else if input.jump
                && (self.climb.as_ref().is_some_and(|c| c.was_climbing)
                    || self.grounded_time >= GROUNDED_JUMP_GATE_S)
            {
                air = Some(false);
            }
        }
        let Some(air) = air else {
            return self.pk_lower_start(c, dt, input, yaw) || self.free_start(c, dt, input, yaw);
        };
        self.pk.fc_start = None;
        if air && pressed && self.pk.off_edge.is_some() && self.pk_may_leap() {
            let dir = self.pk.off_edge.map(|o| o.dir).unwrap_or_default();
            let (along, up) = self.pk_run_leap_speeds(Some(dir));
            self.pk_launch(dir, along, up);
            return false;
        }
        if air && self.pk.quiet > 0 {
            self.pk.quiet -= 1;
            return false;
        }
        let inputs = self.deps_inputs();
        let skill = pk::parkour_skill(&inputs);
        if air
            && ((self.falling
                && self.fall_start - self.pos[1] as f64 > pk::parkour_catch_hold(skill))
                || self.pk.grip < pk::PARKOUR_GRIP_MIN)
        {
            return false;
        }
        let leap = if air { self.pk.leap } else { None };
        let geo = self.pk_geo(
            if air {
                pk::PARKOUR_AIR_LOW
            } else {
                STEP_OFFSET
            },
            pk::parkour_reach(skill, inputs.load)
                + (if air { pk::PARKOUR_AIR_REACH } else { 0.0 })
                + (if leap.is_some() {
                    pk::PARKOUR_LEAP_REACH
                } else {
                    0.0
                }),
            !air,
        );
        let look = leap.unwrap_or([sin(yaw), 0.0, cos(yaw)]);
        let fwd = input.forward > 0.0;
        let pos = self.p();
        let ledge = pk::sense_ledge(c, pos, look, &geo);
        let tap_only = air && !input.jump;
        let mut mv: Option<Move> = None;
        if let Ok(l) = &ledge {
            if !(tap_only && l.rise < pk::PARKOUR_HANG_LOW) {
                if !air && fwd {
                    if let Some(v) = pk::sense_vault(c, pos, l, &geo) {
                        mv = Some(pk::plan_vault(
                            pos,
                            l,
                            &v,
                            pk::jumping_skill(&inputs),
                            self.speed,
                        ));
                    }
                }
                let high = air && l.rise >= pk::PARKOUR_HANG_LOW;
                if mv.is_none() && !(high && !fwd) {
                    mv = self.pk_onto(c, l, &geo, skill);
                }
                if mv.is_none() && high {
                    mv = self.pk_catch(c, l);
                }
                if mv.is_none() && high && !fwd {
                    mv = self.pk_onto(c, l, &geo, skill);
                }
                if mv.is_none() && !air {
                    if let Some(oh) = pk::sense_over_hang(c, pos, l, &geo) {
                        mv = Some(pk::plan_over_hang(pos, l, &oh, skill));
                    }
                    if mv.is_none() && fwd && l.rise > pk::PARKOUR_VAULT_MAX {
                        let over = pk::sense_over(
                            c,
                            pos,
                            l,
                            &geo,
                            pk::PARKOUR_HANG_DROP + pk::PARKOUR_VAULT_CLEAR,
                        );
                        if let Some(o) = over {
                            if o.floor_y < l.lip_y - pk::PARKOUR_OVER_DROP {
                                mv = Some(pk::plan_clamber(pos, l, &o, skill));
                            }
                        }
                    }
                }
            }
        }
        if mv.is_none() && air && ledge.is_err() && !self.crouching {
            if let Some(g) = pk::sense_eave_ahead(c, pos, look, &geo) {
                if g.lip_y - pos[1] >= pk::PARKOUR_HANG_LOW
                    && pk::catch_clear(c, pos, &g, CAPSULE_HEIGHT)
                {
                    mv = Some(pk::plan_catch(pos, &g));
                }
            }
        }
        if mv.is_none() && air && fwd && !tap_only && self.pk_grab(c, look) {
            return true;
        }
        if mv.is_none() && !air && fwd && self.is_running && !self.crouching && self.pk_at_pace() {
            let run = pk::sense_wall_run(
                c,
                pos,
                look,
                pk::wall_run_height(skill, inputs.jumping),
                geo.high + pk::PARKOUR_AIR_REACH,
                &geo,
            );
            if let Some(r) = run {
                mv = Some(pk::plan_wall_run(pos, &r));
            } else if self.pk_may_leap()
                && pk::sense_drop(c, pos, look, CAPSULE_RADIUS, pk::PARKOUR_RUNLEAP_EDGE)
            {
                let (along, up) = self.pk_run_leap_speeds(Some(look));
                self.pk_launch(look, along, up);
                return false;
            }
        }
        let Some(mv) = mv else {
            if ledge.is_ok() && air {
                self.pk.quiet = pk::PARKOUR_QUIET_STEPS;
            }
            return false;
        };
        let refusal = if mv.kind == MoveKind::Vault {
            None
        } else {
            self.deps_refusal()
        };
        if let Some(line) = refusal {
            if !self.pk.said {
                self.deps_say(&line);
                self.pk.said = true;
            }
            if air {
                self.pk.quiet = pk::PARKOUR_QUIET_STEPS;
            }
            return false;
        }
        self.parkour_begin(c, mv);
        self.parkour_advance(c, dt, false);
        true
    }

    /// A carried hold taken again: the hand-hold at the lip it held, or the wall it climbed.
    fn pk_retake(&mut self, c: &Collider, r: Restore) {
        if r.mode == WallMode::Hang {
            if let Some(above) = r.lip_above {
                let g = pk::sense_grip(
                    c,
                    self.pk_face_of(r.normal),
                    r.normal,
                    self.pos[1] as f64 + above,
                    &self.pk_geo(0.0, 0.0, false),
                    true,
                    true,
                );
                if let Some(g) = g {
                    self.wall_begin(c, WallMode::Hang, g.normal, Some(g.lip_y), g.key);
                    self.pk_hang_at(c, &g);
                }
                return;
            }
        }
        let Some(w) = pk::wall_contact(
            c,
            self.p(),
            neg(r.normal),
            self.height(),
            CAPSULE_RADIUS,
            pk::PARKOUR_WALL_REACH,
        ) else {
            return;
        };
        self.wall_begin(c, WallMode::Climb, w.normal, None, w.key);
        self.wall().seek = true;
    }

    /// The ledge sensor's opts for this body.
    fn pk_geo(&self, low: f64, high: f64, footing: bool) -> Opts {
        Opts {
            low,
            high,
            radius: CAPSULE_RADIUS,
            stand: CAPSULE_HEIGHT,
            crouch: CROUCH_HEIGHT,
            height: self.height(),
            footing,
        }
    }

    /// Onto the top (a mantle), over a thin one (the clamber), or over a crest.
    fn pk_onto(&self, c: &Collider, l: &pk::Ledge, geo: &Opts, skill: f64) -> Option<Move> {
        let pos = self.p();
        if l.mantle.is_some() {
            return pk::plan_mantle(pos, l, skill);
        }
        let over = pk::sense_over(c, pos, l, geo, pk::PARKOUR_OVER_DROP).or_else(|| {
            if l.crest {
                pk::sense_over(
                    c,
                    pos,
                    l,
                    geo,
                    pk::PARKOUR_HANG_DROP + pk::PARKOUR_VAULT_CLEAR,
                )
            } else {
                None
            }
        });
        if let Some(o) = over {
            return Some(pk::plan_clamber(pos, l, &o, skill));
        }
        let oh = if l.crest {
            pk::sense_over_hang(c, pos, l, geo)
        } else {
            None
        };
        oh.map(|oh| pk::plan_over_hang(pos, l, &oh, skill))
    }

    /// The catch into a hang under the lip.
    fn pk_catch(&self, c: &Collider, l: &pk::Ledge) -> Option<Move> {
        if self.crouching {
            return None;
        }
        let pos = self.p();
        let g = pk::sense_grip(
            c,
            l.face,
            l.normal,
            l.lip_y,
            &self.pk_geo(0.0, 0.0, false),
            true,
            true,
        )?;
        if !pk::catch_clear(c, pos, &g, CAPSULE_HEIGHT) {
            return None;
        }
        Some(pk::plan_catch(pos, &g))
    }

    /// Forward and Jump held in the air at a wall with no lip: the hands take the wall.
    fn pk_grab(&mut self, c: &Collider, look: [f64; 3]) -> bool {
        if self.crouching {
            return false;
        }
        let Some(w) = pk::wall_contact(
            c,
            self.p(),
            look,
            self.height(),
            CAPSULE_RADIUS,
            pk::PARKOUR_CONTACT,
        ) else {
            return false;
        };
        if let Some(line) = self.deps_refusal() {
            if !self.pk.said {
                self.deps_say(&line);
                self.pk.said = true;
            }
            self.pk.quiet = pk::PARKOUR_QUIET_STEPS;
            return false;
        }
        self.pk.jump_latch = true;
        self.pk.parkoured.push("catch");
        self.wall_begin(c, WallMode::Climb, w.normal, None, w.key);
        true
    }

    /// Crouch walked to an edge lowers the body over it into a hang from its lip.
    fn pk_lower_start(&mut self, c: &Collider, dt: f64, input: &Input, yaw: f64) -> bool {
        let f = or0(input.forward);
        let st = or0(input.strafe);
        if !self.grounded
            || !(self.crouching || self.height_action == Some(HeightAction::Crouch))
            || self.swimming
            || self.pk.grip < pk::PARKOUR_GRIP_MIN
            || (f == 0.0 && st == 0.0)
        {
            self.pk.edge_said = false;
            return false;
        }
        let (s, co) = (sin(yaw), cos(yaw));
        let dx = s * f + co * st;
        let dz = co * f - s * st;
        let l = hypot2(dx, dz);
        let geo = self.pk_geo(0.0, 0.0, false);
        let Some(grip) = pk::sense_edge(c, self.p(), [dx / l, 0.0, dz / l], &geo) else {
            self.pk.edge_said = false;
            return false;
        };
        if let Some(line) = self.deps_refusal() {
            if !self.pk.edge_said {
                self.deps_say(&line);
                self.pk.edge_said = true;
            }
            self.move_forward = 0.0;
            self.move_strafe = 0.0;
            self.move_speed = 0.0;
            self.standing = true;
            self.moving_less_than_half_speed = true;
            return true;
        }
        let skill = pk::parkour_skill(&self.deps_inputs());
        let mv = pk::plan_lower(self.p(), &grip, skill);
        self.parkour_begin(c, mv);
        self.parkour_advance(c, dt, false);
        true
    }

    /// Forward held against a wall, still, for the skill's start time starts a free climb.
    fn free_start(&mut self, c: &Collider, dt: f64, input: &Input, yaw: f64) -> bool {
        if !(input.forward > 0.0) || !(self.grounded || self.swimming) {
            self.pk.fc_start = None;
            return false;
        }
        if self.parkour.as_mut().is_some_and(|d| d.hold()) {
            self.pk.fc_start = None;
            return false;
        }
        let pos = self.p();
        let fresh = match self.pk.fc_start {
            None => true,
            Some(s) => hypot2(pos[0] - s.x, pos[2] - s.z) >= START_CLIMB_HORIZONTAL_TOLERANCE,
        };
        if fresh {
            self.pk.fc_start = Some(FcStart {
                x: pos[0],
                z: pos[2],
                t: 0.0,
            });
            return false;
        }
        let t = {
            let s = self.pk.fc_start.as_mut().expect("started");
            s.t += dt;
            s.t
        };
        let skill = pk::parkour_skill(&self.deps_inputs());
        if t < pk::free_start_seconds(skill) || self.pk.grip < pk::PARKOUR_GRIP_MIN {
            return false;
        }
        let Some(w) = pk::wall_contact(
            c,
            pos,
            [sin(yaw), 0.0, cos(yaw)],
            self.height(),
            CAPSULE_RADIUS,
            pk::PARKOUR_CONTACT,
        ) else {
            return false;
        };
        let blocked = if self.crouching {
            !pk::capsule_fits(c, pos, CAPSULE_HEIGHT)
        } else {
            !pk::bands_clear(c, pos, self.height())
        };
        if blocked {
            return false;
        }
        if let Some(line) = self.deps_refusal() {
            self.deps_say(&line);
            if let Some(s) = self.pk.fc_start.as_mut() {
                s.t = f64::NEG_INFINITY;
            }
            return false;
        }
        self.wall_begin(c, WallMode::Climb, w.normal, None, w.key);
        if input.jump {
            self.pk.jump_latch = true;
        }
        true
    }

    /// The body takes the wall: hanging from a lip at `lip_y`, or free-climbing a face.
    fn wall_begin(
        &mut self,
        c: &Collider,
        mode: WallMode,
        normal: [f64; 3],
        lip_y: Option<f64>,
        key: Option<usize>,
    ) {
        if self.client.sunk {
            self.begin_unsink();
            self.client.toggle_sink = false;
        }
        self.pk.wall = Some(WallHold {
            mode,
            normal: [normal[0], 0.0, normal[2]],
            lip_y,
            key,
            warned: false,
            up_refused: false,
            look: self.pk.look_now,
            corner_refused: 0.0,
            past: None,
            seek: false,
            down: false,
            gap: None,
            stuck: false,
            sidestep: None,
            corner: None,
            carrier: key.and_then(|k| c.bucket_pose(k)),
        });
        self.client.tech_flight = false;
        self.pk.side = None;
        self.pk.wall_tally = 0.0;
        self.pk.fc_start = None;
        self.pk.off_edge = None;
        if let Some(cl) = self.climb.as_mut() {
            cl.hold();
        }
        self.pk_hold();
        self.pk_emit_hold(mode, normal);
    }

    /// The hands take a hold: a 'hold' event.
    fn pk_emit_hold(&mut self, mode: WallMode, normal: [f64; 3]) {
        let mut e = ClimbEvent::of(EventType::Hold);
        e.mode = Some(hold_mode(mode));
        e.normal = Some([normal[0], 0.0, normal[2]]);
        self.pk.events.push(e);
    }

    /// motor.js _pkMoveEvent: a move begins.
    fn pk_move_event(&mut self, speed: f64) {
        let Some(m) = self.pk.mv.as_ref() else {
            return;
        };
        let p = &m.path;
        let mut e = ClimbEvent::of(EventType::Move);
        e.kind = Some(climb_kind(m.kind));
        e.dur = Some(m.dur);
        e.rise = Some(p.to[1] - p.from[1]);
        e.split = Some(p.split);
        e.speed = Some(speed);
        e.turn = Some(m.turn);
        e.way = Some([p.to[0] - p.from[0], p.to[2] - p.from[2]]);
        e.normal = m.hang.map(|h| h.normal).or(m.wall);
        self.pk.events.push(e);
    }

    /// A hold on what moves rides it: the body carried, the wall turned, the lip risen with the body.
    fn pk_carry_hold(&mut self, c: &Collider) {
        let Some(w) = self.pk.wall.as_mut() else {
            return;
        };
        let (Some(was), Some(now)) = (w.carrier, w.key.and_then(|k| c.bucket_pose(k))) else {
            return;
        };
        let p0 = [self.pos[0] as f64, self.pos[1] as f64, self.pos[2] as f64];
        let mut p = p0;
        pk::carry_point(&mut p, &was, &now, false);
        // the feet are a Float32Array: each write rounds, and the lip rises by the rounded rise
        self.pos = [p[0] as f32, p[1] as f32, p[2] as f32];
        pk::carry_lip(
            &mut w.normal,
            w.lip_y.as_mut(),
            self.pos[1] as f64 - p0[1],
            &was,
            &now,
        );
        w.carrier = Some(now);
        for i in 0..3 {
            self.pk.climb_carried[i] += self.pos[i] as f64 - p0[i];
        }
    }

    /// The body held on the wall: no velocity, no fall, no walk input.
    fn pk_hold(&mut self) {
        self.is_running = false;
        self.vel_y = 0.0;
        self.air_vel_x = 0.0;
        self.air_vel_z = 0.0;
        self.jumping = false;
        self.falling = false;
        self.fall_start = self.pos[1] as f64;
        self.grounded = false;
        self.ground_key = None;
        self.move_forward = 0.0;
        self.move_strafe = 0.0;
        self.move_speed = 0.0;
    }

    /// The hands let go.
    pub(crate) fn wall_end(&mut self) {
        if let Some(w) = &self.pk.wall {
            let mut e = ClimbEvent::of(EventType::Release);
            e.mode = Some(hold_mode(w.mode));
            e.normal = Some(w.normal);
            self.pk.events.push(e);
        }
        self.pk.wall = None;
        self.pk.arm = None;
        self.pk.drop_req = false;
        self.pk.left_wall = true;
        self.pk.jump_latch = true;
        if let Some(cl) = self.climb.as_mut() {
            cl.stop();
        }
    }

    /// On the wall, one step.
    fn wall_step(&mut self, c: &Collider, dt: f64, input: &Input, yaw: f64) -> bool {
        if let Some(cl) = self.climb.as_mut() {
            cl.was_climbing = true;
        }
        self.pk_carry_hold(c);
        let refusal = self.deps_refusal();
        if refusal.is_some() || self.pk.drop_req {
            if let Some(line) = refusal {
                if !self.pk.said {
                    self.deps_say(&line);
                    self.pk.said = true;
                }
            }
            self.wall_end();
            return false;
        }
        let inputs = self.deps_inputs();
        let skill = pk::parkour_skill(&inputs);
        let n = self.wall().normal;
        let key = sign(or0(input.strafe));
        if key == 0.0 {
            self.pk.side = None;
        } else if self.pk.side.map(|s| s.0) != Some(key) {
            let along = cos(yaw) * -n[2] - sin(yaw) * n[0];
            self.pk.side = Some((key, if along.abs() < 0.2 { 1.0 } else { sign(along) }));
        }
        let side = if key != 0.0 {
            or0(input.strafe) * self.pk.side.map_or(0.0, |s| s.1)
        } else {
            0.0
        };
        let vert = or0(input.forward);
        let rate = if self.wall().mode == WallMode::Climb && side == 0.0 && vert == 0.0 {
            pk::PARKOUR_GRIP_REST
        } else {
            1.0
        };
        self.pk.grip -= (rate * dt) / pk::grip_seconds(skill, inputs.fatigue);
        if self.pk.grip <= 0.0 {
            self.pk.grip = 0.0;
            self.wall_end();
            return false;
        }
        if !self.wall().warned && self.pk.grip <= pk::PARKOUR_GRIP_LOW {
            self.wall().warned = true;
            self.deps_say(pk::PARKOUR_GRIP_LOW_TEXT);
            self.pk.events.push(ClimbEvent::of(EventType::GripLow));
        }
        self.wall_tick(dt);
        let owned = if self.wall().mode == WallMode::Hang {
            let jump = input.jump;
            self.hang_step(c, dt, jump, side, vert, skill, inputs.climbing)
        } else {
            let pressed = input.jump && !self.pk.jump_latch;
            self.free_climb_step(c, dt, side, vert, skill, &inputs, pressed)
        };
        if self.pk.wall.is_some() {
            self.pk_hold();
        }
        self.standing = self.grounded;
        self.moving_less_than_half_speed = if self.grounded {
            true
        } else {
            self.half_speed_base() / 2.0 >= self.speed
        };
        owned
    }

    /// The Climbing tally at the classic climb's continue cadence.
    fn wall_tick(&mut self, dt: f64) {
        self.pk.wall_tally += dt;
        if self.pk.wall_tally
            > SYSTEM_TIMER_UPDATES_DIVISOR * CONTINUE_CLIMBING_SKILL_CHECK_FREQUENCY
        {
            self.pk.wall_tally = 0.0;
            if let Some(d) = self.parkour.as_mut() {
                d.tally();
            }
        }
    }

    /// The face a ray met, if it is another face the shimmy turns to; its level normal.
    fn pk_turned(hit: &pk::Hit, n: [f64; 3], t: [f64; 3], sign: f64) -> Option<[f64; 3]> {
        if !hit.dist.is_finite() {
            return None;
        }
        let hn = hit.normal?;
        let l = hypot2(hn[0], hn[2]);
        if l < 1e-4 {
            return None;
        }
        let n2 = [hn[0] / l, 0.0, hn[2] / l];
        if n2[0] * n[0] + n2[2] * n[2] >= pk::face_follow() {
            return None;
        }
        (sign * (n2[0] * t[0] + n2[2] * t[2]) > 0.0).then_some(n2)
    }

    /// The face point a body hanging off it stands off.
    fn pk_face_of(&self, n: [f64; 3]) -> [f64; 3] {
        let back = CAPSULE_RADIUS + pk::PARKOUR_HANG_GAP;
        [
            self.pos[0] as f64 - n[0] * back,
            0.0,
            self.pos[2] as f64 - n[2] * back,
        ]
    }

    /// The body hangs from this grip.
    fn pk_hang_at(&mut self, c: &Collider, g: &Grip) {
        self.set_p(g.feet);
        let w = self.wall();
        w.normal = g.normal;
        w.lip_y = Some(g.lip_y);
        if g.key != w.key {
            w.key = g.key;
            w.carrier = g.key.and_then(|k| c.bucket_pose(k));
        }
    }

    /// The hang, one step: climb up, down, leap or shimmy.
    #[allow(clippy::too_many_arguments)]
    fn hang_step(
        &mut self,
        c: &Collider,
        dt: f64,
        jump_held: bool,
        side: f64,
        vert: f64,
        skill: f64,
        live: f64,
    ) -> bool {
        let geo = self.pk_geo(0.0, 0.0, false);
        let (n, lip) = {
            let w = self.wall();
            (w.normal, w.lip_y.unwrap_or(f64::NAN))
        };
        let Some(hold) = pk::sense_grip(c, self.pk_face_of(n), n, lip, &geo, true, true) else {
            self.wall_end();
            return false;
        };
        let jump = jump_held && !self.pk.jump_latch;
        if jump && (vert < 0.0 || side != 0.0) {
            self.pk.jump_latch = true;
            let way = if vert < 0.0 {
                None
            } else {
                Some(LeapWay::Side)
            };
            let _ =
                self.pk_leap_from(c, dt, way, sign(side)) || self.pk_leap_from(c, dt, None, 0.0);
            return true;
        }
        if vert <= 0.0 {
            self.wall().up_refused = false;
        }
        if jump || (vert > 0.0 && !self.wall().up_refused) {
            if jump {
                self.pk.jump_latch = true;
            }
            let pos = self.p();
            let ledge = pk::sense_ledge(
                c,
                pos,
                neg(n),
                &self.pk_geo(
                    pk::PARKOUR_HANG_DROP - 0.3,
                    pk::PARKOUR_HANG_DROP + 0.2,
                    false,
                ),
            );
            let mut mv = match &ledge {
                Ok(l) => self.pk_onto(c, l, &geo, skill),
                Err(_) => None,
            };
            if mv.is_none() && hold.eave {
                let el = pk::sense_eave_ledge(c, pos, &hold, &geo);
                if el.mantle.is_some() {
                    mv = pk::plan_mantle(pos, &el, skill);
                }
            }
            if let Some(m) = mv {
                self.wall_end();
                self.parkour_begin(c, m);
                self.parkour_advance(c, dt, false);
                return true;
            }
            if jump && self.pk_leap_from(c, dt, Some(LeapWay::Up), 0.0) {
                return true;
            }
            if vert > 0.0 && self.pk_wall_above(c) {
                let w = self.wall();
                w.mode = WallMode::Climb;
                w.past = w.lip_y;
                w.lip_y = None;
                w.seek = true;
                return true;
            }
            if jump && self.pk_leap_from(c, dt, None, 0.0) {
                return true;
            }
            self.wall().up_refused = vert > 0.0;
        } else if vert < 0.0 {
            let w = self.wall();
            w.mode = WallMode::Climb;
            w.lip_y = None;
            w.seek = true;
            return true;
        }
        if side == 0.0 {
            self.wall().corner_refused = 0.0;
        } else if self.pk_shimmy(c, dt, side, skill, &geo, live) && self.pk.wall.is_some() {
            self.wall().up_refused = false;
        }
        true
    }

    /// Does the wall go on up over the hang's lip, for the free climb to take on up past it?
    fn pk_wall_above(&mut self, c: &Collider) -> bool {
        let (n, lip) = {
            let w = self.wall();
            (w.normal, w.lip_y.unwrap_or(0.0))
        };
        let at = [
            self.pos[0] as f64,
            lip + pk::PARKOUR_LIP_FOLLOW,
            self.pos[2] as f64,
        ];
        pk::wall_contact(
            c,
            at,
            neg(n),
            CAPSULE_HEIGHT,
            CAPSULE_RADIUS,
            pk::PARKOUR_WALL_REACH,
        )
        .is_some()
    }

    /// The hold the hands have, as the leap's sensor reads it.
    fn pk_held(&mut self) -> pk::Held {
        let w = *self.wall();
        let face = self.pk_face_of(w.normal);
        let lip_y = match (w.mode, w.lip_y) {
            (WallMode::Hang, Some(y)) => y,
            _ => self.pos[1] as f64 + pk::PARKOUR_HANG_DROP,
        };
        pk::Held {
            face: [face[0], lip_y, face[2]],
            normal: w.normal,
            lip_y,
            feet: self.p(),
        }
    }

    /// A leap from the hold: `way` None ejects off the wall; up or along it, to a hand-hold in reach.
    fn pk_leap_from(&mut self, c: &Collider, dt: f64, way: Option<LeapWay>, side: f64) -> bool {
        if self.pk.grip < pk::PARKOUR_GRIP_MIN + pk::PARKOUR_LEAP_GRIP {
            return false;
        }
        let j = pk::jumping_skill(&self.deps_inputs());
        let Some(way) = way else {
            return self.pk_eject(j);
        };
        let reach = if way == LeapWay::Up {
            pk::leap_up_reach(j)
        } else {
            pk::leap_side_reach(j)
        };
        let held = self.pk_held();
        let geo = self.pk_geo(0.0, 0.0, false);
        let Some(g) = pk::sense_leap_hold(c, self.p(), &held, way, reach, &geo, side) else {
            return false;
        };
        self.pk.grip -= pk::PARKOUR_LEAP_GRIP;
        let mv = pk::plan_leap(self.p(), &g, j);
        self.parkour_begin(c, mv);
        self.parkour_advance(c, dt, true);
        true
    }

    /// The running leap's launch for the deps' Jumping, never short of the plain jump.
    fn pk_run_leap_speeds(&mut self, dir: Option<[f64; 3]>) -> (f64, f64) {
        let (along, up) = pk::run_leap_launch(pk::jumping_skill(&self.deps_inputs()), GRAVITY);
        let run = dir.map_or(0.0, |d| self.air_vel_x * d[0] + self.air_vel_z * d[2]);
        let boost = self
            .stats
            .jump
            .filter(|j| *j != 0.0 && !j.is_nan())
            .unwrap_or(1.0);
        (
            max(along, run + JUMP_SPEED * JUMP_FWD_BOOST),
            max(up, JUMP_SPEED * boost),
        )
    }

    /// Running at pace: the way the body really went last step.
    fn pk_at_pace(&self) -> bool {
        self.pk.pace > 1e-3 && self.pk.pace >= pk::PARKOUR_RUN_SHARE * self.speed - 1e-6
    }

    /// A leap where the plain jump would go, and where the deps allow one.
    fn pk_may_leap(&mut self) -> bool {
        !self.client.slow_falling
            && !self.client.on_exterior_water
            && self.parkour.as_mut().is_none_or(|d| d.leap())
    }

    /// The eject: off the wall along its normal and up.
    fn pk_eject(&mut self, jumping: f64) -> bool {
        let n = self.wall().normal;
        let (out, up) = pk::eject_launch(jumping);
        self.pk.grip = max(0.0, self.pk.grip - pk::PARKOUR_LEAP_GRIP);
        self.wall_end();
        self.pk_launch([n[0], 0.0, n[2]], out, up);
        self.pk.quiet = pk::PARKOUR_QUIET_STEPS;
        true
    }

    /// A flight launched along `dir` at `along` m/s and `up` m/s, the catch armed for it.
    fn pk_launch(&mut self, dir: [f64; 3], along: f64, up: f64) {
        let mut e = ClimbEvent::of(EventType::Launch);
        e.dir = Some([dir[0], 0.0, dir[2]]);
        e.along = Some(along);
        e.up = Some(up);
        self.pk.events.push(e);
        self.vel_y = up;
        self.air_vel_x = dir[0] * along;
        self.air_vel_z = dir[2] * along;
        self.grounded = false;
        self.grounded_time = 0.0;
        self.ground_key = None;
        self.jumping = true;
        self.falling = false;
        self.fall_start = self.pos[1] as f64;
        self.pk.parkoured.push("leap");
        self.pk.leap = Some([dir[0], 0.0, dir[2]]);
        self.pk.arm = Some(Arm { t: 0.0, air: true });
        self.pk.jump_latch = false;
        self.pk.off_edge = None;
    }

    /// The shimmy along the lip; answers whether the body moved (or a corner began).
    fn pk_shimmy(
        &mut self,
        c: &Collider,
        dt: f64,
        side: f64,
        skill: f64,
        geo: &Opts,
        live: f64,
    ) -> bool {
        let w = *self.wall();
        let n = w.normal;
        let lip = w.lip_y.unwrap_or(f64::NAN);
        let s = sign(side);
        if w.corner_refused == s {
            return false;
        }
        let tx = -n[2] * s;
        let tz = n[0] * s;
        let d = pk::shimmy_speed(skill, live) * dt * min(1.0, side.abs());
        let face = self.pk_face_of(n);
        let reach = d + pk::PARKOUR_HAND_SPAN;
        let at = pk::sense_grip(
            c,
            [face[0] + tx * d, 0.0, face[2] + tz * d],
            n,
            lip,
            geo,
            true,
            true,
        );
        let mut lead = at;
        for _ in 0..2 {
            let Some(l) = lead else { break };
            let ln = l.normal;
            let h = pk::PARKOUR_HAND_SPAN / 2.0;
            lead = pk::sense_grip(
                c,
                [l.face[0] - ln[2] * s * h, 0.0, l.face[2] + ln[0] * s * h],
                ln,
                l.lip_y,
                geo,
                false,
                true,
            );
        }
        if lead.is_some() {
            if let Some(g) = at {
                self.pk_hang_at(c, &g);
                self.wall().corner_refused = 0.0;
                return true;
            }
        }
        let Some(mv) = self.pk_corner(c, s, reach, skill, geo, live) else {
            self.wall().corner_refused = s;
            return false;
        };
        self.parkour_begin(c, mv);
        true
    }

    /// A corner the shimmy turns: an inner one across the lip, or an outer one round the face's end.
    fn pk_corner(
        &mut self,
        c: &Collider,
        s: f64,
        reach: f64,
        skill: f64,
        geo: &Opts,
        live: f64,
    ) -> Option<Move> {
        let w = *self.wall();
        let n = w.normal;
        let lip = w.lip_y.unwrap_or(f64::NAN);
        let t = [-n[2] * s, 0.0, n[0] * s];
        let back = CAPSULE_RADIUS + pk::PARKOUR_HANG_GAP;
        let y = lip - 0.3;
        let face = self.pk_face_of(n);
        let pos = self.p();
        let (ah, an) = c.raycast_normal(
            [pos[0], y, pos[2]],
            t,
            back + pk::PARKOUR_HAND_SPAN + back / TAN_ACOS_FACE_FOLLOW,
            false,
        );
        let ahead = pk::Hit {
            dist: ah.dist,
            normal: an,
            key: ah.bucket,
        };
        let across = Self::pk_turned(&ahead, n, t, -1.0);
        let apex = match across {
            Some(a) => {
                ahead.dist - (back * (a[0] * n[0] + a[2] * n[2])) / -(a[0] * t[0] + a[2] * t[2])
            }
            None => f64::INFINITY,
        };
        let (grip, mid);
        if across.is_some() && apex <= back + pk::PARKOUR_HAND_SPAN {
            let n2 = across.unwrap_or_default();
            let hx = pos[0] + t[0] * ahead.dist;
            let hz = pos[2] + t[2] * ahead.dist;
            grip = pk::sense_grip(
                c,
                [
                    hx + n[0] * pk::PARKOUR_CORNER_OFF,
                    0.0,
                    hz + n[2] * pk::PARKOUR_CORNER_OFF,
                ],
                n2,
                lip,
                geo,
                true,
                true,
            );
            mid = grip.map(|g| {
                [
                    (pos[0] + g.feet[0]) / 2.0,
                    (pos[1] + g.feet[1]) / 2.0,
                    (pos[2] + g.feet[2]) / 2.0,
                ]
            });
        } else {
            let (mut a, mut b) = (0.0, reach);
            for _ in 0..5 {
                let m = (a + b) / 2.0;
                if pk::sense_grip(
                    c,
                    [face[0] + t[0] * m, 0.0, face[2] + t[2] * m],
                    n,
                    lip,
                    geo,
                    false,
                    true,
                )
                .is_some()
                {
                    a = m;
                } else {
                    b = m;
                }
            }
            let cc = (a + b) / 2.0;
            let ex = face[0] + t[0] * cc;
            let ez = face[2] + t[2] * cc;
            let px = ex + t[0] * pk::PARKOUR_CORNER_PROBE + n[0] * back;
            let pz = ez + t[2] * pk::PARKOUR_CORNER_PROBE + n[2] * back;
            let (oh, on) =
                c.raycast_normal([px, y, pz], neg(n), back + pk::PARKOUR_HAND_SPAN, false);
            let other = pk::Hit {
                dist: oh.dist,
                normal: on,
                key: oh.bucket,
            };
            let n2 = Self::pk_turned(&other, n, t, 1.0).unwrap_or(t);
            let along = n2[0] * n[0] + n2[2] * n[2];
            let out = n2[0] * t[0] + n2[2] * t[2];
            let dx = t[0] * along - n[0] * out;
            let dz = t[2] * along - n[2] * out;
            grip = pk::sense_grip(
                c,
                [
                    ex + dx * pk::PARKOUR_CORNER_IN,
                    0.0,
                    ez + dz * pk::PARKOUR_CORNER_IN,
                ],
                n2,
                lip,
                geo,
                true,
                true,
            );
            let bx = n[0] + n2[0];
            let bz = n[2] + n2[2];
            let bl = hypot2(bx, bz);
            let bl = if bl == 0.0 || bl.is_nan() { 1.0 } else { bl };
            let r = back + pk::PARKOUR_CORNER_CLEAR;
            mid = grip.map(|g| {
                [
                    ex + (bx / bl) * r,
                    (pos[1] + g.feet[1]) / 2.0,
                    ez + (bz / bl) * r,
                ]
            });
        }
        let (g, mid) = (grip?, mid?);
        let mut mv = pk::plan_corner(pos, mid, &g, skill, live);
        mv.turn = atan2(
            n[2] * g.normal[0] - n[0] * g.normal[2],
            n[0] * g.normal[0] + n[2] * g.normal[2],
        );
        pk::move_clear(c, &mv, CAPSULE_HEIGHT).then_some(mv)
    }

    /// The free climb, one step.
    #[allow(clippy::too_many_arguments)]
    fn free_climb_step(
        &mut self,
        c: &Collider,
        dt: f64,
        side: f64,
        vert: f64,
        skill: f64,
        inputs: &ParkourInputs,
        jump_pressed: bool,
    ) -> bool {
        self.wall().down = vert < 0.0;
        let height = self.height();
        let w = *self.wall();
        let reach = if w.seek || w.past.is_some() || w.down {
            pk::PARKOUR_WALL_REACH
        } else {
            pk::PARKOUR_CONTACT
        };
        let Some(ct) = pk::wall_contact(c, self.p(), neg(w.normal), height, CAPSULE_RADIUS, reach)
        else {
            self.wall_end();
            return false;
        };
        if w.seek && ct.dist <= CAPSULE_RADIUS + pk::PARKOUR_CONTACT {
            self.wall().seek = false;
        }
        if vert <= 0.0 && self.ground_near(c) {
            self.wall_end();
            return false;
        }
        let into = neg(w.normal);
        let turns_to = if ct.normal[0] * w.normal[0] + ct.normal[2] * w.normal[2]
            < pk::PARKOUR_TURN_HOLDS
            && pk::wall_contact(c, self.p(), neg(ct.normal), height, CAPSULE_RADIUS, reach)
                .is_none()
        {
            None
        } else {
            Some(ct.normal)
        };
        {
            let w = self.wall();
            w.normal = turns_to.unwrap_or(w.normal);
            w.gap = Some(ct.dist - CAPSULE_RADIUS);
            if ct.key != w.key {
                w.key = ct.key;
                w.carrier = ct.key.and_then(|k| c.bucket_pose(k));
            }
        }
        if jump_pressed {
            self.pk.jump_latch = true;
            if vert >= 0.0 && side == 0.0 && self.fc_top_out(c, dt, skill, inputs, into, true) {
                return true;
            }
            let way = if vert < 0.0 {
                None
            } else if side != 0.0 {
                Some(LeapWay::Side)
            } else {
                Some(LeapWay::Up)
            };
            if self.pk_leap_from(c, dt, way, sign(side)) {
                return true;
            }
            if vert >= 0.0 && self.pk_leap_from(c, dt, None, 0.0) {
                return true;
            }
        }
        if vert > 0.0 {
            if self.fc_top_out(c, dt, skill, inputs, into, false) {
                return true;
            }
            if self.wall().corner.is_none() {
                let look = self.wall().look;
                let s = Self::fc_corner_side(into, look);
                self.wall().corner = Some(s);
            }
            let corner = self.wall().corner.unwrap_or(0.0);
            if let Some(turned) = self.fc_corner_wall(c, into, corner) {
                if self.fc_top_out(c, dt, skill, inputs, turned, false) {
                    return true;
                }
            }
            let pos = self.p();
            let face = [pos[0] + into[0] * ct.dist, 0.0, pos[2] + into[2] * ct.dist];
            let g0 = pk::sense_grip(
                c,
                face,
                ct.normal,
                pos[1] + pk::PARKOUR_HANG_DROP,
                &self.pk_geo(0.0, 0.0, false),
                true,
                true,
            );
            let past = self.wall().past;
            let g = match (g0, past) {
                (Some(g), Some(p)) if g.lip_y <= p + pk::PARKOUR_LIP_FOLLOW => None,
                _ => g0,
            };
            let level = g.is_some_and(|g| g.lip_y - pos[1] <= pk::PARKOUR_HANG_DROP + 0.04);
            if let Some(g) = g {
                if level && !g.eave {
                    let w = self.wall();
                    w.mode = WallMode::Hang;
                    w.up_refused = false;
                    self.pk_hang_at(c, &g);
                    return self.hang_step(c, dt, false, 0.0, vert, skill, 0.0);
                }
                if (self.wall().stuck || (level && g.eave))
                    && pk::catch_clear(c, pos, &g, CAPSULE_HEIGHT)
                {
                    let mut mv = pk::plan_catch(pos, &g);
                    mv.kind = MoveKind::Reach;
                    mv.bill = false;
                    self.parkour_begin(c, mv);
                    return true;
                }
            }
        }
        self.wall().stuck = false;
        let pos1 = self.pos[1] as f64;
        {
            let w = self.wall();
            if vert < 0.0 || w.past.is_some_and(|p| pos1 >= p + pk::PARKOUR_UP_GAP) {
                w.past = None;
            }
        }
        if side == 0.0 && vert == 0.0 {
            return true;
        }
        let v = pk::free_climb_speed(self.speed, skill, inputs.enhanced, inputs.climbing)
            * (if side != 0.0 && vert != 0.0 {
                DIAGONAL_FACTOR
            } else {
                1.0
            });
        let n = ct.normal;
        let was = self.p();
        self.fc_move(c, was, side, vert, v, n, dt, None);
        for out in pk::PARKOUR_LEAN {
            if !self.fc_held(c, n) {
                self.fc_move(c, was, side, vert, v, n, dt, Some(out));
            }
        }
        if !self.fc_held(c, n) && side != 0.0 && vert != 0.0 {
            self.fc_move(c, was, 0.0, vert, v, n, dt, None);
        }
        if !self.fc_held(c, n) && vert > 0.0 && !self.wall().seek && self.wall().past.is_none() {
            self.fc_move(c, was, 0.0, vert, v, n, dt, None);
            let s = if self.pos[1] as f64 - was[1] > 1e-4 && pk::bands_clear(c, self.p(), height) {
                pk::wall_contact(
                    c,
                    self.p(),
                    neg(n),
                    height,
                    CAPSULE_RADIUS,
                    pk::PARKOUR_WALL_REACH,
                )
            } else {
                None
            };
            if s.is_some_and(|s| s.normal[0] * n[0] + s.normal[2] * n[2] >= pk::face_follow()) {
                let top = self.fc_face_top(c, was, into);
                let w = self.wall();
                w.past = Some(top);
                w.seek = true;
                self.fc_move(c, was, 0.0, vert, v, n, dt, None);
            }
        }
        if !self.fc_held(c, n) {
            self.set_p(was);
        }
        let pos1 = self.pos[1] as f64;
        let w = self.wall();
        w.stuck = vert > 0.0 && pos1 - was[1] < 1e-4;
        if vert <= 0.0
            || side != 0.0
            || w.sidestep
                .is_some_and(|st| pos1 - st.y0 >= pk::PARKOUR_SIDESTEP_CLEAR)
        {
            w.sidestep = None;
        }
        if side == 0.0 && vert > 0.0 && (w.stuck || w.sidestep.is_some_and(|st| st.gone < st.want))
        {
            self.fc_sidestep(c, v, n, dt);
        }
        true
    }

    /// Stuck going straight up: the hands move along the wall to the nearest place the body rises again.
    fn fc_sidestep(&mut self, c: &Collider, v: f64, n: [f64; 3], dt: f64) -> bool {
        let t = [-n[2], 0.0, n[0]];
        let from = self.p();
        let into = neg(n);
        let height = self.height();
        let rises = |s: f64| {
            let q = [
                from[0] + t[0] * s,
                from[1] + pk::PARKOUR_SIDESTEP_RISE,
                from[2] + t[2] * s,
            ];
            pk::capsule_fits(c, q, height)
                && pk::wall_contact(c, q, into, height, CAPSULE_RADIUS, pk::PARKOUR_CONTACT)
                    .is_some()
        };
        let search = |dirs: &[f64], room: f64| -> Option<(f64, f64)> {
            let mut k = 1.0;
            while k * pk::PARKOUR_SIDESTEP_PROBE <= room + 1e-9 {
                for &s in dirs {
                    if rises(s * k * pk::PARKOUR_SIDESTEP_PROBE) {
                        return Some((s, k));
                    }
                }
                k += 1.0;
            }
            None
        };
        if self.wall().sidestep.is_none() {
            let f = search(&[1.0, -1.0], pk::PARKOUR_SIDESTEP_MAX);
            self.wall().sidestep = Some(match f {
                Some((s, k)) => Sidestep {
                    dir: s,
                    want: k * pk::PARKOUR_SIDESTEP_PROBE,
                    gone: 0.0,
                    y0: from[1],
                },
                None => Sidestep {
                    dir: 0.0,
                    want: 0.0,
                    gone: 0.0,
                    y0: from[1],
                },
            });
            if f.is_none() {
                return false;
            }
        }
        let mut st = self.wall().sidestep.unwrap_or(Sidestep {
            dir: 0.0,
            want: 0.0,
            gone: 0.0,
            y0: 0.0,
        });
        if st.gone >= st.want {
            if st.dir == 0.0 || st.gone >= pk::PARKOUR_SIDESTEP_MAX {
                return false;
            }
            match search(&[st.dir], pk::PARKOUR_SIDESTEP_MAX - st.gone) {
                None => {
                    st.gone = pk::PARKOUR_SIDESTEP_MAX;
                    st.want = pk::PARKOUR_SIDESTEP_MAX;
                    self.wall().sidestep = Some(st);
                    return false;
                }
                Some((_, k)) => st.want = st.gone + k * pk::PARKOUR_SIDESTEP_PROBE,
            }
            self.wall().sidestep = Some(st);
        }
        let d = v * DIAGONAL_FACTOR;
        self.fc_move(
            c,
            from,
            st.dir,
            0.0,
            min(d, (st.want - st.gone) / dt),
            n,
            dt,
            None,
        );
        let p = self.p();
        let gone = (t[0] * (p[0] - from[0]) + t[2] * (p[2] - from[2])).abs();
        if gone < 1e-4 || !self.fc_held(c, n) {
            self.set_p(from);
            st.gone = pk::PARKOUR_SIDESTEP_MAX;
            st.want = pk::PARKOUR_SIDESTEP_MAX;
            self.wall().sidestep = Some(st);
            return false;
        }
        st.gone += gone;
        self.wall().sidestep = Some(st);
        if self.wall().stuck {
            let along = self.p();
            self.fc_move(c, along, 0.0, 1.0, d, n, dt, None);
            if !self.fc_held(c, n) {
                self.set_p(along);
            }
        }
        true
    }

    /// Which way along the held wall the look was turned by the corner's look or more, else 0.
    fn fc_corner_side(into: [f64; 3], look: Option<[f64; 3]>) -> f64 {
        let Some(look) = look else { return 0.0 };
        let a = look[0] * -into[2] + look[2] * into[0];
        if a.abs() < pk::corner_look() {
            0.0
        } else {
            sign(a)
        }
    }

    /// The way into the corner's other wall on `side`, when a face stands there within the climber's contact.
    fn fc_corner_wall(&self, c: &Collider, into: [f64; 3], side: f64) -> Option<[f64; 3]> {
        if side == 0.0 {
            return None;
        }
        let dir = [-into[2] * side, 0.0, into[0] * side];
        pk::wall_contact(
            c,
            self.p(),
            dir,
            self.height(),
            CAPSULE_RADIUS,
            pk::PARKOUR_CONTACT,
        )
        .map(|_| dir)
    }

    /// The top of the face the hands held, from the feet `at` up.
    fn fc_face_top(&self, c: &Collider, at: [f64; 3], into: [f64; 3]) -> f64 {
        let reach = CAPSULE_RADIUS + pk::PARKOUR_CONTACT;
        let height = self.height();
        let mut h = 0.0;
        while h <= height {
            if !c
                .raycast([at[0], at[1] + h, at[2]], into, reach, false)
                .is_finite()
            {
                return at[1] + h;
            }
            h += pk::PARKOUR_STEP_SCAN;
        }
        at[1] + height
    }

    /// The top-out: a lip come within the hands' reach is climbed onto or over.
    fn fc_top_out(
        &mut self,
        c: &Collider,
        dt: f64,
        skill: f64,
        inputs: &ParkourInputs,
        into: [f64; 3],
        pressed: bool,
    ) -> bool {
        let reach = pk::parkour_reach(skill, inputs.load) + pk::PARKOUR_AIR_REACH;
        let pos = self.p();
        if c.raycast(
            [pos[0], pos[1] + reach, pos[2]],
            into,
            CAPSULE_RADIUS + pk::PARKOUR_WALL_REACH,
            false,
        )
        .is_finite()
        {
            return false;
        }
        if !pressed && self.pk.quiet > 0 {
            self.pk.quiet -= 1;
            return false;
        }
        let geo = self.pk_geo(pk::PARKOUR_AIR_LOW, reach, false);
        let ledge = pk::sense_ledge(c, pos, into, &geo);
        let mv = match &ledge {
            Ok(l) => self.pk_onto(c, l, &geo, skill),
            Err(_) => None,
        };
        if let Some(m) = mv {
            self.wall_end();
            self.parkour_begin(c, m);
            self.parkour_advance(c, dt, false);
            return true;
        }
        if ledge.is_ok() {
            self.pk.quiet = pk::PARKOUR_QUIET_STEPS;
        }
        false
    }

    /// The free climb's move from `was`: pressed into the face, or leaning `out` from it; never stepping.
    #[allow(clippy::too_many_arguments)]
    fn fc_move(
        &mut self,
        c: &Collider,
        was: [f64; 3],
        side: f64,
        vert: f64,
        v: f64,
        n: [f64; 3],
        dt: f64,
        out: Option<f64>,
    ) {
        let (gap, past) = self.pk.wall.map_or((None, None), |w| (w.gap, w.past));
        let press = min(
            self.speed * dt,
            max(0.0, gap.unwrap_or(f64::INFINITY)) + pk::PARKOUR_HUG_PRESS,
        );
        let (nx, nz) = (n[0], n[2]);
        let hug = match out {
            None => {
                if past.is_some() {
                    0.0
                } else {
                    -press
                }
            }
            Some(o) => o,
        };
        self.set_p(was);
        let height = self.height();
        let mut feet = self.pos;
        c.move_feet_with(
            &mut feet,
            [
                -nz * side * v * dt + nx * hug,
                vert * v * dt,
                nx * side * v * dt + nz * hug,
            ],
            height,
            false,
            false,
            true,
            false,
        );
        self.pos = feet;
        let p = self.p();
        let want = side * v * dt;
        let got = -nz * (p[0] - was[0]) + nx * (p[2] - was[2]);
        let keep = if want != 0.0 && !want.is_nan() && sign(got) == sign(want) {
            sign(want) * min(got.abs(), want.abs())
        } else {
            0.0
        };
        if (got - keep).abs() > 1e-6 {
            let fx = p[0] - nz * (keep - got);
            let fz = p[2] + nx * (keep - got);
            if c.penetration_at([fx, p[1], fz], height) < 0.03 {
                self.pos[0] = fx as f32;
                self.pos[2] = fz as f32;
            }
        }
    }

    /// Is the free climber still on the wall, and clear of everything?
    fn fc_held(&self, c: &Collider, n: [f64; 3]) -> bool {
        let Some(w) = self.pk.wall else { return false };
        let reach = if w.seek || w.past.is_some() || w.down {
            pk::PARKOUR_WALL_REACH
        } else {
            pk::PARKOUR_CONTACT
        };
        let height = self.height();
        pk::wall_contact(c, self.p(), neg(n), height, CAPSULE_RADIUS, reach).is_some()
            && pk::bands_clear(c, self.p(), height)
    }

    /// A move begins.
    fn parkour_begin(&mut self, c: &Collider, mut mv: Move) {
        mv.speed = hypot3(self.vel_y, self.air_vel_x, self.air_vel_z);
        let speed = mv.speed;
        mv.carrier = mv.key.and_then(|k| c.bucket_pose(k));
        if self.client.sunk {
            self.begin_unsink();
            self.client.toggle_sink = false;
        }
        self.pk.arm = None;
        self.pk.leap = None;
        self.client.tech_flight = false;
        self.pk.off_edge = None;
        if mv.bill {
            self.pk.parkoured.push(mv.kind.name());
        }
        self.pk.jump_latch = true;
        self.move_forward = 0.0;
        self.move_strafe = 0.0;
        self.move_speed = 0.0;
        if mv.crouch && !self.crouching {
            self.pk.crouch_restore = self.height_action != Some(HeightAction::Crouch);
            self.standing_height_adjustment = 0.0;
            self.crouching = true;
            self.height_action = Some(HeightAction::Crouch);
            self.height_timer = 0.0;
            self.height_timer_max = mv.dur * mv.path.split;
        }
        self.pk.mv = Some(mv);
        self.pk.mv_id += 1;
        self.pk_move_event(speed);
    }

    /// One step of the move in flight.
    fn parkour_advance(&mut self, c: &Collider, dt: f64, spent: bool) {
        let Some(mut m) = self.pk.mv.take() else {
            return;
        };
        if m.hang.is_some() && self.parkour.is_some() && !spent {
            let i = self.deps_inputs();
            self.pk.grip = max(
                0.0,
                self.pk.grip - dt / pk::grip_seconds(pk::parkour_skill(&i), i.fatigue),
            );
        }
        if self.pk.wall.is_some() && !spent {
            self.wall_tick(dt);
        }
        if let Some(was) = m.carrier {
            if let Some(now) = m.key.and_then(|k| c.bucket_pose(k)) {
                pk::carry_move(&mut m, &was, &now);
                m.carrier = Some(now);
            }
        }
        m.t = min(1.0, m.t + dt / m.dur);
        if m.stand && self.crouching && m.t >= m.path.split {
            self.standing_height_adjustment = 0.0;
            self.crouching = false;
            self.height_action = Some(HeightAction::Stand);
            self.height_timer = 0.0;
            self.height_timer_max = m.dur * (1.0 - m.path.split);
        }
        self.set_p(pk::move_point(&m.path, m.t));
        self.vel_y = 0.0;
        self.air_vel_x = 0.0;
        self.air_vel_z = 0.0;
        self.jumping = false;
        self.falling = false;
        self.fall_start = self.pos[1] as f64;
        self.grounded = false;
        self.ground_key = None;
        if m.t >= 1.0 && m.next.is_some() {
            let mut nx = m.next.map(|b| *b);
            if let Some(nx) = nx.as_mut() {
                nx.carrier = nx.key.and_then(|k| c.bucket_pose(k));
            }
            self.pk.mv = nx;
            self.pk.mv_id += 1;
            self.pk_move_event(0.0);
        } else if m.t >= 1.0 {
            if let Some(h) = m.hang {
                if let Some(w) = self.pk.wall.as_mut() {
                    // a corner (or a reach round a cornice) is the same hold going on
                    w.mode = WallMode::Hang;
                    w.normal = [h.normal[0], 0.0, h.normal[2]];
                    w.lip_y = Some(h.lip_y);
                    w.key = m.key;
                    w.carrier = w.key.and_then(|k| c.bucket_pose(k));
                    w.up_refused = false;
                    w.corner_refused = 0.0;
                    let n = w.normal;
                    self.pk_hold();
                    self.pk_emit_hold(WallMode::Hang, n);
                } else {
                    self.wall_begin(c, WallMode::Hang, h.normal, Some(h.lip_y), m.key);
                    if m.kind == MoveKind::Lower {
                        if let Some(w) = self.pk.wall.as_mut() {
                            w.up_refused = true;
                        }
                    }
                }
            } else if let Some(n) = m.wall {
                self.wall_begin(c, WallMode::Climb, n, None, m.key);
            } else if let Some(e) = m.exit {
                self.jumping = true;
                self.vel_y = m.exit_vy;
                self.air_vel_x = e[0];
                self.air_vel_z = e[1];
            } else {
                let height = self.height();
                let mut feet = self.pos;
                let r = c.move_feet(&mut feet, 0.0, -0.05, 0.0, height, true);
                self.pos = feet;
                self.grounded = r.grounded;
                self.ground_key = if r.grounded { r.ground_key } else { None };
            }
        } else {
            self.pk.mv = Some(m);
        }
        self.standing = self.grounded;
        self.moving_less_than_half_speed = if self.grounded {
            true
        } else {
            self.half_speed_base() / 2.0 >= self.speed
        };
    }
}
