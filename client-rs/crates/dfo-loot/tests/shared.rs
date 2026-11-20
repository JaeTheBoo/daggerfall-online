//! The shared dice against `src/systems/seededRolls.js`.
mod common;

use dfo_loot::shared::{hash_stream, seeded_rolls};
use serde_json::Value;

#[test]
fn dice_match_the_js() {
    let cases = common::cases("shared.json");
    assert!(!cases.is_empty());
    for c in &cases {
        let name = c[1][0].as_str().unwrap();
        let want = c[2].as_array().unwrap();
        let got: Vec<Value> = match c[0].as_str().unwrap() {
            "hashStream" => {
                let mut h = hash_stream(name);
                want.iter().map(|_| Value::from(h())).collect()
            }
            _ => {
                let mut r = seeded_rolls(name);
                want.iter().map(|_| Value::from(r())).collect()
            }
        };
        assert_eq!(&got, want, "{} {name:?}", c[0]);
    }
}
