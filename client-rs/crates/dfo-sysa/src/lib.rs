//! Client rules of the remaining game systems in `src/systems` (list a): what the client shows and predicts, and the
//! intents it sends. Each module ports one JS file and names it; `conformance/sysa/<part>.mjs` holds it to the JS.
//! Drawing, sound and the DOM belong to the second track and are left out.

pub mod js;

// Part a: acquireWatch.js .. courtRulesDoor.js

// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part b: createItem.js .. heroThreat.js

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

// Part c: hitFlash.js .. mysticism.js
