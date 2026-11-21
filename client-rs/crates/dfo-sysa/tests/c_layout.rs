//! Part c's layout pins against the real JS (conformance/sysa/c_layout.mjs): every case as the JS answered it.

mod common;

use common::check;
use dfo_sysa::js::num_str;
use dfo_sysa::layout_pins::*;
use serde_json::{json, Value};

/// The JS run's stub host, read from the case's world.
struct Stub<'a>(&'a Value);

fn id_str(v: &Value) -> String {
    match v {
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

impl LayoutWorld for Stub<'_> {
    fn vendor_on(&self, v: &str) -> bool {
        self.0["on"].as_array().is_some_and(|l| l.iter().any(|x| x == v))
    }
    fn vendor_version(&self, v: &str) -> String {
        self.0["versions"][v].as_str().unwrap_or("").into()
    }
    fn key_of_map_id(&self, id: &Value) -> Option<f64> {
        self.0["mapKeys"].get(id_str(id)).and_then(Value::as_f64)
    }
    fn key_of_pixel(&self, x: f64, y: f64) -> Option<f64> {
        self.0["pixelKeys"].get(format!("{},{}", num_str(x), num_str(y))).and_then(Value::as_f64)
    }
    fn grid_of(&self, key: f64) -> Option<Vec<Value>> {
        self.0["grids"].get(num_str(key)).and_then(Value::as_array).cloned()
    }
    fn key_of_town(&self, r: f64, name: &str) -> Option<f64> {
        self.0["towns"].get(format!("{}:{name}", num_str(r))).and_then(Value::as_f64)
    }
    fn type_of(&self, key: f64) -> Option<f64> {
        self.0["types"].get(num_str(key)).and_then(Value::as_f64)
    }
    fn displaced(&self, rec: &Value) -> bool {
        self.0["displaced"].as_array().is_some_and(|l| rec.get("mapId").is_some_and(|m| l.contains(m)))
    }
    fn carries(&self, vendor: &str, file: &str) -> bool {
        self.0["carries"].as_array().is_some_and(|l| l.iter().any(|c| c[0] == vendor && c[1] == file))
    }
}

/// A world with only the versions (the pure stamps' cases).
struct Versions<'a>(&'a Value);
impl LayoutWorld for Versions<'_> {
    fn vendor_version(&self, v: &str) -> String {
        self.0[v].as_str().unwrap_or("").into()
    }
}

const VENDORS: [&str; 3] = ["beautiful-villages", "beautiful-cities", "other-mod"];
const KEYS: [f64; 10] = [4401.0, 6442.0, 89701.0, 1205.0, 30017.0, 777.0, 0.0, 6165.0, 12370.0, 4468.0];
const PIXELS: [(f64, f64); 4] = [(10.0, 20.0), (500.0, 300.0), (1500.0, 800.0), (2900.0, 1400.0)];

fn pin_json(p: &Pin) -> Value {
    json!({ "out": p.out, "in": p.inn, "stamp": p.stamp, "why": p.why })
}
fn pins_json(pins: &[(f64, Pin)]) -> Value {
    Value::Array(pins.iter().map(|(k, p)| json!([k, pin_json(p)])).collect())
}
fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}
fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn opt_v(v: &Value) -> Option<Value> {
    (!v.is_null()).then(|| v.clone())
}

