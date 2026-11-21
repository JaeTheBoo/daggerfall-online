//! src/systems/spell/spellActs.js against the JS: conformance/fixtures/rulesc/a_spell_acts.json.

mod common;

use dfo_rulesc::systems::spell::acts as s;
use serde_json::{json, Map, Value};

fn book() -> Value {
    json!([
        { "index": 3, "name": "Fireball", "icon": 4, "effects": [] },
        { "index": -7, "name": "Mine", "custom": false, "noIcon": true },
        null,
        { "index": -100003, "name": "Ready" },
        0
    ])
}

fn fields(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

#[test]
fn spell_acts() {
    common::check("a_spell_acts.json", 60, |name, a| match name {
        "editSpell" => {
            let mut entity = json!({ "spells": book() });
            let before = s::spell_edit_refusal(&entity, &a[0]);
            let got = s::edit_spell(&mut entity, &a[0]);
            json!([before, { "ok": got.ok, "text": got.text }, entity["spells"]])
        }
        "editNoBook" => json!(s::spell_edit_refusal(&a[0], &a[1])),
        "editBookSpell" => {
            let none = s::edit_book_spell(None, 0, &fields(json!({ "name": "x" }))).cloned();
            let empty = s::edit_book_spell(Some(&mut vec![]), 0, &fields(json!({ "name": "x" }))).cloned();
            let mut l = vec![json!({ "a": 1, "custom": false, "b": 2 })];
            s::edit_book_spell(Some(&mut l), 0, &fields(json!({ "b": 3, "c": 4 })));
            json!([none, empty, l])
        }
        "nextMadeIndex" => common::num(s::next_made_index(&a[0])),
        "madeRows" => json!(s::made_rows(&a[0])),
        "curseBookOf" => {
            let grant = (!a[1].is_null()).then(|| s::CurseGrant {
                tag: a[1]["tag"].as_str().unwrap().into(),
                ids: a[1]["ids"].as_array().unwrap().iter().map(common::f).collect(),
                spells: a[1]["spells"].as_array().unwrap().clone(),
            });
            let spells = if a[0].is_null() { json!("x") } else { a[0].clone() };
            let mut entity = json!({ "spells": spells });
            let got = s::curse_book_of(&entity, grant.as_ref());
            s::curse_spells(&mut entity, grant.as_ref());
            assert_eq!(entity["spells"], Value::Array(got.clone()));
            Value::Array(got)
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn identify_refund_prices_the_effect_alone() {
    use dfo_magic::record::{SpellEffect, SpellRecord};
    use dfo_rulesc::systems::spell::identify_refund::identify_refund;
    let fx = |t: f64| SpellEffect { kind: t, ..SpellEffect::default() };
    let spell = SpellRecord { effects: vec![fx(1.0), fx(40.0)], range_type: 2.0, ..SpellRecord::default() };
    let per_effect = |s: &SpellRecord| s.effects.len() as f64 * 3.0 + s.range_type;
    assert_eq!(identify_refund(&spell, &fx(40.0), &per_effect), 5.0);
    assert_eq!(identify_refund(&spell, &fx(40.0), &|s: &SpellRecord| s.effects[0].kind), 40.0);
    assert!(identify_refund(&spell, &fx(40.0), &|_: &SpellRecord| f64::NAN).is_nan());
}
