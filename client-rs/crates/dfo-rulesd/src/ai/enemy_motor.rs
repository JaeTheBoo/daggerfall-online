//! The classic enemy motor: src/characters/enemy/enemyMotor.js (`EnemyAI` and its exported laws).
//!
//! A foe's senses run on the fixed step, its decisions on the classic update, and its body moves through dfo-motor's
//! real `Collider`. The host's reads (the action doors, the cast and magicka gates, the live Speed, the motor's own
//! die, the water, the cover, the body's vitals, a wagon seat, a leader's feet and trail) come in through
//! [`MotorHost`]; the tactics brain through [`Brain`] (`super::tactics_brain`).
//!
//! CLIENT-DECIDES: the page-hosted foe's whole pursuit (`EnemyAi::update`, src/characters/enemy/enemyMotor.js:1622) - its stealth rolls
//! (`stealth_check`, :912), the illusion re-roll (:685) and the detour's hand (:1179, :1200). The game server would
//! need the foe's step, the level's collider and the hunted seat's senses to run it.

use dfo_motor::collider::{Collider, RayHit};
use dfo_motor::motor::{CAPSULE_HEIGHT, CAPSULE_RADIUS, CLASSIC_TO_UNITY_RATIO, DF_WALK_BASE, FIXED_DT, GRAVITY};

use super::tactics_brain::{Tac, TacIo};
use crate::js::jsmath as m;

/// src/world/meshReader.js `GLOBAL_SCALE`.
pub const GLOBAL_SCALE: f64 = 0.025;
/// src/characters/weaponStates.js `CLASSIC_UPDATE_INTERVAL` (GameManager's classic 16 Hz).
pub const CLASSIC_UPDATE_INTERVAL: f64 = 0.0625;
/// src/player/motor.js `MAX_FRAME_DT`.
pub const MAX_FRAME_DT: f64 = 0.25;
/// src/player/motor.js `FALL_DAMAGE_THRESHOLD`.
pub const FALL_DAMAGE_THRESHOLD: f64 = 5.0;
/// src/player/motor.js `SYSTEM_TIMER_UPDATES_DIVISOR`.
pub const SYSTEM_TIMER_UPDATES_DIVISOR: f64 = 0.0549254;

pub const FOE_MAX_FRAME_DT: f64 = 3.0 * FIXED_DT;
const FOE_KEEPS_FLOOR: bool = true;
const FLEE_AIM: f64 = 10.0;
pub const FOLLOW_STOP: f64 = 3.0;
pub const FOLLOW_SLACK: f64 = 1.5;
pub const FOLLOW_LEASH: f64 = 20.0;
pub const FOLLOW_SIGHT_S: f64 = 0.25;
pub const FOLLOW_SIGHT_TRIES: f64 = 6.0;
pub const FOLLOW_CRUMB_REACH: f64 = 0.8;
pub const FOLLOW_SIGHT_RADIUS: f64 = 0.25;
pub const FOLLOW_SIGHT_DY: f64 = 1.2;
pub const FOLLOW_CRUMB_FAR: f64 = 50.0;
pub const FOLLOW_YAW_GATE_DEG: f64 = 30.0;
pub const FOLLOW_RUN_M: f64 = 8.0;
pub const FOLLOW_RUN_PACE: f64 = 1.6;
pub const GIVE_UP_TICKS: f64 = 200.0;

pub const KNOCKBACK_STORE_CAP: f64 = 40.0;
pub const KNOCKBACK_MOTION_CAP: f64 = 25.0;
pub const KNOCKBACK_HURT_THRESHOLD: f64 = 5.0;
pub const KNOCKBACK_DECAY_PER_CLASSIC: f64 = 5.0;

pub const SIGHT_RADIUS: f64 = 4096.0 * GLOBAL_SCALE;
pub const HEARING_RADIUS: f64 = 25.0;
pub const FIELD_OF_VIEW: f64 = 180.0;
pub const MELEE_DISTANCE: f64 = 2.25;
pub const CLASSIC_MELEE_DISTANCE_VS_AI: f64 = 1.5;
pub const MIN_RANGED_DISTANCE: f64 = 240.0 * GLOBAL_SCALE;
pub const MAX_RANGED_DISTANCE: f64 = 2048.0 * GLOBAL_SCALE;
pub const LAST_HAD_LOS_TICKS: f64 = 200.0;
pub const SEARCH_MULT_MAX: f64 = 10.0;
pub const CLEAR_PATH_DEFAULT_DIST: f64 = 30.0;
pub const CLASSIC_TURN_DEG: f64 = 20.0;
pub const SENSES_INTERVAL_UNITS: f64 = 5.0;
pub const MOVE_YAW_GATE_DEG: f64 = 5.625;
pub const STOP_YAW_GATE_DEG: f64 = 22.5;
pub const EYE_FRAC: f64 = 5.0 / 6.0;
pub const STEALTH_MAX_DISTANCE: f64 = 1024.0 * GLOBAL_SCALE;
pub const STEALTH_TALLY: u8 = 0;
pub const STEALTH_SKIP: u8 = 1;
pub const STEALTH_SEEN: u8 = 2;
pub const OPEN_DOOR_DISTANCE: f64 = 2.0;
/// src/characters/mobile/mobileTypes.js `Slaughterfish`.
pub const MOBILE_SLAUGHTERFISH_ID: i64 = 11;
pub const WATER_HEAD_MARGIN: f64 = 100.0 * GLOBAL_SCALE;
pub const FLYER_FLOOR_CLEARANCE: f64 = 1.0;
pub const FLYER_FLOOR_LIFT: f64 = 0.1;
pub const OBSTACLE_CHECK_DISTANCE: f64 = CAPSULE_RADIUS / std::f64::consts::SQRT_2;
pub const OBSTACLE_CAST_RADIUS: f64 = CAPSULE_RADIUS / 2.0;
pub const OBSTACLE_P1_BELOW_CENTRE: f64 = 0.1388;
pub const DOOR_CROUCHING_HEIGHT: f64 = 1.65;
pub const HEIGHT_CHANGE_SECONDS: f64 = 0.5;
pub const OBSTACLE_SLOPE_P1_BELOW_CENTRE: f64 = 0.25;
pub const OBSTACLE_SLOPE_P2_ABOVE_P1: f64 = 0.75;
pub const FALL_CHECK_AHEAD: f64 = 1.0;
/// dfo-actors' `enemy::spacing` keeps the same number for the spacing's own ledge test.
pub const FALL_CHECK_DROP: f64 = 1.5;
pub const DETOUR_VERTICAL_DODGE: f64 = 0.3;
pub const DETOUR_UNSTUCK_RESET: f64 = 2.0;
pub const DETOUR_CLOCKWISE_TIMER: f64 = 5.0;
pub const DETOUR_SWEEP_STEP_DEG: f64 = 45.0;
pub const DETOUR_SWEEP_MAX_TRIES: u32 = 7;
pub const DETOUR_REACH: f64 = 2.0;
pub const DETOUR_TIMER: f64 = 0.75;
pub const DETOUR_ARRIVAL: f64 = 0.3;
pub const DETOUR_RETRY: f64 = 0.25;
pub const WALK_ARRIVE_M: f64 = 0.35;
/// capsuleCast's default axis samples (src/player/collider.js).
const CAST_SAMPLES: usize = 3;

const DEG: f64 = std::f64::consts::PI / 180.0;

fn kb(v: f64) -> f64 {
    v / (CLASSIC_TO_UNITY_RATIO / 10.0)
}

/// `CLASSIC_SPAWN_XZ_BY_TYPE` and the other band rows, in classic units (scaled where read).
const SPAWN_XZ: [f64; 7] = [1024.0, 384.0, 640.0, 768.0, 768.0, 768.0, 768.0];
const SPAWN_Y_UPPER: [f64; 7] = [128.0, 128.0, 128.0, 384.0, 768.0, 128.0, 256.0];
const SPAWN_Y_LOWER: [f64; 7] = [0.0, 0.0, 0.0, 0.0, -128.0, -768.0, 0.0];
const DESPAWN_XZ: [f64; 7] = [1024.0, 1024.0, 1024.0, 1024.0, 768.0, 768.0, 768.0];
const DESPAWN_Y: [f64; 7] = [384.0, 384.0, 384.0, 384.0, 768.0, 768.0, 768.0];
pub const CLASSIC_SPAWN_DESPAWN_EXTERIOR: f64 = 4096.0 * GLOBAL_SCALE;

/// `foeFrameDt(dt)`: the most game time a foe's body catches up in one frame.
pub fn foe_frame_dt(dt: f64) -> f64 {
    m::min(dt, FOE_MAX_FRAME_DT)
}

/// `enemyMoveSpeed(liveSpeed)`: `(LiveSpeed + dfWalkBase) * GlobalScale`.
pub fn enemy_move_speed(live_speed: f64) -> f64 {
    (live_speed + DF_WALK_BASE) * GLOBAL_SCALE
}

/// JS `x | 0` / `>>`'s ToInt32.
fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc().rem_euclid(4_294_967_296.0);
    (if t >= 2_147_483_648.0 { t - 4_294_967_296.0 } else { t }) as i32
}

/// `stealthChance(distance, liveStealth)`: FormulaHelper.CalculateStealthChance, C# int math.
pub fn stealth_chance(distance: f64, live_stealth: f64) -> f64 {
    f64::from(2 * (to_int32((distance / GLOBAL_SCALE).trunc() * live_stealth) >> 10))
}

/// `stealthMinute(slowMover, met, minute)`: STEALTH_TALLY, STEALTH_SKIP or STEALTH_SEEN.
pub fn stealth_minute(slow_mover: bool, met: bool, minute: f64) -> u8 {
    if slow_mover {
        return if to_int32(minute) & 1 == 1 { STEALTH_SKIP } else { STEALTH_TALLY };
    }
    if met {
        STEALTH_SEEN
    } else {
        STEALTH_TALLY
    }
}

/// `wouldBeSpawnedInClassic(distanceToPlayer, yDiff, already, distanceType, playerInside)`. A row outside the table
/// reads every band as 0 (DFU's aborted Start).
pub fn would_be_spawned_in_classic(dist: f64, y_diff: f64, already: bool, distance_type: f64, inside: bool) -> bool {
    if dist >= 1094.0 * GLOBAL_SCALE {
        return false;
    }
    let y_abs = y_diff.abs();
    let xz = m::sqrt(m::max(0.0, dist * dist - y_abs * y_abs));
    if !inside {
        return xz <= CLASSIC_SPAWN_DESPAWN_EXTERIOR;
    }
    let row = (0.0..7.0).contains(&distance_type).then_some(distance_type as usize);
    // A fractional row reads `arr[1.5]`, undefined, which compares false everywhere below.
    let band = |arr: &[f64; 7]| match row {
        None => 0.0,
        Some(_) if distance_type.fract() != 0.0 => f64::NAN,
        Some(r) => arr[r] * GLOBAL_SCALE,
    };
    let upper_xz = if already { band(&DESPAWN_XZ) } else { band(&SPAWN_XZ) };
    let upper_y = if already { band(&DESPAWN_Y) } else { band(&SPAWN_Y_UPPER) };
    let lower_y = if already { 0.0 } else { band(&SPAWN_Y_LOWER) };
    if xz > upper_xz {
        return false;
    }
    if lower_y == 0.0 {
        if y_abs > upper_y {
            return false;
        }
    } else if y_diff < lower_y || y_diff > upper_y {
        return false;
    }
    true
}

