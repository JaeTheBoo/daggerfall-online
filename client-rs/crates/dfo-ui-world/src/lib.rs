//! DFO Online's world screens beyond classic Daggerfall, ported from `src/ui`: the held map and its ink
//! ([`heldmap`], [`tamriel`], [`ink`], [`inkplan`]), automap leftovers ([`extautomap`], [`mapui`]), travel overlays
//! ([`travel`]), town and wild maps ([`town`], [`wild`]), the ether chart, the firmament, fleet and naval windows,
//! the gate and Elite Gate windows and the POI panels.
//!
//! Each screen draws into dfo-ui's [`dfo_ui::Quads`] and decides nothing: state comes in through a small trait and
//! every press goes out as a request enum. Ink maps paint on a CPU [`canvas::Canvas`] first, as the JS paints on a
//! 2D canvas.

pub mod automapsheet;
pub mod automaptext;
pub mod canvas;
pub mod caravan;
pub mod elitegates;
pub mod etherchart;
pub mod extautomap;
pub mod firmament;
pub mod fleet;
pub mod gate;
pub mod heldmap;
pub mod ink;
pub mod inkplan;
pub mod inksolid;
pub mod kit;
pub mod mapui;
pub mod naval;
pub mod poi;
pub mod portal_book;
pub mod tamriel;
pub mod town;
pub mod travel;
pub mod wild;
