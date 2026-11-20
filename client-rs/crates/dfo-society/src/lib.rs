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
pub mod talk_buildings;
pub mod talk_macros;
pub mod talk_session;
pub mod talk_text;
pub mod talk_world;
pub mod automap_floors;
pub mod automap_pick;
pub mod automap_store;
pub mod party_arrival;
pub mod party_fdlibm;
pub mod party_js;
pub mod party_ping;
pub mod party_ping_caption;
pub mod party_rest_law;
pub mod party_travel;
pub mod party_travel_law;
pub mod party_walk;
