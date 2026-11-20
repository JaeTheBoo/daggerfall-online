//! The windows' rules of src/ui/[i-z]*.js against the JS: conformance/fixtures/scenerules/ui_top_iz.json.

mod common;

use common::{check, f, num};
use dfo_realm::iliac::cards::card_by_id;
use dfo_scenerules::ui::top::pack_pages as pp;
use dfo_scenerules::ui::top::store_bulk as sb;
use dfo_scenerules::ui::top::store_filter as sf;
use dfo_scenerules::ui::top::work_sift as ws;
use dfo_scenerules::ui::top::work_tab as wt;
use dfo_scenerules::ui::top::{
    lode_map_mark as lm, node_marks as nm, profile_badge as pb, screenshot as ss, stores_walled as sw,
};

fn points_json(p: Option<Vec<nm::CompassPoint>>) -> Value {
    p.map_or(Value::Null, |p| {
        json!(p
            .iter()
            .map(|x| json!({ "xz": [num(x.xz[0]), num(x.xz[1])], "mark": x.mark, "a": num(x.a) }))
            .collect::<Vec<_>>())
    })
}

fn points_of(v: &Value) -> Option<Vec<nm::CompassPoint>> {
    v.as_array().map(|a| {
        a.iter()
            .map(|x| nm::CompassPoint {
                xz: [f(&x["xz"][0]), f(&x["xz"][1])],
                mark: x["mark"].as_str().unwrap().into(),
                a: f(&x["a"]),
            })
            .collect()
    })
}

fn xyz(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn entries(v: &Value) -> Vec<ws::WorkEntry> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| ws::WorkEntry {
            kind: e["kind"].as_str().unwrap().into(),
            open: e["open"].as_bool().unwrap(),
            fill: e["fill"].as_bool().unwrap(),
            pay: f(&e["pay"]),
            ends: f(&e["ends"]),
            name: e["name"].as_str().unwrap().into(),
            words: e["words"].as_str().unwrap().into(),
        })
        .collect()
}

fn sift_of(o: &Value) -> ws::WorkSift {
    ws::WorkSift {
        kind: o["kind"].as_str().unwrap().into(),
        find: o["find"].as_str().unwrap().into(),
        fill: o["fill"].as_bool().unwrap(),
        sort: o["sort"].as_str().unwrap().into(),
        shown: f(&o["shown"]),
    }
}

fn menu_json(rows: Vec<sf::MenuRow>) -> Value {
    json!(rows.into_iter().map(|r| json!({ "id": r.id, "label": r.label, "count": r.count })).collect::<Vec<_>>())
}
use dfo_scenerules::ui::top::iliac_table_hud as il;
use dfo_scenerules::ui::top::profile_window as pw;
use dfo_scenerules::ui::top::save_tile as st;
use serde_json::{json, Value};

fn rows_json(rows: &[pw::GearRow]) -> Value {
    json!(rows.iter().map(|r| json!({ "slot": r.slot, "name": r.name, "part": r.part })).collect::<Vec<_>>())
}

fn rows_of(v: &Value) -> Vec<pw::GearRow> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let part = pw::GEAR_PARTS.iter().map(|p| p.0).find(|p| Some(*p) == r["part"].as_str()).unwrap();
            pw::GearRow { slot: r["slot"].as_str().unwrap().into(), name: r["name"].as_str().unwrap().into(), part }
        })
        .collect()
}

