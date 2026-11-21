//! A spawned dungeon's location record against the JS (conformance/dfo-rulesi/b_spawn.mjs).
mod common;

use common::{check, f};

use dfo_rulesi::spawned_location::synthesize_dungeon_location;

#[test]
fn spawn_conforms() {
    check("b_spawn.json", 50, |name, a| match name {
        "synthesize" => synthesize_dungeon_location(
            &a[0],
            f(&a[1]),
            f(&a[2]),
            f(&a[3]),
            &a[4],
            a[5].as_bool().unwrap(),
            (!a[6].is_null()).then(|| f(&a[6])),
        )
        .unwrap_or(serde_json::Value::Null),
        o => panic!("unknown case {o}"),
    });
}
