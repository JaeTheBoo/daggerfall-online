//! The Unity texture codecs match the JS (conformance/assets/texcodecs.mjs): DXT1/5, BC7 and crunch decodes of
//! synthetic inputs and the box filter, hashed. Without the fixture each test passes empty.
mod common;
use common::{fixture, fnv};
use dfo_assets::{bc7, crunch, dxt, resample};
use serde_json::Value;

fn unhex(v: &Value) -> Vec<u8> {
    let s = v.as_str().unwrap();
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}

#[test]
fn dxt_matches_js() {
    let Some((_, fx)) = fixture("texcodecs") else { return };
    for c in fx["dxt"].as_array().unwrap() {
        let out = dxt::dxt_decode(&unhex(&c["src"]), u(&c["w"]), u(&c["h"]), c["dxt5"].as_bool().unwrap()).unwrap();
        assert_eq!(fnv(&out), c["out"].as_str().unwrap(), "{c:?}");
    }
    assert!(dxt::dxt_decode(&[0; 7], 4, 4, false).is_err());
}

#[test]
fn bc7_matches_js() {
    let Some((_, fx)) = fixture("texcodecs") else { return };
    for c in fx["bc7"].as_array().unwrap() {
        let out = bc7::bc7_decode(&unhex(&c["src"]), u(&c["w"]), u(&c["h"])).unwrap();
        assert_eq!(fnv(&out), c["out"].as_str().unwrap(), "{}x{}", c["w"], c["h"]);
    }
}

#[test]
fn crunch_matches_js() {
    let Some((_, fx)) = fixture("texcodecs") else { return };
    for c in fx["crunch"].as_array().unwrap() {
        let up = crunch::unpack_unity_crunch(&unhex(&c["src"]), u(&c["level"])).unwrap();
        assert_eq!(if up.dxt5 { "DXT5" } else { "DXT1" }, c["format"].as_str().unwrap());
        assert_eq!((up.width as usize, up.height as usize), (u(&c["w"]), u(&c["h"])));
        assert_eq!(fnv(&up.blocks), c["out"].as_str().unwrap(), "level {}", c["level"]);
    }
    assert!(fx["refused"].as_bool().unwrap());
    assert!(crunch::unpack_unity_crunch(&[0; 80], 0).is_err());
}

#[test]
fn resample_matches_js() {
    let Some((_, fx)) = fixture("texcodecs") else { return };
    for c in fx["resample"].as_array().unwrap() {
        let (w, h, out) = resample::resample_rgba(
            &unhex(&c["src"]),
            u(&c["sw"]),
            u(&c["sh"]),
            c["w"].as_f64().unwrap(),
            c["h"].as_f64().unwrap(),
        );
        assert_eq!((w, h), (u(&c["ow"]), u(&c["oh"])));
        assert_eq!(fnv(&out), c["out"].as_str().unwrap(), "{} {}", c["w"], c["h"]);
    }
    for c in fx["mips"].as_array().unwrap() {
        let max = c["max"].as_f64().unwrap_or(f64::INFINITY);
        let got = resample::mip_fit_size(u(&c["w"]) as u32, u(&c["h"]) as u32, max);
        assert_eq!([got.0 as u64, got.1 as u64], [c["out"][0].as_u64().unwrap(), c["out"][1].as_u64().unwrap()]);
    }
}
