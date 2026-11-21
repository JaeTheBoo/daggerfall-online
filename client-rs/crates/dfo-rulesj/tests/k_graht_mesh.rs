//! grahtOakMesh.js's skeleton and mesh against the JS (conformance/dfo-rulesj/k_graht_mesh.mjs).
mod common;

use common::{cases, f, same};
use serde_json::{json, Value};

use dfo_rulesj::graht_oak::{blob_jitter, graht_oak_mesh, graht_tree, icosphere};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * 1f64.max(a.abs())
}

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}

fn every(a: &[f32], n: usize, k: usize) -> Vec<f64> {
    (0..a.len() / n).step_by(k).flat_map(|i| a[i * n..i * n + n].iter().map(|&x| f64::from(x))).collect()
}

#[test]
fn graht_oak_mesh_matches_js() {
    let all = cases("k_graht_mesh.json");
    assert!(all.len() >= 19);
    let mut exact = 0usize;
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap(), c[1].as_array().unwrap(), &c[2]);
        match name {
            "tree" => {
                let g = graht_tree(f(&a[0]) as usize);
                let got = json!({ "twist": g.twist, "flutes": g.flutes, "flutePhase": g.flute_phase,
                    "fins": g.fins.iter().map(|x| json!([x.root, x.root_turn])).collect::<Vec<_>>(),
                    "limbs": g.limbs.iter().map(|l| json!({ "path": l.path, "r0": l.r0,
                        "forks": l.forks.iter().map(|q| json!([q.path, q.r0, q.at])).collect::<Vec<_>>() }))
                        .collect::<Vec<_>>(),
                    "blobs": g.blobs.iter().map(|b| json!([b.c, b.r, b.squash, b.limb, b.seed])).collect::<Vec<_>>(),
                    "vines": g.vines.iter().map(|v| json!([v.top, v.length, v.turn])).collect::<Vec<_>>(),
                    "height": g.height, "crownR": g.crown_r });
                assert!(same(&got, want), "tree {a:?}\n got {got}\nwant {want}");
            }
            "mesh" => {
                let m = graht_oak_mesh(f(&a[0]) as usize, f(&a[1]) as usize);
                assert_eq!(json!(m.subs), want["subs"], "subs {a:?}");
                let sums = floats(&want["sums"]);
                for (k, arr) in [&m.positions, &m.normals, &m.uvs].into_iter().enumerate() {
                    let s: f64 = arr.iter().map(|&x| f64::from(x)).sum();
                    assert!(close(s, sums[k], 1e-6) || (s - sums[k]).abs() < 1e-3, "sum {k} {a:?}: {s} {}", sums[k]);
                }
                for (key, arr, n) in [("p", &m.positions, 3), ("n", &m.normals, 3), ("uv", &m.uvs, 2)] {
                    let (got, w) = (every(arr, n, 23), floats(&want[key]));
                    assert_eq!(got.len(), w.len(), "{key} {a:?}");
                    for (i, (x, y)) in got.iter().zip(&w).enumerate() {
                        exact += usize::from(x == y);
                        assert!(close(*x, *y, 1e-5), "{key}[{i}] {a:?}: {x} vs {y}");
                    }
                }
            }
            "ico" => {
                let (v, fc) = icosphere(f(&a[0]) as u32);
                assert!(same(&json!([v.len(), fc]), want), "ico {a:?}");
            }
            "jitter" => assert_eq!(blob_jitter(f(&a[0]) as u32, f(&a[1]) as usize), f(want), "jitter {a:?}"),
            _ => panic!("unknown case {name}"),
        }
    }
    assert!(exact > 0);
}
