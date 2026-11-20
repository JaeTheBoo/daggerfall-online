//! Where a Hollow stands, ported from `src/systems/superDungeon/sdSite.js`: its map-id salt, the cities it may rise
//! by, its site by the slot's rolls (the Bay's scan and a province's), its template's pick and its world map id.
//!
//! `sdTemplates` (it reads the spawns' clearance law) and `sdHollowLocation` (it clones a dungeon through
//! src/world/spawnedDungeons.js) need the world's own builders; they are not here.

use std::collections::HashMap;

use serde::Serialize;

use super::law::{sd_lane_of, sd_roll, SD_LANE_SPAN};

/// With no region the census could name, the Hollow rises by one of the Bay's first this-many cities.
pub const SD_GREAT_CITIES: usize = 8;
/// A Hollow's template has at least this many blocks ...
pub const SD_TEMPLATE_MIN_BLOCKS: f64 = 12.0;
/// ... and is a labyrinth or a keep (src/formats/mapsFile.js LOCATION_TYPES).
pub const SD_TEMPLATE_TYPES: [f64; 2] = [4.0, 7.0];
/// The Hollows' map-id salts sit above this.
pub const SD_SALT_BASE: f64 = 2048.0;
/// src/world/spawnedDungeons.js `SALT_MAX`.
const SALT_MAX: f64 = 4095.0;
/// A slot's map-id salt: 2049..4095.
pub fn sd_salt(s: f64) -> f64 {
    let s = f64::from(crate::js::to_int32(s)).max(1.0);
    SD_SALT_BASE + 1.0 + ((s - 1.0) % (SALT_MAX - SD_SALT_BASE))
}

/// A map pixel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pixel {
    pub px: f64,
    pub py: f64,
}
/// A location's map pixel, off its MapId's low twenty bits (a Bay pixel).
pub fn pixel_of_map_id(map_id: f64) -> Pixel {
    let id = f64::from(crate::js::to_uint32(map_id) & 0xfffff);
    Pixel { px: id % 1000.0, py: (id / 1000.0).floor() }
}

/// A populated place as the site law reads it: a MAPS.BSA location (`map_id`, `region`, `location_index`) or a
/// registry place past the Bay (`px`, `py`, `theatre`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SdPlace {
    pub name: String,
    pub region: f64,
    pub location_index: f64,
    pub location_type: f64,
    pub map_id: f64,
    pub width: f64,
    pub height: f64,
    pub buildings: f64,
    pub px: Option<f64>,
    pub py: Option<f64>,
    pub theatre: Option<f64>,
}
/// A Hollow's city's pixel: a registry place's own, else its MapId's.
pub fn city_pixel_of(city: &SdPlace) -> Pixel {
    match (city.px, city.py) {
        (Some(px), Some(py)) if crate::js::is_integer(px) && crate::js::is_integer(py) => Pixel { px, py },
        _ => pixel_of_map_id(city.map_id),
    }
}

