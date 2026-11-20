//! A treasure chart's cache's gold (src/systems/naval/cacheGold.js): the sum a captain's chart pays, off its seed.

use crate::js::{mulberry32, round};

/// A cache's base gold, and the gold each captain's level adds (`CACHE_GOLD`).
pub const CACHE_GOLD_BASE: f64 = 250.0;
/// The gold each captain's level adds (`CACHE_GOLD.level`).
pub const CACHE_GOLD_LEVEL: f64 = 60.0;
/// A cache's site id's prefix: `chart:<seed>` (`CHART_SITE`).
pub const CHART_SITE: &str = "chart:";

/// A cache's gold for a captain of `level`, off its seed: within a fifth either way of base + level x 60
/// (`cacheGold`). `seed` and `level` are JS numbers; `seed >>> 0` and `level | 0` apply as in the JS.
pub fn cache_gold(seed: f64, level: f64) -> f64 {
    let mut r = mulberry32(crate::js::to_uint32(seed) ^ 0xca5e);
    let lv = f64::from(crate::js::to_int32(level)).max(1.0);
    round((CACHE_GOLD_BASE + CACHE_GOLD_LEVEL * lv) * (0.8 + 0.4 * r()))
}
