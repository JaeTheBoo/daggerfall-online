//! The two hands: which hand strikes, dual wield and bare fists, the guard and the running pump, a gun in one hand of
//! a pair, and the free hand that casts.
//!
//! Ports `src/combat/twoHands/handsLaw.js`, `twoHands/mixedArm.js` and the rules of `twoHands/spellHand.js`. The
//! drawing in `twoHands.js` and `mirrorRig.js` is the other thread's. `diverse` ports the sprite-file pick of
//! `src/combat/diverseWeapons/diverseWeapons.js`. Held to the JS by `conformance/combat_hands.fixture.mjs`.
//!
//! JS numbers that can be NaN stay `f64` here and every `Math.min`/`Math.max` goes through `dfo_motor::jsmath`, so
//! a bad input lands where the JS lands.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod diverse;

use dfo_motor::camera::round;
use dfo_motor::jsmath;

/// A hand: `L` the left, `R` the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// The left hand.
    L,
    /// The right hand.
    R,
}

impl Hand {
    /// The JS's word for the hand: `"L"` or `"R"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Hand::L => "L",
            Hand::R => "R",
        }
    }
}

/// How the hands fight (`HANDS_MODE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandsMode {
    /// One weapon, or a weapon and a shield: the lead hand strikes.
    Single,
    /// Both hands bare (or in hand wraps): the fists take turns.
    Fists,
    /// Two one-handed weapons: a pair.
    Dual,
}

impl HandsMode {
    /// The JS's word: `"single"`, `"fists"` or `"dual"`.
    pub fn as_str(self) -> &'static str {
        match self {
            HandsMode::Single => "single",
            HandsMode::Fists => "fists",
            HandsMode::Dual => "dual",
        }
    }
}

/// The weapon types a pair may hold (`DUAL_TYPES`): every one-handed melee weapon.
pub const DUAL_TYPES: [i64; 12] = [0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
/// The gun types a pair may hold (`DUAL_GUN_TYPES`).
pub const DUAL_GUN_TYPES: [i64; 2] = [19, 20];
/// `ItemHands.Both`.
const HANDS_BOTH: i64 = 4;
/// The hand wraps' template (`characters/handWrapsIds.js` HAND_WRAPS_TEMPLATE): the fists' weapon.
pub const HAND_WRAPS_TEMPLATE: i64 = 563;

/// What one hand holds, as the hands' law reads it (`HandDesc`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandDesc {
    /// Whether the hand holds an item at all.
    pub item: bool,
    /// The held item's template, if it has one (hand wraps are 563).
    pub template_index: Option<i64>,
    /// Whether the item is a shield.
    pub shield: bool,
    /// The item's `ItemHands` (4 = both hands), if known.
    pub hands: Option<i64>,
    /// The item's weapon type (`fpsWeapon.js` WEAPON_TYPES), if known.
    pub weapon_type: Option<i64>,
}

fn is_hand_wraps(h: Option<&HandDesc>) -> bool {
    h.is_some_and(|h| h.item && h.template_index == Some(HAND_WRAPS_TEMPLATE))
}

/// Whether a hand's item may be one of a pair (`dualEligible`).
pub fn dual_eligible(h: Option<&HandDesc>) -> bool {
    let Some(h) = h else { return false };
    let t = h.weapon_type;
    h.item
        && !h.shield
        && h.hands != Some(HANDS_BOTH)
        && t.is_some_and(|t| DUAL_TYPES.contains(&t) || DUAL_GUN_TYPES.contains(&t))
}

fn dual_gun(h: Option<&HandDesc>) -> bool {
    h.and_then(|h| h.weapon_type).is_some_and(|t| DUAL_GUN_TYPES.contains(&t))
}

