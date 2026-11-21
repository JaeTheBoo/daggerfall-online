//! The town an heir is born in (`src/systems/legacy/places.js`) and the boot's address for a birth or a load.
//! TAMRIEL-WIDE: a town is found by the world's own nearest (`nearest_town_anywhere`, the host's law over the world's
//! registry) and stood by its map id (`seat`), so a seat past the Bay is born in as any other.

use super::jsv::{self, g, Value};
use serde_json::json;

/// MapsFile's town location types: a city, a hamlet, a village.
pub const TOWN_TYPES: [f64; 3] = [0.0, 1.0, 2.0];

/// `isTownEntry(e)`.
pub fn is_town_entry(e: Option<&Value>) -> bool {
    jsv::truthy(e) && g(e, "locationType").and_then(Value::as_f64).is_some_and(|t| TOWN_TYPES.contains(&t))
}

/// `longitudeLatitudeToMapPixel(longitude, latitude)` (src/formats/mapsFile.js): `{ x, y }`.
pub fn map_pixel_of(longitude: f64, latitude: f64) -> (f64, f64) {
    ((longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc())
}

fn entry_pixel(e: &Value) -> (f64, f64) {
    map_pixel_of(jsv::n(g(Some(e), "longitude")), jsv::n(g(Some(e), "latitude")))
}

fn pixel_value(x: f64, y: f64) -> Value {
    json!({ "x": jsv::num(x), "y": jsv::num(y) })
}

/// `townAt(dfRegion, regionName, pixel)`: the town standing on `pixel` in this region, `{ region, loc }`, or null.
pub fn town_at(df_region: &Value, region_name: &Value, pixel: Option<&Value>) -> Value {
    let table = jsv::list(Some(df_region), "mapTable");
    for (i, e) in table.iter().enumerate() {
        if !is_town_entry(Some(e)) {
            continue;
        }
        let (x, y) = entry_pixel(e);
        let same = |v: Option<&Value>, w: f64| v.and_then(Value::as_f64) == Some(w);
        if same(g(pixel, "x"), x) && same(g(pixel, "y"), y) {
            let loc = jsv::list(Some(df_region), "mapNames").get(i).cloned();
            return json!({ "region": jsv::s_raw(Some(region_name)), "loc": jsv::s(loc.as_ref()) });
        }
    }
    Value::Null
}

/// `nearestTown(dfRegion, regionName, pixel)`: the nearest town in this region by map-pixel distance,
/// `{ region, loc, pixel }`, or null.
pub fn nearest_town(df_region: &Value, region_name: &Value, pixel: &Value) -> Value {
    let table = jsv::list(Some(df_region), "mapTable");
    let names = jsv::list(Some(df_region), "mapNames");
    let (px, py) = (jsv::n(g(Some(pixel), "x")), jsv::n(g(Some(pixel), "y")));
    let mut best = Value::Null;
    let mut best_d = f64::INFINITY;
    for (i, e) in table.iter().enumerate() {
        if !is_town_entry(Some(e)) || !jsv::truthy(names.get(i)) {
            continue;
        }
        let (x, y) = entry_pixel(e);
        let d = (x - px).powi(2) + (y - py).powi(2);
        if d < best_d {
            best_d = d;
            best = json!({
                "region": jsv::s_raw(Some(region_name)),
                "loc": jsv::s_raw(names.get(i)),
                "pixel": pixel_value(x, y),
            });
        }
    }
    best
}

/// The host's nearest safe place to a pixel that `accept`s: `nearest_of(pixel, accept)`.
pub type NearestOf = dyn Fn(&Value, &dyn Fn(&Value) -> bool) -> Value;

/// `nearestTownAnywhere(nearestOf, regionNames, pixel)`: the nearest named town of the world. `nearest_of(pixel,
/// accept)` is the host's nearest safe place; answers `{ region, loc, pixel, mapId? }`, or null.
pub fn nearest_town_anywhere(nearest_of: &NearestOf, region_names: &[String], pixel: Option<&Value>) -> Value {
    let accept = |hit: &Value| {
        jsv::str_of(g(Some(hit), "kind")) == Some("city") && jsv::truthy(g(g(Some(hit), "place"), "name"))
    };
    let Some(pixel) = pixel.filter(|p| jsv::truthy(Some(p))) else { return Value::Null };
    let hit = nearest_of(pixel, &accept);
    let p = g(Some(&hit), "place");
    if !jsv::truthy(p) {
        return Value::Null;
    }
    let region = g(p, "region")
        .and_then(Value::as_f64)
        .filter(|r| r.trunc() == *r && *r >= 0.0)
        .and_then(|r| region_names.get(r as usize))
        .cloned()
        .unwrap_or_default();
    let mut out = json!({
        "region": region,
        "loc": jsv::s_raw(g(p, "name")),
        "pixel": { "x": g(p, "px"), "y": g(p, "py") },
    });
    if jsv::is_fin(g(p, "mapId")) {
        jsv::set(&mut out, "mapId", json!(jsv::u(g(p, "mapId"))));
    }
    out
}

/// A URL's query read and written as `URLSearchParams` reads and writes it (application/x-www-form-urlencoded).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchParams(pub Vec<(String, String)>);

fn form_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let hex = |x: u8| (x as char).to_digit(16);
        if c == b'+' {
            out.push(b' ');
        } else if c == b'%' && i + 2 < b.len() {
            match (hex(b[i + 1]), hex(b[i + 2])) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    continue;
                }
                _ => out.push(c),
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form_encode(s: &str, out: &mut String) {
    for &c in s.as_bytes() {
        match c {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => out.push(c as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{c:02X}")),
        }
    }
}

impl SearchParams {
    /// `new URLSearchParams(search)`.
    pub fn parse(search: &str) -> Self {
        let s = search.strip_prefix('?').unwrap_or(search);
        let mut out = Vec::new();
        for part in s.split('&') {
            if part.is_empty() {
                continue;
            }
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            out.push((form_decode(k), form_decode(v)));
        }
        SearchParams(out)
    }
    /// `delete(k)`.
    pub fn delete(&mut self, k: &str) {
        self.0.retain(|(x, _)| x != k);
    }
    /// `has(k)`.
    pub fn has(&self, k: &str) -> bool {
        self.0.iter().any(|(x, _)| x == k)
    }
    /// `set(k, v)`: the first of that name takes the value, the rest go; appended when none.
    pub fn set(&mut self, k: &str, v: &str) {
        match self.0.iter().position(|(x, _)| x == k) {
            Some(i) => {
                self.0[i].1 = v.to_string();
                let mut j = 0;
                self.0.retain(|(x, _)| {
                    j += 1;
                    j - 1 == i || x != k
                });
            }
            None => self.0.push((k.to_string(), v.to_string())),
        }
    }
    /// `toString()`.
    pub fn to_query(&self) -> String {
        let mut out = String::new();
        for (i, (k, v)) in self.0.iter().enumerate() {
            if i > 0 {
                out.push('&');
            }
            form_encode(k, &mut out);
            out.push('=');
            form_encode(v, &mut out);
        }
        out
    }
}

/// `birthSearch(search, personId, place)`: the boot's address for a birth - the load doors dropped, the birth's added,
/// and the town's map id (`seat`) where the place knows it.
pub fn birth_search(search: &str, person_id: &Value, place: Option<&Value>) -> String {
    let mut p = SearchParams::parse(search);
    for k in [
        "load",
        "loadkey",
        "classicload",
        "classic",
        "class",
        "test",
        "realm",
        "realmnew",
        "spawn",
        "legacyborn",
        "seat",
        "start",
    ] {
        p.delete(k);
    }
    p.set("world", "1");
    if p.has("online") {
        p.set("realmnew", "1");
    }
    p.set("legacyborn", &jsv::s_raw(Some(person_id)));
    if jsv::truthy(g(place, "region")) {
        p.set("region", &jsv::s_raw(g(place, "region")));
    }
    if jsv::truthy(g(place, "loc")) {
        p.set("loc", &jsv::s_raw(g(place, "loc")));
    }
    if jsv::is_int(g(place, "mapId")) {
        p.set("seat", &jsv::u(g(place, "mapId")).to_string());
    }
    format!("?{}", p.to_query())
}

/// `loadSearch(search, key)`: the boot's address for a member already played - their save picked by key.
pub fn load_search(search: &str, key: &Value) -> String {
    let mut p = SearchParams::parse(search);
    for k in
        ["classicload", "class", "test", "realm", "realmnew", "spawn", "legacyborn", "region", "loc", "seat", "start"]
    {
        p.delete(k);
    }
    p.set("world", "1");
    p.set("classic", "1");
    p.set("load", "1");
    p.set("loadkey", &jsv::s_raw(Some(key)));
    format!("?{}", p.to_query())
}
