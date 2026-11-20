//! Every *.CFA in ARENA2 decodes to the same header and frames as src/formats/cfaFile.js.
mod common;
mod imgcommon;
use dfo_assets::cfa::CfaFile;
use imgcommon::{check_frame, pair};

#[test]
fn every_cfa_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("cfa") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let pal = imgcommon::palette(&arena2, "ART_PAL.COL");
    let mut frames = 0;
    for (key, want) in fx.as_object().unwrap() {
        let (name, bytes) = imgcommon::file(&arena2, key);
        let name = &name;
        let got = CfaFile::load(&bytes, Some(pal.clone()));
        if want["error"] == true {
            assert!(got.is_err(), "{name}: the JS throws loading it");
            continue;
        }
        let c = got.unwrap_or_else(|e| panic!("{name}: {e}"));
        let h = &want["header"];
        let got_header = [
            c.header.width_uncompressed as i64,
            c.header.height as i64,
            c.header.width_compressed as i64,
            c.header.bits_per_pixel as i64,
            c.header.header_size as i64,
        ];
        let want_header = ["widthUncompressed", "height", "widthCompressed", "bitsPerPixel", "headerSize"]
            .map(|k| h[k].as_i64().unwrap());
        assert_eq!(got_header, want_header, "{name} header");
        let (w, ht) = c.size(0);
        assert_eq!((w as i64, ht as i64), pair(&want["size"], "width", "height"), "{name} size");
        let wf = want["frames"].as_array().unwrap();
        assert_eq!(c.frame_count(0) as usize, wf.len(), "{name} frames");
        for (f, w) in wf.iter().enumerate() {
            check_frame(w, Ok(c.bitmap(0, f as i32)), &c.palette, &format!("{name}/{f}"));
            frames += 1;
        }
    }
    assert!(frames > 0);
}
