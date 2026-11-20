//! The Hour's scene rules against the JS: conformance/fixtures/scenerules/scenes_superDungeon.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::super_dungeon::*;
use serde_json::{json, Value};

fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn super_dungeon_matches_js() {
    let names = json!({ "p1": "Ann", "p2": "Bo", "p3": "", "p4": "Cy", "p5": "Di", "p6": "Ed", "p7": "Fa" });
    let name_of = |id: &str| names.get(id).and_then(Value::as_str).map(str::to_string);
    check("scenes_superDungeon.json", 600, |name, a| match name {
        "sdCopyChoice" => {
            let members: Vec<String> =
                a[4].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
            match sd_copy_choice(
                f(&a[0]),
                a[1].as_str().unwrap(),
                opt_str(&a[2]),
                Some(&a[3]),
                &members,
                opt_str(&a[5]),
            ) {
                SdCopy::Owner(o) => json!({ "owner": o }),
                SdCopy::Captain(c) => json!({ "captain": c }),
            }
        }
        "sdCopyLine" => json!(sd_copy_line(opt_str(&a[0]), f(&a[1]))),
        "sdCastBackSeen" => num(f64::from(sd_cast_back_seen(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])))),
        "sdHallNamed" => sd_hall_named(&a[0], name_of, opt_str(&a[1])),
        "sdSnapLine" => json!(sd_snap_line(&a[0])),
        "sdCollapseDue" => sd_collapse_due(f(&a[0]), f(&a[1])).map_or(Value::Null, num),
        "sdFadeDue" => sd_fade_due(f(&a[0]), f(&a[1])).map_or(Value::Null, num),
        "sdCollapseLine" => json!(sd_collapse_line(f(&a[0]), a[1].as_bool().unwrap(), a[2].as_bool().unwrap())),
        "sdWayOut" => {
            let (cx, cz, r) = (f(&a[0][0]), f(&a[0][1]), f(&a[0][2]));
            let inside = |x: f64, z: f64| (x - cx).powi(2) + (z - cz).powi(2) < r * r;
            sd_way_out(inside, f(&a[1]), f(&a[2]))
                .map_or(Value::Null, |w| json!({ "dir": [num(w.dir[0]), num(w.dir[1])], "m": num(w.m) }))
        }
        "handSweepOf" => {
            let (k, s) = (&a[0], &a[1]);
            let w = hand_sweep_of(
                f(&k["at"]),
                f(&k["x"]),
                f(&k["z"]),
                f(&k["yw"]),
                k.get("sw").map(f),
                f(&s["active"]),
                f(&s["len"]),
                f(&s["width"]),
                f(&s["arc"]),
                f(&a[2]),
                a[3].as_bool().unwrap(),
            );
            json!({ "ax": num(w.ax), "az": num(w.az), "yw": num(w.yw), "sw": num(w.sw), "len": num(w.len), "w2": num(w.w2),
                "arc": num(w.arc), "a0": num(w.a0), "a1": num(w.a1), "over": w.over })
        }
        _ => panic!("unknown case {name}"),
    });
}
