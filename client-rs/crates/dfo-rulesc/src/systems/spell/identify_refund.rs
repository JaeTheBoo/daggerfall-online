//! src/systems/spell/identifyRefund.js: the Identify effect's price, which the identify window charges and the most its refund
//! gives back. The cast's own price (src/systems/spellcost.js calculateCastCost with the player's modifiers) is the caller's:
//! dfo-magic `calculate_cast_cost` and `apply_player_cost_mods`.
//!
//! Full paths of the JS this module ports: `src/systems/spell/identifyRefund.js`.

use dfo_magic::record::{SpellEffect, SpellRecord};

/// Identify.cs:54-55: the refund never drops below 5.
pub const IDENTIFY_REFUND_FLOOR: f64 = 5.0;

/// `identifyRefund(spell, identifyEffect, caster)`: the effect priced alone, as a copy of its spell holding only it
/// (the range type and the signature path kept), at least the floor. `sp_of` prices a spell as the caster casts it.
pub fn identify_refund(spell: &SpellRecord, identify: &SpellEffect, sp_of: &dyn Fn(&SpellRecord) -> f64) -> f64 {
    let alone = SpellRecord { effects: vec![identify.clone()], ..spell.clone() };
    crate::js::max(IDENTIFY_REFUND_FLOOR, sp_of(&alone))
}
