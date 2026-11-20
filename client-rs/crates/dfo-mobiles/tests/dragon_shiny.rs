//! The Aetherbright matches the JS (conformance/assets/aetherbright.mjs): the colour grid and the PNG byte strings,
//! exactly. Without the fixture the test passes empty.
use dfo_mobiles::dragon_shiny::{aetherbright_colour, aetherbright_png};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/aetherbright.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect()
}

#[test]
fn turns_match() {
    let Some(fx) = fixture() else { return };
    for c in fx["colours"].as_array().unwrap() {
        let c = bytes(c);
        assert_eq!(aetherbright_colour(c[0], c[1], c[2]), [c[3], c[4], c[5]], "{c:?}");
    }
    for (i, p) in fx["pngs"].as_array().unwrap().iter().enumerate() {
        assert_eq!(aetherbright_png(&bytes(&p[0])), bytes(&p[1]), "png {i}");
    }
}
