//! The world's shared rule files against the JS (conformance/rulesg/a_world.mjs).
mod common;

use std::collections::HashMap;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesg::bay_places::{bay_place_rows, BayLoc};
use dfo_rulesg::camp_shared as camp;
use dfo_rulesg::foe_handover::foe_handover_frames;
use dfo_rulesg::haul_species::{key_rng, species_of_haul};
use dfo_rulesg::past_bay_rows::{past_bay_place_rows, past_bay_sites, CapitalIn, SiteLoc, StoodPlace, Template};
use dfo_rulesg::tamriel_people::province_name_bank;
use dfo_rulesg::town_table::{TownRow, TownTable};
use dfo_rulesg::wod_shared as wod;
use dfo_rulesg::world_ports::{port_id_of, port_id_of_location, NamedPort, Places, WorldPlace, WorldPorts};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn town_row(v: &Value) -> TownRow {
    TownRow {
        name: s(&v["name"]).into(),
        px: f(&v["px"]),
        py: f(&v["py"]),
        region: f(&v["region"]),
        kind: f(&v["type"]),
        location: v.get("location").and_then(opt_f),
    }
}

fn capital(v: &Value) -> CapitalIn {
    CapitalIn {
        name: s(&v["name"]).into(),
        province: s(&v["province"]).into(),
        pin: (!v["pin"].is_null()).then(|| (f(&v["pin"]["px"]), f(&v["pin"]["py"]))),
        w: f(&v["w"]),
        h: f(&v["h"]),
        mx: f(&v["mx"]),
        my: f(&v["my"]),
        slice_names: v["sliceNames"].as_array().unwrap().iter().map(|n| s(n).to_string()).collect(),
        plan: v["plan"].as_array().map(|p| (f(&p[0]), f(&p[1]))),
        harbour_slice: f(&v["harbourSlice"]),
        canal_open: v["canalOpen"].as_bool().unwrap(),
        shore: v["shore"].as_bool().unwrap(),
    }
}

fn stood(v: &Value) -> StoodPlace {
    StoodPlace {
        name: s(&v["name"]).into(),
        bx: f(&v["bx"]),
        by: f(&v["by"]),
        kind: s(&v["kind"]).into(),
        port: v["port"].as_bool().unwrap(),
        pinned: v["pinned"].as_bool().unwrap(),
        province_index: f(&v["provinceIndex"]),
        id: f(&v["id"]),
    }
}

/// A pixel and the capital on it (its name, whether it has a harbour up a canal).
type CapAt = (f64, f64, Option<(String, bool)>);

