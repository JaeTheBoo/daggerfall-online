//! Holds `dfo_sea::serpent` to `src/net/serpent/serpentBody.js`, bit for bit (`fixtures/sea/serpent.json`).
mod common;

use common::*;
use dfo_sea::serpent::*;
use serde_json::Value;

fn leg(v: &Value) -> Leg {
    Leg {
        k: dec(&v["k"]) as i64,
        at: dec(&v["at"]),
        x: dec(&v["x"]),
        z: dec(&v["z"]),
        yw: dec(&v["yw"]),
        v: dec(&v["v"]),
        r: of(v, "r").unwrap_or(0.0),
        sd: of(v, "sd").unwrap_or(0.0),
        j: of(v, "j").is_some_and(|j| j != 0.0),
    }
}

fn body(v: &Value) -> Body {
    Body {
        legs: v["legs"].as_array().unwrap().iter().map(leg).collect(),
        modes: v["modes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| ModeAt { at: dec(&m["at"]), m: dec(&m["m"]) as i64 })
            .collect(),
        coil: (!v["coil"].is_null()).then(|| {
            let c = &v["coil"];
            Coil { x: f(c, "x"), z: f(c, "z"), th: f(c, "th"), at: f(c, "at"), w: of(c, "w"), off: f(c, "off") }
        }),
    }
}

#[test]
fn the_radii_match_the_js() {
    let s = load("serpent.json");
    for (i, r) in radii().iter().enumerate() {
        bits(r[0], &s["radii"][0][i][0], "RADII s");
        bits(r[1], &s["radii"][0][i][1], "RADII r");
    }
    for (i, x) in [-1.0, 0.0, 2.0, 9.0, 60.0, 140.0, 168.0, 200.0].iter().enumerate() {
        bits(radius_at(*x), &s["radii"][1][i], "radiusAt");
    }
}

#[test]
fn the_body_matches_the_js() {
    let s = load("serpent.json");
    for (i, x) in s["serpents"].as_array().unwrap().iter().enumerate() {
        let b = body(&x["body"]);
        for (k, c) in x["cases"].as_array().unwrap().iter().enumerate() {
            let what = format!("serpent {i} case {k}");
            let t = dec(&c["t"]);
            let pts = body_at(&b, t);
            let js = c["pts"].as_array().unwrap();
            assert_eq!(pts.len(), js.len());
            for (n, (p, j)) in pts.iter().zip(js).enumerate() {
                for (key, r) in [("x", p.x), ("y", p.y), ("z", p.z), ("yw", p.yw), ("r", p.r)] {
                    bits(r, &j[key], &format!("{what} point {n}.{key}"));
                }
            }
            let h = head_at(&b.legs, t);
            bits(h.x, &c["head"]["x"], &what);
            bits(h.z, &c["head"]["z"], &what);
            bits(h.yw, &c["head"]["yw"], &what);
            assert_eq!(any_exposed(&pts), c["any"].as_bool().unwrap(), "{what} any");
            let stunned = c["stunned"].as_bool().unwrap();
            assert_eq!(head_exposed(&b, &pts, t, stunned), c["headUp"].as_bool().unwrap(), "{what} head");
            match nearest_exposed(&pts, dec(&c["x"]), dec(&c["z"])) {
                None => assert!(c["nearest"].is_null(), "{what} nearest"),
                Some((d, seg)) => {
                    bits(d, &c["nearest"]["d"], &format!("{what} nearest d"));
                    assert_eq!(seg as f64, dec(&c["nearest"]["i"]), "{what} nearest i");
                }
            }
            let seg = dec(&c["seg"]) as usize;
            let bx = segment_box(&pts, seg, dec(&c["seaY"]), |a, z| [a * 2.0 - 5.0, z + 7.0]).unwrap();
            for (key, r) in [("c", bx.c), ("ax", bx.ax), ("ay", bx.ay), ("az", bx.az), ("h", bx.h)] {
                bits3(r, &c["box"][key], &format!("{what} box.{key}"));
            }
            assert_eq!(mode_at(&b.modes, t) as f64, dec(&c["mode"]), "{what} mode");
            let next = leg_from(&b.legs, t, 1, 6.0, 40.0, -1.0);
            assert_eq!(next, leg(&c["legNext"]), "{what} legFrom");
        }
    }
}

#[test]
fn the_timeline_keeps_one_track() {
    let mut legs = vec![];
    let a = Leg { at: 10.0, v: 3.0, ..Leg::default() };
    let b = Leg { at: 20.0, v: 4.0, ..Leg::default() };
    assert!(on_timeline(&mut legs, a, |l| l.at, same_leg));
    assert!(on_timeline(&mut legs, b, |l| l.at, same_leg));
    // a word said at 15 supersedes the one still to come at 20
    let c = Leg { at: 15.0, v: 5.0, ..Leg::default() };
    assert!(on_timeline(&mut legs, c, |l| l.at, same_leg));
    assert_eq!(legs, vec![a, c]);
    // the same word again changes nothing
    assert!(!on_timeline(&mut legs, c, |l| l.at, same_leg));
}

#[test]
fn a_short_body_never_panics() {
    let pts = vec![Point::default(); 3];
    assert!(!any_exposed(&pts));
    assert_eq!(nearest_exposed(&pts, 0.0, 0.0), None);
    assert!(segment_box(&pts, 5, 0.0, |x, z| [x, z]).is_none());
}
