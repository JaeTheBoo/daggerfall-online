//! The ship's travel and translation packs against the JS: conformance/fixtures/sysb/sw_ship.json.

mod common;

use common::{check, f, num};
use dfo_economy::bank::ShipHolder;
use serde_json::{json, Value};

use dfo_sysb::sw::ship::{self as sh, Boarding, Reposition};
use dfo_sysb::sw::translation_packs as tp;

fn holder(p: &Value) -> ShipHolder {
    let n = |k: &str| p.get(k).and_then(Value::as_f64);
    ShipHolder { owned_ship: n("ownedShip"), lent_ship: n("lentShip"), ..ShipHolder::default() }
}

fn px(v: &Value) -> Option<(f64, f64)> {
    (!v.is_null()).then(|| (f(&v["x"]), f(&v["y"])))
}

fn pos(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

fn boarding(b: &Boarding) -> Value {
    json!({ "mapPixel": { "x": b.map_pixel.0, "y": b.map_pixel.1 }, "pos": pos(b.pos), "compensationFree": b.compensation_free })
}

fn kind_counts(c: &std::collections::BTreeMap<tp::PackKind, usize>) -> Value {
    Value::Object(tp::PackKind::ALL.iter().map(|k| (k.name().to_string(), json!(c[k]))).collect())
}

#[test]
fn sw_ship_matches_js() {
    check("sw_ship.json", 110, |name, a| match name {
        "shipTransition" => {
            let p = holder(&a[0]);
            let mp = px(&a[1]);
            let board = (a[2] == Value::Bool(true)).then_some(Boarding {
                map_pixel: (3.0, 4.0),
                pos: [1.0, 2.0, 3.0],
                compensation_free: true,
            });
            let t = sh::ship_transition(&p, board.as_ref(), mp).map(|t| {
                let rep = match t.reposition {
                    Reposition::None => "None",
                    Reposition::RandomStartMarker => "RandomStartMarker",
                    Reposition::DirectionFromStartMarker => "DirectionFromStartMarker",
                };
                json!({
                    "go": { "x": t.go.0, "y": t.go.1 }, "reposition": rep,
                    "restore": t.restore.as_ref().map(boarding), "boardShipPosition": u8::from(t.remember_position), "mode": "Foot",
                })
            });
            json!([sh::is_on_ship(&p, board.is_some(), mp), t])
        }
        "isShipAvailable" => json!(sh::is_ship_available(a[0] == Value::Bool(true), a[1] == Value::Bool(true), None)),
        "shipMemory" => {
            let comp = f(&a[0]);
            let m = sh::ship_memory((1.0, 2.0), [1.0, 2.0, 3.0], comp);
            let raw = Boarding { compensation_free: false, ..m.clone() };
            json!([
                boarding(&m),
                sh::ship_restore_pos(Some(&m), comp + 1.0).map(pos),
                sh::ship_restore_pos(Some(&raw), comp).map(pos),
                sh::ship_restore_pos(None, comp).map(pos)
            ])
        }
        "classifyPackFile" => {
            json!(tp::classify_pack_file(a[0].as_str().unwrap()).map(|(k, n)| json!({ "kind": k.name(), "name": n })))
        }
        "packContents" => {
            let l: Vec<String> = a[0].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect();
            let (files, counts) = tp::pack_contents(&l);
            let files: Vec<Value> =
                files.iter().map(|f| json!({ "kind": f.kind.name(), "name": f.name, "path": f.path })).collect();
            json!([
                { "files": files, "counts": kind_counts(&counts) },
                tp::is_translation_pack(&counts),
                tp::pack_name_of(&l, "Translation pack"),
                tp::pack_name_of(&l, "zip")
            ])
        }
        _ => panic!("unknown case {name}"),
    });
}