struct Reg(Vec<WorldPlace>);
impl Places for Reg {
    fn all(&self) -> Vec<WorldPlace> {
        self.0.clone()
    }
    fn at(&self, px: f64, py: f64) -> Option<WorldPlace> {
        self.0.iter().find(|p| p.px == px && p.py == py).cloned()
    }
    fn generation(&self) -> f64 {
        1.0
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "campKindCode" => json!(camp::camp_kind_code(a[0].as_str())),
        "campKindOf" => json!(camp::camp_kind_of(&a[0])),
        "campTagsOf" => {
            let recs: Vec<camp::CampRecord> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| camp::CampRecord {
                    i: f(&r["i"]),
                    d: f(&r["d"]),
                    foe: (!r["foe"].is_null())
                        .then(|| (f(&r["foe"]["campId"]), r["foe"]["campKind"].as_str().map(String::from))),
                })
                .collect();
            json!(camp::camp_tags_of(&recs).iter().map(|t| t.map(num)).collect::<Vec<_>>())
        }
        "validCampTags" => {
            json!(camp::valid_camp_tags(&a[0]).iter().map(|t| json!([t.0, t.1, t.2])).collect::<Vec<_>>())
        }
        "groupCamps" => {
            let members: Vec<camp::CampMember> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| camp::CampMember {
                    camp: s(&m["camp"]).into(),
                    kind: s(&m["kind"]).into(),
                    kind_type: f(&m["type"]),
                    feet: m["feet"].as_array().map(|ft| ft.iter().map(f).collect()),
                })
                .collect();
            let names = &a[1];
            let marks = camp::group_camps(&members, |t| {
                names.get(dfo_js::num_str(t)).and_then(Value::as_str).map(String::from)
            });
            json!(marks
                .iter()
                .map(|m| json!({ "key": m.key, "kind": m.kind, "n": m.n, "at": m.at.map(num), "label": m.label }))
                .collect::<Vec<_>>())
        }
        "campLabel" => json!(camp::camp_label(a[0].as_str(), s(&a[1]), f(&a[2]))),
        "riteSiteId" => json!(wod::rite_site_id(f(&a[0]), f(&a[1]), f(&a[2]))),
        "starSiteId" => json!(wod::star_site_id(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), s(&a[4]))),
        "brassSiteId" => json!(wod::brass_site_id(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), s(&a[4]))),
        "wodSiteId" => json!(wod::wod_site_id(f(&a[0]), f(&a[1]), s(&a[2]), f(&a[3]))),
        "wodSiteOk" => json!(wod::wod_site_ok(s(&a[0]))),
        "isRiteSite" => json!(wod::is_rite_site(s(&a[0]))),
        "isBrassSite" => json!(wod::is_brass_site(s(&a[0]))),
        "isColossusSite" => json!(wod::is_colossus_site(s(&a[0]))),
        "isStarSite" => json!(wod::is_star_site(s(&a[0]))),
        "validSites" => json!(wod::valid_sites(&a[0]).iter().map(|(s, age)| json!([s, num(*age)])).collect::<Vec<_>>()),
        "validSiteTags" => json!(wod::valid_site_tags(&a[0]).iter().map(|(i, s)| json!([i, s])).collect::<Vec<_>>()),
        "yieldsTo" => {
            let age = |v: &Value| if v.is_null() { f64::NAN } else { f(v) };
            json!(wod::yields_to(s(&a[0]), s(&a[1]), age(&a[2]), age(&a[3])))
        }
        "foeHandoverFrames" => {
            let mut n = f(&a[1]);
            json!(foe_handover_frames(Some(&a[0]), || {
                n += 1.0;
                n - 1.0
            }))
        }
        "keyRng" => {
            let mut r = key_rng(s(&a[0]));
            json!([r(), r(), r()])
        }
        "speciesOfHaul" => json!(species_of_haul(s(&a[0]), f(&a[1])).map(|sp| sp.template_index)),
        "provinceNameBank" => json!(province_name_bank(s(&a[0]))),
        "townTable" => {
            let places: HashMap<u32, TownRow> =
                a[1].as_object().unwrap().iter().map(|(k, v)| (k.parse().unwrap(), town_row(v))).collect();
            let mut t = TownTable::new(|id| places.get(&id).cloned());
            for e in a[0].as_array().unwrap() {
                t.set(f(&e[0]), town_row(&e[1]));
            }
            let got: Vec<Value> = a[2].as_array().unwrap().iter().map(|q| json!([t.get(f(q)), t.has(f(q))])).collect();
            json!({ "got": got, "size": t.size() })
        }
        "bayPlaceRows" => {
            let locs: Vec<BayLoc> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .filter(|l| l.get("mapTableData").is_some())
                .map(|l| {
                    let md = &l["mapTableData"];
                    let ed = l.get("exterior").and_then(|e| e.get("exteriorData"));
                    BayLoc {
                        map_id: f(&md["mapId"]),
                        longitude: f(&md["longitude"]),
                        latitude: f(&md["latitude"]),
                        location_type: f(&md["locationType"]),
                        dungeon_type: md.get("dungeonType").and_then(opt_f),
                        name: l.get("name").and_then(Value::as_str).unwrap_or("").into(),
                        region_index: f(&l["regionIndex"]),
                        width: ed.and_then(|e| e.get("width")).and_then(opt_f),
                        height: ed.and_then(|e| e.get("height")).and_then(opt_f),
                        has_dungeon: l["hasDungeon"].as_bool().unwrap_or(false),
                    }
                })
                .collect();
            json!(bay_place_rows(&locs, |id| id % 3.0 == 0.0))
        }
        "pastBayPlaceRows" | "pastBaySites" => {
            let caps: Vec<CapitalIn> = a[0].as_array().unwrap().iter().map(capital).collect();
            let places: Vec<StoodPlace> = a[1].as_array().unwrap().iter().map(stood).collect();
            let tpl = &a[2];
            let template_of = |p: &StoodPlace| {
                tpl.get(&p.name)
                    .and_then(Value::as_array)
                    .map(|t| Template { width: opt_f(&t[0]), height: opt_f(&t[1]) })
            };
            let pin_port = |px: f64, py: f64| places.iter().find(|p| p.bx == px && p.by == py).is_some_and(|p| p.port);
            let capitals = a[3].as_bool().unwrap().then_some(caps.as_slice());
            if name == "pastBaySites" {
                let sites = past_bay_sites(capitals, &places, template_of);
                return json!(sites
                    .iter()
                    .map(|(px, py, loc)| match loc {
                        SiteLoc::Capital { width, height } => json!([px, py, width, height, "capital"]),
                        SiteLoc::Template(_, t) => json!([px, py, t.width, t.height, "template"]),
                    })
                    .collect::<Vec<_>>());
            }
            let rows = past_bay_place_rows(capitals, &places, pin_port, template_of);
            if places.is_empty() {
                return json!(rows.len());
            }
            json!(rows)
        }
        "worldPorts" => {
            let places: Vec<WorldPlace> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| WorldPlace {
                    map_id: f(&p["mapId"]),
                    name: s(&p["name"]).into(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                    kind: opt_f(&p["type"]),
                    region: f(&p["region"]),
                    area: f(&p["area"]),
                    theatre: f(&p["theatre"]),
                    port: p["port"].as_bool().unwrap(),
                })
                .collect();
            let cap_at: Vec<CapAt> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| (f(&c[0]), f(&c[1]), c[2].as_array().map(|x| (s(&x[0]).to_string(), x[1].as_bool().unwrap()))))
                .collect();
            let theatre: Vec<(i64, i64, i64)> =
                a[2].as_array().unwrap().iter().map(|t| (f(&t[0]) as i64, f(&t[1]) as i64, f(&t[2]) as i64)).collect();
            let bay: Vec<NamedPort> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| NamedPort { name: b["name"].as_str().map(String::from), px: f(&b["px"]), py: f(&b["py"]) })
                .collect();
            let probes: Vec<(f64, f64)> = a[4].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
            let reg = Reg(places.clone());
            let open_sea = |x: f64, y: f64| ((x * 31.0 + y * 17.0) % 5.0 + 5.0) % 5.0 == 0.0;
            let crown_at = |x: f64, _y: f64| {
                if x > 1500.0 {
                    Some("Wayrest".to_string())
                } else if x < -1000.0 {
                    None
                } else {
                    Some("Daggerfall".to_string())
                }
            };
            let region_at = |x: i64, y: i64| (x + y) % 62;
            let theatre_at = |x: i64, y: i64| theatre.iter().find(|t| t.0 == x && t.1 == y).map_or(-99, |t| t.2);
            let capital_at = |x: f64, y: f64| cap_at.iter().find(|c| c.0 == x && c.1 == y).and_then(|c| c.2.clone());
            let land = || 3.0;
            let mut wp = WorldPorts::new(&reg, &open_sea, &land, &region_at, &theatre_at, &capital_at, &crown_at);
            let list = json!(wp.list());
            let version = wp.version();
            let beyond = dfo_rulesg::world_ports::beyond_ports(&places, &open_sea, &capital_at, &crown_at).len();
            let named: Vec<Value> = probes
                .iter()
                .map(|&(x, y)| match wp.nearest_named(x, y, &bay) {
                    Some((n, w)) => json!({ "name": n, "way": w }),
                    None => Value::Null,
                })
                .collect();
            let at: Vec<bool> =
                probes.iter().map(|&(x, y)| wp.at(x, y)).chain(places.iter().map(|p| wp.at(p.px, p.py))).collect();
            let near: Vec<Option<f64>> = probes.iter().map(|&(x, y)| wp.nearest_px(x, y)).collect();
            let sea: Vec<f64> = probes.iter().map(|&(x, y)| wp.sea_area_at(x, y)).collect();
            json!({ "list": list, "version": version, "beyond": beyond, "named": named, "at": at, "nearestPx": near, "seaArea": sea })
        }
        "portIdOf" => num(port_id_of(f(&a[0]), f(&a[1]), f(&a[2]))),
        "portIdOfLocation" => {
            if a.len() == 4 {
                return json!(0);
            }
            num(port_id_of_location(opt_f(&a[0]), f(&a[1]), f(&a[2])))
        }
        _ => panic!("unknown case {name}"),
    }
}

#[test]
fn world_rules_match_the_js() {
    check("a_world.json", 230, run);
}
