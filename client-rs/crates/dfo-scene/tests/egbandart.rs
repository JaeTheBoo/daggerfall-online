//! The Elite bands' dress (`dfo_scene::elite::band_art`) against conformance/assets/egbandart.mjs: every band's
//! pictures, hash for hash.

mod sdcommon;

use dfo_scene::elite::band_art::{eg_band_art, EG_CUTOUT_RECORDS};
use sdcommon::{fixture, picture, same};
use serde_json::{json, Value};

#[test]
fn band_art_matches_js() {
    let Some(want) = fixture("egbandart") else { return };
    for band in 0..4 {
        let got: Vec<Value> = eg_band_art(band)
            .iter()
            .map(|(rec, a)| {
                json!([
                    rec,
                    picture(a.albedo.width, a.albedo.height, &a.albedo.colors),
                    picture(a.emission.width, a.emission.height, &a.emission.colors),
                    EG_CUTOUT_RECORDS.contains(rec)
                ])
            })
            .collect();
        for (g, w) in got.iter().zip(want[band as usize].as_array().unwrap()) {
            same(&format!("band {band} record {}", g[0]), g, w);
        }
        assert_eq!(got.len(), want[band as usize].as_array().unwrap().len());
    }
}
