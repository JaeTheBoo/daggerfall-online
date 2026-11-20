//! Time, travel and survival rules for the native client, ported from the JS in `src/` and held to it by
//! `conformance/travel.fixture.mjs`.
//!
//! - [`clock`]: the calendar, a page's day turn, the journey's time scale, the shared and sky clocks.
//! - [`held`]: the held clock a home keeps (nights, loitering, journeys, training waits).
//! - [`world`]: map pixels across Tamriel and the places the travel map finds on them.
//! - [`travel`]: fast travel's route, time and fare, the speed dials, and the journey's ask.
//! - [`survival`]: hunger, thirst, sleep, wet, food and the waterskin, the weather's warmth.
//! - [`rest`], [`foraging`], [`weather`], [`wagon`]: rest's rates, the forager's baskets, the weather table, wagons
//!   and horses.
//!
//! The servers decide journeys, fees and gold: the client shows these numbers and sends intents.

pub mod autopilot;
pub mod camp;
pub mod clock;
pub mod forage_loot;
pub mod foraging;
pub mod hearth;
pub mod held;
pub mod journey;
pub mod js;
pub mod options;
pub mod rest;
pub mod rest_items;
pub mod rest_session;
pub mod route;
pub mod steer;
pub mod survival;
pub mod tavern;
pub mod travel;
pub mod wagon;
pub mod weather;
pub mod world;
