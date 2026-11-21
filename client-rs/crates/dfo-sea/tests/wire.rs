//! Holds `dfo_sea::wire` and the tables to `src/systems/naval/navalWire.js` (`conformance/fixtures/sea/wire.json`).
mod common;

use common::*;
use dfo_sea::tables::*;
use dfo_sea::wire::*;
use serde_json::{json, Value};

fn ship_view(v: &Value) -> ShipView {
    ShipView {
        n: f(v, "n"),
        class_id: s(v, "classId").unwrap_or_default(),
        variant: f(v, "variant"),
        pos: nums(&v["pos"]),
        yaw: f(v, "yaw"),
        speed: f(v, "speed"),
        sails: f(v, "sails"),
        hull: f(v, "hull"),
        sail: f(v, "sail"),
        crew: f(v, "crew"),
        state: s(v, "state").unwrap_or_default(),
        heel: f(v, "heel"),
        seed: f(v, "seed"),
        fire: b(v, "fire"),
        run_out: f(v, "runOut"),
        gen: f(v, "gen"),
        region: f(v, "region"),
        area: f(v, "area"),
        temper: s(v, "temper"),
        mode: s(v, "mode"),
        struck_to: f(v, "struckTo"),
        deep: b(v, "deep"),
    }
}

fn list<T>(v: &Value, key: &str, each: impl Fn(&Value) -> T) -> Vec<T> {
    v.get(key).and_then(Value::as_array).map_or(vec![], |a| a.iter().map(each).collect())
}

fn naval_view(v: &Value) -> NavalView {
    NavalView {
        ships: list(v, "ships", ship_view),
        volleys: list(v, "volleys", |x| VolleyView {
            id: f(x, "id"),
            shooter: f(x, "shooter"),
            hull: f(x, "hull"),
            side: s(x, "side").unwrap_or_default(),
            pos: x.get("pos").map(nums),
            yaw: f(x, "yaw"),
            vel: x.get("vel").map(|a| a.as_array().unwrap().iter().map(|e| (!e.is_null()).then(|| dec(e))).collect()),
            elevation: f(x, "elevation"),
            seed: f(x, "seed"),
            skill: of(x, "skill"),
            age: of(x, "age"),
            shot: s(x, "shot"),
        }),
        barrels: list(v, "barrels", |x| BarrelView { id: f(x, "id"), pos: nums(&x["pos"]), shooter: f(x, "shooter") }),
        me: v.get("me").map(|m| MeView {
            hull: f(m, "hull"),
            crippled: b(m, "crippled"),
            boarders: m.get("boarders").and_then(Value::as_bool),
            crew: f(m, "crew"),
            battle: b(m, "battle"),
            boat_hull: f(m, "boatHull"),
        }),
        law: v
            .get("law")
            .and_then(Value::as_object)
            .map_or(vec![], |o| o.iter().map(|(k, x)| (k.clone(), dec(x))).collect()),
        traffic: s(v, "traffic"),
        casks: list(v, "casks", |x| CaskView {
            id: f(x, "id"),
            pos: x.get("pos").map(nums),
            from: s(x, "from").unwrap_or_default(),
            lot: s(x, "lot").unwrap_or_default(),
            deep: b(x, "deep"),
        }),
        spent: list(v, "spent", dec),
        gone: list(v, "gone", dec),
        laid: list(v, "laid", |x| x.as_str().unwrap_or_default().to_string()),
    }
}

#[test]
fn tables_match_the_js() {
    let t = load("tables.json");
    let classes: Vec<Value> = SHIP_CLASSES.iter().map(|c| json!([c.0, c.1])).collect();
    let js_classes: Vec<Value> = t["classes"].as_array().unwrap().iter().map(|c| json!([c[0], c[1]])).collect();
    assert_eq!(classes, js_classes);
    assert_eq!(json!(CROWNS), t["crowns"]);
    assert_eq!(json!(LOT_KEYS), t["lots"]);
    assert_eq!(json!(SALVAGE_LOT), t["salvage"]);
    assert_eq!(NOTORIETY_MAX, dec(&t["notorietyMax"]));
    assert_eq!(json!(DENSITY_KEYS), t["density"]);
    assert_eq!(BAY_REGION_COUNT, dec(&t["bayRegions"]));
    assert_eq!(CYRODIIL_REGION, dec(&t["cyrodiil"]));
    assert_eq!(BAY_AREA_COUNT, dec(&t["bayAreas"]));
    assert_eq!(AREA_COUNT, dec(&t["areas"]));
    assert_eq!(json!(HULL_NAMES), t["hullNames"]);
    assert_eq!(json!(HULL_VARIANT_COUNTS), t["hullVariants"]);
    assert_eq!(json!(TEMPERS), t["tempers"]);
    assert_eq!(json!(MODE_CODES), t["modes"]);
    assert_eq!(json!(WIRE_STATES), t["states"]);
    assert_eq!(json!(SIDE_CODES), t["sides"]);
    assert_eq!(json!(SHOT_ORDER), t["shotOrder"]);
    assert_eq!(POSE_BOUND, dec(&t["poseBound"]));
    assert_eq!(POSE_Y_BOUND, dec(&t["poseY"]));
    assert_eq!(POSE_ABOARD_SLOTS as f64, dec(&t["aboard"]));
    assert_eq!(NAVAL_GEN_MAX, dec(&t["genMax"]));
}

