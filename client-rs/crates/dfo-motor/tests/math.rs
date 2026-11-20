//! Holds `dfo_motor::jsmath` to V8: the digests and edges `conformance/math.fixture.mjs` recorded.
use dfo_motor::jsmath as m;
use serde_json::Value;

fn from_hex(h: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(h, 16).expect("hex"))
}

/// xorshift128 on 32-bit words, seeded as the fixture seeds it.
struct Rng(u32, u32, u32, u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Rng(
            123456789 ^ seed,
            362436069,
            521288629,
            88675123 ^ seed.wrapping_mul(0x9e3779b9),
        )
    }
    fn next(&mut self) -> u32 {
        let t = self.0 ^ (self.0 << 11);
        self.0 = self.1;
        self.1 = self.2;
        self.2 = self.3;
        self.3 = (self.3 ^ (self.3 >> 19)) ^ (t ^ (t >> 8));
        self.3
    }
}

fn bits(hi: u32, lo: u32) -> f64 {
    f64::from_bits(((hi as u64) << 32) | lo as u64)
}

fn gen(name: &str, n: &mut Rng) -> f64 {
    let unit = |n: &mut Rng| {
        let hi = 0x3ff00000 | (n.next() & 0xfffff);
        bits(hi, n.next()) - 1.5
    };
    match name {
        "bits" => {
            let hi = n.next();
            bits(hi, n.next())
        }
        "unit" => unit(n) * 2.0,
        "r8" => unit(n) * 16.0,
        "r1e3" => unit(n) * 2000.0,
        "r1e9" => unit(n) * 2e9,
        "wide" => {
            let e = n.next() % 121;
            let s = if n.next() & 1 != 0 { 0x80000000 } else { 0 };
            let hi = s | ((e + 963) << 20) | (n.next() & 0xfffff);
            bits(hi, n.next())
        }
        _ => panic!("generator {name}"),
    }
}

fn digest(values: &[f64]) -> String {
    let (mut h1, mut h2) = (0x811c9dc5u32, 0x01000193u32);
    for &v in values {
        let b = if v.is_nan() {
            0x7ff8000000000000
        } else {
            v.to_bits()
        };
        for w in [(b >> 32) as u32, b as u32] {
            h1 = (h1 ^ w).wrapping_mul(0x01000193);
            h2 = (h2 ^ w).wrapping_mul(0x5bd1e995);
            h2 ^= h2 >> 15;
        }
    }
    format!("{h1:08x}{h2:08x}")
}

type F = fn(&[f64]) -> f64;
const FNS: &[(&str, usize, F)] = &[
    ("sin", 1, |a| m::sin(a[0])),
    ("cos", 1, |a| m::cos(a[0])),
    ("tan", 1, |a| m::tan(a[0])),
    ("exp", 1, |a| m::exp(a[0])),
    ("atan2", 2, |a| m::atan2(a[0], a[1])),
    ("sq", 1, |a| m::sq(a[0])),
    ("hypot2", 2, |a| m::hypot2(a[0], a[1])),
    ("hypot3", 3, |a| m::hypot3(a[0], a[1], a[2])),
    ("sqrt", 1, |a| m::sqrt(a[0])),
    ("min", 2, |a| m::min(a[0], a[1])),
    ("max", 2, |a| m::max(a[0], a[1])),
    ("floor", 1, |a| m::floor(a[0])),
    ("ceil", 1, |a| m::ceil(a[0])),
    ("atan", 1, |a| m::atan(a[0])),
    ("asin", 1, |a| m::asin(a[0])),
];
const GENS: &[&str] = &["bits", "unit", "r8", "r1e3", "r1e9", "wide"];

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

#[test]
fn math_matches_v8() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/fixtures/math/math.json"
    );
    let fx: Value = serde_json::from_str(
        &std::fs::read_to_string(path).expect("run node conformance/run-all.mjs"),
    )
    .unwrap();
    let block = fx["block"].as_u64().unwrap() as usize;
    let blocks = fx["blocks"].as_u64().unwrap() as usize;
    let mut bad = Vec::new();
    let mut draws = 0usize;
    let mut seed = 1u32;
    for &(name, arity, f) in FNS {
        for &g in GENS {
            let mut n = Rng::new(seed);
            seed += 1;
            let want = &fx["digests"][name][g];
            let mut outs = vec![0.0; block];
            for b in 0..blocks {
                for o in outs.iter_mut() {
                    let mut a = [0.0; 3];
                    for v in a.iter_mut().take(arity) {
                        *v = gen(g, &mut n);
                    }
                    *o = f(&a[..arity]);
                }
                draws += block;
                if digest(&outs) != want[b].as_str().unwrap() {
                    bad.push(format!("{name}/{g} block {b}"));
                }
            }
        }
        for row in fx["edges"][name].as_array().unwrap() {
            let r: Vec<f64> = row
                .as_array()
                .unwrap()
                .iter()
                .map(|h| from_hex(h.as_str().unwrap()))
                .collect();
            let got = f(&r[..arity]);
            if !same(got, r[arity]) {
                bad.push(format!(
                    "{name} edge {:?} got {:016x} want {:016x}",
                    &r[..arity],
                    got.to_bits(),
                    r[arity].to_bits()
                ));
            }
        }
    }
    assert!(draws > 1_000_000);
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
