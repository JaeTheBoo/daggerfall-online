//! The player's reach, target picking and hand rules (`src/combat/playerWeapon.js`), the swing gesture's trail
//! (WeaponManager's Gesture, PlayerWeapon.gesture), the third-person spine's aim factor (`src/combat/spineAim.js`
//! spinePitchFactor) and the rig muzzle's point math (`src/combat/rigMuzzle.js`).
//!
//! The blow's damage (calculateAttackDamage) is not here: resolveHit's selection is, and the damage it then rolls is a
//! client-decided outcome (see the crate's CLIENT-DECIDES list).

use crate::gun::{GunMachine, GunState};
use dfo_motor::jsmath;
use std::f64::consts::PI;

/// `DEFAULT_WEAPON_REACH` (WeaponManager.cs:35).
pub const DEFAULT_WEAPON_REACH: f64 = 2.25;
/// `SPHERE_CAST_RADIUS` (WeaponManager.cs:51).
pub const SPHERE_CAST_RADIUS: f64 = 0.25;
/// `WEAPON_REACH`: how far a melee swing reaches.
pub const WEAPON_REACH: f64 = DEFAULT_WEAPON_REACH + SPHERE_CAST_RADIUS;

/// A strike's terms (`SWING_MODS`, FormulaHelper.CalculateSwingModifiers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingMod {
    /// Added to the blow's damage.
    pub damage: f64,
    /// Added to its chance to hit.
    pub to_hit: f64,
}

/// `SWING_MODS[state]`; None for a state with no entry (Idle).
pub fn swing_mods(state: &str) -> Option<SwingMod> {
    let (damage, to_hit) = match state {
        "StrikeUp" => (-4.0, 10.0),
        "StrikeDownRight" => (-2.0, 5.0),
        "StrikeDownLeft" => (2.0, -5.0),
        "StrikeDown" => (4.0, -10.0),
        "StrikeLeft" | "StrikeRight" => (0.0, 0.0),
        _ => return None,
    };
    Some(SwingMod { damage, to_hit })
}

/// `playerAttackOptions`'s terms: the machine state's swing modifiers, `{0, 0}` for none.
pub fn attack_terms(machine_state: &str) -> SwingMod {
    swing_mods(machine_state).unwrap_or(SwingMod { damage: 0.0, to_hit: 0.0 })
}

/// `playerMeleeCanHit`: within reach, in view and in clear sight.
pub fn player_melee_can_hit(dist: f64, in_view: bool, los_clear: bool) -> bool {
    dist <= WEAPON_REACH && in_view && los_clear
}

/// `USING_RIGHT_HAND_TEXT`.
pub const USING_RIGHT_HAND_TEXT: &str = "Using weapon in right hand.";
/// `USING_LEFT_HAND_TEXT`.
pub const USING_LEFT_HAND_TEXT: &str = "Using weapon in left hand.";

/// `usingRightHandFromSaveVars`: the classic save's byte, true when it says the left hand.
pub fn using_right_hand_from_save_vars(using_left_hand_weapon: bool) -> bool {
    !using_left_hand_weapon
}

/// What the hit rules read of one foe.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FoeView {
    /// The foe is dead.
    pub dead: bool,
    /// It has an entity (a body the formula can roll on).
    pub has_entity: bool,
    /// Its entity's team is the player's allies (`'PlayerAlly'`).
    pub ally: bool,
    /// It has an AI.
    pub has_ai: bool,
    /// Its AI's `isHostile`: Some(false) at peace with the player.
    pub hostile: Option<bool>,
    /// A puppet another player's machine runs.
    pub puppet: bool,
    /// Its AI's `detected`: Some(false) has not noticed the player.
    pub detected: Option<bool>,
    /// A Watchful revenant: never unaware.
    pub watchful: bool,
    /// The game server rolls its blows (the `served` door).
    pub served: bool,
    /// A player's body (a rival or a duel): a technique never meets it.
    pub player_body: bool,
    /// The host's sight test: distance.
    pub dist: f64,
    /// The host's sight test: in the view.
    pub in_view: bool,
    /// The host's sight test: line of sight clear.
    pub los_clear: bool,
}

/// `friendlyProtected`: with the friendly protection setting on, an ally or a foe at peace is passed over.
pub fn friendly_protected(foe: &FoeView, protection: bool) -> bool {
    protection && (foe.ally || (foe.has_ai && foe.hostile == Some(false)))
}

