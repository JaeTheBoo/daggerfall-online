//! src/systems: each module names its JS file.

// src/systems/quest and src/systems/questlines, and topicTree.js
pub mod quest;
pub mod questlines;
// src/systems/item, card, bounty
pub mod bounty;
pub mod card;
pub mod item;
// skills.js skillUseGain
pub mod skills;
// the other src/systems folders and files
pub mod act_place;
pub mod ayleid_stones;
pub mod camp_encounters;
pub mod chargen_apply;
pub mod come_sail_away;
pub mod court_acts;
pub mod decor;
pub mod front_words;
pub mod naval;
pub mod player_death;
pub mod portal_acts;
pub mod sea_legs_mend;
pub mod service_acts;
pub mod smith_items;
pub mod station_fee_acts;
pub mod thunderlock;
pub mod topic_tree;
pub mod town;
pub mod wild;
// reforge.js, enchantmentCatalogue.js's pickers, itemActs.js CRAFT_RULES
pub mod enchant_catalogue;
pub mod reforge;
// smithItems.js mint and temper
pub mod smith_mint;
