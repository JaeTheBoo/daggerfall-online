//! src/systems/n*.js .. r*.js.

// The ports keep the JS's own shape: `!(a > 0)` is true for a NaN where `a <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod own_powers;
pub mod own_storage;
pub mod pack_refusals;
pub mod page_query;
pub mod pile_from;
pub mod player_casts;
pub mod pocket_home;
pub mod portal_ask;
pub mod portal_book;
pub mod portal_say;
pub mod portal_stone;
pub mod power_blows;
pub mod practice_door;
pub mod prize_origin;
pub mod realm_copy_mark;
pub mod renown_loot;
pub mod road_encounters;
