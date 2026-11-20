//! dfo_scene::makers::town_plan against src/world/urban/townFabric.js fabricGrid and fabricPlan
//! (conformance/portd-world/townplan.mjs): made-up towns' grids and plans, cell for cell and edge for edge.

use dfo_scene::makers::town_plan::*;
use serde_json::{json, Value};

fn fnv(b: &[u8]) -> String {
    let h = b.iter().fold(0x811c9dc5u32, |h, &x| (h ^ x as u32).wrapping_mul(0x01000193));
    format!("{h:08x}")
}
fn nums<T: serde::de::DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap()
}

#[test]
fn plans_match_js() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-world/townplan.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        panic!("{path} missing: run node conformance/run-all.mjs portd-world");
    };
    let fx: Vec<Value> = serde_json::from_str(&text).unwrap();
    for (n, c) in fx.iter().enumerate() {
        let case = &c["case"];
        let (w, h) = (case["w"].as_i64().unwrap(), case["h"].as_i64().unwrap());
        let blocks: Vec<Option<FabricBlock>> = c["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| {
                (!b.is_null()).then(|| FabricBlock {
                    automap: nums(&b["automap"]),
                    ground: nums(&b["ground"]),
                    records: b["records"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|r| FabricRecord {
                            x: r["x"].as_f64().unwrap(),
                            z: r["z"].as_f64().unwrap(),
                            id: r["id"].as_u64().map(|v| v as u32),
                            plate: (!r["plate"].is_null()).then(|| nums(&r["plate"])),
                        })
                        .collect(),
                })
            })
            .collect();
        let on_ground = |x: i64, z: i64| (x * 7 + z * 3) % 11 != 0 && z > 3;
        let on_road = |x: i64, z: i64| (x - z).abs() < 2;
        let g = fabric_grid(
            w,
            h,
            |bx, by| blocks[(by * w + bx) as usize].as_ref(),
            case["ground"].as_bool().is_some_and(|b| b).then_some(&on_ground as &dyn Fn(i64, i64) -> bool),
            case["road"].as_bool().is_some_and(|b| b).then_some(&on_road as &dyn Fn(i64, i64) -> bool),
        );
        let grid: Vec<String> =
            [&g.town, &g.built, &g.house, &g.prop, &g.flagless, &g.grass, &g.road].iter().map(|a| fnv(a)).collect();
        assert_eq!(json!(grid), c["grid"], "case {n} grid");
        let o = &case["o"];
        let opts = PlanOpts {
            ends: o.get("ends").map(nums).unwrap_or_default(),
            centre: o.get("centre").map(nums),
            seed: o["seed"].as_u64().unwrap() as u32,
            mains: o.get("mains").and_then(Value::as_bool).unwrap_or(true),
            out_walls: o.get("outWalls").and_then(Value::as_bool).unwrap_or(true),
        };
        let p = plan_town(&g, &opts);
        let e3 = |l: &[dfo_scene::makers::town_fabric::Edge]| {
            json!(l.iter().map(|e| json!([e.inner, e.outer, e.dir])).collect::<Vec<_>>())
        };
        let cnt = &p.counts;
        assert_eq!(
            json!({"main": cnt.main, "pave": cnt.pave, "side": cnt.side, "alley": cnt.alley, "yard": cnt.yard,
                "yards": cnt.yards, "fences": cnt.fences, "gates": cnt.gates, "walls": cnt.walls, "dead": cnt.dead,
                "props": cnt.props, "shut": cnt.shut}),
            c["counts"],
            "case {n} counts"
        );
        assert_eq!(fnv(&p.plan.kind), c["kind"], "case {n} kind");
        assert_eq!(json!(p.paths), c["paths"], "case {n} paths");
        assert_eq!(json!(p.ends), c["ends"], "case {n} ends");
        assert_eq!(json!(p.centre), c["centre"], "case {n} centre");
        assert_eq!(e3(&p.plan.fences), c["fences"], "case {n} fences");
        assert_eq!(e3(&p.plan.gates), c["gates"], "case {n} gates");
        assert_eq!(e3(&p.plan.walls), c["walls"], "case {n} walls");
        assert_eq!(
            json!(p.plan.props.iter().map(|q| json!([q.cell, q.dir])).collect::<Vec<_>>()),
            c["props"],
            "case {n} props"
        );
        assert_eq!(json!(p.dead), c["dead"], "case {n} dead");
        assert_eq!(fnv(&p.shut), c["shut"], "case {n} shut");
        assert_eq!(fnv(&p.plan.under), c["under"], "case {n} under");
    }
}
