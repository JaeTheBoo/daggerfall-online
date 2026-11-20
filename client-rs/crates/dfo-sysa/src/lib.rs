//! Client rules of the remaining game systems in `src/systems` (list a): what the client shows and predicts, and the
//! intents it sends. Each module ports one JS file and names it; `conformance/sysa/<part>.mjs` holds it to the JS.
//! Drawing, sound and the DOM belong to the second track and are left out.

// `!(x > 0)` is the JS's own test: it is true for NaN, which `x <= 0` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod js;

// Part a: acquireWatch.js .. courtRulesDoor.js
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

// Part b: createItem.js .. heroThreat.js

// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part c: hitFlash.js .. mysticism.js
