//! PAINT.DAT reads the same records as src/formats/paintFile.js (conformance/assets/paint.mjs).
mod common;
use dfo_assets::paint::PaintFile;

#[test]
fn paint_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("paint") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, "PAINT.DAT");
    let f = PaintFile::new(&bytes);
    assert_eq!(f.data.len() as u64, fx["length"].as_u64().unwrap());
    let records = fx["records"].as_array().unwrap();
    for (i, h) in records.iter().enumerate() {
        assert_eq!(common::fnv(f.read(i as i64).unwrap()), h.as_str().unwrap(), "record {i}");
    }
    assert!(fx.get("pastEnd").unwrap().is_null() && f.read(records.len() as i64).is_none());
    assert!(fx.get("negative").unwrap().is_null() && f.read(-1).is_none());
}
