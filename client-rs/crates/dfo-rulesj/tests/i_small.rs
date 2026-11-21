//! The small uncited files' rules against the JS (conformance/dfo-rulesj/i_small.mjs): the location key, the Imperial
//! City's fabric sites, Immersive Travel's gates, the billboard registry's run, the atlas over the fixture's stub roll,
//! the staff lines and the Broker's rows.
mod common;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_powers::staff::commands::StaffCommand;
use dfo_powers::staff::glow::GlowCommand;
use dfo_rulesj::billboard_xml::BillboardXml;
use dfo_rulesj::broker_insignia::insignia_row_of;
use dfo_rulesj::imperial_fabric_sites::{fabric_slice_sites, FABRIC_DONOR_MARKED, FABRIC_SLICE_SETS};
use dfo_rulesj::location_key::{
    location_key_of, KeyBuilding, BUILDING_KEY_BITS, DIVINE_KEY_BITS, GUILD_HALL, GUILD_KEY_BITS, TEMPLE,
    TEMPLE_ORDER_DIVINE,
};
use dfo_rulesj::staff_tp::{parse_staff_line, staff_help_lines, staff_tp_places, StaffLine};
use dfo_rulesj::tamriel_atlas::{TamrielAtlas, ATLAS_TILE, ATLAS_TILES_KEPT};
use dfo_rulesj::travel_gates::{
    gate_appends, has_carriage_gate, it_gate_file, lay_gate_records, GateAppends, IT_GATE_FRAMES,
};

fn table<T: Copy + Into<Value>>(t: &[(i64, T)]) -> Value {
    Value::Object(t.iter().map(|(k, v)| (k.to_string(), (*v).into())).collect())
}
fn opt_i(v: &Value) -> Option<i64> {
    (!v.is_null()).then(|| f(v) as i64)
}
fn appends_json(a: &GateAppends) -> Value {
    json!({ "Misc3dObjectRecords": a.misc3d, "MiscFlatObjectRecords": a.misc_flat })
}
fn appends_of(v: &Value) -> GateAppends {
    let l = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    GateAppends { misc3d: l("Misc3dObjectRecords"), misc_flat: l("MiscFlatObjectRecords") }
}
fn staff_json(c: &StaffCommand) -> Value {
    use StaffCommand as C;
    match c {
        C::TpPlace(p) => json!({ "cmd": "tp", "place": p }),
        C::TpPixel { px, py } => json!({ "cmd": "tp", "px": num(*px), "py": num(*py) }),
        C::TpPlayer(p) => json!({ "cmd": "tp", "player": p }),
        C::Tpa(p) => json!({ "cmd": "tpa", "player": p }),
        C::God(on) => json!({ "cmd": "god", "on": on }),
        C::Fly(on) => json!({ "cmd": "fly", "on": on }),
        C::Heal => json!({ "cmd": "heal" }),
        C::Pos => json!({ "cmd": "pos" }),
        C::Staff => json!({ "cmd": "staff" }),
        C::RelayList => json!({ "cmd": "relay" }),
        C::Relay { k, v } => json!({ "cmd": "relay", "k": k, "v": v }),
        C::Error(e) => json!({ "error": e }),
    }
}

