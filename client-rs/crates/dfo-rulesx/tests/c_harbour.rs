//! The port towns near the player against the JS (conformance/dfo-rulesx/c_harbour.mjs): the fixture's world tables
//! answer the lookups, as its stubs do there.
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesx::harbour_near::{ArenaPort, BaySummary, HarbourLookups, HarbourNear, IslePort, TownId, WorldPlace};

struct World<'a>(&'a Value);

fn key(x: impl std::fmt::Display, y: impl std::fmt::Display) -> String {
    format!("{x},{y}")
}
fn name(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}

impl World<'_> {
    fn at(&self, table: &str, k: &str) -> Option<&Value> {
        self.0[table].get(k).filter(|v| !v.is_null())
    }
    fn loc(&self, table: &str, k: &str) -> Option<Value> {
        self.at(table, k).cloned()
    }
}

impl HarbourLookups<Value> for World<'_> {
    fn ether_sea(&self) -> bool {
        self.0["etherSea"] == true
    }
    fn ether_port_near(&self, x: i64, y: i64) -> Option<IslePort> {
        self.at("etherNear", &key(x, y)).map(|i| IslePort {
            px: f(&i["px"]) as i64,
            py: f(&i["py"]) as i64,
            key: i["key"].as_str().unwrap().into(),
            name: name(&i["name"]),
        })
    }
    fn ether_place_at(&self, px: i64, py: i64) -> Option<Value> {
        self.loc("etherPlaces", &key(px, py))
    }
    fn arena_port_near(&self, x: i64, y: i64) -> Option<ArenaPort> {
        self.at("arenaNear", &key(x, y)).map(|a| ArenaPort {
            bx: f(&a["bx"]) as i64,
            by: f(&a["by"]) as i64,
            name: name(&a["name"]),
        })
    }
    fn capital_location_at(&self, bx: i64, by: i64) -> Option<Value> {
        self.loc("capitals", &key(bx, by))
    }
    fn arena_location_at(&self, bx: i64, by: i64) -> Option<Value> {
        self.loc("arenaLocs", &key(bx, by))
    }
    fn has_exterior(&self, loc: &Value) -> bool {
        loc["ext"] == true
    }
    fn map_table(&self, loc: &Value) -> (Option<f64>, f64, f64) {
        ((!loc["mapId"].is_null()).then(|| f(&loc["mapId"])), f(&loc["lon"]), f(&loc["lat"]))
    }
    fn is_port_town(&self, x: i64, y: i64) -> bool {
        let k = key(x, y);
        self.0["portTowns"].as_array().unwrap().iter().any(|p| p.as_str() == Some(k.as_str()))
    }
    fn summary_at(&self, x: i64, y: i64) -> Option<BaySummary> {
        self.at("summaries", &key(x, y)).map(|s| BaySummary {
            id: f(&s["id"]),
            region_index: f(&s["regionIndex"]),
            location_index: (!s["locationIndex"].is_null()).then(|| f(&s["locationIndex"])),
            map_index: f(&s["mapIndex"]),
        })
    }
    fn location(&self, region: f64, index: f64) -> Option<Value> {
        self.loc("locations", &key(region, index))
    }
    fn map_name(&self, region: f64, map_index: f64) -> Option<String> {
        name(&self.0["mapNames"][region.to_string()][map_index.to_string()])
    }
    fn world_place_at(&self, x: i64, y: i64) -> Option<WorldPlace> {
        self.at("worldPlaces", &key(x, y)).map(|p| WorldPlace {
            map_id: f(&p["mapId"]),
            px: f(&p["px"]),
            py: f(&p["py"]),
            name: name(&p["name"]),
        })
    }
    fn location_at(&self, x: i64, y: i64) -> Option<Value> {
        self.loc("locationIndex", &key(x, y))
    }
}

#[test]
fn harbour_towns_match_the_js() {
    check("c_harbour.json", 120, |name, a| match name {
        "harbourTowns" => {
            let (x, y) = (f(&a[0]) as i64, f(&a[1]) as i64);
            let w = World(&a[2]);
            let mut near = HarbourNear::default();
            let first = near.towns(x, y, &w).len();
            let towns = near.towns(x, y, &w);
            assert_eq!(first, towns.len(), "the held list changed");
            Value::Array(
                towns
                    .iter()
                    .map(|t| {
                        json!({
                            "id": match &t.id { TownId::Num(n) => num(*n), TownId::Text(s) => json!(s) },
                            "loc": t.loc["tag"],
                            "x": t.x,
                            "y": t.y,
                            "name": t.name,
                            "reach": t.reach,
                        })
                    })
                    .collect(),
            )
        }
        _ => panic!("unknown case {name}"),
    });
}
