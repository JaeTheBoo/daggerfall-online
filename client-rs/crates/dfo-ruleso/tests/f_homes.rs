//! src/systems/online/onlineHomes.js homesGoneFrom against the JS (conformance/dfo-ruleso/f_homes.mjs).
mod common;

use common::check;
use serde_json::json;

use dfo_ruleso::home_sweep::homes_gone_from;
use dfo_sysb::sw::scene_cache::SceneCache;

#[test]
fn homes_gone() {
    check("f_homes.json", 60, |name, a| match name {
        "homesGoneFrom" => {
            let mut cache = SceneCache::default();
            for s in a[0].as_array().unwrap() {
                cache.cache_scene(s[0].as_str().unwrap(), &s[1]);
            }
            for p in a[1].as_array().unwrap() {
                cache.add_permanent_scene(p.as_str().unwrap());
            }
            let own_now: Vec<&str> = a[3].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            let own_now =
                |m: f64, k: f64| own_now.contains(&format!("{}:{}", dfo_js::num_str(m), dfo_js::num_str(k)).as_str());
            let (own, gone) = homes_gone_from(&mut cache, a[2].as_array().map(Vec::as_slice), &own_now);
            json!({"own": own, "gone": gone, "names": cache.names(), "permanent": cache.permanent()})
        }
        other => panic!("no case {other}"),
    });
}
