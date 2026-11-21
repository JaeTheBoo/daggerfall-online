//! The Captive on the court (src/scenes/gate/gateCaptive.js), its display side: whether the knight is on the floor,
//! his chains to his gaolers as lanes on the floor, his glow and his words. Whether his ward takes the Reckoning is
//! dfo-events::gate::brain's.

use dfo_events::gate::brain::{captive_spent, floor, AtkWord, Captive, COURTS};
use dfo_scene::makers::js::atan2;

/// The Captive's moments said while they are news, how long he stands in his ward's gold once spent (ms).
pub const CAPTIVE_LATE_MS: f64 = 2000.0;
pub const CAPTIVE_GONE_MS: f64 = 1500.0;
/// His glow: its reach and height; his chains' width and strength.
pub const CAPTIVE_LIGHT_RANGE: f64 = 8.0;
pub const CAPTIVE_LIGHT_Y: f64 = 1.4;
pub const CAPTIVE_CHAIN_HALF_W: f64 = 0.3;
pub const CAPTIVE_CHAIN_ALPHA: f64 = 0.55;
/// The chains' colour: the Reckoning's crimson (src/world/gate/gateBoss.js ATTACK_COLORS.reckon).
pub const CHAIN_COLOR: [f64; 3] = [0.95, 0.08, 0.16];

/// CAPTIVE_TEXT.
pub mod text {
    pub fn chained(name: &str) -> String {
        format!("{name} of the Covenant lies chained in the Pen. Cut down the gaolers!")
    }
    pub fn felled(who: &str, n: i64) -> String {
        let who = if who.is_empty() { "A challenger" } else { who };
        format!("{who} cuts down a gaoler. {n} {}.", if n == 1 { "stands" } else { "stand" })
    }
    pub fn freed(name: &str) -> String {
        format!("{name} is free! The Covenant's ward stands over the court.")
    }
    pub fn ward(name: &str) -> String {
        format!("{name} raises the Covenant's ward against Dagon's Reckoning!")
    }
    pub fn spent(name: &str) -> String {
        format!("Dagon's Reckoning breaks on the Covenant's ward. {name} goes back through the breach.")
    }
}

/// Where the knight kneels (the Pen's heart, the court's frame) and his facing, toward the first court.
pub const CAPTIVE_AT: [f64; 2] = COURTS[floor::PEN];
pub fn captive_yaw() -> f64 {
    atan2(COURTS[floor::FIRST][0] - CAPTIVE_AT[0], COURTS[floor::FIRST][1] - CAPTIVE_AT[1])
}

/// The court's state as these read it: the captive, the Reckoning's word, and whether he fell or the Wrath came.
#[derive(Clone, Debug, Default)]
pub struct CourtView<'a> {
    pub cp: Option<&'a Captive>,
    pub atk: Option<&'a AtkWord>,
    pub ended: bool,
}

/// captiveShown: is the knight on the floor at `now` (his gaolers risen, not yet gone after his ward)?
pub fn captive_shown(s: &CourtView, now: f64) -> bool {
    let Some(k) = s.cp else { return false };
    if k.at.is_nan() || k.at <= 0.0 || s.ended {
        return false;
    }
    let spent = captive_spent(s.cp, s.atk, now);
    let from = if k.s > 0.0 { k.s } else { s.atk.map_or(now, |a| a.at) };
    !spent || now < from + CAPTIVE_GONE_MS
}

/// A chain on the floor: from a gaoler (the court's frame) to the knight, its seethe clock (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chain {
    pub origin: [f64; 2],
    pub end: [f64; 2],
    pub since: f64,
}
/// captiveChains: the chains from each gaoler standing (`gaolers`, their places) to the knight while he is chained.
pub fn captive_chains(s: &CourtView, now: f64, gaolers: &[[f64; 2]], max: usize) -> Vec<Chain> {
    let Some(k) = s.cp else { return Vec::new() };
    if k.at.is_nan() || k.at <= 0.0 || k.f > 0.0 || s.ended {
        return Vec::new();
    }
    let since = (now % 60_000.0) / 1000.0;
    gaolers.iter().take(max).map(|g| Chain { origin: *g, end: CAPTIVE_AT, since }).collect()
}
