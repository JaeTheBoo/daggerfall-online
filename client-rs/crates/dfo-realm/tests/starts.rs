//! Holds `dfo_realm::starts` and `dfo_realm::first_visit` to `conformance/realm/starts.mjs`.
mod common;

use common::{is_undef, n, run};
use dfo_realm::first_visit as fv;
use dfo_realm::js::{to_js_string, to_number};
use dfo_realm::starts::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

fn start_json(s: &Start) -> Value {
    json!({
        "key": s.key, "quest": s.quest, "province": s.province, "capital": s.capital,
        "homeland": s.homeland, "lair": s.lair, "site": s.site(),
    })
}

/// JS's `String(x ?? '')` over a fixture argument.
fn name_arg(v: &Value) -> String {
    if v.is_null() || is_undef(v) {
        String::new()
    } else {
        to_js_string(Some(v))
    }
}

fn h(px: i64, py: i64) -> u32 {
    ((px as i32).wrapping_mul(73_856_093) ^ (py as i32).wrapping_mul(19_349_663)) as u32
}

/// conformance/realm/starts.mjs `fake`, with the lair sites the fixture read from src/world/tamrielDungeons.js.
struct FakeWorld {
    province: Option<String>,
    sites: HashMap<i64, (i64, i64)>,
}

/// src/world/tamrielDungeons.js lairCellOf over COUNTRY_GRID (x0 1024, y0 1024, 8192 wide, 4096 high, cells of 8).
fn lair_cell_of(px: i64, py: i64) -> Option<i64> {
    let (x, y) = (px + 1024, py + 1024);
    (x >= 0 && y >= 0 && x < 8192 && y < 4096).then(|| (y / 8) * 1024 + x / 8)
}

impl StartWorld for FakeWorld {
    fn cell_of(&self, px: i64, py: i64) -> Option<i64> {
        lair_cell_of(px, py)
    }
    fn site(&self, cell: i64) -> (i64, i64) {
        self.sites[&cell]
    }
    fn roll_at(&self, px: i64, py: i64) -> Option<LairRoll> {
        let v = h(px, py);
        (!v.is_multiple_of(5))
            .then(|| LairRoll { ty: [4, 7, 10, 12][(v % 4) as usize], dungeon_type: ((v >> 3) % 19) as i64 })
    }
    fn free(&self, px: i64, py: i64) -> bool {
        !h(px, py).is_multiple_of(7)
    }
    fn province_at(&self, px: i64, py: i64) -> Option<String> {
        if h(px, py).is_multiple_of(11) {
            Some("Elsewhere".into())
        } else {
            self.province.clone()
        }
    }
}

struct MapStore {
    m: Map<String, Value>,
    ok: bool,
}

impl fv::AnswerStore for MapStore {
    fn get(&mut self, key: &str) -> Option<Value> {
        self.m.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: &Value) -> bool {
        if self.ok {
            self.m.insert(key.into(), value.clone());
        }
        self.ok
    }
    fn sweep(&mut self, scope: &str, keep: &str) {
        self.m.retain(|k, _| !fv::stale_key(k, scope, keep));
    }
}

fn bytes_of(len: usize) -> Vec<u8> {
    match len {
        0 => vec![],
        1 => vec![1],
        300 => (0..300).map(|i| ((i * 37) & 255) as u8).collect(),
        _ => (0..len).map(|i| ((i * 131 + (i >> 8)) & 255) as u8).collect(),
    }
}

#[test]
fn starts_match_js() {
    run("starts", |f, a| {
        Some(Ok(match f {
            "STARTS" => Value::Array(STARTS.iter().map(start_json).collect()),
            "START_QUESTS" => json!(start_quests()),
            "START_PLACE_ROWS" => json!(start_place_rows()),
            "consts" => json!([
                BAY_START_QUEST,
                HAND_START_QUEST,
                MAIN_QUEST_OPENER,
                START_SITE_ID_BASE,
                START_SITE_MIN,
                START_SITE_REACH
            ]),
            "isStartQuestName" => json!(is_start_quest_name(&name_arg(&a[0]))),
            "carriesWrit" => json!(carries_writ(&name_arg(&a[0]))),
            "startByKey" => json!(start_by_key(a[0].as_str()?).map(|s| s.key)),
            "homelandStart" => json!(homeland_start(a[0].as_str()?).key),
            "startSiteId" => json!(start_site_id(start_by_key(a[0].as_str()?)?)),
            "startOfSiteId" => {
                let id = if is_undef(&a[0]) { f64::NAN } else { to_number(Some(&a[0])) };
                json!(start_of_site_id(id).map(|s| s.key))
            }
            "wantMatches" => {
                let w: Vec<&str> = a[0].as_array()?.iter().filter_map(Value::as_str).collect();
                json!(want_matches(&[w[0], w[1]], a[1].as_i64()?, a[2].as_i64()?))
            }
            "lairCellOf" => n(lair_cell_of(a[0].as_i64()?, a[1].as_i64()?).map_or(-1.0, |c| c as f64)),
            "startLairSites" => {
                let s = start_by_key(a[0].as_str()?)?;
                let centre = a[1].as_array().map(|c| (c[0].as_i64().unwrap_or(0), c[1].as_i64().unwrap_or(0)));
                let sites = a[2]
                    .as_object()?
                    .iter()
                    .map(|(k, v)| {
                        (k.parse().unwrap_or(-1), (v["px"].as_i64().unwrap_or(0), v["py"].as_i64().unwrap_or(0)))
                    })
                    .collect();
                let w = FakeWorld { province: s.province.map(String::from), sites };
                let got = start_lair_sites(s, centre, &w, START_SITE_MIN, START_SITE_REACH);
                Value::Array(got.iter().map(|x| json!({"px": x.px, "py": x.py, "want": x.want})).collect())
            }
            "bytesStamp" => json!(fv::bytes_stamp(&bytes_of(a[0].as_u64()? as usize))),
            "textStamp" => {
                let parts: Vec<String> = a.iter().map(name_arg).collect();
                json!(fv::text_stamp(&parts.iter().map(String::as_str).collect::<Vec<_>>()))
            }
            "fnv1a" => json!(fv::fnv1a(a[0].as_str()?.as_bytes(), fv::FNV_START)),
            "firstVisitPin" => {
                let pins: HashMap<String, String> = a[1]
                    .as_object()?
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                    .collect();
                return Some(fv::first_visit_pin(a[0].as_str()?, &pins).map(|p| json!(p)));
            }
            "staleKey" => json!(a[0].as_str().is_some_and(|k| fv::stale_key(
                k,
                a[1].as_str().unwrap_or(""),
                a[2].as_str().unwrap_or("")
            ))),
            "keptAnswer" => {
                let mut m = Map::new();
                m.insert("fv-x:old".into(), json!(1));
                if !a[0].is_null() {
                    m.insert("fv-x:k".into(), a[0].clone());
                }
                let mut store = MapStore { m, ok: a[2].as_bool()? };
                let all = a[3].as_bool()?;
                let built = a[1].clone();
                let (value, cached) =
                    fv::kept_answer(Some(&mut store), "fv-x:k", "fv-x:", || Some(built), |v| all || v.is_number());
                json!({"value": value.unwrap_or(Value::Null), "cached": cached, "store": Value::Object(store.m)})
            }
            _ => return None,
        }))
    });
}
