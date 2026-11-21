//! Whose own powers count (src/systems/ownPowers.js). `ownPowers` is dfo-magic's ([`own_powers`]); this adds
//! `servedRecord`, a player's record a game server rolls from.

pub use dfo_magic::power::{own_powers, Who};

/// `servedRecord(entity)`: a player's record a game server rolls from.
pub fn served_record(e: Who) -> bool {
    e.is_player && e.served_player
}
