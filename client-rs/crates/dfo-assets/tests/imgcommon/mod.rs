//! Shared by the image conformance tests: one frame checked against conformance/assets/_image.mjs's record.
#![allow(dead_code)]
use dfo_assets::baseimage::{get_color32, get_color32_default, get_window_colors32, DfBitmap};
use dfo_assets::palette::DfPalette;
use serde_json::Value;

use crate::common;

/// A palette file loaded by name, as `_image.mjs`'s `palette` does.
pub fn palette(arena2: &std::path::Path, name: &str) -> DfPalette {
    DfPalette::from_file(&common::read_arena2(arena2, name), name).unwrap()
}

/// A fixture key's file name and bytes (`_image.mjs`'s `corpus`): `NAME`, `NAME@LENGTH` for a copy cut short, or
/// `NAME#OFFSET` for a copy with 64 bytes from OFFSET set to 0xFF.
pub fn file(arena2: &std::path::Path, key: &str) -> (String, Vec<u8>) {
    let name = key.split(['@', '#']).next().unwrap();
    let mut bytes = common::read_arena2(arena2, name);
    if let Some((_, n)) = key.split_once('@') {
        bytes.truncate(n.parse().unwrap());
    }
    if let Some((_, o)) = key.split_once('#') {
        let o: usize = o.parse().unwrap();
        let end = (o + 64).min(bytes.len());
        bytes[o..end].fill(0xff);
    }
    (name.to_string(), bytes)
}

/// Checks one decoded frame against the fixture: `{error}` (decoding or converting it fails), `{empty}`, or sizes and
/// the four hashes.
pub fn check_frame(want: &Value, got: dfo_assets::Result<Option<DfBitmap>>, palette: &DfPalette, ctx: &str) {
    let hashed = got.and_then(|b| {
        b.map(|b| {
            let rgba = get_color32_default(&b, palette)?;
            let cut = get_color32(&b, palette, Some(0), 1, Some(0xff), 128)?;
            let win = get_window_colors32(&b, 0xff)?;
            Ok((b, [rgba.colors, cut.colors, win.colors].map(|c| common::fnv(&c))))
        })
        .transpose()
    });
    if want["error"] == true {
        assert!(hashed.is_err(), "{ctx}: the JS throws here");
        return;
    }
    let hashed = hashed.unwrap_or_else(|e| panic!("{ctx}: {e}"));
    if want["empty"] == true {
        assert!(hashed.is_none(), "{ctx}: the JS answers an empty bitmap");
        return;
    }
    let (b, [rgba, cut, win]) = hashed.unwrap_or_else(|| panic!("{ctx}: empty bitmap"));
    assert_eq!(b.width as i64, want["w"].as_i64().unwrap(), "{ctx} width");
    assert_eq!(b.height as i64, want["h"].as_i64().unwrap(), "{ctx} height");
    assert_eq!(common::fnv(&b.data), want["px"].as_str().unwrap(), "{ctx} pixels");
    assert_eq!(rgba, want["rgba"].as_str().unwrap(), "{ctx} rgba");
    assert_eq!(cut, want["cut"].as_str().unwrap(), "{ctx} rgba, every argument set");
    assert_eq!(win, want["win"].as_str().unwrap(), "{ctx} window");
}

pub fn pair(v: &Value, a: &str, b: &str) -> (i64, i64) {
    (v[a].as_i64().unwrap(), v[b].as_i64().unwrap())
}
