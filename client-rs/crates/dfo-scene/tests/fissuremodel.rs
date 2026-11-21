//! A brass fissure's model (`dfo_scene::fissure_model`) against conformance/assets/fissuremodel.mjs: layout, vents,
//! solids and clearances, stands, and models under made-up ground, hash for hash.

mod sdcommon;

use dfo_scene::fissure_model::{
    build_fissure_model, fissure_layout, fissure_solids, fissure_stands, fissure_vents, solid_clearance, FissureId,
    FissureParts, FISSURE_BARE_R,
};
use sdcommon::{f64s, fixture, model, same};
use serde_json::{json, Value};

const IDS: [[f64; 4]; 4] =
    [[0.0, 0.0, 0.0, 0.0], [3.0, 1.0, 12.0, 2.0], [20001.0, 2.0, 405.0, 0.0], [7.0, 3.0, 5.0, 4.0]];
const STANDS: [(usize, [f64; 2], bool); 4] =
    [(0, [7.0, 10.0], false), (5, [7.0, 10.0], true), (12, [7.0, 10.0], false), (3, [2.0, 3.0], true)];

fn id(i: [f64; 4]) -> FissureId {
    FissureId { n: i[0], stage: i[1], area: i[2], k: i[3] }
}
fn ground(i: usize) -> Box<dyn Fn(f64, f64) -> f64> {
    match i {
        0 => Box::new(|_, _| 0.0),
        1 => Box::new(|x, z| 0.02 * x * x - 0.03 * z + 0.01 * x * z),
        _ => Box::new(|x, z| if x > 3.0 { f64::NAN } else { 0.1 * z + 0.5 }),
    }
}

#[test]
fn fissure_model_matches_the_js() {
    let Some(want) = fixture("fissuremodel") else { return };
    let mut points = Vec::new();
    let mut x = -11.0;
    while x <= 11.0 {
        let mut z = -9.0;
        while z <= 9.0 {
            points.push((x, z));
            z += 1.25;
        }
        x += 1.5;
    }
    let mut layouts = Vec::new();
    let mut vents = Vec::new();
    let mut solids = Vec::new();
    let mut stands = Vec::new();
    let mut models = Vec::new();
    for i in IDS {
        let l = fissure_layout(id(i));
        let mut v: Vec<f64> = l.spine.iter().flat_map(|s| [s.x, s.z, s.w]).collect();
        v.extend(l.branches.iter().flatten().flat_map(|s| [s.x, s.z, s.w]));
        v.extend(l.slabs.iter().flat_map(|s| [s.x, s.z, s.len, s.wid, s.lift, s.side, s.a]));
        v.extend(l.cogs.iter().flat_map(|g| [g.x, g.z, g.r, g.a, g.lean]));
        v.extend([l.pipe.x, l.pipe.z, l.pipe.a, l.pipe.gap, l.pillar.x, l.pillar.z, l.pillar.a]);
        layouts.push(json!(f64s(&v)));
        vents.push(json!(f64s(&fissure_vents(id(i)).concat())));
        let s = fissure_solids(&l);
        let mut v: Vec<f64> = s.boxes.iter().flat_map(|b| [b.x, b.z, b.a, b.hx, b.hz]).collect();
        v.extend(s.rods.iter().flat_map(|r| [r.x0, r.z0, r.x1, r.z1, r.r]));
        v.extend(points.iter().map(|&(x, z)| solid_clearance(&s, x, z)));
        solids.push(json!(f64s(&v)));
        for (n, ring, colossus) in STANDS {
            let st = fissure_stands(id(i), n, ring, colossus);
            let col = st.colossus.map_or(Value::Null, |c| json!(f64s(&c)));
            stands.push(json!([st.foes.len(), f64s(&st.foes.concat()), col]));
        }
        for g in 0..3 {
            let d = FissureParts::default();
            for p in [d, FissureParts { ground: false, ..d }, FissureParts { solid: false, ..d }] {
                models.push(model(&build_fissure_model(id(i), &*ground(g), p)));
            }
        }
    }
    same("layouts", &json!(layouts), &want["layouts"]);
    same("vents", &json!(vents), &want["vents"]);
    same("solids", &json!(solids), &want["solids"]);
    same("stands", &json!(stands), &want["stands"]);
    same("models", &json!(models), &want["models"]);
    same("bare", &json!(FISSURE_BARE_R), &want["bare"]);
}
