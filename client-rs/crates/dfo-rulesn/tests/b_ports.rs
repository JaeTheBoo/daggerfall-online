//! Where a port town's places stand, against the JS (conformance/dfo-rulesn/b_ports.mjs).
mod common;

use std::collections::HashSet;

use common::{check, f, num};
use dfo_rulesj::town_yards_law::{TownBlock, TownLayout};
use dfo_rulesn::port_sites::{
    board_port_at, open_sea_of, port_site, port_sites_on, port_town_on_sea, sea_bearing, sea_field, site_to_location,
    town_sea_of, PortNear, PortSite, PortTable, PortTownLoc,
};
use dfo_worldrules::yards::YardGround;
use serde_json::{json, Value};

fn runs(m: &[u8]) -> Value {
    let mut out = vec![json!(m.first().copied().unwrap_or(0))];
    for i in 1..m.len() {
        if m[i] != m[i - 1] {
            out.push(json!(i));
        }
    }
    Value::Array(out)
}

fn town(spec: &Value) -> TownLayout {
    let blocks = spec["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            let mut auto = vec![0u8; if b["short"] == true { 2000 } else { 4096 }];
            for r in b["autos"].as_array().unwrap() {
                let r: Vec<usize> = r.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
                for y in r[1]..r[3].min(64) {
                    for x in r[0]..r[2].min(64) {
                        if let Some(c) = auto.get_mut(y * 64 + x) {
                            *c = 7;
                        }
                    }
                }
            }
            let tiles = b["tiles"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c.as_array().unwrap().iter().map(|t| t.as_u64().unwrap() as u32).collect())
                .collect();
            TownBlock {
                x: b["x"].as_u64().unwrap() as usize,
                y: b["y"].as_u64().unwrap() as usize,
                name: None,
                auto_map: Some(auto),
                tiles: Some(tiles),
            }
        })
        .collect();
    TownLayout {
        width: spec["width"].as_u64().unwrap() as usize,
        height: spec["height"].as_u64().unwrap() as usize,
        blocks,
    }
}

fn bearing(v: &Value) -> Option<[i64; 2]> {
    v.as_array().map(|a| [a[0].as_i64().unwrap(), a[1].as_i64().unwrap()])
}

fn ground(s: &Value) -> YardGround {
    let (w, h) = (s["width"].as_u64().unwrap() as usize, s["height"].as_u64().unwrap() as usize);
    let layer = |k: &str| {
        let mut v = vec![0u8; w * h];
        for r in s[k].as_array().unwrap() {
            let r: Vec<usize> = r.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            for y in r[1]..r[3].min(h) {
                for x in r[0]..r[2].min(w) {
                    v[y * w + x] = 1;
                }
            }
        }
        v
    };
    YardGround { width: w, height: h, blocked: layer("blocked"), road: layer("road"), ..Default::default() }
}

fn site_out(s: &Option<PortSite>) -> Value {
    s.as_ref().map_or(Value::Null, |p| {
        let t = &p.site;
        json!([t.kind, t.turn, num(t.yaw), num(t.x), num(t.z), t.gx, t.gy, t.nx, t.nz, num(p.score)])
    })
}

fn pair(v: &Value) -> Option<[f64; 2]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1])])
}

fn sea_set(v: &Value) -> HashSet<(i64, i64)> {
    v.as_array().unwrap().iter().map(|p| (p[0].as_i64().unwrap(), p[1].as_i64().unwrap())).collect()
}

#[test]
fn ports_match_js() {
    check("b_ports.json", 1100, |name, a| match name {
        "townSeaOf" => {
            let s = town_sea_of(&town(&a[0]), bearing(&a[1]));
            json!([s.width, s.height, s.cells, runs(&s.sea)])
        }
        "seaField" | "portSites" => {
            let sea = town_sea_of(&town(&a[0]), bearing(&a[1]));
            let (w, h) = (a[2].as_u64().unwrap() as usize, a[3].as_u64().unwrap() as usize);
            let field = sea_field(w, h, (a[4] == true).then_some(&sea), bearing(&a[5]));
            if name == "seaField" {
                let at: Vec<Value> =
                    a[6].as_array().unwrap().iter().map(|p| num(field.at(f(&p[0]), f(&p[1])))).collect();
                return json!([field.kind(), at]);
            }
            let kind = a[7].as_str().unwrap();
            let near = a[9].as_object().map(|n| PortNear {
                shipyard: n.get("shipyard").and_then(pair),
                lighthouse: n.get("lighthouse").and_then(pair),
            });
            let at = near.and_then(|n| if kind == "shipyard" { n.shipyard } else { n.lighthouse });
            let at = if kind == "stable" { None } else { at };
            let one = port_site(&ground(&a[6]), kind, &field, pair(&a[8]), at);
            let mut g = ground(&a[6]);
            let sites = port_sites_on(&mut g, &field, near.as_ref());
            let (lx, lz) = (f(&a[10]), f(&a[11]));
            json!([
                site_out(&one),
                sites.iter().map(|s| site_out(&Some(s.clone()))).collect::<Vec<_>>(),
                sites
                    .iter()
                    .map(|s| site_to_location(&s.site, lx, lz).iter().map(|&v| num(v)).collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
            ])
        }
        "seaBearing" => {
            let set = sea_set(&a[2]);
            let b = sea_bearing(f(&a[0]), f(&a[1]), |x, y| set.contains(&(x as i64, y as i64)));
            json!(b)
        }
        "portTownOnSea" => {
            let set = sea_set(&a[3]);
            let table = a[0].as_object().map(|t| PortTable {
                map_id: f(&t["mapId"]),
                longitude: f(&t["longitude"]),
                latitude: f(&t["latitude"]),
            });
            let loc = PortTownLoc { table, port_town_and_unknown: a[1].as_f64() };
            let ports: Vec<f64> = a[2].as_array().unwrap().iter().map(f).collect();
            json!(port_town_on_sea(&loc, |id| ports.contains(&id), |x, y| set.contains(&(x as i64, y as i64))))
        }
        "openSeaOf" => {
            let (w, h) = (a[0].as_u64().unwrap() as usize, a[1].as_u64().unwrap() as usize);
            let wet: Vec<u64> = a[2].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
            runs(&open_sea_of(|x, y| wet[y * w + x] == 1, w, h))
        }
        "boardPortAt" => {
            let ports: Vec<[f64; 2]> = a[0].as_array().unwrap().iter().filter_map(pair).collect();
            json!(board_port_at(&ports, f(&a[1]), f(&a[2])))
        }
        _ => panic!("{name}"),
    });
}
