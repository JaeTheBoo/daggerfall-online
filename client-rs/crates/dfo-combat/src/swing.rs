//! The weapon machine and the swing's clock: `src/characters/weaponStates.js` (DFU's WeaponManager and FPSWeapon timing
//! with the port's SWING-LAW, BOW-LAW and pace), `src/combat/swingLaw.js` (what the law reads of the weapon in the hand)
//! and the swing laws the two Roleplay & Realism mods register (`src/systems/roleplayRealismItems/rriKits.js` rriAnimTimeOverride, `src/systems/roleplayRealismItems/rriRealism.js`
//! rriMeleeWeaponAnimTime, `src/systems/roleplayRealism/rrInstall.js` and `src/systems/roleplayRealism/rrRealism.js` rrMeleeWeaponAnimTime).
//!
//! The JS machine is a plain object a caller steps every frame; [`WeaponMachine`] is the same record. Its clock asks a
//! [`SwingCtx`]: the JS reads the wielder off its entity (equip table, live Strength, registered pace modifiers); the
//! Rust caller hands those numbers in.

use dfo_motor::jsmath;

/// A state of the weapon machine (FPSWeapon.cs WeaponStates); the index is the anim table's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeaponState {
    /// At rest.
    Idle,
    /// The strike down (a bow's release).
    StrikeDown,
    /// The strike down to the left.
    StrikeDownLeft,
    /// The strike to the left.
    StrikeLeft,
    /// The strike to the right.
    StrikeRight,
    /// The strike down to the right.
    StrikeDownRight,
    /// The strike up (a bow's draw).
    StrikeUp,
}

/// Every state in WEAPON_STATES order.
pub const WEAPON_STATES: [WeaponState; 7] = [
    WeaponState::Idle,
    WeaponState::StrikeDown,
    WeaponState::StrikeDownLeft,
    WeaponState::StrikeLeft,
    WeaponState::StrikeRight,
    WeaponState::StrikeDownRight,
    WeaponState::StrikeUp,
];

impl WeaponState {
    /// The JS name.
    pub fn name(self) -> &'static str {
        match self {
            WeaponState::Idle => "Idle",
            WeaponState::StrikeDown => "StrikeDown",
            WeaponState::StrikeDownLeft => "StrikeDownLeft",
            WeaponState::StrikeLeft => "StrikeLeft",
            WeaponState::StrikeRight => "StrikeRight",
            WeaponState::StrikeDownRight => "StrikeDownRight",
            WeaponState::StrikeUp => "StrikeUp",
        }
    }
    /// The state a JS name names, or None.
    pub fn from_name(s: &str) -> Option<Self> {
        WEAPON_STATES.iter().copied().find(|w| w.name() == s)
    }
    /// The row in an anim table (src/combat/fpsWeapon.js STATE_INDEX).
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Frames a cycle takes in each state, indexed by [`WeaponState::index`].
pub type FrameTable = [i64; 7];

/// FormulaHelper's classicFrameUpdate.
pub const CLASSIC_FRAME_UPDATE: f64 = 980.0;
/// The classic 16 Hz tick: the bow's animation tick.
pub const CLASSIC_UPDATE_INTERVAL: f64 = 0.0625;
/// DFU's frame at Speed 50, the swing law's middle.
pub const SWING_BASE_FRAME: f64 = (3.0 * (115.0 - 50.0)) / CLASSIC_FRAME_UPDATE;
/// The tempo at Speed 0.
pub const SWING_TEMPO_AT_0: f64 = 1.4;
/// The tempo at Speed 100.
pub const SWING_TEMPO_AT_100: f64 = 0.6;
/// The weight any arm carries lightly (kg).
pub const SWING_HEFT_FREE_KG: f64 = 2.5;
/// The swing's cost a kilogram past the free weight.
pub const SWING_HEFT_PER_KG: f64 = 0.045;
/// The most the heft adds.
pub const SWING_HEFT_MAX: f64 = 0.35;
/// The two-handed handling on top of a weapon's kind.
pub const SWING_TWO_HANDED: f64 = 1.06;
/// The shortest frame of a swing (s).
pub const SWING_FRAME_MIN: f64 = 0.09;
/// The longest frame of a swing (s).
pub const SWING_FRAME_MAX: f64 = 0.4;
/// The most every pace modifier together quickens a swing (%).
pub const SWING_PACE_MOST: f64 = 50.0;
/// RRI's weaponBalance: the speed lost per kilogram of felt weight (src/systems/roleplayRealismItems/rriRealism.js SPEED_REDUCTION_FACTOR).
pub const SPEED_REDUCTION_FACTOR: f64 = 3.4;

