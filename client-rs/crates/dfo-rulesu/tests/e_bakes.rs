//! The deep's bakes as the host composes them against the JS (conformance/dfo-rulesu/e_bakes.mjs).
mod common;

use std::collections::HashMap;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesu::deep_bakes::{
    location_rect_rows, nearby_local_y, neighbours_of, plane_row_bake, rects_fingerprint, rects_lookup,
    terrain_local_y, water_bake_of, world_bakes, Neighbours, RectLocation, RectRow, WaterBake, WorldBakes,
};
use dfo_terrain::deepwaters::ether_bake::{BAY_FRAME, ETHER_FRAME};
use dfo_terrain::deepwaters::tamriel_bake::Frame;
use dfo_terrain::location::LocationRect;
use dfo_terrain::seafloor::DW_TERRAIN_HEIGHT;

/// A location's stood-in rect reader.
type RectOf = Box<dyn Fn() -> (LocationRect, Option<Vec<u8>>)>;

fn i(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn tam(v: &Value) -> Option<Frame> {
    (!v.is_null()).then(|| Frame { x0: i(&v["x0"]), y0: i(&v["y0"]), w: i(&v["w"]), h: i(&v["h"]) })
}

fn name(b: WaterBake) -> &'static str {
    match b {
        WaterBake::Bay => "bay",
        WaterBake::Ether => "ether",
        WaterBake::Tamriel => "tamriel",
    }
}

fn grid_of(a: &[Value], ether: bool, t: Option<&Frame>) -> Value {
    let xs = a[0].as_array().unwrap();
    json!(a[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|y| xs.iter().map(|x| name(water_bake_of(i(x), i(y), ether, t))).collect::<Vec<_>>())
        .collect::<Vec<_>>())
}

fn row_json(r: &RectRow) -> Value {
    let mut v = vec![json!(r.id), json!(r.rect.x_min), json!(r.rect.x_max), json!(r.rect.y_min), json!(r.rect.y_max)];
    if let Some(s) = &r.shape {
        v.push(json!(s));
        if r.meets {
            v.push(json!(1));
        }
    }
    json!(v)
}

fn row_of(v: &Value) -> RectRow {
    let a = v.as_array().unwrap();
    RectRow {
        id: i(&a[0]),
        rect: LocationRect { x_min: i(&a[1]), x_max: i(&a[2]), y_min: i(&a[3]), y_max: i(&a[4]) },
        shape: a.get(5).map(|s| s.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect()),
        meets: a.get(6).is_some(),
    }
}

/// mulberry32's draws, each made a float32: the fixture's heights.
fn grid(seed: u32) -> Vec<f32> {
    let mut a = seed;
    (0..129 * 129)
        .map(|_| {
            a = a.wrapping_add(0x6d2b_79f5);
            let mut t = a;
            t = (t ^ (t >> 15)).wrapping_mul(t | 1);
            t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
            (f64::from(t ^ (t >> 14)) / 4_294_967_296.0) as f32
        })
        .collect()
}

fn pts(v: &Value) -> Vec<(f64, f64)> {
    v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect()
}

