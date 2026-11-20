//! Shared by the image conformance tests: one frame checked against conformance/assets/_image.mjs's record.
#![allow(dead_code)]
use dfo_assets::baseimage::{get_color32_default, get_window_colors32, DfBitmap};
use dfo_assets::palette::DfPalette;
use serde_json::Value;

use crate::common;

/// A palette file loaded by name, as `_image.mjs`'s `palette` does.
pub fn palette(arena2: &std::path::Path, name: &str) -> DfPalette {
    DfPalette::from_file(&common::read_arena2(arena2, name), name).unwrap()
}

/// A fixture key's file name and bytes: `NAME`, or `NAME@LENGTH` for a copy cut short (`_image.mjs`'s `corpus`).
pub fn file(arena2: &std::path::Path, key: &str) -> (String, Vec<u8>) {
    let (name, cut) = key.split_once('@').map_or((key, None), |(n, l)| (n, Some(l.parse::<usize>().unwrap())));
    let mut bytes = common::read_arena2(arena2, name);
    if let Some(n) = cut {
        bytes.truncate(n);
    }
    (name.to_string(), bytes)
}

/// Checks one decoded frame against the fixture: `{error}`, `{empty}`, or sizes and the three hashes.
pub fn check_frame(want: &Value, got: dfo_assets::Result<Option<DfBitmap>>, palette: &DfPalette, ctx: &str) {
    if want["error"] == true {
        assert!(got.is_err(), "{ctx}: the JS throws here");
        return;
    }
    let got = got.unwrap_or_else(|e| panic!("{ctx}: {e}"));
    if want["empty"] == true {
        assert!(got.is_none(), "{ctx}: the JS answers an empty bitmap");
        return;
    }
    let b = got.unwrap_or_else(|| panic!("{ctx}: empty bitmap"));
    assert_eq!(b.width as i64, want["w"].as_i64().unwrap(), "{ctx} width");
    assert_eq!(b.height as i64, want["h"].as_i64().unwrap(), "{ctx} height");
    assert_eq!(common::fnv(&b.data), want["px"].as_str().unwrap(), "{ctx} pixels");
    assert_eq!(common::fnv(&get_color32_default(&b, palette).colors), want["rgba"].as_str().unwrap(), "{ctx} rgba");
    assert_eq!(common::fnv(&get_window_colors32(&b, 0xff).colors), want["win"].as_str().unwrap(), "{ctx} window");
}

pub fn pair(v: &Value, a: &str, b: &str) -> (i64, i64) {
    (v[a].as_i64().unwrap(), v[b].as_i64().unwrap())
}
