//! Client rules of the remaining game systems in `src/systems` (list a): what the client shows and predicts, and the
//! intents it sends. Each module ports one JS file and names it; `conformance/sysa/<part>.mjs` holds it to the JS.
//! Drawing, sound and the DOM belong to the second track and are left out.

// `!(x > 0)` is the JS's own test: it is true for NaN, which `x <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod js;

// Part a: src/systems/acquireWatch.js .. src/systems/courtRulesDoor.js
pub mod acquire_watch;
pub mod affiliations;
pub mod alchemy_items;
pub mod ambient_text;
pub mod answer_pipeline;
pub mod appearances;
pub mod arcane_powers;
pub mod belt_lantern;
pub mod biography;
pub mod blow_effects;
pub mod blow_taken;
pub mod boat_cabin_ownership;
pub mod bookshelf;
pub mod breach_book;
pub mod breath;
pub mod building_greeting;
pub mod building_locks;
pub mod bulletin_board;
pub mod cape_shown;
pub mod caravan_room;
pub mod caravan_visit;
pub mod champions;
pub mod chapter_act;
pub mod chisel_act;
pub mod chop_act;
pub mod class_questions;
pub mod classic_save;
pub mod compass_words;
pub mod concealment;
pub mod condition_repair;
pub mod container_preview;
pub mod containers;
pub mod cook_items;
pub mod counter_service_ask;
pub mod court_rules;

// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part b: src/systems/createItem.js .. src/systems/heroThreat.js

pub mod create_item;
pub mod create_item_ask;
pub mod crew_hall;
pub mod crown_hall;
pub mod cupboard_theft;
pub mod curse_repair;
pub mod daedra_summoning;
pub mod death_penalty;
pub mod death_respawn;
pub mod dialog_shortcuts;
pub mod diseases;
pub mod door_roll;
pub mod effect_broker;
pub mod encounters;
pub mod enemy_spells;
pub mod enhanced_sounds;
pub mod facet_act;
pub mod feature_lanes;
pub mod fletching;
pub mod flight_stop;
pub mod foe_loot_cap;
pub mod foe_reach;
pub mod foe_title;
pub mod footsteps;
pub mod gift_proofs;
pub mod graphemes;
pub mod graphics_presets;
pub mod gravestone_lore;
pub mod gs_words;
pub mod guild_acts;
pub mod hand_wraps;
pub mod harm_mark;
pub mod heal_curse;
pub mod healing_supply;
pub mod health_status;
pub mod heat_act;
pub mod held_field_setters;
pub mod held_waits;
pub mod hero_threat;
// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part c: src/systems/hitFlash.js .. src/systems/mysticism.js

pub mod home_claims;
pub mod hunt_journal;
pub mod identify_ask;
pub mod immersive_travel_tables;
pub mod instance_places;
pub mod inventory_session;
pub mod key_codes;
pub mod knightly_gifts;
pub mod lamp_keeper;
pub mod lands_switch;
pub mod law_acts;
pub mod law_held;
pub mod layout_pins;
pub mod light_source;
pub mod locale_catalog;
pub mod localized_book;
pub mod loiter_home;
pub mod made_level;
pub mod made_words;
pub mod martial_paths;
pub mod martial_powers;
pub mod materials_bag;
pub mod mend_told;
pub mod mentor_text;
pub mod music_box;
pub mod music_sheet_row;
pub mod mysticism;
