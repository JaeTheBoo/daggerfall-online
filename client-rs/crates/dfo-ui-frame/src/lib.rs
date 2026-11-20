//! DFO Online's screen frame and small HUD pieces: the loading, update, prison, blood and freeze screens, the window
//! stack and its motion, the cursor, the start choice, the HUD's advance, flicker, foe target, renown and shortcuts,
//! the siege and serpent bars, the pad glyphs and the small text tables, drawn with dfo-ui.
//!
//! Drawing and input only: state comes in as plain structs, every press goes out as a request
//! ([`dfo_intent::UiAsk`] for the server). Nothing here decides a price, an amount or an outcome.

pub mod blood;
pub mod flicker;
pub mod loading;
pub mod mid_text;
pub mod motion;
pub mod pad_glyphs;
pub mod prison;
pub mod stack;
pub mod start_choice;
pub mod update;
pub mod virtual_rows;
