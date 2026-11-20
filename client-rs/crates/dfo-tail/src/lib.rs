//! The long tail's client rules, ported from the JS in `src/` and held to it by `conformance/tail.fixture.mjs`:
//!
//! - `revenant`: the Revenant system (`src/systems/revenant`).
//! - `legacy`: Project Legacy, the family line (`src/systems/legacy`).
//! - `sigil`: sigils, their sets and the broker (`src/systems/sigil`).
//! - `decor`: housing decor (`src/systems/decor`, `src/net/decorLaw.js`).
//! - `yards`: merchant yards, shipyards and the yards' acts and laws (`src/systems/merchantYards.js`,
//!   `shipyards.js`, `yardActs.js`, `src/net/yardCellLaw.js`, `yardPush.js`, `yardRange.js`).
//!
//! Songs (`src/systems/song`) are heard, so they live in `dfo-audio`. The servers referee rewards, placements and
//! ownership: this crate holds what the client shows and the intents it sends. `CLIENT-DECIDES.md` lists every outcome
//! the JS client still decides.

pub mod decor;
pub mod legacy;
pub mod revenant;
pub mod sigil;
pub mod yards;

pub use dfo_sea::js;
