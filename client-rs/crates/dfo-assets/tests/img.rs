//! Every *.IMG in ARENA2 decodes to the same image and palette as src/formats/imgFile.js.
mod common;
mod imgcommon;
use dfo_assets::img::ImgFile;
use imgcommon::{check_frame, pair};

#[test]
fn every_img_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("img") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let mut checked = 0;
    for (key, want) in fx.as_object().unwrap() {
        let (name, bytes) = imgcommon::file(&arena2, key);
        let name = &name;
        if want["error"] == true || want["loaded"] == false {
            assert!(ImgFile::load(&bytes, name, None).is_err(), "{name}: the JS does not load it");
            continue;
        }
        // the palette the JS names before decoding (ART_PAL.COL for a palettized file, which then reads its own)
        let pal = imgcommon::palette(&arena2, want["loadPalette"].as_str().unwrap());
        let got = ImgFile::load(&bytes, name, Some(pal));
        if want["frame"]["error"] == true {
            assert!(got.is_err(), "{name}: the JS throws decoding it");
            continue;
        }
        let f = got.unwrap_or_else(|e| panic!("{name}: {e}"));
        let (x, y) = f.image_offset();
        assert_eq!((x as i64, y as i64), pair(&want["offset"], "x", "y"), "{name} offset");
        check_frame(&want["frame"], Ok(f.bitmap(0, 0).cloned()), &f.palette, name);
        assert_eq!(f.is_palettized(), want["isPalettized"].as_bool().unwrap(), "{name}");
        assert_eq!(f.palette_name(), want["paletteName"].as_str().unwrap(), "{name}");
        assert_eq!(common::fnv(f.palette.buffer()), want["palette"].as_str().unwrap(), "{name} palette");
        checked += 1;
    }
    assert!(checked > 0);
}
