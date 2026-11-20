//! King's Gambit's online stakes (`src/net/gambit/gambitStakes.js`) and the device's claims store key
//! (`src/net/gambit/gambitClaims.js`).

use serde_json::Value;

/// `GAMBIT_ONLINE_STAKES`: the mod's online stakes, each player's.
pub const GAMBIT_ONLINE_STAKES: [f64; 5] = [10.0, 50.0, 200.0, 1000.0, 5000.0];
/// `GAMBIT_STAKE_BB`: a King's Gambit stake's mark in the escrow.
pub const GAMBIT_STAKE_BB: i64 = 1;
/// `GAMBIT_CLAIMS_KEY`: the device's King's Gambit results not yet settled.
pub const GAMBIT_CLAIMS_KEY: &str = "kg6.gambitClaims";

/// `gambitStakeOk(amount)`: whether `amount` is one of the stakes.
pub fn gambit_stake_ok(amount: &Value) -> bool {
    amount.as_f64().is_some_and(|x| GAMBIT_ONLINE_STAKES.contains(&x))
}
