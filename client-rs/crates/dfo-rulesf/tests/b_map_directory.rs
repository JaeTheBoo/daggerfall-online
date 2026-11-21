//! src/systems/map/mapDirectory.js against the JS: conformance/fixtures/rulesf/b_map_directory.json.

mod common;

use std::collections::HashMap;

use common::f;
use dfo_assets::maps::{MapTableEntry, Region};
use dfo_rulesf::systems::map::map_directory::{self as md, MapSummary};
use serde_json::{json, Value};

fn summary(s: &MapSummary) -> Value {
    json!({"id": s.id, "mapID": s.map_id, "regionIndex": s.region_index, "mapIndex": s.map_index,
        "locationType": s.location_type, "dungeonType": s.dungeon_type, "discovered": s.discovered})
}

fn regions(v: &Value) -> Vec<Option<Region>> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            r.as_object().map(|o| Region {
                name: o["name"].as_str().unwrap().into(),
                location_count: o["locationCount"].as_u64().unwrap() as u32,
                map_names: Vec::new(),
                map_table: o["mapTable"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| MapTableEntry {
                        map_id: t["mapId"].as_i64().unwrap() as i32,
                        longitude: 0,
                        location_type: t["locationType"].as_u64().unwrap() as u32,
                        discovered: t["discovered"] == json!(true),
                        latitude: 0,
                        dungeon_type: t["dungeonType"].as_u64().unwrap() as u8,
                        key: 0,
                        location_id: 0,
                    })
                    .collect(),
            })
        })
        .collect()
}

#[test]
fn map_directory_matches_js() {
    let mut dict: HashMap<i32, MapSummary> = HashMap::new();
    let mut order: Vec<i32> = Vec::new();
    common::check("b_map_directory.json", 400, |name, a| match name {
        "dict" => {
            let rs = regions(&a[0]);
            dict = md::build_map_dict(rs.len(), |i| rs[i].as_ref());
            // the JS answers in insertion order: the walk's order, first of each id
            order.clear();
            for (ri, r) in rs.iter().enumerate() {
                if let Some(r) = r {
                    for (li, t) in r.map_table.iter().enumerate().take(r.location_count as usize) {
                        let id = t.map_id & 0xfffff;
                        if dict[&id].region_index == ri && dict[&id].map_index == li {
                            order.push(id);
                        }
                    }
                }
            }
            json!(order.iter().map(|id| summary(&dict[id])).collect::<Vec<_>>())
        }
        "at" => {
            let (x, y) = (f(&a[0]), f(&a[1]));
            json!([md::location_summary_at(&dict, x, y).map(summary), md::has_location(&dict, x, y)])
        }
        _ => panic!("{name}"),
    });
}
