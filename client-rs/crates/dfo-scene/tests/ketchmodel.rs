//! The sky-ketch's made level against the JS (conformance/assets/ketchmodel.mjs): the static ship, its collider, its
//! lamps and lights, every moving part, the anchor-lift lowered and the land below, each packed and hashed; the deck
//! law is read from the fixture as the Rust takes it. Skips without the fixture.

use dfo_scene::ketch::kit::pack_ketch_hit;
use dfo_scene::ketch::model::{self, Deck, Part};
use dfo_scene::makers::meshkit::Model;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: impl IntoIterator<Item = f64>) -> Value {
    json!(fnv(&v.into_iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()))
}
fn row(m: &Model) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}
fn hit(h: Option<&[f64]>) -> Value {
    h.map_or(Value::Null, |h| json!(f32s(&pack_ketch_hit(h))))
}
fn part(p: &Part) -> Value {
    json!({ "model": row(&p.model), "hit": hit(p.hit.as_deref()) })
}
fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ketchmodel.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}
fn deck(fx: &Value) -> Deck {
    serde_json::from_value(fx["deck"].clone()).expect("the deck law reads")
}
fn flat2(v: &[[f64; 2]]) -> Value {
    f64s(v.iter().flatten().copied())
}

#[test]
fn the_numbers_are_the_js_ones() {
    let Some(fx) = fixture() else { return eprintln!("ketchmodel: no fixture, skipped") };
    let d = deck(&fx);
    let outline = d.hull_outline(10);
    same(&fx, "/outline", flat2(&outline));
    same(&fx, "/outline4", flat2(&d.hull_outline(4)));
    let solid: Vec<u32> =
        (0..outline.len()).map(|i| d.hull_run_solid(outline[i], outline[(i + 1) % outline.len()]) as u32).collect();
    same(&fx, "/solid", json!(solid));
    same(&fx, "/aft", flat2(&d.aft_deck(16)));
    same(&fx, "/aft5", flat2(&d.aft_deck(5)));
    let s = d.lamp_spots();
    let spots = |v: &[model::Spot]| f64s(v.iter().flat_map(|s| s.p.into_iter().chain(s.ceil)));
    same(&fx, "/spots/up", spots(&s.up));
    same(&fx, "/spots/below", spots(&s.below));
    same(&fx, "/spots/cabin", spots(&s.cabin));
    same(&fx, "/spots/n", json!([s.up.len(), s.below.len(), s.cabin.len()]));
    let lights = d.lights();
    same(&fx, "/lights", f64s(lights.iter().flat_map(|l| l.p.into_iter().chain([l.range]).chain(l.color))));
    same(&fx, "/zones", json!(lights.iter().map(|l| l.zone).collect::<Vec<_>>()));
    let chains =
        d.course.checkpoints.iter().flat_map(|c| d.checkpoint_chains(c)).flat_map(|[p, q]| p.into_iter().chain(q));
    same(&fx, "/chains", f64s(chains));
    same(&fx, "/sill", flat2(&d.gangway_sill()));
    same(&fx, "/bosun", f64s((0..21).flat_map(|i| d.bosun_line_at(i as f64 / 16.0 - 0.125))));
}

#[test]
fn the_ship_is_the_js_one() {
    let Some(fx) = fixture() else { return eprintln!("ketchmodel: no fixture, skipped") };
    let ship = model::build_ketch_ship(&deck(&fx));
    same(&fx, "/ship/model", row(&ship.model));
    same(&fx, "/ship/hit", hit(Some(&ship.hit)));
    same(&fx, "/ship/lamps", row(&ship.lamps));
}

#[test]
fn the_parts_lift_and_ground_are_the_js_ones() {
    let Some(fx) = fixture() else { return eprintln!("ketchmodel: no fixture, skipped") };
    let d = deck(&fx);
    let p = model::build_ketch_parts(&d);
    same(&fx, "/parts/hammer", part(&p.hammer));
    same(&fx, "/parts/cage", part(&p.cage));
    same(&fx, "/parts/gateHold", part(&p.gate_hold));
    same(&fx, "/parts/gateTop", part(&p.gate_top));
    let leaves = |l: &model::Leaves| json!([part(&l.left), part(&l.right), hit(Some(&l.hit))]);
    same(&fx, "/parts/grateWatch", leaves(&p.grate_watch));
    same(&fx, "/parts/grateHold", leaves(&p.grate_hold));
    same(&fx, "/parts/doors", leaves(&p.doors));
    same(&fx, "/parts/sections", json!(p.sections.iter().map(part).collect::<Vec<_>>()));
    same(&fx, "/parts/resonator", json!(p.resonator.iter().map(part).collect::<Vec<_>>()));
    same(&fx, "/parts/cell", part(&p.cell));
    same(&fx, "/parts/fork", part(&p.fork));
    same(&fx, "/parts/arc", json!(p.arc.iter().map(part).collect::<Vec<_>>()));
    same(&fx, "/parts/line", part(&p.line));
    same(&fx, "/parts/lodestone", part(&p.lodestone));
    let lift = model::build_ketch_anchor_lift(&d);
    same(&fx, "/lift/cage", row(&lift.cage));
    same(&fx, "/lift/chain", row(&lift.chain));
    same(&fx, "/ground", row(&model::build_ketch_ground(&d)));
}
