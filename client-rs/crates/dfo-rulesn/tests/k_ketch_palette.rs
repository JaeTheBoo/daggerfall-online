//! The Sky-Ketch's palette read, against the JS (conformance/dfo-rulesn/k_ketch_palette.mjs).
mod common;

use common::check;
use dfo_rulesn::ketch_palette::ketch_palette_rgb;
use serde_json::{json, Value};

#[test]
fn ketch_palette_matches_js() {
    check("k_ketch_palette.json", 8, |_, a| {
        let bytes: Option<Vec<u8>> = a[0].as_array().map(|b| b.iter().map(|x| x.as_u64().unwrap() as u8).collect());
        ketch_palette_rgb(bytes.as_deref()).map_or(Value::Null, |p| json!(p))
    });
}
