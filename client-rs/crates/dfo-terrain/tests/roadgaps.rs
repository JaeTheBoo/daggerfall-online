//! The region network's gap links against the JS's (conformance/assets/roadgaps.mjs): the same synthetic grids off
//! the same generator and the Bay's own network, links and grids hash for hash. Skips without the fixture.

use dfo_terrain::roadgaps::link_gaps;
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

/// The part's grid of short pieces.
fn synth(g: u32, w: i32, h: i32) -> (Vec<u8>, Vec<u8>) {
    let (mut roads, mut tracks) = (vec![0u8; (w * h) as usize], vec![0u8; (w * h) as usize]);
    let d: [(u8, i32, i32); 8] =
        [(128, 0, -1), (64, 1, -1), (32, 1, 0), (16, 1, 1), (8, 0, 1), (4, -1, 1), (2, -1, 0), (1, -1, -1)];
    let mut s = 1000 + g;
    for _ in 0..(w * h + 11) / 12 {
        s = lcg(s);
        let (mut x, mut y) = (((s >> 8) % w as u32) as i32, ((s >> 20) % h as u32) as i32);
        s = lcg(s);
        let arr = if s & 1 != 0 { &mut roads } else { &mut tracks };
        let len = 1 + ((s >> 4) & 3);
        for _ in 0..len {
            s = lcg(s);
            let k8 = ((s >> 12) & 7) as usize;
            let (bit, dx, dy) = d[k8];
            let back = d[(k8 + 4) % 8].0;
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                break;
            }
            arr[(y * w + x) as usize] |= bit;
            arr[(ny * w + nx) as usize] |= back;
            (x, y) = (nx, ny);
        }
    }
    (roads, tracks)
}

#[test]
fn road_gaps_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadgaps.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let cases = fx.as_array().unwrap();
    for (c, (g, w, h)) in cases.iter().zip([(0u32, 40, 30), (1, 97, 61), (2, 128, 128)]) {
        let (mut roads, mut tracks) = synth(g, w, h);
        assert_eq!(c["before"], json!(fnv(&roads) + &fnv(&tracks)), "grid {g} before");
        let blocked = |u: i32, v: i32| (u * 7 + v * 13 + g as i32) % 23 == 0;
        let owns = |u: i32, v: i32| u >= 2 && v >= 2 && u < w - 2 && v < h - 2;
        let links = link_gaps(&mut roads, &mut tracks, w, h, blocked, owns);
        assert_eq!(c["links"], json!(links), "grid {g} links");
        assert_eq!(c["roads"], json!(fnv(&roads)), "grid {g} roads");
        assert_eq!(c["tracks"], json!(fnv(&tracks)), "grid {g} tracks");
    }
    let net = RoadNet::load(&default_dir()).unwrap();
    let (mut roads, mut tracks) = (net.roads.clone(), net.tracks.clone());
    let links = link_gaps(
        &mut roads,
        &mut tracks,
        1000,
        500,
        |u, v| net.rivers[(v * 1000 + u) as usize] != 0,
        |u, _| u % 3 != 0,
    );
    let bay = &cases[3];
    assert_eq!(bay["links"], json!(links));
    assert_eq!(bay["roads"], json!(fnv(&roads)));
    assert_eq!(bay["tracks"], json!(fnv(&tracks)));
}
