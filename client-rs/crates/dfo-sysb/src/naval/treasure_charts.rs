//! Treasure charts (src/systems/naval/treasureCharts.js): whether a pirate's papers hold a chart, and where a chart
//! read marks its cache. The cache's gold is [`super::cache_gold`]. The chart item itself is minted by the item book
//! (`setItemFields`, `mintCondition`) from [`CHART_TEMPLATE`] and its seed as `message`.
//!
//! The client decides (src/systems/naval/treasureCharts.js `chartAboard`, chartSite): the captain's client finds a chart off the ship's
//! seed and marks its site. The server would need the ship's seed and class at her end, and the ports list, to
//! hand the chart over and to check a raise (src/systems/naval/seaActs.js chartRead does the judge's side).
// The JS's own shape: `!(a >= b)` is true for a NaN where `a < b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

use dfo_motor::jsmath::{atan2, cos, max, sin};

use crate::js::{mulberry32, number_to_string, round, to_uint32};

pub use super::cache_gold::{cache_gold, CHART_SITE};

pub const CHART_TEMPLATE: f64 = 1342.0;
pub const CHART_GROUP: &str = "UselessItems2";
pub const CHART_SALT: u32 = 0xc4a27;
/// The share of pirates that carry one: the coast's, the deep's, a flagship's (`CHART_CHANCE`).
pub const CHART_CHANCE_PIRATE: f64 = 0.08;
pub const CHART_CHANCE_DEEP: f64 = 0.18;
pub const CHART_CHANCE_FLAGSHIP: f64 = 0.6;
/// A cache lies this many map pixels off its port (`CHART_PX`).
pub const CHART_PX: Band = Band { near: 6.0, far: 14.0 };
pub const CHART_PORT_TRIES: usize = 32;
/// Map pixels to leagues (src/systems/naval/harbourBoard.js `PX_LEAGUES`).
pub const PX_LEAGUES: f64 = 819.2 / 4828.0;
/// The eight ways, east first, counter-clockwise (src/systems/naval/harbourBoard.js `COMPASS`).
pub const COMPASS: [&str; 8] =
    ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];

/// A band of distances in map pixels, `near` to `far`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub near: f64,
    pub far: f64,
}

/// Whether an item is a chart (`isChart`), by its `templateIndex`.
pub fn is_chart(template_index: Option<f64>) -> bool {
    template_index == Some(CHART_TEMPLATE)
}

/// Whether a ship ended by the captain carries a chart (`chartAboard`): the chart's seed, or `None`.
pub fn chart_aboard(faction: Option<&str>, flagship: bool, seed: f64, deep: bool) -> Option<u32> {
    if faction != Some("pirate") {
        return None;
    }
    let mut r = mulberry32(to_uint32(seed) ^ CHART_SALT);
    let p = if flagship {
        CHART_CHANCE_FLAGSHIP
    } else if deep {
        CHART_CHANCE_DEEP
    } else {
        CHART_CHANCE_PIRATE
    };
    if !(r() < p) {
        return None;
    }
    Some(to_uint32(r() * 4_294_967_296.0))
}

/// The way from one map pixel to another, in words (src/systems/naval/harbourBoard.js `compassWords`); `None` for a NaN way.
pub fn compass_words(dx: f64, dy: f64) -> Option<&'static str> {
    let k = round(atan2(-dy, dx) / (std::f64::consts::PI / 4.0));
    let i = ((k % 8.0) + 8.0) % 8.0;
    (!i.is_nan()).then(|| COMPASS[i as usize])
}

/// Map pixels as leagues, in words (src/systems/naval/harbourBoard.js `leaguesWords`).
pub fn leagues_words(px: f64) -> String {
    let l = max(0.1, round(px * PX_LEAGUES * 10.0) / 10.0);
    format!("{} {}", number_to_string(l), if l == 1.0 { "league" } else { "leagues" })
}

/// A site in open water off a port at `(px, py)` (src/systems/naval/harbourBoard.js `siteFor`): `(px, py, d)` with `d` its Chebyshev
/// distance, drawn off `r`; `None` where no pixel of the band has open water about it.
pub fn site_for(
    port: (f64, f64),
    r: &mut dyn FnMut() -> f64,
    sea_at: &dyn Fn(f64, f64) -> bool,
    band: Band,
) -> Option<(f64, f64, f64)> {
    let first = (r() * 8.0).floor();
    let want = band.near + (r() * (band.far - band.near + 1.0)).floor();
    let open = |x: f64, y: f64| (-1..=1).all(|dy| (-1..=1).all(|dx| sea_at(x + f64::from(dx), y + f64::from(dy))));
    for k in 0..8 {
        let a = ((first + f64::from(k)) % 8.0) * (std::f64::consts::PI / 4.0);
        let (c, sn) = (cos(a), sin(a));
        let m = max(c.abs(), sn.abs());
        let mut i = 0.0;
        while i <= band.far - band.near {
            let d = if want - i >= band.near { want - i } else { want + (i - (want - band.near)) };
            if d > band.far {
                break;
            }
            let x = port.0 + round((c / m) * d);
            let y = port.1 - round((sn / m) * d);
            if open(x, y) {
                return Some((x, y, (x - port.0).abs().max((y - port.1).abs())));
            }
            i += 1.0;
        }
    }
    None
}

/// A port a chart may name.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartPort {
    pub name: String,
    pub px: f64,
    pub py: f64,
}

/// A chart read's cache site (`chartSite`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSite {
    pub id: String,
    pub seed: u32,
    pub px: f64,
    pub py: f64,
    pub near: String,
    pub words: String,
}

/// A CHART READ (`chartSite`): its cache's site, the port drawn again on the chart's own stream while the one drawn
/// has no open water about it; `None` only where none of CHART_PORT_TRIES has. TAMRIEL-WIDE: ports anywhere.
pub fn chart_site(seed: f64, ports: &[ChartPort], sea_at: &dyn Fn(f64, f64) -> bool) -> Option<ChartSite> {
    if ports.is_empty() {
        return None;
    }
    let s = to_uint32(seed);
    let mut r = mulberry32(s ^ (CHART_SALT << 1));
    let n = ports.len() as f64;
    for _ in 0..CHART_PORT_TRIES {
        let port = &ports[((r() * n).floor() % n) as usize];
        let Some((px, py, d)) = site_for((port.px, port.py), &mut r, sea_at, CHART_PX) else { continue };
        let words = format!(
            "{} {} of {}",
            leagues_words(d),
            compass_words(px - port.px, py - port.py).unwrap_or("undefined"),
            port.name
        );
        return Some(ChartSite { id: format!("{CHART_SITE}{s}"), seed: s, px, py, near: port.name.clone(), words });
    }
    None
}
