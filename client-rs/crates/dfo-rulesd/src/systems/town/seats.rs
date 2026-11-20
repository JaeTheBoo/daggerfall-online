//! `src/systems/town/townSeats.js`: the Seats of Power - a crown capital or a town with a palace - read off the world's
//! locations (the Bay's MAPS.BSA), each region's power the strongest of them, and the seats past the Bay laid in from
//! the world's registry (`tamrielSeatsOf`, `replaceSeats`; TAMRIEL-WIDE). Seats are the JS's own objects (`Value`):
//! `{ key, name, region, tier, pixel, kingdom, isHub }`.

use std::collections::HashSet;

use dfo_assets::maps::REGION_NAMES;
use dfo_realm::region::hubs::{hub_claim, outranks, HUB_CAPITALS};
use dfo_seats::kingdom::{is_free_land, is_march, kingdom_of};
use dfo_seats::seat_law::{seat_report_of, CROWN_SEAT_REGIONS};
use serde_json::{json, Map, Value};

use crate::js::to_uint32;

/// `BUILDING_TYPES.Palace`.
const PALACE: f64 = 16.0;

fn same(a: Option<&str>, b: &str) -> bool {
    a.is_some_and(|a| a.trim().to_lowercase() == b.trim().to_lowercase())
}
fn region_name(r: i64) -> String {
    usize::try_from(r).ok().and_then(|i| REGION_NAMES.get(i)).map_or(String::new(), |s| (*s).to_string())
}
fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.is_finite()).map(|x| x as i64)
}
fn num(v: Option<&Value>) -> f64 {
    crate::js::to_number(v)
}
fn seat_key(s: &Value) -> u32 {
    s["key"].as_f64().unwrap_or(0.0) as u32
}
fn seat_region(s: &Value) -> i64 {
    s["region"].as_f64().unwrap_or(f64::NAN) as i64
}
fn is_crown(s: &Value) -> bool {
    s["tier"].as_str() == Some("crown")
}

/// `hasPalace(loc)`: a building of the town's is a palace.
pub fn has_palace(loc: &Value) -> bool {
    loc.pointer("/exterior/buildings")
        .and_then(Value::as_array)
        .is_some_and(|b| b.iter().any(|b| b.get("buildingType").and_then(Value::as_f64) == Some(PALACE)))
}

fn sealed(seat: Value, region: i64, is_hub: bool) -> Value {
    let mut o = seat.as_object().cloned().unwrap_or_default();
    o.insert("kingdom".into(), json!(kingdom_of(region)));
    o.insert("isHub".into(), json!(is_hub));
    Value::Object(o)
}

/// `seatOfLocation(loc, { regionNameOf, isHub })`: a location's seat - a crown capital of its own region or a town
/// with a palace - or None.
pub fn seat_of_location(
    loc: &Value,
    region_name_of: &dyn Fn(i64) -> String,
    is_hub: &dyn Fn(u32) -> bool,
) -> Option<Value> {
    let region = int(loc.get("regionIndex"))?;
    let mt = loc.get("mapTableData").filter(|m| crate::js::truthy(Some(m)))?;
    let crown = CROWN_SEAT_REGIONS.iter().any(|(r, _)| *r == region)
        && HUB_CAPITALS
            .iter()
            .any(|c| same(loc.get("name").and_then(Value::as_str), c) && same(Some(&region_name_of(region)), c));
    if !crown && !has_palace(loc) {
        return None;
    }
    let x = (num(mt.get("longitude")) / 128.0).trunc();
    let y = 499.0 - (num(mt.get("latitude")) / 128.0).trunc();
    let name = match loc.get("name") {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::value_to_string(v),
    };
    let seat = seat_report_of(&json!({
        "key": to_uint32(num(mt.get("mapId"))),
        "name": crate::js::trim(&name),
        "region": region,
        "tier": if crown { "crown" } else { "palace" },
        "pixel": [crate::js::number(x), crate::js::number(y)],
    }))?;
    let key = seat_key(&seat);
    Some(sealed(seat, region, is_hub(key)))
}