/// A target's concealment (`{ invisible, blending, shade }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Concealment {
    pub invisible: bool,
    pub blending: bool,
    pub shade: bool,
}

/// `dice100(chance, roll)`: `floor(roll * 100) < chance`.
pub fn dice100(chance: f64, roll: f64) -> bool {
    m::floor(roll * 100.0) < chance
}

/// `blockedByIllusionEffect(seesThrough, flags, rolls)`: rolls only for a blending or shaded target.
pub fn blocked_by_illusion_effect(sees_through: bool, c: Concealment, rolls: &mut dyn FnMut() -> f64) -> bool {
    if sees_through {
        return false;
    }
    if c.invisible {
        return true;
    }
    if !c.blending && !c.shade {
        return false;
    }
    !dice100(if c.blending { 8.0 } else { 4.0 }, rolls())
}

/// src/world/mat4.js `wrapAngle`.
pub fn wrap_angle(a: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut r = a % two_pi;
    if r > std::f64::consts::PI {
        r -= two_pi;
    }
    if r <= -std::f64::consts::PI {
        r += two_pi;
    }
    r
}

/// `yawOf(dx, dz)`: fwd = (sin, 0, cos).
pub fn yaw_of(dx: f64, dz: f64) -> f64 {
    m::atan2(dx, dz)
}

/// `withinYaw(yaw, dx, dz, deg)`: TargetIsWithinYawAngle.
pub fn within_yaw(yaw: f64, dx: f64, dz: f64, deg: f64) -> bool {
    wrap_angle(yaw_of(dx, dz) - yaw).abs() <= deg * DEG
}

/// `turnTowards(yaw, dx, dz, maxDeg)`: the classic in-place turn.
pub fn turn_towards(yaw: f64, dx: f64, dz: f64, max_deg: f64) -> f64 {
    let d = wrap_angle(yaw_of(dx, dz) - yaw);
    let step = max_deg * DEG;
    wrap_angle(yaw + m::max(-step, m::min(step, d)))
}

fn finite_or(v: f64) -> bool {
    !v.is_finite()
}

/// `canHearTarget(collider, feet, height, targetFeet, dist, centreOffset, targetCentreOffset)`.
pub fn can_hear_target(
    c: &Collider,
    feet: [f64; 3],
    target_feet: [f64; 3],
    dist: f64,
    centre_offset: f64,
    target_centre_offset: f64,
) -> bool {
    if dist >= HEARING_RADIUS {
        return false;
    }
    let center = [feet[0], feet[1] + centre_offset, feet[2]];
    let (ex, ey, ez) =
        (target_feet[0] - center[0], target_feet[1] + target_centre_offset - center[1], target_feet[2] - center[2]);
    let el = nz(m::hypot3(ex, ey, ez));
    let hit = c.raycast(center, [ex / el, ey / el, ez / el], el, false);
    finite_or(hit) || hit >= el - 1e-3
}

/// `x || 1` for a length.
fn nz(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

/// The key of the bucket a hit struck.
fn hit_key(c: &Collider, h: &RayHit) -> Option<String> {
    h.bucket.map(|b| c.key(b).to_string())
}

/// `canSeeTarget(...)`: range, field of view, then the eye-to-eye ray (and `cover` between, src/ai/cover.js). With
/// `blocker` the bucket key that stopped the ray is written there.
#[allow(clippy::too_many_arguments)]
pub fn can_see_target(
    c: &Collider,
    cover: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
    feet: [f64; 3],
    yaw: f64,
    height: f64,
    target_feet: [f64; 3],
    target_height: f64,
    blocker: Option<&mut Option<String>>,
    dist_in: Option<f64>,
    sight_radius: Option<f64>,
) -> bool {
    let (dx, dz) = (target_feet[0] - feet[0], target_feet[2] - feet[2]);
    let dist =
        dist_in.unwrap_or_else(|| m::hypot3(dx, (target_feet[1] + target_height / 2.0) - (feet[1] + height / 2.0), dz));
    let radius = match sight_radius {
        Some(r) if r.is_finite() && r > 0.0 => r,
        _ => SIGHT_RADIUS,
    };
    if dist >= radius {
        return false;
    }
    if !within_yaw(yaw, dx, dz, FIELD_OF_VIEW / 2.0) {
        return false;
    }
    let eye = [feet[0], feet[1] + height * EYE_FRAC, feet[2]];
    let t_eye = [target_feet[0], target_feet[1] + target_height * EYE_FRAC, target_feet[2]];
    let (ex, ey, ez) = (t_eye[0] - eye[0], t_eye[1] - eye[1], t_eye[2] - eye[2]);
    let el = nz(m::hypot3(ex, ey, ez));
    let u = [ex / el, ey / el, ez / el];
    let covered = |c: &dyn Fn([f64; 3], [f64; 3], f64) -> f64| c(eye, u, el) < el - 1e-3;
    if let Some(out) = blocker {
        let h = c.raycast_hit(eye, u, m::min(radius, el), false);
        let seen = finite_or(h.dist) || h.dist >= el - 1e-3;
        if !seen {
            *out = hit_key(c, &h);
        }
        return seen && !covered(cover);
    }
    let hit = c.raycast(eye, u, m::min(radius, el), false);
    (finite_or(hit) || hit >= el - 1e-3) && !covered(cover)
}

/// An action door as `openDoorsStep` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct DoorRead {
    /// 'end' is open.
    pub state: String,
    pub current_lock_value: Option<f64>,
    pub center: [f64; 3],
}

/// `openDoorsStep(feet, canOpenDoors, door, toggleDoor)`: whether the toggle fired.
pub fn open_doors_step(
    feet: [f64; 3],
    can_open_doors: bool,
    door: Option<&DoorRead>,
    toggle: &mut dyn FnMut(&DoorRead) -> bool,
) -> bool {
    let Some(door) = door.filter(|_| can_open_doors) else { return false };
    if door.state == "end" || door.current_lock_value.unwrap_or(0.0) > 0.0 {
        return false;
    }
    let d = m::hypot3(door.center[0] - feet[0], door.center[1] - feet[1], door.center[2] - feet[2]);
    if d >= OPEN_DOOR_DISTANCE {
        return false;
    }
    toggle(door)
}

/// The foe's movement behaviour (EnemyBasics `behaviour`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behaviour {
    #[default]
    General,
    Flying,
    Spectral,
    Aquatic,
}

/// The body a foe target stands in (`candidate.ai`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetBody {
    pub feet: [f64; 3],
    pub height: Option<f64>,
    pub centre_offset: Option<f64>,
}

/// A target candidate (the host's shared list): the local player, a peer, or another foe. The JS candidate holds the
/// other foe's live feet; a host refreshes `foe.feet` (and a peer's `feet`) on the held target every frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target {
    /// The candidate's identity (the JS compares objects); the brain keys its boards by it.
    pub id: u64,
    pub is_player: bool,
    pub is_peer: bool,
    /// A player or peer's own feet (`target.feet`).
    pub feet: Option<[f64; 3]>,
    /// A peer's own capsule (`target.height`).
    pub height: Option<f64>,
    /// A foe's body (`target.ai`).
    pub foe: Option<TargetBody>,
    /// `concealment()`; `None` is the empty bag.
    pub concealment: Option<Concealment>,
    /// `stealthOf()`, else the entity's uniform `skills`; `None` reads 0.
    pub stealth: Option<f64>,
    /// A peer's owner key (`owner ?? peerId`), for the brain's boards.
    pub owner: Option<u64>,
    pub dead: bool,
    /// The target entity's bout tag (`entity.bout`).
    pub bout: Option<Bout>,
}

/// An arena bout tag (`{ id, side, out, hold }`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bout {
    pub id: String,
    pub side: i32,
    pub out: bool,
    pub hold: bool,
}

/// A companion's leader (`ai.follow`): its stop and leash; its feet and trail are the host's reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Follow {
    pub stop: Option<f64>,
    pub leash: Option<f64>,
}

/// A revenant's signature blow (`revenant.sigBlow`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SigBlow {
    pub kind: String,
    pub iron: bool,
    pub color: Option<[f64; 3]>,
    pub mult: f64,
    pub wind_pitch: Option<f64>,
    pub cooldown: (f64, f64),
}

/// The body the motor and the brain read (`ai.vitals()`), and the stagger fields the brain writes on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vitals {
    pub health: f64,
    pub max_health: f64,
    pub mobile_type: i64,
    pub level: Option<f64>,
    /// `ENEMY_BASICS[mobileType].weight` (0 for none) and its behaviour `'Flying'`.
    pub kind_weight: f64,
    pub kind_flying: bool,
    /// The parts the tell law reads.
    pub tell: dfo_actors::ai::tells::TellFoe,
    /// `revenant.edge.farSpeed` / `farAt` / `closes`.
    pub far_speed: Option<f64>,
    pub far_at: Option<f64>,
    pub closes: bool,
    pub sig_blow: Option<SigBlow>,
    pub staff_boss: bool,
    pub bout: Option<Bout>,
    pub stagger_until: Option<f64>,
    pub overreach_until: Option<f64>,
    /// `noteFeud(ent, 'dodged' | 'perfect')`, counted.
    pub feud_dodged: u32,
    pub feud_perfect: u32,
}

/// What the host answers for the motor (the JS constructor's options and the fields hosts set).
pub trait MotorHost {
    /// `isActionDoor(key)`.
    fn is_action_door(&self, _key: &str) -> bool {
        false
    }
    /// `canCastRangedSpell()`.
    fn can_cast_ranged_spell(&mut self) -> bool {
        false
    }
    /// `hasMagickaToCast()`.
    fn has_magicka_to_cast(&mut self) -> bool {
        false
    }
    /// The live Speed (`liveSpeed`, a number or a thunk).
    fn live_speed(&mut self) -> f64 {
        50.0
    }
    /// The motor's own die (`rolls`).
    fn roll(&mut self) -> f64;
    /// `waterSurfaceY(x, z)`; `None` for no water (or no reader).
    fn water_surface_y(&mut self, _x: f64, _z: f64) -> Option<f64> {
        None
    }
    /// `coverDistance(collider, origin, dir, max, sight)`: Infinity with no cover (or the switch off).
    fn cover_distance(&self, _origin: [f64; 3], _dir: [f64; 3], _max: f64, _sight: bool) -> f64 {
        f64::INFINITY
    }
    /// `vitals()`: the body's health and what the brain writes on it.
    fn vitals(&mut self) -> Option<&mut Vitals> {
        None
    }
    /// `seat()`: a wagon seat's feet and yaw.
    fn seat(&mut self) -> Option<([f64; 3], f64)> {
        None
    }
    /// `follow.feet()`.
    fn leader_feet(&mut self) -> Option<[f64; 3]> {
        None
    }
    /// `follow.trail()`, oldest first.
    fn leader_trail(&mut self) -> Option<Vec<[f64; 3]>> {
        None
    }
}

