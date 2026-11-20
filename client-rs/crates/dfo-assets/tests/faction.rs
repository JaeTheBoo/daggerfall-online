//! FACTION.TXT parses to the same factions as src/formats/factionFile.js (conformance/assets/faction.mjs).
mod common;
mod restcommon;
use dfo_assets::faction::FactionFile;

#[test]
fn faction_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("faction") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let f = FactionFile::load(&common::read_arena2(&arena2, "FACTION.TXT")).unwrap();
    restcommon::same_as("factions", &f.factions, &fx["factions"]);
    for pair in fx["names"].as_array().unwrap() {
        let name = pair[0].as_str().unwrap();
        assert_eq!(f.faction_id(name) as i64, pair[1].as_i64().unwrap(), "{name}");
    }
    assert_eq!(f.faction_id("no such faction"), -1);
}
