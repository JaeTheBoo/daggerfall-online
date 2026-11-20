//! FLATS.CFG reads to the same flats, in the same order, as src/formats/flatsFile.js (conformance/assets/flats.mjs).
mod canon;
mod common;
use dfo_assets::flats::{flat_censored, flat_gender, FlatsFile};

#[test]
fn flats_match_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("flats") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let f = FlatsFile::load(&common::read_arena2(&arena2, "FLATS.CFG"), "FLATS.CFG").unwrap();
    let want = fx["flats"].as_array().unwrap();
    assert_eq!(f.count(), want.len());
    assert_eq!(f.count() as u64, fx["count"].as_u64().unwrap());
    for (got, w) in f.flats.iter().zip(want) {
        assert_eq!(
            (got.archive as i64, got.record as i64),
            (w["archive"].as_i64().unwrap(), w["record"].as_i64().unwrap())
        );
        assert_eq!(canon::canon_hash(got), w["hash"].as_str().unwrap(), "{w}");
        assert_eq!(flat_gender(&got.gender), w["gender"].as_str(), "{w}");
        assert_eq!(flat_censored(&got.gender), w["censored"].as_bool().unwrap(), "{w}");
        assert_eq!(f.flat(got.archive, got.record), Some(got));
    }
}