/// The hands' mode (`handsModeOf`): a beast's claws or a busy left hand make one hand; two bare hands (or hand
/// wraps) are fists; two eligible weapons are a pair.
pub fn hands_mode_of(right: Option<&HandDesc>, left: Option<&HandDesc>, claws: bool, left_busy: bool) -> HandsMode {
    if claws || left_busy {
        return HandsMode::Single;
    }
    let bare = |h: Option<&HandDesc>| !h.is_some_and(|h| h.item) || is_hand_wraps(h);
    if bare(right) && bare(left) {
        return HandsMode::Fists;
    }
    if dual_eligible(right) && dual_eligible(left) {
        return HandsMode::Dual;
    }
    HandsMode::Single
}

/// `MIXED.RELOAD`: a gun's reload in a mixed pair runs this many times as long.
pub const MIXED_RELOAD: f64 = 2.0;

/// The hand that holds the gun in a pair of one gun and one blade (`gunHandOf`); `None` for any other pair.
pub fn gun_hand_of(right: Option<&HandDesc>, left: Option<&HandDesc>) -> Option<Hand> {
    if !dual_eligible(right) || !dual_eligible(left) {
        return None;
    }
    let (r, l) = (dual_gun(right), dual_gun(left));
    if r == l {
        None
    } else if r {
        Some(Hand::R)
    } else {
        Some(Hand::L)
    }
}

/// Which hand strikes, whether it is a flurry, and whether it is the off hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strike {
    /// The striking hand.
    pub hand: Hand,
    /// A pair's quick follow-up from the raised hand.
    pub flurry: bool,
    /// The off hand of a pair strikes.
    pub off: bool,
}

/// A mixed pair's strike (`mixedStrike`): when the gun hand's turn comes and the gun is not ready, the blade strikes.
pub fn mixed_strike(strike: Strike, gun_hand: Option<Hand>, gun_ready: bool, lead: Hand) -> Strike {
    let Some(gun_hand) = gun_hand else { return strike };
    if strike.hand != gun_hand || gun_ready {
        return strike;
    }
    let hand = other_hand(gun_hand);
    Strike { hand, flurry: false, off: hand != lead }
}

/// Whether a mode uses both hands (`twoHanded`).
pub fn two_handed(mode: HandsMode) -> bool {
    mode == HandsMode::Fists || mode == HandsMode::Dual
}

/// The other hand (`otherHand`).
pub fn other_hand(hand: Hand) -> Hand {
    match hand {
        Hand::L => Hand::R,
        Hand::R => Hand::L,
    }
}

/// Seconds after a strike within which the next is the other hand's (`FLURRY_WINDOW`).
pub const FLURRY_WINDOW: f64 = 0.75;

/// The hand the next strike is thrown with (`strikeHandOf`): `last` the hand of the last strike, `since_last` the
/// seconds since it.
pub fn strike_hand_of(mode: HandsMode, lead: Hand, last: Option<Hand>, since_last: f64) -> Strike {
    if !two_handed(mode) {
        return Strike { hand: lead, flurry: false, off: false };
    }
    let flurry = last.is_some() && since_last <= FLURRY_WINDOW;
    let hand = match (flurry, last) {
        (true, Some(last)) => other_hand(last),
        _ => lead,
    };
    let dual = mode == HandsMode::Dual;
    Strike { hand, flurry: dual && flurry, off: dual && hand != lead }
}

/// A strike seen in the mirror (`mirrorStrike`): left and right swap, the rest stay.
pub fn mirror_strike(state: &str) -> &str {
    match state {
        "StrikeLeft" => "StrikeRight",
        "StrikeRight" => "StrikeLeft",
        "StrikeDownLeft" => "StrikeDownRight",
        "StrikeDownRight" => "StrikeDownLeft",
        s => s,
    }
}

/// A mirrored quad's texture corners (`MIRROR_UV`): `[u0, v0, u1, v1]`.
pub const MIRROR_UV: [f64; 4] = [1.0, 0.0, 0.0, 1.0];

/// A rectangle's `x` mirrored across a frame `width` wide that starts at `x0` (`mirrorRect`); its other fields stay.
pub fn mirror_rect_x(x: f64, w: f64, width: f64, x0: f64) -> f64 {
    x0 + (x0 + width) - (x + w)
}

