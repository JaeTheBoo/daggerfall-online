//! src/net: the laws the relay, the homes and the game server share with the page. The page reads them to show a
//! frame or a save the way the server will judge it, and to shape the intents it sends.

pub mod realm;
pub mod v;
// src/net/chainLaw.js
pub mod chain_law;
// src/net/bossBody.js
pub mod boss_body;
// eliteGates/
pub mod elite_gates;

/// `SEA_HOLD_F` (src/net/sea/seaPrizeLaw.js): the pack word for a prize's piece taken from a ship's hold.
pub const SEA_HOLD_F: &str = "hold";
// src/net/raiseWord.js
pub mod raise_word;
// sea/
pub mod sea;
// src/net/stepSay.js, with src/net/realm/stepLaw.js's page half
pub mod step_say;
// src/net/boardLaw.js (the page's half)
pub mod board_law;
// src/net/loneSleep.js (the pure part)
pub mod lone_sleep;