/// `foeUnaware`: a foe that has not noticed the player (never a puppet, never a Watchful revenant).
pub fn foe_unaware(foe: &FoeView) -> bool {
    foe.has_ai && !foe.puppet && foe.detected == Some(false) && !foe.watchful
}

/// A technique's blow as resolveHit reads it: whether it strikes the nearest alone, and its own reach test.
pub struct TechniqueReach<'a> {
    /// `single`: the one blow goes to the nearest foe it reaches.
    pub single: bool,
    /// `blowReaches(blow, foe, sight)` for foe `i`.
    pub reaches: &'a dyn Fn(usize) -> bool,
}

/// One foe a swing strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struck {
    /// Its index in the foes given.
    pub index: usize,
    /// The game server rolls the blow: the page lands nothing.
    pub served: bool,
}

/// resolveHit's selection: every unprotected foe in reach (a technique's own reach for one that is no player's
/// body), a `single` technique's nearest alone, and when nothing was struck the nearest protected foe in reach.
pub fn swing_targets(foes: &[FoeView], technique: Option<&TechniqueReach>, protection: bool) -> Vec<Struck> {
    let mut out = Vec::new();
    let tech_on = |f: &FoeView| technique.is_some() && !f.player_body;
    let mut protected_in_reach: Vec<(usize, f64)> = Vec::new();
    let mut singles: Vec<(usize, f64)> = Vec::new();
    for (i, foe) in foes.iter().enumerate() {
        if foe.dead || !foe.has_entity {
            continue;
        }
        let plain = player_melee_can_hit(foe.dist, foe.in_view, foe.los_clear);
        let reach = match technique {
            Some(t) if tech_on(foe) => (t.reaches)(i),
            _ => plain,
        };
        if !reach {
            continue;
        }
        if friendly_protected(foe, protection) {
            if !tech_on(foe) || plain {
                protected_in_reach.push((i, foe.dist));
            }
            continue;
        }
        if technique.is_some_and(|t| t.single) && tech_on(foe) {
            singles.push((i, foe.dist));
            continue;
        }
        out.push(Struck { index: i, served: foe.served });
    }
    if let Some(i) = nearest(&mut singles) {
        out.push(Struck { index: i, served: foes[i].served });
    }
    if out.is_empty() {
        if let Some(i) = nearest(&mut protected_in_reach) {
            out.push(Struck { index: i, served: foes[i].served });
        }
    }
    out
}

/// The first of the nearest (a stable sort by distance, as Array.prototype.sort is).
fn nearest(list: &mut [(usize, f64)]) -> Option<usize> {
    list.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    list.first().map(|p| p.0)
}

/// `RELOAD_EPS_MS`: a reload this close to its end is ended.
pub const RELOAD_EPS_MS: f64 = 1e-6;

/// `settleReload`: a gun reloading within RELOAD_EPS_MS of its end is made ready, by its own step.
pub fn settle_reload(g: Option<&mut GunMachine>) {
    if let Some(g) = g {
        if g.state == GunState::Cooling && g.cooldown_ms - g.cooled_ms() <= RELOAD_EPS_MS {
            g.cool = g.cooldown_ms;
            g.step(0.0);
        }
    }
}

/// The player's hands as WeaponManager holds them: the used hand, the shield, each hand's item (by the caller's id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    /// The right hand is the one in use (the lead, with both hands up).
    pub using_right_hand: bool,
    /// A shield is worn in the left hand.
    pub holding_shield: bool,
    /// The right hand's item.
    pub right: Option<u64>,
    /// The left hand's item (None for a shield).
    pub left: Option<u64>,
    /// A pose was just restored: the next update keeps the hand.
    pub hand_restored: bool,
}

impl Default for Hands {
    fn default() -> Self {
        Hands { using_right_hand: true, holding_shield: false, right: None, left: None, hand_restored: false }
    }
}

/// What toggling the hand did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toggle {
    /// The popup line.
    pub message: &'static str,
    /// Both hands up: the exchange in progress ends (the last hand and its end are forgotten).
    pub ends_exchange: bool,
    /// The equip countdown billed for the switch (BowLeftHandWithSwitching), 0 for none.
    pub bill: f64,
}

/// `BOW_SWITCH_DIVISOR` (WeaponManager.cs:45).
// same constant as swing::BOW_SWITCH_DIVISOR (weaponStates.js); the parent may point this at it
pub const BOW_SWITCH_DIVISOR: f64 = 1.7;

