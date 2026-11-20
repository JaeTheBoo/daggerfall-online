//! The nr group's small rules against the JS: conformance/fixtures/sysb/nr_small.json.

mod common;

use common::{check, f, num};
use dfo_items::Item;
use dfo_sysb::nr::own_powers::{served_record, Who};
use dfo_sysb::nr::pack_refusals::{refused_line, unsold_line};
use dfo_sysb::nr::page_query::{page_has, page_param};
use dfo_sysb::nr::pocket_home::{pocket_answer, pocket_level};
use dfo_sysb::nr::portal_book::{self as book, Keep, SpotPlace};
use dfo_sysb::nr::portal_stone::{self as stone, Gate, Holds};
use dfo_sysb::nr::power_blows::{power_blow, set_tier_blow, PowerNumbers, TierNumbers};
use dfo_sysb::nr::practice_door::{lessons_saved, practice_saved, OnlineRoom, PracticeDoor};
use dfo_sysb::nr::realm_copy_mark::{realm_copy_ids, SlotCard};
use dfo_sysb::nr::renown_loot::renown_loot_quarters;
use dfo_sysb::nr::road_encounters::{road_company, trivial_on_road, wanderer_count};
use serde_json::{json, Map, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|x| Item::from_value(x).unwrap()).collect()
}
fn items_json(v: &[Item]) -> Value {
    Value::Array(v.iter().map(|i| Value::Object(i.0.clone())).collect())
}
fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn s(o: Option<&str>) -> Value {
    o.map_or(Value::Null, Value::from)
}

