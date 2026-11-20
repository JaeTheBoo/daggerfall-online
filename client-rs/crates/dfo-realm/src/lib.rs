//! DFO Online's realm rules for the native client, ported from `src/` and held to the JS by
//! `conformance/realm.fixture.mjs` (parts under `conformance/realm/`, one Rust test file per part under `tests/`).
//!
//! The servers decide every outcome; this crate shows and predicts. Where the JS page still decides one (a page-hosted
//! foe, an offline roll), the port keeps the JS behaviour and its module docs name the deciding line under
//! "CLIENT-DECIDES".
//!
//! Every module reads JS-shaped values through [`js`], the crate's one shared-helpers file.

pub mod dex;
pub mod dungeon;
pub mod js;
pub mod realism;
pub mod vanilla;
