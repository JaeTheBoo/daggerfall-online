//! Holds `dfo_actors::formats` to the JS byte formats: replays every case `conformance/actors/formats.mjs` recorded
//! (seeded inputs, node's deflate streams, broken blocks) and compares the bytes or the JS's error word for word.

mod common;

use common::{load, rng, Value};
use dfo_actors::formats::{deflate, lz4};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The fixture's seeded input: `n` bytes, each `floor(r() * alpha)`.
fn gen(spec: &Value) -> Vec<u8> {
    let mut r = rng(spec["seed"].as_i64().unwrap() as i32);
    let alpha = spec["alpha"].as_f64().unwrap();
    (0..spec["n"].as_u64().unwrap()).map(|_| (r() * alpha).floor() as u8).collect()
}

fn fnv1a(b: &[u8]) -> u32 {
    b.iter().fold(0x811c_9dc5u32, |h, &x| (h ^ u32::from(x)).wrapping_mul(0x0100_0193))
}

/// Bytes as the fixture sums them: hex when short, else length and FNV-1a.
fn sum(b: &[u8]) -> Value {
    if b.len() <= 64 {
        serde_json::json!({ "hex": hex(b) })
    } else {
        serde_json::json!({ "n": b.len(), "fnv": fnv1a(b) })
    }
}

fn answer(r: Result<Vec<u8>, String>) -> Value {
    match r {
        Ok(b) => sum(&b),
        Err(e) => serde_json::json!({ "err": e }),
    }
}

#[test]
fn formats_match_js() {
    let cases = load("formats");
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *counts.entry(f.to_string()).or_default() += 1;
        let got = match f {
            "deflate" => sum(&deflate::deflate_raw(&gen(a))),
            "inflate" => {
                let src = match a["hex"].as_str() {
                    Some(h) => unhex(h),
                    None => deflate::deflate_raw(&gen(&a["spec"])),
                };
                answer(deflate::inflate_raw(&src))
            }
            "lz4" => answer(lz4::lz4_block_decompress(
                &unhex(a["hex"].as_str().unwrap()),
                a["size"].as_u64().unwrap() as usize,
            )),
            _ => panic!("unknown case {f}"),
        };
        assert_eq!(&got, r, "case {i} {f} {}", c["a"].to_string().chars().take(300).collect::<String>());
    }
    for (f, k) in [("deflate", 40), ("inflate", 200), ("lz4", 150)] {
        assert!(counts.get(f).copied().unwrap_or(0) >= k, "too few {f} cases: {counts:?}");
    }
}

#[test]
fn round_trips() {
    let mut r = rng(5);
    for n in [0usize, 1, 2, 3, 100, 70_000] {
        let input: Vec<u8> = (0..n).map(|_| (r() * 7.0) as u8).collect();
        assert_eq!(deflate::inflate_raw(&deflate::deflate_raw(&input)).unwrap(), input);
    }
    assert!(lz4::lz4_block_decompress(&[0xf0], 15).is_err());
}
