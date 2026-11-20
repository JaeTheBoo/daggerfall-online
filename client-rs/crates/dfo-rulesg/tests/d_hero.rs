//! The hero fragments' registry against the JS (conformance/rulesg/d_hero.mjs).
mod common;

use common::check;
use serde_json::{json, Value};

use dfo_rulesg::eg_hero_frags::{eg_hero_frag_laws, eg_hero_frags};

fn text(l: &Value, k: &str) -> Value {
    l.get(k).cloned().unwrap_or(Value::Null)
}

#[test]
fn hero_registry_matches_the_js() {
    check("d_hero.json", 12, |name, a| match name {
        "registry" => json!(eg_hero_frags()
            .iter()
            .map(|l| json!([text(l, "id"), text(l, "kit"), text(l, "class"), text(l, "variant")]))
            .collect::<Vec<_>>()),
        "egHeroFragLaws" => {
            json!(eg_hero_frag_laws(a[0].as_str().unwrap()).iter().map(|l| text(l, "id")).collect::<Vec<_>>())
        }
        _ => panic!("unknown case {name}"),
    });
}