/// WeaponManager.cs: the longest gesture.
pub const MAX_GESTURE_SECONDS: f64 = 1.0;
/// WeaponManager.cs: the longest a bow is held drawn before it un-draws.
pub const MAX_BOW_HELD_DRAWN_SECONDS: f64 = 10.0;
/// WeaponManager.cs BowSwitchDivisor.
pub const BOW_SWITCH_DIVISOR: f64 = 1.7;
/// WeaponManager.cs resetJoystickSwingRadius.
pub const RESET_JOYSTICK_SWING_RADIUS: f64 = 0.4;
/// A gesture's travel, as a share of the screen's longest side, that starts an attack.
pub const ATTACK_THRESHOLD: f64 = 0.05;
/// DaggerfallMissile.ArmLength.
pub const ARROW_ARM_LENGTH: f64 = 0.9;
/// The equip delay (ms) by the item's equip delay index.
pub const EQUIP_DELAY_TIMES: [f64; 18] = [
    500.0, 700.0, 1200.0, 900.0, 900.0, 1800.0, 1600.0, 1700.0, 1700.0, 3000.0, 3400.0, 2000.0, 2200.0, 2000.0, 2200.0,
    2000.0, 4000.0, 5000.0,
];

/// WeaponBasics: melee strikes are five frames, idle one.
pub const MELEE_NUM_FRAMES: FrameTable = [1, 5, 5, 5, 5, 5, 5];
/// The bow's: idle 1, the release (StrikeDown) 7, the draw 4. The JS table names only those three; the other strikes
/// read its `?? 5`.
pub const BOW_NUM_FRAMES: FrameTable = [1, 7, 5, 5, 5, 5, 4];
/// The Dwarven Thunderlock's: seven on every strike.
pub const THUNDERLOCK_NUM_FRAMES: FrameTable = [1, 7, 7, 7, 7, 7, 7];
/// The quickest melee swing (s): five frames at the shortest frame.
pub const SWING_FLOOR_S: f64 = 5.0 * SWING_FRAME_MIN;
/// The melee hit frame.
pub const HIT_FRAME_MELEE: i64 = 2;
/// The share of a melee strike its blow lands at.
pub const MELEE_HIT_SHARE: f64 = HIT_FRAME_MELEE as f64 / 5.0;
/// The bow's loose frame.
pub const HIT_FRAME_BOW: i64 = 5;
/// The bow's twang frame.
pub const BOW_SOUND_FRAME: i64 = 4;
/// The bow's fully drawn frame, where a draw holds.
pub const BOW_DRAWN_HOLD_FRAME: i64 = 3;
/// FPSWeapon.cs: the unarmed strike to the left's own eight-tick frame list.
pub const LEFT_UNARMED_ANIMS: [i64; 8] = [0, 1, 2, 3, 4, 2, 1, 0];
/// The click attack's random draw (WeaponManager.cs:343).
pub const CLICK_ATTACK_DIRECTIONS: [&str; 6] = ["UpRight", "Left", "Right", "DownLeft", "Down", "DownRight"];

use crate::view::weapon_types as weapon_type;

/// The tempo at a Speed (held to 0..100; a Speed that is no number reads as 50).
pub fn swing_tempo(speed: f64) -> f64 {
    let s = jsmath::max(0.0, jsmath::min(100.0, if speed.is_finite() { speed } else { 50.0 }));
    1.0 + ((50.0 - s) / 100.0) * (SWING_TEMPO_AT_0 - SWING_TEMPO_AT_100)
}

