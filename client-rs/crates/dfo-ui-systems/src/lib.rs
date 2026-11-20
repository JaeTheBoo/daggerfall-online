//! DFO Online's system windows: the screens beyond classic Daggerfall, ported from `src/ui` (the JS stays the source
//! of truth). Each screen draws with dfo-ui's kit (the [`dfo_ui::page`] page for the JS's DOM panels, [`card`] for
//! the small HUD cards), reads its state through a small trait and answers every press as a request enum for the
//! app to send on. Nothing here decides an outcome, a price or a chance.
//!
//! [`gamepad`] and [`touch`] map pad buttons, sticks and touch gestures to [`input::InputRequest`]s.

pub mod card;
pub mod input;

pub mod professions;

pub mod collections;
pub mod decor;
pub mod reforge;
pub mod wardrobe;

pub mod grimoire;
pub mod icons;
pub mod rest;

pub mod bounty;
pub mod growth;
pub mod ketch;
pub mod legacy;
pub mod questlines;
pub mod revenant;
pub mod scene_doors;
pub mod staff;
pub mod starfall;
pub mod superdungeon;

pub mod gamepad;
pub mod touch;
