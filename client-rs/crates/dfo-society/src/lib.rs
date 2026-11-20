//! The living world's people as the client shows them, ported from the JS rules in `src/`:
//!
//! - [`guild_law`], [`guild_shop`]: a player guild's ranks, powers, names and shop (`src/net/guild/`). The account
//!   service decides every guild act; the client checks a button before it sends the intent.
//! - [`guild_rank`]: the classic guilds' rank law (`src/systems/guild/guilds.js`), as the rank book shows it.
//! - [`party_scale`], [`party_map`], [`social`]: the party's weight in a fight, the Shared Cartography sender, and the
//!   hub's `social` frames as the friends and party panels show them.
//! - [`talk`]: the talk window's tone, knowledge and compass rules (`src/systems/talk/`).
//! - [`lw_seed`], [`regard`]: the living world's seeds and a character's regard of its residents.
//! - [`automap`]: the automap's model of a dungeon: what is revealed, visited, and found under a point.
//!
//! - [`talk_text`]: the talk macros' walk over TEXT.RSC tokens, which reach it through [`talk_text::TextRecords`].
//!
//! `conformance/society.fixture.mjs` runs the JS; `tests/conformance.rs` holds this crate to it.

// The port keeps the JS's own shape: `!(a > 0)` is true for a NaN where `a <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

pub mod automap;
pub mod guild_law;
pub mod guild_rank;
pub mod guild_shop;
pub mod jstext;
pub mod lw_seed;
pub mod party_map;
pub mod party_scale;
pub mod regard;
pub mod social;
pub mod talk;
pub mod talk_text;
pub mod faction_standing;
pub mod guild_arms;
pub mod guild_book;
pub mod guild_hall_reveal;
pub mod guild_powers;
pub mod guild_service_actions;
pub mod guild_service_flow;
pub mod guild_services;
pub mod guild_stock;
pub mod guild_vault;
pub mod guild_words;
pub mod guilds;
pub mod root_collation;