/// The heft: a weapon's base weight against Strength.
pub fn swing_heft(weight_kg: f64, strength: f64) -> f64 {
    let w = jsmath::max(0.0, if weight_kg.is_finite() { weight_kg } else { 0.0 });
    let str = jsmath::max(0.0, jsmath::min(100.0, if strength.is_finite() { strength } else { 50.0 }));
    let load = (w * (150.0 - str)) / 100.0;
    1.0 + jsmath::min(SWING_HEFT_MAX, jsmath::max(0.0, (load - SWING_HEFT_FREE_KG) * SWING_HEFT_PER_KG))
}

/// SWING_HANDLING's row for a weapon type, or None where the table has none.
pub fn handling_row(weapon_type: i64) -> Option<f64> {
    Some(match weapon_type {
        0 | 1 => 1.0,
        2 | 3 => 0.97,
        4 | 5 => 0.9,
        6 | 7 => 1.03,
        8 | 9 => 1.05,
        10 | 11 => 1.06,
        12 | 13 => 1.05,
        15 | 16 => 0.9,
        _ => return None,
    })
}

/// A short blade's handling: the Dagger's row.
pub const SWING_SHORT_BLADE: f64 = 0.9;

/// The handling: each weapon's own tempo apart from its weight.
pub fn swing_handling(weapon_type: i64, two_handed: bool, short_blade: bool) -> f64 {
    let base = if short_blade { SWING_SHORT_BLADE } else { handling_row(weapon_type).unwrap_or(1.0) };
    base * if two_handed { SWING_TWO_HANDED } else { 1.0 }
}

/// Seconds a frame of a melee swing at an effective Speed, with the weapon's heft and handling.
pub fn swing_frame_seconds(speed: f64, heft: f64, handling: f64) -> f64 {
    jsmath::max(SWING_FRAME_MIN, jsmath::min(SWING_FRAME_MAX, SWING_BASE_FRAME * swing_tempo(speed) * heft * handling))
}

/// DFU's classic line: seconds a frame at a live Speed.
pub fn classic_frame_seconds(live_speed: f64) -> f64 {
    (3.0 * (115.0 - live_speed)) / CLASSIC_FRAME_UPDATE
}

/// The weapon in the hand, as src/combat/swingLaw.js and the two mods read it off the equip table.
#[derive(Clone, Debug, PartialEq)]
pub struct HandWeapon {
    /// Its template's base weight (kg).
    pub weight: f64,
    /// It takes both hands (src/characters/equipTable.js ITEM_HANDS.Both).
    pub two_handed: bool,
    /// The family it swings with (src/combat/technique/techniqueRoster.js techniqueFamily), e.g. "shortBlade".
    pub family: Option<String>,
}

/// Which law answers GetMeleeWeaponAnimTime for a known wielder: the port's own, or a mod's registered override.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimLaw {
    /// No override answers: SWING-LAW.
    Port,
    /// Roleplay & Realism: Items' weaponBalance is on (src/systems/roleplayRealismItems/rriKits.js rriAnimTimeOverride).
    ItemsBalance,
    /// Roleplay & Realism's weaponSpeed is on and Items' weaponBalance off (src/systems/roleplayRealism/rrInstall.js).
    RealismSpeed,
}

/// The wielder the swing's clock reads (the JS `ctx.entity` and what is read off it).
#[derive(Clone, Debug, PartialEq)]
pub struct Wielder {
    /// The live Strength (src/systems/statMods.js liveStat).
    pub strength: f64,
    /// The weapon in the swinging hand, None for an empty hand.
    pub item: Option<HandWeapon>,
    /// What each registered pace modifier answers (percent; src/systems/weaponMastery.js, src/systems/martialPowers.js).
    pub pace: Vec<f64>,
    /// The law that answers.
    pub law: AnimLaw,
}

