//! Matches conformance/assets/roadverge.mjs: the verge's room, crowns, fits and trunks (dfo_terrain::road_verge)
//! against src/world/road/roadVerge.js and lowPolyTrees.js lptVariety, on the same LCG's made inputs. Skips without
//! the fixture (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_terrain::road_verge::{
    lpt_crown_of, lpt_fit_cap, lpt_trunk_cap, lpt_variety, nature_reach, path_tile_mask, tile_room, Solid, TILE_M,
};
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64h(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }
    fn frac(&mut self) -> f64 {
        f64::from(self.next() >> 8) / 16777216.0
    }
}

#[test]
fn road_verge_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadverge.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no fixture roadverge.json: run `node conformance/run-all.mjs`; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let mut s = Lcg(4242);
    let mut tilemap = vec![0u8; 16384];
    let mut paths = vec![0u8; 16384];
    for i in 0..16384 {
        let r = s.next();
        tilemap[i] = if (r >> 24).is_multiple_of(4) {
            [46, 47, 55, 46 | 0x40][((r >> 8) & 3) as usize]
        } else {
            ((r >> 16) & 0xff) as u8
        };
        paths[i] = u8::from((r & 0xfff) < 40);
    }
    let mask = path_tile_mask(&tilemap, Some(&paths));
    let bare = path_tile_mask(&tilemap, None);
    let (mut variety, mut room, mut fit, mut trunk, mut reach) = (vec![], vec![], vec![], vec![], vec![]);
    for i in 0..400u32 {
        let px = ((s.next() >> 8) % 3000) as i32 - 1500;
        let py = ((s.next() >> 8) % 3000) as i32 - 1500;
        let (x, z) = (s.frac() * 819.2, s.frac() * 819.2);
        for loc in [false, true] {
            let v = lpt_variety(px, py, x, z, loc);
            variety.extend([v.scale, v.yaw]);
        }
        for r in [0.0, -1.0, 3.0, 12.5, 40.0] {
            room.push(tile_room(&mask, x, z, r));
        }
        for (crown, widest) in [(0.0, 1.4), (2.5, 1.4), (6.0, 1.4), (0.8, 1.0)] {
            fit.push(lpt_fit_cap(Some(&mask), None, px, py, x, z, crown, widest));
            fit.push(lpt_fit_cap(None, None, px, py, x, z, crown, widest));
        }
        let hw = s.frac() * 3.0;
        reach.push(nature_reach(hw, 500 + (i % 14), i % 40, px, py, x, z));
    }
    let solids: Vec<Solid> = (0..12)
        .map(|_| {
            let c = [s.frac() * 60.0, s.frac() * 5.0, s.frac() * 60.0];
            Solid { c, r: s.frac() * 2.0 }
        })
        .collect();
    for _ in 0..300 {
        let (x, z) = (s.frac() * 70.0, s.frac() * 70.0);
        for (t, w) in [(0.0, 1.0), (1.2, 1.4), (3.42, 1.0), (0.5, 1.4)] {
            trunk.push(lpt_trunk_cap(&solids, x, z, t, w));
            trunk.push(lpt_trunk_cap(&[], x, z, t, w));
        }
    }
    let mut crowns = vec![];
    for a in [500, 501, 502, 503, 504, 505, 506, 507, 508, 509, 510, 511, 302, 600] {
        for r in 0..40 {
            crowns.push(lpt_crown_of(a, r));
        }
    }
    assert_eq!(fx["tileM"].as_f64().unwrap(), TILE_M);
    for (i, o) in solids.iter().enumerate() {
        let w: Vec<f64> = fx["solids"][i].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(w, vec![o.c[0], o.c[1], o.c[2], o.r], "solid {i}");
    }
    assert_eq!(fx["mask"], fnv(&mask));
    assert_eq!(fx["bare"], fnv(&bare));
    assert_eq!(fx["variety"], f64h(&variety));
    assert_eq!(fx["room"], f64h(&room));
    assert_eq!(fx["fit"], f64h(&fit));
    assert_eq!(fx["trunk"], f64h(&trunk));
    assert_eq!(fx["reach"], f64h(&reach));
    assert_eq!(fx["crowns"], f64h(&crowns));
}
