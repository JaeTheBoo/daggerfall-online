//! Holds `dfo_realm::save` to `conformance/realm/save.mjs`: the slot scenarios op by op (every answer and the whole
//! storage after it), the transfer, base64, and the save's JSON rules.
mod common;

use common::{n, run};
use dfo_realm::save::base64::*;
use dfo_realm::save::slots::*;
use dfo_realm::save::transfer::*;
use dfo_realm::save::*;
use serde_json::{json, Map, Value};
use std::cell::RefCell;

fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect()).unwrap_or_default()
}

fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

fn restorable_json(r: &Restorable) -> Value {
    json!({"key": r.key, "info": r.info, "snap": r.snap})
}

fn entries_of(v: &Value) -> Vec<Entry> {
    v.as_array()
        .map(|a| {
            a.iter().map(|e| Entry { name: e["name"].as_str().unwrap_or("").into(), data: bytes(&e["data"]) }).collect()
        })
        .unwrap_or_default()
}

fn op(s: &mut MemStorage, tag: &str, step: &[Value]) -> Value {
    let a = &step[1..];
    let u = |k: &Value| k.as_u64().unwrap_or(u64::MAX);
    match step[0].as_str().unwrap_or("") {
        "set" => {
            let (k, v) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
            match s.items.iter_mut().find(|(x, _)| x == k) {
                Some(e) => e.1 = v.into(),
                None => s.items.push((k.into(), v.into())),
            }
            Value::Null
        }
        "quota" => {
            s.quota = a[0].as_u64().map(|q| q as usize);
            Value::Null
        }
        "enumerate" => {
            let e = enumerate_saves(s, tag);
            json!({
                "info": e.info.iter().map(|(k, i)| json!([k, i])).collect::<Vec<_>>(),
                "characterSaves": e.character_saves.iter().map(|(n, k)| json!([n, k])).collect::<Vec<_>>(),
            })
        }
        "migrate" => json!(migrate_legacy_quicksave(s, tag)),
        "firstFree" => json!(first_free_key(s)),
        "infoOf" => save_info_of(u(&a[0]), s).unwrap_or(Value::Null),
        "keysOf" => json!(save_keys_of_character(a[0].as_str().unwrap_or(""), s, tag)),
        "names" => json!(character_names(s, tag)),
        "find" => json!(find_save(&a[0], &a[1], s, opt_str(&a[2]), tag)),
        "recent" => json!(find_most_recent_save(s, tag)),
        "save" => {
            let r = save_slot(s, &a[0], &a[1], &a[2], opt_str(&a[3]), a[4].as_f64().unwrap_or(0.0), tag);
            json!({"ok": r.ok, "key": r.key})
        }
        "load" => load_slot(u(&a[0]), s).unwrap_or(Value::Null),
        "restorable" => restorable_slot(u(&a[0]), s).unwrap_or(Value::Null),
        "restorables" => Value::Array(restorable_saves(s, tag).iter().map(restorable_json).collect()),
        "firstNamed" => {
            let want = a[0].clone();
            first_restorable(s, tag, &|r| r.info.get("characterName") == Some(&want))
                .map_or(Value::Null, |r| restorable_json(&r))
        }
        "mostRecent" => most_recent_restorable(s, tag).map_or(Value::Null, |(k, sn)| json!({"key": k, "snap": sn})),
        "shot" => json!(screenshot_of(u(&a[0]), s)),
        "del" => json!(delete_save(u(&a[0]), s)),
        "rename" => json!(rename_save(u(&a[0]), &a[1], s)),
        "hasQuick" => json!(has_quick_save(&a[0], s, opt_str(&a[1]), tag)),
        "quickLoad" => quick_load_slot(&a[0], s, opt_str(&a[1]), tag).unwrap_or(Value::Null),
        "exitNames" => json!(exit_autosave_names(&a[0], a[1].as_bool().unwrap_or(false), s, tag)),
        "slotsOf" => Value::Array(
            slots_of(s).iter().map(|x| json!({"key": x.key, "data": x.data, "info": x.info, "shot": x.shot})).collect(),
        ),
        "exportEntries" => {
            Value::Array(export_entries(s).iter().map(|e| json!({"name": e.name, "data": e.data})).collect())
        }
        "exportZip" => export_saves_zip(s).map_or(Value::Null, |z| json!(z)),
        "importFrom" => {
            let r = import_slots(&collect_slots(&entries_of(&a[0])), s);
            json!({"imported": r.imported, "skipped": r.skipped, "failed": r.failed})
        }
        other => panic!("unknown op {other}"),
    }
}

fn dict_of(v: &Value) -> FactionDict {
    v.as_array()
        .map(|a| {
            a.iter().map(|e| (e[0].as_i64().unwrap_or(0), e[1].as_object().cloned().unwrap_or_default())).collect()
        })
        .unwrap_or_default()
}

fn dict_json(d: &FactionDict) -> Value {
    Value::Array(d.iter().map(|(k, v)| json!([k, v])).collect())
}

