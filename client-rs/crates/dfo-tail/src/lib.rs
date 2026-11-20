//! The long tail's client rules, ported from the JS in `src/` and held to it by `conformance/tail.fixture.mjs`:
//!
//! - `revenant`: the Revenant system (`src/systems/revenant`).
//! - `legacy`: Project Legacy, the family line (`src/systems/legacy`).
//! - `sigil`: sigils, their sets and the broker (`src/systems/sigil`).
//! - `decor`: housing decor (`src/systems/decor`, `src/net/decorLaw.js`).
//! - `yards`: merchant yards, shipyards and the yards' acts and laws (`src/systems/merchantYards.js`,
//!   `src/systems/shipyards.js`, `src/systems/yardActs.js`, `src/net/yardCellLaw.js`, `src/net/yardPush.js`, `src/net/yardRange.js`).
//! - `song`: the song names quests use (`src/systems/song/songFiles.js`). What plays and how it sounds is
//!   `dfo-audio`'s.
//!
//! The servers referee rewards, placements and ownership: this crate holds what the client shows and the intents it
//! sends. Each part's `notes/<part>.md` lists, under CLIENT-DECIDES, every outcome the JS client still decides there.

pub mod decor;
pub mod legacy;
pub mod revenant;
pub mod sigil;
pub mod song;
pub mod yards;

pub use dfo_sea::js;
