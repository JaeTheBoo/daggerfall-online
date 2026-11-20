//! Every *.PAL and *.COL in ARENA2 loads to the same buffer as src/formats/dfPalette.js.
mod common;
use dfo_assets::palette::DfPalette;

#[test]
fn every_palette_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("palette") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    assert!(!fx.as_object().unwrap().is_empty());
    for (name, want) in fx.as_object().unwrap() {
        let mut p = DfPalette::new();
        let loaded = p.load(&common::read_arena2(&arena2, name), name).is_ok();
        assert_eq!(loaded, want["loaded"].as_bool().unwrap(), "{name}");
        assert_eq!(p.header_length() as u64, want["headerLength"].as_u64().unwrap(), "{name}");
        assert_eq!(common::fnv(p.buffer()), want["hash"].as_str().unwrap(), "{name}");
    }
}
