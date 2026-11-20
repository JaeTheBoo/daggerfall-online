//! The spell's hands and their clock: `src/combat/fpsSpellCasting.js` (the cast's frames, its release, the
//! recovery before the next cast, the hold for the Morrowind arm's key, where the two hands sit, the readied hands)
//! and the cast's rate (`src/systems/castSpeed.js`).
//!
//! The JS raises the release through a callback; [`SpellCastAnim::tick`] answers it instead. The Morrowind arm's
//! `hold` is asked each tick: the caller passes its answer.

use dfo_motor::jsmath;

/// The Speed a cast runs at rate 1.
pub const CAST_SPEED_PIVOT: f64 = 50.0;
/// Speed points per whole rate.
pub const CAST_SPEED_SPAN: f64 = 200.0;
/// The slowest a cast runs.
pub const CAST_RATE_MIN: f64 = 0.5;
/// The fastest a cast runs.
pub const CAST_RATE_MAX: f64 = 2.0;
/// src/systems/statMods.js MAX_STAT_VALUE.
pub const MAX_STAT_VALUE: f64 = 100.0;

/// speedCastRate: Speed's share of the rate alone.
pub fn speed_cast_rate(speed: f64) -> f64 {
    let s = jsmath::min(MAX_STAT_VALUE, jsmath::max(0.0, if speed.is_finite() { speed } else { CAST_SPEED_PIVOT }));
    1.0 + (s - CAST_SPEED_PIVOT) / CAST_SPEED_SPAN
}

/// castRate: Speed's share plus each registered modifier's percent (the loot line's castSpeed), clamped; None for no
/// caster (rate 1).
pub fn cast_rate(live_speed: Option<f64>, mods: &[f64]) -> f64 {
    let Some(speed) = live_speed else { return 1.0 };
    let mut r = speed_cast_rate(speed);
    for pct in mods.iter().filter(|p| p.is_finite()) {
        r += pct / 100.0;
    }
    jsmath::min(CAST_RATE_MAX, jsmath::max(CAST_RATE_MIN, r))
}

/// validCastRate: a finite positive rate inside the clamp, else 1.
pub fn valid_cast_rate(rate: f64) -> f64 {
    if rate.is_finite() && rate > 0.0 {
        jsmath::min(CAST_RATE_MAX, jsmath::max(CAST_RATE_MIN, rate))
    } else {
        1.0
    }
}

/// The hands are laid out on a 300 x 200 surface.
pub const NATIVE_SPELL_W: f64 = 300.0;
/// Its height.
pub const NATIVE_SPELL_H: f64 = 200.0;
/// The step the spell leaves the hands on.
pub const RELEASE_FRAME: i64 = 5;
/// How far a small frame is pushed in (a share of the screen's width).
pub const SMALL_FRAME_ADJUST: f64 = 0.134;
/// DFU's animSpeed.
pub const ANIM_SPEED: f64 = 0.04;
/// The period the hands step at, at rate 1 (s).
pub const CAST_FRAME_PERIOD: f64 = 0.04;
/// The wait from a cast before the next may start, at rate 1 (s).
pub const CAST_RECOVER_S: f64 = 0.7;
/// The longest a release held for the Morrowind arm's key waits (s).
pub const HELD_RELEASE_MAX_S: f64 = 1.5;
/// The record each step draws: the cast starts and ends on frame 0.
pub const FRAME_INDICES: [i64; 7] = [0, 1, 2, 3, 4, 5, 0];
/// The frame the readied hands hold.
pub const READIED_HANDS_FRAME: i64 = 0;

/// castReleaseS: when a spell leaves, seconds from the cast.
pub fn cast_release_s(rate: f64) -> f64 {
    (RELEASE_FRAME as f64 * CAST_FRAME_PERIOD) / valid_cast_rate(rate)
}

/// castEndS: when the classic hands come down.
pub fn cast_end_s(rate: f64) -> f64 {
    (FRAME_INDICES.len() as f64 * CAST_FRAME_PERIOD) / valid_cast_rate(rate)
}

/// The classic elements (src/combat/fpsSpellCasting.js ELEMENT_TYPES).
pub mod element_types {
    /// Fire.
    pub const FIRE: i64 = 0;
    /// Cold.
    pub const COLD: i64 = 1;
    /// Poison.
    pub const POISON: i64 = 2;
    /// Shock.
    pub const SHOCK: i64 = 3;
    /// Magic.
    pub const MAGIC: i64 = 4;
}

/// GetMagicAnimFilename's table.
pub const MAGIC_ANIM_FILE: [&str; 5] = ["FIRE00C6.CIF", "FRST00C6.CIF", "POIS00C6.CIF", "SHOK00C6.CIF", "MJIC00C6.CIF"];

/// magicAnimFilename: the element's hands, None for one with no archive.
pub fn magic_anim_filename(element: i64) -> Option<&'static str> {
    usize::try_from(element).ok().and_then(|i| MAGIC_ANIM_FILE.get(i).copied())
}

