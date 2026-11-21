//! src/scenes/raidSitesHost.js gridStreets, streetCellAt, streetEdgeCell and `reachable` against the JS
//! (conformance/dfo-rulesl/f_raid.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesl::raid_sites::{grid_streets, nav_of, reachable, street_cell_at, street_edge_cell, NAV_CELL};

#[test]
fn f_raid() {
    check("f_raid.json", 40, |name, a| match name {
        "town" => {
            let (w, h) = (f(&a[0]) as usize, f(&a[1]) as usize);
            let weights: Vec<f64> =
                a[2].as_str().unwrap().chars().map(|c| f64::from(c.to_digit(16).unwrap())).collect();
            let nav = nav_of(w, h, |x, y| weights[y as usize * w + x as usize]);
            let s = grid_streets(&nav);
            let empty = vec![0; w * h];
            let label = s.as_ref().map_or(&empty, |s| &s.label);
            let cells: Vec<Value> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| json!(street_cell_at(w, h, label, [f(&c[0][0]), f(&c[0][1])], f(&c[1]) as i64)))
                .collect();
            let edges: Vec<Value> = s.as_ref().map_or(Vec::new(), |s| {
                [0, 1, 2, 3, -1, 5].iter().map(|&k| json!([k, street_edge_cell(w, h, &s.label, s.id, k)])).collect()
            });
            // the host's townAt: inside the grid the scene's x, z are the town's frame
            let inside = |p: &Value| {
                let (x, z) = (f(&p[0]), f(&p[2]));
                (x >= 0.0 && z >= 0.0 && x < w as f64 * NAV_CELL && z < h as f64 * NAV_CELL).then_some([x, z])
            };
            let reach: Vec<Value> = a[4]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| {
                    let spot = inside(&r[0]);
                    let from = if r[1].is_null() { None } else { inside(&r[1]) };
                    json!(reachable(w, h, s.as_ref(), spot, from))
                })
                .collect();
            json!({
                "streets": s.as_ref().map(|s| json!({ "id": s.id, "square": s.square })),
                "cells": cells,
                "edges": edges,
                "reach": reach,
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