#[test]
fn ui_top_iz_matches_js() {
    let mut work: Vec<ws::WorkEntry> = Vec::new();
    let mut goods = (Value::Null, Value::Null);
    check("ui_top_iz.json", 80, |name, a| {
        match name {
        "goodsList" => {
            goods = (a[0].clone(), a[1].clone());
            Value::Null
        }
        "workList" => {
            work = entries(&a[0]);
            Value::Null
        }
        "gearRows" => {
            let items: Vec<Value> = a[0].get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let names = a[1].as_array().unwrap();
            rows_json(&pw::gear_rows(&a[0], |it| {
                let i = items.iter().position(|x| x == it).unwrap();
                names[i].as_str().unwrap().to_string()
            }))
        }
        "gearGroups" => json!(pw::gear_groups(&rows_of(&a[0]))
            .into_iter()
            .map(|(head, rows)| json!({ "head": head, "rows": rows.iter().map(|r| json!({ "slot": r.slot, "names": r.names })).collect::<Vec<_>>() }))
            .collect::<Vec<_>>()),
        "gearPartOf" => json!(pw::gear_part_of(f(&a[0]) as i64, &a[1])),
        "profileNote" => json!(pw::profile_note(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "profileDuelLine" => json!(pw::profile_duel_line(&a[0])),
        "profileRecordLines" => {
            Value::Object(pw::RECORD_LINES.iter().map(|k| (k.to_string(), json!(pw::profile_record_line(k, &a[0])))).collect())
        }
        // no view: the JS hands back its null; Rust has no view to change
        "profileRenown" if a[0].is_null() => Value::Null,
        "profileRenown" => json!(pw::profile_renown(a[0].get("level").and_then(Value::as_str), f(&a[1]))
            .map(|(l, t)| json!([l, t]))),
        "newerBackup" => json!(st::newer_backup(&a[0], &a[1])),
        "agoText" => json!(st::ago_text(f(&a[0]), f(&a[1]))),
        "cloudStateOf" => {
            let o = &a[0];
            st::cloud_state_of(&st::CloudAsk {
                signed_in: o["signedIn"].as_bool().unwrap(),
                character_id: o["characterId"].clone(),
                card: o["card"].clone(),
                busy: o["busy"].as_bool().unwrap(),
                error: o["error"].clone(),
                now_s: f(&o["nowS"]),
                local: o["local"].as_bool().unwrap(),
                local_time: o["localTime"].clone(),
            })
        }
        "tileLine" => json!(st::tile_line(&a[0])),
        "tileWhen" => json!(st::tile_when(&a[0])),
        "saveFromCard" => {
            let date = a[1].as_array().map(|d| (f(&d[0]), f(&d[1])));
            st::save_from_card(&a[0], date, a[2].as_str().map(String::from))
        }
        "viewCostOf" => num(il::view_cost_of(&a[0], card_by_id(a[1].as_str().unwrap()).unwrap(), f(&a[2]) as usize)),
        "stagedSpend" => num(il::staged_spend(&a[0], a[1].as_array().unwrap())),
        "stagedRefusal" => json!(il::staged_refusal(&a[0], &a[1])),
        "iliacFace" => il::iliac_face(&a[0]),
        "resultLine" => json!(il::result_line(&a[0], a[1].as_str().unwrap())),
        "iliacOutcome" => json!(il::iliac_outcome(&a[0], a[1].as_str().unwrap())),
        "holdingLead" => json!(il::holding_lead(&a[0], f(&a[1]) as usize)),
        "boardLines" => json!(il::board_lines(&a[0])),
        "prizeLine" => json!(il::prize_line(&a[0], a[1].as_str().unwrap())),
        "pageOf" => json!(pp::page_of(&a[0])),
        "isIngredientTemplate" => json!(pp::is_ingredient_template(a[0].as_f64())),
        "storeQuery" => json!(sf::store_query(a[0].as_str().unwrap())),
        "filterStore" | "storeFilterOptions" | "storeRarityOptions" | "storeMaterialOptions" => {
            let items = goods.0.as_array().unwrap();
            let rows = goods.1.as_array().unwrap();
            let at = |it: &Value, k: usize| &rows[items.iter().position(|x| x == it).unwrap()][k];
            let is_material = |it: &Value| at(it, 0).as_bool().unwrap();
            let says_material = |it: &Value| at(it, 1).as_bool().unwrap();
            let name_of = |it: &Value| at(it, 2).as_str().unwrap().to_string();
            let tests = sf::StoreTests { is_material: &is_material, says_material: &says_material, name_of: &name_of };
            match name {
                "filterStore" => {
                    let o = &a[0];
                    let s = |k: &str| o[k].as_str().unwrap().to_string();
                    let filt = sf::StoreFilter { cat: s("cat"), rarity: s("rarity"), material: s("material"), query: s("query") };
                    json!(sf::filter_store(items, &filt, &tests)
                        .into_iter()
                        .map(|it| items.iter().position(|x| std::ptr::eq(x, it)).unwrap())
                        .collect::<Vec<_>>())
                }
                "storeFilterOptions" => menu_json(sf::store_filter_options(items, a[0].as_str().unwrap(), &tests)),
                "storeRarityOptions" => menu_json(sf::store_rarity_options(items, a[0].as_str().unwrap())),
                _ => menu_json(sf::store_material_options(items, a[0].as_str().unwrap(), &tests)),
            }
        }
        "siftWork" => {
            let (rows, matched) = ws::sift_work(&work, &sift_of(&a[0]));
            let idx: Vec<usize> = rows.iter().map(|r| work.iter().position(|e| std::ptr::eq(e, *r)).unwrap()).collect();
            json!({ "rows": idx, "matched": matched })
        }
        "kindCounts" => json!(ws::kind_counts(&work, &sift_of(&a[0]))),
        "kindWord" => json!(ws::kind_word(a[0].as_str().unwrap())),
        "sortWord" => json!(ws::sort_word(a[0].as_str().unwrap())),
        "wordsOf" => json!(ws::words_of(&a[0].as_array().unwrap().iter().map(Value::as_str).collect::<Vec<_>>())),
        "seatWritPlace" => {
            json!(wt::seat_writ_place(a[0].as_str().unwrap(), a[1].as_bool().unwrap(), a[2].as_bool().unwrap()))
        }
        "writLeftText" => json!(wt::writ_left_text(f(&a[0]), f(&a[1]))),
        "nodeMarkAlpha" => num(nm::node_mark_alpha(f(&a[0]), f(&a[1]))),
        "nodeCompassPoints" => {
            let marks: Vec<nm::NodeMark> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| nm::NodeMark {
                    at: xyz(&m["at"]),
                    profession: m["profession"].as_str().unwrap().into(),
                    d: f(&m["d"]),
                    reach: f(&m["reach"]),
                })
                .collect();
            let animals: Vec<[f64; 2]> = a[1].as_array().unwrap().iter().map(|v| [f(&v[0]), f(&v[1])]).collect();
            points_json(nm::node_compass_points(&marks, &animals))
        }
        "withFireMarks" => {
            let fires: Vec<[f64; 3]> = a[1].as_array().unwrap().iter().map(xyz).collect();
            let feet = (!a[2].is_null()).then(|| xyz(&a[2]));
            points_json(nm::with_fire_marks(points_of(&a[0]), &fires, feet, nm::FIRE_MARK_REACH))
        }
        "lodeMapMarks" => {
            let ore = |m: &Value| format!("Ore{}", dfo_scenerules::js::template_string(Some(m).filter(|v| !v.is_null())));
            let clk = |s: f64| format!("at {}", dfo_scenerules::js::number_to_string(s));
            let clock: Option<&dyn Fn(f64) -> String> = if a[2].as_bool().unwrap() { Some(&clk) } else { None };
            let rings = lm::lode_map_marks(a[0].as_array().unwrap(), f(&a[1]), &ore, clock);
            json!(rings.iter().map(|r| json!({ "cx": num(r.cx), "cy": num(r.cy), "r": num(r.r), "label": r.label })).collect::<Vec<_>>())
        }
        "walledText" => json!(sw::walled_text(a[0].as_array().unwrap(), a[1].as_str().unwrap(), &|k: &str| k.to_uppercase())),
        "walledUnits" => num(sw::walled_units(&a[0], a[1].as_str().unwrap())),
        "keptLine" => json!(ss::kept_line(a[0].as_str(), a[1].as_bool().unwrap())),
        "screenshotName" => json!(ss::screenshot_name(
            f(&a[0]) as i64,
            f(&a[1]) as u32,
            f(&a[2]) as u32,
            f(&a[3]) as u32,
            f(&a[4]) as u32,
            f(&a[5]) as u32
        )),
        "characterLine" => json!(pb::character_line(&a[0])),
        "bulkVerdict" => json!(sb::bulk_verdict(&a[0], &a[1])),
        "runBulk" => {
            let r = a[0].as_array().unwrap();
            let items: Vec<usize> = (0..r.len()).collect();
            let verdict = |v: &str| ["skip", "stop", "partial", "move"].into_iter().find(|x| *x == v).unwrap();
            let mut got = Vec::new();
            let (moved, notice) = sb::run_bulk(
                &items,
                |i| sb::BulkDecision {
                    verdict: verdict(r[*i][0].as_str().unwrap()),
                    refusal_text: r[*i][1].as_str().map(String::from),
                },
                |i, _| got.push(*i),
            );
            json!({ "moved": moved, "notice": notice, "committed": got })
        }
        "listAtCap" => {
            // rows by index: the stacking answers are the JS inventory's own stacksWith, per row
            let n = f(&a[0]) as usize;
            let stacks = a[2].as_array().unwrap();
            let me = a[3].as_i64().unwrap();
            let dest: Vec<usize> = (0..n).collect();
            let cap = a[1].as_f64().map(|c| c as usize);
            json!(sb::list_at_cap(&dest, cap, |h| *h as i64 == me, |h| stacks[*h].as_bool().unwrap()))
        }
        "containerFull" => json!(sb::container_full()),
        _ => panic!("unknown case {name}"),
    }
    });
}
