//! SPELLS.STD and MAGIC.DEF read the same records as src/formats/spellsStd.js and src/formats/magicDef.js
//! (conformance/assets/spells.mjs).
mod common;
mod restcommon;
use dfo_assets::spells::{read_magic_def, read_spell_record, read_spells_std, spells_by_index, SPELL_RECORD_SIZE};
use serde_json::json;

#[test]
fn spells_and_magic_items_match_the_js_readers() {
    let Some((arena2, fx)) = common::fixture("spells") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let std = common::read_arena2(&arena2, "SPELLS.STD");
    let spells = read_spells_std(&std);
    restcommon::same_as("spells", &spells, &fx["spells"]);
    let raw: Vec<_> =
        (0..std.len() / SPELL_RECORD_SIZE).map(|i| read_spell_record(&std, i * SPELL_RECORD_SIZE)).collect();
    restcommon::same_as("raw", &raw, &fx["raw"]);
    let by_index: Vec<_> = spells_by_index(&spells).into_iter().map(|(i, s)| json!([i, s.name])).collect();
    restcommon::same_as("byIndex", &by_index, &fx["byIndex"]);
    assert!(fx.get("short").unwrap().is_null() && read_spell_record(&std[..SPELL_RECORD_SIZE - 1], 0).is_none());
    assert!(fx.get("gated").unwrap().is_null() && read_spell_record(&[0xff; SPELL_RECORD_SIZE], 0).is_none());
    assert!(read_spell_record(&std, usize::MAX).is_none());
    let magic = read_magic_def(&common::read_arena2(&arena2, "MAGIC.DEF")).unwrap();
    restcommon::same_as("magic", &magic, &fx["magic"]);
}
