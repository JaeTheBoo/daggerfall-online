//! The player motor, ported from `src/player/motor.js`.
//!
//! The game server replays each motor update the client sends (`game-server/src/shadow.js`), so this port must
//! land on the same numbers as the JS, bit for bit. `conformance/` records JS traces; the tests here replay them.
