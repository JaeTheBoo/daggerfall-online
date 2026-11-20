//! DFO Online's windows from src/ui not yet ported: the King's Gambit table, the spell and potion makers, the arena, the bank, the tavern, the mouse and joystick controls, the deck plan, the captain's tree, the coven, the list picker and the small cards and panes, drawn with dfo-ui.
//!
//! Drawing and input only: state comes in as plain structs, every press goes out as a request
//! ([`dfo_intent::UiAsk`] for the server). Nothing here decides a price, an amount or an outcome.
pub mod arena;
pub mod captain;
pub mod cards;
pub mod classic;
pub mod conduct;
pub mod deckplan;
pub mod flow;
pub mod gambit;
pub mod listpicker;
pub mod refit;
pub mod shortcuts;
pub mod shots;
pub mod spellmaker;
pub mod tavern;
pub mod technique;
pub mod walled;
pub mod waypoint;
