//! net/wire.js hitSpellFields and net/writLaw.js commissionFilledBy against the JS (conformance/dfo-rulesk/a_net.mjs).
mod common;

use common::{check, f};
use serde_json::Value;

use dfo_rulesk::commission::commission_filled_by;
use dfo_rulesk::hit_spell::hit_spell_fields;

#[test]
fn a_net() {
    check("a_net.json", 1100, |name, args| match name {
        "hitSpellFields" => hit_spell_fields(Some(&args[0]), f(&args[1])).unwrap_or(Value::Null),
        "commissionFilledBy" => Value::Bool(commission_filled_by(&args[0], Some(&args[1]))),
        _ => panic!("unknown case {name}"),
    });
}
