//! src/world/capitalCarriages.js and src/scenes/mapPlacesHost.js tvPlaceSummary and carriageTown against the JS
//! (conformance/dfo-ruleso/c_places.mjs).
mod common;

use std::cell::RefCell;
use std::collections::HashSet;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_ruleso::capital_carriages::{
    capital_carriage_slices, capital_gate_points, is_carriage_town, CapitalGates, CarriageTown, Dims, BLOCK_M,
};
use dfo_ruleso::map_places::{
    spawned_hall_map_id, tv_place_summary, BayRow, CarriageTowns, Loc, MapPlacesHost, ProvinceRow, SummaryOf,
};

fn cap_of(v: &Value) -> CapitalGates {
    let d = &v["dims"];
    CapitalGates {
        gates: v["gates"].as_array().unwrap().iter().map(|g| g.as_str().unwrap().to_string()).collect(),
        gate_at: v["gateAt"].as_object().unwrap().iter().map(|(k, g)| (k.clone(), [f(&g[0]), f(&g[1])])).collect(),
        anchor: [f(&v["anchor"][0]), f(&v["anchor"][1])],
        dims: Dims { w: f(&d["w"]), h: f(&d["h"]), mx: f(&d["mx"]), my: f(&d["my"]) },
        rim_tiles: v["rimTiles"].as_f64(),
    }
}
fn names(v: &Value) -> Vec<Option<String>> {
    v.as_array().unwrap().iter().map(|n| n.as_str().map(str::to_string)).collect()
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

struct Host<'a> {
    w: &'a Value,
    found: &'a HashSet<u64>,
}
impl Host<'_> {
    fn list(&self, k: &str) -> &Vec<Value> {
        self.w[k].as_array().unwrap()
    }
    fn at<'b>(&'b self, k: &str, px: f64, py: f64, xk: &str, yk: &str) -> Option<&'b Value> {
        self.list(k).iter().find(|x| f(&x[xk]) == px && f(&x[yk]) == py)
    }
}
impl MapPlacesHost for Host<'_> {
    fn ether(&self, _: f64, _: f64) -> Option<Option<dfo_ruleso::map_places::PlaceSummary>> {
        None
    }
    fn hall(&self, px: f64, py: f64) -> Option<(String, f64)> {
        self.at("halls", px, py, "x", "y").map(|h| (h["name"].as_str().unwrap().into(), f(&h["regionIndex"])))
    }
    fn location_at(&self, px: f64, py: f64) -> Option<Loc> {
        // the index keeps the last place written on a pixel (a Map built in order)
        let l = self.list("locs").iter().rev().find(|x| f(&x["px"]) == px && f(&x["py"]) == py)?;
        Some(Loc {
            name: l["name"].as_str().unwrap().into(),
            map_id: opt(&l["mapId"]),
            region_index: f(&l["regionIndex"]),
            location_index: f(&l["locationIndex"]),
            location_type: if l["mapId"].is_null() { None } else { opt(&l["type"]) },
            capital: l["capital"]
                .as_object()
                .map(|c| (c["k"].as_u64().unwrap() as usize, opt(c.get("s").unwrap_or(&Value::Null)))),
            block_names: names(&l["blocks"]),
        })
    }
    fn province_row(&self, px: f64, py: f64) -> Option<ProvinceRow> {
        self.at("rows", px, py, "px", "py").map(|r| ProvinceRow {
            name: r["name"].as_str().unwrap().into(),
            map_id: f(&r["mapId"]),
            region: f(&r["region"]),
            location: opt(&r["location"]).unwrap_or(f64::NAN),
            kind: opt(&r["type"]),
        })
    }
    fn bay_row(&self, px: f64, py: f64) -> Option<BayRow> {
        self.list("bay").iter().rev().find(|x| f(&x["px"]) == px && f(&x["py"]) == py).map(|b| BayRow {
            id: f(&b["id"]),
            map_id: f(&b["mapID"]),
            region_index: f(&b["regionIndex"]),
            map_index: f(&b["mapIndex"]),
            discovered: b["discovered"] == json!(true),
        })
    }
    fn place_pixel(&self, map_id: f64) -> Option<(f64, f64)> {
        self.list("places").iter().find(|p| f(&p["mapId"]) == map_id).map(|p| (f(&p["px"]), f(&p["py"])))
    }
    fn discovered_key(&self, key: f64) -> bool {
        self.found.contains(&(key as u64))
    }
}