/// The senses context (P13): stealth, concealment, the shared stealth minute, the castle gate, the live capsule.
#[derive(Default)]
pub struct Senses<'a> {
    pub game_minutes: f64,
    pub player_stealth: f64,
    pub moving_less_than_half_speed: bool,
    pub player_blending: bool,
    pub player_invisible: bool,
    pub player_shade: bool,
    /// `sharedStealth.minute` (NaN before any).
    pub shared_stealth: Option<&'a mut f64>,
    pub tally_stealth: Option<&'a mut dyn FnMut()>,
    /// `senses.rolls`; `None` is the motor's own die.
    pub rolls: Option<&'a mut dyn FnMut() -> f64>,
    pub inside_dungeon_castle: bool,
    pub player_height: Option<f64>,
    pub player_unseen: bool,
    /// The classic target machine (`senses.targeting(ai, playerFeet, dt)`).
    pub targeting: Option<&'a mut Targeting<'a>>,
}

/// The host's target machine, as `Senses::targeting` holds it.
pub type Targeting<'a> = dyn FnMut(&mut EnemyAi, [f64; 3], f64) + 'a;

impl Senses<'_> {
    fn roll(&mut self, host: &mut dyn MotorHost) -> f64 {
        match self.rolls.as_mut() {
            Some(r) => r(),
            None => host.roll(),
        }
    }
}

/// The level and the host one step reads.
pub struct Cx<'a> {
    pub collider: &'a Collider,
    pub host: &'a mut dyn MotorHost,
}

/// The tactics brain as the motor calls it (src/ai/tactics.js `tacticsStep`, `tacticsNow`, `breakWindup`).
pub trait Brain {
    /// `tacticsNow()`.
    fn now(&self) -> f64;
    /// `tacticsStep(ai, dx, dz)`: true when it took the step's decision.
    fn step(&mut self, ai: &mut EnemyAi, cx: &mut Cx, dx: f64, dz: f64) -> bool;
    /// `breakWindup(ai)`.
    fn break_windup(&mut self, ai: &mut EnemyAi, cx: &mut Cx) -> bool;
}

/// The seam a subclass answers differently (src/ai/enhancedMotor.js): where the foe walks to, and a follower's goal.
pub trait Seam {
    /// `_getDestination`: `true` when it set `ai.destination` itself.
    fn destination(&mut self, _ai: &mut EnemyAi, _cx: &mut Cx, _target: [f64; 3]) -> bool {
        false
    }
    /// `_followGoal`: `None` takes the classic answer.
    fn follow_goal(&mut self, _ai: &mut EnemyAi, _cx: &mut Cx, _leader: [f64; 3], _dt: f64) -> Option<[f64; 3]> {
        None
    }
}

/// The classic motor's own seam: no route.
pub struct Classic;
impl Seam for Classic {}

/// The companion trail's mode (`_trailMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailMode {
    Leader,
    Crumb,
}

/// Per-foe classic AI (`EnemyAI`).
#[derive(Clone, Debug)]
pub struct EnemyAi {
    /// The foe's identity (the JS compares objects): the brain's boards and marks key by it.
    pub id: u64,
    pub levitating: bool,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub height: f64,
    pub centre_offset: f64,
    pub player_height: f64,
    pub last_grounded_y: f64,
    pub landed_fall: f64,
    airborne: bool,
    rest_grounded: bool,
    pub is_grounded: bool,
    pub controller_height: f64,
    pub collided_sides: bool,
    reset_height: bool,
    height_change_timer: f64,
    pub sees_through_invisibility: bool,
    pub spawn_distance_type: f64,
    pub player_inside: bool,
    pub give_up_timer: f64,
    pub target: Option<Target>,
    pub secondary_target: Option<Target>,
    pub classic_target_update_timer: f64,
    pub target_senses: Option<u64>,
    pub saw_secondary_target: bool,
    pub armed_targeting: bool,
    target_candidate: Option<Target>,
    pub obstacle_detected: bool,
    pub fall_detected: bool,
    pub found_upward_slope: bool,
    pub found_door: bool,
    pub avoid_obstacles_timer: f64,
    pub detour_destination: [f64; 3],
    pub destination: [f64; 3],
    pub checking_clockwise: bool,
    pub checking_clockwise_timer: f64,
    pub did_clockwise_check: bool,
    pub last_time_was_stuck: f64,
    detour_retry_at: f64,
    pub clock: f64,
    pub last_known_target_pos: Option<[f64; 3]>,
    pub old_last_known_target_pos: Option<[f64; 3]>,
    pub predicted_target_pos: Option<[f64; 3]>,
    pub last_position_diff: [f64; 3],
    predicted_target_pos_without_lead: Option<[f64; 3]>,
    target_pos_predict_timer: f64,
    target_pos_predict: bool,
    pub aware_of_target_for_last_prediction: bool,
    pub last_had_los_timer: f64,
    pub search_mult: f64,
    pub has_bow_attack: bool,
    pub flies: bool,
    pub swims: bool,
    pub is_face_aiming_swimmer: bool,
    pub vel_y: f64,
    pub detected: bool,
    pub in_sight: bool,
    pub is_hostile: bool,
    pub fleeing_left: f64,
    pub flee_from: Option<[f64; 3]>,
    pub flee_pace: f64,
    pub follow: Option<Follow>,
    pub following: bool,
    follow_walking: bool,
    follow_pace: f64,
    crumb: Option<[f64; 3]>,
    trail_mode: Option<TrailMode>,
    trail_t: f64,
    returning: bool,
    pub stop_distance: f64,
    pub just_encountered: bool,
    pub moving: bool,
    classic_timer: f64,
    acc: f64,
    pub knockback_speed: f64,
    pub knockback_dir: Option<[f64; 3]>,
    pub hurt_knock: bool,
    pub stagger_until: f64,
    pub staggered: bool,
    pub overreach_until: f64,
    pub overreached: bool,
    pub roar_until: f64,
    pub dist: f64,
    pub dist_local: f64,
    pub target_is_local_player: bool,
    pub has_encountered_player: bool,
    pub would_be_spawned: bool,
    blocked: bool,
    last_stealth_minute: f64,
    pub door_key: Option<String>,
    pub can_act: bool,
    pub sight_radius: Option<f64>,
    pub seat_height: Option<f64>,
    pub walk_goal: Option<[f64; 3]>,
    pub walk_arrived: bool,
    pace: f64,
    // The brain's reads and writes on the body (src/ai/tactics.js).
    pub tac: Option<Box<Tac>>,
    pub tac_dir: Option<[f64; 2]>,
    pub tac_speed: f64,
    pub tac_skipped: bool,
    pub tac_blocked: bool,
    pub io: TacIo,
}

/// The constructor's options (`new EnemyAI(collider, feet, yaw, opts)`); the host reads are [`MotorHost`]'s.
#[derive(Clone, Debug)]
pub struct EnemyOpts {
    pub is_hostile: bool,
    pub height: f64,
    pub sees_through_invisibility: bool,
    pub behaviour: Behaviour,
    pub mobile_id: i64,
    pub spawn_distance_type: f64,
    pub player_inside: bool,
    pub has_bow_attack: bool,
    pub centre_offset: Option<f64>,
}

impl Default for EnemyOpts {
    fn default() -> Self {
        Self {
            is_hostile: true,
            height: CAPSULE_HEIGHT,
            sees_through_invisibility: false,
            behaviour: Behaviour::General,
            mobile_id: -1,
            spawn_distance_type: 0.0,
            player_inside: true,
            has_bow_attack: false,
            centre_offset: None,
        }
    }
}

impl EnemyAi {
    pub fn new(feet: [f64; 3], yaw: f64, o: EnemyOpts) -> Self {
        let swims = o.behaviour == Behaviour::Aquatic;
        Self {
            id: 0,
            levitating: false,
            feet,
            yaw,
            height: o.height,
            centre_offset: o.centre_offset.unwrap_or(o.height / 2.0),
            player_height: CAPSULE_HEIGHT,
            last_grounded_y: feet[1],
            landed_fall: 0.0,
            airborne: false,
            rest_grounded: false,
            is_grounded: false,
            controller_height: o.height,
            collided_sides: false,
            reset_height: false,
            height_change_timer: 0.0,
            sees_through_invisibility: o.sees_through_invisibility,
            spawn_distance_type: o.spawn_distance_type,
            player_inside: o.player_inside,
            give_up_timer: 0.0,
            target: None,
            secondary_target: None,
            classic_target_update_timer: 0.0,
            target_senses: None,
            saw_secondary_target: false,
            armed_targeting: false,
            target_candidate: None,
            obstacle_detected: false,
            fall_detected: false,
            found_upward_slope: false,
            found_door: false,
            avoid_obstacles_timer: 0.0,
            detour_destination: feet,
            destination: feet,
            checking_clockwise: false,
            checking_clockwise_timer: 0.0,
            did_clockwise_check: false,
            last_time_was_stuck: f64::NEG_INFINITY,
            detour_retry_at: 0.0,
            clock: 0.0,
            last_known_target_pos: None,
            old_last_known_target_pos: None,
            predicted_target_pos: None,
            last_position_diff: [0.0; 3],
            predicted_target_pos_without_lead: None,
            target_pos_predict_timer: 0.0,
            target_pos_predict: false,
            aware_of_target_for_last_prediction: false,
            last_had_los_timer: 0.0,
            search_mult: 0.0,
            has_bow_attack: o.has_bow_attack,
            flies: matches!(o.behaviour, Behaviour::Flying | Behaviour::Spectral),
            swims,
            is_face_aiming_swimmer: swims && o.mobile_id == MOBILE_SLAUGHTERFISH_ID,
            vel_y: 0.0,
            detected: false,
            in_sight: false,
            is_hostile: o.is_hostile,
            fleeing_left: 0.0,
            flee_from: None,
            flee_pace: 1.0,
            follow: None,
            following: false,
            follow_walking: false,
            follow_pace: 1.0,
            crumb: None,
            trail_mode: None,
            trail_t: 0.0,
            returning: false,
            stop_distance: MELEE_DISTANCE,
            just_encountered: false,
            moving: false,
            classic_timer: 0.0,
            acc: 0.0,
            knockback_speed: 0.0,
            knockback_dir: None,
            hurt_knock: false,
            stagger_until: 0.0,
            staggered: false,
            overreach_until: 0.0,
            overreached: false,
            roar_until: 0.0,
            dist: f64::INFINITY,
            dist_local: f64::NAN,
            target_is_local_player: false,
            has_encountered_player: false,
            would_be_spawned: false,
            blocked: false,
            last_stealth_minute: -1.0,
            door_key: None,
            can_act: true,
            sight_radius: None,
            seat_height: None,
            walk_goal: None,
            walk_arrived: false,
            pace: 1.0,
            tac: None,
            tac_dir: None,
            tac_speed: 1.0,
            tac_skipped: false,
            tac_blocked: false,
            io: TacIo::default(),
        }
    }

    /// `speed`: TakeAction's move speed, re-derived every read (with a revenant's far Speed).
    pub fn speed(&self, host: &mut dyn MotorHost) -> f64 {
        let live = host.live_speed();
        enemy_move_speed(live + self.edge_speed(host))
    }

