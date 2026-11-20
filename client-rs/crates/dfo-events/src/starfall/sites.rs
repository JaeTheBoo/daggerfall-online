//! Where a night's stars fall, ported from `src/systems/starfall/starfallSites.js`: the Bay's night over the gate
//! scan of its coven's region, a province's over its theatre scan, each star apart from the others and the day's gate,
//! near a town none of the others is named by where it can be. Pure over the scan the page built.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::coven::{star_coven_of, Coven};
use super::law::{game_day_at, star_of_lane, star_roll, star_spot_local, star_times, StarTimes, STAR_PER_NIGHT};

/// How far apart a night's stars stand, and from the gate's site, map pixels (Chebyshev).
pub const STAR_APART_PX: f64 = 5.0;
/// Draws a star is given under the strict law, then the loose one.
pub const STAR_DRAWS: f64 = 32.0;

/// The region names (`src/formats/mapsTables.js REGION_NAMES`): the Bay's 62, then the provinces'.
pub const REGION_NAMES: [&str; 71] = [
    "Alik'r Desert",
    "Dragontail Mountains",
    "Glenpoint Foothills",
    "Daggerfall Bluffs",
    "Yeorth Burrowland",
    "Dwynnen",
    "Ravennian Forest",
    "Devilrock",
    "Malekna Forest",
    "Isle of Balfiera",
    "Bantha",
    "Dak'fron",
    "Islands in the Western Iliac Bay",
    "Tamarilyn Point",
    "Lainlyn Cliffs",
    "Bjoulsae River",
    "Wrothgarian Mountains",
    "Daggerfall",
    "Glenpoint",
    "Betony",
    "Sentinel",
    "Anticlere",
    "Lainlyn",
    "Wayrest",
    "Gen Tem High Rock village",
    "Gen Rai Hammerfell village",
    "Orsinium Area",
    "Skeffington Wood",
    "Hammerfell bay coast",
    "Hammerfell sea coast",
    "High Rock bay coast",
    "High Rock sea coast",
    "Northmoor",
    "Menevia",
    "Alcaire",
    "Koegria",
    "Bhoriane",
    "Kambria",
    "Phrygias",
    "Urvaius",
    "Ykalon",
    "Daenia",
    "Shalgora",
    "Abibon-Gora",
    "Kairou",
    "Pothago",
    "Myrkwasa",
    "Ayasofya",
    "Tigonus",
    "Kozanset",
    "Satakalaam",
    "Totambu",
    "Mournoth",
    "Ephesus",
    "Santaki",
    "Antiphyllos",
    "Bergama",
    "Gavaudon",
    "Tulune",
    "Glenumbra Moors",
    "Ilessan Hills",
    "Cybiades",
    "High Rock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset Isle",
    "Valenwood",
    "Elsweyr",
    "Black Marsh",
    "Cyrodiil",
];
fn region_name(r: f64) -> &'static str {
    if r >= 0.0 && r.trunc() == r {
        REGION_NAMES.get(r as usize).copied().unwrap_or("")
    } else {
        ""
    }
}

/// A town a star may be named by.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Town {
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub region: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
}
/// The Bay's gate scan (`src/systems/gate/gateSite.js GateScan`): each region's suitable pixels by the Bay's own id `y * 1000 + x`,
/// the towns, and each pixel's town (-1 none).
#[derive(Debug, Clone, Default)]
pub struct BayScan {
    pub by_region: HashMap<i64, Vec<i64>>,
    pub towns: Vec<Town>,
    pub town_at: HashMap<i64, i64>,
}
/// A theatre's gate scan (`src/systems/gate/theatreGateSite.js TheatreGateScan`): each area's pixels by world pixel key, the towns,
/// and each pixel's nearest town.
#[derive(Debug, Clone, Default)]
pub struct TheatreScan {
    pub by_area: Vec<Vec<i64>>,
    pub towns: Vec<Town>,
    pub town_of: HashMap<i64, i64>,
}

/// A star's site.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StarSite {
    pub n: f64,
    pub k: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lane: Option<f64>,
    pub region: f64,
    #[serde(rename = "regionName")]
    pub region_name: &'static str,
    #[serde(serialize_with = "coven_id")]
    pub coven: &'static Coven,
    pub px: f64,
    pub py: f64,
    pub town: Option<Town>,
    pub near: String,
    pub spot: [f64; 2],
    pub times: StarTimes,
}
fn coven_id<S: serde::Serializer>(c: &&'static Coven, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(c.id)
}

fn apart(ax: f64, ay: f64, px: f64, py: f64) -> bool {
    (ax - px).abs().max((ay - py).abs()) >= STAR_APART_PX
}
/// `src/world/worldWide/worldGrid.js worldPixelOfKey`.
pub fn world_pixel_of_key(key: i64) -> (f64, f64) {
    const SIDE: i64 = 16384;
    ((key.rem_euclid(SIDE) - 8192) as f64, (key.div_euclid(SIDE) - 8192) as f64)
}

