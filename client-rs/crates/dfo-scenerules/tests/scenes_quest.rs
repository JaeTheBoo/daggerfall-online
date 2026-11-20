//! The quest scene rules against the JS: conformance/fixtures/scenerules/scenes_quest.json.

mod common;

use common::{check, f};
use dfo_scenerules::scenes::quest::*;
use serde_json::{json, Value};

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn peers(v: &Value) -> Vec<PeerFeet> {
    v.as_array()
        .unwrap()
        .iter()
        .filter_map(|p| Some(PeerFeet { id: p["id"].as_str()?.to_string(), feet: p.get("feet").and_then(v3) }))
        .collect()
}

#[test]
fn quest_matches_js() {
    let mut ledger = KeptKillLedger::new(3, 1000.0, 2000.0);
    let sharers = json!({ "Q1": "acc1", "Q2": "acc2", "Q3": "" });
    let acct = json!({ "p1": "acc1", "p2": "acc2", "pz": "acc1" });
    let pfoes = vec![
        PuppetFoe { dead: false, quest: Some(("Q1".into(), "rat".into())), owner: Some("p1".into()) },
        PuppetFoe { dead: true, quest: Some(("Q1".into(), "bat".into())), owner: Some("p1".into()) },
        PuppetFoe { dead: false, quest: Some(("Q1".into(), "cat".into())), owner: Some("pz".into()) },
        PuppetFoe { dead: false, quest: Some(("Q2".into(), "rat".into())), owner: Some("p2".into()) },
        PuppetFoe { dead: false, quest: None, owner: None },
    ];
    check("scenes_quest.json", 300, |name, a| match name {
        "questFoeGender" => json!(quest_foe_gender(f(&a[0]))),
        "entityOccupancy" => {
            let foes: Vec<OccupyFoe> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| OccupyFoe { feet: v3(&r[0]), height: r[1].as_f64(), dead: r[2].as_bool().unwrap() })
                .collect();
            json!(entity_occupancy(&foes, v3(&a[1]), v3(&a[2]).unwrap(), f(&a[3])))
        }
        "partnerStandsQuestFoes" => {
            let sharer_of = |q: &str| sharers.get(q).and_then(Value::as_str).map(str::to_string);
            let account = |id: Option<&str>| id.and_then(|i| acct.get(i)).and_then(Value::as_str).map(str::to_string);
            json!(partner_stands_quest_foes(
                a[0].as_str(),
                a[1].as_str().unwrap(),
                sharer_of,
                |s| s == "acc1",
                &peers(&a[2]),
                account,
                v3(&a[3]),
                &pfoes,
                QUEST_SHARE_RADIUS,
            ))
        }
        "adoptsOrphanQuestFoe" => {
            json!(adopts_orphan_quest_foe(a[0].as_str(), v3(&a[1]), v3(&a[2]), &peers(&a[3]), QUEST_SHARE_RADIUS))
        }
        "questBoxHoldsFoes" => json!(quest_box_holds_foes(
            a[0].as_bool().unwrap(),
            a[1].as_bool().unwrap(),
            a[2].as_bool().unwrap(),
            a[3].as_bool().unwrap()
        )),
        "ledger" => {
            let a = &a[1..];
            match a.len() {
                4 => json!(ledger.said(a[0].as_str(), a[1].as_str(), f(&a[2]), f(&a[3]))),
                1 => ledger.rows(f(&a[0])).map_or(Value::Null, |rows| {
                    Value::Array(rows.into_iter().map(|r| json!({ "q": r.q, "s": r.s, "i": r.i })).collect())
                }),
                _ => {
                    let i = dfo_scenerules::js::number_to_string(f(&a[3]));
                    let (o, q, s) = (a[0].as_str().unwrap(), a[1].as_str().unwrap(), a[2].as_str().unwrap());
                    json!(ledger.credit(o, q, s, &i, f(&a[4])))
                }
            }
        }
        "provinceRow" => {
            let p = &a[0];
            province_row(&ProvincePlace {
                map_id: f(&p["mapId"]),
                name: p["name"].as_str().unwrap().into(),
                px: f(&p["px"]),
                py: f(&p["py"]),
                kind: f(&p["type"]),
                dungeon_type: p.get("dungeonType").map(f),
                has_dungeon: p.get("hasDungeon").and_then(Value::as_bool),
                table_key: p.get("tableKey").map(f),
            })
        }
        "takeWords" => json!(take_words(a[0].as_bool().unwrap(), a[1].as_str(), a[2].as_str().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
