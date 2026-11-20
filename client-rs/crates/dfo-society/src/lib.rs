//! The living world's people as the client shows them, ported from the JS rules in `src/`: player guilds
//! ([`guild_law`], [`guild_shop`], [`guild_book`]), the classic guilds' ranks ([`guild_rank`]), the party and friends
//! ([`party_scale`], [`party_map`], [`social`], `party_*`), talk ([`talk`], [`talk_text`], [`talk_macros`]), the
//! living world's towns, roads and regards (`lw_*`, [`regard`]) and the automap (`automap*`).
//!
//! The `conformance/society*.fixture.mjs` files run the JS; the tests in `tests/` hold this crate to them.

// The port keeps the JS's own shape: `!(a > 0)` is true for a NaN where `a <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

pub mod automap;
pub mod automap_floors;
pub mod automap_pick;
pub mod automap_store;
pub mod faction_standing;
pub mod guild_arms;
pub mod guild_book;
pub mod guild_hall_reveal;
pub mod guild_law;
pub mod guild_powers;
pub mod guild_rank;
pub mod guild_service_actions;
pub mod guild_service_flow;
pub mod guild_services;
pub mod guild_shop;
pub mod guild_stock;
pub mod guild_vault;
pub mod guild_words;
pub mod guilds;
pub mod jstext;
pub mod lw_beyond_ways;
pub mod lw_caravan_door;
pub mod lw_carried;
pub mod lw_census;
pub mod lw_companies;
pub mod lw_day_plan;
pub mod lw_deep_route;
pub mod lw_friend_word;
pub mod lw_keepsake;
pub mod lw_lines;
pub mod lw_lives;
pub mod lw_living_street;
pub mod lw_living_switch;
pub mod lw_living_talk;
pub mod lw_living_town;
pub mod lw_looks;
pub mod lw_math;
pub mod lw_meetups;
pub mod lw_outlaws;
pub mod lw_patrons;
pub mod lw_people;
pub mod lw_places;
pub mod lw_port_crews;
pub mod lw_quarry;
pub mod lw_relations_full;
pub mod lw_seed;
pub mod lw_stir;
pub mod lw_town_paths;
pub mod lw_trips;
pub mod lw_trouble;
pub mod lw_wagons;
pub mod lw_watched_origin;
pub mod lw_ways;
pub mod party_arrival;
pub mod party_js;
pub mod party_map;
pub mod party_ping;
pub mod party_ping_caption;
pub mod party_rest_law;
pub mod party_scale;
pub mod party_travel;
pub mod party_travel_law;
pub mod party_walk;
pub mod regard;
pub mod root_collation;
pub mod social;
pub mod talk;
pub mod talk_buildings;
pub mod talk_macros;
pub mod talk_session;
pub mod talk_text;
pub mod talk_world;
pub mod town_js;
pub mod town_tables;
