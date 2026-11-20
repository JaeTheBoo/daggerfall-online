//! The combat rules the client shows and predicts, ported from `src/combat`, `src/characters/weaponStates.js` and
//! the combat parts of `src/net`. The game server decides damage and hits; what is ported here is what the client
//! computes to show a fight and to build the intent it sends. Where the JS client still computes an outcome the server
//! takes on its word, the port matches it and the crate's README lists it under CLIENT-DECIDES.
//!
//! Each module names the JS file it ports and is held to it by `conformance/combat_*.fixture.mjs`.

pub mod blood;
pub mod damage;
pub mod feel;
pub mod gun;
pub mod hands;
pub mod reach;
pub mod swing;
pub mod technique;
pub mod terms;
