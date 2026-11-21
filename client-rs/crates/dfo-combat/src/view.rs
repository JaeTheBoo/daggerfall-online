//! The first-person weapon as it is shown: `src/combat/fpsWeapon.js` (WEAPON_TYPES, WeaponBasics' anim tables,
//! GetWeaponAnims, plainWeaponType, fpsWeaponQuad's placement) and the per-weapon tuning of the machine
//! (`src/combat/playerWeapon.js` update and _tuneClassic). The drawing thread reads [`WeaponView`]: which weapon, the
//! machine's state and frame, the anim row it plays, where the frame sits on the screen and the blow's clock.

use crate::swing::{bow_reload_seconds, Schedule, SwingCtx, WeaponMachine, WeaponState, THUNDERLOCK_NUM_FRAMES};
use serde::Serialize;

/// WeaponTypes (DaggerfallUnityEnums) and the port's two guns past them.
pub mod weapon_types {
    /// No weapon art.
    pub const NONE: i64 = -1;
    /// Long blades.
    pub const LONG_BLADE: i64 = 0;
    /// Enchanted long blades.
    pub const LONG_BLADE_MAGIC: i64 = 1;
    /// Staves.
    pub const STAFF: i64 = 2;
    /// Enchanted staves.
    pub const STAFF_MAGIC: i64 = 3;
    /// Daggers.
    pub const DAGGER: i64 = 4;
    /// Enchanted daggers.
    pub const DAGGER_MAGIC: i64 = 5;
    /// Maces.
    pub const MACE: i64 = 6;
    /// Enchanted maces.
    pub const MACE_MAGIC: i64 = 7;
    /// Flails.
    pub const FLAIL: i64 = 8;
    /// Enchanted flails.
    pub const FLAIL_MAGIC: i64 = 9;
    /// Warhammers.
    pub const WARHAMMER: i64 = 10;
    /// Enchanted warhammers.
    pub const WARHAMMER_MAGIC: i64 = 11;
    /// Axes.
    pub const BATTLEAXE: i64 = 12;
    /// Enchanted axes.
    pub const BATTLEAXE_MAGIC: i64 = 13;
    /// Bows.
    pub const BOW: i64 = 14;
    /// Bare hands.
    pub const MELEE: i64 = 15;
    /// The beast's claws.
    pub const WERECREATURE: i64 = 16;
    /// The Dwarven Thunderlock.
    pub const THUNDERLOCK: i64 = 17;
    /// The enchanted Thunderlock.
    pub const THUNDERLOCK_MAGIC: i64 = 18;
    /// The Dwarven Pistolet.
    pub const PISTOLET: i64 = 19;
    /// The enchanted Pistolet.
    pub const PISTOLET_MAGIC: i64 = 20;
}
use weapon_types as T;

/// One of the port's own guns.
pub fn is_gun_type(t: i64) -> bool {
    matches!(t, T::THUNDERLOCK | T::THUNDERLOCK_MAGIC | T::PISTOLET | T::PISTOLET_MAGIC)
}

/// The Pistolet, plain or enchanted.
pub fn is_pistolet_type(t: i64) -> bool {
    matches!(t, T::PISTOLET | T::PISTOLET_MAGIC)
}

/// WeaponBasics' Alignment (src/combat/weapon/weaponAlign.js ALIGN).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Align {
    /// AlignLeft (0).
    Left = 0,
    /// AlignCenter (1).
    Center = 1,
    /// AlignRight (2).
    Right = 2,
}

/// One row of a WeaponBasics table.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WeaponAnim {
    /// The CIF record it plays.
    pub record: usize,
    /// Its frames.
    pub num_frames: i64,
    /// Its native rate.
    pub frame_per_second: f64,
    /// Where it sits.
    pub alignment: Align,
    /// Its offset (a share of the screen's width).
    pub offset: f64,
}

const fn a(record: usize, num_frames: i64, fps: f64, alignment: Align, offset: f64) -> WeaponAnim {
    WeaponAnim { record, num_frames, frame_per_second: fps, alignment, offset }
}
const L: Align = Align::Left;
const C: Align = Align::Center;
const R: Align = Align::Right;

