//! What a wrecked captain's page takes out of her hold (`src/net/sea/seaPrizeLaw.js` seaPrizeTook): the service's
//! list of the pieces taken, read back as dfo-arena `wild::drop::wild_took_of` reads a fallen's, each from the hold.
//!
//! Left out: the prize's choice and its taking off the record (`prizeable`, `seaHoldOf`, `seaPrizePlaces`,
//! `takeSeaPrize`, the share and the caps) are the account service's (server-account/src/seaWreck.js).

use serde_json::Value;

use dfo_arena::wild::drop::wild_took_of;

/// `SEA_HOLD_F`: where a prize piece came from.
pub const SEA_HOLD_F: &str = "hold";

/// `seaPrizeTook(taken)`: the pieces as the page reads them back, each from the hold.
pub fn sea_prize_took(taken: &[Value]) -> Vec<Value> {
    wild_took_of(taken, &vec![SEA_HOLD_F.to_string(); taken.len()])
}
