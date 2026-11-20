//! Client rules for the arena, duels, the wild zone, tavern cards and King's Gambit, ported from the JS in `src/`.
//!
//! The servers referee bouts, duels, wild-zone fights, bets and card hands. This crate holds what the client needs
//! to show and predict, and the intents it sends. Where today's JS client decides an outcome itself, the port keeps
//! that behaviour so both clients match; `CLIENT-DECIDES` in a module's docs names each such place.
//! `conformance/arena-*.fixture.mjs` records the JS; `tests/` replays it.

pub mod arena;
pub mod card;
mod common;
pub mod duel;
pub mod gambit;
pub mod pvp;
pub mod wild;