#[test]
fn i_small() {
    check("i_small.json", 800, |name, a| match name {
        "locationKeyConsts" => json!({ "divine": table(&DIVINE_KEY_BITS), "order": table(&TEMPLE_ORDER_DIVINE),
            "building": table(&BUILDING_KEY_BITS), "guild": table(&GUILD_KEY_BITS), "temple": TEMPLE, "guildHall": GUILD_HALL }),
        "locationKeyOf" => {
            let bs: Vec<KeyBuilding> = a[0]
                .as_array()
                .map(|l| {
                    l.iter()
                        .map(|b| KeyBuilding {
                            building_type: b.get("buildingType").and_then(opt_i_ref),
                            faction_id: b.get("factionId").and_then(opt_i_ref),
                        })
                        .collect()
                })
                .unwrap_or_default();
            json!(location_key_of(&bs))
        }
        "fabricTables" => json!({ "marked": FABRIC_DONOR_MARKED.to_vec(), "slices": FABRIC_SLICE_SETS.len() }),
        "fabricSliceSites" => fabric_slice_sites(f(&a[0]) as i64)
            .iter()
            .map(|s| json!({ "buildingType": s.building_type, "factionId": s.faction_id }))
            .collect(),
        "gateFrames" => Value::Object(
            IT_GATE_FRAMES.iter().map(|(k, at, out)| (k.to_string(), json!({ "at": at, "out": out }))).collect(),
        ),
        "hasCarriageGate" => {
            let names: Vec<Option<String>> =
                a[0].as_array().map(|l| l.iter().map(|n| n.as_str().map(String::from)).collect()).unwrap_or_default();
            json!(has_carriage_gate(&names))
        }
        "gateFile" => json!(it_gate_file(a[0].as_str().unwrap())),
        "gateAppends" => appends_json(&gate_appends(a[0].as_array().unwrap(), a[1].as_object())),
        "layGateRecords" => lay_gate_records(&a[0], &appends_of(&a[1])),
        "billboardRun" => {
            let flags: Rc<RefCell<HashMap<String, bool>>> =
                Rc::new(RefCell::new(["a", "b", "c"].iter().map(|k| (k.to_string(), true)).collect()));
            let mut reg = BillboardXml::default();
            let mut log = Vec::new();
            for op in a[0].as_array().unwrap() {
                match op[0].as_str().unwrap() {
                    "register" => {
                        let v = op[1].as_str().unwrap().to_string();
                        let fl = flags.clone();
                        let key = v.clone();
                        reg.register(&v, a[1][&v].clone(), Box::new(move || fl.borrow()[&key]));
                        log.push(json!(reg.generation));
                    }
                    "unregister" => {
                        reg.unregister(op[1].as_str().unwrap());
                        log.push(json!(reg.generation));
                    }
                    "flip" => {
                        let k = op[1].as_str().unwrap().to_string();
                        let was = flags.borrow()[&k];
                        flags.borrow_mut().insert(k, !was);
                        log.push(Value::Null);
                    }
                    _ => {
                        let (ar, rc) = (opt_i(&op[1]), opt_i(&op[2]));
                        let sz =
                            |s: Option<(f64, f64)>| s.map_or(Value::Null, |(w, h)| json!({ "w": num(w), "h": num(h) }));
                        log.push(json!([
                            reg.scale_of(ar, rc).cloned(),
                            reg.scale(ar, rc).map(|(x, y)| json!({ "x": num(x), "y": num(y) })),
                            sz(reg.apply(ar, rc, Some((10.0, 4.0)))),
                            sz(reg.apply(ar, rc, None)),
                        ]));
                    }
                }
            }
            Value::Array(log)
        }
        "atlasRun" => {
            assert_eq!((f(&a[0]) as i64, f(&a[1]) as usize), (ATLAS_TILE, ATLAS_TILES_KEPT));
            let asked = Rc::new(RefCell::new(0u64));
            let n = asked.clone();
            let mut atlas = TamrielAtlas::new(move |x: i64, y: i64| {
                *n.borrow_mut() += 1;
                let h = ((x as i32).wrapping_mul(73_856_093) ^ (y as i32).wrapping_mul(19_349_663)) as u32;
                h.is_multiple_of(41).then(|| (i64::from(h % 8), format!("P{x}_{y}")))
            });
            let mut out = Vec::new();
            for q in a[2].as_array().unwrap() {
                let before = *asked.borrow();
                let got =
                    atlas.places_in(f(&q[0]) as i64, f(&q[1]) as i64, f(&q[2]) as i64, f(&q[3]) as i64, &f(&q[4]));
                let got: Vec<Value> =
                    got.iter().map(|p| json!({ "x": p.x, "y": p.y, "type": p.kind, "name": p.name })).collect();
                out.push(json!([got, atlas.tiles_kept(), *asked.borrow() - before]));
            }
            Value::Array(out)
        }
        "parseStaffLine" => match parse_staff_line(a[0].as_str().unwrap(), a[1] == true, a[2] == true) {
            None => Value::Null,
            Some(StaffLine::Pixel { px, py }) => json!({ "cmd": "tp", "px": num(px), "py": num(py) }),
            Some(StaffLine::Glow(GlowCommand::Set(w))) => json!({ "cmd": "glow", "word": w }),
            Some(StaffLine::Glow(GlowCommand::Error(e))) => json!({ "error": e }),
            Some(StaffLine::Staff(c)) => staff_json(&c),
        },
        "staffHelpLines" => json!(staff_help_lines()),
        "staffTpPlaces" => {
            let index: Vec<(String, String)> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| (e[0].as_str().unwrap().into(), e[1]["name"].as_str().unwrap().into()))
                .collect();
            let stood: Vec<(String, i64, i64)> = a[1]
                .as_array()
                .map(|l| {
                    l.iter()
                        .map(|s| (s["name"].as_str().unwrap().into(), f(&s["bx"]) as i64, f(&s["by"]) as i64))
                        .collect()
                })
                .unwrap_or_default();
            let reg: Vec<(String, i64, i64, i64)> = a[2]
                .as_array()
                .map(|l| {
                    l.iter()
                        .map(|s| {
                            let n = |k: &str| f(&s[k]) as i64;
                            (s["name"].as_str().unwrap().into(), n("px"), n("py"), n("theatre"))
                        })
                        .collect()
                })
                .unwrap_or_default();
            staff_tp_places(&index, &stood, &reg)
                .iter()
                .map(|p| json!({ "name": p.name, "px": num(p.px), "py": num(p.py) }))
                .collect()
        }
        "insigniaRowOf" => {
            let words = a[2].as_str().map(String::from);
            insignia_row_of(&a[0], &a[1], &|_, _| words.clone())
        }
        _ => panic!("unknown case {name}"),
    });
}

fn opt_i_ref(v: &Value) -> Option<i64> {
    opt_i(v)
}
