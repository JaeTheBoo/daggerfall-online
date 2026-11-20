//! Holds part a's looks and the Wardrobe to the JS: each case in conformance/fixtures/sysa/a_looks.json is
//! `[name, args, answer]`, written by conformance/sysa/a_looks.mjs.

mod common;

use common::{f, same};
use serde_json::{json, Value};

use dfo_items::ItemRules;
use dfo_sysa::appearances::{self as ap, Look, Wearer};

fn code(l: Option<&Look>) -> Value {
    l.map_or(Value::Null, |l| json!(l.code()))
}

fn run(rules: &ItemRules, name: &str, a: &[Value]) -> Value {
    match name {
        "ap.all" => json!(ap::all_looks()
            .iter()
            .map(|l| json!([l.code(), l.kind, ap::wardrobe_fee(rules, l), ap::look_name(rules, l), ap::look_style(l)]))
            .collect::<Vec<_>>()),
        "ap.kind" => json!(ap::kind_name(a[0].as_str().unwrap_or(""))),
        "ap.slot" => json!(ap::slot_name(f(&a[0]) as i64)),
        "ap.shop" => json!(ap::is_wardrobe_shop(a[0].as_f64())),
        "ap.piece" => {
            let it = &a[0];
            json!([
                code(ap::look_of_piece(it)),
                code(ap::appearance_of(it)),
                ap::piece_kind(it),
                ap::look_line(rules, it)
            ])
        }
        "ap.note" => {
            let mut e = a[0].clone();
            let groups: Vec<Value> = ap::look_groups(&e).iter().map(|g| json!([g.kind, g.held, g.total])).collect();
            let (held, total) = ap::looks_count(&e);
            let n = ap::note_held_looks(&mut e);
            json!([groups, [held, total], n, e.get("appearances").cloned().unwrap_or(Value::Null)])
        }
        "ap.wardrobe" => {
            let (e, mut item, look) = (&a[0], a[1].clone(), &a[2]);
            let who = Wearer { worn: a[3] == json!(true), gold: f(&a[4]) };
            let slots = e["equip"]["slots"].as_array().cloned().unwrap_or_default();
            let pieces: Vec<Value> = ap::wardrobe_pieces(&slots).into_iter().map(|(s, k)| json!([s, k])).collect();
            let for_piece: Vec<String> = ap::looks_for_piece(e, &item).iter().map(|l| l.code()).collect();
            let refusal = ap::wear_refusal(rules, e, who, &item, Some(look));
            let w = ap::wear_appearance(rules, e, who, &mut item, Some(look));
            let after_wear = item.clone();
            let cleared = ap::clear_appearance(who.worn, &mut item);
            let (ok, why) = match cleared {
                Ok(()) => (true, None),
                Err(r) => (false, Some(r)),
            };
            json!([pieces, for_piece, refusal, [w.ok, w.reason, w.fee], after_wear, [ok, why], item])
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn looks_match_the_js() {
    let rules = ItemRules::default();
    let all = common::cases("a_looks.json");
    assert!(all.len() >= 1000, "a_looks.json shrank: {}", all.len());
    let mut failed = Vec::new();
    let mut refused_gold = 0;
    let mut worn_ok = 0;
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap_or(""), c[1].as_array().cloned().unwrap_or_default(), &c[2]);
        let got = run(&rules, name, &a);
        if name == "ap.wardrobe" {
            refused_gold += usize::from(want[2] == json!("gold"));
            worn_ok += usize::from(want[3][0] == json!(true));
        }
        if name == "ap.all" {
            // one line a look, so a miss names the look
            let (g, w) = (got.as_array().cloned().unwrap_or_default(), want.as_array().cloned().unwrap_or_default());
            assert_eq!(g.len(), w.len(), "the catalogue's size");
            for (g, w) in g.iter().zip(&w) {
                if !same(g, w) && failed.len() < 8 {
                    failed.push(format!("look\n  js:   {w}\n  rust: {g}"));
                }
            }
            continue;
        }
        if !same(&got, want) && failed.len() < 8 {
            failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::from(a)));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
    assert!(
        worn_ok > 5 && refused_gold > 0,
        "too few looks laid to prove the Wardrobe: {worn_ok} worn, {refused_gold} short of gold"
    );
}