/// src/systems/region/regionHubs.js `hubClaim`: [kind, named for the region, blocks, buildings, the lower index], or None
/// for a place that is no settlement.
fn hub_claim(p: &SdPlace, region_name: &str, location_index: f64, buildings: f64) -> Option<[f64; 5]> {
    let kind = match p.location_type {
        0.0 => 3.0,
        1.0 => 2.0,
        2.0 => 1.0,
        _ => return None,
    };
    let same = p.name.trim().to_lowercase() == region_name.trim().to_lowercase();
    let blocks = f64::from(crate::js::to_int32(p.width)) * f64::from(crate::js::to_int32(p.height));
    Some([
        kind,
        if same { 1.0 } else { 0.0 },
        blocks,
        f64::from(crate::js::to_int32(buildings)),
        -f64::from(crate::js::to_int32(location_index)),
    ])
}
/// src/systems/region/regionHubs.js `outranks`: the first place two claims differ decides.
fn outranks(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).find(|(x, y)| x != y).is_some_and(|(x, y)| x > y)
}
fn claim_order(a: &[f64], b: &[f64]) -> std::cmp::Ordering {
    if outranks(a, b) {
        std::cmp::Ordering::Less
    } else if outranks(b, a) {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

/// The cities a Hollow in region `r` may rise by, best first: the region's populated places, or with `r` -1 the Bay's
/// first SD_GREAT_CITIES cities. `is_base` says a row is MAPS.BSA's own; `region_name_of` names a region.
pub fn sd_cities(
    locations: &[SdPlace],
    r: f64,
    is_base: impl Fn(&SdPlace) -> bool,
    region_name_of: impl Fn(f64) -> String,
) -> Vec<&SdPlace> {
    let mut rows: Vec<(&SdPlace, [f64; 5])> = Vec::new();
    for loc in locations {
        if !crate::js::is_integer(loc.region) || !crate::js::is_integer(loc.location_index) || !is_base(loc) {
            continue;
        }
        if r >= 0.0 && loc.region != r {
            continue;
        }
        let Some(claim) = hub_claim(loc, &region_name_of(loc.region), loc.location_index, loc.buildings) else {
            continue;
        };
        if r < 0.0 && loc.location_type != 0.0 {
            continue;
        }
        rows.push((loc, claim));
    }
    dfo_js::sort_by(&mut rows, |a, b| match claim_order(&a.1, &b.1) {
        std::cmp::Ordering::Equal => a.0.region - b.0.region,
        o => f64::from(o as i8),
    });
    if r < 0.0 {
        rows.truncate(SD_GREAT_CITIES);
    }
    rows.into_iter().map(|x| x.0).collect()
}
/// A province's cities a Hollow may rise by, best first: the registry's places of `theatre`, or with `r` -1 its first
/// SD_GREAT_CITIES cities. A registry place's claim ends in the lower map id.
pub fn sd_theatre_cities<'a>(places: &'a [SdPlace], theatre: f64, r: f64, province_name: &str) -> Vec<&'a SdPlace> {
    let mut rows: Vec<(&SdPlace, [f64; 5])> = Vec::new();
    for p in places {
        if p.theatre != Some(theatre) {
            continue;
        }
        let Some(mut claim) = hub_claim(p, province_name, 0.0, 0.0) else { continue };
        claim[4] = -f64::from(crate::js::to_uint32(p.map_id));
        if r < 0.0 && p.location_type != 0.0 {
            continue;
        }
        rows.push((p, claim));
    }
    dfo_js::sort_by(&mut rows, |a, b| f64::from(claim_order(&a.1, &b.1) as i8));
    if r < 0.0 {
        rows.truncate(SD_GREAT_CITIES);
    }
    rows.into_iter().map(|x| x.0).collect()
}

/// The gate scan of the Bay (src/systems/gate/gateSite.js): its suitable pixel ids by region, its towns' pixels, and the
/// nearest town of each pixel id (no entry: none).
#[derive(Clone, Debug, Default)]
pub struct SdBayScan {
    pub by_region: Vec<Vec<f64>>,
    pub towns: Vec<Pixel>,
    pub town_at: HashMap<i64, f64>,
}
/// A province's scan (src/systems/gate/theatreGateSite.js): its towns' pixels and each suitable world pixel key's town.
#[derive(Clone, Debug, Default)]
pub struct SdTheatreScan {
    pub towns: Vec<Pixel>,
    pub town_of: Vec<(f64, f64)>,
}
/// A Hollow's site: its slot, its pixel, the city it stands by, that city's region, the record's region and lane.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdSite {
    pub s: f64,
    pub px: f64,
    pub py: f64,
    pub city: SdPlace,
    #[serde(rename = "cityName")]
    pub city_name: String,
    #[serde(rename = "cityRegion")]
    pub city_region: f64,
    pub region: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lane: Option<f64>,
}

