//! DFO Online's map marks and world plaques: the inked dungeon map, the automap's beacons, the quest lens, rail and marks, the plaque under the crosshair, heraldry, the province and quad maps and the event, node, boat, ore and fissure marks, drawn with dfo-ui.
//!
//! Drawing and input only: state comes in as plain structs, every press goes out as a request
//! ([`dfo_intent::UiAsk`] for the server). Nothing here decides a price, an amount or an outcome.
pub mod aurum;
pub mod automap_markers;
pub mod doors;
pub mod draw;
pub mod guild_look;
pub mod heraldry;
pub mod horse_tooltip;
pub mod ink_dungeon;
pub mod ink_raster;
pub mod item_icon;
pub mod loot_tier;
pub mod map_marks;
pub mod model_icon;
pub mod mount_preview;
pub mod plaque;
pub mod province_map;
pub mod quad_map;
pub mod quest;
pub mod seat_works;
pub mod svgpath;
pub mod ware_art;
