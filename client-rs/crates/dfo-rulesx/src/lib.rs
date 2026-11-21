//! The window rows' rules, third batch: what the winrows hosts ask and no crate held yet. Each module names its JS file
//! and is held to the real JS by `conformance/dfo-rulesx.fixture.mjs` (`cargo test -p dfo-rulesx`).
//!
//! - [`dungeon_room`]: a dungeon room's layout word (`src/world/smallerDungeons.js` dungeonRoomSize).
//! - [`anchor_landing`]: a Recall anchor's landing (`src/scenes/world.js` anchorLanding).
//! - [`talk_tone`]: the talk's tone for Project Legacy's rows (`src/scenes/townTalk.js` `_toneTaste`, `_toneHeard` and
//!   the row's answer; `src/scenes/world.js` legacyTopicRows' `ctx`).
//! - [`harbour_near`]: the port towns near the player (`src/scenes/harbourHost.js` navalHarbourNear).
//! - [`timers_source`]: the Timers window's source (`src/scenes/world.js` timersSource).

pub mod anchor_landing;
pub mod dungeon_room;
pub mod harbour_near;
pub mod talk_tone;
pub mod timers_source;
