//! Holds `picture.rs` to the JS: `conformance/itemart.fixture.mjs` writes `inventoryItemImage`'s answer for every
//! template the item law knows, in each of its groups, a handful of items each, for every race and both genders.

use std::path::PathBuf;

use dfo_items::picture::{inventory_item_image, Identity};
use dfo_items::{Item, Rri, TemplateBook};
use serde_json::Value;

fn num(x: f64) -> Value {
    if x.is_finite() {
        dfo_items::js::number(x)
    } else {
        Value::Null
    }
}

#[test]
fn every_template_draws_the_picture_the_js_draws() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/itemart/choices.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs itemart)", p.display()));
    let fx: Value = serde_json::from_str(&text).unwrap();
    let who: Vec<Identity> = fx["identities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| Identity { female: i["female"].as_bool().unwrap(), morphology: i["morphology"].as_i64().unwrap() })
        .collect();
    let book = TemplateBook::embedded(true);
    let rri = Rri::default();
    let cases = fx["cases"].as_array().unwrap();
    assert!(cases.len() > 1000, "too few cases: {}", cases.len());
    let mut bad = Vec::new();
    for c in cases {
        let item = Item::from_value(&c["item"]).unwrap();
        for (id, want) in who.iter().zip(c["want"].as_array().unwrap()) {
            let got = inventory_item_image(&item, &book, &rri, *id).map_or(Value::Null, |g| {
                Value::from(vec![
                    num(g.archive),
                    num(g.record),
                    num(g.dye),
                    g.dye_target.map_or(Value::Null, Value::from),
                ])
            });
            let same = match (&got, want) {
                (Value::Array(a), Value::Array(b)) => a.iter().zip(b).all(|(x, y)| x.as_f64() == y.as_f64()),
                _ => got == *want,
            };
            if !same {
                bad.push(format!("{} {:?}: got {got} want {want}", c["item"], id));
            }
        }
    }
    assert!(bad.is_empty(), "{} differ, first: {:#?}", bad.len(), &bad[..bad.len().min(8)]);
}
