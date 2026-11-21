//! `src/net/motherlodeLaw.js`: the day's three Motherlodes - where (picked from confirmed ground), when, what ore - and a
//! strike's yield and its Watch receipt's window. A pure roll every reader makes alike.
//!
//! Full paths of the JS this module ports: `src/net/motherlodeLaw.js`.

use dfo_events::gate::law::gate_hash;

use super::province::{climate, province_ores};
use super::util::kingdom_of;
use crate::js::{is_safe_integer, jsmath};

/// `src/net/motherlodeLaw.js` MOTHERLODE_SALT.
pub const MOTHERLODE_SALT: f64 = 0x6d1d as f64;
/// `src/net/motherlodeLaw.js` MOTHERLODES_A_DAY.
pub const MOTHERLODES_A_DAY: usize = 3;
/// `src/net/motherlodeLaw.js` MOTHERLODE_STRIKERS.
pub const MOTHERLODE_STRIKERS: f64 = 20.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_SILVER: `src/net/marksLaw.js` MARKS_FAUCETS.motherlode.amount.
pub const MOTHERLODE_SILVER: f64 = 10.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_TIER.
pub const MOTHERLODE_TIER: f64 = 6.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_RANK.
pub const MOTHERLODE_RANK: f64 = 25.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_THIRD_S.
pub const MOTHERLODE_THIRD_S: f64 = 8.0 * 3600.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_RISE_SPREAD_S.
pub const MOTHERLODE_RISE_SPREAD_S: f64 = 6.0 * 3600.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_OPEN_S.
pub const MOTHERLODE_OPEN_S: f64 = 2.0 * 3600.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_WARN_S.
pub const MOTHERLODE_WARN_S: f64 = 600.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_SENSE_WARN_S.
pub const MOTHERLODE_SENSE_WARN_S: f64 = 1800.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_WATCH_S.
pub const MOTHERLODE_WATCH_S: f64 = 600.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_WATCH_AHEAD_S.
pub const MOTHERLODE_WATCH_AHEAD_S: f64 = 30.0;
/// `src/net/motherlodeLaw.js` MOTHERLODE_ORES.
pub const MOTHERLODE_ORES: [&str; 3] = ["ore:adamantium", "ore:ebony", "ore:orichalcum"];
/// `src/net/motherlodeLaw.js` MOTHERLODE_CLIMATES: the mountains' and the deserts'.
pub const MOTHERLODE_CLIMATES: [f64; 4] =
    [climate::MOUNTAIN, climate::MOUNTAIN_WOODS, climate::DESERT, climate::DESERT2];
/// `src/net/motherlodeLaw.js` MOTHERLODE_YIELD.
pub const MOTHERLODE_YIELD: [f64; 2] = [4.0, 6.0];
/// `src/net/nodeLaw.js` VEIN_TABLES' climates: the ones that hold veins.
pub const VEIN_CLIMATES: [f64; 9] = [224.0, 225.0, 226.0, 227.0, 228.0, 229.0, 230.0, 231.0, 232.0];
/// `src/net/wire.js` WORLD_PIXEL_BOUND.
pub const WORLD_PIXEL_BOUND: f64 = 8192.0;
/// `src/net/watchReceipt.js` WATCH_VEIL_BOX: x0, x1, y0, y1 - past the Veil, where no Watch vouches.
pub const WATCH_VEIL_BOX: [f64; 4] = [64.0, 8128.0, -7680.0, -2688.0];

/// `src/net/motherlodeLaw.js` `motherlodeWatchOk(i, at)`: a Watch receipt issued at `i` stands for a strike ended at `at`.
pub fn motherlode_watch_ok(i: f64, at: f64) -> bool {
    is_safe_integer(i) && i >= at - MOTHERLODE_WATCH_S && i <= at + MOTHERLODE_WATCH_AHEAD_S
}

/// `src/net/motherlodeLaw.js` `motherlodeKey(day, k)`.
pub fn motherlode_key(day: f64, k: f64) -> String {
    format!("mlode:{}:{}", crate::js::num_str(day), crate::js::num_str(k))
}

/// `src/net/motherlodeLaw.js` `parseMotherlodeKey(key)`: `(day, k)` in its one spelling, or None.
pub fn parse_motherlode_key(key: &str) -> Option<(f64, f64)> {
    let rest = key.strip_prefix("mlode:")?;
    let (d, k) = rest.split_once(':')?;
    let day_ok =
        d == "0" || ((1..=7).contains(&d.len()) && !d.starts_with('0') && d.bytes().all(|b| b.is_ascii_digit()));
    if !day_ok || !matches!(k, "0" | "1" | "2") {
        return None;
    }
    Some((d.parse().ok()?, k.parse().ok()?))
}

fn unit(day: f64, k: f64, j: f64) -> f64 {
    f64::from(gate_hash(&[MOTHERLODE_SALT, day, k, j])) / 4_294_967_296.0
}

/// `src/net/motherlodeLaw.js` `motherlodeTimes(day, k)`: when the day's `k`th rises and goes, epoch seconds.
pub fn motherlode_times(day: f64, k: f64) -> (f64, f64) {
    let opens = day * 86400.0
        + k * MOTHERLODE_THIRD_S
        + jsmath::floor((unit(day, k, 1.0) * MOTHERLODE_RISE_SPREAD_S) / 60.0) * 60.0;
    (opens, opens + MOTHERLODE_OPEN_S)
}

