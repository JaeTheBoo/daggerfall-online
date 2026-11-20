//! The spoils pool's words, sizes and level, the device's record store and the crash's door against the JS:
//! conformance/fixtures/scenerules/scenes_spoils.json.

mod common;

use std::collections::BTreeMap;

use common::{check, f, num};
use dfo_scenerules::js::stringify;
use dfo_scenerules::scenes::top::spoils_pool::*;
use serde_json::{json, Map, Value};

/// The fixture's device storage: `refuse` "set" throws on writes, "all" on every call.
#[derive(Default)]
struct Device {
    m: BTreeMap<String, String>,
    order: Vec<String>,
    refuse: Option<String>,
}
impl Device {
    fn put(&mut self, k: &str, v: &str) {
        if !self.m.contains_key(k) {
            self.order.push(k.to_string());
        }
        self.m.insert(k.to_string(), v.to_string());
    }
    fn dump(&self) -> Value {
        Value::Object(
            self.order.iter().filter_map(|k| self.m.get(k).map(|v| (k.clone(), json!(v)))).collect::<Map<_, _>>(),
        )
    }
}
impl DeviceStorage for Device {
    fn get_item(&self, k: &str) -> Result<Option<String>, StorageRefused> {
        if self.refuse.as_deref() == Some("all") {
            return Err(StorageRefused);
        }
        Ok(self.m.get(k).cloned())
    }
    fn set_item(&mut self, k: &str, v: &str) -> Result<(), StorageRefused> {
        if self.refuse.is_some() {
            return Err(StorageRefused);
        }
        self.put(k, v);
        Ok(())
    }
    fn remove_item(&mut self, k: &str) -> Result<(), StorageRefused> {
        if self.refuse.as_deref() == Some("all") {
            return Err(StorageRefused);
        }
        self.m.remove(k);
        self.order.retain(|x| x != k);
        Ok(())
    }
}

fn store_case(refuse: &Value, ops: &Value) -> Value {
    let dev = (refuse.as_str() != Some("none")).then(|| {
        let mut d = Device { refuse: refuse.as_str().map(str::to_string), ..Device::default() };
        d.put("pre", "{\"p\":1}");
        d.put("bad", "{cut");
        d.put("empty", "");
        d
    });
    let mut s = SpoilsStore::new(dev);
    let mut out = vec![json!(["pre", "bad", "empty"].map(|k| s.get(k)))];
    for op in ops.as_array().unwrap() {
        let k = op[1].as_str().unwrap();
        out.push(match op[0].as_str().unwrap() {
            "get" => s.get(k),
            "persisted" => json!(s.persisted(k)),
            "set" => {
                s.set(k, op.get(2).unwrap_or(&Value::Null));
                Value::Null
            }
            "hold" => {
                s.hold(k, op.get(2).unwrap_or(&Value::Null));
                Value::Null
            }
            _ => {
                s.remove(k);
                Value::Null
            }
        });
    }
    out.push(s.storage().map_or(Value::Null, Device::dump));
    Value::Array(out)
}

fn recover_case(v: &Value, opts: &Value, valid: &Value) -> Value {
    let key = opts["key"].as_str().unwrap_or(SPOILS_STORE_KEY).to_string();
    let mut d = Device::default();
    if !v.is_null() {
        d.put(&key, &stringify(v));
    }
    let mut s = SpoilsStore::new(Some(d));
    let saves = opts["saves"].as_array().cloned().unwrap_or_default();
    let in_save = opts["inSave"].as_array().cloned();
    let o = Recover { who: opts.get("who").cloned(), saves: &saves, key: &key, in_save: in_save.as_deref() };
    let table: Vec<(String, Value)> = valid
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e[0].as_str().unwrap_or("undefined").to_string(), e[1].clone()))
        .collect();
    let mut valid_item = |it: &Value| {
        let k = stringify(it);
        table.iter().find(|(x, _)| *x == k).map(|(_, v)| v.clone()).filter(|v| !v.is_null())
    };
    let (mut took, mut handed) = (Vec::new(), Vec::new());
    let n = recover_spoils(
        &mut s,
        &mut |p| took.push(p),
        &o,
        &mut |r| handed.push(r.get("id").cloned().unwrap_or(Value::Null)),
        &mut valid_item,
    );
    let after = s.storage().and_then(|d| d.m.get(&key).cloned());
    json!({ "n": n, "took": took, "handed": handed, "after": after })
}

#[test]
fn scenes_spoils_matches_js() {
    check("scenes_spoils.json", 130, |name, a| match name {
        "iconSize" => {
            let (w, h) = icon_size(f(&a[0]), f(&a[1]));
            json!([num(w), num(h)])
        }
        "spoilsLevel" => {
            // `l` undefined or null reads as no claim level; a string is no safe integer
            let l = if a[2] == json!(true) || a[1].is_null() || a[1].is_string() { None } else { Some(f(&a[1])) };
            num(spoils_level(f(&a[0]), l))
        }
        "spentKey" => json!(spent_key(&a[0], a[1].as_str())),
        "mailOf" => json!(mail_of(Some(&a[0]))),
        "savedSince" => json!(saved_since(a[0].as_array().unwrap(), Some(&a[1]), f(&a[2]))),
        "spoilsGold" => json!(spoils_gold_text(&a[0])),
        "spoilsGoldName" => json!(spoils_gold_name(&a[0])),
        "spoilsItem" => json!(spoils_item_text(a[0].as_str().unwrap(), a[1].as_str())),
        "lostText" => json!([lost_mailed_text(), lost_back_text()]),
        "spoilsStore" => store_case(&a[0], &a[1]),
        "recoverSpoils" => recover_case(&a[0], &a[1], &a[2]),
        _ => panic!("no case {name}"),
    });
}
