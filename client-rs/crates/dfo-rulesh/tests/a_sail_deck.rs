//! comeSailAwayPool.js deckOf against the JS (conformance/dfo-rulesh/a_sail_deck.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesh::sail_deck::{deck_extent, deck_meshes, ColliderShape, DeckBook, DeckCollider};
use serde_json::{json, Value};

fn m16(v: &Value) -> [f64; 16] {
    std::array::from_fn(|i| f(&v[i]))
}

fn v3(v: &Value, a: &str, b: &str, c: &str) -> [f64; 3] {
    [f(&v[a]), f(&v[b]), f(&v[c])]
}

fn collider(c: &Value) -> DeckCollider {
    let shape = if !c["box"].is_null() {
        let b = &c["box"];
        ColliderShape::Box { center: v3(&b["m_Center"], "x", "y", "z"), size: v3(&b["m_Size"], "x", "y", "z") }
    } else if !c["mesh"].is_null() {
        let m = &c["mesh"];
        ColliderShape::Mesh {
            positions: m["positions"].as_array().unwrap().iter().map(f).collect(),
            indices: m["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
        }
    } else if let Some(n) = c["builtin"].as_str() {
        ColliderShape::Builtin(n.to_string())
    } else {
        ColliderShape::None
    };
    DeckCollider {
        is_trigger: c["isTrigger"].as_bool().unwrap_or(false),
        enabled: c["enabled"].as_bool() != Some(false),
        opens: c["opens"].as_bool().unwrap_or(false),
        world: m16(&c["world"]),
        shape,
    }
}

#[test]
fn sail_deck() {
    check("a_sail_deck.json", 30, |name, args| {
        assert_eq!(name, "deck");
        let hull = args[0].as_i64().unwrap();
        let world = m16(&args[1]);
        let cs: Vec<DeckCollider> = args[2].as_array().unwrap().iter().map(collider).collect();
        let b = dfo_sea::gunnery::hull_build(hull);
        let e = deck_extent(b);
        let meshes = deck_meshes(&world, &cs);
        let mut book = DeckBook::new();
        assert!(book.deck_of(hull, false, || unreachable!()).is_none());
        let d = book.deck_of(hull, true, || (b, world, cs.clone())).unwrap();
        let g = &d.g;
        json!({
            "extent": { "minX": e.min_x, "maxX": e.max_x, "minZ": e.min_z, "maxZ": e.max_z },
            "meshes": meshes.iter().map(|(p, i, m)| json!({
                "positions": p.iter().map(|&v| num(v)).collect::<Vec<_>>(), "indices": i, "moves": m })).collect::<Vec<_>>(),
            "nx": g.nx, "nz": g.nz, "count": d.count,
            "y": g.y.iter().enumerate().filter(|(j, _)| j % 13 == 0)
                .map(|(_, &v)| if v.is_nan() { Value::Null } else { num(v) }).collect::<Vec<_>>(),
        })
    });
}
