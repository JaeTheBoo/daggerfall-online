//! The room the roads leave a point, and the curves past the Bay, against the JS's (conformance/assets/roadband.mjs):
//! every byte's curves and apexes, curve distances, and the room and near-road test about pixels on the Bay and past
//! it, swept with the part's own generator. Skips without the fixture.

use dfo_terrain::arena_roads::*;
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roadband::*;
use dfo_terrain::roadcurves::*;
use dfo_terrain::roads::{default_dir, RoadNet};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(1664525).wrapping_add(1013904223)
}
fn unit(s: u32) -> f64 {
    (s >> 8) as f64 / 16777216.0
}

/// The roadclearance part's layer: three crossings out of the Bay and a track past it.
fn layer() -> ArenaLayer {
    let joins = [
        Join { side: ' ', meet: (500, 3), gate: (497, -20), run: Vec::new() },
        Join { side: ' ', meet: (996, 250), gate: (1030, 263), run: Vec::new() },
        Join { side: ' ', meet: (2, 100), gate: (-25, 111), run: Vec::new() },
    ];
    let mut l = join_layer(&joins);
    for (x, y) in [(-40, 300), (-40, 299), (-40, 301)] {
        l.tracks.set(beyond_key(x, y), 0x88);
    }
    l
}

#[test]
fn road_band_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadband.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(fx["consts"], json!([PATH_HALF_M.to_string()]));

    let (mut curves, mut apex) = (Vec::new(), Vec::new());
    let bits_of = [128u8, 64, 32, 16, 8, 4, 2, 1];
    for b in 0..=255u8 {
        let c = curves_of(b);
        curves.extend([c.hub as u8 as f64, c.curves.len() as f64]);
        for q in &c.curves {
            curves.extend(q);
            curves.extend(curve_polyline(q));
        }
        for i in bits_of {
            for o in bits_of {
                apex.extend(curve_apex(b, i, o));
            }
        }
    }
    assert_eq!(fx["curves"], f64s(&curves), "curves");
    assert_eq!(fx["apex"], f64s(&apex), "apexes");

    let mut s = 77u32;
    let mut dist = Vec::new();
    for _ in 0..30000 {
        s = lcg(s);
        let b = (s >> 24) as u8;
        s = lcg(s);
        let x = unit(s) * 160.0 - 16.0;
        s = lcg(s);
        let y = unit(s) * 160.0 - 16.0;
        dist.push(curve_distance(b, x, y));
    }
    assert_eq!(fx["dist"], f64s(&dist), "curve distances");

    let mut pixels = vec![
        [497, -20],
        [497, -10],
        [498, -1],
        [-25, 111],
        [-10, 105],
        [1030, 263],
        [1010, 255],
        [-40, 300],
        [500, 3],
        [996, 250],
        [2, 100],
        [300, 200],
        [999, 499],
        [0, 0],
    ];
    for _ in 0..200 {
        s = lcg(s);
        pixels.push([((s >> 8) % 1000) as i32, ((s >> 18) % 500) as i32]);
    }
    assert_eq!(fx["pixels"], json!(pixels));
    let net = RoadNet::load(&default_dir()).unwrap();
    let past = layer();
    let paths = Paths { net: &net, past: Some(&past) };
    let (mut room, mut near) = (Vec::new(), Vec::new());
    for &[px, py] in &pixels {
        for k in 0..12 {
            s = lcg(s);
            let x = unit(s) * 2457.6 - 819.2;
            s = lcg(s);
            let z = unit(s) * 2457.6 - 819.2;
            s = lcg(s);
            let reach = match k {
                0 => 0.0,
                1 => -3.0,
                _ => unit(s) * if k < 6 { 60.0 } else { 900.0 },
            };
            room.push(road_room(Some(&paths), px, py, x, z, reach));
            near.push(near_road(Some(&paths), px, py, x * 40.0, z * 40.0, reach * 40.0) as u8);
        }
    }
    assert_eq!(fx["roomOpen"], json!(room.iter().filter(|&&r| r > 0.0 && r < 900.0).count()));
    assert_eq!(fx["room"], f64s(&room), "room");
    assert_eq!(fx["near"], fnv(&near), "near road");
    assert_eq!(
        fx["nullRoom"],
        json!([road_room(None, 0, 0, 0.0, 0.0, 5.0), road_room(None, 0, 0, 0.0, 0.0, -5.0)].map(|v| v.to_string()))
    );
}
