//! The Aurum coffer against the JS: conformance/fixtures/scenerules/scenes_aurum.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::js::{round, value_to_string};
use dfo_scenerules::scenes::top::aurum_cache_host::*;
use serde_json::{json, Value};

/// The fixture's fake collider, as the .mjs writes it.
struct Fake;
impl AurumCollider for Fake {
    fn other_boxes(&mut self) -> Vec<Aabb> {
        vec![Aabb { min: [1.0, 0.0, 1.0], max: [1.5, 1.0, 1.5] }]
    }
    fn raycast_hit(&mut self, from: [f64; 3], _dir: [f64; 3], _max: f64) -> Option<(String, f64)> {
        if from[0] > 6.0 {
            return Some(("door".into(), 0.5));
        }
        if from[2] < -6.0 {
            return None;
        }
        Some(("dungeon".into(), 0.5 + if round(from[0]) % 2.0 == 0.0 { 0.0 } else { 0.1 }))
    }
    fn raycast_mesh(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
        if dir[1] == -1.0 {
            let fy = if round(from[0] * 2.0 + from[2]) % 3.0 == 0.0 { 0.2 } else { 0.0 };
            let d = from[1] - fy;
            return if d <= max { d } else { f64::INFINITY };
        }
        if dir[1] == 1.0 {
            return if from[0] > 4.0 && from[0] < 5.0 { 0.3 } else { f64::INFINITY };
        }
        let h = round(from[0] * 5.0 + from[2] * 3.0 + dir[0] * 7.0 + dir[2] * 11.0).abs() % 7.0;
        if h == 0.0 {
            max / 2.0
        } else {
            f64::INFINITY
        }
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn piles_of(v: &Value) -> Vec<AurumPile> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| AurumPile {
            pos: v3(&p["pos"]),
            law_half: [f(&p["lawHalf"][0]), f(&p["lawHalf"][1])],
            is_fixed: p["isFixed"] == json!(true),
        })
        .collect()
}

fn stand(s: &Value, piles: &Value, refusals: &Value, spot: &Value) -> Value {
    let mut note: Option<String> = s["note"].as_str().map(str::to_string);
    let refusal = |e: Option<&str>| refusals[e.unwrap_or("null")].as_str().unwrap_or("").to_string();
    let loc = json!({ "mapTableData": { "mapId": 123456 }, "hasDungeon": true });
    let id = aurum_cache_place_of(Some(&loc), false).unwrap();
    let kept = kept_ids(note.as_deref(), "acct1", 2900.0);
    let ps = piles_of(piles);
    let foot = aurum_cache_foot(&ps, (f(&spot["pile"]), f(&spot["bearing"])), &mut Fake).unwrap();
    let pos: Vec<[f64; 3]> = ps.iter().map(|p| p.pos).collect();
    let mut coffer = AurumCoffer::new(id, foot, &kept, aurum_coffer_yaw(&pos, foot));
    let mut says: Vec<String> = coffer.stood_line().into_iter().collect();
    let (mut late, mut chimes) = (Vec::<String>::new(), 0);
    let mut answers = s["answers"].as_array().unwrap().iter();
    let mut pending = false;
    let mut out = Vec::new();
    let state = |ret: Value,
                 c: &AurumCoffer,
                 says: &mut Vec<String>,
                 late: &mut Vec<String>,
                 chimes: &mut i32,
                 note: &Option<String>| {
        let v = json!({ "ret": ret, "says": std::mem::take(says), "late": std::mem::take(late), "chimes": *chimes,
            "note": note, "open": c.open, "title": c.title(AURUM_CACHE_KEY), "targets": i32::from(c.targeted()) });
        *chimes = 0;
        v
    };
    let first = json!({ "id": coffer.id, "foot": coffer.foot.map(num), "yaw": num(coffer.yaw) });
    out.push(state(first, &coffer, &mut says, &mut late, &mut chimes, &note));
    for op in s["ops"].as_array().unwrap() {
        let ret = match op[0].as_str().unwrap() {
            "press" => match coffer.press(op[1].as_str().unwrap()) {
                AurumPress::NotMine => json!(false),
                AurumPress::Say(l) => {
                    says.push(l);
                    json!(true)
                }
                AurumPress::Waiting => json!(true),
                AurumPress::Ask => {
                    pending = true;
                    json!(true)
                }
            },
            "teardown" => {
                coffer.teardown();
                Value::Null
            }
            _ => {
                if std::mem::take(&mut pending) {
                    let r = answers.next().cloned().unwrap_or(Value::Null);
                    let a = coffer.answer(&r, &refusal);
                    if a.keep {
                        note = Some(keep_id(note.as_deref(), "acct1", &coffer.id, 2900.0));
                    }
                    late.extend(a.late_say);
                    if a.chime {
                        chimes += 1;
                    }
                    says.extend(a.say);
                }
                Value::Null
            }
        };
        out.push(state(ret, &coffer, &mut says, &mut late, &mut chimes, &note));
    }
    Value::Array(out)
}

#[test]
fn scenes_aurum_matches_js() {
    check("scenes_aurum.json", 60, |name, a| match name {
        "aurumCachePlaceOf" => json!(aurum_cache_place_of(Some(&a[0]).filter(|v| !v.is_null()), a[1] == json!(true))),
        "aurumCacheFoot" => {
            let spot = (f(&a[1]["pile"]), f(&a[1]["bearing"]));
            json!(aurum_cache_foot(&piles_of(&a[0]), spot, &mut Fake).map(|p| p.map(num)))
        }
        "aurumCofferYaw" => {
            let pos: Vec<[f64; 3]> = piles_of(&a[0]).iter().map(|p| p.pos).collect();
            num(aurum_coffer_yaw(&pos, v3(&a[1])))
        }
        "aurumStand" => stand(&a[0], &a[1], &a[2], &a[3]),
        _ => panic!("no case {name} {}", value_to_string(&a[0])),
    });
}
