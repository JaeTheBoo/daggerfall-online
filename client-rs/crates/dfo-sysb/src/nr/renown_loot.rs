//! Loot-ease grown with Renown (src/systems/renownLoot.js): the share of the buff a roll on this page takes, in
//! quarters. The knob's own move is dfo-travel's [`loot_eased`].

pub use dfo_travel::rest_items::loot_eased;

/// The buff at each Renown stage (0..4), in quarters: half, three quarters, all, five quarters, half again.
pub const RENOWN_LOOT_QUARTERS: [f64; 5] = [2.0, 3.0, 4.0, 5.0, 6.0];
/// Offline there is no Renown: the buff whole.
pub const RENOWN_LOOT_OFFLINE_QUARTERS: f64 = 4.0;

/// `renownLootQuarters({ online, renown })`: offline the whole; online the stage the roller's Renown opens (the
/// first while the page does not know it). `renown` is the JS number (`Number.isSafeInteger` decides).
pub fn renown_loot_quarters(online: bool, renown: f64) -> f64 {
    if !online {
        return RENOWN_LOOT_OFFLINE_QUARTERS;
    }
    let safe = renown.is_finite() && renown.fract() == 0.0 && renown.abs() <= 9_007_199_254_740_991.0;
    let stage = dfo_items::sigils::renown_sigil_stage(safe.then_some(renown as i64)).max(0);
    RENOWN_LOOT_QUARTERS[stage.min(4) as usize]
}
