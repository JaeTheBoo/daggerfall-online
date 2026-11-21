//! Every region's main city is its hub (`src/systems/region/regionHubs.js`): the claim a settlement makes, which claim
//! outranks which, the hubs over the region's own MAPS.BSA rows, and the words a hub is shown with.

use serde_json::{json, Value};

use crate::js::{to_int32, to_number, to_uint32};

/// `src/systems/region/regionHubs.js HUB_CAPITALS`.
pub const HUB_CAPITALS: [&str; 3] = ["Daggerfall", "Wayrest", "Sentinel"];

/// `src/systems/region/regionHubs.js settlementRank`: 3 a city, 2 a town, 1 a village, 0 no settlement (`LOCATION_TYPES` 0, 1, 2).
pub fn settlement_rank(location_type: Option<&Value>) -> f64 {
    // `KIND_RANK[type]`: an object's key is the value's string.
    match crate::js::to_js_string(location_type).as_str() {
        "0" => 3.0,
        "1" => 2.0,
        "2" => 1.0,
        _ => 0.0,
    }
}

fn norm(s: &str) -> String {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').to_lowercase()
}

/// `src/systems/region/regionHubs.js same`: two strings equal trimmed and lower-cased.
fn same(a: Option<&Value>, b: &str) -> bool {
    a.and_then(Value::as_str).is_some_and(|a| norm(a) == norm(b))
}

fn int_of(v: Option<&Value>) -> f64 {
    f64::from(to_int32(to_number(v)))
}

/// `src/systems/region/regionHubs.js hubClaim`: `[kind, named for the region, exterior blocks, buildings, -index]`, or `None` for a
/// location that is no settlement.
pub fn hub_claim(loc: &Value, region_name: &str) -> Option<[f64; 5]> {
    let kind = settlement_rank(loc.get("mapTableData").and_then(|m| m.get("locationType")));
    if kind == 0.0 {
        return None;
    }
    let ext = loc.get("exterior").and_then(|e| e.get("exteriorData"));
    let blocks = int_of(ext.and_then(|e| e.get("width"))) * int_of(ext.and_then(|e| e.get("height")));
    let buildings = int_of(loc.get("exterior").and_then(|e| e.get("buildingCount")));
    let named = if same(loc.get("name"), region_name) { 1.0 } else { 0.0 };
    // `-(x | 0)`: zero negated is -0.
    Some([kind, named, blocks, buildings, -int_of(loc.get("locationIndex"))])
}

/// `src/systems/region/regionHubs.js outranks`: the first place two claims differ decides.
pub fn outranks(a: &[f64], b: &[f64]) -> bool {
    for (i, &x) in a.iter().enumerate() {
        let y = b.get(i).copied().unwrap_or(f64::NAN);
        if x != y {
            return x > y;
        }
    }
    false
}

/// `src/systems/region/regionHubs.js pickRegionHubs`'s answer: the same hub under its region and under its map id, each in the JS
/// Map's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionHubs {
    /// `byRegion`, regions ascending.
    pub by_region: Vec<(i64, Value)>,
    /// `byMapId`.
    pub by_map_id: Vec<(u32, Value)>,
}

/// The region names `pickRegionHubs` reads by default (`REGION_NAMES[r] ?? ''`).
pub fn region_name_of(r: i64) -> String {
    usize::try_from(r).ok().and_then(|i| dfo_assets::maps::REGION_NAMES.get(i)).copied().unwrap_or("").to_string()
}

/// `src/systems/region/regionHubs.js pickRegionHubs`: one hub per region holding a settlement, over the rows `is_base` keeps.
pub fn pick_region_hubs(
    locations: &[Value],
    region_name_of: &dyn Fn(i64) -> String,
    is_base: &dyn Fn(&Value) -> bool,
) -> RegionHubs {
    let int = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|x| crate::js::is_integer(*x));
    let mut best: Vec<(i64, &Value, [f64; 5])> = Vec::new();
    for loc in locations {
        if !crate::js::truthy(Some(loc)) {
            continue;
        }
        let (Some(region), Some(_)) = (int(loc.get("regionIndex")), int(loc.get("locationIndex"))) else { continue };
        if !is_base(loc) {
            continue;
        }
        let region = region as i64;
        let Some(claim) = hub_claim(loc, &region_name_of(region)) else { continue };
        match best.iter_mut().find(|b| b.0 == region) {
            Some(had) => {
                if outranks(&claim, &had.2) {
                    had.1 = loc;
                    had.2 = claim;
                }
            }
            None => best.push((region, loc, claim)),
        }
    }
    best.sort_by_key(|b| b.0);
    let mut out = RegionHubs::default();
    for (region, loc, _) in best {
        let region_name = region_name_of(region);
        let m = &loc["mapTableData"];
        let x = crate::js::trunc(to_number(m.get("longitude")) / 128.0);
        let y = 499.0 - crate::js::trunc(to_number(m.get("latitude")) / 128.0);
        let map_id = to_uint32(to_number(m.get("mapId")));
        let name = loc.get("name").cloned().unwrap_or(Value::Null);
        let capital = HUB_CAPITALS.iter().any(|c| same(Some(&name), c) && norm(c) == norm(&region_name));
        let hub = json!({
            "regionIndex": region,
            "locationIndex": loc.get("locationIndex"),
            "name": name,
            "regionName": region_name,
            "mapId": map_id,
            "pixel": { "x": crate::js::num(x), "y": crate::js::num(y) },
            "capital": capital,
        });
        out.by_region.push((region, hub.clone()));
        match out.by_map_id.iter_mut().find(|h| h.0 == map_id) {
            Some(h) => h.1 = hub,
            None => out.by_map_id.push((map_id, hub)),
        }
    }
    out
}

/// `src/systems/region/regionHubs.js hubOfRegion`.
pub fn hub_of_region(hubs: &RegionHubs, region: i64) -> Option<&Value> {
    hubs.by_region.iter().find(|h| h.0 == region).map(|h| &h.1)
}

/// `src/systems/region/regionHubs.js hubAtMapId`: the hub a location is, by its map id (signed or not).
pub fn hub_at_map_id<'a>(hubs: &'a RegionHubs, map_id: &Value) -> Option<&'a Value> {
    if map_id.is_null() {
        return None;
    }
    let n = to_number(Some(map_id));
    if !n.is_finite() {
        return None;
    }
    let k = to_uint32(n);
    hubs.by_map_id.iter().find(|h| h.0 == k).map(|h| &h.1)
}

fn region_name(hub: &Value) -> String {
    crate::js::to_js_string(hub.get("regionName"))
}

/// `src/systems/region/regionHubs.js hubTitle`: "Capital of the Kingdom of Daggerfall", "Hub of Dragontail Mountains".
pub fn hub_title(hub: &Value) -> String {
    if crate::js::truthy(hub.get("capital")) {
        format!("Capital of the Kingdom of {}", region_name(hub))
    } else {
        format!("Hub of {}", region_name(hub))
    }
}

/// `src/systems/region/regionHubs.js hubMapWord`.
pub fn hub_map_word(hub: &Value) -> &'static str {
    if crate::js::truthy(hub.get("capital")) {
        "Capital"
    } else {
        "Hub"
    }
}

/// `src/systems/region/regionHubs.js hubArrivalLine`.
pub fn hub_arrival_line(hub: &Value) -> String {
    let what = if crate::js::truthy(hub.get("capital")) { "capital of the Kingdom of" } else { "hub of" };
    format!("{}, {what} {}.", crate::js::to_js_string(hub.get("name")), region_name(hub))
}