/// The swing's ctx: `{ entity, weaponType, usingRightHand }` with the entity's numbers read.
#[derive(Clone, Debug, PartialEq)]
pub struct SwingCtx {
    /// The machine's weapon type (src/combat/fpsWeapon.js WEAPON_TYPES).
    pub weapon_type: i64,
    /// The wielder, None for one the port does not know (a foe's machine, a peer's walker).
    pub wielder: Option<Wielder>,
}

/// What src/combat/swingLaw.js readSwing answers.
#[derive(Clone, Debug, PartialEq)]
pub struct SwingRead {
    /// The machine's weapon type.
    pub weapon_type: i64,
    /// The weapon's base weight, 0 bare.
    pub weight: f64,
    /// The live Strength.
    pub strength: f64,
    /// It takes both hands.
    pub two_handed: bool,
    /// The family: "handToHand" bare, None for the beast's claws.
    pub family: Option<String>,
    /// The family is the short blade's.
    pub short_blade: bool,
}

/// src/combat/swingLaw.js readSwing: what the swing law reads of a wielder.
pub fn read_swing(weapon_type: i64, wielder: &Wielder) -> SwingRead {
    let bare = wielder.item.is_none() || weapon_type == weapon_type::MELEE || weapon_type == weapon_type::WERECREATURE;
    let family = if weapon_type == weapon_type::WERECREATURE {
        None
    } else if bare {
        Some("handToHand".to_string())
    } else {
        wielder.item.as_ref().and_then(|i| i.family.clone())
    };
    let item = wielder.item.as_ref().filter(|_| !bare);
    SwingRead {
        weapon_type,
        weight: item.map_or(0.0, |i| i.weight),
        strength: wielder.strength,
        two_handed: item.is_some_and(|i| i.two_handed),
        short_blade: family.as_deref() == Some("shortBlade"),
        family,
    }
}

/// The percent every pace modifier quickens a swing by, at most SWING_PACE_MOST; one answering no positive number is
/// none.
pub fn swing_pace_pct(pace: &[f64]) -> f64 {
    let pct: f64 = pace.iter().filter(|v| v.is_finite() && **v > 0.0).fold(0.0, |a, v| a + v);
    jsmath::min(SWING_PACE_MOST, pct)
}

/// A frame's time `t`, paced.
fn paced(t: f64, wielder: Option<&Wielder>) -> f64 {
    let Some(w) = wielder else { return t };
    if w.pace.is_empty() || !(t > 0.0) {
        return t;
    }
    let pct = swing_pace_pct(&w.pace);
    if pct > 0.0 {
        jsmath::max(SWING_FRAME_MIN, t / (1.0 + pct / 100.0))
    } else {
        t
    }
}

fn is_melee_hand(ctx: &SwingCtx, w: &Wielder) -> bool {
    ctx.weapon_type == weapon_type::MELEE || w.item.is_none()
}

/// src/systems/roleplayRealismItems/rriRealism.js rriMeleeWeaponAnimTime through src/systems/roleplayRealismItems/rriKits.js rriAnimTimeOverride.
fn items_balance(live_speed: f64, ctx: &SwingCtx, w: &Wielder) -> f64 {
    let melee = is_melee_hand(ctx, w);
    let adjusted = match (&w.item, melee) {
        (Some(item), false) => {
            let str_weight_perc = 150.0 - w.strength;
            let adjusted_weight = (str_weight_perc * item.weight) / 100.0;
            let speed_reduction_perc = adjusted_weight * SPEED_REDUCTION_FACTOR;
            let player_speed = jsmath::min(live_speed, 98.0);
            (player_speed - (player_speed * speed_reduction_perc) / 90.0).trunc()
        }
        _ => live_speed,
    };
    let item = w.item.as_ref().filter(|_| !melee);
    let short = item.is_some_and(|i| i.family.as_deref() == Some("shortBlade"));
    swing_frame_seconds(adjusted, 1.0, swing_handling(ctx.weapon_type, item.is_some_and(|i| i.two_handed), short))
}

