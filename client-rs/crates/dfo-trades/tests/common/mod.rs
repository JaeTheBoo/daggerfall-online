//! What every trades conformance test shares: the fixture reader.
#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

/// A fixture file's JSON, `fixtures/trades/<group>/<file>`.
pub fn fixture(group: &str, file: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/trades")
        .join(group)
        .join(file);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs trades)", p.display()));
    serde_json::from_str(&text).unwrap()
}