/// Whether a hand is drawn on the screen's left (`handOnLeft`): a left-handed player's hands cross.
pub fn hand_on_left(hand: Hand, left_handed: bool) -> bool {
    (hand == Hand::L) != left_handed
}

/// The arm each melee record of the bare hands' art paints, by DFU's state index (`MELEE_PAINTED_ARM`).
pub const MELEE_PAINTED_ARM: [Hand; 7] = [Hand::R, Hand::L, Hand::R, Hand::L, Hand::R, Hand::R, Hand::L];

/// DFU's state index (`fpsWeapon.js` STATE_INDEX); 0 (Idle) for a name it does not know.
pub fn state_index(state: &str) -> usize {
    match state {
        "StrikeDown" => 1,
        "StrikeDownLeft" => 2,
        "StrikeLeft" => 3,
        "StrikeRight" => 4,
        "StrikeDownRight" => 5,
        "StrikeUp" => 6,
        _ => 0,
    }
}

/// The arm a state's record paints (`twoHands.js` painted): the bare hands' own two arms, the right arm for any
/// weapon.
pub fn painted_side(state: &str, fists: bool) -> Hand {
    if fists {
        MELEE_PAINTED_ARM[state_index(state)]
    } else {
        Hand::R
    }
}

/// The state a hand's picture draws and whether in the mirror (`strikePicture`). `painted` answers the arm a state's
/// record paints (see [`painted_side`]).
pub fn strike_picture(hand: Hand, state: &str, left_handed: bool, painted: impl Fn(&str) -> Hand) -> (&str, bool) {
    let side = if hand_on_left(hand, left_handed) { Hand::L } else { Hand::R };
    if painted(state) == side {
        return (state, false);
    }
    let ms = mirror_strike(state);
    (ms, painted(ms) != side)
}

/// `DUAL.FLURRY_FROM_FRAME`: a flurry's blow starts from the raised hand's frame.
pub const DUAL_FLURRY_FROM_FRAME: f64 = 1.0;
/// `DUAL.OFF_DAMAGE`: the off hand's share of a blow.
pub const DUAL_OFF_DAMAGE: f64 = 0.8;
/// `DUAL.OFF_TO_HIT`: the off hand's to-hit at Agility 50.
pub const DUAL_OFF_TO_HIT: f64 = -5.0;
/// `DUAL.OFF_TO_HIT_PER_AGILITY`.
pub const DUAL_OFF_TO_HIT_PER_AGILITY: f64 = 0.1;
/// `DUAL.OFF_TO_HIT_MIN`.
pub const DUAL_OFF_TO_HIT_MIN: f64 = -10.0;
/// `DUAL.OFF_TO_HIT_MAX`.
pub const DUAL_OFF_TO_HIT_MAX: f64 = 0.0;
/// `DUAL.OFF_WEIGHT`: the off hand feels its weapon this many times as heavy.
pub const DUAL_OFF_WEIGHT: f64 = 1.5;

/// The off hand's to-hit (`offHandToHit`); a non-finite Agility reads 50. The game server runs it too.
pub fn off_hand_to_hit(agility: f64) -> f64 {
    let a = if agility.is_finite() { agility } else { 50.0 };
    let t = DUAL_OFF_TO_HIT + round((a - 50.0) * DUAL_OFF_TO_HIT_PER_AGILITY);
    jsmath::max(DUAL_OFF_TO_HIT_MIN, jsmath::min(DUAL_OFF_TO_HIT_MAX, t))
}

// same law as swing::swing_heft (weaponStates.js); the parent may point this at it
fn swing_heft(weight_kg: f64, strength: f64) -> f64 {
    const FREE_KG: f64 = 2.5;
    const PER_KG: f64 = 0.045;
    const MAX: f64 = 0.35;
    let w = jsmath::max(0.0, if weight_kg.is_finite() { weight_kg } else { 0.0 });
    let s = jsmath::max(0.0, jsmath::min(100.0, if strength.is_finite() { strength } else { 50.0 }));
    let load = (w * (150.0 - s)) / 100.0;
    1.0 + jsmath::min(MAX, jsmath::max(0.0, (load - FREE_KG) * PER_KG))
}