#[test]
fn the_bakes_compose_as_the_js() {
    check("e_bakes.json", 30, |n, a| match n {
        "frames" => {
            let fr = |v: &Value| [i(&v["x0"]), i(&v["y0"]), i(&v["w"]), i(&v["h"])];
            assert_eq!(fr(&a[0]), [ETHER_FRAME.x0, ETHER_FRAME.y0, ETHER_FRAME.w, ETHER_FRAME.h]);
            assert_eq!(fr(&a[1]), [BAY_FRAME.x0, BAY_FRAME.y0, BAY_FRAME.w, BAY_FRAME.h]);
            Value::Null
        }
        "waterFrameOf" => grid_of(a, a[2].as_bool().unwrap(), tam(&a[3]).as_ref()),
        "bakes" => {
            let (ether, t) = (a[2].as_bool().unwrap(), tam(&a[3]));
            let mut got: HashMap<&str, Vec<Value>> = HashMap::new();
            for r in a[4].as_array().unwrap() {
                let f = r.get("f").and_then(Value::as_str);
                if let Some(b) = plane_row_bake(f, ether, t.is_some()) {
                    got.entry(name(b)).or_default().push(r.get("i").cloned().unwrap_or(Value::Null));
                }
            }
            let list = |k: &str, stands: bool| {
                if stands {
                    json!(got.get(k).cloned().unwrap_or_default())
                } else {
                    Value::Null
                }
            };
            json!([
                grid_of(a, ether, t.as_ref()),
                list("bay", true),
                list("ether", ether),
                list("tamriel", t.is_some())
            ])
        }
        "worldBakes" => match world_bakes(a[0].as_bool().unwrap(), !a[1].is_null(), a[2].as_bool().unwrap()) {
            WorldBakes::None => Value::Null,
            WorldBakes::Bay => json!("bay"),
            WorldBakes::Composed { ether: true } => json!("with-ether"),
            WorldBakes::Composed { ether: false } => json!("composed"),
        },
        "locationRects" => {
            let classes: HashMap<String, u8> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| (c[0].as_str().unwrap().into(), c[1].as_u64().unwrap() as u8))
                .collect();
            let locs = a[0].as_array().unwrap();
            let rect_ofs: Vec<RectOf> = locs
                .iter()
                .map(|l| {
                    let loc = l[2].clone();
                    Box::new(move || {
                        let r = &loc["rect"];
                        let shape =
                            loc["shape"].as_array().map(|s| s.iter().map(|b| b.as_u64().unwrap() as u8).collect());
                        (LocationRect { x_min: i(&r[0]), x_max: i(&r[1]), y_min: i(&r[2]), y_max: i(&r[3]) }, shape)
                    }) as RectOf
                })
                .collect();
            let rows = location_rect_rows(
                locs.iter().zip(&rect_ofs).map(|(l, rect_of)| {
                    let loc = &l[2];
                    (!loc.is_null()).then(|| RectLocation {
                        px: i(&l[0]),
                        py: i(&l[1]),
                        spawned: loc["spawned"].as_bool().unwrap(),
                        meets: loc["town"].as_bool().unwrap(),
                        rect_of: rect_of.as_ref(),
                    })
                }),
                |x, y| classes[&format!("{x},{y}")],
            );
            json!(rows.iter().map(row_json).collect::<Vec<_>>())
        }
        "rectsFingerprint" => {
            json!(rects_fingerprint(&a[0].as_array().unwrap().iter().map(row_of).collect::<Vec<_>>()))
        }
        "rectsLookup" => {
            let rows: Vec<RectRow> = a[0].as_array().unwrap().iter().map(row_of).collect();
            let look = rects_lookup(&rows);
            json!(a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| look(i(&p[0]), i(&p[1])).map(|r| {
                    let mut o = json!({ "xMin": r.rect.x_min, "xMax": r.rect.x_max, "yMin": r.rect.y_min, "yMax": r.rect.y_max });
                    if let Some(s) = &r.shape {
                        o["shape"] = json!(s);
                    }
                    if r.meets {
                        o["meets"] = json!(true);
                    }
                    o
                }))
                .collect::<Vec<_>>())
        }
        "terrainLocalY" => {
            let g = grid(a[0].as_u64().unwrap() as u32);
            json!(pts(&a[1])
                .iter()
                .map(|&(x, z)| num(terrain_local_y(&g, x, z, DW_TERRAIN_HEIGHT)))
                .collect::<Vec<_>>())
        }
        "nearbyLocalY" | "nearbyLocalYBare" => {
            let own = grid(a[0].as_u64().unwrap() as u32);
            let bare = n == "nearbyLocalYBare";
            let nbg: Vec<Option<Vec<f32>>> = if bare {
                vec![None; 4]
            } else {
                a[1].as_array().unwrap().iter().map(|s| s.as_u64().map(|s| grid(s as u32))).collect()
            };
            let nb =
                Neighbours { w: nbg[0].as_deref(), e: nbg[1].as_deref(), s: nbg[2].as_deref(), n: nbg[3].as_deref() };
            let p = if bare { &a[1] } else { &a[2] };
            json!(pts(p).iter().map(|&(x, z)| nearby_local_y(&own, &nb, x, z).map(num)).collect::<Vec<_>>())
        }
        "neighbours" => {
            let built: Vec<String> = a[0].as_array().unwrap().iter().map(|k| k.as_str().unwrap().into()).collect();
            let samples: Vec<(String, Vec<f32>)> = built.iter().map(|k| (k.clone(), vec![0.0])).collect();
            let at = |x: i32, y: i32| samples.iter().find(|(k, _)| *k == format!("{x},{y}")).map(|(_, s)| s.as_slice());
            let nb = neighbours_of(i(&a[1]), i(&a[2]), at);
            let key = |s: Option<&[f32]>| {
                s.and_then(|s| samples.iter().find(|(_, v)| std::ptr::eq(v.as_slice(), s)).map(|(k, _)| json!(k)))
                    .unwrap_or(Value::Null)
            };
            json!({ "w": key(nb.w), "e": key(nb.e), "s": key(nb.s), "n": key(nb.n) })
        }
        _ => panic!("unknown case {n}"),
    });
}