    fn edge_speed(&self, host: &mut dyn MotorHost) -> f64 {
        match host.vitals().map(|v| (v.far_speed, v.far_at)) {
            Some((Some(s), Some(at))) if s > 0.0 && self.dist > at => s,
            _ => 0.0,
        }
    }

    /// Whether the current target candidate is another foe, or a peer (not the local player).
    fn candidate_not_local(&self) -> bool {
        self.armed_targeting && self.target_candidate.as_ref().is_some_and(|t| !t.is_player || t.is_peer)
    }

    fn classic_senses(&mut self, player: [f64; 3], senses: Option<&Senses>) {
        if senses.is_none() {
            return;
        }
        let (dxp, dzp) = (player[0] - self.feet[0], player[2] - self.feet[2]);
        let y_diff = (self.feet[1] + self.centre_offset) - (player[1] + self.player_height / 2.0);
        let dist = m::hypot3(dxp, y_diff, dzp);
        self.dist_local = dist;
        self.would_be_spawned = would_be_spawned_in_classic(
            dist,
            y_diff,
            self.would_be_spawned,
            self.spawn_distance_type,
            self.player_inside,
        );
    }

    fn classic_post_target(&mut self, senses: Option<&mut Senses>, host: &mut dyn MotorHost) {
        if self.last_had_los_timer > 0.0 {
            self.last_had_los_timer -= 1.0;
        }
        let Some(senses) = senses else { return };
        let not_local = self.armed_targeting && self.target.as_ref().is_some_and(|t| !t.is_player || t.is_peer);
        let flags = if not_local {
            self.target.as_ref().and_then(|t| t.concealment).unwrap_or_default()
        } else {
            Concealment {
                invisible: senses.player_invisible,
                blending: senses.player_blending,
                shade: senses.player_shade,
            }
        };
        let sees = self.sees_through_invisibility;
        self.blocked = match senses.rolls.as_mut() {
            Some(r) => blocked_by_illusion_effect(sees, flags, *r),
            None => blocked_by_illusion_effect(sees, flags, &mut || host.roll()),
        };
    }

    fn senses(&mut self, target: [f64; 3], senses: Option<&mut Senses>, cx: &mut Cx) {
        let (dx, dz) = (target[0] - self.feet[0], target[2] - self.feet[2]);
        self.dist = m::hypot3(dx, (target[1] + self.target_centre_offset()) - (self.feet[1] + self.centre_offset), dz);
        if !self.armed_targeting {
            self.dist_local = self.dist;
            self.target_is_local_player = true;
        }
        if senses.as_ref().is_some_and(|s| s.player_unseen) && self.target_is_local_player {
            self.in_sight = false;
            self.detected = false;
            self.give_up_timer = 0.0;
            return;
        }
        let mut blocker = None;
        let th = self.target_height();
        let host = &*cx.host;
        let cover = |o: [f64; 3], d: [f64; 3], l: f64| host.cover_distance(o, d, l, true);
        self.in_sight = can_see_target(
            cx.collider,
            &cover,
            self.feet,
            self.yaw,
            self.height,
            target,
            th,
            Some(&mut blocker),
            Some(self.dist),
            self.sight_radius,
        );
        self.door_key = blocker;
        let foe_target = self.armed_targeting && self.target_candidate.as_ref().is_some_and(|t| !t.is_player);
        if !self.is_hostile && !foe_target {
            self.in_sight = false;
            self.detected = false;
            return;
        }
        let Some(senses) = senses else {
            self.detected = self.in_sight || self.dist < HEARING_RADIUS;
            if self.detected {
                self.last_known_target_pos = Some(target);
                self.last_had_los_timer = LAST_HAD_LOS_TICKS;
                self.encounter_edge();
            }
            self.track_predicted_pos();
            return;
        };
        let in_earshot = self.detected
            && !self.in_sight
            && can_hear_target(
                cx.collider,
                self.feet,
                target,
                self.dist,
                self.centre_offset,
                self.target_centre_offset(),
            );
        if !self.blocked && (self.in_sight || in_earshot) {
            self.detected = true;
            self.last_known_target_pos = Some(target);
            self.last_had_los_timer = LAST_HAD_LOS_TICKS;
        } else if !self.blocked && self.stealth_check(senses, cx.host) {
            self.detected = true;
            if self.last_had_los_timer <= 0.0 {
                self.last_known_target_pos = Some(target);
            }
        } else {
            self.detected = false;
        }
        if self.detected {
            self.encounter_edge();
        }
        self.track_predicted_pos();
    }

    fn encounter_edge(&mut self) {
        if self.candidate_not_local() {
            return;
        }
        if !self.has_encountered_player {
            self.has_encountered_player = true;
            self.just_encountered = true;
        }
    }

    fn track_predicted_pos(&mut self) {
        let Some(lk) = self.last_known_target_pos else { return };
        if self.old_last_known_target_pos.is_none() {
            self.old_last_known_target_pos = Some(lk);
        }
        self.predicted_target_pos = Some(lk);
        if self.target_pos_predict {
            if !self.blocked && self.in_sight {
                if self.aware_of_target_for_last_prediction {
                    let o = self.old_last_known_target_pos.unwrap_or(lk);
                    self.last_position_diff = [lk[0] - o[0], lk[1] - o[1], lk[2] - o[2]];
                }
                self.old_last_known_target_pos = Some(lk);
                self.aware_of_target_for_last_prediction = true;
            } else {
                self.aware_of_target_for_last_prediction = false;
            }
        }
    }

    /// `makeHostileToPlayer(ticks, attackerFeet)`: the give-up timer and the remembered position.
    pub fn make_hostile_to_player(&mut self, ticks: f64, attacker_feet: Option<[f64; 3]>) {
        self.give_up_timer = ticks;
        let Some(at) = attacker_feet else { return };
        self.last_known_target_pos = Some(at);
        self.old_last_known_target_pos = Some(at);
        self.predicted_target_pos = Some(at);
    }

    /// `makeEnemyHostileToAttacker(attacker, attackerFeet, ticks)`.
    pub fn make_enemy_hostile_to_attacker(
        &mut self,
        attacker: Option<Target>,
        attacker_feet: Option<[f64; 3]>,
        ticks: f64,
    ) {
        let is_player = attacker.as_ref().is_some_and(|a| a.is_player);
        if let Some(a) = attacker {
            if self.target.is_none() || !self.in_sight || self.dist > 2.0 {
                self.target = Some(a.clone());
                self.secondary_target = Some(a);
                if let Some(at) = attacker_feet {
                    self.old_last_known_target_pos = Some(at);
                    self.last_known_target_pos = Some(at);
                    self.predicted_target_pos = Some(at);
                }
                self.give_up_timer = ticks;
            }
        }
        if is_player {
            self.is_hostile = true;
        }
    }

    fn stealth_check(&mut self, senses: &mut Senses, host: &mut dyn MotorHost) -> bool {
        if senses.inside_dungeon_castle && !self.is_hostile {
            return false;
        }
        if !self.would_be_spawned || self.dist > STEALTH_MAX_DISTANCE {
            return false;
        }
        let minutes = senses.game_minutes;
        if minutes == self.last_stealth_minute {
            return self.detected;
        }
        let foe_target = self.candidate_not_local();
        if !foe_target {
            let step = stealth_minute(senses.moving_less_than_half_speed, self.has_encountered_player, minutes);
            if step == STEALTH_SKIP {
                return self.detected;
            }
            if step == STEALTH_SEEN {
                return true;
            }
            if let Some(minute) = senses.shared_stealth.as_mut() {
                if **minute != minutes {
                    if let Some(t) = senses.tally_stealth.as_mut() {
                        t();
                    }
                    **minute = minutes;
                }
            }
        }
        self.last_stealth_minute = minutes;
        let live = if foe_target {
            self.target_candidate.as_ref().and_then(|t| t.stealth).unwrap_or(0.0)
        } else {
            senses.player_stealth
        };
        let chance = stealth_chance(self.dist, live);
        !dice100(chance, senses.roll(host))
    }

    /// `_centre()`: DFU's transform.position.
    pub fn centre(&self) -> [f64; 3] {
        [self.feet[0], self.feet[1] + self.centre_offset, self.feet[2]]
    }

