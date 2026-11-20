//! Spreading attribute points (src/systems/statSpread.js): the level-up and the Oghma Infinium screens, and the
//! acts' check of a spread.

use crate::character::{PerStat, Stat};
use crate::js;
use crate::stats::MAX_STAT_VALUE;

/// `statUp(working, pool)`: one point onto an attribute. Answers `(working, pool)`.
pub fn stat_up(working: f64, pool: f64) -> (f64, f64) {
    if working == MAX_STAT_VALUE || pool == 0.0 {
        (working, pool)
    } else {
        (working + 1.0, pool - 1.0)
    }
}

/// `statDown(working, rolled, pool)`: one point back off, never below the rolled value or 0.
pub fn stat_down(working: f64, rolled: f64, pool: f64) -> (f64, f64) {
    if working == rolled || working == 0.0 {
        (working, pool)
    } else {
        (working - 1.0, pool + 1.0)
    }
}

fn of(stats: Option<&PerStat>, s: Stat) -> f64 {
    stats.map_or(0.0, |m| m.or0(s))
}

/// `allStatsMax(stats)`: every attribute at 100.
pub fn all_stats_max(stats: Option<&PerStat>) -> bool {
    Stat::ALL.iter().all(|&s| of(stats, s) >= MAX_STAT_VALUE)
}

/// `spreadOf(base, working)`: the points placed, in STAT_KEYS_ORDER.
pub fn spread_of(base: Option<&PerStat>, working: Option<&PerStat>) -> [f64; 8] {
    Stat::ALL.map(|s| of(working, s) - of(base, s))
}

/// `addSpread(stats, s)`: the points added to the attributes, in place.
pub fn add_spread(stats: &mut PerStat, s: &[f64]) {
    for (i, &st) in Stat::ALL.iter().enumerate() {
        let add = s.get(i).copied().unwrap_or(f64::NAN);
        stats.set(st, stats.or0(st) + add);
    }
}

/// `lowestSpread(stats, pool)`: the headless spread, one point at a time onto the lowest attribute below 100.
pub fn lowest_spread(stats: Option<&PerStat>, pool: f64) -> [f64; 8] {
    let now = Stat::ALL.map(|s| of(stats, s));
    let mut s = [0.0; 8];
    let mut p = pool;
    // each pass fills one point of room below 100, so a pool past the room spends only the room. Past a million
    // points (bad data on both sides) the JS would run for ages; the port gives no points instead.
    let room: f64 = now
        .iter()
        .map(|&v| js::max(0.0, (MAX_STAT_VALUE - v).ceil()))
        .sum();
    if room.is_finite() {
        p = js::min(p, room);
    }
    if !(p <= 1e6) {
        return s;
    }
    while p > 0.0 {
        let mut low: Option<usize> = None;
        for i in 0..8 {
            if now[i] + s[i] >= MAX_STAT_VALUE {
                continue;
            }
            if low.is_none_or(|l| now[i] + s[i] < now[l] + s[l]) {
                low = Some(i);
            }
        }
        let Some(l) = low else { break };
        s[l] += 1.0;
        p -= 1.0;
    }
    s
}

/// Why a spread does not fit (`spreadRefusal`).
#[derive(Clone, Debug, PartialEq)]
pub enum SpreadRefusal {
    /// Not eight whole, non-negative numbers.
    Shape,
    /// It would take an attribute past 100.
    Max,
    /// More points than the pool.
    Pool(f64),
    /// Points left while an attribute could take them.
    Unspent,
}

impl SpreadRefusal {
    /// The words the page shows (English).
    pub fn text(&self) -> String {
        match self {
            SpreadRefusal::Shape => "Those points do not add up.".into(),
            SpreadRefusal::Max => "No attribute can go past 100.".into(),
            SpreadRefusal::Pool(p) => {
                format!(
                    "You have {} points to spend.",
                    crate::jsval::JsNum::Num(*p).number_arg()
                )
            }
            SpreadRefusal::Unspent => "Spend all your points first.".into(),
        }
    }
}

/// `spreadRefusal(stats, s, pool)`: why `s` cannot be spread from `pool`, `None` when it can. `s` is `None` when
/// the ask carried no list.
pub fn spread_refusal(
    stats: Option<&PerStat>,
    s: Option<&[f64]>,
    pool: f64,
) -> Option<SpreadRefusal> {
    let Some(s) =
        s.filter(|s| s.len() == 8 && s.iter().all(|&n| js::is_safe_integer(n) && n >= 0.0))
    else {
        return Some(SpreadRefusal::Shape);
    };
    let mut sum = 0.0;
    let mut full = true;
    for (i, &st) in Stat::ALL.iter().enumerate() {
        let now = of(stats, st);
        if s[i] > 0.0 && now + s[i] > MAX_STAT_VALUE {
            return Some(SpreadRefusal::Max);
        }
        sum += s[i];
        if now + s[i] < MAX_STAT_VALUE {
            full = false;
        }
    }
    if sum > pool {
        return Some(SpreadRefusal::Pool(pool));
    }
    if sum < pool && !full {
        return Some(SpreadRefusal::Unspent);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowest_spread_ends_on_any_pool() {
        let mut low = PerStat::default();
        low.set(Stat::Strength, -1e300);
        assert_eq!(lowest_spread(Some(&low), f64::INFINITY), [0.0; 8]);
        let s = lowest_spread(None, f64::INFINITY);
        assert_eq!(s, [MAX_STAT_VALUE; 8]);
        low.set(Stat::Strength, -2147483648.0);
        assert_eq!(lowest_spread(Some(&low), 30.0)[0], 30.0);
    }
}
