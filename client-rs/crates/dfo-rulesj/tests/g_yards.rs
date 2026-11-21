//! The yards' law of a laid-out town against the JS (conformance/dfo-rulesj/g_yards.mjs): each case's blocks, measures,
//! shut and plan rebuilt from its rectangles, and the ground's layers compared by their FNV-1a hash and count.
mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_rulesj::town_yards_law::{
    kept_town_sites, placed_model_box, town_ground, yard_measures, yard_sites_of, FabricPlan, FieldSpec, LayoutModel,
    MeasureHost, MeasuredBlock, TownBlock, TownLayout, TownShut, TownWays,
};
use dfo_scene::mat::Mat4;
use dfo_worldrules::yards::{craft_yard_sites_on, yard_sites_on, YardMeasures, YardSite};

const C: usize = 64;

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap()
}
fn us(v: &Value) -> usize {
    f(v) as usize
}
fn rect_fill(w: usize, h: usize, rects: &Value) -> Vec<u8> {
    let mut a = vec![0u8; w * h];
    for r in arr(rects) {
        let (x0, y0, x1, y1, v) = (us(&r[0]), us(&r[1]), us(&r[2]), us(&r[3]), f(&r[4]) as u8);
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                a[y * w + x] = v;
            }
        }
    }
    a
}
fn layout(v: &Value) -> TownLayout {
    let blocks = arr(&v["blocks"])
        .iter()
        .map(|b| {
            let bare = b["bare"] == true;
            TownBlock {
                x: us(&b["x"]),
                y: us(&b["y"]),
                // a bare block keeps only its own name (the JS builds it so)
                name: Some(b["blockName"].as_str().filter(|_| !bare).or(b["name"].as_str()).unwrap().to_string()),
                auto_map: (!bare).then(|| rect_fill(C, C, &b["rects"])),
                tiles: (!bare).then(|| {
                    arr(&b["tiles"]).iter().map(|col| arr(col).iter().map(|t| f(t) as u32).collect()).collect()
                }),
            }
        })
        .collect();
    TownLayout { width: us(&v["width"]), height: us(&v["height"]), blocks }
}
fn lists(v: &Value) -> Vec<Vec<f64>> {
    v.as_array().map_or_else(Vec::new, |a| a.iter().map(|r| arr(r).iter().map(f).collect()).collect())
}
fn measures(v: &Value) -> YardMeasures {
    YardMeasures {
        buildings: lists(&v["buildings"]),
        props: lists(&v["props"]),
        flats: lists(&v["flats"]),
        closed_blocks: lists(&v["closedBlocks"]).iter().map(|b| [b[0], b[1]]).collect(),
        keep: lists(&v["keep"]),
    }
}
fn site_of(v: &Value) -> YardSite {
    YardSite {
        kind: v["kind"].as_str().unwrap().into(),
        turn: us(&v["turn"]),
        yaw: f(&v["yaw"]),
        x: f(&v["x"]),
        z: f(&v["z"]),
        gx: f(&v["gx"]) as i64,
        gy: f(&v["gy"]) as i64,
        nx: f(&v["nx"]) as i64,
        nz: f(&v["nz"]) as i64,
    }
}
fn sites(s: &[YardSite]) -> Value {
    s.iter()
        .map(|s| {
            json!({ "kind": s.kind, "turn": s.turn, "yaw": num(s.yaw), "x": num(s.x), "z": num(s.z), "gx": s.gx,
                "gy": s.gy, "nx": s.nx, "nz": s.nz })
        })
        .collect()
}
fn fnv(a: &[u8]) -> u32 {
    a.iter().fold(0x811c_9dc5u32, |h, v| (h ^ u32::from(*v)).wrapping_mul(0x0100_0193))
}
fn layer(a: Option<&Vec<u8>>) -> Value {
    a.map_or(Value::Null, |a| json!([fnv(a), a.iter().filter(|v| **v != 0).count(), a.len()]))
}
/// The town's own shut: a rectangle of cells closed on the nav grid.
fn shut_of(r: &Value) -> Option<impl Fn(usize, usize, &mut [u8])> {
    let r: Vec<i64> = r.as_array()?.iter().map(|v| f(v) as i64).collect();
    Some(move |w: usize, h: usize, grid: &mut [u8]| {
        for y in r[1]..r[3] {
            for x in r[0]..r[2] {
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                    grid[y as usize * w + x as usize] = 0;
                }
            }
        }
    })
}