/// WeaponBasics' melee table.
pub const MELEE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.15),
    a(1, 5, 10.0, C, 0.0),
    a(2, 5, 10.0, C, 0.0),
    a(3, 5, 10.0, C, 0.0),
    a(4, 5, 10.0, C, 0.0),
    a(5, 5, 10.0, C, 0.0),
    a(6, 5, 10.0, C, 0.0),
];
/// The general table.
pub const GENERAL_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.0),
    a(1, 5, 10.0, R, 0.0),
    a(2, 5, 10.0, R, 0.0),
    a(3, 5, 10.0, R, 0.0),
    a(4, 5, 10.0, L, 0.0),
    a(5, 5, 10.0, L, 0.0),
    a(6, 5, 10.0, R, 0.0),
];
/// The dagger's.
pub const DAGGER_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.04),
    a(1, 5, 10.0, R, 0.0),
    a(2, 5, 10.0, R, 0.0),
    a(3, 5, 10.0, R, 0.0),
    a(4, 5, 10.0, L, 0.0),
    a(5, 5, 10.0, L, 0.0),
    a(6, 5, 10.0, R, 0.0),
];
/// The staff's.
pub const STAFF_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.02),
    a(1, 5, 10.0, R, 0.0),
    a(2, 5, 10.0, R, 0.0),
    a(3, 5, 10.0, C, 0.0),
    a(4, 5, 10.0, C, 0.0),
    a(5, 5, 10.0, L, 0.0),
    a(6, 5, 10.0, R, 0.0),
];
/// The enchanted battleaxe's (records shuffled, verbatim).
pub const MAGIC_BATTLEAXE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.0),
    a(1, 5, 10.0, R, 0.0),
    a(2, 5, 10.0, R, 0.0),
    a(4, 5, 10.0, R, 0.0),
    a(5, 5, 10.0, L, 0.0),
    a(3, 5, 10.0, L, 0.0),
    a(6, 5, 10.0, R, 0.0),
];
/// The bow's.
pub const BOW_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, R, 0.0),
    a(0, 7, 10.0, R, 0.0),
    a(0, 7, 10.0, R, 0.0),
    a(0, 7, 10.0, R, 0.0),
    a(0, 7, 10.0, R, 0.0),
    a(0, 7, 10.0, R, 0.0),
    a(0, 4, 10.0, R, 0.0),
];
/// The beast's.
pub const WERECREATURE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, 10.0, C, 0.02),
    a(1, 5, 20.0, R, 0.2),
    a(2, 5, 20.0, R, 0.0),
    a(3, 5, 20.0, R, 0.0),
    a(4, 5, 20.0, R, 0.0),
    a(5, 5, 20.0, L, 0.0),
    a(6, 5, 20.0, L, 0.2),
];
/// The Thunderlock's strip frames (src/combat/gun/thunderlockStrip.js).
pub const THUNDERLOCK_STRIP_FRAMES: i64 = 7;
/// The Pistolet's strip frames (src/combat/gun/pistolStrip.js).
pub const PISTOL_STRIP_FRAMES: i64 = 6;

const fn gun_anims(n: i64) -> [WeaponAnim; 7] {
    let f = a(1, n, 10.0, R, 0.0);
    [a(0, 1, 10.0, R, 0.0), f, f, f, f, f, f]
}
/// The Thunderlock's table.
pub const THUNDERLOCK_ANIMS: [WeaponAnim; 7] = gun_anims(THUNDERLOCK_STRIP_FRAMES);
/// The Pistolet's table.
pub const PISTOLET_ANIMS: [WeaponAnim; 7] = gun_anims(PISTOL_STRIP_FRAMES);

