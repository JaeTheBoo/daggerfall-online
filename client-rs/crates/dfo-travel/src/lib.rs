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
pub mod air;
pub mod clock;
pub mod felt;
pub mod foraging;
pub mod held;
pub mod journey;
pub mod js;
pub mod options;
pub mod needs;
pub mod rest;
pub mod skies;
pub mod route;
pub mod steer;
pub mod ow_forecast;
pub mod snowpack;
pub mod survival;
pub mod travel;
pub mod v8math;
pub mod wagon;
pub mod weather;
pub mod weather_field;
pub mod weather_front;
pub mod weather_map;
pub mod weather_sim;
pub mod world;