struct Tables<'a>(&'a Value);
impl Tables<'_> {
    fn custom(&self, id: u32) -> Option<Vec<f64>> {
        self.0["custom"].get(id.to_string()).map(|p| arr(p).iter().map(f).collect())
    }
    fn classic(&self, id: u32) -> Option<[f64; 3]> {
        self.0["classic"].get(id.to_string()).map(|s| [f(&s["x"]), f(&s["y"]), f(&s["z"])])
    }
    fn place(&self, id: u32, at: &[f64; 16]) -> Option<[f64; 4]> {
        placed_model_box(self.custom(id).as_deref(), self.classic(id), at)
    }
}
impl MeasureHost for Tables<'_> {
    fn box_of(&mut self, id: u32, at: &Mat4) -> Option<[f64; 4]> {
        self.place(id, &at.map(f64::from))
    }
    fn field_of(&self, id: u32) -> Option<FieldSpec> {
        self.0["field"].get(id.to_string()).map(|s| FieldSpec {
            range_x: s.get("rangeX").map_or(0.0, f),
            range_z: s.get("rangeZ").map_or(0.0, f),
            noise: s.get("noise").map_or(f64::NAN, f),
        })
    }
    fn mill_box(&mut self, at: &Mat4) -> Option<[f64; 4]> {
        self.place(99, &at.map(f64::from))
    }
}
fn mat16(v: &Value) -> [f64; 16] {
    std::array::from_fn(|i| f(&v[i]))
}
fn measured_blocks(v: &Value, empty_past_first: bool) -> Vec<MeasuredBlock> {
    arr(v)
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let keep = !(empty_past_first && k > 0);
            MeasuredBlock {
                x: f(&b["x"]),
                y: f(&b["y"]),
                origin_x: f(&b["originX"]),
                origin_z: f(&b["originZ"]),
                models: if keep {
                    arr(&b["layout"]["models"])
                        .iter()
                        .map(|m| LayoutModel {
                            model_id: f(&m["modelIdNum"]) as u32,
                            matrix: mat16(&m["matrix"]),
                            record_index: m.get("recordIndex").map(|r| f(r) as u32),
                        })
                        .collect()
                } else {
                    Vec::new()
                },
                windmills: if keep {
                    arr(&b["layout"]["windmills"]).iter().map(|w| mat16(&w["matrix"])).collect()
                } else {
                    Vec::new()
                },
                flats: arr(&b["flats"]).iter().map(|p| [f(&p["x"]), f(&p["z"])]).collect(),
                closed: b["closed"] == true,
            }
        })
        .collect()
}
fn measures_json(m: &YardMeasures) -> Map<String, Value> {
    let l = |v: &Vec<Vec<f64>>| -> Value { v.iter().map(|r| r.iter().map(|x| num(*x)).collect::<Value>()).collect() };
    let mut o = Map::new();
    o.insert("buildings".into(), l(&m.buildings));
    o.insert("props".into(), l(&m.props));
    o.insert("flats".into(), l(&m.flats));
    o.insert("closedBlocks".into(), m.closed_blocks.iter().map(|b| json!([num(b[0]), num(b[1])])).collect());
    o
}

#[test]
fn g_yards() {
    check("g_yards.json", 45, |name, a| match name {
        "townGround" => {
            let plan = a[3].as_object().map(|p| {
                let (w, h) = (us(&p["W"]), us(&p["H"]));
                FabricPlan { w, h, kind: rect_fill(w, h, &p["rects"]) }
            });
            let fixed = a[4].as_array().map(|l| {
                l.iter()
                    .map(|s| {
                        let mut v = s.clone();
                        v["yaw"] = json!(0);
                        v["x"] = json!(0);
                        v["z"] = json!(0);
                        site_of(&v)
                    })
                    .collect()
            });
            let ways = (plan.is_some() || fixed.is_some()).then_some(TownWays { plan, fixed });
            let shut = shut_of(&a[2]);
            let Some(mut g) =
                town_ground(&layout(&a[0]), &measures(&a[1]), shut.as_ref().map(|s| s as &TownShut), ways.as_ref())
            else {
                return Value::Null;
            };
            let layers = json!({ "blocked": layer(Some(&g.blocked)), "road": layer(Some(&g.road)),
                "shut": layer(g.shut.as_ref()), "street": layer(g.street.as_ref()), "edgeLand": layer(g.edge_land.as_ref()),
                "square": layer(g.square.as_ref()), "garden": layer(g.garden.as_ref()), "town": layer(g.town.as_ref()) });
            let s = yard_sites_on(&mut g);
            let c = craft_yard_sites_on(&mut g);
            json!({ "layers": layers, "sites": sites(&s), "crafts": sites(&c), "after": layer(Some(&g.blocked)) })
        }
        "keptTown" => {
            let shut = shut_of(&a[2]);
            let moved: Vec<YardSite> = arr(&a[3]).iter().map(site_of).collect();
            let ports: Vec<YardSite> = arr(&a[4]).iter().map(site_of).collect();
            sites(&kept_town_sites(
                &layout(&a[0]),
                &measures(&a[1]),
                shut.as_ref().map(|s| s as &TownShut),
                None,
                &moved,
                &ports,
            ))
        }
        "yardSitesOf" => sites(&yard_sites_of(&layout(&a[0]), &YardMeasures::default())),
        "placedModelBox" => Tables(&a[2])
            .place(f(&a[0]) as u32, &mat16(&a[1]))
            .map_or(Value::Null, |b| b.iter().map(|x| num(*x)).collect()),
        "yardMeasures" => {
            let mut t = Tables(&a[2]);
            let mut o = measures_json(&yard_measures(&measured_blocks(&a[0], false), &mut t));
            if a[1] == true {
                o.insert(
                    "now".into(),
                    Value::Object(measures_json(&yard_measures(&measured_blocks(&a[0], true), &mut t))),
                );
            }
            Value::Object(o)
        }
        _ => panic!("unknown case {name}"),
    });
}
