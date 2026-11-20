//! Where a dungeon's Delve encounters stand, against the JS: conformance/fixtures/wrules/delve.json.

mod common;

use std::collections::HashMap;

use common::{cases, check, f, num};
use dfo_worldrules::delve::{self as d, Block, BlockLayout, Candidate, Floor, Marker, SiteProbe};
use serde_json::{json, Value};

type V3 = [f64; 3];

fn v3(v: &Value) -> V3 {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

fn opt_v3(v: &Value) -> Option<V3> {
    (!v.is_null()).then(|| v3(v))
}

fn v3s(v: &Value) -> Vec<V3> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(v3).collect())
}

fn nums(p: &[f64]) -> Value {
    Value::Array(p.iter().map(|x| num(*x)).collect())
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect()
}

fn block(b: &Value) -> Block {
    let layout = (!b["layout"].is_null()).then(|| {
        let l = &b["layout"];
        BlockLayout {
            castle_block: l["castleBlock"].as_bool().unwrap_or(false),
            water_level: l["waterLevel"].as_f64(),
            markers: l["markers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| Marker {
                    x: f(&m["x"]),
                    y: f(&m["y"]),
                    z: f(&m["z"]),
                    archive: m["archive"].as_f64(),
                    record: f(&m["record"]),
                })
                .collect(),
            start_markers: l["startMarkers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| [f(&m["x"]), f(&m["y"]), f(&m["z"])])
                .collect(),
        }
    });
    Block {
        name: b["name"].as_str().unwrap().to_string(),
        origin_x: f(&b["originX"]),
        origin_z: f(&b["originZ"]),
        is_starting_block: b["isStartingBlock"].as_bool().unwrap(),
        layout,
    }
}

/// The fixture's collider, the same function of the point as the JS's. `tight` refuses every 4 m room.
struct Probe {
    tight: bool,
}
impl SiteProbe for Probe {
    fn floor(&self, p: V3) -> Option<Floor> {
        let kx = (p[0] / 20.0).floor();
        let kz = (p[2] / 20.0).floor();
        if (kx * 3.0 + kz * 5.0).abs() % 7.0 == 0.0 {
            return None;
        }
        Some(Floor {
            y: (p[1] / 6.0).floor() * 6.0 + 0.1 * ((p[0] / 10.0).floor().abs() % 2.0),
            ny: if (kx + kz).abs() % 13.0 == 5.0 { 0.5 } else { 1.0 },
        })
    }
    fn room(&self, p: V3, r: f64) -> Option<Vec<f64>> {
        if self.tight && r > 3.5 {
            return None;
        }
        if ((p[0] / 3.0).floor() + (p[2] / 3.0).floor()).abs() % 6.0 == 0.0 {
            return None;
        }
        Some(
            (0..8)
                .map(|k| {
                    let v = 4.0 + (((p[0] * 7.0 + p[2] * 3.0).floor() + f64::from(k) * 5.0).abs() % 17.0);
                    if v > 18.0 {
                        f64::INFINITY
                    } else {
                        v
                    }
                })
                .collect(),
        )
    }
}

fn cand(c: &Candidate) -> Value {
    json!({ "pos": nums(&c.pos), "block": c.block, "start": c.start, "water": num(c.water) })
}

fn ends(c: &[Candidate]) -> Value {
    json!({ "n": c.len(), "first": c.first().map_or(Value::Null, cand), "last": c.last().map_or(Value::Null, cand) })
}

fn site_value(s: &d::Site) -> Value {
    json!({
        "i": s.i, "kind": s.kind, "x": num(s.x), "y": num(s.y), "z": num(s.z), "r": num(s.r), "tier": s.tier,
        "vault": nums(&s.vault)
    })
}