#[test]
fn records_match_the_js() {
    let w = load("wire.json");
    assert!(w["records"].as_array().unwrap().iter().filter(|c| !c["out"].is_null()).count() > 20);
    for (i, c) in w["records"].as_array().unwrap().iter().enumerate() {
        let rec = naval_wire_record(&naval_view(&c["view"]), |p| p);
        assert_same(&rec.unwrap_or(Value::Null), &c["out"], &format!("record {i}"));
    }
}

#[test]
fn reads_match_the_js() {
    let w = load("wire.json");
    let mut passed = 0;
    for (i, c) in w["reads"].as_array().unwrap().iter().enumerate() {
        let rec = valid_naval_record(&c["raw"]);
        passed += rec.is_some() as usize;
        let got = rec.map_or(Value::Null, |r| serde_json::to_value(r).unwrap());
        assert_same(&got, &c["out"], &format!("read {i}: {}", c["raw"]));
    }
    assert!(passed > 20, "the fixture should hold words that pass the door ({passed})");
}

#[test]
fn hits_match_the_js() {
    let w = load("wire.json");
    assert!(w["hits"].as_array().unwrap().iter().filter(|c| !c["read"].is_null()).count() > 10);
    for (i, c) in w["hits"].as_array().unwrap().iter().enumerate() {
        let x = &c["blow"];
        let blow = Blow {
            n: f(x, "n"),
            hull: of(x, "hull").unwrap_or(0.0),
            sail: of(x, "sail").unwrap_or(0.0),
            crew: of(x, "crew").unwrap_or(0.0),
            fire: match x.get("fire") {
                Some(Value::String(s)) if s == "barrel" => Fire::Barrel,
                Some(Value::Bool(true)) => Fire::Ball,
                _ => Fire::None,
            },
            zone: s(x, "zone").unwrap_or_else(|| "hull".into()),
            grapple: b(x, "grapple"),
            cask: of(x, "cask"),
            answer: b(x, "answer"),
            ram: b(x, "ram"),
        };
        let to = c["to"].as_str().unwrap();
        assert_same(&naval_hit_data(to, &blow), &c["out"], &format!("hit data {i}"));
        let read = valid_naval_hit(&c["raw"]).map_or(Value::Null, |h| serde_json::to_value(h).unwrap());
        assert_same(&read, &c["read"], &format!("hit read {i}: {}", c["raw"]));
    }
}

#[test]
fn claims_match_the_js() {
    let w = load("wire.json");
    assert!(w["claims"].as_array().unwrap().len() > 50);
    for c in w["claims"].as_array().unwrap() {
        let a = c["c"].as_array().unwrap();
        let got = claim_beats(dec(&a[0]), a[1].as_str().unwrap(), dec(&a[2]), a[3].as_str().unwrap());
        assert_eq!(got, c["out"].as_bool().unwrap(), "claim {}", c["c"]);
    }
}

#[test]
fn who_stands_the_sea_matches_the_js() {
    let w = load("wire.json");
    assert_eq!(SHARE_HYSTERESIS, dec(&w["hysteresis"][0]));
    assert_eq!(HARBOUR_STAND, dec(&w["hysteresis"][1]));
    let mut mine_count = 0;
    for (i, c) in w["rolls"].as_array().unwrap().iter().enumerate() {
        let peers: Vec<PeerFeet> = c["peers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| PeerFeet { id: p["id"].as_str().unwrap().into(), feet: v3(&p["feet"]) })
            .collect();
        let got = am_group_roll_owner(c["me"].as_str(), Some(v3(&c["mine"])), &peers, dec(&c["radius"]));
        mine_count += got as usize;
        assert_eq!(got, c["out"].as_bool().unwrap(), "roll {i}");
    }
    assert!(mine_count > 10 && mine_count < 140, "both answers are held: {mine_count}");
}
