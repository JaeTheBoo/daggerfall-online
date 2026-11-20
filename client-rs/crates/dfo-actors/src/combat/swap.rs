//! `src/combat/weapon/swapPace.js`: the weapon swap pause drains at DFU's pace in the open PvP zone and twice as fast
//! everywhere else.

/// `PVE_SWAP_PACE`.
pub const PVE_SWAP_PACE: f64 = 2.0;

/// `swapPace(pvp)`: the drain's multiplier (`pvp` = `wildHere()`, the open PvP zone).
pub fn swap_pace(pvp: bool) -> f64 {
    if pvp {
        1.0
    } else {
        PVE_SWAP_PACE
    }
}