#[test]
fn delve_matches_js() {
    let all = cases("delve.json");
    let layouts: HashMap<String, Vec<Block>> = all[0][2]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().map(block).collect()))
        .collect();
    let lay = |v: &Value| layouts.get(v.as_str().unwrap()).map_or(&[][..], |b| b.as_slice());
    let probe = Probe { tight: false };
    let landed = |k: &str| {
        d::land_delve_sites(&d::site_candidates(&layouts[k], 4.0), &probe, &d::Marks::default(), &d::dsite(), "regular")
    };
    let valid: HashMap<&str, Vec<Candidate>> =
        [("five", landed("five")), ("far", landed("far")), ("empty", Vec::new())].into_iter().collect();
    check("delve.json", 1500, |name, a| match name {
        "layouts" => all[0][2].clone(),
        "boxMeetsDisc" => {
            json!(d::box_meets_disc(&d::WorldBox { min: v3(&a[0]), max: v3(&a[1]) }, v3(&a[2]), f(&a[3])))
        }
        "delveSiteCount" => num(d::delve_site_count(lay(&a[0]))),
        "siteCandidates" => {
            let c = d::site_candidates(lay(&a[0]), f(&a[1]));
            if a[0] == "one" && f(&a[1]) == 4.0 {
                Value::Array(c.iter().map(cand).collect())
            } else {
                ends(&c)
            }
        }
        "landDelveSites" => {
            let big = a[3] == "big";
            let law = if big { d::dsite() } else { d::dsite_small() };
            let m = &a[1];
            let (doors, enemies, items, fires) = if m == "some" {
                (
                    vec![[20.0, 0.0, 20.0], [80.0, 0.0, 30.0]],
                    vec![[40.0, 0.0, 40.0], [42.0, 8.0, 42.0]],
                    vec![[12.0, 0.0, 12.0]],
                    vec![[60.0, 0.0, 60.0]],
                )
            } else {
                Default::default()
            };
            let marks = d::Marks {
                doors: &doors,
                enemies: &enemies,
                items: &items,
                fires: &fires,
                start: (m == "some").then_some([25.6, 0.0, 25.6]),
            };
            let got = d::land_delve_sites(
                &d::site_candidates(lay(&a[0]), law.grid_m),
                &probe,
                &marks,
                &law,
                a[2].as_str().unwrap(),
            );
            let rows: Vec<Value> = got.iter().map(|c| json!([nums(&c.pos), c.block, nums(&c.walls)])).collect();
            if big {
                Value::Array(rows)
            } else {
                let some: Vec<Value> = rows.iter().step_by(7).cloned().collect();
                json!({ "n": rows.len(), "some": some })
            }
        }
        "chooseSites" => {
            let list = &valid[a[0].as_str().unwrap()];
            let got = d::choose_sites(list, f(&a[1]), opt_v3(&a[2]), f(&a[3]), &v3s(&a[4]));
            Value::Array(got.iter().map(|c| nums(&c.pos)).collect())
        }
        "siteKinds" => {
            let first: Vec<String> = strs(&a[3]).iter().map(|s| s.to_string()).collect();
            json!(d::site_kinds(f(&a[0]) as usize, f(&a[1]), &strs(&a[2]), &first))
        }
        "tooNearTaken" => json!(d::too_near_taken(v3(&a[0]), &v3s(&a[1]))),
        "delveSitePlan" => {
            let anchors_all = [
                vec![],
                vec![d::Anchor {
                    kind: "vigil".into(),
                    at: [30.123, 0.0, 30.456],
                    r: 4.0,
                    vault: [33.111, 0.0, 30.456],
                }],
                vec![
                    d::Anchor { kind: "litany".into(), at: [70.0, 0.0, 30.0], r: 3.0, vault: [70.0, 0.0, 30.0] },
                    d::Anchor { kind: "hold".into(), at: [25.0, 0.0, 26.0], r: 4.0, vault: [25.0, 0.0, 29.0] },
                ],
                vec![d::Anchor { kind: "nope".into(), at: [70.0, 0.0, 30.0], r: 3.0, vault: [70.0, 0.0, 30.0] }],
            ];
            let kinds = strs(&a[3]);
            let fires = v3s(&a[5]);
            let p = Probe { tight: a[6] == "tight" };
            let plan = d::delve_site_plan(&d::PlanInput {
                blocks: lay(&a[0]),
                probe: &p,
                doors: &[[40.0, 0.0, 10.0]],
                fires: &fires,
                seed: 4242.0,
                tier: a[1].as_str().unwrap(),
                kinds: &kinds,
                none: a[4].as_bool().unwrap(),
                anchors: &anchors_all[a[2].as_u64().unwrap() as usize],
            });
            json!({
                "sites": plan.sites.iter().map(site_value).collect::<Vec<_>>(),
                "candidates": plan.candidates,
                "valid": plan.valid,
                "small": plan.small,
                "anchored": plan.anchored
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