impl Hands {
    /// `updateHands`: the hands' items; a shield in the left hand forces the right hand. A change moves an empty
    /// hand in use to a lone weapon (followHeldHand), unless a pose was just restored.
    pub fn update(&mut self, right: Option<u64>, left: Option<u64>, left_is_shield: bool) {
        self.holding_shield = false;
        let mut left = left;
        if left.is_some() && left_is_shield {
            self.using_right_hand = true;
            self.holding_shield = true;
            left = None;
        }
        let changed = right != self.right || left != self.left;
        let restored = self.hand_restored;
        self.hand_restored = false;
        self.right = right;
        self.left = left;
        if changed && !restored {
            self.follow_held_hand();
        }
    }

    /// `followHeldHand`: an empty hand in use gives way to the other when it holds a weapon; answers whether it moved.
    pub fn follow_held_hand(&mut self) -> bool {
        if self.using_right_hand && self.right.is_none() && self.left.is_some() {
            self.using_right_hand = false;
            return true;
        }
        if !self.using_right_hand && self.left.is_none() && self.right.is_some() {
            self.using_right_hand = true;
            return true;
        }
        false
    }

    /// `toggleHand`: None while the right hand is used with a shield worn. `two_handed` both hands up (fists or a
    /// pair); `bow_switching` the BowLeftHandWithSwitching setting; `right_delay`/`left_delay` each hand's
    /// equipDelayFor (0 for an empty hand).
    pub fn toggle(
        &mut self,
        two_handed: bool,
        bow_switching: bool,
        right_delay: f64,
        left_delay: f64,
    ) -> Option<Toggle> {
        if self.using_right_hand && self.holding_shield {
            return None;
        }
        self.using_right_hand = !self.using_right_hand;
        let message = if self.using_right_hand { USING_RIGHT_HAND_TEXT } else { USING_LEFT_HAND_TEXT };
        let mut bill = 0.0;
        if bow_switching && !two_handed {
            let mut delay = 0.0;
            if self.right.is_some() {
                delay += right_delay - 500.0;
            }
            if self.left.is_some() {
                delay += left_delay - 500.0;
            }
            if delay > 0.0 {
                bill = delay / BOW_SWITCH_DIVISOR;
            }
        }
        Some(Toggle { message, ends_exchange: two_handed, bill })
    }
}

/// `MAX_GESTURE_SECONDS`: the gesture trail's window.
// same constant as swing::MAX_GESTURE_SECONDS (weaponStates.js); the parent may point this at it
pub const MAX_GESTURE_SECONDS: f64 = 1.0;

/// `gestureDirection`: a drag's angle (degrees, screen-up positive) in 15-degree sections.
// same law as swing::gesture_direction (weaponStates.js); the parent may point this at it
fn gesture_direction(angle_deg: f64) -> &'static str {
    let mut a = angle_deg % 360.0;
    if a < 0.0 {
        a += 360.0;
    }
    let s = (a / 15.0).ceil();
    if s <= 1.0 || s == 24.0 || s == 0.0 {
        "Right"
    } else if s <= 11.0 {
        "Up"
    } else if s <= 13.0 {
        "Left"
    } else if s <= 17.0 {
        "DownLeft"
    } else if s <= 19.0 {
        "Down"
    } else {
        "DownRight"
    }
}

/// `DIRECTION_TO_STRIKE` (`characters/anims.js`): a mouse direction's strike.
pub fn direction_to_strike(direction: &str) -> Option<&'static str> {
    Some(match direction {
        "Down" => "StrikeDown",
        "DownLeft" => "StrikeDownLeft",
        "Left" => "StrikeLeft",
        "Right" => "StrikeRight",
        "DownRight" => "StrikeDownRight",
        "Up" | "UpLeft" | "UpRight" => "StrikeUp",
        _ => return None,
    })
}

/// `CLICK_ATTACK_DIRECTIONS` (WeaponManager.cs:343).
// same table as swing::CLICK_ATTACK_DIRECTIONS (weaponStates.js); the parent may point this at it
pub const CLICK_ATTACK_DIRECTIONS: [&str; 6] = ["UpRight", "Left", "Right", "DownLeft", "Down", "DownRight"];

/// `_rollClickStrike`: a click's strike for one roll in [0, 1).
pub fn roll_click_strike(roll: f64) -> &'static str {
    let i = (roll * CLICK_ATTACK_DIRECTIONS.len() as f64).floor();
    let i = if (0.0..6.0).contains(&i) { i as usize } else { 0 };
    direction_to_strike(CLICK_ATTACK_DIRECTIONS[i]).unwrap_or("StrikeUp")
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct GesturePoint {
    t: f64,
    dx: f64,
    dy: f64,
    mag: f64,
}