/// GetWeaponAnims: the table a weapon type plays.
pub fn weapon_anims(t: i64) -> &'static [WeaponAnim; 7] {
    match t {
        T::THUNDERLOCK | T::THUNDERLOCK_MAGIC => &THUNDERLOCK_ANIMS,
        T::PISTOLET | T::PISTOLET_MAGIC => &PISTOLET_ANIMS,
        T::MELEE => &MELEE_ANIMS,
        T::DAGGER | T::DAGGER_MAGIC => &DAGGER_ANIMS,
        T::STAFF | T::STAFF_MAGIC => &STAFF_ANIMS,
        T::BATTLEAXE_MAGIC => &MAGIC_BATTLEAXE_ANIMS,
        T::BOW => &BOW_ANIMS,
        T::WERECREATURE => &WERECREATURE_ANIMS,
        _ => &GENERAL_ANIMS,
    }
}

/// plainWeaponType: the plain set an enchanted type swings while its element shows.
pub fn plain_weapon_type(t: i64) -> i64 {
    match t {
        T::LONG_BLADE_MAGIC => T::LONG_BLADE,
        T::STAFF_MAGIC => T::STAFF,
        T::DAGGER_MAGIC => T::DAGGER,
        T::MACE_MAGIC => T::MACE,
        T::FLAIL_MAGIC => T::FLAIL,
        T::WARHAMMER_MAGIC => T::WARHAMMER,
        T::BATTLEAXE_MAGIC => T::BATTLEAXE,
        T::THUNDERLOCK_MAGIC => T::THUNDERLOCK,
        T::PISTOLET_MAGIC => T::PISTOLET,
        _ => t,
    }
}

/// The states a left-handed view mirrors (src/combat/fpsWeapon.js FLIP_STATES).
pub const FLIP_STATES: [WeaponState; 3] = [WeaponState::Idle, WeaponState::StrikeDown, WeaponState::StrikeUp];
/// The classic design surface's width.
pub const NATIVE_W: f64 = 320.0;
/// Its height.
pub const NATIVE_H: f64 = 200.0;

/// A rectangle on the screen (px).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rect {
    /// Left.
    pub x: f64,
    /// Top.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

/// fpsWeaponQuad's answer: where a frame of a record sits.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WeaponQuad {
    /// The record drawn.
    pub record: usize,
    /// The frame of that record drawn (held to the record's last).
    pub frame: usize,
    /// The screen rectangle.
    pub rect: Rect,
    /// The alignment after the mirror.
    pub alignment: Align,
    /// Drawn mirrored (u from 1 to 0).
    pub mirrored: bool,
}

/// A record's size and frame count, as the art loader reads them off the CIF.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecordSize {
    /// Width (native px).
    pub width: f64,
    /// Height (native px).
    pub height: f64,
    /// Frames in the record.
    pub frames: usize,
}

/// fpsWeaponQuad: where frame `frame` of state `state` sits on a `view_w` x `view_h` screen. `records` are the art's
/// records by index; None where the record is missing or has no frames (the JS then answers a rect with no texture,
/// which draws nothing). A negative frame is drawn as frame 0, where the JS (`Math.min` only) reads no texture.
#[allow(clippy::too_many_arguments)]
pub fn weapon_quad(
    view_w: f64,
    view_h: f64,
    weapon_type: i64,
    records: &[RecordSize],
    state: WeaponState,
    frame: i64,
    flip_horizontal: bool,
    offset_height: f64,
) -> Option<WeaponQuad> {
    let flip = flip_horizontal && FLIP_STATES.contains(&state);
    let anim = weapon_anims(weapon_type)[state.index()];
    let record = if weapon_type == T::BOW { 0 } else { anim.record };
    let rec = records.get(record)?;
    if rec.frames == 0 {
        return None;
    }
    let f = frame.clamp(0, rec.frames as i64 - 1) as usize;
    let w = rec.width * (view_w / NATIVE_W);
    let h = rec.height * (view_h / NATIVE_H);
    let alignment = if flip && anim.alignment == Align::Right { Align::Left } else { anim.alignment };
    let x = match alignment {
        Align::Left => view_w * anim.offset,
        Align::Center => view_w / 2.0 - w / 2.0,
        Align::Right => view_w * (1.0 - anim.offset) - w,
    };
    let y = view_h - h - offset_height;
    Some(WeaponQuad { record, frame: f, rect: Rect { x, y, w, h }, alignment, mirrored: flip })
}