/// The draws: strict (a town of its own) then loose, `STAR_DRAWS` each; the first pixel that fits.
fn draw(n: f64, k: f64, pixels: &[i64], fits: &dyn Fn(i64, bool) -> bool) -> Option<i64> {
    for strict in [true, false] {
        for d in 0..STAR_DRAWS as u32 {
            let j = 100.0 + f64::from(d) + if strict { 0.0 } else { STAR_DRAWS };
            let id = pixels[star_roll(n, k, j) as usize % pixels.len()];
            if fits(id, strict) {
                return Some(id);
            }
        }
    }
    None
}

/// The Bay's night `n`: up to three sites, in star order, over its coven's region. `gate_site_of(day)` the gate's site
/// of a game day, or None. BAY-OWN: the Bay scan keys its pixels `y * 1000 + x`, its own map's ids.
pub fn find_star_sites(n: f64, scan: &BayScan, gate_site_of: &dyn Fn(f64) -> Option<(f64, f64)>) -> Vec<StarSite> {
    let Some(coven) = star_coven_of(n, 0.0) else { return Vec::new() };
    let Some(pixels) = scan.by_region.get(&(coven.region as i64)).filter(|p| !p.is_empty()) else { return Vec::new() };
    let mut out: Vec<StarSite> = Vec::new();
    let mut towns: HashSet<i64> = HashSet::new();
    let town_at = |id: i64| scan.town_at.get(&id).copied().unwrap_or(-1);
    for k in 0..STAR_PER_NIGHT as u32 {
        let k = f64::from(k);
        let times = star_times(n, k);
        let gate = gate_site_of(game_day_at(times.fall_at, 0.0));
        let fits = |id: i64, strict: bool| {
            let (px, py) = ((id % 1000) as f64, (id / 1000) as f64);
            gate.is_none_or(|(gx, gy)| apart(gx, gy, px, py))
                && out.iter().all(|s| apart(s.px, s.py, px, py))
                && (!strict || !towns.contains(&town_at(id)))
        };
        let Some(pick) = draw(n, k, pixels, &fits) else { continue };
        let ti = town_at(pick);
        let town = usize::try_from(ti).ok().and_then(|i| scan.towns.get(i)).cloned();
        towns.insert(ti);
        let region_name = region_name(coven.region);
        let near =
            town.as_ref().map(|t| t.name.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| region_name.into());
        out.push(StarSite {
            n,
            k,
            lane: None,
            region: coven.region,
            region_name,
            coven,
            px: (pick % 1000) as f64,
            py: (pick / 1000) as f64,
            town,
            near,
            spot: star_spot_local(n, k),
            times,
        });
    }
    out
}

/// A province's night `n` on theatre `lane`: its coven's stars over the theatre scan's every pixel, by world key.
pub fn find_theatre_star_sites(
    n: f64,
    lane: f64,
    scan: &TheatreScan,
    gate_site_of: &dyn Fn(f64) -> Option<(f64, f64)>,
) -> Vec<StarSite> {
    let coven = if lane > 0.0 { star_coven_of(n, lane) } else { None };
    let Some(coven) = coven else { return Vec::new() };
    let mut pixels: Vec<i64> = scan.by_area.iter().flatten().copied().collect();
    pixels.sort_unstable();
    if pixels.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<StarSite> = Vec::new();
    // A pixel with no town is `undefined` in the JS's set, one value like any town's.
    let mut towns: HashSet<Option<i64>> = HashSet::new();
    let region_name = region_name(coven.region);
    for j in 0..STAR_PER_NIGHT as u32 {
        let k = star_of_lane(lane, f64::from(j));
        let times = star_times(n, k);
        let gate = gate_site_of(game_day_at(times.fall_at, lane));
        let fits = |key: i64, strict: bool| {
            let (px, py) = world_pixel_of_key(key);
            gate.is_none_or(|(gx, gy)| apart(gx, gy, px, py))
                && out.iter().all(|s| apart(s.px, s.py, px, py))
                && (!strict || !towns.contains(&scan.town_of.get(&key).copied()))
        };
        let Some(pick) = draw(n, k, &pixels, &fits) else { continue };
        let ti = scan.town_of.get(&pick).copied();
        towns.insert(ti);
        let town = ti.and_then(|i| usize::try_from(i).ok()).and_then(|i| scan.towns.get(i)).map(|t| Town {
            name: t.name.clone(),
            px: t.px,
            py: t.py,
            region: coven.region,
            area: t.area,
        });
        let (px, py) = world_pixel_of_key(pick);
        let near =
            town.as_ref().map(|t| t.name.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| region_name.into());
        out.push(StarSite {
            n,
            k,
            lane: Some(lane),
            region: coven.region,
            region_name,
            coven,
            px,
            py,
            town,
            near,
            spot: star_spot_local(n, k),
            times,
        });
    }
    out
}

/// A star's site key on the camp's law: `px,py:star.<night>.<k>`.
pub fn star_site_key(px: f64, py: f64, n: f64, k: f64) -> String {
    use crate::js::num_str;
    format!("{},{}:star.{}.{}", num_str(px), num_str(py), num_str(n), num_str(k))
}
