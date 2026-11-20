//! The far views' flora art (`dfo_terrain::farflora`) against conformance/portb-terrain/farflora.mjs over the same made
//! pictures: the opaque mean, the Trees' and ground's art, a zone's Trees and the book before and after its reads.

use dfo_terrain::farflora::*;
use serde_json::{json, Value};
use std::path::PathBuf;

struct Made;
fn pic(a: u32, r: u32) -> Picture {
    let n = 3 + ((a + r) % 5) as usize;
    let mut data = vec![0u8; n * 4];
    for i in 0..n as u32 {
        let px = [
            (a * 7 + r * 13 + i * 29) & 255,
            (r * 31 + i * 5) & 255,
            (a + i * 17) & 255,
            if !(i + r).is_multiple_of(3) { 255 } else { 0 },
        ];
        for (k, v) in px.iter().enumerate() {
            data[i as usize * 4 + k] = *v as u8;
        }
    }
    Picture { data, ..Default::default() }
}
impl FloraRead for Made {
    fn rgba(&mut self, a: u32, r: u32) -> Option<Picture> {
        (r != 13).then(|| pic(a, r))
    }
    fn size(&mut self, _: u32, r: u32) -> Option<(f64, f64)> {
        (r != 15).then_some((1.0 + (r % 4) as f64 * 0.5, 2.0 + (r % 7) as f64 * 0.75))
    }
}

fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        _ => v.clone(),
    }
}
fn tree(t: Option<TreeArt>) -> Value {
    t.map_or(Value::Null, |t| json!({"rgb": t.rgb, "h": t.h, "w": t.w}))
}
fn ground(g: Option<GroundArt>) -> Value {
    g.map_or(Value::Null, |g| json!({"dirt": g.dirt, "grass": g.grass, "stone": g.stone}))
}

#[test]
fn the_art_is_the_js_art() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/farflora.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: {} missing (node conformance/portb-terrain.fixture.mjs)", p.display());
        return;
    };
    let want = norm(&serde_json::from_str(&text).unwrap());
    let d = pic(504, 12).data;
    let means = [opaque_mean(&d, false), opaque_mean(&d, true), opaque_mean(&[0; 3], false)];
    assert_eq!(norm(&json!(means)), want["means"]);
    for a in [500, 502, 504, 506, 510, 999] {
        assert_eq!(norm(&tree(tree_art(a, &mut Made))), want["trees"][a.to_string()], "trees {a}");
    }
    for a in [2, 302, 402] {
        assert_eq!(norm(&ground(ground_art(a, &mut Made))), want["grounds"][a.to_string()], "ground {a}");
    }
    let picks: Vec<(u32, u32, f64)> = want["picks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_f64().unwrap() as u32, p[1].as_f64().unwrap() as u32, p[2].as_f64().unwrap()))
        .collect();
    assert_eq!(norm(&tree(land_tree_art(&picks, &mut Made))), want["land"]);

    let mut book = FloraBook::new(false, false);
    let row = |f: FloraOf| json!([{"forests": f.spec.forests, "desert": f.spec.desert, "treeShare": f.spec.tree_share}, tree(f.art), ground(f.ground)]);
    let before: Vec<Value> = [231, 224, 226].iter().map(|&c| row(book.flora_of(c, None, true))).collect();
    book.land_reads(&mut Made);
    let after: Vec<Value> = [231, 224, 226].iter().map(|&c| row(book.flora_of(c, None, true))).collect();
    assert_eq!(norm(&json!(before)), want["before"]);
    assert_eq!(norm(&json!(after)), want["after"]);
    assert_eq!(book.version() as f64, want["version"].as_f64().unwrap());
    let flags: Vec<bool> =
        ["?farflora=off", "?a&farflora=off", "?farflora=offx", "farflora=off"].map(flora_disabled).to_vec();
    assert_eq!(json!(flags), want["flags"]);
}
