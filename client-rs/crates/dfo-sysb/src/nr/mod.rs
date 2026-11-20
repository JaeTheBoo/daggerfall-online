//! src/systems/n*.js .. r*.js.

// The ports keep the JS's own shape: `!(a > 0)` is true for a NaN where `a <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod nearby_objects;
pub mod notebook;
pub mod notify;
pub mod npc_session;
pub mod oblivion_leveling;
pub mod offline_copy;
pub mod own_powers;
pub mod own_storage;
pub mod pack_refusals;
pub mod page_query;
pub mod pan_act;
pub mod peer_menu_bind;
pub mod pile_from;
pub mod plane_act;
pub mod player_casts;
pub mod pocket_home;
pub mod poisons;
pub mod port_places;
pub mod portal_ask;
pub mod portal_book;
pub mod portal_say;
pub mod portal_stone;
pub mod power_blows;
pub mod practice_door;
pub mod prize_origin;
pub mod quest_home;
pub mod quick_loot;
pub mod racial_quests;
pub mod raise_act;
pub mod realm_acts;
pub mod realm_copy_mark;
pub mod realm_customs;
pub mod renown_loot;
pub mod rite_chest;
pub mod road_encounters;
