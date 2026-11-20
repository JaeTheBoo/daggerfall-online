//! Trades and their kin for the native client, ported from the JS in `src/` and held to it by
//! `conformance/trades.fixture.mjs` (one part per group under `conformance/trades/`, fixtures under
//! `fixtures/trades/<group>/`).
//!
//! - [`professions`]: the professions' law, the book of acts kept until the account service answers, the materials.
//! - [`bounty`], [`hunt`]: the town's bounty board, a bounty in the quest log, the hunt's law and book, trophies.
//! - [`lockpick`], [`festival`], [`pass`]: the tumblers, the Witches' Festival, the battle pass and its season.
//! - [`upkeep`], [`wagon`], [`horse`]: horse care and wagon upkeep, the wagons' seats, paint and warden, the horse
//!   cart's wire and following.
//!
//! The servers decide rewards, fines and ownership: the client shows these numbers and sends intents.

pub mod bounty;
pub mod festival;
pub mod horse;
pub mod hunt;
pub mod lockpick;
pub mod pass;
pub mod professions;
pub mod upkeep;
pub mod wagon;