/// `src/net/nodeLaw.js` `regionSignature(region)?.ore`: a crown's or a Free Land's signature ore, or a province's own.
pub fn region_signature_ore(region: f64) -> Option<&'static str> {
    match kingdom_of(region) {
        Some("daggerfall") => return Some("ore:moonstone"),
        Some("wayrest") => return Some("ore:mithril"),
        Some("sentinel") => return Some("ore:ebony"),
        _ => {}
    }
    if region == 26.0 || region == 16.0 {
        return Some("ore:orichalcum");
    }
    if region == 9.0 {
        return Some("ore:adamantium");
    }
    province_ores(region).first().copied()
}

/// `src/net/motherlodeLaw.js` `motherlodeOre(day, k, region)`: the region's signature where it is a tier-6 ore, else the day's
/// roll.
pub fn motherlode_ore(day: f64, k: f64, region: Option<f64>) -> &'static str {
    if let Some(sig) = region.and_then(region_signature_ore).filter(|s| MOTHERLODE_ORES.contains(s)) {
        return sig;
    }
    let i = jsmath::min(2.0, jsmath::floor(unit(day, k, 2.0) * 3.0));
    MOTHERLODE_ORES[if i >= 0.0 { i as usize } else { 0 }]
}

/// `src/net/motherlodeLaw.js` `motherlodeGround(climate)`: a climate that holds veins.
pub fn motherlode_ground(climate: f64) -> bool {
    VEIN_CLIMATES.contains(&climate)
}

/// `src/net/watchReceipt.js` `watchPixelOk(x, y)`: a pixel a Watch receipt can name - on the world's grid, not past the Veil.
pub fn watch_pixel_ok(x: f64, y: f64) -> bool {
    let [x0, x1, y0, y1] = WATCH_VEIL_BOX;
    is_safe_integer(x)
        && is_safe_integer(y)
        && x.abs() < WORLD_PIXEL_BOUND
        && y.abs() < WORLD_PIXEL_BOUND
        && !(x >= x0 && x < x1 && y >= y0 && y < y1)
}

/// A pixel confirmed before the day began: `motherlodeSites`' candidates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    /// Its pixel.
    pub x: f64,
    /// Its pixel.
    pub y: f64,
    /// Its climate.
    pub climate: f64,
    /// Its region (None where the JS has null).
    pub region: Option<f64>,
}

/// One of the day's Motherlodes: `motherlodeSites`' answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// Its place in the day, 0..2.
    pub k: f64,
    /// Its node key.
    pub key: String,
    /// The pixel it stands on.
    pub at: Candidate,
    /// Its ore.
    pub material: &'static str,
    /// When it rises, epoch seconds.
    pub opens_at: f64,
    /// When it goes.
    pub closes_at: f64,
}

/// `src/net/motherlodeLaw.js` `motherlodeSites(day, candidates)`: three distinct pixels by the day's hash, the mountains' and
/// the deserts' first where there are three.
pub fn motherlode_sites(day: f64, candidates: &[Candidate]) -> Vec<Site> {
    let mut all: Vec<Candidate> =
        candidates.iter().filter(|c| watch_pixel_ok(c.x, c.y) && motherlode_ground(c.climate)).copied().collect();
    dfo_js::sort_by(&mut all, |a, b| {
        let d = a.y - b.y;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            a.x - b.x
        }
    });
    let rich: Vec<Candidate> = all.iter().filter(|c| MOTHERLODE_CLIMATES.contains(&c.climate)).copied().collect();
    let mut pool = if rich.len() >= MOTHERLODES_A_DAY { rich } else { all };
    let mut out = Vec::new();
    let mut k = 0.0;
    while out.len() < MOTHERLODES_A_DAY && !pool.is_empty() {
        let len = pool.len() as f64;
        let i = jsmath::min(len - 1.0, jsmath::floor(unit(day, k, 0.0) * len));
        let c = pool.remove(if i >= 0.0 { i as usize } else { 0 });
        let (opens_at, closes_at) = motherlode_times(day, k);
        out.push(Site {
            k,
            key: motherlode_key(day, k),
            at: c,
            material: motherlode_ore(day, k, c.region),
            opens_at,
            closes_at,
        });
        k += 1.0;
    }
    out
}

/// `src/net/motherlodeLaw.js` `motherlodeOpen(lode, nowS)`: risen and not yet gone.
pub fn motherlode_open(lode: Option<&Site>, now_s: f64) -> bool {
    lode.is_some_and(|l| now_s >= l.opens_at && now_s < l.closes_at)
}

/// `src/net/motherlodeLaw.js` `motherlodeYield(roll, clean)`: 4 to 6, half again (floored) for a clean act.
pub fn motherlode_yield(roll: f64, clean: bool) -> f64 {
    let span = MOTHERLODE_YIELD[1] - MOTHERLODE_YIELD[0];
    let base = MOTHERLODE_YIELD[0] + jsmath::max(0.0, jsmath::min(span, jsmath::floor(roll)));
    if clean {
        jsmath::floor(base * 1.5)
    } else {
        base
    }
}

/// `src/net/motherlodeLaw.js` `motherlodeWarnS(sense)`.
pub fn motherlode_warn_s(sense: bool) -> f64 {
    if sense {
        MOTHERLODE_SENSE_WARN_S
    } else {
        MOTHERLODE_WARN_S
    }
}
