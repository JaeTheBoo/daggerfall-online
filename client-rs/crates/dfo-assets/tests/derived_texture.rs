//! A mod's sprite rebuilt from a classic record matches the JS (conformance/assets/derivedtexture.mjs): composed and
//! tiled pictures, derived specs and paints, and the refusals' words. Without the fixture the test passes empty.
use dfo_assets::derived_texture::{
    compose_derived_picture, compose_tiled_picture, derive_spec, derive_tiled_paint, DerivedSpec, Picture, TiledSpec,
};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/derivedtexture.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn pic(v: &Value) -> Picture {
    Picture {
        width: v["width"].as_u64().unwrap() as usize,
        height: v["height"].as_u64().unwrap() as usize,
        data: v["data"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect(),
    }
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn spec(v: &Value) -> DerivedSpec {
    let from = &v["from"];
    DerivedSpec {
        from: (i(&from[0]) as i32, i(&from[1]) as i32, from[2].as_i64().unwrap_or(0) as i32),
        size: v.get("size").map(|s| (i(&s[0]) as usize, i(&s[1]) as usize)),
        at: v.get("at").map_or((0, 0), |a| (i(&a[0]), i(&a[1]))),
        edits: v.get("edits").map_or(vec![], |e| {
            e.as_array().unwrap().iter().map(|e| (i(&e[0]), i(&e[1]), e[2].as_str().unwrap().to_string())).collect()
        }),
    }
}

#[test]
fn pictures_match() {
    let Some(fx) = fixture() else { return };
    let (src, picture, paint) = (pic(&fx["src"]), pic(&fx["picture"]), pic(&fx["paint"]));
    for c in fx["composed"].as_array().unwrap() {
        match compose_derived_picture(&spec(&c["spec"]), &src) {
            Ok(p) => assert_eq!(p, pic(&c["out"]["ok"])),
            Err(e) => assert_eq!(Some(e.as_str()), c["out"]["error"].as_str()),
        }
    }
    for d in fx["derived"].as_array().unwrap() {
        let at = (i(&d["at"][0]), i(&d["at"][1]));
        assert_eq!(derive_spec((1, 2, 0), &picture, &src, at), spec(&d["spec"]));
    }
    for t in fx["tiled"].as_array().unwrap() {
        let s = TiledSpec {
            size: (6, 6),
            scroll: i(&t["scroll"]),
            tile: (i(&t["tile"][0]), i(&t["tile"][1])),
            key: "0c2238ff".into(),
        };
        assert_eq!(compose_tiled_picture(&s, &src, &paint).unwrap(), pic(&t["out"]));
    }
    let back = derive_tiled_paint(&pic(&fx["tiled"][1]["out"]), &src, (1, 3), "0c2238ff").unwrap();
    let b = &fx["back"];
    assert_eq!(back.paint, pic(&b["paint"]));
    assert_eq!(
        (back.from_record, back.own, back.clear),
        (i(&b["fromRecord"]) as usize, i(&b["own"]) as usize, i(&b["clear"]) as usize)
    );
    let s = TiledSpec { size: (5, 5), scroll: 0, tile: (0, 0), key: "0c2238ff".into() };
    assert_eq!(
        Some(compose_tiled_picture(&s, &src, &paint).unwrap_err().as_str()),
        fx["refusals"][0]["error"].as_str()
    );
    let e = derive_tiled_paint(&paint, &src, (0, 0), "0c2238ff").unwrap_err();
    assert_eq!(Some(e.as_str()), fx["refusals"][1]["error"].as_str());
}
