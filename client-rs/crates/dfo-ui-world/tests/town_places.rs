//! The town sheet matches the JS (conformance/assets/worldui_places.mjs): the nameplate solver and anchors, the
//! anchor-to-sheet flip and the field laid from the blocks' automaps.
use dfo_ui_world::town::nameplates::{nameplate_anchor, resolve_nameplates, PlateBox};
use dfo_ui_world::town::sheet::{sheet_y, town_bytes, TownBlock};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_places.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn nameplates_match_the_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["plates"];
    let boxes: Vec<PlateBox> = p["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| PlateBox { x: f(&b["x"]), y: f(&b["y"]), w: f(&b["w"]), h: f(&b["h"]) })
        .collect();
    let got = resolve_nameplates(&boxes);
    let want = p["solved"].as_array().unwrap();
    assert!(want.iter().any(|s| s[1].as_bool().unwrap()), "the case crowds some plates into stars");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!((g.off_y, g.replaced), (f(&w[0]), w[1].as_bool().unwrap()), "plate {i}");
    }
    for a in p["anchors"].as_array().unwrap() {
        let pos = [f(&a[2][0]), f(&a[2][1]), f(&a[2][2])];
        let got = nameplate_anchor(a[0].as_i64().unwrap() as i32, a[1].as_i64().unwrap() as i32, pos);
        assert_eq!(got, (f(&a[3][0]), f(&a[3][1])));
    }
    for s in p["sheetY"].as_array().unwrap() {
        assert_eq!(sheet_y(s[0].as_u64().unwrap() as usize, f(&s[1])), f(&s[2]));
    }
}

#[test]
fn field_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let blk = |x, y, seed: usize| TownBlock {
        x,
        y,
        auto_map: (0..64 * 64).map(|i| ((i * seed) & 0xff) as u8).collect(),
        landmarks: vec![],
    };
    let field = town_bytes(3, 2, &[blk(0, 0, 7), blk(2, 1, 13), blk(3, 0, 5)]);
    let mut s: u64 = 0;
    for (i, &b) in field.bytes.iter().enumerate() {
        s = (s * 31 + b as u64 * (i as u64 + 1)) % 1_000_000_007;
    }
    let w = &fx["field"];
    assert_eq!(
        (field.w as u64, field.h as u64, s),
        (w["w"].as_u64().unwrap(), w["h"].as_u64().unwrap(), w["sum"].as_u64().unwrap())
    );
}