#[test]
fn places() {
    let caps: RefCell<Vec<CapitalGates>> = RefCell::new(Vec::new());
    let found: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
    check("c_places.json", 130, |name, a| match name {
        "BLOCK_M" => num(BLOCK_M),
        "capital" => {
            let cap = cap_of(&a[0]);
            let real = a[1] == json!(true);
            if real {
                caps.borrow_mut().push(cap.clone());
            }
            let points: Vec<Value> = capital_gate_points(&cap)
                .iter()
                .map(|g| json!({"side": g.side, "at": [num(g.at[0]), num(g.at[1])], "out": [num(g.out[0]), num(g.out[1])]}))
                .collect();
            let slices: Vec<Value> = capital_carriage_slices(&cap).into_iter().map(num).collect();
            let town = real.then(|| {
                let n = (cap.dims.w * cap.dims.h) as usize;
                let s: Vec<bool> =
                    (0..n).map(|s| is_carriage_town(CarriageTown::Capital(&cap, Some(s as f64)))).collect();
                json!({"slices": s, "own": is_carriage_town(CarriageTown::Capital(&cap, None))})
            });
            json!({"points": points, "slices": slices, "town": town})
        }
        "blocks" => json!(is_carriage_town(CarriageTown::Blocks(&names(&a[0])))),
        "hallId" => num(spawned_hall_map_id(f(&a[0]), f(&a[1]))),
        "mapPlaces" => {
            for id in a[1].as_array().unwrap() {
                found.borrow_mut().insert(dfo_rulesc::systems::discovery::discovery_key_of(f(id)) as u64);
            }
            let found = found.borrow();
            let h = Host { w: &a[0], found: &found };
            let mut asks = Vec::new();
            let pix = |k: &str, x: &str, y: &str| -> Vec<(f64, f64)> {
                a[0][k].as_array().unwrap().iter().map(|p| (f(&p[x]), f(&p[y]))).collect()
            };
            let mut pixels = pix("locs", "px", "py");
            pixels.extend(pix("rows", "px", "py"));
            pixels.extend(pix("halls", "x", "y"));
            pixels.extend(pix("bay", "px", "py"));
            pixels.extend([(5.0, 5.0), (-3.0, 900.0)]);
            for (px, py) in pixels {
                for named in [false, true] {
                    let s = tv_place_summary(&h, px, py, named).map_or(Value::Null, |s| {
                        json!({"px": num(s.px), "py": num(s.py), "name": s.name, "mapId": num(s.map_id),
                            "regionIndex": num(s.region_index), "locationIndex": num(s.location_index),
                            "locationType": s.location_type.map_or(Value::Null, num), "pending": s.of == SummaryOf::Pending})
                    });
                    asks.push(json!([num(px), num(py), named, s]));
                }
            }
            let mut towns = CarriageTowns::default();
            let mut ids: Vec<f64> =
                a[0]["locs"].as_array().unwrap().iter().map(|l| opt(&l["mapId"]).unwrap_or(0.0)).collect();
            ids.extend(a[0]["places"].as_array().unwrap().iter().map(|p| f(&p["mapId"])));
            ids.extend([spawned_hall_map_id(3.0, 4.0), f64::NAN, 2_147_483_647.0, 1234.0]);
            let mut carts = Vec::new();
            for id in ids {
                for (loaded, gen) in [(true, 0.0), (false, 0.0), (true, 1.0), (true, 1.0)] {
                    let on = towns.carriage_town(&h, &caps.borrow(), loaded, gen, id);
                    carts.push(json!([num(id), loaded, num(gen), on]));
                }
            }
            json!({"asks": asks, "carts": carts})
        }
        other => panic!("no case {other}"),
    });
}
