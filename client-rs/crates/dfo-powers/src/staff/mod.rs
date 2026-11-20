//! The staff's in-game tools, as the JS client has them (src/net/staff*.js, src/net/moderation.js, src/net/reportLaw.js,
//! src/net/privateReport.js, src/net/restartSoon.js, src/systems/staffGlow.js, src/systems/staffBossPilot.js). The client parses, shows and asks;
//! the relay and the account service decide who may. Role checks are ported as the JS has them, never widened.

pub mod boss_pilot;
pub mod chat;
pub mod commands;
pub mod follow;
pub mod glow;
pub mod hook;
pub mod map;
pub mod messages;
pub mod moderation;
pub mod places;
pub mod private_report;
pub mod report_law;
pub mod restart;
pub mod rooms;
pub mod teleport;

/// `Number(/^world(\d+)$/.exec(String(v))?.[1]) >= min`: whether a relay's version word is `min` or newer.
pub fn relay_at_least(version: &str, min: f64) -> bool {
    version
        .strip_prefix("world")
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|d| d.parse::<f64>().ok())
        .is_some_and(|n| n >= min)
}

/// JavaScript's `\s` as a regex class (Rust's `\s` also takes U+0085 and misses U+FEFF).
pub(crate) const JS_S: &str =
    r"[\t\n\x0B\x0C\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]";

/// A regex built from a pattern the crate writes itself; `JS_S` stands for `\s`.
pub(crate) fn re(pattern: &str) -> regex::Regex {
    regex::Regex::new(&pattern.replace("\\s", JS_S)).expect("the crate's own pattern")
}
