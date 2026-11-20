//! Every FONT*.FNT (and broken copies of FONT0003) reads to the same glyphs as src/formats/fntFile.js.
mod common;
mod imgcommon;
use dfo_assets::fnt::FntFile;

#[test]
fn every_font_and_glyph_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("fnt") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let fx = fx.as_object().unwrap();
    assert!(fx.keys().filter(|k| k.ends_with(".FNT")).count() >= 5, "every font is in the fixture");
    for (key, want) in fx {
        let (_, bytes) = imgcommon::file(&arena2, key);
        let got = FntFile::load(&bytes);
        if want.get("error").is_some() {
            assert!(got.is_err(), "{key}: the JS throws");
            continue;
        }
        let f = got.unwrap_or_else(|e| panic!("{key}: {e}"));
        assert_eq!(f.fixed_width as u64, want["fixedWidth"].as_u64().unwrap(), "{key}");
        assert_eq!(f.fixed_height as u64, want["fixedHeight"].as_u64().unwrap(), "{key}");
        let glyphs = want["glyphs"].as_array().unwrap();
        assert_eq!(glyphs.len(), 240, "{key}");
        for (i, g) in glyphs.iter().enumerate() {
            assert_eq!(f.glyph_width(i as i32) as u64, g[0].as_u64().unwrap(), "{key} glyph {i} width");
            assert_eq!(common::fnv(&f.glyph_pixels(i as i32, 127).unwrap()), g[1].as_str().unwrap(), "{key} glyph {i}");
        }
        assert_eq!(common::fnv(&f.glyph_pixels(0, 9).unwrap()), want["g0c9"].as_str().unwrap(), "{key}");
        let oor = &want["outOfRange"];
        assert!(oor[0].is_null() && oor[1].is_null());
        assert!(f.glyph_pixels(-1, 127).is_none() && f.glyph_pixels(240, 127).is_none());
        assert_eq!(
            (f.glyph_width(-1) as u64, f.glyph_width(240) as u64),
            (oor[2].as_u64().unwrap(), oor[3].as_u64().unwrap())
        );
    }
}