#[test]
fn nr_small_matches_js() {
    check("nr_small.json", 4000, |name, a| match name {
        "trivialOnRoad" => trivial_on_road(f(&a[0]), f(&a[1])).into(),
        "roadCompany" => num(road_company(f(&a[0]), f(&a[1]), f(&a[2]))),
        "wandererCount" => num(wanderer_count(f(&a[0]), f(&a[1]), f(&a[2]))),
        "renownLootQuarters" => {
            num(renown_loot_quarters(a[0].as_bool().unwrap(), if a[1].is_null() { f64::NAN } else { f(&a[1]) }))
        }
        "setTierBlow" => {
            let v = TierNumbers { more: f(&a[1]["more"]), stack: f(&a[1]["stack"]), armed: f(&a[1]["armed"]) };
            set_tier_blow(a[0].as_str().unwrap(), v).map_or(Value::Null, num)
        }
        "powerBlow" => {
            let p = PowerNumbers { pct: f(&a[1]["pct"]), max: f(&a[1]["max"]), beast: f(&a[1]["beast"]) };
            power_blow(a[0].as_str().unwrap(), p).map_or(Value::Null, |(x, m)| json!([x, m]))
        }
        "readPortalSpot" => book::read_portal_spot(&a[0]).unwrap_or(Value::Null),
        "readPortalBook" => Value::Array(book::read_portal_book(&a[0])),
        "portalSpotLabel" => book::portal_spot_label(&a[0]).into(),
        "keepPortalSpot" => match book::keep_portal_spot(&a[0], &a[1]) {
            Keep::Kept { book, again } => json!({ "book": book, "again": again }),
            Keep::Refused(r) => json!({ "refused": r }),
        },
        "forgetPortalSpot" => Value::Array(book::forget_portal_spot(&a[0], f(&a[1]))),
        "portalSpotOf" => {
            let o = &a[0];
            let p = SpotPlace {
                home: o.get("home").cloned(),
                deed: o.get("deed").and_then(Value::as_bool).unwrap_or(false),
                map_id: f(&o["mapId"]),
                building_key: f(&o["buildingKey"]),
                town: o["town"].clone(),
                pixel: o["pixel"].clone(),
                at: o["at"].clone(),
                yaw: o["yaw"].clone(),
            };
            book::portal_spot_of(&p).unwrap_or(Value::Null)
        }
        "portalBookLines" => json!(book::portal_book_lines()),
        "portalBookStones" => book::text::stones(f(&a[0])).into(),
        "portalBookFull" => book::text::full().into(),
        "portalHold" => {
            let b = |k: &str| a[0][k].as_bool().unwrap();
            let h = Holds {
                dead: b("dead"),
                busy: b("busy"),
                duel: b("duel"),
                siege: b("siege"),
                enemies: b("enemies"),
                journey: b("journey"),
            };
            s(stone::portal_hold(h))
        }
        "shards" => {
            let it = items(&a[0]);
            let onto = it
                .iter()
                .find(|i| i.template_index() == Some(572.0) && !i.is_true("locked"))
                .map(|i| i.num("stackCount").unwrap_or(1.0));
            let held = stone::shards_held(&it);
            json!([
                num(stone::shards_kept(&it)),
                num(stone::portal_stone_room(onto)),
                num(stone::portal_stone_max(held, onto)),
                onto.map_or(Value::Null, num)
            ])
        }
        "portalStoneRefusal" => {
            let it = items(&a[0]);
            s(stone::portal_stone_refusal(stone::shards_held(&it), opt(&a[1]), f(&a[2])))
        }
        "portalStoneRefusalText" => stone::portal_stone_refusal_text(&items(&a[0]), a[1].as_str().unwrap()).into(),
        "spendShards" => {
            let mut it = items(&a[0]);
            let ok = stone::spend_shards(&mut it, f(&a[1]));
            json!([ok, items_json(&it)])
        }
        "portalAsk" => stone::text::ask(f(&a[0]), f(&a[1])).into(),
        "portalBought" => stone::text::bought(f(&a[0])).into(),
        "portalFull" => stone::text::full(f(&a[0])).into(),
        "portalShards" => stone::text::shards(f(&a[0]), f(&a[1])).into(),
        "portalTexts" => {
            let mut v =
                vec![stone::text::row(), stone::text::EVENT.into(), stone::text::gone(), stone::text::opened("Vivec")];
            v.push(stone::text::gift(10.0));
            v.extend(stone::portal_stone_lines());
            for h in ["busy", "duel", "siege", "enemies", "journey"] {
                v.push(stone::portal_hold_text(h).unwrap().into());
            }
            json!(v)
        }
        "spendPortalStone" => {
            let mut it = items(&a[0]);
            let ok = stone::spend_portal_stone(&mut it, a[1].as_u64().unwrap() as usize);
            json!([ok, items_json(&it)])
        }
        "portalPlace" => {
            let (g, w) = (opt(&a[2]), opt(&a[3]));
            let gp = move |_: [f64; 3], _: [f64; 3], _: f64| g;
            let wp = move |_: [f64; 3], _: [f64; 3], _: f64| w;
            let ground: Option<stone::Probe> = if a[2].is_null() { None } else { Some(&gp) };
            let wall: Option<stone::Probe> = if a[3].is_null() { None } else { Some(&wp) };
            match stone::portal_place(p3(&a[0]), f(&a[1]), ground, wall) {
                Ok(at) => json!({ "at": [num(at[0]), num(at[1]), num(at[2])] }),
                Err(r) => json!({ "refused": r }),
            }
        }
        "insidePortal" => stone::inside_portal(p3(&a[0]), p3(&a[1])).into(),
        "portalStepIn" => {
            let (inside, entered) = stone::portal_step_in(a[0].as_bool(), p3(&a[1]), p3(&a[2]));
            json!({ "inside": inside, "entered": entered })
        }
        "portalWire" => {
            let g = &a[0];
            let px = &g["dest"]["pixel"];
            let gate = Gate {
                id: g["id"].as_str().unwrap().into(),
                native: p3(&g["native"]),
                pixel: [f(&px["x"]), f(&px["y"])],
                at: g["dest"].get("at").map(p3),
                until: f(&g["until"]),
            };
            stone::portal_wire(&gate, f(&a[1]))
        }
        "validPortalRecord" => stone::valid_portal_record(&a[0]).unwrap_or(Value::Null),
        "refusedLine" | "unsoldLine" => {
            let list = a[0].as_array().unwrap();
            let names = a[1].as_array().unwrap();
            let long = |it: &Value| {
                list.iter()
                    .position(|r| r.get("it").is_some_and(|x| std::ptr::eq(x, it)))
                    .and_then(|i| names[i].as_str().map(String::from))
            };
            if name == "refusedLine" {
                refused_line(list, &long).into()
            } else {
                unsold_line(list, &long).into()
            }
        }
        "realmCopyIds" => {
            let cards: Vec<SlotCard> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| SlotCard {
                    character_id: c["characterId"].as_str().map(String::from),
                    save_name: c["saveName"].as_str().unwrap().into(),
                    realm_copy: c["realmCopy"].as_bool().unwrap(),
                })
                .collect();
            json!(realm_copy_ids(&cards))
        }
        "pageQuery" => {
            let (n, q) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            json!([page_param(n, q), page_has(n, q)])
        }
        "pocket" => {
            let lv = if a[1].as_bool().unwrap() { pocket_level(Some(&a[0])) } else { pocket_level(None) };
            let out = pocket_answer(&a[2]).map_or(Value::Null, |(ok, g)| {
                let mut m = Map::new();
                m.insert("ok".into(), ok.into());
                if !g.is_null() {
                    m.insert("g".into(), g);
                }
                Value::Object(m)
            });
            json!([lv.map_or(Value::Null, num), out])
        }
        "practiceCounts" => {
            let d = PracticeDoor {
                homed: a[0].as_bool().unwrap(),
                served: a[1].as_bool().unwrap(),
                free: a[2].as_bool().unwrap(),
                skills_all_held: false,
            };
            json!([d.served_counts(f(&a[3])), d.server_counts(f(&a[3]))])
        }
        "notePractice" => {
            let d = PracticeDoor { homed: a[0].as_bool().unwrap(), ..Default::default() };
            let mut p = a[1].clone();
            d.note_practice(&mut p, f(&a[2]), f(&a[3]));
            p
        }
        "practiceRoom" => {
            let d = PracticeDoor { homed: a[0].as_bool().unwrap(), ..Default::default() };
            let room = (!a[1].is_null()).then(|| OnlineRoom {
                status: a[1]["status"].as_str().unwrap_or("").into(),
                room: a[1]["room"].as_str().unwrap_or("").into(),
                layer: a[1].get("layer").map_or(f64::NAN, f),
            });
            match d.practice_room(room.as_ref(), &dfo_net::rooms::streams_foes) {
                None => json!({}),
                Some((wr, Some(ly))) => json!({ "wr": wr, "ly": ly }),
                Some((wr, None)) => json!({ "wr": wr }),
            }
        }
        "practiceSaved" => Value::Object(practice_saved(&a[0])),
        "lessonsSaved" => json!(lessons_saved(&a[0])),
        "servedRecord" => {
            let w = Who {
                is_player: a[0]["isPlayer"] == json!(true),
                peer: false,
                served_player: a[0].get("servedPlayer") == Some(&json!(true)),
            };
            served_record(w).into()
        }
        _ => panic!("unknown case {name}"),
    });
}
