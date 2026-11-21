//! jungleNature.js jungleLayout past its tile pass against the JS (conformance/dfo-rulesr/d_jungle.mjs).
mod common;

use common::{check, f, fnv, fnv_f32, mulberry32, num, samples_of};
use serde_json::{json, Value};

use dfo_rulesg::jungle_nature::{jungle_tiles, JungleIn};
use dfo_rulesr::jungle_layout::{jungle_storeys, Flat, Layout, StoreysIn};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roads::RoadNet;

const NINES: [[f64; 9]; 5] = [
    [2.0; 9],
    [1.0, 0.7, 0.2, 0.9, 0.6, 0.1, 0.5, 0.3, -0.2],
    [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.82],
    [-0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.31],
    [-3.0; 9],
];
const RECORDS: [u8; 12] = [1, 2, 3, 1, 2, 2, 10, 0, 4, 51, 2, 1];

/// cases.mjs fnvF64.
fn fnv_f64(list: &[f64]) -> u32 {
    fnv(list.iter().flat_map(|v| {
        let b = v.to_bits();
        [i64::from(b as u32), i64::from((b >> 32) as u32)]
    }))
}

fn pair_json(p: &dfo_rulesr::jungle_roadside::StoodPair) -> Value {
    json!({ "kind": p.kind, "js": num(p.js), "turn": num(p.turn), "ax": num(p.ax), "az": num(p.az), "y": num(p.y),
        "trees": p.trees.iter().map(|t| json!({ "species": t.species, "record": t.record, "x": num(t.x), "z": num(t.z),
            "y": num(t.y) })).collect::<Vec<_>>() })
}

fn layout_case(a: &[Value]) -> Value {
    let (px, py, seed, ni) = (f(&a[0]) as i32, f(&a[1]) as i32, f(&a[2]) as u32, f(&a[3]) as usize);
    let (canopy, with_paths, with_beach) = (a[4] == true, a[5] == true, a[7] == true);
    let k = seed - 300;
    let mut rng = mulberry32(seed);
    let lo = 0.03 + rng() * 0.02;
    let amp = [0.005, 0.04, 0.15][(k % 3) as usize];
    let hm = samples_of(seed, px, py, lo, amp);
    let blocks: Vec<u8> = (0..64).map(|_| RECORDS[(rng() * RECORDS.len() as f64).floor() as usize]).collect();
    let tm: Vec<u8> =
        (0..128 * 128).map(|i| if rng() < 0.03 { 0 } else { blocks[((i >> 11) << 3) | ((i & 127) >> 4)] }).collect();
    let paths: Vec<u8> = (0..128 * 128).map(|_| u8::from(rng() < 0.02)).collect();
    let own: Vec<Flat> = (0..120)
        .map(|i| {
            let (x, y, z) = (rng() * 819.0, rng() * 30.0, rng() * 819.0);
            Flat { record: 7 + i % 3, archive: 504, x, y, z, wood: false, jungle: None, js: None }
        })
        .collect();
    let nine = NINES[ni];
    let canopy_nine = nine.map(|v| v + 0.1);
    let beach: Vec<f32> = hm.iter().enumerate().map(|(i, &v)| if i % 3 != 0 { v } else { 0.01 }).collect();
    let share_at = |x: f64, z: f64| {
        dfo_terrain::jungle::region::jungle_share(dfo_terrain::jungle::region::jungle_depth_at(px, py, &nine, x, z))
    };
    let tiles = jungle_tiles(&JungleIn {
        px,
        py,
        nine: &nine,
        canopy,
        heightmap: &hm,
        tilemap: &tm,
        beach: with_beach.then_some(&beach[..]),
        paths: with_paths.then_some(&paths[..]),
        share_at: &share_at,
        forest_cover: &dfo_terrain::floracover::forest_cover,
        cleared: &|_, _| false,
        pull: &|_, _| 0.0,
    });
    let mut net = RoadNet {
        roads: vec![0; 500_000],
        tracks: vec![0; 500_000],
        rivers: vec![0; 500_000],
        streams: vec![0; 500_000],
    };
    if let Some(b) = a[6].as_array() {
        net.roads[(px + py * 1000) as usize] = f(&b[0]) as u8;
        net.tracks[(px + py * 1000) as usize] = f(&b[1]) as u8;
    }
    let paths_net = Paths { net: &net, past: None };
    let out = match tiles {
        Some(mut t) => {
            // d_jungle.mjs's hook: a few tiles in a place's fields
            for ti in 0..t.open.len() {
                if t.ground[ti] != 0.0 && ti % 9 == 0 {
                    t.open[ti] = if ti % 4 == 0 { 1.0 } else { 0.5 };
                }
            }
            jungle_storeys(
                &StoreysIn {
                    px,
                    py,
                    tiles: &t,
                    nine: &nine,
                    canopy: canopy.then_some(&canopy_nine),
                    heightmap: &hm,
                    net: (!a[6].is_null()).then_some(&paths_net),
                },
                &own,
            )
        }
        None => Layout { flats: own, pairs: Vec::new(), graht: Vec::new() },
    };
    let list: Vec<f64> = out
        .flats
        .iter()
        .flat_map(|fl| {
            [
                f64::from(fl.record),
                f64::from(fl.archive),
                fl.x,
                fl.y,
                fl.z,
                f64::from(u8::from(fl.wood)),
                fl.jungle.map_or(-1.0, |s| s as f64),
                fl.js.unwrap_or(-1.0),
            ]
        })
        .collect();
    json!({
        "n": out.flats.len(), "flats": fnv_f64(&list), "pairs": out.pairs.iter().map(pair_json).collect::<Vec<_>>(),
        "graht": fnv_f32(&out.graht), "oaks": out.graht.len(),
        "kinds": [out.flats.iter().filter(|fl| fl.jungle.is_some()).count(),
            out.flats.iter().filter(|fl| fl.archive == 500 && fl.jungle.is_none()).count()],
    })
}

#[test]
fn jungle_storeys_match_the_js() {
    check("d_jungle.json", 60, |name, a| match name {
        "jungleLayout" => layout_case(a),
        _ => panic!("unknown case {name}"),
    });
}
