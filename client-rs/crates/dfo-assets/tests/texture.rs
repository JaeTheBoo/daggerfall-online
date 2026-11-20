//! Every TEXTURE.### in ARENA2 decodes to the same records and frames as src/formats/textureFile.js.
mod common;
mod imgcommon;
use dfo_assets::texture::TextureFile;
use imgcommon::{check_frame, pair};

#[test]
fn every_texture_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("texture") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let pal = imgcommon::palette(&arena2, "ART_PAL.COL");
    let mut frames = 0;
    for (key, want) in fx.as_object().unwrap() {
        let (name, bytes) = imgcommon::file(&arena2, key);
        let name = &name;
        let got = TextureFile::load(&bytes, name, Some(pal.clone()));
        if want["error"] == true || want["loaded"] == false {
            assert!(got.is_err(), "{name}: the JS does not load it");
            continue;
        }
        let t = got.unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(t.record_count() as i64, want["recordCount"].as_i64().unwrap(), "{name}");
        assert_eq!(t.description(), want["description"].as_str().unwrap(), "{name}");
        assert_eq!(t.solid_type() as i64, want["solidType"].as_i64().unwrap(), "{name}");
        for (r, wr) in want["records"].as_array().unwrap().iter().enumerate() {
            let r = r as i32;
            let ctx = format!("{name}#{r}");
            let (w, h) = t.size(r);
            assert_eq!((w as i64, h as i64), pair(&wr["size"], "width", "height"), "{ctx} size");
            let (x, y) = t.offset(r);
            assert_eq!((x as i64, y as i64), pair(&wr["offset"], "x", "y"), "{ctx} offset");
            let (sx, sy) = t.scale(r);
            assert_eq!((sx as i64, sy as i64), pair(&wr["scale"], "width", "height"), "{ctx} scale");
            let wf = wr["frames"].as_array().unwrap();
            assert_eq!(t.frame_count(r) as usize, wf.len(), "{ctx} frames");
            for (f, w) in wf.iter().enumerate() {
                check_frame(w, t.bitmap(r, f as i32), &t.palette, &format!("{ctx}/{f}"));
                frames += 1;
            }
        }
    }
    assert!(frames > 0);
}
