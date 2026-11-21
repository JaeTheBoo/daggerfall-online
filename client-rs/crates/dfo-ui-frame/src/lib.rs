//! DFO Online's screen frame and small HUD pieces: the loading, update, prison, blood and freeze screens, the window
//! stack and its motion, the cursor, the start choice, the HUD's advance, flicker, foe target, renown and shortcuts,
//! the siege and serpent bars, the pad glyphs and the small text tables, drawn with dfo-ui.
//!
//! Drawing and input only: state comes in as plain structs, every press goes out as a request
//! ([`dfo_intent::UiAsk`] for the server). Nothing here decides a price, an amount or an outcome.

pub mod advance;
pub mod asks;
pub mod blood;
pub mod blood_art;
pub mod effect_text;
pub mod face;
pub mod flicker;
pub mod foe_target;
pub mod gallery;
pub mod glyph_face;
pub mod hud_bits;
pub mod intro_build;
pub mod intro_tamriel;
pub mod loading;
pub mod looks;
pub mod mid_text;
pub mod motion;
pub mod new_era;
pub mod over;
pub mod pad_glyphs;
pub mod prison;
pub mod profile_badge;
pub mod serpent_bar;
pub mod siege;
pub mod stack;
pub mod staff;
pub mod start_choice;
pub mod tamriel_geography;
pub mod update;
pub mod virtual_rows;
