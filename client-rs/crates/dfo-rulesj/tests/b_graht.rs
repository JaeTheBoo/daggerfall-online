//! grahtOakMesh.js's rule half against the JS (conformance/dfo-rulesj/b_graht.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesj::graht_oak::{
    fin_section_full, trunk_axis, trunk_radius, GRAHT_DETAIL, GRAHT_LODS, GRAHT_SUBS, GRAHT_VARIANTS,
};
use dfo_scene::jungle::graht::{graht_seed, graht_skeleton};

fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}

#[test]
fn graht_oak_law_matches_js() {
    let sks: Vec<_> = (0..GRAHT_VARIANTS).map(graht_skeleton).collect();
    check("b_graht.json", 200, |name, a| match name {
        "tables" => json!({ "variants": GRAHT_VARIANTS, "lods": GRAHT_LODS, "subs": GRAHT_SUBS,
            "detail": GRAHT_DETAIL.iter().map(|d| json!({ "trunkSides": d.trunk_sides, "limbSides": d.limb_sides,
                "limbSegments": d.limb_segments, "blobSub": d.blob_sub, "roots": d.roots, "fins": d.fins,
                "cards": d.cards, "vines": d.vines, "merged": d.merged, "forks": d.forks })).collect::<Vec<_>>() }),
        "seed" => json!(graht_seed(f(&a[0]) as usize)),
        "skeleton" => {
            let sk = &sks[f(&a[0]) as usize];
            let t = &sk.trunk;
            json!({ "trunk": { "r0": t.r0, "rCrown": t.r_crown, "rTop": t.r_top, "crownFrom": t.crown_from,
                    "leaderTop": t.leader_top, "flare": t.flare, "flareH": t.flare_h, "lean": t.lean, "leanK": t.lean_k,
                    "leanP": t.lean_p },
                "fins": sk.fins.iter().map(|q| json!({ "angle": q.angle, "reach": q.reach, "rise": q.rise,
                    "snake": q.snake })).collect::<Vec<_>>(),
                "height": sk.height, "crownR": sk.crown_r })
        }
        "trunk" => {
            let t = &sks[f(&a[0]) as usize].trunk;
            let y = f(&a[1]);
            json!([num(trunk_radius(t, y)), nums(&trunk_axis(t, y))])
        }
        "fin" => {
            let sk = &sks[f(&a[0]) as usize];
            let s = fin_section_full(&sk.trunk, &sk.fins[f(&a[1]) as usize], f(&a[2]));
            json!({ "y": num(s.y), "out": num(s.out), "sn": num(s.sn), "inner": num(s.inner), "ti": num(s.ti),
                "to": num(s.to) })
        }
        _ => panic!("unknown case {name}"),
    });
}
