//! Every BSA in ARENA2 reads to the same directory and record bytes as src/formats/bsaFile.js.
mod common;
use dfo_assets::bsa::BsaFile;

#[test]
fn every_bsa_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("bsa") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    for (name, want) in fx.as_object().unwrap() {
        let bytes = common::read_arena2(&arena2, name);
        let f = BsaFile::new(&bytes).unwrap();
        assert_eq!(f.directory_type() as u64, want["directoryType"].as_u64().unwrap(), "{name}");
        assert_eq!(f.directory_start() as u64, want["directoryStart"].as_u64().unwrap(), "{name}");
        let we = want["entries"].as_array().unwrap();
        assert_eq!(f.count(), we.len(), "{name}");
        for (i, w) in we.iter().enumerate() {
            let e = &f.entries()[i];
            assert_eq!(e.name, w["name"].as_str().unwrap(), "{name}#{i}");
            assert_eq!(e.size as i64, w["size"].as_i64().unwrap(), "{name}#{i}");
            assert_eq!(e.position as i64, w["position"].as_i64().unwrap(), "{name}#{i}");
            assert_eq!(common::fnv(f.record(i).unwrap()), w["hash"].as_str().unwrap(), "{name}#{i}");
        }
    }
}
