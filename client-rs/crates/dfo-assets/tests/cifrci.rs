//! Every *.CIF and *.RCI in ARENA2 decodes to the same records and frames as src/formats/cifRciFile.js.
mod common;
mod imgcommon;
use dfo_assets::cifrci::CifRciFile;
use imgcommon::{check_frame, pair};

#[test]
fn every_cif_and_rci_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("cifrci") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let pal = imgcommon::palette(&arena2, "ART_PAL.COL");
    let mut frames = 0;
    for (key, want) in fx.as_object().unwrap() {
        let (name, bytes) = imgcommon::file(&arena2, key);
        let name = &name;
        let got = CifRciFile::load(&bytes, name, Some(pal.clone()));
        if want["error"] == true || want["loaded"] == false {
            assert!(got.is_err(), "{name}: the JS does not load it");
            continue;
        }
        let c = got.unwrap_or_else(|e| panic!("{name}: {e}"));
        let wr = want["records"].as_array().unwrap();
        assert_eq!(c.record_count(), wr.len(), "{name}");
        for (r, wr) in wr.iter().enumerate() {
            let r = r as i32;
            let ctx = format!("{name}#{r}");
            let (w, h) = c.size(r);
            assert_eq!((w as i64, h as i64), pair(&wr["size"], "width", "height"), "{ctx} size");
            let (x, y) = c.offset(r);
            assert_eq!((x as i64, y as i64), pair(&wr["offset"], "x", "y"), "{ctx} offset");
            let wf = wr["frames"].as_array().unwrap();
            assert_eq!(c.frame_count(r) as usize, wf.len(), "{ctx} frames");
            for (f, w) in wf.iter().enumerate() {
                check_frame(w, c.bitmap(r, f as i32), &c.palette, &format!("{ctx}/{f}"));
                frames += 1;
            }
        }
    }
    assert!(frames > 0);
}
