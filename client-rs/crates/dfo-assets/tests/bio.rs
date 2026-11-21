//! BIO.DAT, RUMOR.DAT and every BIOG##T#.TXT read the same as src/formats/bioFile.js, src/formats/rumorFile.js and src/formats/biogFile.js
//! (conformance/assets/bio.mjs).
mod common;
mod restcommon;
use dfo_assets::{bio, cstr::latin1, rumor};

#[test]
fn bio_biog_and_rumors_match_the_js_readers() {
    let Some((arena2, fx)) = common::fixture("bio") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    restcommon::same_as("bio", &bio::read_bio(&common::read_arena2(&arena2, "BIO.DAT")), &fx["bio"]);
    let biogs = fx["biog"].as_object().unwrap();
    assert_eq!(biogs.len(), 18);
    for (name, want) in biogs {
        let text = latin1(&common::read_arena2(&arena2, name));
        restcommon::same_as(name, &bio::parse_biog(&text, name[4..6].parse().unwrap()), want);
    }
    let rumors = rumor::read_rumors(&common::read_arena2(&arena2, "RUMOR.DAT"));
    if fx["rumors"].get("error").is_some() {
        assert!(rumors.is_err());
        return;
    }
    let got: Vec<_> = rumors
        .unwrap()
        .iter()
        .map(|r| {
            let mut v = serde_json::to_value(r).unwrap();
            v["rumorText"] = common::fnv(&r.rumor_text).into();
            v
        })
        .collect();
    restcommon::same_as("rumors", &got, &fx["rumors"]);
}
