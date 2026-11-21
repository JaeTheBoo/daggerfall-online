//! Mora's set's price on my spells (`src/systems/sigil/sigilSetPowers.js` setCastCost): Waters of Oblivion, the set's
//! four-piece tier, takes its share off what a spell of mine costs. It is one of calculateCastCost's port modifiers
//! (dfo-magic `cost::apply_player_cost_mods` runs them, rounding and flooring at 1); the awake tiers are dfo-tail
//! `sigil::sets::awake_tiers`.

use dfo_tail::sigil::sets::AwakeTiers;

/// `setCastCost(entity, sp)`: `sp` less Waters of Oblivion's `less` per cent while that tier is awake, else `sp`.
///
/// CLIENT-DECIDES: src/systems/sigil/sigilSetPowers.js:1139 - the set's share off a spell's magicka.
pub fn set_cast_cost(tiers: Option<&AwakeTiers>, sp: f64) -> f64 {
    let waters =
        tiers.and_then(|t| t.iter().find(|(id, _)| id == "mora")).and_then(|(_, ts)| ts.get(1).copied().flatten());
    match waters {
        Some(v) => {
            let less = v.iter().find(|(k, _)| k == "less").map_or(f64::NAN, |(_, x)| *x);
            (sp * (100.0 - less)) / 100.0
        }
        None => sp,
    }
}