/// What a gun's own clock says, read from the gun's feel (src/combat/gun/gunFeel.js): its tick, hit frame and reload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunClock {
    /// GUN_TICK_SECONDS.
    pub tick: f64,
    /// GUN_FEEL.hitFrame.
    pub hit_frame: i64,
    /// thunderlockReloadSeconds of the live Speed.
    pub reload: f64,
}

/// src/combat/playerWeapon.js update's per-step reads and _tuneClassic: the machine's gates and cadence for the screen weapon
/// type `t`. `bow_drawback` is the Controls/BowDrawback setting; `gun` the gun's clock, read only for a gun.
pub fn tune_classic(
    m: &mut WeaponMachine,
    t: i64,
    bow_drawback: bool,
    live_speed: f64,
    ctx: Option<&SwingCtx>,
    gun: GunClock,
) {
    m.is_unarmed = t == T::MELEE || t == T::WERECREATURE;
    m.is_bow = t == T::BOW;
    m.bow_idle_drawn = m.is_bow && !bow_drawback;
    let thunderlock = is_gun_type(t);
    m.ranged = t == T::BOW || thunderlock;
    m.frames = thunderlock.then_some(THUNDERLOCK_NUM_FRAMES);
    m.tick = thunderlock.then_some(gun.tick);
    m.cooldown = if thunderlock {
        Some(gun.reload)
    } else if t == T::BOW {
        Some(bow_reload_seconds(live_speed, ctx))
    } else {
        None
    };
    m.hit_frame = thunderlock.then_some(gun.hit_frame);
}

/// The first-person weapon's animation state, plain and serializable, for the drawing thread.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponView {
    /// The screen weapon type (WEAPON_TYPES).
    pub weapon_type: i64,
    /// The plain set it draws while an element glows.
    pub plain_type: i64,
    /// Sheathed: nothing in the hand is drawn.
    pub sheathed: bool,
    /// The machine is out of Idle.
    pub attacking: bool,
    /// The machine's state (its JS name).
    pub state: &'static str,
    /// The machine's frame.
    pub frame: i64,
    /// The anim row it plays.
    pub anim: WeaponAnim,
    /// The technique the strike is, by id, if one.
    pub technique: Option<String>,
    /// The blow's clock (blowSchedule, else shotSchedule) at this frame's `dt`.
    pub schedule: Option<ScheduleView>,
    /// The machine's clock (s) and when it may next attack.
    pub now: f64,
    /// When the next attack may start (s).
    pub cooldown_until: f64,
}

/// [`Schedule`] for the view.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ScheduleView {
    /// When the strike is done (s from its first frame).
    pub seconds: f64,
    /// When it lands.
    pub hit_at: f64,
    /// A tick as the frames take it.
    pub step: f64,
    /// A bow's draw.
    pub draw: bool,
}

impl From<Schedule> for ScheduleView {
    fn from(s: Schedule) -> Self {
        ScheduleView { seconds: s.seconds, hit_at: s.hit_at, step: s.step, draw: s.draw }
    }
}

/// The view of machine `m` swinging weapon type `t` (src/combat/playerWeapon.js strikeSchedule for its clock).
pub fn weapon_view(
    m: &WeaponMachine,
    t: i64,
    sheathed: bool,
    technique: Option<&str>,
    live_speed: f64,
    ctx: Option<&SwingCtx>,
    dt: f64,
) -> WeaponView {
    WeaponView {
        weapon_type: t,
        plain_type: plain_weapon_type(t),
        sheathed,
        attacking: m.state != WeaponState::Idle,
        state: m.state.name(),
        frame: m.frame,
        anim: weapon_anims(t)[m.state.index()],
        technique: technique.map(str::to_string),
        schedule: m.blow_schedule(live_speed, ctx, dt).or_else(|| m.shot_schedule(dt)).map(Into::into),
        now: m.now,
        cooldown_until: m.cooldown_until,
    }
}
