//! Bad input the fixtures do not carry, held to what the JS answers for it.

use serde_json::json;

use dfo_sysa::champions::apply_champion;
use dfo_sysa::enemy_spells::enemy_spell_indices;

#[test]
fn a_caster_with_no_level_casts_nothing_and_a_null_level_reads_row_0() {
    let caster = |lv: Option<serde_json::Value>| {
        let mut e = json!({ "isClass": true, "basics": { "castsMagic": true } });
        if let Some(lv) = lv {
            e["level"] = lv;
        }
        e
    };
    // `ENEMY_CLASS_SPELLS[NaN] ?? []`
    assert!(enemy_spell_indices(Some(&caster(None)), None, &[]).is_empty());
    // `null / 3` is 0: the first row
    let row0 = enemy_spell_indices(Some(&caster(Some(json!(0)))), None, &[]);
    assert_eq!(enemy_spell_indices(Some(&caster(Some(json!(null)))), None, &[]), row0);
}

#[test]
fn a_swift_champion_with_stats_that_are_no_object_does_not_panic() {
    let mut e = json!({ "level": 5, "stats": [] });
    apply_champion(&mut e, 2.0, true);
}
