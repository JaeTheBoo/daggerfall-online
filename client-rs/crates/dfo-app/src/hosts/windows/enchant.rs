//! The enchantment context's display seams (src/scenes/hostEnchant.js `createEnchantCtx`): the two the sky answers,
//! the season in ExtraSpellPts' own order and the moons' phases. Every other door of the context lands a spell, a
//! drain or a summon: the server's, so the client stands none of them.

use dfo_travel::clock::{date_from_classic_minutes, lunar_phases_from_minutes, season_value, LunarPhase, Season};

pub const UNPORTED: &[(&str, &str)] = &[
    (
        "enchant",
        "src/scenes/hostEnchant.js:standLooseFoe (a released soul's or a summon's spot: the server stands foes)",
    ),
    ("enchant", "src/systems/enchantments.js:setDefaultEnchantCtx (the payloads: the server lands an item's spell)"),
];

#[derive(Default)]
pub struct EnchantCtx;

impl EnchantCtx {
    /// `season()`: ExtraSpellPts' param order (DuringWinter 0 .. DuringFall 3), the calendar's two ends swapped.
    pub fn season(minutes: f64) -> u8 {
        match season_value(&date_from_classic_minutes(minutes)) {
            Season::Winter => 0,
            Season::Fall => 3,
            s => s as u8,
        }
    }

    /// `moonPhase(param)`: 4 full, 5 half (waxing or waning), 6 new, on either moon; any other param is false.
    pub fn moon_phase(minutes: f64, param: u8) -> bool {
        let (m, s) = lunar_phases_from_minutes(minutes);
        let either = |ps: &[LunarPhase]| ps.contains(&m) || ps.contains(&s);
        match param {
            4 => either(&[LunarPhase::Full]),
            5 => either(&[LunarPhase::HalfWax, LunarPhase::HalfWane]),
            6 => either(&[LunarPhase::New]),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_season_is_extra_spell_points_order_and_a_moon_shows_some_phase() {
        // a classic year is 12 months of 30 days: each month's first minute
        let seasons: Vec<u8> = (0..12).map(|m| EnchantCtx::season(f64::from(m) * 30.0 * 1440.0)).collect();
        assert!(seasons.iter().all(|s| *s <= 3));
        assert!(seasons.contains(&0) && seasons.contains(&3), "{seasons:?}");
        assert!(!EnchantCtx::moon_phase(0.0, 7));
        let any = (0..32).any(|d| EnchantCtx::moon_phase(f64::from(d) * 1440.0, 4));
        assert!(any, "a full moon in a month");
    }
}
