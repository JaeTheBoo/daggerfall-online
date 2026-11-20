//! Replays `fixtures/arena-wild/safe.json` (teleports, banks, landings), `ether.json` (the sea's rings, peace and
//! rise ports) and `halls.json` (a hall's foes, templates).
#[path = "wild_fx.rs"]
mod fx;

use std::collections::HashMap;

use dfo_arena::wild::ether::{
    ether_in_peace, ether_rise_port, ether_rise_site, ether_wild_ring_at, wild_ring_at_place, Isle,
};
use dfo_arena::wild::halls::{wild_hall_foes, wild_hall_keeps, wild_hall_template_ok};
use dfo_arena::wild::safe::{
    lands_settled, teleport_landing, zone_bank_open, zone_port_free, Landing, LocRect, PortAnswer, ZoneLoc,
};
use fx::{dec, f, fo, jf, load, make_mask};
use serde_json::{json, Value};

fn p3(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([f(&a[0]), f(&a[1]), f(&a[2])])
}

#[test]
fn safe_streets() {
    let d = load("safe");
    let mk = make_mask(&d["spec"]);
    let mut locs: HashMap<(i64, i64), ZoneLoc> = HashMap::new();
    for l in d["locs"].as_array().unwrap() {
        let rect: Option<LocRect> = serde_json::from_value(dec(&l["rect"])).unwrap();
        locs.insert(
            (l["x"].as_i64().unwrap(), l["y"].as_i64().unwrap()),
            ZoneLoc { location_type: l["type"].as_i64(), has_exterior: l["ext"].as_bool().unwrap(), rect },
        );
    }
    let loc_at = |x: f64, y: f64| locs.get(&(x as i64, y as i64)).copied();
    for p in d["ports"].as_array().unwrap() {
        let pt = |v: &Value| Some((f(&v["x"]), f(&v["y"])));
        let landing = match &p["landing"] {
            Value::String(_) => Landing::NotGiven,
            v => Landing::At(p3(v)),
        };
        let got = zone_port_free(
            Some(&mk),
            pt(&p["from"]),
            pt(&p["to"]),
            p3(&p["feet"]),
            p["mode"] == "interior",
            Some(&loc_at),
            &loc_at,
            landing,
        );
        assert_eq!(json!(got), p["out"], "{p}");
    }
    for b in d["banks"].as_array().unwrap() {
        assert_eq!(json!(zone_bank_open(b[0].as_bool().unwrap(), (f(&b[1]), f(&b[2])), &loc_at)), b[3], "{b}");
    }
    for l in d["landings"].as_array().unwrap() {
        let a = &l[0];
        let num = |k: &str| a.get(k).and_then(|v| if v.is_string() { None } else { fo(Some(v)) });
        let ans = a.as_object().map(|_| PortAnswer {
            native_x: num("nativeX"),
            native_z: num("nativeZ"),
            x: num("x"),
            y: num("y"),
            z: num("z"),
        });
        let got = match teleport_landing(ans.as_ref()) {
            None => json!("none"),
            Some(p) => Value::Array(p.iter().map(|v| if v.is_nan() { Value::Null } else { jf(*v) }).collect()),
        };
        assert_eq!(got, l[1], "{l}");
    }
    for l in d["lands"].as_array().unwrap() {
        assert_eq!(json!(lands_settled(p3(&l[0]), &loc_at)), l[1], "{l}");
    }
}

#[test]
fn ether() {
    let d = load("ether");
    let haven = Isle { px: f(&d["haven"]["px"]), py: f(&d["haven"]["py"]), kind: "port".into() };
    let h = (haven.px, haven.py);
    for r in d["rings"].as_array().unwrap() {
        let (x, y) = (f(&r[0]), f(&r[1]));
        assert_eq!(json!(ether_in_peace(x, y, h)), r[2], "{r}");
        assert_eq!(json!(ether_wild_ring_at(x, y, h)), r[3], "{r}");
    }
    for p in d["ports"].as_array().unwrap() {
        let calls = p["calls"].as_array().unwrap();
        let mut asked = 0;
        let mut near = |_x: f64, _y: f64, reach: f64| -> Vec<Isle> {
            let c = &calls[asked];
            asked += 1;
            assert_eq!(jf(reach), c["reach"]);
            c["isles"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| Isle { px: f(&i["px"]), py: f(&i["py"]), kind: i["kind"].as_str().unwrap().into() })
                .collect()
        };
        let port = ether_rise_port(f(&p["x"]), f(&p["y"]), &haven, &mut near);
        assert_eq!(json!({ "px": jf(port.px), "py": jf(port.py) }), p["port"], "{p}");
        assert_eq!(fx::enc(&ether_rise_site(&port)), p["site"]);
        assert_eq!(asked, calls.len(), "{p}");
    }
    let mk = make_mask(&d["maskSpec"]);
    for pl in d["places"].as_array().unwrap() {
        let l = &pl["loc"];
        let ether = l.get("ether") == Some(&json!(true));
        let got = wild_ring_at_place(
            fo(l["mapTableData"].get("longitude")),
            fo(l["mapTableData"].get("latitude")),
            ether,
            Some(&mk),
            h,
        );
        assert_eq!(json!(got), pl["ring"], "{pl}");
    }
}

#[test]
fn hall_foes() {
    let d = load("halls");
    let enemies: Vec<Value> = d["enemies"].as_array().unwrap().iter().map(dec).collect();
    for c in d["foes"].as_array().unwrap() {
        let got: Vec<Value> = wild_hall_foes(&enemies, f(&c["ring"]), f(&c["seed"]));
        assert_eq!(Value::Array(got), c["out"], "ring {} seed {}", c["ring"], c["seed"]);
    }
    for t in d["tpls"].as_array().unwrap() {
        assert_eq!(json!(wild_hall_template_ok(Some(&t[0]).filter(|v| !v.is_null()))), t[1], "{t}");
    }
    for k in d["keeps"].as_array().unwrap() {
        assert_eq!(json!(wild_hall_keeps(f(&k[0]))), k[1], "{k}");
    }
}
