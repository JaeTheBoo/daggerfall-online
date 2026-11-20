//! The port's own ship dressing (src/systems/naval): a ship's flag (`flag`), her sailcloth (`sail_cloth`), the
//! crates and chests on her deck (`deck_fittings`) and her gun deck at work (`gun_deck`). Display data only: the
//! fleet's ledger and the battle's outcomes are the server's.

pub mod deck_fittings;
pub mod flag;
pub mod gun_deck;
pub mod sail_cloth;
