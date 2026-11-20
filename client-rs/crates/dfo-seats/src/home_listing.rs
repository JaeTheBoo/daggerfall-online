//! Property as data (`src/net/homeListingLaw.js`): which buildings are sold online and at what, as rows of
//! `src/net/homeListings.json`, read by the client's door and the service's claim alike.

use serde_json::Value;

use crate::home::{
    home_building_key_ok, home_layouts_match, home_map_id_ok, home_online_price, home_price_ok, HOME_KEY_MAX,
};
use crate::js::{is_safe_int, to_number};

/// The game's rows as `src/net/homeListings.json` holds them.
pub const HOME_LISTINGS_JSON: &str = include_str!("../../../../src/net/homeListings.json");

/// `homeListingProblems`: a row's problems, as codes; none for a good row.
pub fn home_listing_problems(r: &Value) -> Vec<&'static str> {
    let Some(o) = r.as_object() else { return vec!["not a row"] };
    let mut out = Vec::new();
    let num = |k: &str| o.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    if !home_map_id_ok(num("map")) {
        out.push("map");
    }
    let (has_key, has_cell) = (o.contains_key("key"), o.contains_key("cell"));
    if has_key == has_cell {
        out.push("key-or-cell");
    }
    if has_key && !home_building_key_ok(num("key")) {
        out.push("key");
    }
    let cell_ok = o.get("cell").and_then(Value::as_array).is_some_and(|c| {
        c.len() == 2 && c.iter().all(|v| v.as_f64().is_some_and(|x| is_safe_int(x) && (0.0..8.0).contains(&x)))
    });
    if has_cell && !cell_ok {
        out.push("cell");
    }
    if o.get("sale").is_some_and(|s| s != &Value::Bool(false)) {
        out.push("sale-false");
    }
    if o.contains_key("price") && !home_price_ok(num("price")) {
        out.push("price");
    }
    if !o.contains_key("sale") && !o.contains_key("price") {
        out.push("says nothing");
    }
    out
}
/// `homeListingsOf`: the rows of a listings' JSON, each checked - a bad row dropped.
pub fn home_listings_of(json: &Value) -> Vec<Value> {
    json.get("listings")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter(|r| home_listing_problems(r).is_empty()).cloned().collect())
        .unwrap_or_default()
}
/// `HOME_LISTINGS`: the game's listings.
pub fn home_listings() -> Vec<Value> {
    home_listings_of(&serde_json::from_str(HOME_LISTINGS_JSON).unwrap_or(Value::Null))
}
/// `homeKeyCell`: a building key's cell `[blockX, blockY]`; block 0,0's record 0 is spelt 1 << 24.
pub fn home_key_cell(k: f64) -> [f64; 2] {
    if k == HOME_KEY_MAX {
        return [0.0, 0.0];
    }
    let k = dfo_items::js::to_int32(k);
    [(k >> 16) as f64, ((k >> 8) & 0xff) as f64]
}
fn cell_of(r: &Value) -> Option<[f64; 2]> {
    let c = r.get("cell")?.as_array()?;
    Some([c.first()?.as_f64()?, c.get(1)?.as_f64()?])
}
/// `homeListingOf`: the row for a building of a town - its own row first (read only in Daggerfall's own layout), else
/// its cell's.
pub fn home_listing_of<'a>(map_id: f64, key: f64, rows: &'a [Value], layout: &Value) -> Option<&'a Value> {
    if rows.is_empty() || !home_building_key_ok(key) {
        return None;
    }
    let map = dfo_items::js::to_uint32(map_id) as f64;
    let [bx, by] = home_key_cell(key);
    let own =
        || rows.iter().find(|r| to_number(r.get("map")) == map && r.get("key").and_then(Value::as_f64) == Some(key));
    let by_key = if home_layouts_match(layout, &Value::Null) { own() } else { None };
    by_key.or_else(|| rows.iter().find(|r| to_number(r.get("map")) == map && cell_of(r) == Some([bx, by])))
}
/// `homeListedOff`: a building off the market by its row.
pub fn home_listed_off(map_id: f64, key: f64, rows: &[Value], layout: &Value) -> bool {
    home_listing_of(map_id, key, rows, layout).is_some_and(|r| r.get("sale") == Some(&Value::Bool(false)))
}
/// `homeGroundPrice`: the price a home's ground is held to - the law's for that ground where a row sets the price and
/// the price paid covers it, else the price paid.
pub fn home_ground_price(
    map_id: f64,
    key: f64,
    price: f64,
    ground: f64,
    town_blocks: f64,
    rows: &[Value],
    layout: &Value,
) -> f64 {
    let set = home_listing_of(map_id, key, rows, layout).and_then(|r| r.get("price")).is_some_and(|p| !p.is_null());
    if !set {
        return price;
    }
    let law = home_online_price(ground, town_blocks);
    if law <= price {
        law
    } else {
        price
    }
}
/// `homeListedPrice`: its row's price where it sets one, else `law_price`.
pub fn home_listed_price(map_id: f64, key: f64, law_price: f64, rows: &[Value], layout: &Value) -> f64 {
    home_listing_of(map_id, key, rows, layout).and_then(|r| r.get("price")).and_then(Value::as_f64).unwrap_or(law_price)
}
/// A town's grid as the atlas knows it: Some(None) a place with no exterior, Some(Some((w, h))) its grid, None a town
/// not known here.
pub type TownGrid = Option<Option<(f64, f64)>>;
/// `homeListingsUnplaced`: the rows that name nothing, with why (`no such town`, `no such cell`).
pub fn home_listings_unplaced(rows: &[Value], bundle_of: impl Fn(f64) -> TownGrid) -> Vec<(Value, &'static str)> {
    let mut out = Vec::new();
    for r in rows {
        let [bx, by] = cell_of(r).unwrap_or_else(|| home_key_cell(to_number(r.get("key"))));
        match bundle_of(to_number(r.get("map"))) {
            None => {}
            Some(None) => out.push((r.clone(), "no such town")),
            Some(Some((w, h))) if bx >= w || by >= h => out.push((r.clone(), "no such cell")),
            Some(Some(_)) => {}
        }
    }
    out
}
