//! A held star's spoils and their glass, ported from `src/systems/starfall/starSpoils.js` (the pool's keys and
//! words, the spoils' gold and Starfall Glass), `src/systems/starfall/starglass.js` and `src/systems/starfall/starglassRow.js` (the glass's
//! row, card and test), and `src/systems/starfall/starSounds.js` (the cues and when a cue reaches a listener). The
//! Magic-or-better piece and the Starspun piece are the loot ladder's, which this crate does not hold.
//!
//! Full paths of the JS this module ports: `src/systems/starfall/starglassRow.js`.

use serde_json::Value;

use super::night::heart_star;
use crate::ketch::kit::SeededRng;
use crate::ketch::spoils::spoils_gold;

pub const STAR_SPOILS_GOLD_PER_LEVEL: f64 = 60.0;
pub const STARGLASS_MAX: f64 = 3.0;
pub const STAR_SPOILS_KEYS: (&str, &str) = ("star7.spoils", "star7.spoilsDay");
pub const STAR_SPOILS_RECORDS_MAX: f64 = 32.0;
/// A star's receipt as the pool keys it spent.
pub fn star_spoils_day(n: &str, k: &str) -> String {
    format!("star:{n}.{k}")
}
pub const STAR_SPOILS_GRANTED: &str = "The star's spoils are in your pack.";
pub const STAR_SPOILS_RECOVERED: &str = "A fallen star's spoils are in your pack.";
/// The spoils kept for the one who held it.
pub fn star_spoils_kept(name: Option<&str>) -> String {
    match name.filter(|n| !n.is_empty()) {
        Some(name) => format!("A fallen star's spoils wait for {name}."),
        None => "A fallen star's spoils wait for the one who held it.".into(),
    }
}

/// A held star's gold and Starfall Glass for one player (`rollStarSpoils`' first two draws): the Heart-Star pays
/// twice.
pub fn star_spoils_gold_glass(seed: f64, level: f64, n: f64, k: f64) -> (f64, f64) {
    let twice = if heart_star(n, k) { 2.0 } else { 1.0 };
    let gold = spoils_gold(STAR_SPOILS_GOLD_PER_LEVEL, seed, level) * twice;
    let mut rolls = SeededRng::new(crate::js::to_uint32(seed));
    rolls.next_f64();
    let glass = (1.0 + (STARGLASS_MAX - 1.0).min((rolls.next_f64() * STARGLASS_MAX).floor())) * twice;
    (gold, glass.trunc().max(1.0))
}

/// Starfall Glass's template, and its row's numbers: weight, hit points, price, rarity, stackable.
pub const STARGLASS_TEMPLATE: f64 = 576.0;
pub const STARGLASS_LAW_ROW: (f64, f64, f64, f64, f64, bool) = (STARGLASS_TEMPLATE, 0.1, 1000.0, 400.0, 20.0, true);
pub const STARGLASS_NAME: &str = "Starfall Glass";
/// Its card's lines.
pub const STARGLASS_TEXT: [&str; 2] =
    ["Pale glass from a fallen star, still holding some of its light.", "Any merchant pays well for it."];
/// Is an item record Starfall Glass: its template and its group?
pub fn is_starglass(item: &Value) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(STARGLASS_TEMPLATE)
        && item.get("group").and_then(Value::as_str) == Some("UselessItems2")
}
/// The stack a mint of `n` pieces holds (at least one).
pub fn starglass_count(n: f64) -> f64 {
    let x = if n.is_nan() || n == 0.0 { 1.0 } else { n };
    x.trunc().max(1.0)
}

/// A sound cue: its clip (`src/systems/soundClips.js SOUND`), pitch, volume and reach (0 everywhere).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Cue {
    pub clip: f64,
    pub pitch: f64,
    pub volume: f64,
    #[serde(rename = "refDistance")]
    pub ref_distance: f64,
    #[serde(rename = "maxDistance")]
    pub max_distance: f64,
}
const fn cue(clip: f64, pitch: f64, volume: f64, ref_distance: f64, max_distance: f64) -> Cue {
    Cue { clip, pitch, volume, ref_distance, max_distance }
}
/// The Starfall host's sound keys and what each plays.
pub const STAR_SOUNDS: [(&str, Cue); 9] = [
    ("omen", cue(65.0, 1.7, 0.55, 0.0, 0.0)),
    ("fall", cue(420.0, 0.42, 0.9, 0.0, 0.0)),
    ("impact", cue(89.0, 0.38, 2.4, 40.0, 1600.0)),
    ("hum", cue(66.0, 1.35, 0.35, 6.0, 40.0)),
    ("blow", cue(86.0, 1.45, 0.7, 8.0, 70.0)),
    ("master", cue(1.0, 0.6, 1.8, 30.0, 900.0)),
    ("circle", cue(86.0, 0.75, 1.3, 20.0, 400.0)),
    ("held", cue(420.0, 1.25, 1.4, 20.0, 600.0)),
    ("dark", cue(66.0, 0.5, 1.6, 30.0, 900.0)),
];
/// How long after the landing a cue made at the star reaches a player `d` metres off, ms (sound at 343 m/s).
pub fn star_heard_after_ms(d: f64) -> f64 {
    (if d.is_finite() { d } else { 0.0 }).max(0.0) / 343.0 * 1000.0
}