/// src/systems/roleplayRealism/rrRealism.js rrMeleeWeaponAnimTime as src/systems/roleplayRealism/rrInstall.js asks it.
fn realism_speed(live_speed: f64, ctx: &SwingCtx, w: &Wielder) -> f64 {
    let read = read_swing(ctx.weapon_type, w);
    let both = w.item.as_ref().is_some_and(|i| i.two_handed);
    let (mut spd, mut str, cap) = if both {
        (0.5, 0.5, 0.15)
    } else if read.short_blade || ctx.weapon_type == weapon_type::DAGGER || ctx.weapon_type == weapon_type::DAGGER_MAGIC
    {
        (0.9, 0.1, 0.03)
    } else if ctx.weapon_type == weapon_type::MELEE {
        (1.0, 0.0, 0.0)
    } else {
        (0.8, 0.2, 0.08)
    };
    if live_speed > 70.0 {
        spd -= cap;
    }
    if w.strength > 70.0 {
        str -= cap;
    }
    let blend = live_speed * spd + w.strength * str;
    swing_frame_seconds(
        blend,
        swing_heft(read.weight, w.strength),
        swing_handling(ctx.weapon_type, both, read.short_blade),
    )
}

/// getMeleeWeaponAnimTime: seconds a frame of a melee swing.
pub fn melee_weapon_anim_time(live_speed: f64, ctx: Option<&SwingCtx>) -> f64 {
    let Some(ctx) = ctx else { return classic_frame_seconds(live_speed) };
    let Some(w) = ctx.wielder.as_ref() else { return classic_frame_seconds(live_speed) };
    match w.law {
        AnimLaw::ItemsBalance => paced(items_balance(live_speed, ctx, w), Some(w)),
        AnimLaw::RealismSpeed => paced(realism_speed(live_speed, ctx, w), Some(w)),
        AnimLaw::Port => {
            let r = read_swing(ctx.weapon_type, w);
            paced(
                swing_frame_seconds(
                    live_speed,
                    swing_heft(r.weight, r.strength),
                    swing_handling(ctx.weapon_type, r.two_handed, r.short_blade),
                ),
                Some(w),
            )
        }
    }
}

/// DFU's bow cooldown (s).
pub fn bow_cooldown_time(live_speed: f64) -> f64 {
    (10.0 * (100.0 - live_speed) + 800.0) / CLASSIC_FRAME_UPDATE
}

/// BOW-LAW: a known wielder's bow reloads on the swing's law; DFU's line otherwise.
pub fn bow_reload_seconds(live_speed: f64, ctx: Option<&SwingCtx>) -> f64 {
    let Some((ctx, w)) = ctx.and_then(|c| c.wielder.as_ref().map(|w| (c, w))) else {
        return bow_cooldown_time(live_speed);
    };
    let r = read_swing(ctx.weapon_type, w);
    let frame = paced(
        swing_frame_seconds(
            live_speed,
            swing_heft(r.weight, r.strength),
            swing_handling(ctx.weapon_type, r.two_handed, false),
        ),
        Some(w),
    );
    jsmath::max(
        0.0,
        MELEE_NUM_FRAMES[1] as f64 * frame
            - (BOW_NUM_FRAMES[WeaponState::StrikeUp.index()] + HIT_FRAME_BOW) as f64 * CLASSIC_UPDATE_INTERVAL,
    )
}

/// WeaponManager.TrackMouseAttack: a gesture's angle (degrees) as one of six directions.
pub fn gesture_direction(angle_deg: f64) -> &'static str {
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

/// FPSWeapon.OnAttackDirection: a one-shot cannot be replaced, except a bow's release while drawn.
pub fn can_change_state(is_bow: bool, current: WeaponState, next: WeaponState) -> bool {
    if current == WeaponState::Idle {
        return true;
    }
    is_bow && current == WeaponState::StrikeUp && next == WeaponState::StrikeDown
}

