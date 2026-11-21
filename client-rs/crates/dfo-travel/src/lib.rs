//! Time, travel and survival rules for the native client, ported from the JS in `src/` and held to it by
//! `conformance/travel*.fixture.mjs` (one fixture file per group under `fixtures/travel/`).
//!
//! - [`clock`]: the calendar, a page's day turn, the journey's time scale, the shared and sky clocks.
//! - [`held`]: the held clock a home keeps (nights, loitering, journeys, training waits).
//! - [`world`]: map pixels across Tamriel and the places the travel map finds on them.
//! - [`travel`]: fast travel's route, time and fare, the speed dials, and the journey's ask.
//! - [`survival`]: hunger, thirst, sleep, wet, food and the waterskin, the weather's warmth.
//! - [`rest`], [`foraging`], [`weather`], [`wagon`]: rest's rates, the forager's baskets, the weather table, wagons
//!   and horses.
//! - [`route`], [`autopilot`], [`steer`], [`options`]: the travel map's route planner, autopilot and steering.
//! - [`paths`], [`follow`]: the path compass and the follow key's journey along roads, tracks and a town's ring.
//! - [`journey`]: the journey's minutes and fare as the client shows them.
//! - [`needs`], [`felt`]: the survival minute, felt temperature and the wardrobe.
//! - [`rest_session`], [`rest_items`], [`camp`], [`hearth`], [`tavern`], [`forage_loot`]: the rest loop, camps,
//!   taverns and the forager's loot.
//! - [`weather_sim`], [`weather_map`], [`weather_field`], [`weather_front`], [`snowpack`], [`air`], [`ow_forecast`],
//!   [`skies`]: the live weather, snow, air temperature, forecast and the sky's presets. [`v8math`]: V8's pow and log.
//!
//! The servers decide journeys, fees and gold: the client shows these numbers and sends intents.

pub mod air;
pub mod autopilot;
pub mod camp;
pub mod clock;
pub mod felt;
pub mod follow;
pub mod forage_loot;
pub mod foraging;
pub mod hearth;
pub mod held;
pub mod journey;
pub mod js;
pub mod needs;
pub mod options;
pub mod ow_forecast;
pub mod paths;
pub mod rest;
pub mod rest_items;
pub mod rest_session;
pub mod route;
pub mod skies;
pub mod snowpack;
pub mod steer;
pub mod survival;
pub mod tavern;
pub mod travel;
pub mod v8math;
pub mod wagon;
pub mod weather;
pub mod weather_field;
pub mod weather_front;
pub mod weather_map;
pub mod weather_sim;
pub mod world;