/// The melee swing's input (PlayerWeapon.gesture for a weapon that is no bow): the drag trail in swing mode 0, the
/// click in modes 1 and 2.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gesture {
    points: Vec<GesturePoint>,
    /// The trail's vector sum, x.
    pub gx: f64,
    /// The trail's vector sum, y.
    pub gy: f64,
    /// The trail's length.
    pub travel: f64,
    /// The trail's clock.
    pub now: f64,
    /// A drag is being tracked.
    pub tracking: bool,
    /// The button was held last frame (modes 1 and 2).
    pub click_held: bool,
}

/// What the swing input reads each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GestureInput {
    /// The pointer's move this frame.
    pub dx: f64,
    /// The pointer's move this frame (screen down positive).
    pub dy: f64,
    /// The attack button is held.
    pub held: bool,
    /// The frame's seconds.
    pub dt: f64,
    /// The screen's longest side.
    pub longest_dim: f64,
    /// Settings WeaponAttackThreshold.
    pub attack_threshold: f64,
    /// Settings WeaponSwingMode: 0 drag, 1 click, 2 click or hold.
    pub swing_mode: i64,
    /// A roll in [0, 1) for a click's direction (drawn only when a click strikes).
    pub roll: f64,
}

impl Gesture {
    /// `_gestureClear`.
    pub fn clear(&mut self) {
        self.points.clear();
        self.gx = 0.0;
        self.gy = 0.0;
        self.travel = 0.0;
    }

    /// `_gestureAdd`: old points leave the sliding window, the move joins; answers the sum.
    pub fn add(&mut self, dx: f64, dy: f64, dt: f64) -> [f64; 2] {
        self.now += dt;
        let mut old = 0;
        for p in &self.points {
            if self.now - p.t <= MAX_GESTURE_SECONDS {
                continue;
            }
            old += 1;
            self.gx -= p.dx;
            self.gy -= p.dy;
            self.travel -= p.mag;
        }
        self.points.drain(..old);
        let mag = jsmath::hypot2(dx, dy);
        self.points.push(GesturePoint { t: self.now, dx, dy, mag });
        self.gx += dx;
        self.gy += dy;
        self.travel += mag;
        [self.gx, self.gy]
    }

    /// One frame of PlayerWeapon.gesture for a melee weapon: the strike the input asks for, or None. The caller
    /// then starts it on the machine (`_attack`), which may still refuse it.
    pub fn step(&mut self, i: GestureInput) -> Option<&'static str> {
        if i.swing_mode != 0 {
            let rise = i.held && !self.click_held;
            self.click_held = i.held;
            if !i.held || !(rise || i.swing_mode == 2) {
                self.clear();
                return None;
            }
            return Some(roll_click_strike(i.roll));
        }
        self.click_held = false;
        if !i.held {
            self.tracking = false;
            self.clear();
            return None;
        }
        if !self.tracking {
            self.tracking = true;
            self.clear();
        }
        let sum = self.add(i.dx, i.dy, i.dt);
        if self.travel / i.longest_dim < i.attack_threshold {
            return None;
        }
        let angle = (jsmath::atan2(-sum[1], sum[0]) * 180.0) / PI;
        let strike = direction_to_strike(gesture_direction(angle));
        self.clear();
        strike
    }
}

/// `MW_WEAPON_TYPE` (`formats/morrowind/mwFirstPerson.js`): Morrowind's weapon types by number.
pub mod mw_weapon_type {
    /// PickProbe.
    pub const PICK_PROBE: i64 = -4;
    /// HandToHand.
    pub const HAND_TO_HAND: i64 = -3;
    /// Spell.
    pub const SPELL: i64 = -2;
    /// None.
    pub const NONE: i64 = -1;
    /// MarksmanBow.
    pub const MARKSMAN_BOW: i64 = 9;
    /// MarksmanCrossbow.
    pub const MARKSMAN_CROSSBOW: i64 = 10;
    /// MarksmanThrown.
    pub const MARKSMAN_THROWN: i64 = 11;
    /// Arrow.
    pub const ARROW: i64 = 12;
    /// Bolt.
    pub const BOLT: i64 = 13;
}

/// `MW_WEAPON_CLASS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MwWeaponClass {
    /// Melee (0).
    Melee,
    /// Ranged (1).
    Ranged,
    /// Thrown (2).
    Thrown,
    /// Ammo (3).
    Ammo,
}

