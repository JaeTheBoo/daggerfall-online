//! The DFO Online screens beyond classic Daggerfall, ported from `src/ui` (the JS stays the source of truth).
//!
//! Each module draws one JS screen with dfo-ui's kit ([`dfo_ui::page`] for the panels the JS builds in the DOM,
//! plain quads and the bitmap fonts for the overlays) and hit-tests it. State comes in through a small trait per
//! screen, which the network, item, sheet and society crates implement later; every press comes back as a request
//! enum the app maps to an intent. Nothing here decides an outcome, a price, a chance or a moderation result.
//!
//! - Online talk: [`chat`], [`chat_safety`] (staff line menus, safety words), [`social`], [`party`], [`companions`].
//! - World overlays: [`badge`], [`names`], [`profile_icons`], [`notices`], [`pickup`], [`loot_banner`].
//! - Trade and land: [`market`], [`seat`], [`iliac_lines`], [`broker`], [`holdings`], [`family`].
//! - Account and start: [`account`], [`chargen`], [`chargen_art`], [`save`], [`credits`].
//! - Scene hosts' lines: [`scene_words`] (the sign-in line, a hall piece pressed, a wait, a sentence passed away).

pub mod account;
pub mod badge;
pub mod broker;
pub mod chargen;
pub mod chargen_art;
pub mod chat;
pub mod chat_safety;
pub mod companions;
pub mod credits;
pub mod family;
pub mod holdings;
pub mod iliac_lines;
pub mod loot_banner;
pub mod market;
pub mod market_list;
pub mod names;
pub mod notices;
pub mod party;
pub mod party_ping;
pub mod party_ping_labels;
pub mod pickup;
pub mod profile_icons;
pub mod roll_notice;
pub mod save;
pub mod scene_words;
pub mod seat;
pub mod social;
pub mod staff_hosts;
