//! src/systems.

// The ports keep the JS's comparisons as written: `!(a <= b)` and `a < lo || a > hi` answer NaN as the JS does.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

// ---- systems A: quest, questlines, travel, map, item, spell, card, bounty, settings, roleplayRealismItems ----
pub mod item;
pub mod map;
pub mod quest;
pub mod settings;
pub mod spell;
pub mod travel;

// ---- systems B: the rest of src/systems ----
pub mod absorption;
pub mod books_data;
pub mod clothing_standing;
pub mod come_sail_away;
pub mod decor;
pub mod deep_water;
pub mod discovery;
pub mod naval;
pub mod physical_items;
pub mod port_books;
pub mod potions;
pub mod rarity_tier;
pub mod revenant;
pub mod sea;
pub mod season_book;
pub mod shell_updates;
pub mod standing_pieces;
pub mod survival;
pub mod tamriel_fauna;
pub mod town;
pub mod unload_guard;
