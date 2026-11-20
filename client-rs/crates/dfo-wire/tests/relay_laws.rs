//! Every per-kind law of the wire against the JS: `fixtures/relay/laws.json` holds, for each JS law, inputs and the
//! JS's answer; the Rust port of the same name must answer the same. `RELAY_LAWS=a,b` checks only those laws.

use dfo_wire::relay::law::by_name;
use serde_json::Value;

#[test]
fn every_law_answers_as_the_js() {
    let path = format!(
        "{}/../../conformance/fixtures/relay/laws.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/run-all.mjs`)"));
    let laws: serde_json::Map<String, Value> = serde_json::from_str(&text).expect("laws.json");
    let only: Option<Vec<String>> = std::env::var("RELAY_LAWS")
        .ok()
        .map(|s| s.split(',').map(str::to_string).collect());
    let (mut bad, mut n) = (Vec::new(), 0);
    for (name, law) in &laws {
        if only.as_ref().is_some_and(|o| !o.contains(name)) {
            continue;
        }
        let Some(port) = by_name(name) else {
            bad.push(format!("{name}: no port"));
            continue;
        };
        for case in law["cases"].as_array().expect("cases") {
            let (input, want) = (&case[0], &case[1]);
            // a JS throw is a refusal the JS never meant to make: the port answers null there
            let want = if want.get("$threw").is_some() {
                &Value::Null
            } else {
                want
            };
            let got = port(input);
            // the text, not only the value: the same keys in the same order as JSON.stringify writes them
            #[allow(clippy::cmp_owned)]
            // the text on purpose: a value compare would drop the key order
            if got.to_string() != want.to_string() {
                bad.push(format!(
                    "{name}({input:.200}): js {want:.200}, rust {got:.200}"
                ));
            }
            n += 1;
        }
    }
    let mut per_law = std::collections::BTreeMap::new();
    for b in &bad {
        *per_law
            .entry(b.split(['(', ':']).next().unwrap_or(""))
            .or_insert(0) += 1;
    }
    eprintln!("cases that differ, by law: {per_law:?}");
    let shown: Vec<_> = bad.iter().take(60).collect();
    assert!(
        bad.is_empty(),
        "{} of {n} cases differ:\n{}",
        bad.len(),
        shown
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(n > 0, "no cases");
}
