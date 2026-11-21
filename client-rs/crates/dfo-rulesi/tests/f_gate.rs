//! The Burning Court's leftovers against the JS (conformance/dfo-rulesi/f_gate.mjs).
mod common;

use common::check;
use serde_json::json;

use dfo_rulesi::gate_court::{is_gate_arena, GATE_BLOCK_SIDE};

#[test]
fn gate_conforms() {
    check("f_gate.json", 13, |name, a| match name {
        "isGateArena" => json!(is_gate_arena(&a[0])),
        "side" => json!(GATE_BLOCK_SIDE),
        o => panic!("unknown case {o}"),
    });
}
