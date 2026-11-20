//! A career's passive specials and the sunlight seam: `src/systems/passiveSpecials.js` - the amounts and rounds
//! (SUN_DAMAGE_AMOUNT and its kin, MAGERY_REDUCED_FRACTION, MAGERY_UNABLE, FIGHTER_TRAINERS_FACTION), the place's
//! flags (playerInSunlight, playerInDarkness, playerInHolyPlace), the career's bits (careerSunDamage,
//! careerHolyDamage, careerLightMagery, careerDarknessMagery) and the per-round pass (passiveSpecialsMagicRound).
//!
//! The host (setPassiveSpecialsHost) is passed in as a [`PassiveHost`], None for none registered. careerSunAverse is
//! already in dfo-powers `forms::vampirism` (career_sun_averse); the caller hands its answer to the round. The round
//! answers what it does (the heal, the burns, the maximum magicka's modifier); the caller applies them and clamps
//! the magicka to its new maximum, as the accessor's owner.

use dfo_sheet::special::SPECIAL_ABILITY_BITS;
use dfo_travel::clock::is_day_from_minutes;

/// `SUN_DAMAGE_AMOUNT`, `HOLY_DAMAGE_AMOUNT`, `REGENERATE_AMOUNT`.
pub const SUN_DAMAGE_AMOUNT: f64 = 12.0;
pub const HOLY_DAMAGE_AMOUNT: f64 = 12.0;
pub const REGENERATE_AMOUNT: f64 = 1.0;
/// `SUN_DAMAGE_PER_ROUNDS`, `HOLY_DAMAGE_PER_ROUNDS`, `REGENERATE_PER_ROUNDS`.
pub const SUN_DAMAGE_PER_ROUNDS: f64 = 4.0;
pub const HOLY_DAMAGE_PER_ROUNDS: f64 = 4.0;
pub const REGENERATE_PER_ROUNDS: f64 = 4.0;
/// `MAGERY_REDUCED_FRACTION`, `MAGERY_UNABLE`.
pub const MAGERY_REDUCED_FRACTION: f64 = -0.33;
pub const MAGERY_UNABLE: f64 = -10_000_000.0;
/// `FIGHTER_TRAINERS_FACTION`: the holy pair's second member.
pub const FIGHTER_TRAINERS_FACTION: f64 = 849.0;
/// `REGENERATION_FLAGS` (src/systems/specialAdvantages.js): general, in darkness, in light, while immersed.
const REGEN_GENERAL: f64 = 8.0;
const REGEN_IN_DARKNESS: f64 = 2.0;
const REGEN_IN_LIGHT: f64 = 1.0;
const REGEN_WHILE_IMMERSED: f64 = 4.0;

/// The host's answers (`setPassiveSpecialsHost`): `now` None for a host with no clock; a missing answer is false.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PassiveHost {
    pub now: Option<f64>,
    pub inside: bool,
    pub in_prison: bool,
    pub holy_place: bool,
    pub swimming: bool,
    pub in_dungeon: bool,
}

/// `playerInSunlight(nowMinutes)`: day, outside and not in prison; the clock passed, else the host's, else 0.
pub fn player_in_sunlight(host: Option<&PassiveHost>, now: Option<f64>) -> bool {
    let now = now.or_else(|| host.and_then(|h| h.now)).unwrap_or(0.0);
    is_day_from_minutes(now) && !host.is_some_and(|h| h.inside) && !host.is_some_and(|h| h.in_prison)
}

/// `playerInDarkness(nowMinutes)`: not in sunlight; idle (false) with no host and no clock.
pub fn player_in_darkness(host: Option<&PassiveHost>, now: Option<f64>) -> bool {
    (host.is_some() || now.is_some()) && !player_in_sunlight(host, now)
}

/// `playerInHolyPlace()`.
pub fn player_in_holy_place(host: Option<&PassiveHost>) -> bool {
    host.is_some_and(|h| h.holy_place)
}

/// `careerSunDamage(career)`: `bitfield` the career's abilityFlagsAndSpellPointsBitfield (0 for none).
pub fn career_sun_damage(bitfield: f64) -> bool {
    dfo_js::to_int32(bitfield) & SPECIAL_ABILITY_BITS.sun_damage as i32 != 0
}

