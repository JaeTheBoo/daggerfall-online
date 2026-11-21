//! The signature spells against the JS: conformance/fixtures/sysb/sw_sig.json.

mod common;

use common::check;
use serde_json::Value;

use dfo_magic::power::paths;
use dfo_sysb::sw::signature_spells as sig;

#[test]
fn sw_sig_matches_js() {
    check("sw_sig.json", 17, |_, a| sig::signature_spell(a[0].as_str().unwrap()).unwrap_or(Value::Null));
}

#[test]
fn offers_are_the_held_paths_own() {
    for p in paths() {
        let o = sig::signature_offers(Some(p));
        assert_eq!(o.len(), 1);
        assert_eq!(o[0]["path"], p.0.as_str());
        assert_eq!(o[0]["index"].as_f64(), Some(p.2));
    }
    assert!(sig::signature_offers(None).is_empty());
}