fn by_town(lists: impl Iterator<Item = (f64, f64)>) -> HashMap<i64, Vec<f64>> {
    let mut m: HashMap<i64, Vec<f64>> = HashMap::new();
    for (p, t) in lists {
        if t < 0.0 {
            continue;
        }
        m.entry(t as i64).or_default().push(p);
    }
    for l in m.values_mut() {
        dfo_js::sort_by(l, |a, b| a - b);
    }
    m
}
/// The common walk: the first city with suitable pixels it is the nearest town to, the slot's roll among them, and on
/// from there to the first on dry ground.
#[allow(clippy::too_many_arguments)]
fn walk_cities(
    s: f64,
    r: f64,
    towns: &[Pixel],
    by_town: &HashMap<i64, Vec<f64>>,
    cities: &[SdPlace],
    pixel_of_city: impl Fn(&SdPlace) -> Pixel,
    pixel_of: impl Fn(f64) -> Pixel,
    ground: impl Fn(f64, f64) -> bool,
) -> Option<(Pixel, SdPlace)> {
    if cities.is_empty() {
        return None;
    }
    let start = if r < 0.0 { sd_roll(s, 5.0) as usize % cities.len() } else { 0 };
    for k in 0..cities.len() {
        let city = &cities[(start + k) % cities.len()];
        let c = pixel_of_city(city);
        let Some(ti) = towns.iter().position(|t| t.px == c.px && t.py == c.py) else { continue };
        let Some(pixels) = by_town.get(&(ti as i64)).filter(|l| !l.is_empty()) else { continue };
        let roll = sd_roll(s, 4.0) as usize % pixels.len();
        for j in 0..pixels.len() {
            let p = pixel_of(pixels[(roll + j) % pixels.len()]);
            if ground(p.px, p.py) {
                return Some((p, city.clone()));
            }
        }
    }
    None
}
/// The site of a Bay record's Hollow (slot `s`, region `r`), or None when the world offers none.
pub fn find_sd_site(
    s: f64,
    r: f64,
    scan: &SdBayScan,
    cities: &[SdPlace],
    ground: impl Fn(f64, f64) -> bool,
) -> Option<SdSite> {
    let pairs = scan.by_region.iter().flatten().filter_map(|&p| scan.town_at.get(&(p as i64)).map(|&t| (p, t)));
    let bt = by_town(pairs);
    let id_pixel = |id: f64| Pixel { px: id % 1000.0, py: (id / 1000.0).floor() };
    let (p, city) = walk_cities(s, r, &scan.towns, &bt, cities, |c| pixel_of_map_id(c.map_id), id_pixel, ground)?;
    Some(SdSite {
        s,
        px: p.px,
        py: p.py,
        city_name: city.name.clone(),
        city_region: city.region,
        city,
        region: r,
        lane: None,
    })
}
/// src/world/worldWide/worldGrid.js `worldPixelOfKey`.
pub fn world_pixel_of_key(key: f64) -> Pixel {
    const SPAN: f64 = 8192.0;
    const SIDE: f64 = 2.0 * SPAN;
    Pixel { px: (key % SIDE) - SPAN, py: (key / SIDE).floor() - SPAN }
}
/// The site of a province lane's Hollow, or None when its theatre offers none.
pub fn find_sd_theatre_site(
    s: f64,
    r: f64,
    scan: &SdTheatreScan,
    cities: &[SdPlace],
    ground: impl Fn(f64, f64) -> bool,
) -> Option<SdSite> {
    let bt = by_town(scan.town_of.iter().copied());
    let city_px = |c: &SdPlace| Pixel { px: c.px.unwrap_or(f64::NAN), py: c.py.unwrap_or(f64::NAN) };
    let (p, city) = walk_cities(s, r, &scan.towns, &bt, cities, city_px, world_pixel_of_key, ground)?;
    Some(SdSite {
        s,
        px: p.px,
        py: p.py,
        city_name: city.name.clone(),
        city_region: city.region,
        city,
        region: r,
        lane: Some(sd_lane_of(s)),
    })
}
/// The slot's template's index among `count` templates, or None for none.
pub fn pick_sd_template(s: f64, count: usize) -> Option<usize> {
    (count > 0).then(|| sd_roll(s, 3.0) as usize % count)
}
/// The Hollows' own lane of map ids past the Bay.
pub const SD_WORLD_LANE: u32 = 0x35d;
/// A Hollow past the Bay's map id: its slot's own.
pub fn sd_world_map_id(s: f64) -> u32 {
    let lane = crate::js::to_int32(sd_lane_of(s)) as u32 & 0xf;
    let n = crate::js::to_int32(s % SD_LANE_SPAN) as u32 & 0x7fff;
    (SD_WORLD_LANE << 20) | 0x80000 | (lane << 15) | n
}
