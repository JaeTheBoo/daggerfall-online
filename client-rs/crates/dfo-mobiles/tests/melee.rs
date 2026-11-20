//! The body's melee blows match the JS (conformance/assets/melee.mjs): every family and blow over u, both hands,
//! begun and ended from a carry and from a cut blow, and the section map, family, name and wind laws. Without the
//! fixture the test passes empty.
use dfo_mobiles::melee::{blow_name, blow_pose, blow_u, melee_family_of, wind_for, From, Key};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/melee.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

const TOL: f64 = 1e-12;

fn close(a: f64, v: &Value, at: &str) {
    let w = v.as_f64().unwrap_or(f64::NAN);
    assert!((a.is_nan() && w.is_nan()) || (a - w).abs() <= TOL, "{at}: {a} vs {v}");
}
fn v3(a: Option<[f64; 3]>, v: &Value, at: &str) {
    match a {
        None => assert!(v.is_null(), "{at}: none vs {v}"),
        Some(a) => (0..3).for_each(|i| close(a[i], &v[i], at)),
    }
}

#[test]
fn blows_match() {
    let Some(fx) = fixture() else { return };
    let froms: Vec<Option<From>> = fx["froms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            if f.is_null() {
                return None;
            }
            let key = |v: &Value| -> Option<Key> {
                if v.is_null() {
                    None
                } else {
                    Some(serde_json::from_value(v.clone()).unwrap())
                }
            };
            Some(From { start: key(&f["start"]), end: key(&f["end"]) })
        })
        .collect();
    let mut n = 0;
    for p in fx["poses"].as_array().unwrap() {
        let (fam, blow, u) = (p["family"].as_str().unwrap(), p["blow"].as_str().unwrap(), p["u"].as_f64().unwrap());
        let left = p["side"] == "L";
        let from = froms[p["fi"].as_u64().unwrap() as usize];
        let at = format!("{fam}.{blow} u {u} left {left} from {}", p["fi"]);
        let got = blow_pose(fam, blow, u, left, from.as_ref());
        let w = &p["pose"];
        let Some(g) = got else {
            assert!(w.is_null(), "{at}: none");
            continue;
        };
        close(g.w, &w["w"], &format!("{at} w"));
        v3(g.grip, &w["grip"], &format!("{at} grip"));
        v3(g.blade, &w["blade"], &format!("{at} blade"));
        v3(g.edge, &w["edge"], &format!("{at} edge"));
        v3(g.fingers, &w["fingers"], &format!("{at} fingers"));
        v3(g.palm, &w["palm"], &format!("{at} palm"));
        v3(Some(g.chest), &w["chest"], &format!("{at} chest"));
        close(g.hip, &w["hip"], &format!("{at} hip"));
        close(g.shift, &w["shift"], &format!("{at} shift"));
        close(g.drop, &w["drop"], &format!("{at} drop"));
        close(g.step, &w["step"], &format!("{at} step"));
        v3(g.off, &w["off"], &format!("{at} off"));
        n += 1;
    }
    assert!(n > 1000);
    for r in fx["blowU"].as_array().unwrap() {
        close(blow_u(r[0].as_str().unwrap(), r[1].as_f64().unwrap()), &r[2], "blowU");
    }
    for r in fx["families"].as_array().unwrap() {
        assert_eq!(melee_family_of(r[0].as_str().unwrap_or("")), r[1].as_str());
    }
    for r in fx["winds"].as_array().unwrap() {
        close(wind_for(r[0].as_f64()), &r[1], "windFor");
    }
    assert_eq!(
        fx["names"],
        serde_json::json!([blow_name("slash", true), blow_name("slash", false), blow_name("chop", true)])
    );
}
