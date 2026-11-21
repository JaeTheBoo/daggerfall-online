//! src/systems/town/townEcon.js createTownEcon against the JS (conformance/dfo-rulesm/d_town.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesm::town_econ::{band_of, exchange_of, prosperity_of, shop_factor, TownEconHost, TownRow};

struct Host<'a> {
    online: bool,
    towns: &'a serde_json::Map<String, Value>,
    regional: &'a Value,
    now: f64,
}

impl Host<'_> {
    fn town(&self, id: u32) -> Option<&Value> {
        self.towns.get(&id.to_string())
    }
    /// The first town at a pixel, in the JS object's key order (integer keys ascending).
    fn by_px(&self, px: f64, py: f64) -> Option<&Value> {
        let mut ids: Vec<u64> = self.towns.keys().map(|k| k.parse().unwrap()).collect();
        ids.sort_unstable();
        ids.into_iter().map(|i| &self.towns[&i.to_string()]).find(|t| f(&t["px"]) == px && f(&t["py"]) == py)
    }
}

fn or0(v: Option<&Value>) -> f64 {
    v.filter(|v| !v.is_null()).map_or(0.0, f)
}

impl TownEconHost for Host<'_> {
    fn online(&self) -> bool {
        self.online
    }
    fn town_of(&self, id: u32) -> Option<TownRow> {
        self.town(id).map(|t| TownRow {
            name: t["name"].as_str().unwrap().into(),
            px: f(&t["px"]),
            py: f(&t["py"]),
            region: f(&t["region"]),
            kind: f(&t["type"]),
        })
    }
    fn seat_at(&self, id: u32) -> Value {
        self.town(id).map_or(Value::Null, |t| t["seat"].clone())
    }
    fn raided_at(&self, px: f64, py: f64) -> bool {
        self.by_px(px, py).is_some_and(|t| t["raided"] == Value::Bool(true))
    }
    fn players(&self, id: u32) -> f64 {
        or0(self.town(id).and_then(|t| t.get("players")))
    }
    fn lanes_at(&self, px: f64, py: f64) -> f64 {
        or0(self.by_px(px, py).and_then(|t| t.get("lanes")))
    }
    fn regional(&self, region: f64) -> f64 {
        or0(self.regional.get((region as i64).to_string()))
    }
    fn now_ms(&self) -> f64 {
        self.now
    }
}

/// `Number(mapId)` where `mapId != null`.
fn map_id(v: &Value) -> Option<f64> {
    match v {
        Value::Null => None,
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        v => Some(f(v)),
    }
}

fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

/// Each answer row is `[query, prosperity, band, exchange, mode, seatFactor, shopFactor]`: the Rust recomputes every
/// row from its query, mode and seat factor (the fixture's own first, fifth and sixth columns).
#[test]
fn d_town() {
    let all = common::cases("d_town.json");
    let mut k = 0;
    check("d_town.json", 100, |name, args| {
        assert_eq!(name, "townEcon");
        let host = Host {
            online: args[0].as_bool().unwrap(),
            towns: args[1].as_object().unwrap(),
            regional: &args[2],
            now: f(&args[3]),
        };
        let rows = all[k][2].as_array().unwrap().clone();
        k += 1;
        Value::Array(
            rows.iter()
                .map(|row| {
                    let q = map_id(&row[0]);
                    let mode = row[4].as_str().unwrap();
                    json!([
                        row[0],
                        opt(prosperity_of(&host, q)),
                        band_of(&host, q),
                        exchange_of(&host, q).map(|(ask, pay)| json!({ "ask": num(ask), "pay": num(pay) })),
                        mode,
                        row[5],
                        num(shop_factor(&host, q, mode, f(&row[5]))),
                    ])
                })
                .collect(),
        )
    });
}