    /// `predictNextTargetPos(interceptSpeed)`: the lead, centre-space; `None` for nothing ever seen.
    pub fn predict_next_target_pos(&mut self, c: &Collider, intercept: f64) -> Option<[f64; 3]> {
        let assumed = self.last_known_target_pos?;
        if self.predicted_target_pos_without_lead.is_none() {
            self.predicted_target_pos_without_lead = Some(assumed);
        }
        let mut divisor = CLASSIC_UPDATE_INTERVAL;
        let mut diff = self.last_position_diff;
        if self.target_pos_predict_timer != 0.0 {
            divisor = self.target_pos_predict_timer;
            let old = self.old_last_known_target_pos.unwrap_or(assumed);
            diff = [assumed[0] - old[0], assumed[1] - old[1], assumed[2] - old[2]];
            self.last_position_diff = diff;
        }
        let ce = self.centre();
        let lift = self.target_centre_offset();
        let d = [assumed[0] - ce[0], assumed[1] + lift - ce[1], assumed[2] - ce[2]];
        let v = [diff[0] / divisor, diff[1] / divisor, diff[2] / divisor];
        let a = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) - intercept * intercept;
        let b = 2.0 * (d[0] * v[0] + d[1] * v[1] + d[2] * v[2]);
        let cc = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let at = [assumed[0], assumed[1] + lift, assumed[2]];
        let mut prediction = at;
        let mut t = -1.0;
        if a.abs() >= 1e-5 {
            let disc = b * b - 4.0 * a * cc;
            if disc >= 0.0 {
                let ds = m::sqrt(disc) * js_sign(a);
                t = (-b - ds) / (2.0 * a);
                if t < 0.0 {
                    t = (-b + ds) / (2.0 * a);
                }
            }
        } else if b.abs() >= 1e-5 {
            t = -cc / b;
        }
        if t >= 0.0 {
            prediction = [at[0] + v[0] * t, at[1] + v[1] * t, at[2] + v[2] * t];
            let (mut px, mut py, mut pz) = (prediction[0] - at[0], prediction[1] - at[1], prediction[2] - at[2]);
            let pl = m::hypot3(px, py, pz);
            if pl > 1e-9 {
                px /= pl;
                py /= pl;
                pz /= pl;
                if c.raycast(at, [px, py, pz], pl, false).is_finite() {
                    prediction = at;
                }
            }
        }
        self.predicted_target_pos_without_lead =
            Some([assumed[0] + diff[0], assumed[1] + diff[1], assumed[2] + diff[2]]);
        Some(prediction)
    }

    /// `hasClearPathToShootProjectile(speed, originDistance, radius)`.
    pub fn has_clear_path_to_shoot_projectile(&mut self, cx: &mut Cx, speed: f64, origin_d: f64, radius: f64) -> bool {
        let Some(target) = self.predict_next_target_pos(cx.collider, speed) else { return false };
        let ce = self.centre();
        let (mut dx, mut dy, mut dz) = (target[0] - ce[0], target[1] - ce[1], target[2] - ce[2]);
        let dist = m::hypot3(dx, dy, dz);
        if dist < 1e-9 {
            return true;
        }
        dx /= dist;
        dy /= dist;
        dz /= dist;
        let origin = [ce[0] + dx * origin_d, ce[1] + dy * origin_d, ce[2] + dz * origin_d];
        let c = cx.collider;
        if c.sphere_overlaps(origin, radius) {
            return false;
        }
        let hit = c.sphere_cast(origin, radius, [dx, dy, dz], dist);
        let rest = dist - origin_d;
        !hit.dist.is_finite()
            && !(cx.host.cover_distance(origin, [dx, dy, dz], rest, true) < rest - 1e-3)
            && !(c.ground_hit(origin, [dx, dy, dz], rest) < rest - 1e-3)
    }

    fn obstacle_check(&mut self, cx: &Cx, dir: [f64; 3]) {
        self.obstacle_detected = false;
        self.found_upward_slope = false;
        self.found_door = false;
        let c = self.centre();
        let p1 = [c[0], c[1] - self.height * OBSTACLE_P1_BELOW_CENTRE, c[2]];
        let p2 = [p1[0], p1[1] + m::min(self.height, DOOR_CROUCHING_HEIGHT) / 2.0, p1[2]];
        let hit = cx.collider.capsule_cast(p1, p2, OBSTACLE_CAST_RADIUS, dir, OBSTACLE_CHECK_DISTANCE, CAST_SAMPLES);
        if !hit.dist.is_finite() {
            return;
        }
        self.obstacle_detected = true;
        if let Some(key) = hit_key(cx.collider, &hit).filter(|k| cx.host.is_action_door(k)) {
            self.obstacle_detected = false;
            self.found_door = true;
            if within_yaw(self.yaw, dir[0], dir[2], STOP_YAW_GATE_DEG) {
                self.door_key = Some(key);
            }
            return;
        }
        if self.swims || self.flies || self.levitating {
            return;
        }
        let up = [c[0] + dir[0], c[1] + dir[1] + 1.0, c[2] + dir[2]];
        let (ux, uy, uz) = (up[0] - c[0], up[1] - c[1], up[2] - c[2]);
        let ul = nz(m::hypot3(ux, uy, uz));
        let q1 = [c[0], c[1] - self.height * OBSTACLE_SLOPE_P1_BELOW_CENTRE, c[2]];
        let q2 = [q1[0], q1[1] + self.height * OBSTACLE_SLOPE_P2_ABOVE_P1, q1[2]];
        let h = cx.collider.capsule_cast(
            q1,
            q2,
            OBSTACLE_CAST_RADIUS,
            [ux / ul, uy / ul, uz / ul],
            OBSTACLE_CHECK_DISTANCE,
            CAST_SAMPLES,
        );
        if !h.dist.is_finite() {
            self.obstacle_detected = false;
            self.found_upward_slope = true;
        }
    }

    /// `_fallCheck(dir)`: FallCheck, the analytic floor counted as ground.
    pub fn fall_check(&mut self, c: &Collider, dir: [f64; 3]) {
        if self.flies
            || self.levitating
            || self.swims
            || self.obstacle_detected
            || self.found_upward_slope
            || self.found_door
        {
            self.fall_detected = false;
            return;
        }
        let ce = self.centre();
        let origin =
            [ce[0] + dir[0] * FALL_CHECK_AHEAD, ce[1] + dir[1] * FALL_CHECK_AHEAD, ce[2] + dir[2] * FALL_CHECK_AHEAD];
        let reach = self.height * 0.5 + FALL_CHECK_DROP;
        let tri = c.raycast(origin, [0.0, -1.0, 0.0], reach, false);
        let drop = origin[1] - c.height_at(origin[0], origin[2]);
        self.fall_detected = !(tri.is_finite() || drop <= reach);
    }

    /// `EnemyAI._rotY(dir, deg)`: Quaternion.AngleAxis about world up.
    pub fn rot_y(dir: [f64; 3], deg: f64) -> [f64; 3] {
        let r = (deg * std::f64::consts::PI) / 180.0;
        let (cs, sn) = (m::cos(r), m::sin(r));
        [dir[0] * cs + dir[2] * sn, dir[1], -dir[0] * sn + dir[2] * cs]
    }

    fn find_detour(&mut self, cx: &mut Cx, dir2d: [f64; 3]) {
        let mut test = [0.0; 3];
        let mut found_up_down = false;
        if self.flies || self.swims || self.levitating {
            let mut mult = if cx.host.roll() < 0.5 { DETOUR_VERTICAL_DODGE } else { -DETOUR_VERTICAL_DODGE };
            let dodge = |mm: f64| {
                let v = [dir2d[0], dir2d[1] + mm, dir2d[2]];
                let l = nz(m::hypot3(v[0], v[1], v[2]));
                [v[0] / l, v[1] / l, v[2] / l]
            };
            test = dodge(mult);
            self.obstacle_check(cx, test);
            if self.obstacle_detected {
                mult *= -1.0;
                test = dodge(mult);
                self.obstacle_check(cx, test);
            }
            if !self.obstacle_detected {
                found_up_down = true;
            }
        }
        if !found_up_down && self.clock - self.last_time_was_stuck > DETOUR_UNSTUCK_RESET {
            self.checking_clockwise_timer = 0.0;
            self.did_clockwise_check = false;
        }
        if !found_up_down && self.checking_clockwise_timer <= 0.0 {
            if !self.did_clockwise_check {
                let mut angle = if cx.host.roll() < 0.5 { 45.0 } else { -45.0 };
                test = Self::rot_y(dir2d, angle);
                self.obstacle_check(cx, test);
                self.fall_check(cx.collider, test);
                if !self.obstacle_detected && !self.fall_detected {
                    self.checking_clockwise = angle == 45.0;
                } else {
                    angle *= -1.0;
                    test = Self::rot_y(dir2d, angle);
                    self.obstacle_check(cx, test);
                    self.fall_check(cx.collider, test);
                    if !self.obstacle_detected && !self.fall_detected {
                        self.checking_clockwise = angle == 45.0;
                    } else {
                        let t = self.destination;
                        let c = self.centre();
                        let (tx, tz) = (t[0] - c[0], t[2] - c[2]);
                        let tl = nz(m::hypot2(tx, tz));
                        let signed = (m::atan2(dir2d[0], dir2d[2]) - m::atan2(tx / tl, tz / tl))
                            * (180.0 / std::f64::consts::PI);
                        let norm = ((signed + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;
                        self.checking_clockwise = norm > 0.0;
                    }
                }
                self.checking_clockwise_timer = DETOUR_CLOCKWISE_TIMER;
                self.did_clockwise_check = true;
            } else {
                self.did_clockwise_check = false;
                self.checking_clockwise = !self.checking_clockwise;
                self.checking_clockwise_timer = DETOUR_CLOCKWISE_TIMER;
            }
        }
        if !found_up_down {
            let mut angle = 0.0;
            let mut count = 0;
            loop {
                angle += if self.checking_clockwise { DETOUR_SWEEP_STEP_DEG } else { -DETOUR_SWEEP_STEP_DEG };
                test = Self::rot_y(dir2d, angle);
                self.obstacle_check(cx, test);
                self.fall_check(cx.collider, test);
                count += 1;
                if count > DETOUR_SWEEP_MAX_TRIES {
                    break;
                }
                if !(self.obstacle_detected || self.fall_detected) {
                    break;
                }
            }
            if self.obstacle_detected || self.fall_detected {
                self.detour_retry_at = self.clock + DETOUR_RETRY;
            }
        }
        self.detour_destination = [
            self.feet[0] + test[0] * DETOUR_REACH,
            self.feet[1] + test[1] * DETOUR_REACH,
            self.feet[2] + test[2] * DETOUR_REACH,
        ];
        if self.avoid_obstacles_timer <= 0.0 {
            self.avoid_obstacles_timer = DETOUR_TIMER;
        }
        self.last_time_was_stuck = self.clock;
    }

    fn detour_if_due(&mut self, cx: &mut Cx, dir2d: [f64; 3]) {
        if self.clock >= self.detour_retry_at {
            self.find_detour(cx, dir2d);
        }
    }

    fn update_detour_timers(&mut self, dt: f64, can_act: bool) {
        if self.avoid_obstacles_timer > 0.0 {
            self.avoid_obstacles_timer -= dt;
        }
        if self.avoid_obstacles_timer > 0.0 && can_act {
            let c = self.centre();
            let (dx, dz) = (self.detour_destination[0] - c[0], self.detour_destination[2] - c[2]);
            if m::hypot2(dx, dz) <= DETOUR_ARRIVAL {
                self.avoid_obstacles_timer = 0.0;
            }
        }
        if self.checking_clockwise_timer > 0.0 {
            self.checking_clockwise_timer -= dt;
        }
    }

    fn clear_path_to_position(&mut self, cx: &Cx, location: [f64; 3], dist: f64) -> bool {
        let c = self.centre();
        let (mut dx, mut dy, mut dz) = (location[0] - c[0], location[1] - c[1], location[2] - c[2]);
        let l = nz(m::hypot3(dx, dy, dz));
        dx /= l;
        dy /= l;
        dz /= l;
        let mut flat = [dx, 0.0, dz];
        let fl = m::hypot2(flat[0], flat[2]);
        if fl > 1e-9 {
            flat[0] /= fl;
            flat[2] /= fl;
        }
        self.obstacle_check(cx, flat);
        self.fall_check(cx.collider, flat);
        if self.obstacle_detected || self.fall_detected {
            return false;
        }
        !cx.collider.capsule_cast(c, c, OBSTACLE_CAST_RADIUS, [dx, dy, dz], dist, CAST_SAMPLES).dist.is_finite()
    }

    /// `_targetHeight()`: the target's own capsule.
    pub fn target_height(&self) -> f64 {
        let t = if self.armed_targeting { self.target_candidate.as_ref() } else { None };
        if let Some(t) = t {
            if !t.is_player {
                if let Some(h) = t.foe.and_then(|f| f.height).filter(|h| *h != 0.0 && !h.is_nan()) {
                    return h;
                }
            }
            if t.is_peer {
                if let Some(h) = t.height.filter(|h| *h != 0.0 && !h.is_nan()) {
                    return h;
                }
            }
        }
        self.player_height
    }

    /// `_targetCentreOffset()`: where the target's transform sits above its feet.
    pub fn target_centre_offset(&self) -> f64 {
        let t = if self.armed_targeting { self.target_candidate.as_ref() } else { None };
        match t {
            Some(t) if !t.is_player && t.foe.is_some() => {
                let f = t.foe.unwrap();
                f.centre_offset.unwrap_or(f.height.unwrap_or(CAPSULE_HEIGHT) / 2.0)
            }
            _ => {
                let peer = t.filter(|t| t.is_peer).and_then(|t| t.height).filter(|h| *h != 0.0 && !h.is_nan());
                peer.unwrap_or(self.player_height) / 2.0
            }
        }
    }

    /// `_aimY(predictedFeetY)`: the clear-path arm's vertical, back in feet space.
    pub fn aim_y(&self, predicted_feet_y: f64) -> f64 {
        let th = self.target_height();
        let mut y = predicted_feet_y + self.target_centre_offset();
        if self.flies || self.levitating || self.is_face_aiming_swimmer {
            y += th / 2.0;
        }
        if self.avoid_obstacles_timer <= 0.0 && !self.flies && !self.levitating && !self.swims {
            y -= (th - self.height) / 2.0;
        }
        y - self.centre_offset
    }

    /// `_getDestination(targetFeet)`, the classic answer.
    pub fn classic_destination(&mut self, cx: &mut Cx, target: [f64; 3]) {
        let c = self.centre();
        let th = self.target_height();
        if self.avoid_obstacles_timer > 0.0 {
            self.destination = self.detour_destination;
            return;
        }
        let prev = self.destination;
        let prev_dist = m::hypot3(prev[0] - self.feet[0], prev[1] - self.feet[1], prev[2] - self.feet[2]);
        let predicted = self.predicted_target_pos.unwrap_or(target);
        let t_off = self.target_centre_offset();
        let pc = [predicted[0], predicted[1] + t_off, predicted[2]];
        if self.clear_path_to_position(cx, pc, prev_dist)
            || (self.in_sight && (self.has_bow_attack || cx.host.has_magicka_to_cast()))
        {
            self.search_mult = 0.0;
            self.destination = [predicted[0], self.aim_y(predicted[1]), predicted[2]];
            return;
        }
        let diff = self.last_position_diff;
        let dl = m::hypot3(diff[0], diff[1], diff[2]);
        let n = if dl > 1e-9 { [diff[0] / dl, diff[1] / dl, diff[2] / dl] } else { [0.0; 3] };
        let base = self.last_known_target_pos.unwrap_or(target);
        let mut dest = [
            base[0] + n[0] * self.search_mult,
            base[1] + t_off + n[1] * self.search_mult,
            base[2] + n[2] * self.search_mult,
        ];
        let sd = m::hypot3(dest[0] - c[0], dest[1] - c[1], dest[2] - c[2]);
        if self.search_mult <= SEARCH_MULT_MAX && sd <= self.stop_distance {
            self.search_mult += 1.0;
        }
        if self.avoid_obstacles_timer <= 0.0 && !self.flies && !self.levitating && !self.swims {
            dest[1] -= (th - self.height) / 2.0;
        }
        self.destination = [dest[0], dest[1] - self.centre_offset, dest[2]];
    }

    fn do_ranged_attack(&mut self, host: &mut dyn MotorHost, dx: f64, dz: f64) -> bool {
        let in_range = self.dist > MIN_RANGED_DISTANCE && self.dist < MAX_RANGED_DISTANCE;
        if !(in_range && self.in_sight && self.detected && (self.has_bow_attack || host.can_cast_ranged_spell())) {
            return false;
        }
        if !within_yaw(self.yaw, dx, dz, STOP_YAW_GATE_DEG) {
            self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
        }
        self.moving = false;
        true
    }

    fn handle_no_action(&mut self, foe_target: bool) {
        if (!self.is_hostile && !foe_target) || self.give_up_timer <= 0.0 || self.predicted_target_pos.is_none() {
            self.search_mult = 0.0;
        }
    }

    fn classic_tick(
        &mut self,
        cx: &mut Cx,
        brain: &mut dyn Brain,
        seam: &mut dyn Seam,
        target: [f64; 3],
        paused: bool,
    ) {
        if self.give_up_timer <= 0.0 || self.predicted_target_pos.is_none() {
            self.moving = false;
            return;
        }
        self.stop_distance = if self.armed_targeting && self.target.as_ref().is_some_and(|t| !t.is_player) {
            CLASSIC_MELEE_DISTANCE_VS_AI
        } else {
            MELEE_DISTANCE
        };
        let detouring = self.avoid_obstacles_timer > 0.0;
        if !seam.destination(self, cx, target) {
            self.classic_destination(cx, target);
        }
        if paused {
            self.moving = false;
            return;
        }
        let (dx, dz) = (self.destination[0] - self.feet[0], self.destination[2] - self.feet[2]);
        let took = brain.step(self, cx, dx, dz);
        let committed = self.tac.as_ref().is_some_and(|t| t.state == "windup" || t.state == "dash");
        if took && (!detouring || self.fleeing_left > 0.0 || committed) {
            return;
        }
        self.tac_dir = None;
        if self.do_ranged_attack(cx.host, dx, dz) {
            return;
        }
        if detouring {
            if !within_yaw(self.yaw, dx, dz, MOVE_YAW_GATE_DEG) {
                self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
                self.moving = false;
                return;
            }
            self.moving = true;
            return;
        }
        let distance = if self.avoid_obstacles_timer <= 0.0 && self.in_sight {
            self.dist
        } else {
            m::hypot3(dx, self.destination[1] - self.feet[1], dz)
        };
        if distance <= self.stop_distance {
            self.moving = false;
            if !within_yaw(self.yaw, dx, dz, STOP_YAW_GATE_DEG) {
                self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
            }
            return;
        }
        if !within_yaw(self.yaw, dx, dz, MOVE_YAW_GATE_DEG) {
            self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
            self.moving = false;
            return;
        }
        self.moving = true;
    }

    /// `update(dt, playerFeet, senses, paralyzed, paused)`: the fixed-step body of one frame.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        cx: &mut Cx,
        brain: &mut dyn Brain,
        dt: f64,
        player: [f64; 3],
        senses: Option<&mut Senses>,
        paralyzed: bool,
        paused: bool,
    ) {
        self.update_with(cx, brain, &mut Classic, dt, player, senses, paralyzed, paused);
    }

    /// `update`, with a subclass's seam (src/ai/enhancedMotor.js) and its per-step tail.
    #[allow(clippy::too_many_arguments)]
    pub fn update_with<S: Seam + StepTail>(
        &mut self,
        cx: &mut Cx,
        brain: &mut dyn Brain,
        seam: &mut S,
        dt: f64,
        player: [f64; 3],
        mut senses: Option<&mut Senses>,
        paralyzed: bool,
        paused: bool,
    ) {
        if let Some((feet, yaw)) = cx.host.seat() {
            self.feet = feet;
            self.yaw = yaw;
            self.vel_y = 0.0;
            self.moving = false;
            self.is_grounded = true;
            self.acc = 0.0;
            return;
        }
        self.acc += m::min(dt, MAX_FRAME_DT);
        while self.acc >= FIXED_DT {
            self.acc -= FIXED_DT;
            self.step(cx, brain, seam, FIXED_DT, player, senses.as_deref_mut(), paralyzed, paused);
            seam.after_step(self, cx, brain, FIXED_DT);
            self.height_adjust(FIXED_DT);
        }
    }

    /// `_heightAdjust(dt)`: HeightAdjust, the door crouch.
    pub fn height_adjust(&mut self, dt: f64) {
        if !self.reset_height && self.collided_sides && self.height > DOOR_CROUCHING_HEIGHT {
            self.controller_height = DOOR_CROUCHING_HEIGHT;
            self.reset_height = true;
            self.height_change_timer = HEIGHT_CHANGE_SECONDS;
        } else if self.reset_height && self.height_change_timer <= 0.0 {
            self.controller_height = self.height;
            self.reset_height = false;
        }
        if self.reset_height && self.height_change_timer > 0.0 {
            self.height_change_timer -= dt;
        }
    }

    /// One Move, its flags kept (`isGrounded`; `collidedSides` is false: dfo-motor's MoveOut does not carry
    /// src/player/collider.js's `sides`).
    fn mv(&mut self, c: &Collider, d: [f64; 3], on_ground: bool) -> bool {
        let r = c.move_feet_with(&mut self.feet, d, self.controller_height, true, FOE_KEEPS_FLOOR, false, on_ground);
        self.is_grounded = r.grounded;
        // shortcut: src/player/collider.js move's `sides` is not in dfo-motor's MoveOut, so HeightAdjust never triggers here; read it once the collider carries it.
        self.collided_sides = false;
        r.grounded
    }

    fn knockback_step(&mut self, cx: &mut Cx, dt: f64, ticks: u32) {
        if self.knockback_speed > kb(KNOCKBACK_STORE_CAP) {
            self.knockback_speed = kb(KNOCKBACK_STORE_CAP);
        }
        self.hurt_knock = self.knockback_speed > kb(KNOCKBACK_HURT_THRESHOLD);
        let sp = m::min(self.knockback_speed, kb(KNOCKBACK_MOTION_CAP));
        let d = self.knockback_dir.unwrap_or([0.0; 3]);
        let (mx, my_raw, mz) = (d[0] * sp * dt, d[1] * sp * dt, d[2] * sp * dt);
        let c = cx.collider;
        if self.swims {
            let water = cx.host.water_surface_y(self.feet[0], self.feet[2]);
            let center = self.feet[1] + self.centre_offset;
            if let Some(w) = water.filter(|w| center < *w) {
                let mut my = my_raw;
                if my > 0.0 && center + WATER_HEAD_MARGIN >= w {
                    my = 0.0;
                }
                self.mv(c, [mx, my, mz], false);
            }
        } else if self.flies || self.levitating {
            if self.flies && !self.levitating {
                self.vel_y -= GRAVITY * dt;
            } else {
                self.vel_y = 0.0;
            }
            let g = self.mv(c, [mx, my_raw + self.vel_y * dt, mz], false);
            if g {
                self.vel_y = 0.0;
            }
            self.track_fall(g);
        } else {
            self.vel_y -= GRAVITY * dt;
            let g = self.mv(c, [mx, self.vel_y * dt, mz], false);
            if g {
                self.vel_y = 0.0;
            }
            self.track_fall(g);
        }
        self.knockback_speed -= f64::from(ticks) * kb(KNOCKBACK_DECAY_PER_CLASSIC);
        if self.knockback_speed < 0.0 {
            self.knockback_speed = 0.0;
        }
        self.rest_grounded = false;
    }

    /// `flee(fromFeet, seconds, pace)`: frightened off - its target dropped, it runs.
    pub fn flee(&mut self, cx: &mut Cx, brain: &mut dyn Brain, from: [f64; 3], seconds: f64, pace: f64) {
        brain.break_windup(self, cx);
        self.flee_start(from, seconds, pace);
    }

    /// `flee`'s body, past the wind-up break.
    pub fn flee_start(&mut self, from: [f64; 3], seconds: f64, pace: f64) {
        self.flee_from = Some(from);
        self.fleeing_left = seconds;
        self.flee_pace = if pace > 0.0 { pace } else { 1.0 };
        self.tac_dir = None;
        self.tac_speed = 1.0;
        self.target = None;
        self.secondary_target = None;
        self.moving = false;
        self.avoid_obstacles_timer = 0.0;
        self.can_act = false;
        self.in_sight = false;
        self.detected = false;
        self.just_encountered = false;
    }

    fn follow_wanted(&mut self, host: &mut dyn MotorHost) -> bool {
        let f = self.follow.unwrap_or_default();
        let Some(leader) = host.leader_feet() else { return self.target.is_none() };
        let leash = f.leash.unwrap_or(FOLLOW_LEASH);
        let home = m::hypot2(leader[0] - self.feet[0], leader[2] - self.feet[2]);
        if self.returning {
            if home <= f.stop.unwrap_or(FOLLOW_STOP) + FOLLOW_SLACK {
                self.returning = false;
            } else {
                self.drop_targets();
                return true;
            }
        }
        let Some(t) = self.target.as_ref() else { return true };
        let tf = t.foe.map(|b| b.feet).or(t.feet);
        if home > leash || tf.is_some_and(|tf| m::hypot2(tf[0] - leader[0], tf[2] - leader[2]) > leash) {
            self.returning = home > leash;
            self.drop_targets();
            return true;
        }
        self.predicted_target_pos.is_none() || self.give_up_timer <= 0.0
    }

    fn drop_targets(&mut self) {
        self.target = None;
        self.secondary_target = None;
        self.target_senses = None;
        self.last_known_target_pos = None;
        self.predicted_target_pos = None;
    }

    fn follow_ticks(&mut self, cx: &mut Cx, seam: &mut dyn Seam, ticks: u32, dt: f64) {
        let Some(leader) = cx.host.leader_feet() else {
            self.moving = false;
            return;
        };
        let f = self.follow.unwrap_or_default();
        let d = m::hypot2(leader[0] - self.feet[0], leader[2] - self.feet[2]);
        let stop = f.stop.unwrap_or(FOLLOW_STOP);
        if d <= stop || (!self.follow_walking && d <= stop + FOLLOW_SLACK) {
            self.follow_walking = false;
            self.moving = false;
            self.follow_pace = 1.0;
            self.crumb = None;
            self.trail_mode = None;
            self.trail_t = 0.0;
            return;
        }
        self.follow_walking = true;
        self.follow_pace = if d > FOLLOW_RUN_M { FOLLOW_RUN_PACE } else { 1.0 };
        let goal = match seam.follow_goal(self, cx, leader, dt) {
            Some(g) => g,
            None => self.follow_goal(cx, leader, dt),
        };
        self.destination = [goal[0], leader[1], goal[2]];
        let aim = if self.avoid_obstacles_timer > 0.0 { self.detour_destination } else { self.destination };
        let (dx, dz) = (aim[0] - self.feet[0], aim[2] - self.feet[2]);
        for _ in 0..ticks {
            if !within_yaw(self.yaw, dx, dz, MOVE_YAW_GATE_DEG) {
                self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
            }
        }
        self.moving = within_yaw(self.yaw, dx, dz, FOLLOW_YAW_GATE_DEG);
    }

    /// `_followGoal(leader, dt)`, the classic answer: the trail, the nearest crumb, else the leader.
    pub fn follow_goal(&mut self, cx: &mut Cx, leader: [f64; 3], dt: f64) -> [f64; 3] {
        if let Some(g) = self.trail_goal(cx, leader, dt) {
            return g;
        }
        self.nearest_crumb(cx).unwrap_or(leader)
    }

    fn clear_line(&self, c: &Collider, to: [f64; 3]) -> bool {
        if !((to[1] - self.feet[1]).abs() <= FOLLOW_SIGHT_DY) {
            return false;
        }
        let (dx, dz) = (to[0] - self.feet[0], to[2] - self.feet[2]);
        let d = m::hypot2(dx, dz);
        if d <= FOLLOW_CRUMB_REACH {
            return true;
        }
        let ce = self.centre();
        let p1 = [ce[0], ce[1] - self.height * OBSTACLE_P1_BELOW_CENTRE, ce[2]];
        let p2 = [p1[0], p1[1] + m::min(self.height, DOOR_CROUCHING_HEIGHT) / 2.0, p1[2]];
        !(c.capsule_cast(p1, p2, FOLLOW_SIGHT_RADIUS, [dx / d, 0.0, dz / d], d, CAST_SAMPLES).dist
            < d - FOLLOW_CRUMB_REACH)
    }

    /// `_trailGoal(leader, dt)`: the trail's answer, or `None` when it has none.
    pub fn trail_goal(&mut self, cx: &mut Cx, leader: [f64; 3], dt: f64) -> Option<[f64; 3]> {
        let trail = cx.host.leader_trail().filter(|t| !t.is_empty());
        let Some(trail) = trail else {
            self.trail_mode = None;
            self.crumb = None;
            return None;
        };
        // shortcut: the JS finds its crumb by identity; equal crumbs are found by value here, first match.
        let i: i64 = self.crumb.and_then(|c| trail.iter().position(|p| *p == c)).map_or(-1, |p| p as i64);
        if self.trail_mode == Some(TrailMode::Crumb) && i < 0 {
            self.trail_mode = None;
            self.crumb = None;
            self.trail_t = 0.0;
        }
        self.trail_t -= dt;
        if self.trail_t > 0.0 {
            return match self.trail_mode {
                Some(TrailMode::Leader) => Some(leader),
                Some(TrailMode::Crumb) => Some(self.crumb_from(&trail, i, leader)),
                None => None,
            };
        }
        self.trail_t = FOLLOW_SIGHT_S;
        if self.clear_line(cx.collider, leader) {
            self.trail_mode = Some(TrailMode::Leader);
            self.crumb = None;
            return Some(leader);
        }
        let len = trail.len() as i64;
        let stride = m::max(1.0, m::ceil((len - 1 - i.max(0)) as f64 / FOLLOW_SIGHT_TRIES)) as i64;
        let (mut j, mut n) = (len - 1, 0.0);
        while j > i && n < FOLLOW_SIGHT_TRIES {
            let p = trail[j as usize];
            if m::hypot2(p[0] - self.feet[0], p[2] - self.feet[2]) <= FOLLOW_CRUMB_FAR
                && self.clear_line(cx.collider, p)
            {
                self.trail_mode = Some(TrailMode::Crumb);
                self.crumb = Some(p);
                return Some(self.crumb_from(&trail, j, leader));
            }
            j -= stride;
            n += 1.0;
        }
        if i >= 0 {
            return Some(self.crumb_from(&trail, i, leader));
        }
        self.trail_mode = None;
        self.crumb = None;
        None
    }

    fn crumb_from(&mut self, trail: &[[f64; 3]], i: i64, leader: [f64; 3]) -> [f64; 3] {
        let mut i = i.max(0) as usize;
        while i < trail.len() && m::hypot2(trail[i][0] - self.feet[0], trail[i][2] - self.feet[2]) <= FOLLOW_CRUMB_REACH
        {
            i += 1;
        }
        if i >= trail.len() {
            self.trail_mode = Some(TrailMode::Leader);
            self.crumb = None;
            return leader;
        }
        self.trail_mode = Some(TrailMode::Crumb);
        self.crumb = Some(trail[i]);
        trail[i]
    }

    /// `_nearestCrumb()`: lost, the nearest crumb inside FOLLOW_CRUMB_FAR.
    pub fn nearest_crumb(&mut self, cx: &mut Cx) -> Option<[f64; 3]> {
        let trail = cx.host.leader_trail().filter(|t| !t.is_empty())?;
        let (mut best, mut bd) = (-1i64, FOLLOW_CRUMB_FAR);
        for (j, p) in trail.iter().enumerate() {
            let d = m::hypot2(p[0] - self.feet[0], p[2] - self.feet[2]);
            if d < bd {
                bd = d;
                best = j as i64;
            }
        }
        if best < 0 {
            return None;
        }
        let leader = cx.host.leader_feet().unwrap_or(trail[trail.len() - 1]);
        Some(self.crumb_from(&trail, best, leader))
    }

    fn classic_ticks_of(&mut self, dt: f64) -> u32 {
        let mut ticks = 0;
        self.classic_timer += dt;
        while self.classic_timer >= CLASSIC_UPDATE_INTERVAL {
            self.classic_timer -= CLASSIC_UPDATE_INTERVAL;
            ticks += 1;
        }
        ticks
    }

    fn flee_step(&mut self, cx: &mut Cx, dt: f64, paralyzed: bool) {
        self.fleeing_left -= dt;
        self.clock += dt;
        let ticks = self.classic_ticks_of(dt);
        let knocked = self.knockback_speed > 0.0;
        self.can_act = false;
        self.in_sight = false;
        self.detected = false;
        self.update_detour_timers(dt, !paralyzed && !knocked);
        self.hurt_knock = false;
        if knocked {
            self.knockback_step(cx, dt, ticks);
            return;
        }
        let from = self.flee_from.unwrap_or(self.feet);
        let (mut ax, mut az) = (self.feet[0] - from[0], self.feet[2] - from[2]);
        let al = m::hypot2(ax, az);
        if al > 1e-6 {
            ax /= al;
            az /= al;
        } else {
            ax = m::sin(self.yaw);
            az = m::cos(self.yaw);
        }
        self.destination = [self.feet[0] + ax * FLEE_AIM, self.feet[1], self.feet[2] + az * FLEE_AIM];
        let aim = if self.avoid_obstacles_timer > 0.0 { self.detour_destination } else { self.destination };
        let (dx, dz) = (aim[0] - self.feet[0], aim[2] - self.feet[2]);
        for _ in 0..ticks {
            if within_yaw(self.yaw, dx, dz, MOVE_YAW_GATE_DEG) {
                self.moving = true;
            } else {
                self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
                self.moving = false;
            }
        }
        if paralyzed {
            self.moving = false;
        }
        let pace = self.flee_pace;
        self.walk_step(cx, dt, pace);
    }

    /// `walkTo(point, { pace })`: a walk to a mark.
    pub fn walk_to(&mut self, point: [f64; 3], pace: f64) {
        self.walk_goal = Some(point);
        self.pace = pace;
        self.walk_arrived = false;
        self.moving = false;
    }

    fn walk_goal_step(&mut self, cx: &mut Cx, dt: f64, paralyzed: bool) {
        self.clock += dt;
        let ticks = self.classic_ticks_of(dt);
        let knocked = self.knockback_speed > 0.0;
        self.can_act = false;
        self.in_sight = false;
        self.detected = false;
        self.update_detour_timers(dt, !paralyzed && !knocked);
        self.hurt_knock = false;
        if knocked {
            self.knockback_step(cx, dt, ticks);
            return;
        }
        let g = self.walk_goal.unwrap_or(self.feet);
        let left = m::hypot2(g[0] - self.feet[0], g[2] - self.feet[2]);
        if left <= WALK_ARRIVE_M {
            self.walk_goal = None;
            self.walk_arrived = true;
            self.moving = false;
            self.walk_step(cx, dt, 1.0);
            return;
        }
        self.destination = g;
        let aim = if self.avoid_obstacles_timer > 0.0 { self.detour_destination } else { self.destination };
        let (dx, dz) = (aim[0] - self.feet[0], aim[2] - self.feet[2]);
        for _ in 0..ticks {
            let facing = within_yaw(self.yaw, dx, dz, MOVE_YAW_GATE_DEG);
            if !facing {
                self.yaw = turn_towards(self.yaw, dx, dz, CLASSIC_TURN_DEG);
            }
            self.moving = facing;
        }
        if paralyzed {
            self.moving = false;
        }
        let pace = self.pace;
        self.walk_step(cx, dt, pace);
    }

    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        cx: &mut Cx,
        brain: &mut dyn Brain,
        seam: &mut dyn Seam,
        dt: f64,
        player: [f64; 3],
        mut senses: Option<&mut Senses>,
        paralyzed: bool,
        paused: bool,
    ) {
        if self.fleeing_left > 0.0 {
            self.flee_step(cx, dt, paralyzed);
            return;
        }
        if self.walk_goal.is_some() {
            self.walk_goal_step(cx, dt, paralyzed);
            return;
        }
        let knocked = self.knockback_speed > 0.0 && !paused;
        let now = brain.now();
        let staggered = self.stagger_until > 0.0 && now < self.stagger_until;
        self.staggered = staggered;
        let overreached = self.overreach_until > 0.0 && now < self.overreach_until;
        self.overreached = overreached;
        let locked = staggered || overreached || (self.roar_until > 0.0 && now < self.roar_until);
        self.clock += dt;
        self.update_detour_timers(dt, !paralyzed && !knocked && !locked);
        let armed = senses.as_ref().is_some_and(|s| s.targeting.is_some());
        self.armed_targeting = armed;
        self.player_height =
            senses.as_ref().and_then(|s| s.player_height).or(self.seat_height).unwrap_or(CAPSULE_HEIGHT);
        let mut ticks = 0;
        self.classic_timer += dt;
        while self.classic_timer >= CLASSIC_UPDATE_INTERVAL {
            self.classic_timer -= CLASSIC_UPDATE_INTERVAL;
            ticks += 1;
            self.classic_senses(player, senses.as_deref());
            if let Some(t) = senses.as_mut().and_then(|s| s.targeting.as_mut()) {
                t(self, player, dt);
            }
            if !armed || self.target.is_some() {
                self.classic_post_target(senses.as_deref_mut(), cx.host);
            }
        }
        self.target_pos_predict = ticks > 0;
        self.target_pos_predict_timer = if ticks > 0 { 0.0 } else { self.target_pos_predict_timer + dt };
        let mut target_feet = Some(player);
        if armed {
            self.target_candidate = self.target.clone();
            target_feet = self.target.as_ref().map(|t| {
                if t.is_player {
                    t.feet.unwrap_or(player)
                } else {
                    t.foe.map_or(player, |f| f.feet)
                }
            });
        } else {
            self.target_candidate = None;
        }
        self.target_is_local_player = !armed || self.target.as_ref().is_some_and(|t| t.is_player && !t.is_peer);
        let foe_target = armed && self.target.as_ref().is_some_and(|t| !t.is_player);
        self.can_act = !paralyzed && !knocked && !locked && (self.is_hostile || foe_target);
        if !self.can_act || paused {
            self.tac_skipped = true;
        }
        if !self.can_act && self.tac.as_ref().is_some_and(|t| !t.state.is_empty()) && !locked {
            brain.break_windup(self, cx);
        }
        match target_feet {
            None => {
                self.in_sight = false;
                self.detected = false;
            }
            Some(tf) => self.senses(tf, senses, cx),
        }
        self.handle_no_action(foe_target);
        if self.detected {
            self.give_up_timer = GIVE_UP_TICKS;
        }
        let follows =
            self.follow.is_some() && !paralyzed && !paused && !knocked && !locked && self.follow_wanted(cx.host);
        for _ in 0..ticks {
            if !self.detected && self.give_up_timer > 0.0 {
                self.give_up_timer -= 1.0;
            }
            if self.can_act && !follows {
                self.classic_tick(cx, brain, seam, target_feet.unwrap_or(player), paused);
            }
        }
        if paralyzed || paused || locked || !(self.is_hostile || foe_target) {
            self.moving = false;
        }
        self.following = follows;
        if follows {
            self.follow_ticks(cx, seam, ticks, dt);
        }
        self.hurt_knock = false;
        if knocked {
            self.knockback_step(cx, dt, ticks);
            return;
        }
        let c = cx.collider;
        if self.swims {
            self.rest_grounded = false;
            if paralyzed || !self.moving {
                return;
            }
            let water = cx.host.water_surface_y(self.feet[0], self.feet[2]);
            let center = self.feet[1] + self.centre_offset;
            let Some(w) = water.filter(|w| center < *w) else { return };
            let d = self.dir3(self.destination);
            self.obstacle_check(cx, d);
            self.fall_check(c, d);
            if self.fall_detected || self.obstacle_detected {
                self.detour_if_due(cx, d);
                return;
            }
            let sp = self.speed(cx.host);
            let mut my = d[1] * sp * dt;
            if my > 0.0 && center + WATER_HEAD_MARGIN >= w {
                my = 0.0;
            }
            self.mv(c, [d[0] * sp * dt, my, d[2] * sp * dt], false);
            return;
        }
        if (self.flies && !paralyzed) || self.levitating {
            self.vel_y = 0.0;
            self.rest_grounded = false;
            if !self.moving {
                self.last_grounded_y = self.feet[1];
                return;
            }
            let mut d = self.dir3(self.destination);
            if self.flies && !self.following && self.avoid_obstacles_timer <= 0.0 && d[1] < 0.0 {
                let hit = c.raycast(self.centre(), [0.0, -1.0, 0.0], self.height / 2.0 + FLYER_FLOOR_CLEARANCE, false);
                if hit.is_finite() {
                    d[1] = FLYER_FLOOR_LIFT;
                }
            }
            self.obstacle_check(cx, d);
            self.fall_check(c, d);
            if self.fall_detected || self.obstacle_detected {
                self.detour_if_due(cx, d);
                self.last_grounded_y = self.feet[1];
                return;
            }
            let sp = self.speed(cx.host);
            self.mv(c, [d[0] * sp * dt, d[1] * sp * dt, d[2] * sp * dt], false);
            self.last_grounded_y = self.feet[1];
            return;
        }
        let pace = if self.following { self.follow_pace } else { 1.0 };
        self.walk_step(cx, dt, pace);
    }

    fn walk_step(&mut self, cx: &mut Cx, dt: f64, pace: f64) {
        if !self.moving && self.rest_grounded {
            return;
        }
        self.vel_y -= GRAVITY * dt;
        let dy = self.vel_y * dt;
        let (mut dxm, mut dzm) = (0.0, 0.0);
        if self.moving {
            let dir2d = match self.tac_dir {
                Some(t) => [t[0], 0.0, t[1]],
                None => [m::sin(self.yaw), 0.0, m::cos(self.yaw)],
            };
            self.obstacle_check(cx, dir2d);
            self.fall_check(cx.collider, dir2d);
            if self.fall_detected || self.obstacle_detected {
                if self.tac_dir.is_some() {
                    self.tac_dir = None;
                    self.tac_blocked = true;
                    self.moving = false;
                } else {
                    self.detour_if_due(cx, dir2d);
                }
            } else {
                let share = if self.tac_dir.is_some() { self.tac_speed } else { 1.0 };
                let sp = self.speed(cx.host) * share * pace;
                dxm = dir2d[0] * sp * dt;
                dzm = dir2d[2] * sp * dt;
            }
        }
        let on = self.is_grounded;
        let g = self.mv(cx.collider, [dxm, dy, dzm], on);
        if g {
            self.vel_y = 0.0;
        }
        self.track_fall(g);
        self.rest_grounded = !self.moving && g;
    }

    fn track_fall(&mut self, grounded: bool) {
        if grounded {
            if self.airborne {
                let drop = self.last_grounded_y - self.feet[1];
                if drop > FALL_DAMAGE_THRESHOLD {
                    self.landed_fall = drop;
                }
                self.airborne = false;
            }
            self.last_grounded_y = self.feet[1];
        } else {
            self.airborne = true;
        }
    }

    /// `_dir3(point)`: the unit direction from the feet to `point`.
    pub fn dir3(&self, p: [f64; 3]) -> [f64; 3] {
        let (dx, dy, dz) = (p[0] - self.feet[0], p[1] - self.feet[1], p[2] - self.feet[2]);
        let l = nz(m::hypot3(dx, dy, dz));
        [dx / l, dy / l, dz / l]
    }

    /// `resumeLive()`: the motor resumes live from a puppet's pose.
    pub fn resume_live(&mut self) {
        self.target = None;
        self.secondary_target = None;
        self.target_senses = None;
        self.last_known_target_pos = None;
        self.old_last_known_target_pos = None;
        self.predicted_target_pos = None;
        self.predicted_target_pos_without_lead = None;
        self.last_had_los_timer = 0.0;
        self.give_up_timer = 0.0;
        self.classic_target_update_timer = 0.0;
        self.stand_afresh();
    }

    /// `_standAfresh()`: what the motor held of where it stood, forgotten.
    pub fn stand_afresh(&mut self) {
        self.last_grounded_y = self.feet[1];
        self.airborne = false;
        self.vel_y = 0.0;
        self.landed_fall = 0.0;
        self.destination = self.feet;
        self.detour_destination = self.feet;
        self.obstacle_detected = false;
        self.fall_detected = false;
        self.found_upward_slope = false;
        self.found_door = false;
        self.avoid_obstacles_timer = 0.0;
        self.checking_clockwise_timer = 0.0;
        self.did_clockwise_check = false;
        self.last_time_was_stuck = f64::NEG_INFINITY;
        self.acc = 0.0;
        self.knockback_speed = 0.0;
        self.hurt_knock = false;
        self.moving = false;
        self.rest_grounded = false;
        self.crumb = None;
        self.trail_mode = None;
        self.trail_t = 0.0;
        self.controller_height = self.height;
        self.collided_sides = false;
        self.reset_height = false;
        self.height_change_timer = 0.0;
    }

    /// `holdFrame()`: a frame the host holds this foe on senses nothing.
    pub fn hold_frame(&mut self) {
        self.in_sight = false;
        self.detected = false;
        self.would_be_spawned = false;
    }

    /// `offsetOrigin(offset)`: a floating-origin recentre moves every world position the motor holds. The JS's
    /// aliases (the predicted position is the last known one) move once; here each is its own copy, moved once.
    pub fn offset_origin(&mut self, o: [f64; 3]) {
        let add = |p: &mut [f64; 3]| {
            p[0] += o[0];
            p[1] += o[1];
            p[2] += o[2];
        };
        add(&mut self.feet);
        add(&mut self.destination);
        add(&mut self.detour_destination);
        for p in [
            &mut self.last_known_target_pos,
            &mut self.old_last_known_target_pos,
            &mut self.predicted_target_pos,
            &mut self.predicted_target_pos_without_lead,
            &mut self.flee_from,
        ]
        .into_iter()
        .flatten()
        {
            add(p);
        }
        self.last_grounded_y += o[1];
        if let Some(head) = self.tac.as_mut().and_then(|t| t.dash.as_mut()).map(|d| &mut d.head) {
            head[0] += o[0];
            head[1] += o[2];
        }
        self.crumb = None;
        self.trail_mode = None;
        self.trail_t = 0.0;
    }

    /// `_clock`.
    pub fn clock(&self) -> f64 {
        self.clock
    }
}

/// What a subclass runs after each fixed step (src/ai/enhancedMotor.js `_step`'s tail).
pub trait StepTail {
    fn after_step(&mut self, _ai: &mut EnemyAi, _cx: &mut Cx, _brain: &mut dyn Brain, _dt: f64) {}
}
impl StepTail for Classic {}

/// `Math.sign`.
fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
