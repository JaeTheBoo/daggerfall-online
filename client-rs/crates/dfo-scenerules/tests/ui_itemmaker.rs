//! The item maker window's rules against the JS: conformance/fixtures/scenerules/ui_itemmaker.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::top::item_maker_window::{
    ench_content_h, gold_discount_pct, item_maker_filter, picks, row_layout, MakerLaw,
};
use serde_json::json;

#[test]
fn ui_itemmaker_matches_js() {
    check("ui_itemmaker.json", 130, |name, a| match name {
        "filter" => json!(item_maker_filter(
            &a[0],
            a[1].as_str().unwrap(),
            a[2].as_bool().unwrap(),
            MakerLaw { kept: a[3].as_bool().unwrap(), refused: a[4].as_bool().unwrap() }
        )),
        "discount" => num(gold_discount_pct(a[0].as_f64())),
        "rowLayout" => {
            let counts: Vec<usize> = a[0].as_array().unwrap().iter().map(|n| f(n) as usize).collect();
            json!([
                row_layout(&counts, f(&a[1])).into_iter().map(|(y, h)| json!([num(y), num(h)])).collect::<Vec<_>>(),
                num(ench_content_h(&counts))
            ])
        }
        "picks" => {
            let ids = |v: &serde_json::Value| v.as_array().unwrap().iter().map(|x| f(x) as usize).collect::<Vec<_>>();
            json!(picks(&[0usize, 1, 2, 3], &ids(&a[0]), &ids(&a[1])))
        }
        _ => panic!("unknown case {name}"),
    });
}
