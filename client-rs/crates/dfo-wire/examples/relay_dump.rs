//! Prints every client frame of `conformance/fixtures/relay/c2r.json` the JS takes, parsed and encoded again by
//! this crate: one JSON line each, `{name, has_hello, text}`. `conformance/relay.crosscheck.mjs` feeds them back
//! through the JS's own `parseClient`.
use dfo_wire::relay::parse_client;
use serde_json::{json, Value};

fn main() {
    let path = format!(
        "{}/../../conformance/fixtures/relay/c2r.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("{path}: run `node conformance/run-all.mjs` first");
        std::process::exit(1);
    };
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(&text) else {
        eprintln!("{path}: not a list");
        std::process::exit(1);
    };
    for e in all.iter().filter(|e| e.get("parsed").is_some()) {
        let Some(has_hello) = e["has_hello"].as_bool() else {
            continue;
        };
        // a long frame is kept as its parts: before, a run of 'x' this long, after
        let t = match (e["text"].as_str(), e["text_parts"].as_array()) {
            (Some(t), _) => t.to_string(),
            (None, Some(p)) => format!(
                "{}{}{}",
                p[0].as_str().unwrap_or(""),
                "x".repeat(p[1].as_u64().unwrap_or(0) as usize),
                p[2].as_str().unwrap_or("")
            ),
            _ => continue,
        };
        match parse_client(&t, has_hello) {
            Ok(f) => println!(
                "{}",
                json!({ "name": e["name"], "has_hello": has_hello, "text": f.to_text() })
            ),
            Err(r) => println!("{}", json!({ "name": e["name"], "refused": r.0 })),
        }
    }
}
