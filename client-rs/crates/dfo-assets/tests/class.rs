//! Every CLASS##.CFG reads the same career as src/formats/classFile.js (conformance/assets/class.mjs).
mod common;
mod restcommon;

#[test]
fn every_class_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("class") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    assert_eq!(fx.as_object().unwrap().len(), 19);
    for (name, want) in fx.as_object().unwrap() {
        let career = dfo_assets::class::read_class(&common::read_arena2(&arena2, name)).unwrap();
        restcommon::same_as(name, &career, want);
    }
    assert!(dfo_assets::class::read_class(&[0; 73]).is_err());
}
