//! DFO Online's map marks and world plaques: the inked dungeon map, the automap's beacons, the quest lens, rail and marks, the plaque under the crosshair, heraldry, the province and quad maps and the event, node, boat, ore and fissure marks, drawn with dfo-ui.
//!
//! Drawing and input only: state comes in as plain structs, every press goes out as a request
//! ([`dfo_intent::UiAsk`] for the server). Nothing here decides a price, an amount or an outcome.