/// `weaponClass`: a Morrowind weapon type's class (Melee for anything unknown).
pub fn mw_weapon_class(weapon_type: i64) -> MwWeaponClass {
    match weapon_type {
        9 | 10 => MwWeaponClass::Ranged,
        11 => MwWeaponClass::Thrown,
        12 | 13 => MwWeaponClass::Ammo,
        _ => MwWeaponClass::Melee,
    }
}

/// What spinePitchFactor reads (`-1` for a time that is absent, as the JS's getTextKeyTime answers).
#[derive(Clone, Debug, PartialEq)]
pub struct SpineAim {
    /// The upper body's state name.
    pub upper: String,
    /// The stance's MW weapon type.
    pub weapon_type: i64,
    /// The weapon group playing.
    pub group: Option<String>,
    /// Its playhead.
    pub time: f64,
    /// The "start" key's time.
    pub start_time: f64,
    /// The "min attack" key's time.
    pub min_attack_time: f64,
    /// The playing section's completion.
    pub completion: f64,
}

impl Default for SpineAim {
    fn default() -> Self {
        SpineAim {
            upper: "None".into(),
            weapon_type: mw_weapon_type::NONE,
            group: None,
            time: -1.0,
            start_time: -1.0,
            min_attack_time: -1.0,
            completion: 0.0,
        }
    }
}

/// `spinePitchFactor` (character.cpp:1868-1895): how much of the actor's pitch the spine carries, 0..1.
pub fn spine_pitch_factor(s: &SpineAim) -> f64 {
    let cls = mw_weapon_class(s.weapon_type);
    let aiming = matches!(s.upper.as_str(), "AttackWindUp" | "AttackRelease" | "AttackEnd" | "Casting");
    if !aiming || (cls != MwWeaponClass::Ranged && cls != MwWeaponClass::Thrown) {
        return 0.0;
    }
    let random_group = matches!(
        s.group.as_deref().unwrap_or(""),
        "attack1" | "attack2" | "attack3" | "swimattack1" | "swimattack2" | "swimattack3"
    );
    if s.upper == "AttackWindUp" && !random_group {
        if s.start_time <= s.time && s.time < s.min_attack_time {
            return (s.time - s.start_time) / (s.min_attack_time - s.start_time);
        }
        return 1.0;
    }
    if s.upper == "AttackEnd" {
        return if s.weapon_type == mw_weapon_type::MARKSMAN_CROSSBOW {
            jsmath::max(0.0, 1.0 - s.completion * 10.0)
        } else {
            1.0 - s.completion
        };
    }
    1.0
}

/// `farthestVertexIndex`: the vertex farthest from the piece's origin in packed xyz, or -1 for none.
pub fn farthest_vertex_index(source: &[f64]) -> i64 {
    let mut best = -1i64;
    let mut best_d = -1.0;
    let mut i = 0;
    while i + 2 < source.len() {
        let d = source[i] * source[i] + source[i + 1] * source[i + 1] + source[i + 2] * source[i + 2];
        if d > best_d {
            best_d = d;
            best = (i / 3) as i64;
        }
        i += 3;
    }
    best
}

/// `transformPoint` (`world/mat4.js`): a column-major 4x4 on a point.
fn transform_point(m: &[f64; 16], x: f64, y: f64, z: f64) -> [f64; 3] {
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

/// A lens-local offset in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensOffset {
    /// Right of the eye.
    pub right: f64,
    /// Up.
    pub up: f64,
    /// Ahead.
    pub forward: f64,
}

/// `viewOffsetOf`: a rig-space point through the arm's model and view, in metres along the lens.
pub fn view_offset_of(point: [f64; 3], model: &[f64; 16], view: &[f64; 16], units_per_metre: f64) -> LensOffset {
    let [x, y, z] = transform_point(model, point[0], point[1], point[2]);
    let vx = view[0] * x + view[4] * y + view[8] * z + view[12];
    let vy = view[1] * x + view[5] * y + view[9] * z + view[13];
    let vz = view[2] * x + view[6] * y + view[10] * z + view[14];
    LensOffset { right: vx / units_per_metre, up: vy / units_per_metre, forward: -vz / units_per_metre }
}

/// `worldPointOf`: a rig-space point through the body's model matrix.
pub fn world_point_of(point: [f64; 3], model: &[f64; 16]) -> [f64; 3] {
    transform_point(model, point[0], point[1], point[2])
}
