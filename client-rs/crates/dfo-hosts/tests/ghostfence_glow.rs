//! The Ghostfence glow's meshes and ground held to the JS (conformance/renderb.fixture.mjs writes
//! fixtures/renderb/ghostfence_glow.json from src/render/ghostfenceGlow.js).

use dfo_hosts::land::ghostfence_glow::*;
use serde_json::Value;

fn fixture() -> Value {
    let p = format!("{}/../../conformance/fixtures/renderb/ghostfence_glow.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e} (run node conformance/run-all.mjs)"));
    serde_json::from_str(&text).unwrap()
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}
fn f32s(v: &Value) -> Vec<f32> {
    f64s(v).into_iter().map(|x| x as f32).collect()
}
fn idx(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

fn lay_of(v: &Value) -> FenceLay {
    FenceLay {
        fine: f32s(&v["fine"]),
        coarse: f32s(&v["coarse"]),
        kind: v["kind"].as_array().unwrap().iter().map(|k| k.as_u64().unwrap() as u8).collect(),
    }
}

#[test]
fn meshes_and_ground_match_js() {
    let fx = fixture();
    let f = &fx["frame"];
    let frame = GhostfenceFrame {
        cx: f["cx"].as_f64().unwrap(),
        cy: f["cy"].as_f64().unwrap(),
        n: f["n"].as_u64().unwrap() as usize,
        pts: f64s(&f["pts"]),
        tan: f64s(&f["tan"]),
        gate: f["gate"].as_u64().unwrap() as usize,
    };
    let m = glow_meshes(&frame);
    let w = &fx["mesh"];
    assert_eq!((m.px, m.py), (w["px"].as_i64().unwrap() as i32, w["py"].as_i64().unwrap() as i32));
    assert_eq!(m.curtain, f32s(&w["curtain"]));
    assert_eq!(m.curtain_of, idx(&w["curtainOf"]));
    assert_eq!(m.halo, f32s(&w["halo"]));
    assert_eq!(m.halo_of, idx(&w["haloOf"]));

    let r = &fx["ring"];
    let positions = f32s(&r["positions"]);
    let ring = RingLayer {
        base_x: r["baseX"].as_f64().unwrap(),
        base_y: r["baseY"].as_f64().unwrap(),
        radius: r["radius"].as_f64().unwrap(),
        side: r["side"].as_u64().unwrap() as usize,
        positions: &positions,
        ground: None,
    };
    let md = &fx["mid"];
    let heights = f32s(&md["heights"]);
    let mid = MidLayer {
        heights: &heights,
        base_x: md["baseX"].as_f64().unwrap(),
        base_y: md["baseY"].as_f64().unwrap(),
        radius: md["radius"].as_f64().unwrap(),
        sub: md["sub"].as_f64().unwrap(),
    };
    // the fixture's feet: 'a' and 'c' on the frame and built, 'b' another frame's
    let a = FenceFeet { idx: vec![0, 5], seats: vec![7.5, 8.25], points: vec![0, 1, 40], heights: vec![3.5, 4.5, 5.5] };
    let c = FenceFeet { idx: vec![5], seats: vec![9.75], points: vec![], heights: vec![] };
    let grounds = [
        fence_ground(&frame, &[&a, &c], Some(mid), Some(ring)),
        fence_ground(&frame, &[], None, Some(ring)),
        fence_ground(&frame, &[], None, None),
    ];
    for (g, want) in grounds.iter().zip(fx["grounds"].as_array().unwrap()) {
        assert_eq!(g.0, lay_of(&want["pylons"]), "{} pylons", want["name"]);
        assert_eq!(g.1, lay_of(&want["points"]), "{} points", want["name"]);
    }
    let cells = [[1.0, 2.0, 3.0, 4.0, 0.3, 0.6], [1.0, 2.0, 3.0, 4.0, 0.7, 0.2], [5.0, -1.0, 2.0, 8.0, 0.5, 0.5]];
    let got: Vec<f64> = cells.iter().map(|c| cell_height(c[0], c[1], c[2], c[3], c[4], c[5])).collect();
    assert_eq!(got, f64s(&fx["cell"]));

    // the ring-only ground drops some pylons: every halo quad of one is dropped whole
    let feet = glow_feet(&m.halo_of, &grounds[1].0);
    for (q, quad) in m.halo_of.chunks(6).enumerate() {
        let dropped = quad.iter().any(|&k| grounds[1].0.kind[k] == 2);
        assert!((0..6).all(|c| (feet[3 * (q * 6 + c) + 2] == 2.0) == dropped));
    }
}
