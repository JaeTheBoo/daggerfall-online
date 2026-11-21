//! src/systems/survival/temperature.js temperatureBreakdown and hourBand against the JS: conformance/fixtures/rulese/scenes_temperature.json.

mod common;

use dfo_rulese::scenes::temperature as t;
use dfo_travel::felt::Felt;
use serde_json::{json, Map, Value};

fn felt(v: &Value) -> Felt {
    let n = |k: &str| common::f(&v[k]);
    Felt {
        natural: 0.0,
        nat_temp: 0.0,
        own: 0.0,
        felt: 0.0,
        abs: 0.0,
        air: 0.0,
        clothes: n("clothes"),
        clothes_dry: n("clothesDry"),
        armour: n("armour"),
        metal: n("metal"),
        race: n("race"),
        water: n("water"),
        fire: n("fire"),
        cloak: false,
        hood: false,
        wet: n("wet"),
        world_resist: n("worldResist"),
        dungeon: n("dungeon"),
        naked: n("naked"),
        water_cools: n("waterCools"),
        degrees: n("degrees"),
        wet_gain: 0.0,
    }
}

#[test]
fn breakdown() {
    common::check("scenes_temperature.json", 310, |name, a| match name {
        "hourBand" => json!(t::hour_band(if a[0].is_null() { None } else { Some(common::f(&a[0])) })),
        "temperatureBreakdown" => {
            let e = &a[0];
            let b = |k: &str| e.get(k).and_then(Value::as_bool).unwrap_or(false);
            let env = t::BreakdownEnv {
                climate: e["climateIndex"].as_i64().unwrap(),
                month: e.get("month").map_or(0.0, common::f),
                hour: e.get("hour").map(common::f),
                weather: e["weather"].as_str().unwrap().into(),
                inside_building: b("insideBuilding"),
                inside_dungeon: b("insideDungeon"),
                castle: b("castle"),
            };
            let temp = (!a[1].is_null()).then(|| felt(&a[1]));
            let rows = t::temperature_breakdown(&env, temp.as_ref());
            Value::Array(
                rows.into_iter()
                    .map(|r| {
                        let mut m = Map::new();
                        m.insert("key".into(), json!(r.key));
                        m.insert("label".into(), json!(r.label));
                        m.insert("value".into(), common::num(r.value));
                        if let Some(n) = r.note {
                            m.insert("note".into(), json!(n));
                        }
                        Value::Object(m)
                    })
                    .collect(),
            )
        }
        _ => panic!("unknown case {name}"),
    });
}
