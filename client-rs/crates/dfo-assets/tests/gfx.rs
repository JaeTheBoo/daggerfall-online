//! SCRL00I0.GFX and SCRL01I0.GFX decode to the same frames as src/formats/gfxFile.js (conformance/assets/gfx.mjs).
mod common;
use dfo_assets::gfx::GfxFile;

#[test]
fn every_gfx_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("gfx") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let mut seen = 0;
    for (name, want) in fx.as_object().unwrap() {
        if let Some(n) = name.strip_prefix("gate:") {
            assert_eq!(GfxFile::load(&[], n).unwrap().is_some(), want.as_bool().unwrap());
            continue;
        }
        seen += 1;
        let f = GfxFile::load(&common::read_arena2(&arena2, name), name).unwrap().unwrap();
        assert_eq!(f.frame_count as i64, want["frameCount"].as_i64().unwrap());
        assert_eq!(f.width as i64, want["width"].as_i64().unwrap());
        assert_eq!(f.height as i64, want["height"].as_i64().unwrap());
        assert_eq!(f.pixel_data_length as i64, want["pixelDataLength"].as_i64().unwrap());
        let frames = want["frames"].as_array().unwrap();
        assert_eq!(f.frames.len(), frames.len());
        for (i, w) in frames.iter().enumerate() {
            let got = f.bitmap(0, i).unwrap();
            assert_eq!(
                (got.width as i64, got.height as i64),
                (w["width"].as_i64().unwrap(), w["height"].as_i64().unwrap())
            );
            assert_eq!(common::fnv(&got.data), w["hash"].as_str().unwrap(), "{name} frame {i}");
        }
    }
    assert_eq!(seen, 2);
}
