//! src/systems/travel/landPieces.js against the JS: conformance/fixtures/rulesc/a_land_pieces.json.

mod common;

use common::f;
use dfo_rulesc::systems::travel::land_pieces as lp;
use serde_json::{json, Value};

fn dry_of(seed: i64) -> impl Fn(i64, i64) -> bool {
    move |x, y| (x + seed) % 6 != 0 && (y + seed) % 5 != 0 && (x * 3 + y * 7 + seed) % 13 != 0
}

fn pt(v: &Value) -> (f64, f64) {
    (f(&v[0]), f(&v[1]))
}

fn land_of(a: &[Value]) -> lp::LandRuns {
    let dry = dry_of(f(&a[0]) as i64);
    let (x0, y0) = (f(&a[1]) as i64, f(&a[2]) as i64);
    lp::label_land(&|u, v| dry(u + x0, v + y0), f(&a[3]) as usize, f(&a[4]) as usize)
}

#[test]
fn land_pieces() {
    common::check("a_land_pieces.json", 17, |name, a| match name {
        "consts" => json!([lp::BAY_PAD, lp::PIECE_REACH]),
        "apartPastBay" => {
            let (w, h) = (f(&a[0]) as usize, f(&a[1]) as usize);
            let land: Vec<u8> = a[2].as_array().unwrap().iter().map(|v| f(v) as u8).collect();
            let fit = lp::Fit { ox: f(&a[3]["ox"]), oy: f(&a[3]["oy"]), ppu: f(&a[3]["ppu"]) };
            let p = lp::TracePieces::new(w, h, &land, fit, 1000.0, 500.0);
            Value::Array(
                common::cases("a_land_pieces.json")
                    .iter()
                    .find(|c| c[0] == "apartPastBay" && c[1].as_array().unwrap() == a)
                    .unwrap()[2]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|q| json!([q[0], q[1], p.apart_past_bay(pt(&q[0]), pt(&q[1]), 1000.0, 500.0)]))
                    .collect(),
            )
        }
        "labelLand" => {
            let l = land_of(a);
            json!({ "w": l.w, "h": l.h, "count": l.count, "rowStart": l.row_start, "runLen": l.run_len,
                    "runLabel": l.run_label, "ring": l.ring })
        }
        "landLabelOf" => {
            let l = land_of(a);
            let mut out = Vec::new();
            for v in -1..=8 {
                for u in -1..=10 {
                    out.push(json!(lp::land_label_of(&l, f64::from(u), f64::from(v))));
                }
            }
            out.push(json!(lp::land_label_of(&l, 2.5, 3.0)));
            out.push(json!(lp::land_label_of(&l, 2.0, 3.5)));
            Value::Array(out)
        }
        "landRingDry" => {
            let l = land_of(a);
            let mut out = Vec::new();
            for s in ['N', 'S', 'W', 'E'] {
                for t in 0..10 {
                    out.push(json!(lp::land_ring_dry(&l, s, t)));
                }
            }
            Value::Array(out)
        }
        "exact" => {
            let seed = f(&a[0]) as i64;
            let lat = lp::Lattice {
                x0: f(&a[1]["x0"]),
                y0: f(&a[1]["y0"]),
                cols: f(&a[1]["cols"]) as i64,
                rows: f(&a[1]["rows"]) as i64,
            };
            let (cw, ch) = (f(&a[3]), f(&a[4]));
            let regions: Vec<lp::Region> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| {
                    let (i, j) = (f(&r[0]), f(&r[1]));
                    let (x0, y0) = (lat.x0 + i * cw, lat.y0 + j * ch);
                    lp::Region { i: i as i64, j: j as i64, core: [x0, y0, x0 + cw, y0 + ch] }
                })
                .collect();
            let mut x = lp::ExactPieces::reset(lat, &regions);
            let dry = dry_of(seed);
            let steps = common::cases("a_land_pieces.json")
                .into_iter()
                .find(|c| c[0] == "exact" && c[1].as_array().unwrap() == a)
                .unwrap()[2]
                .clone();
            let mut out = Vec::new();
            for s in steps.as_array().unwrap() {
                let o = &s[0];
                if o.is_null() {
                    x.add(0, 0, None);
                } else {
                    let (i, j) = (f(&o[0]) as i64, f(&o[1]) as i64);
                    let (x0, y0) = (lat.x0 as i64 + i * cw as i64, lat.y0 as i64 + j * ch as i64);
                    x.add(i, j, Some(lp::label_land(&|u, v| dry(u + x0, v + y0), cw as usize, ch as usize)));
                }
                let qs: Vec<Value> = s[1]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|q| json!([q[0], q[1], x.apart(pt(&q[0]), pt(&q[1]))]))
                    .collect();
                out.push(json!([o, qs]));
            }
            Value::Array(out)
        }
        "exactCleared" => json!(false),
        _ => panic!("unknown case {name}"),
    });
}
