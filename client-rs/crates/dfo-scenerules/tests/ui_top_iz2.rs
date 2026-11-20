//! More rules of the files directly in src/ui against the JS: conformance/fixtures/scenerules/ui_top_iz2.json.

mod common;

use common::{check, f, num};
use dfo_items::item::Item;
use dfo_scenerules::ui::top::store_filter::{StoreFilter, StoreTests};
use dfo_scenerules::ui::top::{
    name_cone::*, pack_picker::*, revenant_stars_window::*, stats_card::*, tutorial_popup::*, use_magic_item_window::*,
};
use serde_json::{json, Value};

fn opt_v(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}
fn lines(v: Vec<RvnLine>, with_key: bool) -> Value {
    json!(v
        .into_iter()
        .map(|l| if with_key {
            json!({ "key": l.key, "text": l.text, "neg": l.neg })
        } else {
            json!({ "text": l.text, "neg": l.neg })
        })
        .collect::<Vec<_>>())
}
fn star(id: &str) -> Value {
    dfo_tail::revenant::stars::star_of(id).unwrap().to_value()
}

#[test]
fn ui_top_iz2_matches_js() {
    let mut goods = (Value::Null, Value::Null, Value::Null);
    check("ui_top_iz2.json", 900, |name, a| match name {
        "nameOffDeg" => {
            let view: Option<[f64; 16]> = a[0].as_array().map(|v| std::array::from_fn(|i| f(&v[i])));
            let p = a[1].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
            num(name_off_deg(view.as_ref(), p))
        }
        "nameConeTarget" => {
            let off = (!a[0].is_null()).then(|| f(&a[0]));
            num(name_cone_target(off, a[1] == json!(true)))
        }
        "nameConeStep" => num(name_cone_step(f(&a[0]), f(&a[1]), f(&a[2]))),
        "flipEdgeMs" => {
            let e = &a[1];
            num(flip_edge_ms(f(&a[0]), [f(&e[0]), f(&e[1]), f(&e[2]), f(&e[3])], f(&a[2]), f(&a[3])))
        }
        "keyWord" => json!(key_word(a[0].as_str().unwrap()).unwrap_or_else(|| a[1].as_str().unwrap().to_string())),
        "usableMagicItems" => {
            let pack: Vec<Option<Item>> = a[0].as_array().unwrap().iter().map(Item::from_value).collect();
            json!(usable_magic_items(&pack))
        }
        "packGoods" => {
            goods = (a[0].clone(), a[1].clone(), a[2].clone());
            Value::Null
        }
        "siftEntries" => {
            let items = goods.0.as_array().unwrap();
            let names = goods.1.as_array().unwrap();
            let rows = goods.2.as_array().unwrap();
            let at = |it: &Value, k: usize| rows[items.iter().position(|x| x == it).unwrap()][k].as_bool().unwrap();
            let is_material = |it: &Value| at(it, 0);
            let says_material = |it: &Value| at(it, 1);
            let name_of = |_: &Value| String::new();
            let tests = StoreTests { is_material: &is_material, says_material: &says_material, name_of: &name_of };
            let entries: Vec<PackEntry> =
                items.iter().zip(names).map(|(item, n)| PackEntry { item, name: n.as_str().unwrap() }).collect();
            let s = |k: &str| a[0][k].as_str().unwrap().to_string();
            let sift = StoreFilter { cat: s("cat"), rarity: s("rarity"), material: s("material"), query: s("query") };
            json!(sift_entries(&entries, &sift, &tests))
        }
        "rvnStarName" => json!(rvn_star_name(a[0].as_str().unwrap())),
        "rvnStarKindWords" => match &a[0] {
            Value::String(id) => json!(rvn_star_kind_words(Some(&star(id)))),
            v => json!(rvn_star_kind_words(opt_v(v))),
        },
        "rvnStarLines" => lines(rvn_star_lines(Some(&star(a[0].as_str().unwrap()))), false),
        "rvnStarStatWords" => json!(rvn_star_stat_words(a[0].as_str().unwrap(), f(&a[1]))),
        "rvnSkySummary" => lines(rvn_sky_summary(opt_v(&a[0])), true),
        "rvnStarRefusal" => json!(rvn_star_refusal(opt_v(&a[0]), a[1].as_str().unwrap(), f(&a[2]))),
        "rvnArtNote" => json!(rvn_art_note(opt_v(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
