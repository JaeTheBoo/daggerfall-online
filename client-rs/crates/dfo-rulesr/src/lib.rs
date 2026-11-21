//! The rules the earlier rounds left as too large for their items: a region's roads past the Bay (and the road builder
//! under them), a town's meet across a pixel's edge, the jungle's storeys and its roadside pairs, a front door's lock
//! ladder, and a Hollow's find over the world's scan. Each module names its JS file; the README lists them all.
//! No `unsafe` anywhere.
#![forbid(unsafe_code)]

pub mod hollow;
pub mod jungle_layout;
pub mod jungle_roadside;
pub mod pair_halves;
pub mod road_network;
pub mod static_door;
pub mod tamriel_roads;
pub mod town_meet;
