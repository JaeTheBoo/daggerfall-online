//! Road clearance against the JS's (conformance/assets/roadclearance.mjs): Basic Roads' network and the same layer
//! past the Bay, the path bytes on and past the table, the segment clip, the box and point tests and the WoD site
//! laws, swept with the part's own generator. Skips without the fixture.

use dfo_terrain::arena_roads::*;
use dfo_terrain::pathdata::*;
use dfo_terrain::roadclearance::*;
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
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(1664525).wrapping_add(1013904223)
}
fn unit(s: u32) -> f64 {
    (s >> 8) as f64 / 16777216.0
}

/// The part's layer: three crossings out of the Bay and a track past it.
fn layer() -> ArenaLayer {
    let joins = [
        Join { side: ' ', meet: (500, 3), gate: (497, -20), run: Vec::new() },
        Join { side: ' ', meet: (996, 250), gate: (1030, 263), run: Vec::new() },
        Join { side: ' ', meet: (2, 100), gate: (-25, 111), run: Vec::new() },
    ];
    let mut l = join_layer(&joins);
    let mut add = ArenaLayer::default();
    for (x, y) in [(-40, 300), (-40, 299), (-40, 301)] {
        add.tracks.set(beyond_key(x, y), 0x88);
    }
    merge_arena_roads(&mut l, &add);
    l
}

fn sorted(m: &Bits) -> Value {
    let mut v: Vec<(i64, u8)> = m.keys.iter().copied().zip(m.vals.iter().copied()).collect();
    v.sort();
    json!(v.iter().map(|&(k, b)| json!([k, b])).collect::<Vec<_>>())
}

#[test]
fn road_clearance_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadclearance.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let past = layer();
    assert_eq!(fx["layer"]["roads"], sorted(&past.roads));
    assert_eq!(fx["layer"]["tracks"], sorted(&past.tracks));
    assert_eq!(fx["layer"]["join"], sorted(&past.join));
    for &k in &past.roads.keys {
        let (x, y) = beyond_pixel(k);
        assert_eq!(beyond_key(x, y), k);
    }
    assert_eq!(fx["consts"], json!([PATH_HALF_WIDTH, UNITS_PER_METRE, WOD_PIECE_ROAD_CLEAR].map(|v| v.to_string())));

    let net = RoadNet::load(&default_dir()).unwrap();
    let paths = Paths { net: &net, past: Some(&past) };
    let mut bytes = Vec::new();
    for y in (-30..530).step_by(3) {
        for x in (-50..1050).step_by(3) {
            bytes.extend([
                paths.paths_data_point(x, y),
                paths.roads_data_point(x, y),
                paths.table_paths_data_point(x, y),
            ]);
        }
    }
    for (x, y) in [(497, -20), (-40, 300), (1030, 263), (-25, 111), (500, 0), (999, 250)] {
        bytes.extend([
            paths.paths_data_point(x, y),
            paths.data_point(PathType::Rivers, x, y),
            past.join_byte(x, y),
            past.corners(PathKind::Roads, x, y),
        ]);
    }
    assert_eq!(fx["bytes"], fnv(&bytes), "path bytes");

    let mut s = 5u32;
    let mut seg = Vec::new();
    for i in 0..20000 {
        let mut v = [0.0; 8];
        for x in v.iter_mut() {
            s = lcg(s);
            *x = (s >> 20) as f64 - 2048.0;
        }
        if i % 5 == 0 {
            v[2] = v[0];
        }
        if i % 7 == 0 {
            v[3] = v[1];
        }
        let hit =
            segment_hits_rect(v[0], v[1], v[2], v[3], v[4].min(v[6]), v[5].min(v[7]), v[4].max(v[6]), v[5].max(v[7]));
        seg.push(hit as u8);
    }
    assert_eq!(fx["seg"], fnv(&seg), "segment clip");

    let mut pixels = Vec::new();
    for _ in 0..400 {
        s = lcg(s);
        pixels.push([((s >> 8) % 1000) as i32, ((s >> 18) % 500) as i32]);
    }
    pixels.extend([
        [0, 0],
        [999, 499],
        [500, 0],
        [996, 250],
        [2, 100],
        [-40, 300],
        [1030, 263],
        [-25, 111],
        [1200, -300],
    ]);
    assert_eq!(fx["pixels"], json!(pixels));
    let mut boxes = Vec::new();
    for &[px, py] in &pixels {
        for k in 0..6 {
            s = lcg(s);
            let x = unit(s) * 98304.0 - 32768.0;
            s = lcg(s);
            let z = unit(s) * 98304.0 - 32768.0;
            s = lcg(s);
            let w = unit(s) * if k == 5 { 200000.0 } else { 6000.0 };
            s = lcg(s);
            let c = unit(s) * 1200.0;
            boxes.push(box_near_path(Some(&paths), px, py, x, z, x + w, z + w * 0.6, c) as u8);
            boxes.push(point_near_path(Some(&paths), px, py, x, z, c) as u8);
        }
    }
    assert_eq!(fx["boxes"], fnv(&boxes), "box and point tests");
    assert!(!box_near_path(None, 500, 250, 0.0, 0.0, 1.0, 1.0, 0.0));

    let names = [
        "WOD_Rocks_01",
        "WOD_Rocks_Cave_02",
        "WOD_Mountain_03",
        "WOD_Camp_04",
        "wod_Rocks_01",
        "WOD_Rocks_",
        "WOD_Mountain",
        "X_WOD_Rocks_1",
        "WOD_Rocks_Caves",
        "",
    ];
    assert_eq!(fx["piece"], json!(names.map(wod_piecewise)));

    let sites = fx["sites"].as_array().unwrap();
    for (i, site) in sites.iter().enumerate() {
        let mut objs = Vec::new();
        s = lcg(s);
        for _ in 0..s >> 29 {
            s = lcg(s);
            let ox = unit(s) * 80.0 - 20.0;
            s = lcg(s);
            objs.push([ox, unit(s) * 80.0 - 40.0]);
        }
        s = lcg(s);
        let rect = TileRect {
            x: ((s >> 8) % 128) as f64,
            y: ((s >> 16) % 128) as f64,
            width: (1 + (s >> 24) % 6) as f64,
            height: (1 + (s >> 28)) as f64,
        };
        let [px, py] = pixels[i % pixels.len()];
        let name = if i % 9 == 0 { "WOD_Rocks_01" } else { "WOD_Camp_01" };
        let foot: Vec<f64> = site["foot"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(foot, wod_site_footprint(&objs, &rect, 6.4), "site {i} footprint");
        assert_eq!(site["clear"], json!(wod_site_clear(Some(&paths), px, py, name, &objs, &rect, 6.4)), "site {i}");
    }
}
