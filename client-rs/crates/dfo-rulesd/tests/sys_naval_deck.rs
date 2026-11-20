//! src/systems/naval/navalDeck.js: every little hull's bake and every question asked of it, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::naval::deck::{
    build_deck, deck_flat, into_deck, main_level, out_of_deck, DeckMesh, Extent, NavalDeck, DECK_CELL, DECK_INSET,
};
use netkit::{a, f};
use serde_json::{json, Value};

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(common::f).collect()).unwrap_or_default()
}
fn pt(p: Option<[f64; 3]>) -> Value {
    p.map_or(Value::Null, |p| json!([common::num(p[0]), common::num(p[1]), common::num(p[2])]))
}
fn m16(v: &Value) -> [f64; 16] {
    let n = nums(v);
    std::array::from_fn(|i| n[i])
}
fn levels(at: &[usize], y: &[f64]) -> Value {
    json!({ "at": at, "y": y.iter().map(|&v| common::num(v)).collect::<Vec<_>>() })
}

fn bake(d: &NavalDeck) -> Value {
    let g = &d.g;
    json!({
        "nx": g.nx, "nz": g.nz, "count": d.count,
        "y": g.y.iter().map(|&v| common::num(v)).collect::<Vec<_>>(),
        "main": common::num(main_level(d)),
        "more": g.more.as_ref().map(|m| json!({ "at": m.at, "y": m.y.iter().map(|&v| common::num(v)).collect::<Vec<_>>(), "piece": m.piece })),
        "floors": g.floors.as_ref().map(|l| levels(&l.at, &l.y)),
        "flights": g.flights,
        "ajar": g.ajar.as_ref().map(|l| levels(&l.at, &l.y)),
    })
}

fn opt(args: &[Value], i: usize) -> Option<f64> {
    a(args, i).map(common::f)
}

fn run(file: &str) {
    let mut deck: Option<NavalDeck> = None;
    common::check(file, 5000, |name, args| {
        if name == "bake" {
            let held: Vec<(Vec<f64>, Vec<u32>, bool)> = args[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| {
                    let ix = m["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
                    (nums(&m["positions"]), ix, m["moves"].as_bool().unwrap_or(false))
                })
                .collect();
            let meshes: Vec<DeckMesh> =
                held.iter().map(|(p, i, m)| DeckMesh { positions: p, indices: i, moves: *m }).collect();
            let e = &args[2];
            let ext = Extent {
                min_x: common::f(&e["minX"]),
                max_x: common::f(&e["maxX"]),
                min_z: common::f(&e["minZ"]),
                max_z: common::f(&e["maxZ"]),
            };
            let o = &args[3];
            let cell = o.get("cell").map_or(DECK_CELL, common::f);
            let inset = o.get("inset").map_or(DECK_INSET, common::f);
            let d = build_deck(&meshes, ext, cell, inset);
            let out = bake(&d);
            deck = Some(d);
            return out;
        }
        if name == "flat" {
            return common::num(deck_flat());
        }
        if name == "into" || name == "out" {
            let p = nums(&args[1]);
            let p = [p[0], p[1], p[2]];
            let q = if name == "into" { into_deck(&m16(&args[0]), p) } else { out_of_deck(&m16(&args[0]), p) };
            return pt(Some(q));
        }
        let d = deck.as_mut().unwrap();
        let (x, z) = (f(args, 0), f(args, 1));
        match name {
            "walkable" => json!(d.walkable(x, z)),
            "heightAt" => common::num(d.height_at(x, z, opt(args, 2), opt(args, 3))),
            "pieceAt" => json!(d.piece_at(x, z, f(args, 2), opt(args, 3).unwrap_or(f64::INFINITY))),
            "ajarAt" => common::num(d.ajar_at(x, z, f(args, 2))),
            "keep" => pt(d.keep(x, z, f(args, 2), f(args, 3))),
            "under" => json!(d.under(x, z, f(args, 2), f(args, 3))),
            "nearest" => pt(d.nearest(x, z, opt(args, 2).unwrap_or(f64::NAN))),
            "clamp" => pt(d.clamp(x, z, f(args, 2), opt(args, 3).unwrap_or(f64::NAN))),
            "land" => pt(d.land(x, z, f(args, 2))),
            "rail" => pt(d.rail(x, z, opt(args, 2).unwrap_or(f64::NAN))),
            "spots" => Value::Array(d.spots(f(args, 0), opt(args, 1)).into_iter().map(|p| pt(Some(p))).collect()),
            "path" => {
                let (p, q) = (nums(&args[0]), nums(&args[1]));
                d.path([p[0], p[1]], [q[0], q[1]])
                    .map_or(Value::Null, |w| Value::Array(w.into_iter().map(|p| pt(Some(p))).collect()))
            }
            _ => panic!("unknown case {name}"),
        }
    });
}

#[test]
fn naval_deck_sloops_flights_planks_shelves() {
    run("sys_naval_deck.json");
}

#[test]
fn naval_deck_cabins_doors_hatches_boats() {
    run("sys_naval_deck2.json");
}
