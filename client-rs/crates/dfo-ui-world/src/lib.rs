//! DFO Online's world screens beyond classic Daggerfall, ported from `src/ui` (the JS stays the source of truth):
//! the held map and its ink ([`heldmap`], [`tamriel`], [`ink`], [`inkplan`]), the leftovers of the exterior automap and the map
//! doors ([`extautomap`], [`mapui`]), the travel overlays dfo-ui's travel map lacks ([`travel`]), the town and wild
//! maps ([`town`], [`wild`]), the ether chart ([`etherchart`]), the firmament ([`firmament`]), the fleet and naval
//! windows ([`fleet`], [`naval`]), the gate and Elite Gate windows ([`gate`], [`elitegates`]) and the POI panels
//! ([`poi`]).
//!
//! Each screen draws into dfo-ui's [`dfo_ui::Quads`] and decides nothing: its state comes in through a small trait
//! the game's crates implement later, and every press comes back as a request enum for the app to map onto
//! dfo-intent. The ink maps paint on a CPU [`canvas::Canvas`] first, as the JS paints on a 2D canvas.

pub mod canvas;
pub mod elitegates;
pub mod etherchart;
pub mod extautomap;
pub mod firmament;
pub mod fleet;
pub mod gate;
pub mod heldmap;
pub mod ink;
pub mod inkplan;
pub mod kit;
pub mod mapui;
pub mod naval;
pub mod poi;
pub mod tamriel;
pub mod town;
pub mod travel;
pub mod wild;
