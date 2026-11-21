//! Holds `dfo_sea::acts` to the home's doors in `src/net/realm/actKinds.js` (`fixtures/sea/acts.json`).
mod common;

use common::*;
use dfo_sea::acts::*;
use serde_json::json;

#[test]
fn the_doors_match_the_js() {
    let mut passed = 0;
    for (i, c) in load("acts.json").as_array().unwrap().iter().enumerate() {
        let kind = c["kind"].as_str().unwrap();
        assert!(SEA_ACT_KINDS.contains(&kind));
        let got = act_ok(kind, &c["a"]);
        passed += got as usize;
        assert_eq!(got, c["ok"].as_bool().unwrap(), "act {i} {kind} {}", c["a"]);
    }
    assert!(passed > 20, "acts the door takes: {passed}");
}

#[test]
fn the_builders_pass_their_doors() {
    assert!(act_ok("chartRead", &chart_read("0123456789abcdef")));
    assert!(act_ok("cacheRaise", &cache_raise(-1.0)));
    assert_eq!(cache_raise(-1.0), json!({ "s": 4294967295u32 }));
    assert!(act_ok("jobTake", &job_take("12,-34:5:1", "12,-34", 50)));
    assert!(act_ok("jobDone", &job_done("12,-34:5:1")));
    assert!(act_ok("jobDrop", &job_drop("12,-34:5:1")));
    assert!(act_ok("seaMeet", &sea_meet(7.0, 3, -812, 4000, 0)));
    assert!(act_ok("seaTake", &sea_take(7.0)));
    assert!(act_ok("seaClaim", &sea_claim(7.0, 12)));
    assert!(!act_ok("seaNope", &json!({})));
}
