//! The cast's timing and the readied hands: the cast rate (`src/systems/castSpeed.js`), the hands' frames and their
//! release (`src/combat/fpsSpellCasting.js` SpellCastAnim, DFU FPSSpellCasting), the readied-hands frame, and the
//! ready gate (`src/scenes/hostMagic.js` readySpell, DFU EntityEffectManager.SetReadySpell) in its order.
//!
//! Which hand holds the spell beside a weapon is dfo-combat's (hands.rs spell_hand_of); the drawing is dfo-render's.

use crate::record::SpellEffect;
use dfo_sheet::character::{Character, Stat};
use dfo_sheet::js;

/// The Speed a cast runs at rate 1.
pub const CAST_SPEED_PIVOT: f64 = 50.0;
/// Speed points per whole rate.
pub const CAST_SPEED_SPAN: f64 = 200.0;
pub const CAST_RATE_MIN: f64 = 0.5;
pub const CAST_RATE_MAX: f64 = 2.0;
/// An attribute's most (src/systems/statMods.js MAX_STAT_VALUE).
const MAX_STAT_VALUE: f64 = 100.0;

/// The step the spell leaves the hands on.
pub const RELEASE_FRAME: i32 = 5;
/// The period the hands step at, at rate 1 (DFU's animSpeed).
pub const CAST_FRAME_PERIOD: f64 = 0.04;
/// The next cast waits this long from the click, at the cast's rate.
pub const CAST_RECOVER_S: f64 = 0.7;
/// The longest a release held for the Morrowind arm's key waits.
pub const HELD_RELEASE_MAX_S: f64 = 1.5;
/// frameIndices: the record each step draws; the cast starts and ends on frame 0.
pub const FRAME_INDICES: [i32; 7] = [0, 1, 2, 3, 4, 5, 0];
/// The frame the readied hands hold.
pub const READIED_HANDS_FRAME: i32 = 0;
/// The hands' art per element (Fire, Cold, Poison, Shock, Magic).
pub const MAGIC_ANIM_FILE: [&str; 5] = ["FIRE00C6.CIF", "FRST00C6.CIF", "POIS00C6.CIF", "SHOK00C6.CIF", "MJIC00C6.CIF"];

/// `speedCastRate`: Speed's share alone, 1 at the pivot, the attribute held to 0..100 (a non-number reads the pivot).
pub fn speed_cast_rate(speed: f64) -> f64 {
    let s = js::min(MAX_STAT_VALUE, js::max(0.0, if speed.is_finite() { speed } else { CAST_SPEED_PIVOT }));
    1.0 + (s - CAST_SPEED_PIVOT) / CAST_SPEED_SPAN
}

/// `castRate`: Speed's share plus each modifier's percent (non-finite ones skipped), clamped. 1 for no caster.
pub fn cast_rate(caster: Option<&Character>, mod_pcts: &[f64]) -> f64 {
    let Some(e) = caster else { return 1.0 };
    let mut r = speed_cast_rate(dfo_sheet::stats::live_stat(e, Stat::Speed));
    for p in mod_pcts.iter().filter(|p| p.is_finite()) {
        r += p / 100.0;
    }
    js::min(CAST_RATE_MAX, js::max(CAST_RATE_MIN, r))
}

/// `validCastRate`: a finite positive rate inside the clamp, else 1.
pub fn valid_cast_rate(rate: f64) -> f64 {
    if rate.is_finite() && rate > 0.0 {
        js::min(CAST_RATE_MAX, js::max(CAST_RATE_MIN, rate))
    } else {
        1.0
    }
}

/// `castReleaseS`: seconds from the cast to the spell leaving.
pub fn cast_release_s(rate: f64) -> f64 {
    (f64::from(RELEASE_FRAME) * CAST_FRAME_PERIOD) / valid_cast_rate(rate)
}

/// `castEndS`: seconds from the cast to the hands coming down.
pub fn cast_end_s(rate: f64) -> f64 {
    (FRAME_INDICES.len() as f64 * CAST_FRAME_PERIOD) / valid_cast_rate(rate)
}

/// The classic element index as a table index (0..4), None for any other value.
fn element_index(element: f64) -> Option<usize> {
    (element.is_finite() && element >= 0.0 && element.fract() == 0.0 && element < 5.0).then_some(element as usize)
}

/// `magicAnimFilename`: the hands' art for an element, None for an element with none.
pub fn magic_anim_filename(element: f64) -> Option<&'static str> {
    element_index(element).map(|i| MAGIC_ANIM_FILE[i])
}

/// `readiedHandsFrame`: the frame the readied hands hold, None for no hands - nothing readied, a cast playing, a
/// caster-only spell (cast the moment it is readied), or an element with no art. `spell` is `(rangeType, element)`.
pub fn readied_hands_frame(spell: Option<(f64, f64)>, cast_playing: bool) -> Option<i32> {
    let (range_type, element) = spell?;
    if cast_playing || range_type == 0.0 || magic_anim_filename(element).is_none() {
        return None;
    }
    Some(READIED_HANDS_FRAME)
}

/// What one tick of the hands did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// The step that crossed the release (or a held release went).
    pub released: bool,
    /// The cast's release handler ran: once a cast, on its first release.
    pub fired: bool,
}

/// The player's one pair of casting hands (DFU's FPSSpellCasting).
#[derive(Clone, Debug, PartialEq)]
pub struct SpellCastAnim {
    element: Option<usize>,
    current_frame: i32,
    acc: f64,
    armed: bool,
    holding: bool,
    held_age: f64,
    period: f64,
    recover: f64,
}

