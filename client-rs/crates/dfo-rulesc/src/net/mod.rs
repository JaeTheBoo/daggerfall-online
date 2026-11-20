//! src/net: the laws the relay, the homes and the game server share with the page. The page reads them to show a
//! frame or a save the way the server will judge it, and to shape the intents it sends.

pub mod realm;
pub mod v;
// chainLaw.js
pub mod chain_law;
// bossBody.js
pub mod boss_body;
// eliteGates/
pub mod elite_gates;

/// `SEA_HOLD_F` (sea/seaPrizeLaw.js): the pack word for a prize's piece taken from a ship's hold.
pub const SEA_HOLD_F: &str = "hold";
// raiseWord.js
pub mod raise_word;
// sea/
pub mod sea;
// stepSay.js, with stepLaw.js's page half
pub mod step_say;
// boardLaw.js (the page's half)
pub mod board_law;
// loneSleep.js (the pure part)
pub mod lone_sleep;