// same constant as swing::SWING_FRAME_MAX (weaponStates.js); the parent may point this at it
const SWING_FRAME_MAX: f64 = 0.4;

/// JS `x || 0`: NaN reads 0.
fn or_zero(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

/// How much slower the off hand's weapon swings than the lead hand's (`offHandBurden`).
pub fn off_hand_burden(weight_kg: f64, strength: f64) -> f64 {
    let w = or_zero(weight_kg);
    swing_heft(w * DUAL_OFF_WEIGHT, strength) / swing_heft(w, strength)
}

/// The ticks an off-hand blow holds at its end and the fraction carried to the next (`offHandHold`).
pub fn off_hand_hold(burden: f64, ticks: f64, tick: f64, carry: f64) -> (f64, f64) {
    let most = if tick > 0.0 { jsmath::max(1.0, SWING_FRAME_MAX / tick) } else { 1.0 };
    let owed = jsmath::max(0.0, (jsmath::min(burden, most) - 1.0) * ticks) + jsmath::max(0.0, or_zero(carry));
    let hold = (owed + 1e-9).floor();
    (hold, jsmath::max(0.0, owed - hold))
}

/// The off hand's share of a blow (`offHandDamage`): 80%, at least 1; a blow of nothing stays as it was.
pub fn off_hand_damage(damage: f64) -> f64 {
    if !(damage > 0.0) {
        return damage;
    }
    jsmath::max(1.0, round(damage * DUAL_OFF_DAMAGE))
}

/// `GUARD.IN`: pixels the idle hand moves toward the middle while the other strikes.
pub const GUARD_IN: f64 = 10.0;
/// `GUARD.DOWN`: pixels it drops.
pub const GUARD_DOWN: f64 = 9.0;
/// `GUARD.LOWER`: a weapon's drop, as a share of its height.
pub const GUARD_LOWER: f64 = 0.12;
/// `GUARD.IN_TAU`.
pub const GUARD_IN_TAU: f64 = 0.05;
/// `GUARD.OUT_TAU`.
pub const GUARD_OUT_TAU: f64 = 0.14;
/// `GUARD.BOUNCE_PX`.
pub const GUARD_BOUNCE_PX: f64 = 1.6;
/// `GUARD.BOUNCE_HZ`.
pub const GUARD_BOUNCE_HZ: f64 = 1.15;

/// `v` eased toward `target` with time constant `tau` over `dt` (`easeTo`); no `tau` jumps there.
pub fn ease_to(v: f64, target: f64, tau: f64, dt: f64) -> f64 {
    if !(tau > 0.0) {
        return target;
    }
    v + (target - v) * (1.0 - jsmath::exp(-jsmath::max(0.0, dt) / tau))
}

/// The guard's weight this frame (`guardStep`): up while the other hand strikes, down after.
pub fn guard_step(g: f64, other_striking: bool, dt: f64) -> f64 {
    if other_striking {
        ease_to(g, 1.0, GUARD_IN_TAU, dt)
    } else {
        ease_to(g, 0.0, GUARD_OUT_TAU, dt)
    }
}

/// The guarding hand's offset `[x, y]` in pixels (`guardOffset`): `side_left` the screen side it is drawn on,
/// `height` a weapon's drawn height (`None` or non-finite for a bare fist).
pub fn guard_offset(g: f64, side_left: bool, time: f64, bounce: f64, hand: Hand, height: Option<f64>) -> [f64; 2] {
    let to_mid = if side_left { 1.0 } else { -1.0 };
    let phase = if hand == Hand::L { std::f64::consts::PI } else { 0.0 };
    let b = if bounce > 0.0 {
        (1.0 - jsmath::cos(time * 2.0 * std::f64::consts::PI * GUARD_BOUNCE_HZ + phase)) * GUARD_BOUNCE_PX * bounce
    } else {
        0.0
    };
    let height = height.filter(|h| h.is_finite());
    let down = height.map_or(GUARD_DOWN, |h| GUARD_LOWER * h);
    [if height.is_some() { 0.0 } else { to_mid * GUARD_IN * g }, down * g + b]
}

/// `PAIR_SPREAD.MIN`: the least share of the half-screen a pair is spread.
pub const PAIR_SPREAD_MIN: f64 = 0.04;
/// `PAIR_SPREAD.GAP`: the gap kept between the two inner edges.
pub const PAIR_SPREAD_GAP: f64 = 0.04;
/// `PAIR_SPREAD.MAX`.
pub const PAIR_SPREAD_MAX: f64 = 0.2;
/// `PAIR_SPREAD.TAU`.
pub const PAIR_SPREAD_TAU: f64 = 0.12;

fn atan(x: f64) -> f64 {
    // fdlibm's atan2 answers atan(y) itself for x == 1, which is V8's Math.atan.
    jsmath::atan2(x, 1.0)
}

/// The angle a pair is turned apart so their inner edges keep the gap (`pairSpreadAngle`). `inner_at(a)` answers
/// the two inner edges `(L, R)` at angle `a`, or `None` for nothing to measure.
pub fn pair_spread_angle(mut inner_at: impl FnMut(f64) -> Option<(f64, f64)>, fov: f64) -> f64 {
    let tan = jsmath::tan(fov / 2.0);
    let share = |k: f64| atan(k * 2.0 * tan);
    let gap = 2.0 * atan(PAIR_SPREAD_GAP * tan);
    let mut clear = |a: f64| match inner_at(a) {
        None => true,
        Some((l, r)) => !l.is_finite() || !r.is_finite() || l + r >= gap,
    };
    let (mut lo, mut hi) = (share(PAIR_SPREAD_MIN), share(PAIR_SPREAD_MAX));
    if clear(lo) {
        return lo;
    }
    if !clear(hi) {
        return hi;
    }
    for _ in 0..24 {
        let m = (lo + hi) / 2.0;
        if clear(m) {
            hi = m;
        } else {
            lo = m;
        }
    }
    hi
}

/// Metres of one running stride (`RUN_STEP_M`).
pub const RUN_STEP_M: f64 = 2.5;
/// `RUN_PUMP.ARM_STATE`: the record the pumping arm is drawn from.
pub const RUN_PUMP_ARM_STATE: &str = "StrikeDownLeft";
/// `RUN_PUMP.ARM_FRAME`.
pub const RUN_PUMP_ARM_FRAME: f64 = 1.0;
/// `RUN_PUMP.DROP`.
pub const RUN_PUMP_DROP: f64 = 1.05;
/// `RUN_PUMP.IN`.
pub const RUN_PUMP_IN: f64 = 0.06;
/// `RUN_PUMP.OUT`.
pub const RUN_PUMP_OUT: f64 = 0.03;
/// `RUN_PUMP.SWAP`.
pub const RUN_PUMP_SWAP: f64 = 0.5;
/// `RUN_PUMP.IN_TAU`.
pub const RUN_PUMP_IN_TAU: f64 = 0.12;
/// `RUN_PUMP.OUT_TAU`.
pub const RUN_PUMP_OUT_TAU: f64 = 0.16;
/// `RUN_PUMP.PUNCH_TAU`.
pub const RUN_PUMP_PUNCH_TAU: f64 = 0.04;
/// `RUN_PUMP.MIN_SPEED`: the least speed that pumps the arms.
pub const RUN_PUMP_MIN_SPEED: f64 = 1.0;
/// `RUN_PUMP.CATCH`.
pub const RUN_PUMP_CATCH: f64 = 0.5;
/// `RUN_PUMP.AIR_GRACE`: seconds aloft the pump is kept.
pub const RUN_PUMP_AIR_GRACE: f64 = 0.6;

/// The stride phase of the head bob's timer (`runPhaseOfBob`).
pub fn run_phase_of_bob(timer: f64) -> f64 {
    timer - std::f64::consts::PI / 2.0
}

fn stride_step(speed: f64, dt: f64) -> f64 {
    (jsmath::max(0.0, or_zero(speed)) * jsmath::max(0.0, dt) * std::f64::consts::PI) / RUN_STEP_M
}

/// The stride phase after `dt` at `speed` (`runPhaseStep`).
pub fn run_phase_step(phase: f64, speed: f64, dt: f64) -> f64 {
    (phase + stride_step(speed, dt)) % (2.0 * std::f64::consts::PI)
}

/// The stride phase following the head bob (`runPhaseFollow`): it catches up within a share of a frame's stride.
pub fn run_phase_follow(phase: f64, bob: f64, speed: f64, dt: f64, fresh: bool) -> f64 {
    if !bob.is_finite() {
        return run_phase_step(phase, speed, dt);
    }
    if fresh || !phase.is_finite() {
        return bob;
    }
    let walk = stride_step(speed, dt);
    let (lo, hi) = (walk * (1.0 - RUN_PUMP_CATCH), walk * (1.0 + RUN_PUMP_CATCH));
    let turn = 2.0 * std::f64::consts::PI;
    let off = bob - phase - turn * round((bob - phase) / turn);
    if off >= lo && off <= hi {
        return bob;
    }
    (phase + jsmath::min(hi, jsmath::max(lo, off))) % turn
}

/// Whether the running hands stay up (`runHandsKept`): wanted, or aloft a moment after they were.
pub fn run_hands_kept(wanted: bool, aloft: bool, was_wanted: bool, air_seconds: f64) -> bool {
    wanted || (aloft && was_wanted && air_seconds <= RUN_PUMP_AIR_GRACE)
}

/// What the running hands read of the player (`runHandsWanted`'s options).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunState {
    /// Running.
    pub running: bool,
    /// Standing still.
    pub standing: bool,
    /// On the ground (the JS's default is true).
    pub grounded: bool,
    /// Crouching.
    pub crouching: bool,
    /// Riding.
    pub riding: bool,
    /// Swimming.
    pub swimming: bool,
    /// Climbing.
    pub climbing: bool,
    /// Ground speed.
    pub speed: f64,
    /// Both hands empty.
    pub empty_hands: bool,
    /// Attacking.
    pub attacking: bool,
}

