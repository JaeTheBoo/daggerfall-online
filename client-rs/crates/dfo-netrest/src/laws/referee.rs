//! `src/net/refereeUses.js`: the skill uses a swing earns where a server judges it, the swing and cast buckets, and the
//! back-turned rule Backstabbing reads.
//!
//! Full paths of the JS this module ports: `src/net/refereeUses.js`.

use std::f64::consts::PI;

use crate::js::jsmath;

/// `src/characters/weaponStates.js` SWING_FLOOR_S: a swing's five frames at their quickest.
pub const SWING_FLOOR_S: f64 = 5.0 * 0.09;
/// `src/net/refereeUses.js` SWING_CREDIT_BANK: one in each hand.
pub const SWING_CREDIT_BANK: f64 = 2.0;
/// `src/net/refereeUses.js` SWING_PAIR_FLOOR_S: a pair's flurry starts one frame into its five.
pub const SWING_PAIR_FLOOR_S: f64 = (SWING_FLOOR_S * (5.0 - 1.0)) / 5.0;
/// `src/net/refereeUses.js` REFEREE_SEND_MS.
pub const REFEREE_SEND_MS: f64 = 5000.0;
/// `src/net/refereeUses.js` REFEREE_CREDITS_MAX.
pub const REFEREE_CREDITS_MAX: f64 = 64.0;
/// `src/net/refereeUses.js` CAST_CREDIT_FLOOR_S.
pub const CAST_CREDIT_FLOOR_S: f64 = 0.35;
/// `src/net/refereeUses.js` CAST_CREDIT_BANK.
pub const CAST_CREDIT_BANK: f64 = 2.0;

/// `src/net/refereeUses.js` HOME_SWING_BANK: the two hands and a relay batch's worth of a pair's swings.
pub fn home_swing_bank() -> f64 {
    SWING_CREDIT_BANK + jsmath::ceil(REFEREE_SEND_MS / 1000.0 / SWING_PAIR_FLOOR_S)
}

/// `src/net/refereeUses.js` SWING_SKILLS: ShortBlade..CriticalStrike, as src/systems/skills.js numbers them.
pub const SWING_SKILLS: [(&str, f64); 7] = [
    ("ShortBlade", 28.0),
    ("LongBlade", 29.0),
    ("HandToHand", 30.0),
    ("Axe", 31.0),
    ("BluntWeapon", 32.0),
    ("Archery", 33.0),
    ("CriticalStrike", 34.0),
];
/// `src/net/refereeUses.js` REFEREE_SKILLS.
pub const REFEREE_SKILLS: [(&str, f64); 4] =
    [("Backstabbing", 19.0), ("Dodging", 20.0), ("Destruction", 22.0), ("Restoration", 23.0)];

/// `src/net/refereeUses.js` WEAPON_SKILLS: each weapon template's skill.
pub const WEAPON_SKILLS: [(f64, f64); 23] = [
    (113.0, 28.0),
    (114.0, 28.0),
    (115.0, 32.0),
    (116.0, 28.0),
    (117.0, 28.0),
    (118.0, 29.0),
    (119.0, 29.0),
    (120.0, 29.0),
    (121.0, 29.0),
    (122.0, 29.0),
    (123.0, 29.0),
    (124.0, 32.0),
    (125.0, 32.0),
    (126.0, 32.0),
    (127.0, 31.0),
    (128.0, 31.0),
    (129.0, 33.0),
    (130.0, 33.0),
    (513.0, 31.0),
    (514.0, 32.0),
    (560.0, 33.0),
    (562.0, 33.0),
    (563.0, 30.0),
];

/// `src/net/refereeUses.js` `swingSkillOf(w)`: Hand-to-Hand for none (-1), None for a template the table does not know.
pub fn swing_skill_of(w: Option<f64>) -> Option<f64> {
    let w = w?;
    if w == -1.0 {
        return Some(30.0);
    }
    WEAPON_SKILLS.iter().find(|(t, _)| *t == w).map(|(_, s)| *s)
}

/// `src/net/refereeUses.js` `pairedHands(right, left)`: a weapon in each hand, or neither.
pub fn paired_hands(right: f64, left: f64) -> bool {
    (right == -1.0) == (left == -1.0)
}

/// A striker's bucket: credits held and when it last refilled (ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingBank {
    /// Credits held.
    pub n: f64,
    /// When it last refilled, in ms.
    pub at: f64,
}

/// `src/net/refereeUses.js` `drawSwingCredits(bank, now, want, floorS, cap)`: takes up to `want` and answers how many.
pub fn draw_swing_credits(bank: &mut SwingBank, now: f64, want: f64, floor_s: f64, cap: f64) -> f64 {
    bank.n = jsmath::min(cap, bank.n + jsmath::max(0.0, now - bank.at) / 1000.0 / floor_s);
    bank.at = jsmath::max(bank.at, now);
    let got = jsmath::max(0.0, jsmath::min(jsmath::floor(bank.n), jsmath::floor(want)));
    bank.n -= got;
    got
}

/// `src/net/refereeUses.js` `takeSwingCredit(bank, now, floorS)`: one credit, banked to SWING_CREDIT_BANK.
pub fn take_swing_credit(bank: &mut SwingBank, now: f64, floor_s: f64) -> bool {
    draw_swing_credits(bank, now, 1.0, floor_s, SWING_CREDIT_BANK) == 1.0
}

/// `src/net/refereeUses.js` `backTurned(yaw, fx, fz, sx, sz)`: whether a foe has its back to a striker, the eight-way rule.
pub fn back_turned(yaw: f64, fx: f64, fz: f64, sx: f64, sz: f64) -> bool {
    let a = jsmath::atan2(sx - fx, sz - fz) - yaw;
    let r = ((((a * 180.0) / PI + 540.0) % 360.0) - 180.0).abs() / 45.0;
    let base = jsmath::floor(r);
    let frac = r - base;
    // a half goes to the even octant
    let o = if frac > 0.5 || (frac == 0.5 && base % 2.0 != 0.0) { base + 1.0 } else { base };
    (if o > 4.0 { 8.0 - o } else { o }) % 5.0 > 2.0
}