#[test]
fn save_matches_js() {
    let tag = RefCell::new(String::new());
    run("save", |f, a| {
        Some(Ok(match f {
            "BUILD_TAG" => {
                // the build's tag as the JS saw it: every scenario writes it
                let cases = common::load("save");
                *tag.borrow_mut() = cases.iter().find(|c| c.func == "BUILD_TAG")?.out.clone().ok()?.as_str()?.into();
                json!(tag.borrow().clone())
            }
            "consts" => json!([
                SAVE_VERSION,
                QUICKSAVE_KEY,
                QUICK_SAVE_NAME,
                SCREENSHOT_W,
                SCREENSHOT_H,
                FACTION_RELATION_COLUMNS
            ]),
            "scenario" => {
                let mut s = MemStorage::default();
                let t = tag.borrow().clone();
                let mut out = Vec::new();
                for step in a[1].as_array()? {
                    let r = op(&mut s, &t, step.as_array()?);
                    let store: Vec<Value> = s.items.iter().map(|(k, v)| json!([k, v])).collect();
                    out.push(json!({"r": {"ok": r}, "store": store}));
                }
                Value::Array(out)
            }
            "slotPathOf" => slot_path_of(a[0].as_str()?).map_or(Value::Null, |(n, f)| json!({"n": n, "file": f})),
            "base64" => {
                let b = bytes(&a[0]);
                let s = bytes_to_base64(&b);
                json!([s, base64_to_bytes(&s)])
            }
            "crc32" => json!(crc32(&bytes(&a[0]))),
            "base64ToBytes" => json!(base64_to_bytes(a[0].as_str()?)),
            "shotToFile" => {
                shot_to_file(a[0].as_str()).map_or(Value::Null, |e| json!({"name": e.name, "data": e.data}))
            }
            "fileToShot" => json!(file_to_shot(a[0].as_str()?, a[1].as_str()?.as_bytes())),
            "newSkillsRecentlyRaised" => json!(new_skills_recently_raised()),
            "copyEffectEntry" => copy_effect_entry(&a[0]),
            "bagTakesSaved" => Value::Object(bag_takes_saved(&a[0])),
            "snapshotFactionRep" => {
                let s = snapshot_faction_rep(&dict_of(&a[0]));
                Value::Object(s)
            }
            "restoreFactionRep" => {
                let mut d = dict_of(&a[0]);
                let ok = restore_faction_rep(&mut d, &a[1]);
                json!({"ok": ok, "dict": dict_json(&d)})
            }
            "resolvePendingSpells" => {
                let mut e = a[0].clone();
                let book = |s: &Value| match s.as_i64() {
                    Some(3) => Some(json!({"index": 3, "name": "Fire"})),
                    Some(7) => Some(json!({"index": 7, "name": "Ice"})),
                    _ => None,
                };
                let got = resolve_pending_spells(&mut e, &book);
                json!({"n": got, "e": e})
            }
            "clampMarkersAheadOf" => {
                let mut e = a[0].clone();
                let got = clamp_markers_ahead_of(&mut e, common::f(&a[1]));
                json!({"n": got, "e": e})
            }
            "dungeonStartDoorFor" => {
                let doors = a[0].as_array()?.clone();
                match dungeon_start_door_for(&doors, Some(&a[1]), a[2].as_str()) {
                    None => Value::Null,
                    Some(StartDoor::Site) => json!("site"),
                    Some(StartDoor::Door(i)) => json!(i),
                }
            }
            "dungeonPixelFor" => {
                let locs = vec![
                    json!({"hasDungeon": true, "dungeon": {"recordElement": {"header": {"locationId": 7}}}, "mapTableData": {"x": 3, "y": 4}}),
                    json!({"hasDungeon": false, "dungeon": {"recordElement": {"header": {"locationId": 8}}}, "mapTableData": {"x": 1, "y": 1}}),
                    json!({"hasDungeon": true, "dungeon": {"recordElement": {"header": {"locationId": 9}}}, "mapTableData": {"x": -1, "y": 2}}),
                    json!({"hasDungeon": true, "dungeon": {"recordElement": {"header": {"locationId": 12}}}, "mapTableData": {"x": 1400, "y": 900}}),
                ];
                let to_pixel = |t: &Value| {
                    let (x, y) = (t["x"].as_f64()?, t["y"].as_f64()?);
                    (x >= 0.0).then_some((x * 2.0, y * 2.0 + 0.5))
                };
                dungeon_pixel_for(a[0].as_str(), &locs, &to_pixel)
                    .map_or(Value::Null, |(x, y)| json!({"x": n(x), "y": n(y)}))
            }
            "savedItemLists" | "savedItemListsOwn" | "stashedItemLists" => {
                let own = json!({"items": [{"n": 100}], "otherItems": [{"n": 101}]});
                let own_ref = (f == "savedItemListsOwn").then_some(&own);
                let lists =
                    if f == "stashedItemLists" { stashed_item_lists(&a[0]) } else { saved_item_lists(&a[0], own_ref) };
                Value::Array(
                    lists
                        .iter()
                        .map(|l| Value::Array(items_at(&a[0], own_ref, l).into_iter().cloned().collect()))
                        .collect(),
                )
            }
            "removeAllOrphanedItems" => {
                let mut e = a[0].clone();
                let get_quest = |u: &Value| match u.as_i64() {
                    Some(1) => Some(json!({"questTombstoned": false})),
                    Some(2) => Some(json!({"questTombstoned": true})),
                    _ => None,
                };
                let template = |t: &Value| (t.as_i64() == Some(0)).then(|| "Ruby".to_string());
                let mut off = Vec::new();
                let got =
                    remove_all_orphaned_items(&mut e, &get_quest, &template, &mut |s: &Value| off.push(s.clone()));
                assert_eq!(off, vec![json!("RightHand"), json!("Head")], "the equipped orphans are taken off the doll");
                let mut m = Map::new();
                m.insert("n".into(), json!(got));
                m.insert("e".into(), e);
                Value::Object(m)
            }
            _ => return None,
        }))
    });
}