impl Default for RunState {
    fn default() -> Self {
        RunState {
            running: false,
            standing: false,
            grounded: true,
            crouching: false,
            riding: false,
            swimming: false,
            climbing: false,
            speed: 0.0,
            empty_hands: false,
            attacking: false,
        }
    }
}

/// Whether empty hands pump as the player runs (`runHandsWanted`).
pub fn run_hands_wanted(s: &RunState) -> bool {
    s.running
        && !s.standing
        && s.grounded
        && !s.crouching
        && !s.riding
        && !s.swimming
        && !s.climbing
        && !s.attacking
        && s.empty_hands
        && s.speed >= RUN_PUMP_MIN_SPEED
}

/// One hand's pump at a stride phase (`pumpOf`): pixel shares `dx`, `dy`, the record frame, and the stroke `s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pump {
    /// Across, toward the middle.
    pub dx: f64,
    /// Down.
    pub dy: f64,
    /// The frame of RUN_PUMP_ARM_STATE drawn.
    pub frame: f64,
    /// The stroke, -1 back to 1 forward.
    pub s: f64,
}

/// One hand's pump at stride phase `phase` (`pumpOf`).
pub fn pump_of(phase: f64, hand: Hand) -> Pump {
    let s = jsmath::sin(phase + if hand == Hand::L { std::f64::consts::PI } else { 0.0 });
    let (fwd, back) = (jsmath::max(0.0, s), jsmath::max(0.0, -s));
    Pump {
        dx: RUN_PUMP_IN * fwd - RUN_PUMP_OUT * back,
        dy: (RUN_PUMP_DROP * (1.0 - s)) / 2.0,
        frame: RUN_PUMP_ARM_FRAME,
        s,
    }
}

