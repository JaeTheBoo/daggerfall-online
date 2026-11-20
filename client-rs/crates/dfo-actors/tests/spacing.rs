//! Holds `dfo_actors::enemy::spacing` to src/characters/foeSpacing.js on the same room: replays
//! conformance/actors/spacing.mjs, every foot bit for bit after every frame.

mod common;
use common::*;
use dfo_actors::enemy::spacing::*;
use dfo_motor::collider::Collider;

const IDENTITY: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| n(v))
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| [n(&v[0]), n(&v[1]), n(&v[2])])
}

fn body(v: &Value) -> Body {
    Body {
        feet: v3(&v["feet"]),
        height: opt(&v["height"]),
        controller_height: opt(&v["controllerHeight"]),
        centre_offset: opt(&v["centreOffset"]),
        airborne: v["airborne"].as_bool().unwrap(),
        dead: v["dead"].as_bool().unwrap(),
        puppet: v["puppet"].as_bool().unwrap(),
        destination: v3(&v["destination"]),
    }
}

fn check_feet(what: &str, got: &[Body], want: &Value) {
    for (b, w) in got.iter().zip(want.as_array().unwrap()) {
        let f = b.feet.unwrap();
        for k in 0..3 {
            check(what, f[k], &w[k]);
        }
    }
}

#[test]
fn spacing_matches_js() {
    let cases = load("spacing");
    let tris: Vec<f64> = cases[0]["a"][0].as_array().unwrap().iter().map(n).collect();
    let idx: Vec<usize> = (0..tris.len() / 3).collect();
    let mut col = Collider::new();
    col.add_mesh("room", &tris, &idx, &IDENTITY, None);
    let mut moved = 0;
    for c in &cases[1..] {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "space" => {
                let mut foes: Vec<Body> = a[0].as_array().unwrap().iter().map(body).collect();
                for fr in r.as_array().unwrap() {
                    let m = space_foes(&mut foes, &col, n(&fr["dt"]), &|b, _| spacing_skips(b));
                    assert_eq!(m as f64, n(&fr["moved"]), "space moved {a}");
                    check_feet("space", &foes, &fr["feet"]);
                    moved += m;
                }
            }
            "across" => {
                let mut pools: Vec<Vec<Body>> =
                    a[0].as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().map(body).collect()).collect();
                for fr in r.as_array().unwrap() {
                    let mut refs: Vec<&mut [Body]> = pools.iter_mut().map(|p| p.as_mut_slice()).collect();
                    let m = space_across(&mut refs, &col, n(&fr["dt"]), &spacing_skips);
                    assert_eq!(m as f64, n(&fr["moved"]), "across moved {a}");
                    for (p, w) in pools.iter().zip(fr["feet"].as_array().unwrap()) {
                        check_feet("across", p, w);
                    }
                }
            }
            "doors" => {
                let mut foes: Vec<Body> = a[0].as_array().unwrap().iter().map(body).collect();
                let doors: Vec<DoorSpot> = a[1]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| DoorSpot { pos: v3(&d["pos"]).unwrap(), normal: v3(&d["normal"]).unwrap() })
                    .collect();
                for fr in r.as_array().unwrap() {
                    let m = clear_doorways(&mut foes, &doors, &col, n(&fr["dt"]), &spacing_skips);
                    assert_eq!(m as f64, n(&fr["moved"]), "doors moved {a}");
                    check_feet("doors", &foes, &fr["feet"]);
                }
            }
            "spots" => {
                let m: Vec<f64> = a[0].as_array().unwrap().iter().map(n).collect();
                let door = PlacedDoor {
                    matrix: m.try_into().unwrap(),
                    centre: v3(&a[1]).unwrap(),
                    normal: v3(&a[2]).unwrap(),
                };
                let got = door_spots_near(&[door], v3(&a[3]), n(&a[4]));
                let want = r.as_array().unwrap();
                assert_eq!(got.len(), want.len(), "spots {a}");
                for (g, w) in got.iter().zip(want) {
                    for k in 0..3 {
                        check("pos", g.pos[k], &w["pos"][k]);
                        check("normal", g.normal[k], &w["normal"][k]);
                    }
                }
            }
            "fits" => assert_eq!(body_fits(&col, v3(&a[0]).unwrap(), n(&a[1])), r.as_bool().unwrap(), "fits {a}"),
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(moved > 500);
}
