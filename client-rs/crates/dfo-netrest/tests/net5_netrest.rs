//! Round 5 held to the JS: the hub's signature on an arch's call (`fixtures/net5/netrest/egcall.json`, each case signed
//! and judged by src/net/eliteGates/egCallSig.js) and the sea referee's numbers (`searef.json`).

use std::path::PathBuf;

use dfo_netrest::elite::receipt::{eg_call_bytes, verify_eg_call, CallSite, EgCall};
use dfo_netrest::sea::SEA_REF;
use dfo_netrest::side::util::b64url_decode;
use serde_json::Value;

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net5/netrest").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net5)", p.display()));
    serde_json::from_str(&text).unwrap()
}

/// A number as the fixture keeps it ("#num:-0" for -0).
fn num(v: &Value) -> f64 {
    match v.as_str() {
        Some("#num:-0") => -0.0,
        Some(s) => panic!("unexpected tag {s}"),
        None => v.as_f64().unwrap(),
    }
}

fn call_of(c: &Value) -> EgCall {
    let s = &c["site"];
    let site = (!s.is_null()).then(|| CallSite {
        px: num(&s["px"]),
        py: num(&s["py"]),
        x: num(&s["x"]),
        y: num(&s["y"]),
        z: num(&s["z"]),
        yaw: num(&s["yaw"]),
    });
    EgCall {
        b: c["b"].as_str().unwrap().into(),
        os: c["os"].as_str().unwrap().into(),
        o: c["o"].as_str().unwrap().into(),
        op: num(&c["op"]),
        ew: (!c["ew"].is_null()).then(|| num(&c["ew"])),
        site,
        sg: c["sg"].as_str().map(Into::into),
    }
}

#[test]
fn eg_call_verdicts_match_js() {
    let fx = fixture("egcall.json");
    let cases = fx["cases"].as_array().unwrap();
    assert!(cases.len() >= 60, "{} cases", cases.len());
    let mut failed = Vec::new();
    let (mut good, mut bad) = (0, 0);
    for k in cases {
        let name = k["name"].as_str().unwrap();
        let c = call_of(&k["call"]);
        let key = k["key"].as_str().map(|s| b64url_decode(s).unwrap());
        let want = k["ok"].as_bool().unwrap();
        if let (Some(site), Some(bytes)) = (&c.site, k["bytes"].as_str()) {
            let got = eg_call_bytes(&c.b, &c.os, &c.o, c.op, c.ew, site);
            if got != bytes {
                failed.push(format!("{name}: bytes {got:?}, js {bytes:?}"));
            }
        }
        let got = verify_eg_call(&c, key.as_deref());
        if got != want {
            failed.push(format!("{name}: rust {got}, js {want}"));
        }
        if want {
            good += 1;
        } else {
            bad += 1;
        }
    }
    assert!(good >= 8 && bad >= 50, "{good} good, {bad} refused");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn eg_call_never_panics_on_odd_keys() {
    let c = EgCall {
        b: String::new(),
        os: String::new(),
        o: String::new(),
        op: f64::NAN,
        ew: None,
        site: Some(CallSite { px: 0.0, py: 0.0, x: 0.0, y: 0.0, z: 0.0, yaw: 0.0 }),
        sg: Some("A".repeat(86)),
    };
    for key in [&[][..], &[0u8; 31][..], &[0xffu8; 32][..], &[0u8; 33][..]] {
        assert!(!verify_eg_call(&c, Some(key)));
    }
    assert!(!verify_eg_call(&EgCall { sg: Some("é".repeat(43)), ..c.clone() }, Some(&[0u8; 32])));
}

#[test]
fn sea_ref_matches_js() {
    let want = fixture("searef.json");
    let got = serde_json::to_value(SEA_REF).unwrap();
    let (w, g) = (want.as_object().unwrap(), got.as_object().unwrap());
    assert_eq!(w.keys().collect::<Vec<_>>(), g.keys().collect::<Vec<_>>());
    for (k, v) in w {
        assert_eq!(v.as_f64(), g[k].as_f64(), "{k}");
    }
}
