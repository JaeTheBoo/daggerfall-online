//! The King's Gambit, the tavern's tactics board game, ported from the JS:
//!
//! - `law`: `src/net/kingsGambit.js`, the whole rules engine (board, roster, armies, reach, sight, blows, hazards,
//!   turns), its seeded draws and float32 math exact.
//! - `patrons`: `src/systems/gambit/gambitPatrons.js`, the regulars' tiers and play.
//! - `session`: `src/systems/gambit/gambitTableSession.js`, a game against a regular and the night's book; and
//!   `src/scenes/gambitTableGame.js` `regularCrown`, `gambitRegulars`.
//! - `table`: the client's half of `src/net/gambit/gambitTable.js` (words in and out, the guest's eye).
//! - `remote`: `src/systems/gambit/gambitRemoteTable.js`, the relay's table and game as this client sees them.
//! - `stakes`, `receipt`: `src/net/gambit/gambitStakes.js`, `src/net/gambit/gambitClaims.js`'s key, `src/net/gambit/gambitReceipt.js`'s reader.
//!
//! CLIENT-DECIDES: offline, against a regular, the client builds the board, rolls every blow, plays the regular, decides
//! the winner and settles the stake and the regular's night book (`session`, `law::gambit_act`,
//! `patrons::regular_step`). Online the relay does all of it and the client only predicts refusals.

mod enemy_rows;
pub mod js;
pub mod law;
pub mod patrons;
pub mod receipt;
pub mod remote;
pub mod session;
pub mod stakes;
pub mod table;
