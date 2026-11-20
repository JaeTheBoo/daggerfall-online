//! Matches conformance/assets/aurapixel.mjs: auraTexelsPer and the aura's measures (dfo_render::aura_pixel). Skips
//! without the fixture (`node conformance/run-all.mjs` writes it).
use dfo_render::aura_pixel::*;
use serde_json::Value;
use std::path::PathBuf;

const METRES: [f64; 17] =
    [0.0, -1.0, 0.001, 0.0125, 0.025, 0.025000001, 0.05, 0.07, 0.1, 0.4, 1.0, 1.6, 3.2, 10.0, 64.0, 1000.0, f64::NAN];
const LEAST: [f64; 4] = [1.0, 4.0, 32.0, 256.0];

#[test]
fn aura_texels_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/aurapixel.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no fixture aurapixel.json: run `node conformance/run-all.mjs`; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    for (i, &m) in METRES.iter().enumerate() {
        for (j, &l) in LEAST.iter().enumerate() {
            assert_eq!(fx["texels"][i][j].as_f64(), Some(aura_texels_per(m, l)), "metres {m} least {l}");
        }
    }
    let consts = [AURA_TEXEL_M, AURA_CARD_TEXELS, AURA_CLOTH_TEXELS, AURA_STRAND_TEXELS, AURA_PIXEL_STEPS];
    for (k, c) in consts.iter().enumerate() {
        assert_eq!(fx["consts"][k].as_f64(), Some(*c));
    }
}