impl Default for SpellCastAnim {
    fn default() -> Self {
        SpellCastAnim {
            element: None,
            current_frame: -1,
            acc: 0.0,
            armed: false,
            holding: false,
            held_age: 0.0,
            period: CAST_FRAME_PERIOD,
            recover: 0.0,
        }
    }
}

impl SpellCastAnim {
    /// The last cast's recovery is still running.
    pub fn recovering(&self) -> bool {
        self.recover > 0.0
    }
    /// A release waits on the Morrowind arm's own key.
    pub fn release_held(&self) -> bool {
        self.holding
    }
    /// `IsPlayingAnim`.
    pub fn is_playing(&self) -> bool {
        self.current_frame >= 0
    }
    /// The step, -1 for none.
    pub fn current_frame(&self) -> i32 {
        self.current_frame
    }
    /// The record to draw, -1 for none.
    pub fn frame_index(&self) -> i32 {
        usize::try_from(self.current_frame).ok().and_then(|f| FRAME_INDICES.get(f)).copied().unwrap_or(-1)
    }
    /// The element the hands were last cast with.
    pub fn element(&self) -> Option<usize> {
        self.element
    }

    /// `playOneShot`: start a cast unless one plays, a release is held or the last cast still recovers, or the
    /// element has no art. `hold`: the release waits for the Morrowind arm's key (see [`SpellCastAnim::tick`]).
    /// `rate` is the cast's own. True when a cast started; it arms one release.
    pub fn play_one_shot(&mut self, element: f64, hold: bool, rate: f64) -> bool {
        if self.is_playing() || self.holding || self.recover > 0.0 {
            return false;
        }
        let Some(el) = element_index(element) else { return false };
        self.element = Some(el);
        self.current_frame = 0;
        self.acc = 0.0;
        self.armed = true;
        self.holding = hold;
        self.held_age = 0.0;
        self.period = CAST_FRAME_PERIOD / valid_cast_rate(rate);
        self.recover = CAST_RECOVER_S / valid_cast_rate(rate);
        true
    }

    fn raise(&mut self, out: &mut Tick) {
        out.released = true;
        if self.armed {
            self.armed = false;
            out.fired = true;
        }
    }

    /// Step the hands by `dt` seconds. `arm_released` is asked once a tick while a release is held: true once the
    /// arm crossed its key (or no longer casts); the hold also goes at its ceiling.
    pub fn tick(&mut self, dt: f64, arm_released: &mut dyn FnMut() -> bool) -> Tick {
        let mut out = Tick::default();
        if self.recover > 0.0 {
            let step = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
            self.recover = js::max(0.0, self.recover - step);
        }
        if self.holding {
            self.held_age += dt;
            if arm_released() || self.held_age >= HELD_RELEASE_MAX_S {
                self.holding = false;
                self.raise(&mut out);
            }
        }
        if !self.is_playing() {
            self.acc = 0.0;
            return out;
        }
        self.acc += dt;
        while self.acc >= self.period && self.current_frame >= 0 {
            self.acc -= self.period;
            self.current_frame += 1;
            if self.current_frame == RELEASE_FRAME && !self.holding {
                self.raise(&mut out);
            }
            if self.current_frame >= FRAME_INDICES.len() as i32 {
                self.current_frame = -1;
            }
        }
        out
    }
}

/// What the ready gate says (SetReadySpell's laws in order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ready {
    /// The place bars magic, or a battle's wards refuse this spell: nothing changes.
    Barred,
    /// Silenced: the readied spell is cleared, and the page says so.
    Silenced,
    /// The hands are mid-cast: nothing changes.
    Busy,
    /// Not enough magicka for `cost`: the readied spell is cleared ("You don't have the spell points.").
    NoSpellPoints { cost: f64 },
    /// Readied at `cost` (0 for a free ready). `caster_only`: a CasterOnly spell, cast at once unless a mate or
    /// companion is in reach to aim at.
    Readied { cost: f64, caster_only: bool },
}

/// What the ready gate reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReadyAsk {
    /// The place bars magic, or a battle's wards refuse it here.
    pub barred: bool,
    /// A free ready (an item's or a trap's spell): no silence gate, no cost.
    pub free: bool,
    pub silenced: bool,
    pub cast_in_progress: bool,
    pub magicka: f64,
    /// calculate_cast_cost's spell points, with the player's modifiers.
    pub cost: f64,
    pub range_type: f64,
}

/// `readySpell`'s gates, in DFU's order.
pub fn ready_spell(a: ReadyAsk) -> Ready {
    if a.barred {
        return Ready::Barred;
    }
    if !a.free && a.silenced {
        return Ready::Silenced;
    }
    if a.cast_in_progress {
        return Ready::Busy;
    }
    let cost = if a.free { 0.0 } else { a.cost };
    if !a.free && a.magicka < cost {
        return Ready::NoSpellPoints { cost };
    }
    Ready::Readied { cost, caster_only: a.range_type == 0.0 }
}

/// `rollMagnitude` (EntityEffect.GetMagnitude): `base + plus * floor(level / perLevel)`, each a whole roll in its
/// range; `roll()` answers 0 <= x < 1. The page rolls it only where it lands a spell itself.
pub fn roll_magnitude(e: &SpellEffect, caster_level: f64, roll: &mut dyn FnMut() -> f64) -> f64 {
    let mut range = |lo: f64, hi: f64| lo + (roll() * (hi + 1.0 - lo)).floor();
    let base = range(e.magnitude_base_low, e.magnitude_base_high);
    let plus = range(e.magnitude_level_base, e.magnitude_level_high);
    let per = js::max(1.0, e.magnitude_per_level);
    base + plus * (caster_level / per).floor()
}