/// `RUN_3D.TOP`: `[x, y, d]` of a hand at the top of its stroke.
pub const RUN_3D_TOP: [f64; 3] = [0.6, -0.62, 0.42];
/// `RUN_3D.BOTTOM`.
pub const RUN_3D_BOTTOM: [f64; 3] = [0.8, -1.7, 0.38];
/// `RUN_3D.CURL`.
pub const RUN_3D_CURL: f64 = 1.5;

/// One hand's place in the 3D pump (`pumpTarget3D`): `[x, y, d, s]`.
pub fn pump_target_3d(phase: f64, hand: Hand) -> [f64; 4] {
    let s = pump_of(phase, hand).s;
    let f = (s + 1.0) / 2.0;
    let lerp = |a: f64, b: f64| a * (1.0 - f) + b * f;
    [
        lerp(RUN_3D_BOTTOM[0], RUN_3D_TOP[0]),
        lerp(RUN_3D_BOTTOM[1], RUN_3D_TOP[1]),
        lerp(RUN_3D_BOTTOM[2], RUN_3D_TOP[2]),
        s,
    ]
}

/// The running weight this frame (`runWeightStep`).
pub fn run_weight_step(w: f64, wanted: bool, punching: bool, dt: f64) -> f64 {
    if punching {
        return ease_to(w, 0.0, RUN_PUMP_PUNCH_TAU, dt);
    }
    if wanted {
        ease_to(w, 1.0, RUN_PUMP_IN_TAU, dt)
    } else {
        ease_to(w, 0.0, RUN_PUMP_OUT_TAU, dt)
    }
}

