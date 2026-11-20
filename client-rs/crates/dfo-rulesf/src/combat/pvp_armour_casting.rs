//! Armour slowing a player's casts in a fight (`src/combat/pvpArmourCasting.js`): `pvpArmourCastSpeed` and
//! `PVP_ARMOUR_CAST_MOD`. The armour's sums (`pvpArmourCast`, `PVP_ARMOUR_CAST`) and the cost (`pvpArmourCastCost`)
//! are dfo-combat `damage::pvp`. Registering the two modifiers with the cost and the speed tables is the host's.
//!
//! CLIENT-DECIDES: only the page slows its own casts (`src/combat/pvpArmourCasting.js:34`); a client can skip it.

/// `PVP_ARMOUR_CAST_MOD`: the modifiers' name in the cost and cast-speed tables.
pub const PVP_ARMOUR_CAST_MOD: &str = "pvp-armour-cast";

/// `pvpArmourCastSpeed(entity)`: in a fight, a player casts `slow` per cent slower (dfo-combat
/// `pvp_armour_cast(..).1`); nobody else, and never out of a fight.
pub fn pvp_armour_cast_speed(in_fight: bool, is_player: bool, slow: f64) -> f64 {
    if in_fight && is_player {
        -slow
    } else {
        0.0
    }
}
