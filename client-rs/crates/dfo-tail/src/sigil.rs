//! Sigils, their sets and the Sigil Broker (`src/systems/sigil`, `src/scenes/sigilBrokerPool.js`).
//!
//! The words and the card model a sigil and a set show live in `dfo_items::sigils` (`sigilLines`, `sigilView`,
//! `setState`, `setCardView`, `wornSetPieces`, `setPlacesWorn`, `reachOfRanks`); this module calls them and holds the
//! rest the client runs:
//!
//! - `grow`: a sigil's chance, roll, drink and blow (`src/systems/sigil/sigil.js`).
//! - `reach`: a set's reach and the catch-up drink (`src/systems/sigil/setReach.js`).
//! - `sets`: the set rolls, a stage's numbers, the whole drink and the stat fold (`src/systems/sigil/sigilSets.js`, `src/systems/sigil/sigilSetPowers.js`).
//! - `broker`: the Broker's day, purse, offer state, record, owed list and dismantle (`src/systems/sigil/sigilBroker.js`).
//! - `pool`: where the Broker stands, her turn, her cage's door and her words (`src/scenes/sigilBrokerPool.js`).
//!
//! The JS client decides the rolls, the drinks, the blow and the Broker's sales: `notes/sigil.md` lists each.

// `!(x > 0.0)` is the JS's own test: NaN fails it, as there
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod broker;
pub mod grow;
pub mod pool;
pub mod reach;
pub mod sets;