fn script(a: &Value) -> Value {
    let w = Stub(&a["w"]);
    let sv = &a["save"];
    let save = SaveRecords {
        houses: list(&sv["houses"]),
        rooms: list(&sv["rooms"]),
        sites: list(&sv["sites"]),
        questors: list(&sv["questors"]),
        repairs: list(&sv["repairs"]),
        anchor: opt_v(&sv["anchor"]),
        inside: opt_v(&sv["inside"]),
    };
    let mut lp = LayoutPins::default();
    let records = layout_records_of(&w, &save);
    let mut pins = lp.pins_from(&w, &records);
    let pins_before = pins_json(&pins);
    let ok = strings(&a["ok"]);
    let (dropped, held) = admit_pinned_packs(&mut pins, |v| ok.iter().any(|x| x == v));
    let changed = lp.set_layout_pins(pins, held.clone(), strings(&a["missing"]));
    let per_key: Vec<Value> = KEYS
        .iter()
        .map(|&k| {
            json!({
                "pin": lp.pin_at(&w, k).as_ref().map(pin_json),
                "stamp": lp.layout_stamp_at(&w, Some(k)),
                "curated": lp.curated_out(&w, Some(k)),
                "touches": VENDORS.iter().map(|v| LayoutPins::layout_mod_touches(&w, v, Some(k))).collect::<Vec<_>>(),
            })
        })
        .collect();
    let layouts = list(&a["perMapLayouts"]);
    let per_map: Vec<Value> = (0..10)
        .map(|id| {
            let layout = layouts.get(id).cloned().unwrap_or(Value::Null);
            let idv = json!(id);
            let r = json!({ "mapId": id, "layout": layout });
            json!({
                "layout": layout,
                "stamp": lp.layout_stamp_of_map_id(&w, &idv),
                "key": LayoutPins::location_key_of_map_id(&w, &idv),
                "stands": lp.record_stands(&w, &r),
                "held": lp.record_held_back(&w, &r),
                "heldQ": lp.record_held_back(&w, &json!({ "mapID": id, "layout": layout })),
            })
        })
        .collect();
    let per_pixel: Vec<String> = PIXELS.iter().map(|&(x, y)| lp.layout_stamp_of_pixel(&w, x, y)).collect();
    let mut town_ids: Vec<Value> = a["w"]["towns"]
        .as_object()
        .map(|m| dfo_sysa::js::js_keys(m).into_iter().map(Value::from).collect())
        .unwrap_or_default();
    town_ids.extend([json!("61:Nowhere"), json!("x:Town"), json!("12:"), Value::Null]);
    let per_town: Vec<Value> = town_ids
        .iter()
        .map(|id| {
            let s = id.as_str().map_or_else(|| id_str(id), String::from);
            lp.layout_stamp_of_town(&w, &s).map_or(Value::Null, Value::from)
        })
        .collect();
    let pinned_in = lp.vendors_pinned_in();
    let half: Vec<LayoutRecord> = records.iter().step_by(2).cloned().collect();
    let again = lp.pins_from(&w, &half);
    let changed2 = lp.set_layout_pins(again, Vec::new(), Vec::new());
    json!({
        "records": records.iter().map(|r| json!({
            "locationKey": r.location_key,
            "stamp": r.stamp.clone().unwrap_or(Value::Null),
            "kind": r.kind,
        })).collect::<Vec<_>>(),
        "pins": pins_before,
        "dropped": dropped,
        "heldBack": held,
        "changed": changed,
        "perKey": per_key,
        "perMap": per_map,
        "perPixel": per_pixel,
        "townIds": town_ids,
        "perTown": per_town,
        "pinnedIn": pinned_in,
        "changed2": changed2,
        "after": pins_json(&lp.layout_pins()),
    })
}

fn stamps(a: &Value) -> Value {
    let w = Versions(&a["versions"]);
    let vendors = strings(&a["vendors"]);
    let mut rec = a["rec"].clone();
    stamp_layout(&mut rec, a["stamp"].as_str());
    json!({
        "of": layout_stamp_of(&w, &vendors),
        "vendorsA": stamp_vendors(Some(&a["a"])),
        "match": layouts_match(Some(&a["a"]), Some(&a["b"])),
        "stamped": rec,
    })
}

#[test]
fn layout_pins_match_the_js() {
    check("c_layout.json", 280, |name, args| match name {
        "script" => script(&args[0]),
        "stamps" => stamps(&args[0]),
        other => panic!("no case {other}"),
    });
}
