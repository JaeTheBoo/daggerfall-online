//! The Tonal Warden's numbers the page reads, ported from `src/net/ketch/ketchWarden.js`: its phases' floors, body,
//! forks, sections, the fight's clock and its blows by the wire's `a`. The fight itself (`newWardenFight`,
//! `stepWarden`, `applyWardenHit`, `judgeWarden`, ...) is the relay's.

use super::constructs::{Blow, Wave, BLOW};
use super::deck::KT_BRIDGE;
use crate::js::JsMath;

pub const KW_TTK_S: f64 = 600.0;
pub const KW_SHARE_X: f64 = 1.0;
pub const KW_OPENING_MS: f64 = 6000.0;
pub const KW_LOST_MS: f64 = 120_000.0;
/// The phases' floors (a share of its health).
pub const KW_PHASE_AT: [f64; 2] = [0.65, 0.35];
pub const KW_TURN_MS: f64 = 2500.0;
/// Its body: radius, height, walk, and how far from the bridge's centre it keeps.
pub const KW_BODY: (f64, f64, f64, f64) = (2.0, 6.4, 2.5, KT_BRIDGE.core - 2.4);
/// What her traits are rolled on: a key, never her name in the player's language.
pub const KW_TRAITS_KEY: &str = "The Tonal Warden";
pub const KW_FAST: [f64; 3] = [1.0, 0.85, 0.75];
pub const KW_LAST_SPEED_X: f64 = 1.25;
pub const KW_DISCORD_FIRST_MS: f64 = 8000.0;
pub const KW_DISCORD_EVERY_MS: f64 = 30_000.0;
pub const KW_DISCORD_PCT: f64 = 0.25;
pub const KW_STUN_MS: f64 = 10_000.0;
pub const KW_STUN_HIT_X: f64 = 1.5;
pub const KW_SONG_FIRST_MS: f64 = 20_000.0;
pub const KW_SONG_EVERY_MS: f64 = 45_000.0;
pub const KW_SONG_PCT: f64 = 0.7;
pub const KW_SONG_HEAL: f64 = 0.08;
pub const KW_SONG_STUN_MS: f64 = 8000.0;
/// The tuning-forks: the least and the most.
pub const KW_FORKS: [f64; 2] = [3.0, 7.0];
/// A fork: radius, height, spacing, team seconds of health, least health.
pub const KW_FORK: (f64, f64, f64, f64, f64) = (0.7, 2.2, 4.5, 3.0, 20.0);
pub const KW_FORKS_CLOSE_MS: f64 = 500.0;
pub const KW_SECTION_EVERY_MS: f64 = 20_000.0;
pub const KW_SECTION_FALLS: f64 = 2.0;
pub const KW_SECTION_WARN_MS: f64 = 3000.0;
pub const KW_SECTION_GONE_MS: f64 = 7000.0;
pub const KW_ENDS_MS: f64 = 22.0 * 60_000.0;
pub const KW_END_EVERY_MS: f64 = 2000.0;
pub const KW_END_PCT: f64 = 0.99;
/// The Warden's body number in the ship's frames, and the forks' first.
pub const KW_ID: f64 = 1.0;
pub const KW_FORK_ID0: f64 = 200.0;

/// How many forks rise for `n` living: three and one for each two, seven at most.
pub fn fork_count_for(n: f64) -> f64 {
    KW_FORKS[0].js_max(KW_FORKS[1].js_min(KW_FORKS[0] + (n.js_max(0.0) / 2.0).floor()))
}

/// `KW_BLOW_BY_A`: the Warden's blows by the wire's `a`.
pub const KW_BLOW_BY_A: [Blow; 6] = [
    Blow {
        a: Some(0.0),
        key: "keel",
        name: "Keel-Strike",
        sh: "lane",
        len: Some(26.0),
        w: Some(4.5),
        wu: 1900.0,
        rec: 1300.0,
        p: 0.4,
        b: 14.0,
        range: 24.0,
        w8: 2.0,
        ..BLOW
    },
    Blow {
        a: Some(1.0),
        key: "lash",
        name: "Steam Lash",
        sh: "cone",
        r: Some(13.0),
        arc: Some(150.0),
        wu: 1700.0,
        rec: 1100.0,
        p: 0.33,
        b: 12.0,
        el: Some("fire"),
        range: 11.0,
        w8: 2.0,
        ..BLOW
    },
    Blow {
        a: Some(2.0),
        key: "ring",
        name: "Tonal Ring",
        sh: "self",
        r: Some(7.0),
        wu: 1800.0,
        rec: 1300.0,
        p: 0.38,
        b: 14.0,
        range: 6.0,
        w8: 2.0,
        wave: Some(Wave { r1: 20.0, after: 900.0, p: 0.16, b: 8.0, name: "Tonal Wave" }),
        ..BLOW
    },
    Blow {
        a: Some(3.0),
        key: "discord",
        name: "The Discord",
        sh: "all",
        wu: 2500.0,
        rec: 0.0,
        p: KW_DISCORD_PCT,
        b: 0.0,
        range: 999.0,
        w8: 0.0,
        ..BLOW
    },
    Blow {
        a: Some(4.0),
        key: "song",
        name: "The Keel-Song",
        sh: "all",
        wu: 8000.0,
        rec: 1800.0,
        p: KW_SONG_PCT,
        b: 0.0,
        range: 999.0,
        w8: 0.0,
        ..BLOW
    },
    Blow {
        a: Some(5.0),
        key: "west",
        name: "The Ketch Turns West",
        sh: "all",
        wu: 2000.0,
        rec: 0.0,
        p: KW_END_PCT,
        b: 0.0,
        range: 999.0,
        w8: 0.0,
        ..BLOW
    },
];

/// `KW_BLOWS[key]`: a Warden's blow by its key.
pub fn kw_blow(key: &str) -> Option<&'static Blow> {
    KW_BLOW_BY_A.iter().find(|b| b.key == key)
}
