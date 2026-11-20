//! The sea fight's record readers and the star bounds the judge holds a page's stars to
//! (src/systems/naval/seaFight.js). The act rules (`seaMeet`, `seaShot`, `seaTake`, `seaCask`, `seaClaim`) are the
//! judge's (realmActRules.js, run on the server's copy); the client sends the act and shows the answer.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::Value;

use super::captain_tree::{captain_stars, star_points, stat_scale, Stats, CAPTAIN_LEVEL_MAX, CAPTAIN_STATS};

pub const FIGHT_ZONES: [&str; 3] = ["hull", "holed", "rig"];
pub const DUE_GUNS_MOST: f64 = 1.3;
pub const RELOAD_SLACK_MS: f64 = 1000.0;
/// A row's state (`FIGHT_STATE`): afloat, struck, sunk, taken.
pub const FIGHT_AFLOAT: f64 = 0.0;
pub const FIGHT_STRUCK: f64 = 1.0;
pub const FIGHT_SUNK: f64 = 2.0;
pub const FIGHT_TAKEN: f64 = 3.0;
pub const FIGHT_CLAIMED: u32 = 0x80;

/// Each star stat's least and most over a whole sky (`STAR_BOUNDS`).
pub fn star_bounds() -> &'static BTreeMap<&'static str, (f64, f64)> {
    static B: OnceLock<BTreeMap<&'static str, (f64, f64)>> = OnceLock::new();
    B.get_or_init(|| {
        let mut by: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
        for s in captain_stars() {
            for (k, v) in &s.stats {
                by.entry(k).or_default().push(*v);
            }
        }
        let points = star_points(CAPTAIN_LEVEL_MAX) as usize;
        by.into_iter()
            .map(|(k, vs)| {
                let mut up: Vec<f64> = vs.iter().copied().filter(|v| *v > 0.0).collect();
                up.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
                let lo = vs.iter().filter(|v| **v < 0.0).fold(0.0, |n, v| n + v);
                let hi = up.iter().take(points).fold(0.0, |n, v| n + v);
                (k, (lo, hi))
            })
            .collect()
    })
}

/// A star stat the page says, held to the sky's bounds (`seaStarHeld`); `v` read as `Number(v)`.
pub fn sea_star_held(k: &str, v: f64) -> f64 {
    let (lo, hi) = star_bounds().get(k).copied().unwrap_or((0.0, 0.0));
    if v.is_finite() {
        v.max(lo).min(hi)
    } else {
        0.0
    }
}

fn harm_stats(v: f64) -> Stats {
    let mut s = [0.0; 15];
    if let Some(i) = CAPTAIN_STATS.iter().position(|k| *k == "harm") {
        s[i] = v;
    }
    s
}

/// The most a ball's harm comes to over its refit (`HARM_MOST`).
pub fn harm_most() -> f64 {
    stat_scale(Some(&harm_stats(star_bounds().get("harm").map_or(0.0, |b| b.1))), "harm") * DUE_GUNS_MOST
}
/// The least (`HARM_LEAST`).
pub fn harm_least() -> f64 {
    stat_scale(Some(&harm_stats(star_bounds().get("harm").map_or(0.0, |b| b.0))), "harm")
}

/// A record's rows, each a JSON array's fields.
pub type Rows = Vec<Vec<Value>>;

/// The record's fights, gun clocks and legends' ends, fresh (`seaFightsOf`).
pub fn sea_fights_of(entity: &Value) -> (Rows, Rows, Rows) {
    let v = entity.get("seaFights");
    let list = |k: &str| {
        v.and_then(|v| v.get(k))
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|r| r.as_array().cloned().unwrap_or_default()).collect())
            .unwrap_or_default()
    };
    (list("f"), list("g"), list("l"))
}

/// The record's row of the ship of seed `s` (`fightRowOf`).
pub fn fight_row_of(entity: &Value, s: f64) -> Option<Vec<Value>> {
    sea_fights_of(entity).0.into_iter().find(|r| r.first().and_then(Value::as_f64) == Some(s))
}
