//! The nodes' law held to the JS: `conformance/net10prof.fixture.mjs` stood src/net/nodeLaw.js's herb patches, veins,
//! boulders, trees, dungeon veins and school spots over seeded grounds on the Bay and past it
//! (fixtures/net10prof/net10prof.json). The same grounds stand the same nodes, every law point bit for bit.

use dfo_rulesg::node_law::{
    boulders, dungeon_veins, dvein_key, herb_patches, node_key, school_spots, trees, veins, Ground, HerbPatch,
    NodeKind, PixelNode,
};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net10prof/net10prof.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net10prof")).unwrap()
}
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn herbs_json(l: &[HerbPatch]) -> Value {
    l.iter()
        .map(|p| json!({"slot": p.slot, "u": p.u, "v": p.v, "tier": p.tier as f64, "herb": p.herb as f64, "offSeason": p.off_season}))
        .collect()
}
fn nodes_json(l: &[PixelNode], special: &str) -> Value {
    l.iter()
        .map(|p| {
            let mut o = json!({"slot": p.slot, "u": p.u, "v": p.v, "tier": p.tier, "material": p.material});
            if !special.is_empty() {
                o[special] = json!(p.special);
            }
            o
        })
        .collect()
}
/// Every number as an f64, the JS having one kind.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(x) => json!(x.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        o => o.clone(),
    }
}

#[test]
fn a_pixels_day_stands_the_nodes_the_js_stands() {
    let fx = fixture();
    let cases = fx["cases"].as_array().unwrap();
    assert!(cases.len() >= 300);
    for (i, c) in cases.iter().enumerate() {
        let g = Ground {
            x: n(&c["x"]),
            y: n(&c["y"]),
            day: n(&c["day"]),
            climate: n(&c["climate"]),
            region: c["region"].as_f64(),
            confirmed: c["confirmed"].as_bool().unwrap(),
            jungle: c["jungle"].as_bool().unwrap(),
        };
        let at = format!("case {i}: {g:?}");
        assert_eq!(
            herbs_json(&herb_patches(&g, c["seasonalEye"].as_bool().unwrap())),
            norm(&c["herbs"]),
            "herbs, {at}"
        );
        assert_eq!(
            nodes_json(&veins(&g, c["surveyed"].as_bool().unwrap()), "signature"),
            norm(&c["veins"]),
            "veins, {at}"
        );
        assert_eq!(nodes_json(&boulders(&g), ""), norm(&c["boulders"]), "boulders, {at}");
        assert_eq!(nodes_json(&trees(&g), "rare"), norm(&c["trees"]), "trees, {at}");
        if let Some(s) = c["schools"].as_array() {
            for (k, spots) in s.iter().enumerate() {
                let mine: Value =
                    school_spots(g.x, g.y, g.day, k as f64).iter().map(|(u, v)| json!({"u": u, "v": v})).collect();
                assert_eq!(mine, norm(spots), "schools {k}, {at}");
            }
        }
    }
}

#[test]
fn a_dungeons_day_stands_the_deep_veins_the_js_stands() {
    let fx = fixture();
    for d in fx["dungeons"].as_array().unwrap() {
        let mine: Value = dungeon_veins(n(&d["id"]), n(&d["day"]), n(&d["climate"]), d["confirmed"].as_bool().unwrap())
            .iter()
            .map(|v| json!({"slot": v.slot, "tier": v.tier, "material": v.material, "marker": v.marker, "bearing": v.bearing}))
            .collect();
        assert_eq!(mine, norm(&d["veins"]), "{d}");
    }
}

#[test]
fn a_nodes_id_is_spelled_as_the_js_spells_it() {
    let fx = fixture();
    let k = fx["keys"].as_array().unwrap();
    assert_eq!(node_key(NodeKind::Herb, 412.0, 188.0, 20724.0, 2.0), k[0]);
    assert_eq!(node_key(NodeKind::Vein, -300.0, 1200.0, 20724.0, 11.0), k[1]);
    assert_eq!(dvein_key(4294967295.0, 20724.0, 3.0), k[2]);
}