// ---- mixedArm.js -------------------------------------------------------------------------------------------------

/// A held piece as the mixed arm reads it: how it is held (`holdAs`) and its weapon type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeldPiece {
    /// `"rifle"`, `"pistol"` or anything else.
    pub hold_as: Option<String>,
    /// The piece's `type`, if it has one.
    pub weapon_type: Option<f64>,
}

/// Whether a piece is held as a gun (`gun/gunHold.js` holdsGun).
pub fn holds_gun(p: Option<&HeldPiece>) -> bool {
    p.and_then(|p| p.hold_as.as_deref()).is_some_and(|h| h == "rifle" || h == "pistol")
}

/// The hand a mixed pair's gun is in (`gunArmOf`).
pub fn gun_arm_of(dual: bool, weapon: Option<&HeldPiece>, off_weapon: Option<&HeldPiece>) -> Option<Hand> {
    if !dual || weapon.is_none() || off_weapon.is_none() {
        return None;
    }
    let (r, l) = (holds_gun(weapon), holds_gun(off_weapon));
    if r == l {
        None
    } else if r {
        Some(Hand::R)
    } else {
        Some(Hand::L)
    }
}

/// The off hand's weapon type a blow is struck with in a mixed pair (`blowTypeOf`).
pub fn blow_type_of(gun_arm: Option<Hand>, hand: Hand, off_type: Option<f64>) -> Option<f64> {
    off_type.filter(|t| gun_arm.is_some() && hand == Hand::L && t.is_finite())
}

/// How a gun is held (`gunHoldOf`): `row` the hand whose piece sets the stance (R the weapon, L the off weapon).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GunHold {
    /// The hand whose piece the stance is read from.
    pub row: Hand,
    /// A pair of guns.
    pub pair: bool,
    /// The one hand the gun stance holds, if only one.
    pub only: Option<Hand>,
    /// A gun held alone.
    pub lone: bool,
}

