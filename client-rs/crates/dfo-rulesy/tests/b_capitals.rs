//! tamrielCapitals.js's placing against the JS (conformance/dfo-rulesy/b_capitals.mjs): each capital's pixel on the
//! authored trace, on one with its east erased and on one with a sea cut south of the Imperial City (its canal), under
//! three fits; the spans, capitalOnPixel round each, imperialOutskirts, and the Waterfront canal.
mod common;

use common::{cases, check, f};
use dfo_rulesg::biomes::authored_province_at;
use dfo_rulesy::capital_pixels::*;
use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace, PROVINCE_OF_ID};
use serde_json::{json, Value};

fn trace(erase_from: Option<usize>, lake: bool) -> Trace {
    let (w, h) = (320usize, 200usize);
    let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
    for y in 0..h {
        for x in 0..w {
            let Some(p) = authored_province_at(x as f64 + 0.5, y as f64 + 0.5) else { continue };
            if erase_from.is_some_and(|e| x >= e) || (lake && (160..182).contains(&x) && (101..106).contains(&y)) {
                continue;
            }
            land[y * w + x] = 1;
            province[y * w + x] = PROVINCE_OF_ID.iter().position(|k| *k == p).unwrap() as u8;
        }
    }
    Trace { w, h, land, province }
}

const FITS: [Fit; 3] = [
    Fit { ox: 862.0, oy: 975.0, ppu: 18.75 },
    Fit { ox: 800.0, oy: 900.0, ppu: 18.0 },
    Fit { ox: 900.0, oy: 1000.0, ppu: 19.5 },
];

fn px(p: Option<(i32, i32)>) -> Value {
    p.map_or(Value::Null, |(x, y)| json!({ "px": x, "py": y }))
}

#[test]
fn capitals_match_js() {
    let all = cases("b_capitals");
    let laws: Vec<(Value, LandLaw)> =
        [(Value::Null, trace(None, false)), (json!(200), trace(Some(200), false)), (json!("lake"), trace(None, true))]
            .into_iter()
            .map(|(k, t)| (k, LandLaw::new(&t)))
            .collect();
    let law_of = |v: &Value| &laws.iter().find(|(k, _)| k == v).unwrap().1;
    let mut seen = 0;
    let mut canals = 0;
    for c in &all {
        let (name, args, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        let world = || {
            let fit = FITS[f(&args[1]) as usize];
            let pb = ProvinceBeyond::new(law_of(&args[0]), fit);
            let pixels = CapitalPixels::new(&fit, |x, y| pb.at(x, y));
            (pb, pixels)
        };
        let got = match name {
            "capitals" => json!(CAPITALS
                .iter()
                .map(|c| {
                    let d = c.dims;
                    let mut dims = json!({ "w": d.w, "h": d.h, "mx": d.mx, "my": d.my });
                    if !d.sea.is_empty() {
                        dims["sea"] = json!(d.sea);
                    }
                    json!({ "key": c.key, "name": c.name, "province": c.province, "shore": c.shore, "at": c.at(), "dims": dims,
                            "sea": c.sea.map(|s| s.iter().map(|ch| ch.to_string()).collect::<Vec<_>>()) })
                })
                .collect::<Vec<_>>()),
            "spanSideBytes" => {
                let a = |i: usize| f(&args[i]) as i32;
                let side = args[4].as_str().unwrap().chars().next().unwrap();
                json!(span_side_bytes(a(0), a(1), a(2), a(3), side).iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>())
            }
            "canal" => {
                let (pb, _) = world();
                canals += usize::from(pb.canal.is_some());
                json!(pb.canal.map(|c| json!({ "x0": c.x0, "x1": c.x1, "y0": c.y0, "y1": c.y1, "p0": c.p0, "p1": c.p1,
                                                 "q0": c.q0, "q1": c.q1, "cx": c.cx, "cy": c.cy })))
            }
            "centres" => {
                let (_, cp) = world();
                json!((0..CAPITALS.len()).map(|k| px(cp.centre_pixel(k))).collect::<Vec<_>>())
            }
            "span" => {
                let (_, cp) = world();
                let s = cp.span_pixels(f(&args[2]) as usize);
                let xy = |p: (i32, i32)| json!({ "x": p.0, "y": p.1 });
                if s.is_empty() {
                    json!([])
                } else {
                    json!([s.len(), xy(s[0]), xy(s[s.len() - 1])])
                }
            }
            "onPixel" => {
                let (_, cp) = world();
                json!(want
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let (x, y) = (f(&r[0]) as i32, f(&r[1]) as i32);
                        let a = cp.on_pixel(x, y).map(|o| json!([o.k, o.s, [o.slice.0, o.slice.1], px(Some(o.centre))]));
                        json!([x, y, a])
                    })
                    .collect::<Vec<_>>())
            }
            "outskirts" => {
                let (_, cp) = world();
                json!(want
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let (x, y) = (f(&r[0]) as i32, f(&r[1]) as i32);
                        json!([x, y, cp.imperial_outskirts(x, y)])
                    })
                    .collect::<Vec<_>>())
            }
            other => panic!("unknown case {other}"),
        };
        check(name, args, &got, want);
        seen += 1;
    }
    assert_eq!(seen, all.len());
    assert!(canals > 0, "no case cut the Waterfront canal");
}
