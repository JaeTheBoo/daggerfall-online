//! Client rules of the remaining game systems in `src/systems` (list a): what the client shows and predicts, and the
//! intents it sends. Each module ports one JS file and names it; `conformance/sysa/<part>.mjs` holds it to the JS.
//! Drawing, sound and the DOM belong to the second track and are left out.

pub mod js;

// Part a: acquireWatch.js .. courtRulesDoor.js

// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part b: createItem.js .. heroThreat.js

// --------------------------------------------------------------------------------------------------------------
// --------------------------------------------------------------------------------------------------------------

// Part c: hitFlash.js .. mysticism.js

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
