//! src/systems/spell/spellEffects.js's readers against the JS: conformance/fixtures/rulesf/b_spell_effects.json.

mod common;

use dfo_rulesf::systems::spell::spell_effects as se;
use serde_json::{json, Map, Value};

#[test]
fn spell_effects_match_js() {
    common::check("b_spell_effects.json", 500, |name, a| match name {
        "STAT_SUBGROUPS" => json!(se::STAT_SUBGROUPS),
        "PORTED_KEYS" => {
            let mut k = se::ported_keys();
            k.sort_unstable();
            json!(k)
        }
        "groups" => json!(se::spell_maker_groups()),
        "subgroups" => {
            json!(se::spell_maker_subgroups(a[0].as_str().unwrap()).iter().map(|e| e.key.as_str()).collect::<Vec<_>>())
        }
        "byKey" => json!(se::effect_by_key(a[0].as_str().unwrap()).map(|e| e.key.as_str())),
        "dfuKey" => json!(se::dfu_effect_key_of(a[0].as_f64(), a[1].as_f64())),
        "book" => json!(se::spell_book_description_id(a[0].as_str().unwrap())),
        "maker" => json!(se::spell_maker_description_id(a[0].as_str().unwrap())),
        "port" => json!(se::port_effect_description(a[0].as_str().unwrap())),
        "settings" => {
            let e = Some(&a[0]).filter(|v| !v.is_null());
            let s: Map<String, Value> = se::SETTING_NAMES
                .iter()
                .zip(se::classic_effect_settings(e))
                .map(|(k, v)| ((*k).into(), json!(v)))
                .collect();
            let m: Map<String, Value> =
                se::effect_macro_source(e).into_iter().map(|(k, v)| (k.into(), json!(v))).collect();
            json!([s, m])
        }
        _ => panic!("{name}"),
    });
}
