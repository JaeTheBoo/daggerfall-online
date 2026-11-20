//! Tavern cards: the Hold'em law, the patrons, the offline evening, the relay's table as the client folds it, the relay
//! frames' checks, the cash-out receipt's reader, the stakes' book, a card's worth and customs, where cards come from,
//! and the card panel's words.
//!
//! CLIENT-DECIDES, today: the offline evening (`session`) deals, plays the patrons and settles every pot on the device,
//! so the gold a player takes from the tavern's regulars is the client's to say; the foe's card, the guild quest's card
//! and an opened pack's five cards (`sources`) are rolled on the device where no realm home judges the act.
//! `conformance/arena-card.fixture.mjs` records the JS; `tests/card.rs` replays it.

pub mod holdem;
pub mod hud;
pub mod js;
pub mod law;
pub mod patrons;
pub mod receipt;
pub mod remote;
pub mod session;
pub mod sources;
pub mod stakes;
pub mod worth;