fn power_outranks(a: &Value, ca: Option<&[f64; 5]>, b: &Value, cb: Option<&[f64; 5]>) -> bool {
    if is_crown(a) != is_crown(b) {
        return is_crown(a);
    }
    if ca.is_some() != cb.is_some() {
        return ca.is_some();
    }
    if let (Some(ca), Some(cb)) = (ca, cb) {
        if outranks(ca, cb) || outranks(cb, ca) {
            return outranks(ca, cb);
        }
    }
    seat_key(a) < seat_key(b)
}

/// The seats' book: every seat by its map id (in the order laid in), each region's power, the seats each source
/// laid in past the Bay, and the version `replaceSeats` moves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeatsBook {
    pub by_map_id: Vec<(u32, Value)>,
    pub powers: Vec<(i64, u32)>,
    pub extra: Vec<(String, Vec<u32>)>,
    pub version: u64,
}

impl SeatsBook {
    /// `list`: every seat, by key.
    pub fn list(&self) -> Vec<&Value> {
        let mut v: Vec<&Value> = self.by_map_id.iter().map(|(_, s)| s).collect();
        v.sort_by_key(|s| seat_key(s));
        v
    }
    pub fn get(&self, key: u32) -> Option<&Value> {
        self.by_map_id.iter().find(|(k, _)| *k == key).map(|(_, s)| s)
    }
    pub fn power(&self, region: i64) -> Option<u32> {
        self.powers.iter().find(|(r, _)| *r == region).map(|(_, k)| *k)
    }
    fn set_power(&mut self, region: i64, key: Option<u32>) {
        let at = self.powers.iter().position(|(r, _)| *r == region);
        match (at, key) {
            (Some(i), Some(k)) => self.powers[i].1 = k,
            (None, Some(k)) => self.powers.push((region, k)),
            (Some(i), None) => {
                self.powers.remove(i);
            }
            (None, None) => {}
        }
    }
}

/// `deriveTownSeats(locations, { regionNameOf, isBase, isHub })`: the Bay's seats and each region's power.
pub fn derive_town_seats(
    locations: &[Value],
    region_name_of: &dyn Fn(i64) -> String,
    is_base: &dyn Fn(&Value) -> bool,
    is_hub: &dyn Fn(u32) -> bool,
) -> SeatsBook {
    let mut book = SeatsBook::default();
    let mut best: Vec<(i64, Value, Option<[f64; 5]>)> = Vec::new();
    for loc in locations {
        if loc.is_null() || !is_base(loc) {
            continue;
        }
        let Some(seat) = seat_of_location(loc, region_name_of, is_hub) else { continue };
        let key = seat_key(&seat);
        if book.get(key).is_some() {
            continue;
        }
        book.by_map_id.push((key, seat.clone()));
        let region = seat_region(&seat);
        let claim = hub_claim(loc, &region_name_of(region));
        match best.iter_mut().find(|(r, _, _)| *r == region) {
            Some(had) => {
                if power_outranks(&seat, claim.as_ref(), &had.1, had.2.as_ref()) {
                    had.1 = seat;
                    had.2 = claim;
                }
            }
            None => best.push((region, seat, claim)),
        }
    }
    best.sort_by_key(|(r, _, _)| *r);
    book.powers = best.iter().map(|(r, s, _)| (*r, seat_key(s))).collect();
    book
}

/// The default region names (`REGION_NAMES[r] ?? ''`).
pub fn default_region_name(r: i64) -> String {
    region_name(r)
}

/// `tamrielSeatsOf({ capitals, cities })`: the seats past the Bay off the world's registry rows
/// (`{ key, name, region, px, py }`), the capitals crown seats and the cities palaces.
pub fn tamriel_seats_of(capitals: &[Value], cities: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for (tier, rows) in [("crown", capitals), ("palace", cities)] {
        for r in rows {
            let name = match r.get("name") {
                None | Some(Value::Null) => String::new(),
                Some(v) => crate::js::value_to_string(v),
            };
            let raw = json!({
                "key": to_uint32(num(r.get("key"))),
                "name": crate::js::trim(&name),
                "region": r.get("region").cloned().unwrap_or(Value::Null),
                "tier": tier,
                "pixel": [r.get("px").cloned().unwrap_or(Value::Null), r.get("py").cloned().unwrap_or(Value::Null)],
            });
            if let Some(seat) = seat_report_of(&raw) {
                let region = seat_region(&seat);
                out.push(sealed(seat, region, false));
            }
        }
    }
    out
}

