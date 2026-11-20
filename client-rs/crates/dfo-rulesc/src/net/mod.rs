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
