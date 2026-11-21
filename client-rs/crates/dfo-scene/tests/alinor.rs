//! Alinor's landmarks (dfo_scene::makers::alinor) against src/world/capitalAlinor.js (conformance/assets/alinor.mjs): each
//! model as the model door serves it, buffer for buffer, and its measures' helpers. Skips without the fixture.

mod sdcommon;

use dfo_scene::makers::{alinor, capital_model};
use sdcommon::{f64s, fixture, model, same};
use serde_json::json;

#[test]
fn alinor_matches_the_js() {
    let Some(fx) = fixture("alinor") else { return };
    for id in [910130, 910132, 910133, 910134] {
        let got = model(&capital_model(id).expect("a native Alinor model").into_mesh());
        same(&format!("models.{id}"), &got, &fx["models"][id.to_string()]);
    }
    let stair: Vec<f64> = [-10.0, 0.0, 40.0, 55.0, 70.0, 97.0, 120.0].map(alinor::stair_y).to_vec();
    // a NaN stays a NaN, as Math.max/min keep it (its bits are the CPU's, so it is not hashed)
    assert!(alinor::stair_y(f64::NAN).is_nan());
    let (east, west) = alinor::river_gaps();
    let flat = |v: Vec<[f64; 4]>| v.concat();
    let got = json!({
        "stairY": f64s(&stair),
        "abutments": f64s(&flat(alinor::abutments())),
        "towers": f64s(&alinor::towers().concat()),
        "riverGaps": f64s(&[east, west].concat()),
    });
    for k in ["stairY", "abutments", "towers", "riverGaps"] {
        same(k, &got[k], &fx[k]);
    }
}