/// `replaceSeats(book, source, seats)`: the seats `source` laid in before taken out and these laid in (never over a
/// seat already held), each touched region's power read again - a region whose power is the Bay's own kept.
pub fn replace_seats(book: &mut SeatsBook, source: &str, seats: &[Value]) {
    let mut touched: Vec<i64> = Vec::new();
    let touch = |t: &mut Vec<i64>, r: i64| {
        if !t.contains(&r) {
            t.push(r);
        }
    };
    let old = book.extra.iter().find(|(s, _)| s == source).map(|(_, k)| k.clone()).unwrap_or_default();
    for key in old {
        if let Some(s) = book.get(key) {
            touch(&mut touched, seat_region(s));
        }
        book.by_map_id.retain(|(k, _)| *k != key);
    }
    let mut keys = Vec::new();
    for seat in seats {
        let key = seat_key(seat);
        if book.get(key).is_some() {
            continue;
        }
        book.by_map_id.push((key, seat.clone()));
        keys.push(key);
        touch(&mut touched, seat_region(seat));
    }
    match book.extra.iter_mut().find(|(s, _)| s == source) {
        Some(e) => e.1 = keys,
        None => book.extra.push((source.to_string(), keys)),
    }
    let mine: HashSet<u32> = book.extra.iter().flat_map(|(_, k)| k.iter().copied()).collect();
    for region in touched {
        let mut best: Option<&Value> = None;
        for (_, s) in &book.by_map_id {
            if seat_region(s) == region && best.is_none_or(|b| power_outranks(s, None, b, None)) {
                best = Some(s);
            }
        }
        let best = best.map(seat_key);
        if let Some(had) = book.power(region) {
            if !mine.contains(&had) && book.get(had).is_some() {
                continue;
            }
        }
        book.set_power(region, best);
    }
    book.version += 1;
}

/// `seatPixelTest(seats)(x, y)`: whether a seat stands on the map pixel.
pub fn seat_at_pixel(book: &SeatsBook, x: f64, y: f64) -> bool {
    book.by_map_id.iter().any(|(_, s)| s["pixel"][0].as_f64() == Some(x) && s["pixel"][1].as_f64() == Some(y))
}

/// `seatAtMapId(seats, mapId)`.
pub fn seat_at_map_id<'a>(book: &'a SeatsBook, map_id: Option<&Value>) -> Option<&'a Value> {
    let m = map_id.filter(|v| !v.is_null())?;
    let n = num(Some(m));
    if !n.is_finite() {
        return None;
    }
    book.get(to_uint32(n))
}

/// `seatTotals(list)`: how many seats, of each tier, hubs, and by kingdom (or march, free, none).
pub fn seat_totals(list: &[&Value]) -> Value {
    let (mut seats, mut crown, mut palace, mut hubs) = (0, 0, 0, 0);
    let mut kingdoms = Map::new();
    for s in list {
        seats += 1;
        match s["tier"].as_str() {
            Some("crown") => crown += 1,
            Some("palace") => palace += 1,
            _ => {}
        }
        if s["isHub"].as_bool() == Some(true) {
            hubs += 1;
        }
        let r = seat_region(s);
        let k = match s["kingdom"].as_str() {
            Some(k) => k.to_string(),
            None if is_march(r) => "march".into(),
            None if is_free_land(r) => "free".into(),
            None => "none".into(),
        };
        let n = kingdoms.get(&k).and_then(Value::as_u64).unwrap_or(0);
        kingdoms.insert(k, json!(n + 1));
    }
    json!({ "seats": seats, "crown": crown, "palace": palace, "hubs": hubs, "kingdoms": kingdoms })
}
