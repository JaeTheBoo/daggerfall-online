//! The season in the world, its law (`src/systems/pass/seasonWorld.js`): the same on every machine from the shared
//! clock and the map's scans. The tremor shakes the first seconds of each hour of an open stage. The fissures stand a
//! few an area each stage (a Bay region, or a province's district: TAMRIEL-WIDE), drawn by hash on the gate scan's
//! pixels, apart and off the roads; the third stage's first in each area is its Heart Fissure.
//!
//! The scans are the gate's (built from the map files by the host); the roads are the terrain's, handed in as a
//! predicate.

use std::collections::HashMap;

use dfo_motor::jsmath::{cos, sin};
use dfo_travel::world::{is_bay_area, region_of_theatre, theatre_of_area, world_pixel_of_key, BAY_THEATRE};
use serde_json::Value;

use super::{pass_season_at, pass_stage_at, Season, PASS_SEASONS};

/// The season's own salt on the gate's hash.
pub const SEASON_SALT: f64 = 0x5ea50 as f64;
pub const TREMOR_EVERY_MS: f64 = 3_600_000.0;
pub const TREMOR_MS: f64 = 6000.0;
/// The camera's kick at the tremor's peak, by the stage.
pub const TREMOR_KICK: [f64; 3] = [1.5, 2.5, 4.0];
/// How many fissures an area stands, by the stage.
pub const FISSURES_BY_STAGE: [usize; 3] = [2, 3, 3];
pub const HEART_STAGE: i64 = 2;
/// An area's fissures stand this far apart (map pixels, Chebyshev), each given this many draws.
pub const FISSURE_APART_PX: i64 = 4;
pub const FISSURE_DRAWS: u32 = 24;
/// A fissure keeps this far off its theatre's gate of the day (map pixels, Chebyshev).
pub const FISSURE_GATE_PX: i64 = 1;
/// A fissure's heart keeps this far past a road's or a track's band, metres.
pub const FISSURE_ROAD_M: f64 = 12.0;
/// The camp's constructs by the stage, the Heart Fissure's escort and its Colossus (MobileTypes ids).
pub const FISSURE_ROSTER: [&[i64]; 3] = [&[289, 289, 270], &[289, 270, 290], &[289, 270, 290, 290]];
pub const HEART_ESCORT: [i64; 3] = [289, 289, 270];
pub const COLOSSUS_MOBILE: i64 = 290;
/// A map pixel's side, metres, and how far from its middle a gate (and a fissure's heart) may stand.
pub const PIXEL_M: f64 = 819.2;
pub const GATE_SPOT_SPREAD_M: f64 = 200.0;
/// The theatres a site-bound world event stands in (`SITE_EVENT_LANES`).
pub const SITE_EVENT_LANES: [i64; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
/// The provinces' names past the Bay, by theatre (`theatreName`).
pub const THEATRE_NAMES: [&str; 10] = [
    "",
    "High Rock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset Isle",
    "Valenwood",
    "Elsweyr",
    "Black Marsh",
    "Imperial Province",
];

/// `areaName(a)`: a Bay region's name, else its province's.
pub fn area_name(a: i64) -> String {
    if is_bay_area(a as f64) {
        return dfo_assets::maps::REGION_NAMES.get(a as usize).copied().unwrap_or("").into();
    }
    usize::try_from(theatre_of_area(a as f64)).ok().and_then(|t| THEATRE_NAMES.get(t)).copied().unwrap_or("").into()
}

/// `gateHash(...ns)`: FNV-1a with two mixes a number, each number as its uint32.
pub fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for n in ns {
        h ^= dfo_travel::js::to_uint32(*n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// `seasonNumber(season)`: its place in the law's list, from 1.
pub fn season_number(season: Option<&Season>) -> i64 {
    season.and_then(|s| PASS_SEASONS.iter().position(|x| x.id == s.id)).map_or(0, |i| i as i64 + 1)
}
/// The season and its stage at a time on the shared clock (`seasonStageAt`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeasonStage {
    pub season: &'static Season,
    pub n: i64,
    pub stage: i64,
}
pub fn season_stage_at(now_ms: f64) -> Option<SeasonStage> {
    let season = pass_season_at(now_ms)?;
    let stage = pass_stage_at(Some(season), now_ms);
    (stage >= 0).then_some(SeasonStage { season, n: season_number(Some(season)), stage })
}

/// The tremor while the ground shakes: its hour, the ms into it, the stage, how far through (0..1), the kick now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tremor {
    pub hour: f64,
    pub since: f64,
    pub stage: i64,
    pub share: f64,
    pub kick: f64,
}
/// `tremorAt(nowMs)`: a swell to its peak a fifth of the way in, then dying away.
pub fn tremor_at(now_ms: f64) -> Option<Tremor> {
    let at = season_stage_at(now_ms)?;
    let hour = (now_ms / TREMOR_EVERY_MS).floor();
    let since = now_ms - hour * TREMOR_EVERY_MS;
    if since >= TREMOR_MS {
        return None;
    }
    let share = since / TREMOR_MS;
    let swell = if share < 0.2 { share / 0.2 } else { (1.0 - share) / 0.8 };
    Some(Tremor { hour, since, stage: at.stage, share, kick: TREMOR_KICK[at.stage as usize] * swell })
}

/// `fissureRoll(n, stage, area, k, j)`.
pub fn fissure_roll(n: f64, stage: f64, area: f64, k: f64, j: f64) -> u32 {
    gate_hash(&[SEASON_SALT, n, stage, area, k, j])
}
fn unit(n: f64, stage: f64, area: f64, k: f64, j: f64) -> f64 {
    f64::from(fissure_roll(n, stage, area, k, j)) / 4_294_967_296.0
}
/// `fissureSpotLocal(n, stage, area, k)`: the heart inside its pixel, metres from its south-west corner.
pub fn fissure_spot_local(n: f64, stage: f64, area: f64, k: f64) -> [f64; 2] {
    let a = unit(n, stage, area, k, 1.0) * 2.0 * std::f64::consts::PI;
    let r = unit(n, stage, area, k, 2.0).sqrt() * GATE_SPOT_SPREAD_M;
    [PIXEL_M / 2.0 + cos(a) * r, PIXEL_M / 2.0 + sin(a) * r]
}

/// A fissure: its key, season, stage, region (0..70), area and theatre, its number `k` in the area, whether it is the
/// Heart Fissure, its pixel, its nearest town (the scan's record) and what it is near, its heart in the pixel, its turn,
/// its constructs' camp site and its Colossus's.
#[derive(Clone, Debug, PartialEq)]
pub struct Fissure {
    pub key: String,
    pub n: i64,
    pub stage: i64,
    pub region: i64,
    pub area: i64,
    pub theatre: i64,
    pub k: usize,
    pub heart: bool,
    pub px: i64,
    pub py: i64,
    pub town: Option<Value>,
    pub near: String,
    pub region_name: String,
    pub spot: [f64; 2],
    pub yaw: f64,
    pub site: String,
    pub h_site: Option<String>,
}

/// `brassSiteId(px, py, stage, k, part)`.
pub fn brass_site_id(px: i64, py: i64, stage: i64, k: usize, part: &str) -> String {
    if part.is_empty() {
        format!("{px},{py}:brass.{stage}.{k}")
    } else {
        format!("{px},{py}:brass.{stage}.{k}.{part}")
    }
}

/// Whether a fissure's heart at `spot` (metres in pixel px, py) reaches a road's or a track's band `radius` metres
/// past it. The roads are the terrain's.
pub type OnRoad<'a> = &'a dyn Fn(i64, i64, [f64; 2], f64) -> bool;

/// The Bay's gate scan: each region's pixels by MapsFile's id (y * 1000 + x), its towns, and each pixel's nearest.
#[derive(Clone, Debug, Default)]
pub struct BayScan {
    pub by_region: Vec<(i64, Vec<i64>)>,
    pub towns: Vec<Value>,
    pub town_at: HashMap<i64, usize>,
}
/// A theatre's gate scan past the Bay: each area's pixels by world key, its towns, each key's nearest.
#[derive(Clone, Debug, Default)]
pub struct TheatreScan {
    pub theatre: i64,
    pub by_area: Vec<(i64, Vec<i64>)>,
    pub towns: Vec<Value>,
    pub town_of: HashMap<i64, usize>,
}

struct Where {
    region: i64,
    theatre: i64,
    region_name: String,
}

fn apart(f: &Fissure, px: i64, py: i64, d: i64) -> bool {
    (f.px - px).abs().max((f.py - py).abs()) >= d
}

#[allow(clippy::too_many_arguments)]
fn draw_fissures(
    n: i64,
    stage: i64,
    area: i64,
    pixels: &[i64],
    at: &dyn Fn(i64) -> (i64, i64),
    town_of: &dyn Fn(i64) -> Option<Value>,
    w: &Where,
    roads: Option<OnRoad>,
) -> Vec<Fissure> {
    let mut out: Vec<Fissure> = Vec::new();
    if pixels.is_empty() {
        return out;
    }
    let (nf, sf, af) = (n as f64, stage as f64, area as f64);
    let count = usize::try_from(stage).ok().and_then(|s| FISSURES_BY_STAGE.get(s)).copied().unwrap_or(0);
    for k in 0..count {
        let kf = k as f64;
        let spot = fissure_spot_local(nf, sf, af, kf);
        let mut pick = None;
        for d in 0..FISSURE_DRAWS {
            let id = pixels[(fissure_roll(nf, sf, af, kf, f64::from(100 + d)) as usize) % pixels.len()];
            let (x, y) = at(id);
            let road = roads.is_some_and(|r| r(x, y, spot, FISSURE_ROAD_M));
            if out.iter().all(|f| apart(f, x, y, FISSURE_APART_PX)) && !road {
                pick = Some((id, x, y));
                break;
            }
        }
        let Some((id, px, py)) = pick else { continue };
        let heart = stage == HEART_STAGE && k == 0;
        let town = town_of(id);
        let near = town
            .as_ref()
            .and_then(|t| t.get("name"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map_or_else(|| w.region_name.clone(), str::to_string);
        out.push(Fissure {
            key: format!("{n}.{stage}.{area}.{k}"),
            n,
            stage,
            region: w.region,
            area,
            theatre: w.theatre,
            k,
            heart,
            px,
            py,
            town,
            near,
            region_name: w.region_name.clone(),
            spot,
            yaw: unit(nf, sf, af, kf, 3.0) * 2.0 * std::f64::consts::PI,
            site: brass_site_id(px, py, stage, k, ""),
            h_site: heart.then(|| brass_site_id(px, py, stage, k, "h")),
        });
    }
    out
}

/// `regionFissures`: a Bay region's fissures over the Bay's own scan (the region is its own area).
pub fn region_fissures(n: i64, stage: i64, region: i64, scan: &BayScan, roads: Option<OnRoad>) -> Vec<Fissure> {
    let Some((_, pixels)) = scan.by_region.iter().find(|(r, _)| *r == region) else { return vec![] };
    // BAY-OWN: a Bay scan's pixel by MapsFile's id, the Bay's own rows
    let at = |id: i64| (id % 1000, id / 1000);
    let town_of = |id: i64| scan.town_at.get(&id).and_then(|i| scan.towns.get(*i)).cloned();
    let w = Where { region, theatre: BAY_THEATRE, region_name: area_name(region) };
    draw_fissures(n, stage, region, pixels, &at, &town_of, &w, roads)
}
/// `areaFissures`: an area's fissures past the Bay over its theatre's scan; none in a theatre with no site-bound event.
pub fn area_fissures(n: i64, stage: i64, area: i64, scan: &TheatreScan, roads: Option<OnRoad>) -> Vec<Fissure> {
    let t = scan.theatre;
    if t <= BAY_THEATRE || !SITE_EVENT_LANES.contains(&t) || is_bay_area(area as f64) {
        return vec![];
    }
    let Some((_, keys)) = scan.by_area.iter().find(|(a, _)| *a == area) else { return vec![] };
    let town_of = |key: i64| scan.town_of.get(&key).and_then(|i| scan.towns.get(*i)).cloned();
    let w = Where { region: region_of_theatre(t), theatre: t, region_name: area_name(area) };
    draw_fissures(n, stage, area, keys, &world_pixel_of_key, &town_of, &w, roads)
}
/// `theatreFissures`: a theatre's fissures past the Bay, its areas ascending, those `ready` says.
pub fn theatre_fissures(
    n: i64,
    stage: i64,
    scan: &TheatreScan,
    roads: Option<OnRoad>,
    ready: &dyn Fn(i64) -> bool,
) -> Vec<Fissure> {
    let mut areas: Vec<i64> = scan.by_area.iter().map(|(a, _)| *a).collect();
    areas.sort_unstable();
    areas.into_iter().filter(|a| ready(*a)).flat_map(|a| area_fissures(n, stage, a, scan, roads)).collect()
}
/// `areaBox(scan, area)`: the box of world pixels an area's pixels lie in, `[x0, y0, x1, y1)`.
pub fn area_box(scan: &TheatreScan, area: i64) -> Option<[i64; 4]> {
    let (_, keys) = scan.by_area.iter().find(|(a, _)| *a == area)?;
    if keys.is_empty() {
        return None;
    }
    let mut b = [i64::MAX, i64::MAX, i64::MIN, i64::MIN];
    for k in keys {
        let (x, y) = world_pixel_of_key(*k);
        b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
    }
    Some(b)
}
/// `stageFissures`: every Bay region's fissures, in the scan's order.
pub fn stage_fissures(n: i64, stage: i64, scan: &BayScan, roads: Option<OnRoad>) -> Vec<Fissure> {
    scan.by_region.iter().flat_map(|(r, _)| region_fissures(n, stage, *r, scan, roads)).collect()
}
/// `fissureUnderGate(f, gate)`: beside its theatre's gate of the day (its pixel), it gives way.
pub fn fissure_under_gate(f: &Fissure, gate: Option<(i64, i64)>) -> bool {
    gate.is_some_and(|(px, py)| !apart(f, px, py, FISSURE_GATE_PX + 1))
}
/// `fissureRoster(f)`: the camp's constructs; a Heart Fissure's escort (its Colossus is its own).
pub fn fissure_roster(f: &Fissure) -> &'static [i64] {
    if f.heart {
        &HEART_ESCORT
    } else {
        usize::try_from(f.stage).ok().and_then(|s| FISSURE_ROSTER.get(s)).copied().unwrap_or(FISSURE_ROSTER[0])
    }
}
