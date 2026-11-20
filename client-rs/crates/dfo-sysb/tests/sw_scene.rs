//! The scene cache against the JS: conformance/fixtures/sysb/sw_scene.json.

mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_sysb::sw::scene_cache::{self as sc, SceneCache};

fn script(steps: &[Value], entries: &[Value], graft: &Value) -> Value {
    let mut c = SceneCache::default();
    let mut out = Vec::new();
    for st in steps {
        let a = st[1].as_str().unwrap_or("");
        let e = |i: &Value| &entries[f(i) as usize];
        let r = match st[0].as_str().unwrap() {
            "cache" => {
                c.cache_scene(a, e(&st[2]));
                Value::Null
            }
            "perm" => {
                c.add_permanent_scene(a);
                Value::Null
            }
            "removePerm" => {
                c.remove_permanent_scene(a);
                Value::Null
            }
            "contains" => json!(c.contains_permanent_scene(a)),
            "fold" => json!(c.fold_layout_copies(a)),
            "decor" => json!(c.take_scene_decor(a)),
            "hidden" => json!(c.clear_scene_hidden(a)),
            "own" => json!(c.take_scene_own(a)),
            "restore" => c.restore_cached_scene(a).unwrap_or(Value::Null),
            "clear" => {
                c.clear_scene_cache(st[1] == Value::Bool(true));
                Value::Null
            }
            _ => json!(c.graft_permanent_scene(graft, a)),
        };
        out.push(json!([r, c.snapshot()]));
    }
    Value::Array(out)
}

#[test]
fn sw_scene_matches_js() {
    check("sw_scene.json", 20, |name, a| match name {
        "interiorSceneName" => json!(sc::interior_scene_name(&a[0], &a[1])),
        "worldSceneName" => json!(sc::world_scene_name(&a[0], &a[1])),
        "layoutSceneName" => json!(sc::layout_scene_name(a[0].as_str().unwrap(), a[1].as_str())),
        "cacheScene" => {
            let mut c = SceneCache::default();
            c.cache_scene("S", &a[0]);
            c.snapshot()
        }
        "sceneScript" => script(a[0].as_array().unwrap(), a[1].as_array().unwrap(), &a[2]),
        "restoreSceneCache" => SceneCache::restore(&a[0]).snapshot(),
        _ => panic!("unknown case {name}"),
    });
}