/// A moment the machine's step reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineEvent {
    /// The blow lands (a bow's loose).
    Hit,
    /// The strike is over.
    Done,
    /// The bow's twang.
    BowSound,
    /// A held draw ran out and un-drew.
    Undraw,
}

impl MachineEvent {
    /// The JS name.
    pub fn name(self) -> &'static str {
        match self {
            MachineEvent::Hit => "hit",
            MachineEvent::Done => "done",
            MachineEvent::BowSound => "bowSound",
            MachineEvent::Undraw => "undraw",
        }
    }
}

/// The weapon machine (createWeaponMachine's record).
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponMachine {
    /// A bow.
    pub is_bow: bool,
    /// The screen weapon is bare hands or claws; the caller re-reads it every step.
    pub is_unarmed: bool,
    /// Pays the ranged cooldown at the end of a shot (a bow, a gun).
    pub ranged: bool,
    /// A cycle that is not the classic tables' (a gun's strip).
    pub frames: Option<FrameTable>,
    /// A fixed tick (s), else the classic formula.
    pub tick: Option<f64>,
    /// A fixed ranged cooldown (s), else the bow's.
    pub cooldown: Option<f64>,
    /// A hit frame other than the classic one.
    pub hit_frame: Option<i64>,
    /// The state.
    pub state: WeaponState,
    /// The frame in the state.
    pub frame: i64,
    /// Ticks held in a bow's draw.
    pub ticks: i64,
    /// Time toward the next tick (s).
    pub acc: f64,
    /// The machine's clock (s) before which no attack starts.
    pub cooldown_until: f64,
    /// The machine's clock (s).
    pub now: f64,
    /// BowDrawback off: the idle bow rests drawn.
    pub bow_idle_drawn: bool,
    /// The index into LEFT_UNARMED_ANIMS.
    pub anim_index: usize,
    /// The unarmed left strike's hit has landed.
    pub damage_done: bool,
    /// Ticks held at the strike's end (an off-hand blow's burden).
    pub hold: i64,
}

impl WeaponMachine {
    /// createWeaponMachine.
    pub fn new(is_bow: bool, is_unarmed: bool) -> Self {
        WeaponMachine {
            is_bow,
            is_unarmed,
            ranged: is_bow,
            frames: None,
            tick: None,
            cooldown: None,
            hit_frame: None,
            state: WeaponState::Idle,
            frame: 0,
            ticks: 0,
            acc: 0.0,
            cooldown_until: 0.0,
            now: 0.0,
            bow_idle_drawn: false,
            anim_index: 0,
            damage_done: false,
            hold: 0,
        }
    }

    fn table(&self) -> FrameTable {
        self.frames.unwrap_or(if self.is_bow { BOW_NUM_FRAMES } else { MELEE_NUM_FRAMES })
    }

    /// machineAttack: start a strike; false when cooling or busy.
    pub fn attack(&mut self, strike: WeaponState) -> bool {
        if self.now < self.cooldown_until || !can_change_state(self.is_bow, self.state, strike) {
            return false;
        }
        self.state = strike;
        if !self.is_bow || strike == WeaponState::Idle {
            self.frame = 0;
            self.ticks = 0;
        }
        self.acc = 0.0;
        self.anim_index = 0;
        self.damage_done = false;
        self.hold = 0;
        true
    }

    /// machineGunBusy: a gun's machine mid-shot or reloading.
    pub fn gun_busy(&self) -> bool {
        self.ranged && !self.is_bow && (self.state != WeaponState::Idle || self.now < self.cooldown_until)
    }

    /// machineCut: a technique cuts the swing in flight and waives the cooldown. Answers the machine as it was, or
    /// None when there was nothing to cut.
    pub fn cut(&mut self) -> Option<WeaponMachine> {
        if self.state == WeaponState::Idle && self.now >= self.cooldown_until {
            return None;
        }
        if self.ranged && !self.is_bow {
            return None;
        }
        let was = self.clone();
        self.state = WeaponState::Idle;
        self.frame = if self.is_bow && self.bow_idle_drawn { BOW_DRAWN_HOLD_FRAME } else { 0 };
        self.ticks = 0;
        self.acc = 0.0;
        self.hold = 0;
        self.anim_index = 0;
        self.damage_done = false;
        self.cooldown_until = self.now;
        Some(was)
    }

