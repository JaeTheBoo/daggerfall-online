//! The land and road rules the drawing trace handed back: what the client shows and predicts of Red Mountain and its
//! Ghostfence, the graht oak's mesh law, road fights, stands and teams, windmills, curated people, wagons and merchant
//! yards. Each module names its JS file; `README.md` lists what the client decides today (CLIENT-DECIDES) and where
//! every file of the item ended.

// `!(a < b)` keeps the JS's answer for NaN, which `a >= b` would not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod atlas;
pub mod billboard_xml;
pub mod boot_start;
pub mod broker_insignia;
pub mod capital_walks;
pub mod caravan_scene;
pub mod curated_people;
pub mod decor_strays;
pub mod dry_ground;
pub mod family_bodies;
pub mod ghostfence;
pub mod graht_oak;
pub mod imperial_fabric_sites;
pub mod living_roads;
pub mod location_key;
pub mod red_mountain;
pub mod road_fights;
pub mod road_stands;
pub mod road_teams;
pub mod spawn_ground;
pub mod spawn_stand;
pub mod staff_tp;
pub mod tamriel_atlas;
pub mod town_walk_host;
pub mod town_yards_law;
pub mod travel_gates;
pub mod wagon_models;
pub mod warden_town;
pub mod windmills;
