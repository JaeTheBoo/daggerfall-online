//! Trades and their kin, ported from the JS in `src/` and held to it by `conformance/trades.fixture.mjs` (one part
//! per group under `conformance/trades/`): [`professions`]; [`bounty`] and [`hunt`]; [`lockpick`], [`festival`] and
//! [`pass`]; [`upkeep`], [`wagon`] and [`horse`]. The servers decide rewards, fines and ownership: the client shows
//! these numbers and sends intents.

pub mod bounty;
pub mod festival;
pub mod horse;
pub mod hunt;
pub mod lockpick;
pub mod pass;
pub mod professions;
pub mod upkeep;
pub mod wagon;
