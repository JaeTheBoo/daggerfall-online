//! The scene hosts' display duties, ported from src/scenes (see HOSTS.md for every file there and where it lives
//! now). Each function takes plain state (a dfo-intent [`WorldView`](dfo_intent::WorldView) and what the view does
//! not carry yet) and returns data for dfo-render (lights, fog, flats, anchors) and dfo-audio (the ambience preset).
//! Nothing here decides an outcome: the weather word, a corpse, a find's worth and a seat's holder are the server's.
//!
//! - [`clock`]: the street's light by the clock (world/worldClock.js).
//! - [`weather`]: fog, sun scale, fall and ambience by the weather word (world/weather.js).
//! - [`street`]: the exterior and world hosts' per-frame light and sky pick.
//! - [`marks`]: corpses, blood, the magic candle, loot lines, dropped torches.
//! - [`banners`]: where guild-hall and seat banners hang.

pub mod banners;
pub mod clock;
pub mod marks;
pub mod street;
pub mod weather;
