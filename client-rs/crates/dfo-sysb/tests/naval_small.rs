//! The small sea rules against the JS: conformance/fixtures/sysb/naval_small.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::cache_gold::cache_gold;

#[test]
fn naval_small_matches_js() {
    check("naval_small.json", 100, |name, a| match name {
        "cacheGold" => num(cache_gold(f(&a[0]), f(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