/// The classic spell hands (SpellCastAnim).
#[derive(Clone, Debug, PartialEq)]
pub struct SpellCastAnim {
    /// The element cast.
    pub element: Option<i64>,
    /// The step, -1 when not playing.
    pub current_frame: i64,
    acc: f64,
    release_pending: bool,
    hold: bool,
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
            release_pending: false,
            hold: false,
            held_age: 0.0,
            period: CAST_FRAME_PERIOD,
            recover: 0.0,
        }
    }
}

impl SpellCastAnim {
    /// No cast.
    pub fn new() -> Self {
        Self::default()
    }
    /// The last cast's recovery still runs.
    pub fn recovering(&self) -> bool {
        self.recover > 0.0
    }
    /// A release waits on the Morrowind arm's key.
    pub fn release_held(&self) -> bool {
        self.hold
    }
    /// IsPlayingAnim.
    pub fn is_playing_anim(&self) -> bool {
        self.current_frame >= 0
    }
    /// The record to draw, or -1.
    pub fn frame_index(&self) -> i64 {
        if self.current_frame < 0 {
            -1
        } else {
            FRAME_INDICES.get(self.current_frame as usize).copied().unwrap_or(-1)
        }
    }

    /// playOneShot: start a cast of `element`; `wants_release` is whether a release handler rides it, `held` whether
    /// the Morrowind arm holds the release for its key, `rate` the cast's rate. False when refused.
    pub fn play_one_shot(&mut self, element: i64, wants_release: bool, held: bool, rate: f64) -> bool {
        if self.is_playing_anim() || self.hold || self.recover > 0.0 {
            return false;
        }
        if magic_anim_filename(element).is_none() {
            return false;
        }
        self.element = Some(element);
        self.current_frame = 0;
        self.acc = 0.0;
        self.release_pending = wants_release;
        self.hold = held;
        self.held_age = 0.0;
        self.period = CAST_FRAME_PERIOD / valid_cast_rate(rate);
        self.recover = CAST_RECOVER_S / valid_cast_rate(rate);
        true
    }

    fn raise(&mut self) -> bool {
        std::mem::replace(&mut self.release_pending, false)
    }

    /// tick: step the hands by `dt`; `arm_released` is the held release's answer this tick (the arm crossed its key, or
    /// no longer casts). Answers (the step crossed the release, a release handler ran).
    pub fn tick(&mut self, dt: f64, arm_released: bool) -> (bool, bool) {
        let mut released = false;
        let mut raised = false;
        if self.recover > 0.0 {
            self.recover = jsmath::max(0.0, self.recover - if dt.is_finite() && dt > 0.0 { dt } else { 0.0 });
        }
        if self.hold {
            self.held_age += dt;
            if arm_released || self.held_age >= HELD_RELEASE_MAX_S {
                self.hold = false;
                released = true;
                raised |= self.raise();
            }
        }
        if !self.is_playing_anim() {
            self.acc = 0.0;
            return (released, raised);
        }
        self.acc += dt;
        while self.acc >= self.period && self.current_frame >= 0 {
            self.acc -= self.period;
            self.current_frame += 1;
            if self.current_frame == RELEASE_FRAME && !self.hold {
                released = true;
                raised |= self.raise();
            }
            if self.current_frame >= FRAME_INDICES.len() as i64 {
                self.current_frame = -1;
            }
            // a period of 0 or less never ends in the JS (it cannot happen: the rate is clamped)
            if !(self.period > 0.0) {
                break;
            }
        }
        (released, raised)
    }
}

/// Where the two hands sit (spellHandRects): the left upright, the right the same drawing mirrored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandRects {
    /// The left hand.
    pub left: crate::view::Rect,
    /// The right hand (drawn with u from 1 to 0).
    pub right: crate::view::Rect,
}

/// spellHandRects: the hands of record `rec_w` x `rec_h` on a `view_w` x `view_h` screen.
pub fn spell_hand_rects(
    view_w: f64,
    view_h: f64,
    rec_w: f64,
    rec_h: f64,
    frame_index: i64,
    element: Option<i64>,
    offset_height: f64,
) -> HandRects {
    let sx = view_w / NATIVE_SPELL_W;
    let sy = view_h / NATIVE_SPELL_H;
    let small = frame_index == 0 || frame_index == 5 || (element == Some(element_types::FIRE) && frame_index == 4);
    let offset_width = if small { SMALL_FRAME_ADJUST } else { 0.0 };
    let w = rec_w * sx;
    let h = rec_h * sy;
    let y = view_h - h - offset_height;
    HandRects {
        left: crate::view::Rect { x: view_w * offset_width, y, w, h },
        right: crate::view::Rect { x: view_w * (1.0 - offset_width) - w, y, w, h },
    }
}

/// readiedHandsFrame: the readied spell's hands (frame 0) or none (-1). `spell` is its (range type, element); a
/// caster-only spell (range type 0) holds nothing.
pub fn readied_hands_frame(spell: Option<(i64, i64)>, cast_playing: bool) -> i64 {
    match spell {
        Some((range_type, element)) if !cast_playing && range_type != 0 && magic_anim_filename(element).is_some() => {
            READIED_HANDS_FRAME
        }
        _ => -1,
    }
}
