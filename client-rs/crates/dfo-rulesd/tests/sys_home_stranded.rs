//! homeStranded.js: the homes kept, the goods brought home and the ghosts dropped, against the JS.

mod common;
mod netkit;

use std::collections::HashSet;

use dfo_rulesd::js::js_key_order;
use dfo_rulesd::systems::decor::stranded::{
    bring_stranded_home, drop_ghosts, keep_stranded_homes, uid_key, StrandCache,
};
use netkit::f;
use serde_json::{json, Map, Value};

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}
fn cache(scenes: &Value, perm: &[String]) -> StrandCache {
    StrandCache {
        scenes: scenes.as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().into(), p[1].clone())).collect(),
        permanent: perm.iter().cloned().collect(),
    }
}
fn out(c: &StrandCache) -> Value {
    let mut perm: Vec<&String> = c.permanent.iter().collect();
    perm.sort();
    json!({ "scenes": c.scenes.iter().map(|(n, e)| json!([n, e])).collect::<Vec<_>>(), "permanent": perm })
}

#[test]
fn home_stranded() {
    common::check("sys_home_stranded.json", 15, |name, args| match name {
        "keep" => {
            let mut c = cache(&args[0], &strs(&args[1]));
            let kept = keep_stranded_homes(&mut c, &args[2]);
            json!({ "kept": kept, "cache": out(&c) })
        }
        "bring" => {
            let mut c = cache(&args[0], &[]);
            let shared: HashSet<String> = strs(&args[4]).into_iter().collect();
            let mut chests: Vec<(String, Vec<Value>)> = args[5]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.clone(), v.as_array().unwrap().clone()))
                .collect();
            let carried = args[6].as_array().unwrap().clone();
            let moved =
                bring_stranded_home(&mut c, f(args, 1), f(args, 2), &strs(&args[3]), &shared, &mut chests, &carried);
            let m: Map<String, Value> = chests.into_iter().map(|(k, v)| (k, Value::Array(v))).collect();
            let entries: Vec<Value> = js_key_order(&m).into_iter().map(|k| json!([k, m[k.as_str()]])).collect();
            json!({ "moved": moved, "chests": entries, "cache": out(&c) })
        }
        "ghosts" => {
            let mut c = cache(&args[0], &[]);
            let uids: Option<HashSet<String>> =
                args[2].as_array().map(|a| a.iter().filter_map(|u| uid_key(&json!({ "uid": u }))).collect());
            drop_ghosts(&mut c, args[1].as_str().unwrap(), uids.as_ref());
            out(&c)
        }
        _ => panic!("unknown case {name}"),
    });
}
