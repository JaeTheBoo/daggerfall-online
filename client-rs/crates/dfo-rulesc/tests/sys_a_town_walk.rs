//! src/systems/travel/townWalk.js against the JS: conformance/fixtures/rulesc/a_town_walk.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::travel::town_walk as tw;
use dfo_society::lw_town_paths::{NavGrid, PathOpts, PathScratch};
use serde_json::{json, Value};

struct Grid {
    width: usize,
    height: usize,
    weights: Vec<f64>,
    bytes: Option<Vec<u8>>,
}

impl NavGrid for Grid {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, x: i64, y: i64) -> f64 {
        let i = y as usize * self.width + x as usize;
        match &self.bytes {
            Some(b) => f64::from(b[i] >> 4),
            None => self.weights[i],
        }
    }
    fn grid(&self) -> Option<&[u8]> {
        self.bytes.as_deref()
    }
}

fn cell(v: &Value) -> [i64; 2] {
    [f(&v[0]) as i64, f(&v[1]) as i64]
}

fn cells(v: &[[i64; 2]]) -> Value {
    json!(v)
}

fn passages(v: &Value) -> Vec<Vec<[i64; 2]>> {
    v.as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().map(cell).collect()).collect()
}

fn way(w: Option<tw::TownWay>) -> Value {
    w.map_or(Value::Null, |w| json!({ "cells": cells(&w.cells), "inside": w.inside, "reached": w.reached }))
}

#[test]
fn town_walk() {
    let mut grids: Vec<(usize, usize, Vec<f64>)> = Vec::new();
    let mut scratch = PathScratch::default();
    common::check("a_town_walk.json", 700, |name, args| {
        if name == "grids" {
            // the grids every later case names: read once, answered as given
            return common::cases("a_town_walk.json")[0][2].clone();
        }
        if name == "consts" {
            return json!([
                tw::TOWN_PACE_MAX,
                tw::IMPERIAL_PACE_MAX,
                tw::TOWN_SNAP_CELLS,
                tw::TOWN_EXIT_TRIES,
                tw::TOWN_WAY_H_WEIGHT,
                tw::GATE_REACH_CELLS,
                tw::TOWN_WAY_MARGIN,
                tw::WAY_CELLS_A_STEP,
                tw::PIECES_CELLS_A_STEP
            ]);
        }
        if grids.is_empty() {
            let all = &common::cases("a_town_walk.json")[0][2];
            for g in all.as_array().unwrap() {
                let w = g["weights"].as_array().unwrap().iter().map(f).collect();
                grids.push((g["width"].as_u64().unwrap() as usize, g["height"].as_u64().unwrap() as usize, w));
            }
        }
        let a = &args[0];
        let (width, height, weights) = grids[a["g"].as_u64().unwrap() as usize].clone();
        let bytes = a["bytes"]
            .as_bool()
            .unwrap()
            .then(|| weights.iter().enumerate().map(|(i, w)| ((*w as u8) << 4) | (i % 3) as u8).collect());
        let nav = Grid { width, height, weights, bytes };
        let carved = a.get("carved").and_then(|p| tw::carve_nav(&nav, &passages(p)));
        let nv: &dyn NavGrid = match &carved {
            Some(c) => c,
            None => &nav,
        };
        match name {
            "componentsOf" => json!(tw::components_of(nv)),
            "edgePieces" => {
                let e = tw::edge_pieces(width, height, &tw::components_of(nv));
                json!({ "edge": e.edge.into_iter().collect::<Vec<_>>(), "all": e.all })
            }
            "gatePassage" => {
                tw::gate_passage(nv, cell(&args[1]), f(&args[2]) as i64).map_or(Value::Null, |c| cells(&c))
            }
            "carveNav" => tw::carve_nav(nv, &passages(&args[1])).map_or(Value::Null, |c| json!(c.grid)),
            "snapCell" => tw::snap_cell(nv, cell(&args[1]), f(&args[2]) as i64, None).map_or(Value::Null, |c| json!(c)),
            "exitCells" => {
                let c = cell(&args[1]);
                cells(&tw::exit_cells(nv, [c[0] as f64, c[1] as f64], f(&args[2]) as usize, None))
            }
            "clearLine" => json!(tw::clear_line(nv, cell(&args[1]), cell(&args[2]), f(&args[3]))),
            "simplifyWay" => {
                let c: Vec<[i64; 2]> = args[1].as_array().unwrap().iter().map(cell).collect();
                cells(&tw::simplify_way(nv, &c, f(&args[2])))
            }
            "townWayCells" | "townWayCellsOpts" => {
                let label = tw::components_of(nv);
                let opts = (name == "townWayCellsOpts")
                    .then(|| PathOpts { h_weight: f(&args[3]), max_expansions: f(&args[4]) });
                way(tw::town_way_cells(nv, &mut scratch, &label, cell(&args[1]), cell(&args[2]), opts))
            }
            _ => num(f64::NAN),
        }
    });
}
