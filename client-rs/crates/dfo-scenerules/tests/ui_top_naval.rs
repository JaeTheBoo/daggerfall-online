//! The captain's page, the deck plan and the armour card against the JS: fixtures/scenerules/ui_top_naval.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::top::armour_card::*;
use dfo_scenerules::ui::top::captain_page::*;
use dfo_scenerules::ui::top::deck_plan_window::*;
use serde_json::{json, Value};

fn meter(m: Option<Meter>) -> Value {
    m.map_or(Value::Null, |m| json!({ "now": num(m.now), "max": num(m.max), "label": m.label }))
}

#[test]
fn ui_top_naval_matches_js() {
    let mut fits: Vec<(u32, String)> = Vec::new();
    let walkable = |x: f64, z: f64| x.abs() <= 2.0 && (-5.0..=5.0).contains(&z);
    let footprint = |m: u32| match m {
        41815 => Some([1.0, 0.6]),
        41816 => Some([0.4, 0.4]),
        _ => None,
    };
    let others = [Placed { m: 41815, x: 0.0, z: 0.0, yaw: 0.0 }, Placed { m: 41816, x: 1.5, z: 3.0, yaw: 4.0 }];
    let table = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect::<Vec<_>>();
    check("ui_top_naval.json", 200, |name, a| match name {
        "perkWords" => json!(perk_words(&a[0])),
        "standingMeter" => {
            let at = if a[2].is_null() { f64::NEG_INFINITY } else { f(&a[2]) };
            meter(Some(standing_meter(f(&a[0]), a[1].as_u64().unwrap() as usize, at)))
        }
        "levelMeter" => meter(level_meter(&a[0])),
        "starKindWords" => json!(star_kind_words(a[0].as_str().unwrap(), a[1].as_str().unwrap_or(""))),
        "starStatWords" => json!(star_stat_words(a[0].as_str().unwrap(), f(&a[1]))),
        "skySummary" => Value::Array(
            sky_summary(&a[0])
                .into_iter()
                .map(|(k, text, neg)| json!({ "key": k, "text": text, "neg": neg }))
                .collect(),
        ),
        "fittings" => {
            fits = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| (r[0].as_u64().unwrap() as u32, r[1].as_str().unwrap().into()))
                .collect();
            Value::Null
        }
        "fittingName" => {
            let refs: Vec<(u32, &str)> = fits.iter().map(|(m, k)| (*m, k.as_str())).collect();
            json!(fitting_name(a[0].as_u64().unwrap() as u32, &refs))
        }
        "fittingCorners" => {
            let c = fitting_corners(f(&a[0]), f(&a[1]), f(&a[2]), [f(&a[3][0]), f(&a[3][1])]);
            json!(c.map(|p| p.map(num)))
        }
        "placeRefusal" => {
            let me = (!a[1].is_null()).then(|| Placed {
                m: a[1]["m"].as_u64().unwrap() as u32,
                x: 0.0,
                z: 0.0,
                yaw: f(&a[1]["yaw"]),
            });
            json!(place_refusal(&walkable, [f(&a[0][0]), f(&a[0][1])], &others, me.as_ref(), &footprint))
        }
        "partNames" => json!(PART_NAMES),
        "struckCounts" => json!(struck_counts(&table(&a[0])).map(num)),
        "overallArmour" => {
            let parts: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            num(overall_armour(&parts, &table(&a[1])))
        }
        "tenth" => num(tenth(f(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
