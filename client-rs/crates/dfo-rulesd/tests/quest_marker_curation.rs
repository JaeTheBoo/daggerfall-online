//! src/systems/quest/markerCuration.js held to the JS (`conformance/rulesd/quest_marker_curation.mjs`).

mod common;
mod quest_kit;

use dfo_quest::resource::{Marker, ResourceKind, Site};
use dfo_quest::Symbol;
use dfo_rulesd::systems::quest::marker_curation::*;
use serde_json::{json, Map, Value};

use common::{f, num};

const UNIT: f64 = 0.025;

fn block(v: &Value) -> ServedBlock {
    ServedBlock {
        name: v["name"].as_str().map(str::to_string),
        served_name: v["servedName"].as_str().map(str::to_string),
        from_world_data: v["fromWorldData"].as_bool().unwrap_or(false),
    }
}

fn carries(c: &Value) -> impl Fn(&str, &str) -> bool + '_ {
    move |pack, file| c["packs"].as_array().unwrap().iter().any(|p| p[0] == pack && p[1] == file)
}

fn at3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn marker(m: &Value) -> Marker {
    let at = at3(&m["at"]);
    let pos = [at[0] * UNIT, -at[1] * UNIT, at[2] * UNIT];
    let mut raw = Map::new();
    raw.insert("markerType".into(), m["markerType"].clone());
    raw.insert("flatPosition".into(), json!({ "x": num(pos[0]), "y": num(pos[1]), "z": num(pos[2]) }));
    Marker { pos, raw: Some(Box::new(raw)), ..Marker::default() }
}

fn read(m: &Marker) -> Value {
    let raw = m.raw.as_ref().unwrap();
    json!([
        { "x": num(m.pos[0]), "y": num(m.pos[1]), "z": num(m.pos[2]) },
        raw.get("curatedFrom").cloned().unwrap_or(Value::Null)
    ])
}

#[test]
fn marker_curation_matches_js() {
    common::check("quest_marker_curation.json", 500, |name, args| {
        let c = &args[0];
        match name {
            "curatedMarkerSpot" => {
                let at = at3(&c["at"]).map(|v| v as i64);
                let texture = Some(f(&c["texture"]) as i32);
                json!(curated_marker_spot(&block(&c["block"]), f(&c["record"]) as i32, texture, at, &carries(c)))
            }
            "curateSiteMarkers" => {
                let sd = &args[1];
                let list = |k: &str| -> Vec<Marker> { sd[k].as_array().unwrap().iter().map(marker).collect() };
                let mut site = Site {
                    spawn_markers: list("spawns"),
                    item_markers: list("items"),
                    selected: if sd["selected"].is_null() { Marker::default() } else { marker(&sd["selected"]) },
                    ..Site::default()
                };
                let moved = curate_site_markers(&mut site, &block(&c["block"]), f(&c["record"]) as i32, &carries(c));
                json!({
                    "moved": moved,
                    "spawns": site.spawn_markers.iter().map(read).collect::<Vec<_>>(),
                    "items": site.item_markers.iter().map(read).collect::<Vec<_>>(),
                    "selected": if sd["selected"].is_null() { Value::Null } else { read(&site.selected) },
                })
            }
            "mendedFoeSpot" => {
                let mut q = quest_kit::parse("40C00Y00").unwrap();
                q.uid = 30;
                for i in 0..q.resources.len() {
                    let pname = q.resources[i].symbol.name.clone();
                    let Some(p) = c["places"].get(&pname).cloned() else { continue };
                    let mut mk = |m: &Value| {
                        q.marker_lists.push(
                            m["targets"].as_array().unwrap().iter().map(|t| Symbol::new(t.as_str().unwrap())).collect(),
                        );
                        let mut raw = Map::new();
                        if !m["from"].is_null() {
                            let fr = at3(&m["from"]);
                            raw.insert("curatedFrom".into(), json!({ "x": fr[0], "y": fr[1], "z": fr[2] }));
                        }
                        Marker {
                            targets: Some(q.marker_lists.len() - 1),
                            pos: at3(&m["pos"]),
                            raw: Some(Box::new(raw)),
                            ..Marker::default()
                        }
                    };
                    let selected = mk(&p["selected"]);
                    let spawn_markers = p["spawns"].as_array().unwrap().iter().map(&mut mk).collect();
                    if let ResourceKind::Place(pl) = &mut q.resources[i].kind {
                        pl.site = Some(Site { selected, spawn_markers, ..Site::default() });
                    }
                }
                if f(&c["uid"]) as u64 != q.uid {
                    return Value::Null;
                }
                match mended_foe_spot(&q, c["who"].as_str().unwrap()) {
                    Some((a, b)) => json!([a.map(num), b.map(num)]),
                    None => Value::Null,
                }
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