/// The gun stance (`gunHoldOf`), or `None` when no gun is held.
pub fn gun_hold_of(
    weapon: Option<&HeldPiece>,
    off_weapon: Option<&HeldPiece>,
    dual: bool,
    off_shown: bool,
    spell_hand: bool,
) -> Option<GunHold> {
    let gun_arm = gun_arm_of(dual && off_shown, weapon, off_weapon);
    if gun_arm == Some(Hand::L) {
        return Some(GunHold { row: Hand::L, pair: false, only: Some(Hand::L), lone: false });
    }
    if !holds_gun(weapon) {
        return None;
    }
    if gun_arm == Some(Hand::R) {
        return Some(GunHold { row: Hand::R, pair: false, only: Some(Hand::R), lone: false });
    }
    let pair = dual && off_shown && holds_gun(off_weapon);
    Some(GunHold { row: Hand::R, pair, only: if !pair && spell_hand { Some(Hand::R) } else { None }, lone: !pair })
}

/// The off weapon's type a mixed pair's stance reads (`offStanceTypeOf`).
pub fn off_stance_type_of(weapon: Option<&HeldPiece>, off_weapon: Option<&HeldPiece>) -> Option<f64> {
    gun_arm_of(true, weapon, off_weapon)?;
    off_weapon.and_then(|o| o.weapon_type)
}

/// Whether the gun aim shows as shooting (`gunAimShooting`).
pub fn gun_aim_shooting(attacking: bool, hold: Option<&GunHold>, dual: bool, hand: Option<Hand>) -> bool {
    attacking && !hold.is_some_and(|h| h.only.is_some() && dual && hand != h.only)
}

/// The hand whose piece strikes a blow (`blowWeaponOf`): the off weapon for the left hand when there is one.
pub fn blow_weapon_of(hand: Option<Hand>, has_off_weapon: bool) -> Hand {
    if hand == Some(Hand::L) && has_off_weapon {
        Hand::L
    } else {
        Hand::R
    }
}

/// The piece a muzzle flash comes from (`muzzlePieceOf`), by the pieces' slots: its index, or `None`.
pub fn muzzle_piece_of(slots: &[&str], hand: Hand) -> Option<usize> {
    let find = |s: &str| slots.iter().position(|p| *p == s);
    (if hand == Hand::L { find("offweapon") } else { None }).or_else(|| find("weapon"))
}

// ---- spellHand.js ------------------------------------------------------------------------------------------------

/// The weapon hand and the free hand that casts (`spellHandOf`), or `None` when there is no free hand.
pub fn spell_hand_of(
    lead: Hand,
    right: Option<&HandDesc>,
    left: Option<&HandDesc>,
    left_busy: bool,
) -> Option<(Hand, Hand)> {
    if left_busy {
        return None;
    }
    let weapon_hand = lead;
    let spell_hand = other_hand(weapon_hand);
    let pick = |h: Hand| if h == Hand::R { right } else { left };
    if !dual_eligible(pick(weapon_hand)) {
        return None;
    }
    if pick(spell_hand).is_some_and(|f| f.item) {
        return None;
    }
    Some((weapon_hand, spell_hand))
}

/// The spell hand's live state (`spellHand.js` live), told by the hosts each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellHandLive {
    /// The spell hand is raised.
    pub up: bool,
    /// The spell hand fits this frame.
    pub fits: bool,
    /// The weapon hand is busy.
    pub busy: bool,
    /// A cast waits for the hands.
    pub pending: bool,
}

impl SpellHandLive {
    /// `tellSpellHand`: a raised hand also fits.
    pub fn tell(&mut self, up: bool, fits: bool, busy: bool) {
        self.up = up;
        self.fits = fits || up;
        self.busy = busy;
    }
    /// `tellCastPending`.
    pub fn tell_cast_pending(&mut self, on: bool) {
        self.pending = on;
    }
    /// `spellHandBusy`: the cast waits for the blow.
    pub fn busy(&self) -> bool {
        (self.up || self.fits) && self.busy
    }
}

/// How far the spell hand drops while it guards (`guardDrop`), in pixels of a hand `h` high.
pub fn guard_drop(g: f64, h: f64) -> f64 {
    if g > 0.0 && h > 0.0 {
        g * GUARD_LOWER * h
    } else {
        0.0
    }
}
