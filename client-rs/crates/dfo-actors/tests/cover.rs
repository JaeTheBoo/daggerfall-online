//! Holds `dfo_actors::ai::cover` to src/ai/cover.js: replays conformance/actors/cover.mjs.

mod common;
use common::*;
use dfo_actors::ai::cover::*;

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}

#[test]
fn cover_matches_js() {
    let mut hits = 0;
    for c in load("cover") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "flat" => {
                let size = (!a[1].is_null()).then(|| (n(&a[1][0]), n(&a[1][1])));
                assert_eq!(is_cover_flat(n(&a[0]) as i64, size), r.as_bool().unwrap(), "flat {a}");
            }
            "proxies" => {
                let got = cover_proxies(v3(&a[0]), n(&a[1]), n(&a[2]), a[3].as_bool().unwrap());
                let want = r.as_array().unwrap();
                assert_eq!(got.len(), want.len());
                for (g, w) in got.iter().zip(want) {
                    check("r", g.r, &w["r"]);
                    check("h", g.h, &w["h"]);
                    check("lift", g.lift, &w["lift"]);
                }
            }
            "ray" => {
                let p =
                    Proxy { c: v3(&a[0]), r: n(&a[1]), h: n(&a[2]), lift: n(&a[3]), no_cover: a[4].as_bool().unwrap() };
                let end = (!a[8].is_null()).then(|| n(&a[8]));
                let holds: Vec<[f64; 3]> = a[9].as_array().unwrap().iter().map(v3).collect();
                let got = ray_cylinder(v3(&a[5]), v3(&a[6]), &p, n(&a[7]), end, &holds);
                check("ray", got, r);
                hits += got.is_finite() as usize;
            }
            "step" => {
                let s = cover_step(n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3]), n(&a[4]), a[5].as_bool().unwrap());
                check("stop", s.stop, &r["stop"]);
                check("advance", s.advance, &r["advance"]);
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(hits > 300, "{hits}");
}
