//! src/scenes/landformSitesHost.js's rules: which landform sites moved between two plans.

use std::collections::BTreeMap;

/// `sitesMoved`: the keys whose value changed, came or went between plan `was` and plan `now`, ascending. A value is
/// compared as the JS's `!==` compares two strings or numbers.
pub fn sites_moved(was: &BTreeMap<i64, String>, now: &BTreeMap<i64, String>) -> Vec<i64> {
    let mut out: Vec<i64> = now.iter().filter(|(k, v)| was.get(k) != Some(v)).map(|(k, _)| *k).collect();
    out.extend(was.keys().filter(|k| !now.contains_key(k)));
    out.sort_unstable();
    out.dedup();
    out
}