/// `careerHolyDamage(career)`.
pub fn career_holy_damage(bitfield: f64) -> bool {
    dfo_js::to_int32(bitfield) & SPECIAL_ABILITY_BITS.holy_damage as i32 != 0
}

/// `careerLightMagery(career)`: 1 unable, 2 reduced, 0 none.
pub fn career_light_magery(bitfield: f64) -> i32 {
    (dfo_js::to_int32(bitfield) >> 6) & 3
}

/// `careerDarknessMagery(career)`.
pub fn career_darkness_magery(bitfield: f64) -> i32 {
    (dfo_js::to_int32(bitfield) >> 8) & 3
}

/// What the round reads of the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoundIn {
    /// The round (`nowMinutes`) the `% 4` gates count.
    pub now_minutes: f64,
    /// The world clock (`clockMinutes`) every day and night read is.
    pub clock_minutes: f64,
    /// The career's `regeneration` flag (0 for none).
    pub regeneration: f64,
    /// The career's abilityFlagsAndSpellPointsBitfield (0 for none).
    pub bitfield: f64,
    /// careerSunAverse(entity).
    pub sun_averse: bool,
    /// A live racial override's holyDamage.
    pub override_holy: bool,
    /// The maximum magicka with its modifier zeroed.
    pub max_magicka_bare: f64,
    /// onlineMpOf(entity): Renown's and the folds' magicka.
    pub online_mp: f64,
    /// The enchantment fold's maxMagicka.
    pub enchant_max_magicka: f64,
}

/// What the round does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoundOut {
    /// What the career's regeneration heals (0 for none).
    pub heal: f64,
    /// The burns, in order (the sun's, then the holy place's).
    pub hurts: Vec<f64>,
    /// The maximum magicka's new modifier: the enchantment fold's plus the magery's.
    pub max_magicka_modifier: f64,
}

/// `passiveSpecialsMagicRound(entity, { nowMinutes, clockMinutes, sinks })` for the player (no other entity has
/// these). `regen_share` is src/systems/courtRules.js regenShare(n, 'career', player).
pub fn passive_specials_magic_round(
    r: &RoundIn,
    host: Option<&PassiveHost>,
    regen_share: &mut dyn FnMut(f64) -> f64,
) -> RoundOut {
    let mut out = RoundOut::default();
    let is_day = is_day_from_minutes(r.clock_minutes);
    let regen = r.regeneration;
    if r.now_minutes % REGENERATE_PER_ROUNDS == 0.0 && regen != 0.0 && !regen.is_nan() {
        let dungeon = host.is_some_and(|h| h.in_dungeon);
        let regenerate = if regen == REGEN_GENERAL {
            true
        } else if regen == REGEN_IN_DARKNESS {
            !is_day || dungeon
        } else if regen == REGEN_IN_LIGHT {
            is_day && !dungeon
        } else if regen == REGEN_WHILE_IMMERSED {
            host.is_some_and(|h| h.swimming)
        } else {
            false
        };
        let held = if regenerate { regen_share(REGENERATE_AMOUNT) } else { 0.0 };
        if held > 0.0 {
            out.heal = held;
        }
    }
    if r.now_minutes % SUN_DAMAGE_PER_ROUNDS == 0.0 && r.sun_averse && player_in_sunlight(host, Some(r.clock_minutes)) {
        out.hurts.push(SUN_DAMAGE_AMOUNT);
    }
    if r.now_minutes % HOLY_DAMAGE_PER_ROUNDS == 0.0
        && (career_holy_damage(r.bitfield) || r.override_holy)
        && player_in_holy_place(host)
    {
        out.hurts.push(HOLY_DAMAGE_AMOUNT);
    }
    let raw = dfo_motor::jsmath::max(0.0, r.max_magicka_bare - r.online_mp);
    let penalty = |m: i32| match m {
        2 => (raw * MAGERY_REDUCED_FRACTION).trunc(),
        1 => MAGERY_UNABLE,
        _ => 0.0,
    };
    let mut magery = 0.0;
    if !is_day || host.is_some_and(|h| h.inside) {
        magery += penalty(career_light_magery(r.bitfield));
    }
    if player_in_sunlight(host, Some(r.clock_minutes)) {
        magery += penalty(career_darkness_magery(r.bitfield));
    }
    out.max_magicka_modifier = r.enchant_max_magicka + magery;
    out
}