    /// machineCancelBowDraw: un-draw without loosing; the cooldown is the shot's.
    pub fn cancel_bow_draw(&mut self, live_speed: f64) -> bool {
        if self.is_bow && self.state == WeaponState::StrikeUp {
            self.state = WeaponState::Idle;
            self.frame = 0;
            self.ticks = 0;
            self.acc = 0.0;
            self.cooldown_until = self.now + self.cooldown.unwrap_or_else(|| bow_cooldown_time(live_speed));
            return true;
        }
        false
    }

    /// strikeTicks: the ticks a strike just begun takes from its frame to its end.
    pub fn strike_ticks(&self) -> i64 {
        if self.is_unarmed && self.state == WeaponState::StrikeLeft {
            return LEFT_UNARMED_ANIMS.len() as i64;
        }
        // the melee table even for a bow: the JS reads `m.frames ?? MELEE_NUM_FRAMES` here
        let frames = self.frames.unwrap_or(MELEE_NUM_FRAMES)[self.state.index()];
        0.max(frames - 0.max(self.frame))
    }

    fn hold_ticks(&self) -> i64 {
        self.hold.max(0)
    }

    /// blowSchedule: when the strike just begun lands its hit and ends, from its first frame. None for Idle and a
    /// ranged machine.
    pub fn blow_schedule(&self, live_speed: f64, ctx: Option<&SwingCtx>, dt: f64) -> Option<Schedule> {
        if self.state == WeaponState::Idle || self.ranged {
            return None;
        }
        let tick = self.tick.unwrap_or_else(|| melee_weapon_anim_time(live_speed, ctx));
        if !(tick > 0.0) || !tick.is_finite() {
            return None;
        }
        let step = if dt > 0.0 { jsmath::max(1.0, (tick / dt - 1e-9).ceil()) * dt } else { tick };
        if self.is_unarmed && self.state == WeaponState::StrikeLeft {
            let first = LEFT_UNARMED_ANIMS.iter().position(|f| *f == HIT_FRAME_MELEE).unwrap_or(0) as f64;
            return Some(Schedule {
                seconds: LEFT_UNARMED_ANIMS.len() as f64 * step,
                hit_at: (first + 1.0) * step,
                step,
                draw: false,
            });
        }
        let at = 0.max(self.frame);
        Some(Schedule {
            seconds: (self.strike_ticks() + self.hold_ticks()) as f64 * step,
            hit_at: 0.max(self.hit_frame.unwrap_or(HIT_FRAME_MELEE) - at) as f64 * step,
            step,
            draw: false,
        })
    }

    /// shotSchedule: a bow's shot, timed as a blow is. None for anything but a bow's release not yet loosed.
    pub fn shot_schedule(&self, dt: f64) -> Option<Schedule> {
        if !self.is_bow || (self.state != WeaponState::StrikeDown && self.state != WeaponState::StrikeUp) {
            return None;
        }
        let tick = self.tick.unwrap_or(CLASSIC_UPDATE_INTERVAL);
        if !(tick > 0.0) || !tick.is_finite() {
            return None;
        }
        let at = if self.frame > 0 { self.frame } else { 0 };
        let draw_up = self.state == WeaponState::StrikeUp;
        if draw_up && at >= BOW_DRAWN_HOLD_FRAME {
            return None;
        }
        let hit_frame = self.hit_frame.unwrap_or(HIT_FRAME_BOW);
        if at >= hit_frame {
            return None;
        }
        let frames = self.frames.unwrap_or(BOW_NUM_FRAMES)[WeaponState::StrikeDown.index()];
        let step = if dt > 0.0 { dt * jsmath::max(1.0, (tick / dt - 1e-9).ceil()) } else { tick };
        if draw_up {
            let s = (BOW_DRAWN_HOLD_FRAME - at) as f64 * step;
            return Some(Schedule { seconds: s, hit_at: s, step, draw: true });
        }
        Some(Schedule {
            seconds: (frames - at) as f64 * step,
            hit_at: (hit_frame - at) as f64 * step,
            step,
            draw: false,
        })
    }

