//! pathFreePixel against the JS (conformance/dfo-rulesab/c_paths.mjs): a made-up Bay network and road layer past it.
mod common;

use common::{cases, check, i};
use dfo_rulesab::spawn_ground::path_free_pixel;
use dfo_terrain::arena_roads::{beyond_key, ArenaLayer};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roads::{RoadNet, MAP_H, MAP_W};
use serde_json::{json, Value};

#[test]
fn path_free_matches_js() {
    let all = cases("c_paths.json");
    let net_case = &all.iter().find(|c| c[0] == "network").unwrap()[1];
    let mut arrays = vec![vec![0u8; MAP_W * MAP_H]; 4];
    let at = |k: &Value| ["roads", "tracks", "rivers", "streams"].iter().position(|n| k == n).unwrap();
    for b in net_case[0].as_array().unwrap() {
        arrays[at(&b[0])][(i(&b[1]) + i(&b[2]) * MAP_W as i64) as usize] = i(&b[3]) as u8;
    }
    let mut layer = ArenaLayer::default();
    for b in net_case[1].as_array().unwrap() {
        let key = beyond_key(i(&b[1]) as i32, i(&b[2]) as i32);
        if at(&b[0]) == 0 {
            layer.roads.set(key, i(&b[3]) as u8)
        } else {
            layer.tracks.set(key, i(&b[3]) as u8)
        }
    }
    let [r, t, v, s]: [Vec<u8>; 4] = arrays.try_into().unwrap();
    let net = RoadNet::from_arrays(r, t, v, s).unwrap();
    let paths = Paths { net: &net, past: Some(&layer) };
    check("c_paths.json", 25, |name, a| match name {
        "network" => Value::Null,
        "pathFree" => json!(path_free_pixel(&paths, i(&a[0]), i(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
