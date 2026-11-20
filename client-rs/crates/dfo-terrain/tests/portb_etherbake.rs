//! The Eltheric Ocean's bake (`dfo_terrain::deepwaters::ether_bake`) against conformance/portb-terrain/etherbake.mjs over the
//! sea's own ground: each isle's planes, floods, queries and exported rows, with no places and with made templates' rects.

use dfo_terrain::deepwaters::ether_bake::*;
use dfo_terrain::ether::isle_of_cell;
use dfo_terrain::location::LocationRect;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// Every number as an f64, so 0 and 0.0 compare equal.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        _ => v.clone(),
    }
}

fn rect(r: [i32; 4]) -> TemplateRect {
    TemplateRect { rect: LocationRect { x_min: r[0], x_max: r[1], y_min: r[2], y_max: r[3] }, basis: None }
}

#[test]
fn the_bake_is_the_js_bake() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/etherbake.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: {} missing (node conformance/portb-terrain.fixture.mjs)", p.display());
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let towns = [[40, 80, 44, 84], [50, 70, 50, 70], [20, 100, 30, 90]];
    let havens = [[56, 72, 56, 72]];
    let ruins = [[60, 68, 60, 68], [10, 30, 10, 30]];
    let rects = ether_place_rects(&towns, &havens, &ruins, |r| rect(*r), |_| None);
    let w = &want["rects"];
    assert_eq!(json!(rects.towns), w["towns"]);
    assert_eq!(json!(rects.havens), w["havens"]);
    assert_eq!(json!(rects.ruins), w["ruins"]);
    assert_eq!(rects.bases.len() as u64, w["bases"].as_u64().unwrap());
    let rect_at = ether_rect_at(Some(rects.clone()));
    let ground = EtherSeaGround;
    let plain = EtherWatersBake::new(&ground, None);
    let placed = EtherWatersBake::new(&ground, Some(rects));
    for isle in want["isles"].as_array().unwrap() {
        let (cx, cy) = (isle["cx"].as_i64().unwrap() as i32, isle["cy"].as_i64().unwrap() as i32);
        let i = isle_of_cell(cx, cy).unwrap();
        assert_eq!((i.px as i64, i.py as i64), (isle["px"].as_i64().unwrap(), isle["py"].as_i64().unwrap()));
        let r =
            rect_at(i.px, i.py).map(|r| json!({"xMin": r.x_min, "xMax": r.x_max, "yMin": r.y_min, "yMax": r.y_max}));
        assert_eq!(r.unwrap_or(Value::Null), isle["rect"], "rect at {cx},{cy}");
        for (k, bake) in [&plain, &placed].into_iter().enumerate() {
            bake.prepare(i.px, i.py);
            let row: Vec<Value> = [(0, 0), (1, 0), (-1, 1), (2, -2)]
                .iter()
                .map(|&(dx, dy)| {
                    let (x, y) = (i.px + dx, i.py + dy);
                    json!([
                        fnv(&bake.dist_bytes(x, y)),
                        fnv(&bake.edge_bytes(x, y)),
                        fnv(&bake.fine_bits(x, y)),
                        fnv(&bake.sea_bits(x, y).unwrap()),
                        bake.sample_distance_meters(x, y, 0.3, 0.7),
                        bake.sample_edge_distance_meters(x, y, 0.81, 0.12),
                        bake.is_water_at(x, y, 0.5, 0.5),
                        bake.is_carved_water(x, y, 0.21, 0.66),
                        bake.map_pixel_has_fine_water_cells(x, y),
                        bake.map_pixel_has_water_cells(x, y),
                        bake.map_pixel_has_land_cells(x, y),
                        bake.map_pixel_or_cardinal_neighbor_has_water_cells(x, y),
                        bake.holds_sea(x, y),
                    ])
                })
                .collect();
            let q = &isle["q"][k];
            assert_eq!(norm(&json!(row)), norm(&q["row"]), "queries at {cx},{cy} bake {k}");
            let rows: Vec<Value> = bake
                .export_planes(i.px, i.py)
                .iter()
                .map(|r| {
                    json!([
                        r.i,
                        r.fine.as_ref().map(|f| fnv(f)),
                        r.dist.map(|d| fnv(&d)),
                        r.sea.map(|s| fnv(&s)),
                        r.cls
                    ])
                })
                .collect();
            assert_eq!(json!(rows), q["rows"], "rows at {cx},{cy} bake {k}");
        }
    }
    let frames: Vec<bool> = [(100, -5000, true), (100, -5000, false), (10, 10, true)]
        .iter()
        .map(|&(x, y, e)| water_frame_of(x, y, e) == ETHER_FRAME)
        .collect();
    assert_eq!(json!(frames), want["frames"]);
    let other = EtherWatersBake::new(&ground, None);
    plain.prepare(3069, -7474);
    other.adopt_planes(&plain.export_planes(3069, -7474));
    assert!(other.holds_sea(3069, -7474));
}