    /// machineStep: advance the machine by `dt`; the moments it passed.
    pub fn step(&mut self, dt: f64, live_speed: f64, ctx: Option<&SwingCtx>) -> Vec<MachineEvent> {
        self.now += dt;
        let mut events = Vec::new();
        if self.state == WeaponState::Idle {
            let rest = if self.is_bow && self.bow_idle_drawn { BOW_DRAWN_HOLD_FRAME } else { 0 };
            if self.is_bow && self.frame != rest && self.now >= self.cooldown_until {
                self.acc += dt;
                if self.acc >= CLASSIC_UPDATE_INTERVAL {
                    self.acc = 0.0;
                    self.frame = rest;
                }
            }
            return events;
        }
        let frames = self.table()[self.state.index()];
        let tick = self.tick.unwrap_or_else(|| {
            if self.is_bow {
                CLASSIC_UPDATE_INTERVAL
            } else {
                melee_weapon_anim_time(live_speed, ctx)
            }
        });
        self.acc += dt;
        while self.acc >= tick {
            self.acc = if self.tick.is_none() { 0.0 } else { self.acc - tick };
            if self.is_unarmed && self.state == WeaponState::StrikeLeft {
                self.frame = LEFT_UNARMED_ANIMS.get(self.anim_index).copied().unwrap_or(0);
                self.anim_index += 1;
                if self.frame == HIT_FRAME_MELEE && !self.damage_done {
                    events.push(MachineEvent::Hit);
                    self.damage_done = true;
                }
                if self.anim_index >= LEFT_UNARMED_ANIMS.len() {
                    self.state = WeaponState::Idle;
                    self.frame = 0;
                    self.ticks = 0;
                    self.anim_index = 0;
                    self.damage_done = false;
                    events.push(MachineEvent::Done);
                    break;
                }
            } else if self.is_bow && self.state == WeaponState::StrikeUp {
                if self.frame < frames - 1 {
                    self.frame += 1;
                }
                self.ticks += 1;
                if self.ticks as f64 * tick > MAX_BOW_HELD_DRAWN_SECONDS {
                    self.cancel_bow_draw(live_speed);
                    events.push(MachineEvent::Undraw);
                    break;
                }
                // The JS spins for ever on a tick of 0 or less here; stop rather than hang.
                if !(tick > 0.0) {
                    break;
                }
            } else {
                if self.hold > 0 && self.frame >= frames - 1 {
                    self.hold -= 1;
                    continue;
                }
                self.frame += 1;
                if self.is_bow && self.frame == BOW_SOUND_FRAME {
                    events.push(MachineEvent::BowSound);
                }
                let hit = self.hit_frame.unwrap_or(if self.is_bow { HIT_FRAME_BOW } else { HIT_FRAME_MELEE });
                if self.frame == hit {
                    events.push(MachineEvent::Hit);
                }
                if self.frame >= frames {
                    self.state = WeaponState::Idle;
                    self.frame = 0;
                    self.ticks = 0;
                    events.push(MachineEvent::Done);
                    if self.ranged {
                        self.cooldown_until = self.now + self.cooldown.unwrap_or_else(|| bow_cooldown_time(live_speed));
                    }
                    break;
                }
            }
        }
        events
    }
}

/// A blow's or a shot's clock, said ahead of time (blowSchedule, shotSchedule).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schedule {
    /// When it is done, from its first frame (s).
    pub seconds: f64,
    /// When it lands (s).
    pub hit_at: f64,
    /// A tick as the frames take it (s).
    pub step: f64,
    /// A bow's draw to its hold frame.
    pub draw: bool,
}
