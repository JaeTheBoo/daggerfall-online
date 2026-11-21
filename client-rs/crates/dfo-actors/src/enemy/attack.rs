//! A foe's attack and cast choices: the pure rules of src/characters/enemy/enemyAttack.js and src/characters/enemy/enemyCasting.js.
//!
//! CLIENT-DECIDES: a page-hosted foe rolls when to swing (`attack_roll_passes`, `reset_melee_timer`,
//! src/characters/enemy/enemyAttack.js:57, :67) and which spell to cast (`pick_ranged_spell`, src/characters/enemy/enemyCasting.js:57, :119); the server would
//! need the foe's spell list, its live speed and the shared DFRandom stream to roll them. The per-foe drivers
//! (`EnemyAttack`, `EnemyCaster`) step the host's swing machine and stay with the host port.

pub const BLOW_SWING_LATE: f64 = 0.25;
pub const ATTACK_SPEED_FLOOR: f64 = 8.0;
pub const ATTACK_YAW_DEG: f64 = 22.5;
pub const MELEE_TIMER_MIN_MS: f64 = 1500.0;
pub const MELEE_TIMER_MAX_MS: f64 = 3000.0;
pub const MELEE_TIMER_LEVEL_MS: f64 = 50.0;
pub const MELEE_TIMER_REFLEX_MS: f64 = 450.0;
pub const BOW_SHOT_CHANCE: f64 = 1.0 / 32.0;
pub const RANGED_SPELL_CHANCE: f64 = 1.0 / 40.0;
pub const SPELL_YAW_DEG: f64 = 22.5;

/// `resetMeleeTimer(playerLevel, reflexes, roll)`: seconds to the next melee decision (`roll` in [0, 1)).
pub fn reset_melee_timer(player_level: f64, reflexes: f64, roll: f64) -> f64 {
    let mut t = MELEE_TIMER_MIN_MS + (roll * (MELEE_TIMER_MAX_MS + 1.0 - MELEE_TIMER_MIN_MS)).floor();
    t -= MELEE_TIMER_LEVEL_MS * (player_level - 10.0);
    t += MELEE_TIMER_REFLEX_MS * (reflexes - 2.0);
    if t < 0.0 {
        t = 0.0;
    }
    t / 980.0
}

/// `attackRollPasses(liveSpeed, randFn)` with the stream's next draw `rand` (DFRandom.rand, a 15-bit value).
pub fn attack_roll_passes(live_speed: f64, rand: u32) -> bool {
    let speed = crate::shared::jsmath::max(ATTACK_SPEED_FLOOR, live_speed);
    // JS `%` and `>>` on doubles: `speed >> 3` is ToInt32 first.
    let shift = (crate::shared::to_i32(speed) >> 3) as f64 + 6.0;
    (rand as f64) % speed >= shift
}

/// A spell's `rangeType`: 0 CasterOnly, 1 ByTouch, 2 SingleTargetAtRange, 3 AreaAroundCaster, 4 AreaAtRange.
pub type RangeType = f64;

fn pick(
    magicka: Option<f64>,
    spells: &[RangeType],
    keep: fn(RangeType) -> bool,
    roll: f64,
    already_on: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    if magicka.unwrap_or(0.0) <= 0.0 {
        return None;
    }
    let found: Vec<usize> = (0..spells.len()).filter(|i| keep(spells[*i])).collect();
    if found.is_empty() {
        return None;
    }
    let at = (roll * found.len() as f64).floor();
    let i = *found.get(at as usize)?;
    (!already_on(i)).then_some(i)
}

/// `pickRangedSpell(entity, target, rolls)`: the index into the foe's spells of the ranged one it casts, or `None`
/// (out of magicka, none ranged, or `already_on(index)`: all its effects are already on the target).
pub fn pick_ranged_spell(
    magicka: Option<f64>,
    spells: &[RangeType],
    roll: f64,
    already_on: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    pick(magicka, spells, |r| r == 2.0 || r == 4.0, roll, already_on)
}

/// `pickTouchSpell(entity, target, rolls)`: as `pick_ranged_spell` for the touch and caster-only spells.
pub fn pick_touch_spell(
    magicka: Option<f64>,
    spells: &[RangeType],
    roll: f64,
    already_on: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    pick(magicka, spells, |r| r == 1.0 || r == 0.0, roll, already_on)
}

/// `hasMagickaToCast(entity)`.
pub fn has_magicka_to_cast(magicka: Option<f64>) -> bool {
    magicka.unwrap_or(0.0) > 0.0
}

/// `hasRangedSpell(entity)`.
pub fn has_ranged_spell(magicka: Option<f64>, spells: &[RangeType]) -> bool {
    has_magicka_to_cast(magicka) && spells.iter().any(|r| *r == 2.0 || *r == 4.0)
}
