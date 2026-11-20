//! Low Poly Trees' door against the JS (conformance/assets/scd.mjs `trees`): the same seeded pictures resampled and
//! turned top-down, hash for hash, and a submesh's alpha. Skips without the fixture.

use dfo_scene::jungle::lpt_door as d;
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// The fixtures' xorshift128.
struct Rng([u32; 4]);
impl Rng {
    fn new(seed: u32) -> Self {
        Rng([123456789 ^ seed, 362436069, 521288629, 88675123])
    }
    fn next(&mut self) -> f64 {
        let [a, b, c, dd] = self.0;
        let t = a ^ (a << 11);
        let d2 = dd ^ (dd >> 19) ^ (t ^ (t >> 8));
        self.0 = [b, c, dd, d2];
        d2 as f64 / 4294967296.0
    }
}

#[test]
fn the_pictures_and_the_alpha_match_the_js() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("lpt_door: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let want = &fx["trees"];
    let mut r = Rng::new(want["seed"].as_u64().unwrap() as u32);
    for pic in want["pics"].as_array().unwrap() {
        let n = |k: &str| pic[k].as_u64().unwrap() as usize;
        let (pw, ph, w, h) = (n("pw"), n("ph"), n("w"), n("h"));
        let data: Vec<u8> = (0..pw * ph * 4).map(|_| (r.next() * 256.0).floor() as u8).collect();
        assert_eq!(fnv(&data), pic["seed"].as_str().unwrap());
        assert_eq!(fnv(&d::nearest_rgba(pw, ph, &data, w, h)), pic["nearest"].as_str().unwrap());
        assert_eq!(fnv(&d::top_down_of(pw, ph, &data)), pic["topDown"].as_str().unwrap());
    }
    for a in want["alpha"].as_array().unwrap() {
        let got = d::lpt_alpha_of(a[0].as_bool().unwrap(), a[1].as_f64());
        assert_eq!(got, a[2].as_f64().unwrap(), "{a}");
    }
}
