//! The bounty group held to the JS (`conformance/trades/bounty.mjs`): the board's law, the ledger, the hunt's law,
//! the book, the bounty host and the named mark's host, case by case and step by step.

mod common;

use std::collections::VecDeque;

use dfo_trades::bounty::board::{self as bb, BoardInput, BountyLedger, Dungeon};
use dfo_trades::bounty::host::{
    self as host, BountyDeps, BountyHost, Notice, PackSlot, Pixel, Social, StandOrder, Stood,
};
use dfo_trades::bounty::{places, reward};
use dfo_trades::hunt::book::{HuntAsk, HuntBook};
use dfo_trades::hunt::law::{self as hl, HuntClear, MasteryCounts};
use dfo_trades::hunt::mark::{self as mk, BoardRank, HuntersMark, MarkDeps, MarkNotice};
use dfo_trades::hunt::skin::{self, Body, PlanInput, TraceReport};
use dfo_trades::hunt::trophies::{self as tr, GatheredLog};
use serde_json::{json, Value};

// ── JSON as the fixture writes it ──

fn tagged(v: &Value) -> Option<f64> {
    match v.as_str()?.strip_prefix("#num:")? {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        "-0" => Some(-0.0),
        _ => None,
    }
}

/// `Number(v)` of a fixture value.
fn f(v: &Value) -> f64 {
    if let Some(x) = tagged(v) {
        return x;
    }
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) => dfo_trades::bounty::js::number_of_str(s),
        _ => f64::NAN,
    }
}

fn i(v: &Value) -> i64 {
    f(v) as i64
}

fn same(a: &Value, b: &Value) -> bool {
    let n = |v: &Value| v.as_f64().or_else(|| tagged(v));
    match (n(a), n(b)) {
        (Some(x), Some(y)) => {
            return (x == y && x.is_sign_negative() == y.is_sign_negative())
                || (x.is_nan() && y.is_nan())
                || (x == 0.0 && y == 0.0)
        }
        (None, Some(y)) if a.is_null() && !y.is_finite() => return true,
        (Some(x), None) if b.is_null() && !x.is_finite() => return true,
        _ => {}
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn js<T: serde::Serialize>(t: &T) -> Value {
    serde_json::to_value(t).unwrap()
}

fn run_cases(file: &str, min: usize, mut run: impl FnMut(&str, &[Value]) -> Option<Value>) {
    let all = common::fixture("bounty", file);
    let all = all.as_array().unwrap();
    assert!(all.len() >= min, "{file}: {} cases, want {min}", all.len());
    let mut failed = Vec::new();
    for c in all {
        let name = c[0].as_str().unwrap();
        let args = c[1].as_array().unwrap();
        let Some(got) = run(name, args) else { panic!("{file}: no runner for {name}") };
        if !same(&got, &c[2]) {
            failed.push(format!("{name} {}\n  js:   {}\n  rust: {got}", c[1], c[2]));
        }
    }
    assert!(
        failed.is_empty(),
        "{file}: {} of {} differ:\n{}",
        failed.len(),
        all.len(),
        failed.iter().take(8).cloned().collect::<Vec<_>>().join("\n")
    );
}

// ── the made-up world (bounty.mjs `siteOk`, `dungeonAt`, `graveyardAt`, `townName`, `wildOf`) ──

fn site_ok(x: i64, y: i64) -> bool {
    (x * 7 + y * 13).rem_euclid(5) != 0
}
fn dungeon_at(x: i64, y: i64) -> Option<String> {
    ((x * 31 + y * 17).rem_euclid(23) == 0).then(|| format!("Dungeon {x},{y}"))
}
fn graveyard_at(x: i64, y: i64) -> bool {
    (x * 3 + y).rem_euclid(2) == 0
}
fn town_name(px: i64, py: i64) -> String {
    format!("Town {px},{py}")
}
fn wild_of(px: i64, py: i64) -> Option<Vec<(f64, f64)>> {
    if (px + py).rem_euclid(3) == 0 {
        return None;
    }
    let all = [(0, 1), (4, 5), (7, 6), (16, 12), (23, 15), (262, 3), (281, 2), (999, 4), (27, 20), (100, 9)];
    Some(all.iter().filter(|(id, _)| (id + px).rem_euclid(4) != 1).map(|&(a, b)| (a as f64, b as f64)).collect())
}

fn wild(v: &Value) -> Option<Vec<(f64, f64)>> {
    v.as_array().map(|a| a.iter().map(|p| (f(&p[0]), f(&p[1]))).collect())
}
fn dungeons(v: &Value) -> Vec<Dungeon> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|d| Dungeon {
            px: i(&d["px"]),
            py: i(&d["py"]),
            name: d["name"].as_str().unwrap().into(),
            graveyard: d["graveyard"] == true,
        })
        .collect()
}
fn ids(v: &Value) -> Option<Vec<i64>> {
    v.as_array().map(|a| a.iter().map(i).collect())
}
fn s(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(x) => x.clone(),
        o => dfo_trades::bounty::js::string_of(Some(o)),
    }
}

fn board(name: &str, a: &[Value]) -> Option<Value> {
    let lv = |k: usize| f(&a[k]);
    Some(match name {
        "bountyTierIndex" => json!(bb::bounty_tier_index(lv(0))),
        "bountyTierLabel" => json!(bb::bounty_tier_label(lv(0))),
        "bountyItemRule" => js(&bb::bounty_item_rule(lv(0))),
        "bountyQuarry" => json!(bb::bounty_quarry(lv(0), wild(&a[1]).as_deref())),
        "bountyGold" => json!(bb::bounty_gold(lv(0), lv(1), i(&a[2]), a[3] == true, ids(&a[4]).as_deref())),
        "purseShare" => json!(bb::purse_share(lv(0))),
        "bountyNames" => json!(bb::bounty_names(lv(0))),
        "bountyFoesWord" => json!(bb::bounty_foes_word(lv(0))),
        "bountyHash" => json!(bb::bounty_hash(&a.iter().map(f).collect::<Vec<_>>())),
        "bountyDay" => json!(bb::bounty_day(lv(0))),
        "parseBountyId" => js(&bb::parse_bounty_id(&s(&a[0]))),
        "bountyHuntKey" => js(&bb::bounty_hunt_key(&s(&a[0]))),
        "bountyTierFits" => json!(bb::bounty_tier_fits(&s(&a[0]), lv(1))),
        "bountyIdAtLevel" => js(&bb::bounty_id_at_level(&s(&a[0]), lv(1))),
        "bountySlotKey" => json!(bb::bounty_slot_key(lv(0), lv(1), lv(2), lv(3))),
        "bountyId" => json!(bb::bounty_id(lv(0), lv(1), lv(2), lv(3), lv(4))),
        "compassWord" => json!(bb::compass_word(lv(0), lv(1))),
        "distanceWord" => json!(bb::distance_word(lv(0))),
        "dungeonSlotsFor" => json!(bb::dungeon_slots_for(i(&a[0]) as usize)),
        "fillStory" => json!(bb::fill_story_json(a[0].as_str().unwrap(), a[1].as_object().unwrap())),
        "rewardStory" => {
            let o = &a[0];
            let town = o.get("town").and_then(Value::as_str).unwrap_or("town");
            json!(bb::reward_story(
                town,
                &s(&o["gold"]),
                o.get("itemName").and_then(Value::as_str).unwrap_or(""),
                lv(1)
            ))
        }
        "bountySites" => {
            json!(bb::bounty_sites(i(&a[0]), i(&a[1]), site_ok).iter().map(|p| [p.0, p.1]).collect::<Vec<_>>())
        }
        "bountyDungeons" => js(&bb::bounty_dungeons(i(&a[0]), i(&a[1]), dungeon_at, Some(&graveyard_at))),
        "bountyDungeonsNoGrave" => js(&bb::bounty_dungeons(i(&a[0]), i(&a[1]), dungeon_at, None)),
        "boardPostings" | "boardPostingsNoSites" => {
            let o = &a[0];
            let (px, py) = (i(&o["px"]), i(&o["py"]));
            let sites = if name == "boardPostings" { bb::bounty_sites(px, py, site_ok) } else { vec![] };
            let dl = dungeons(&o["dungeons"]);
            let w = wild(&o["wild"]);
            let input = BoardInput {
                day: i(&o["day"]),
                px,
                py,
                name: o["name"].as_str().unwrap_or(""),
                level: f(&o["level"]),
                sites: &sites,
                dungeons: &dl,
                wild: w.as_deref(),
            };
            js(&bb::board_postings(&input))
        }
        "boardPostingsFewSites" => {
            let sites: Vec<(i64, i64)> = a[0].as_array().unwrap().iter().map(|p| (i(&p[0]), i(&p[1]))).collect();
            js(&bb::board_postings(&BoardInput {
                day: 9,
                px: 0,
                py: 0,
                name: "Few",
                level: 2.0,
                sites: &sites,
                dungeons: &[],
                wild: None,
            }))
        }
        "postingFromId" => {
            let id = s(&a[0]);
            let o = &a[1];
            let Some(b) = bb::parse_bounty_id(&id) else { return Some(Value::Null) };
            let sites = bb::bounty_sites(b.px, b.py, site_ok);
            let dl = o.get("dungeons").map(dungeons).unwrap_or_default();
            let w = o.get("wild").and_then(wild);
            js(&bb::posting_from_id(
                &id,
                &BoardInput {
                    day: 0,
                    px: 0,
                    py: 0,
                    name: "",
                    level: 1.0,
                    sites: &sites,
                    dungeons: &dl,
                    wild: w.as_deref(),
                },
            ))
        }
        "questBoardIndices" | "noticeBoardIndex" => {
            let boards: Vec<bb::BoardBox> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.get("box").and_then(Value::as_array).map(|x| x.iter().map(f).collect()))
                .collect();
            let q = bb::quest_board_indices(&boards);
            if name == "questBoardIndices" {
                json!(q)
            } else {
                let c = a[1].as_array().map(|c| (f(&c[0]), f(&c[1])));
                json!(bb::notice_board_index(&boards, &q, c))
            }
        }
        "readBountyLedger" => BountyLedger::read(&a[0]).to_json(),
        "bountyPoseField" => {
            let l = BountyLedger::read(&a[0]);
            let paid: Vec<(String, String)> = a[1].as_array().unwrap().iter().map(|e| (s(&e[0]), s(&e[1]))).collect();
            bb::bounty_pose_field(&l, &paid, |_| false)
        }
        "bountyMinutesLeft" => json!(bb::bounty_minutes_left(a[0].get("takenAt").map(f), lv(1))),
        "bountyTimeText" => json!(bb::bounty_time_text(lv(0))),
        "bountyPackOwner" => {
            let me = a[0].as_str();
            js(&bb::bounty_pack_owner(me, a[1].as_array().unwrap(), &s(&a[2]), (f(&a[3]["px"]), f(&a[3]["py"])), lv(4)))
        }
        "bountyPartyKills" => json!(bb::bounty_party_kills(a[0].as_array().unwrap(), &s(&a[1]))),
        "bountyClearPays" => json!(bb::bounty_clear_pays(&a[0], lv(1))),
        "isBountyQuestId" => json!(reward::is_bounty_quest_id(&a[0])),
        "bountyItemName" => json!(reward::bounty_item_name(a[0].get("name").and_then(Value::as_str))),
        "bountyRewardRows" => js(&reward::bounty_reward_rows(lv(0), &a[1])),
        "bountyGroups" => {
            let (kind, count) =
                (a[0].get("kind").and_then(Value::as_str).unwrap_or(""), a[0].get("count").map_or(0, i));
            json!(host::bounty_groups(kind, count))
        }
        "bountyStage" => json!(host::bounty_stage(a[0]["kind"].as_str().unwrap(), i(&a[0]["count"]), i(&a[1]))),
        "compass8" => json!(host::compass8(lv(0), lv(1))),
        "BOUNTY_REFUSALS" => {
            json!({ "held": host::bounty_refusal("held"), "paid": host::bounty_refusal("paid"), "full": host::bounty_refusal("full"), "bad": host::bounty_refusal("bad"), "party": host::bounty_refusal("party") })
        }
        "bountyDungeonPixel" => {
            let m = &a[0];
            let mt = m.get("dungeonLocation").and_then(|d| d.get("mapTableData"));
            let ll = mt.map(|t| (f(&t["longitude"]), f(&t["latitude"])));
            let travel = Some((f(&a[1]["x"]), f(&a[1]["y"])));
            let got =
                places::bounty_dungeon_pixel(m.get("mode").and_then(Value::as_str) == Some("dungeon"), ll, travel);
            got.map_or(Value::Null, |(x, y)| json!({ "x": x, "y": y }))
        }
        "farmKeyHash" => json!(places::farm_key_hash(a[0].as_str().unwrap())),
        "pickFarm" => {
            let farms = a[0].as_array().unwrap();
            let at: Vec<(f64, f64)> = farms.iter().map(|x| (f(&x["px"]), f(&x["py"]))).collect();
            places::pick_farm(&at, lv(1), lv(2), a[3].as_str().unwrap()).map_or(Value::Null, |k| farms[k].clone())
        }
        "farmSpotLocal" => json!(places::farm_spot_local(a[0].as_str().unwrap(), lv(1))),
        "boardRetryMs" => json!(places::board_retry_ms(lv(0))),
        "bountyDungeonAnchor" => {
            let spots: Vec<[f64; 3]> =
                a[0].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect();
            let feet = [f(&a[1][0]), f(&a[1][1]), f(&a[1][2])];
            places::dungeon_pack_anchor(&spots, feet, lv(2))
                .map_or(Value::Null, |p| json!([p[0] - feet[0], p[2] - feet[2]]))
        }
        _ => return None,
    })
}

#[test]
fn board_law() {
    run_cases("cases.json", 4500, board);
}

#[test]
fn ledger_steps() {
    let steps = common::fixture("bounty", "ledger.json");
    let mut l = BountyLedger::default();
    let mut dropped_once = false;
    let row = |h: &bb::HeldBounty| js(h);
    for st in steps.as_array().unwrap() {
        let (op, a) = (st[0].as_str().unwrap(), st[1].as_array().unwrap());
        let got = match op {
            "take" => {
                let o = &a[2];
                match l.take(&s(&a[0]), f(&a[1]), o["shared"] == true, o.get("from").and_then(Value::as_str)) {
                    Ok(r) => json!({ "ok": true, "row": row(&r) }),
                    Err(e) => json!({ "ok": false, "reason": e }),
                }
            }
            "state" => json!(l.posting_state(a[0]["slotKey"].as_str().unwrap())),
            "drop" => {
                if !dropped_once {
                    l.held[0].killed = 3;
                    dropped_once = true;
                }
                json!(l.drop_bounty(&s(&a[0])))
            }
            "pay" => l.pay(&s(&a[0]), Some(f(&a[1]))).map_or(Value::Null, |r| row(&r)),
            "lapse" => json!(l.lapse(f(&a[0])).iter().map(row).collect::<Vec<_>>()),
            "pose" => {
                let paid: Vec<(String, String)> =
                    a[0].as_array().unwrap().iter().map(|e| (s(&e[0]), s(&e[1]))).collect();
                let standing: Vec<String> = a[1].as_array().unwrap().iter().map(s).collect();
                bb::bounty_pose_field(&l, &paid, |id| standing.iter().any(|x| x == id))
            }
            "prune" => {
                l.prune(f(&a[0]));
                Value::Null
            }
            "restamp" => json!(l.restamp_never_lapsed(f(&a[0])).iter().map(row).collect::<Vec<_>>()),
            "restampOld" => {
                let mut old = BountyLedger::read(&a[0]);
                let got = json!(old.restamp_never_lapsed(f(&a[1])).iter().map(row).collect::<Vec<_>>());
                assert!(same(&got, &st[2]) && same(&old.to_json(), &st[3]), "restampOld");
                continue;
            }
            _ => panic!("{op}"),
        };
        assert!(same(&got, &st[2]), "{op} {:?}: js {} rust {got}", a, st[2]);
        assert!(same(&l.to_json(), &st[3]), "{op} {:?}: ledger js {} rust {}", a, st[3], l.to_json());
    }
}

fn hunt(name: &str, a: &[Value]) -> Option<Value> {
    let n = |k: usize| f(&a[k]);
    let opt = |k: usize| (!a[k].is_null()).then(|| n(k) as i64);
    Some(match name {
        "huntRungOf" => json!(hl::hunt_rung_of(n(0))),
        "huntNextRung" => hl::hunt_next_rung(n(0)).map_or(Value::Null, |(id, at)| json!({ "id": id, "at": at })),
        "huntMarksOpen" => json!(hl::hunt_marks_open(n(0))),
        "GAME_DAYS_PER_UTC_DAY" => json!(hl::GAME_DAYS_PER_UTC_DAY),
        "huntGameDayAt" => json!(hl::hunt_game_day_at(n(0))),
        "huntWeekAt" => json!(hl::hunt_week_at(n(0))),
        "huntClearOf" => js(&hl::hunt_clear_of(&a[0], n(1))),
        "parseHuntMarkId" => js(&hl::parse_hunt_mark_id(&s(&a[0]))),
        "huntMarkId" => json!(hl::hunt_mark_id(n(0), n(1), n(2), n(3))),
        "huntTierFits" => json!(hl::hunt_tier_fits(n(0), (!a[1].is_null()).then(|| n(1)))),
        "huntMarkOf" => js(&hl::hunt_mark_of(n(0), n(1))),
        "huntMarkSeed" => json!(hl::hunt_mark_seed(n(0), n(1))),
        "huntMarkTraits" => json!(mk::hunt_mark_traits(n(0), n(1))),
        "huntMarkSite" => {
            let sites: Vec<(i64, i64)> = a[3].as_array().unwrap().iter().map(|p| (i(&p[0]), i(&p[1]))).collect();
            hl::hunt_mark_site(n(0), n(1), n(2), &sites).map_or(Value::Null, |p| json!([p.0, p.1]))
        }
        "huntMarkGold" => json!(hl::hunt_mark_gold(n(0))),
        "MASTERY_MARKS" => json!(hl::mastery_marks()),
        "masteryMarksOf" => {
            let o = &a[0];
            let g = |k: &str| o.get(k).map_or(0.0, f);
            let c = MasteryCounts {
                clears: g("clears"),
                masters: o
                    .get("masters")
                    .and_then(Value::as_array)
                    .map(|m| m.iter().map(s).collect())
                    .unwrap_or_default(),
                serpents: g("serpents"),
                dragons: g("dragons"),
                aethers: g("aethers"),
                first_tame: o.get("firstTame") == Some(&Value::Bool(true)),
                first_aether: o.get("firstAether") == Some(&Value::Bool(true)),
            };
            json!(hl::mastery_marks_of(&c))
        }
        "eliteRng" => {
            let mut r = mk::EliteRng::new(n(0) as u32);
            json!((0..6).map(|_| r.next_f64()).collect::<Vec<_>>())
        }
        "huntMarkSeen" => js(&mk::hunt_mark_seen(i(&a[0]), &a[1], n(2))),
        "trophyTitle" => json!(tr::trophy_title(i(&a[0]), opt(1))),
        "trophyItemName" => json!(tr::trophy_item_name(i(&a[0]), opt(1))),
        "trophyTitleOf" => js(&tr::trophy_title_of(&a[0])),
        "mintTrophy" => Value::Null, // checked in `trophies` against the JS's own picture
        "trophyLine" => json!(tr::trophy_line(i(&a[0]))),
        "huntPlan" => {
            let b = &a[0];
            let o = &a[1];
            let hide = s(&b["hide"]);
            let body = Body { foe: i(&b["foe"]), tier: i(&b["tier"]), hide: hide.clone(), hide_label: hide };
            let flag = |k: &str| o.get(k) == Some(&Value::Bool(true));
            let w = o.get("where").and_then(Value::as_str);
            let input = PlanInput {
                taken: flag("taken"),
                counting: flag("counting"),
                rank: o.get("rank").map_or(55.0, f),
                stores_full: flag("full"),
                high: o.get("high").map_or(0, i),
                loot: flag("loot"),
                where_: w,
                steep: flag("steep"),
                full_words: "Stores full",
            };
            js(&skin::hunt_plan(&body, &input))
        }
        "actNote" => {
            let r = a[0].as_object().map(|o| TraceReport {
                clean: o.get("clean") == Some(&Value::Bool(true)),
                torn: o.get("torn") == Some(&Value::Bool(true)),
                score: o.get("score").map_or(f64::NAN, f),
                seconds: o.get("seconds").map_or(f64::NAN, f),
            });
            json!(skin::act_note(r.as_ref()))
        }
        "BODY_STEEPEST_DEG" => json!(skin::body_steepest_deg()),
        "bodyId" => {
            let b: Vec<u8> = a[0].as_array().unwrap().iter().map(|x| i(x) as u8).collect();
            json!(skin::body_id(b.try_into().unwrap()))
        }
        "readGathered" => GatheredLog::read(&a[0]).to_json(),
        "noteGathered" => Value::Null,
        _ => return None,
    })
}

#[test]
fn hunt_law() {
    let all = common::fixture("bounty", "hunt.json");
    let skip = ["mintTrophy", "noteGathered"];
    let cases: Vec<Value> =
        all.as_array().unwrap().iter().filter(|c| !skip.contains(&c[0].as_str().unwrap())).cloned().collect();
    let mut failed = Vec::new();
    for c in &cases {
        let got =
            hunt(c[0].as_str().unwrap(), c[1].as_array().unwrap()).unwrap_or_else(|| panic!("no runner for {}", c[0]));
        if !same(&got, &c[2]) {
            failed.push(format!("{} {}\n  js:   {}\n  rust: {got}", c[0], c[1], c[2]));
        }
    }
    assert!(cases.len() > 1000, "{} hunt cases", cases.len());
    assert!(
        failed.is_empty(),
        "{} differ:\n{}",
        failed.len(),
        failed.iter().take(8).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn trophies() {
    let all = common::fixture("bounty", "hunt.json");
    for c in all.as_array().unwrap() {
        let a = c[1].as_array().unwrap();
        match c[0].as_str().unwrap() {
            "mintTrophy" => {
                let archive = c[2].get("worldTextureArchive").map(i);
                let got = js(&tr::mint_trophy(i(&a[0]), (!a[1].is_null()).then(|| i(&a[1])), archive));
                assert!(same(&got, &c[2]), "mintTrophy {:?}: js {} rust {got}", a, c[2]);
            }
            "noteGathered" => {
                let mut log = GatheredLog::default();
                for st in c[2].as_array().unwrap() {
                    let ok = log.note(st[0].as_str().unwrap(), f(&st[1]), f(&st[2]));
                    assert_eq!(json!(ok), st[3], "{st}");
                    assert!(same(&log.of("fish"), &st[4]) && same(&log.of("trophies"), &st[5]), "{st}");
                }
            }
            _ => {}
        }
    }
}

// ── the hunt's book ──

fn ask_json(a: &HuntAsk) -> Value {
    match a {
        HuntAsk::State { character } => json!({ "kind": "state", "character": character }),
        HuntAsk::Clear { character, id, region } => {
            json!({ "kind": "clear", "character": character, "id": id, "region": region })
        }
    }
}

/// Answers every ask out in the order sent, each with the call the JS recorded for it, until none is left.
fn drain(book: &mut HuntBook, mut sent: VecDeque<HuntAsk>, calls: &[Value], now: f64, name: &str) {
    let mut k = 0;
    while let Some(a) = sent.pop_front() {
        let c = calls.get(k).unwrap_or_else(|| panic!("{name}: rust asked {a:?}, js asked no more"));
        let mut want = c.clone();
        let resp = want.as_object_mut().unwrap().remove("resp").unwrap();
        assert!(same(&ask_json(&a), &want), "{name}: call {k}: js {want} rust {}", ask_json(&a));
        if let Some(next) = book.answer(&a, &resp, now) {
            sent.push_back(next);
        }
        k += 1;
    }
    assert_eq!(k, calls.len(), "{name}: js asked {} calls, rust {k}", calls.len());
}

#[test]
fn hunt_book() {
    let all = common::fixture("bounty", "book.json");
    let mut steps_seen = 0;
    for script in all.as_array().unwrap() {
        let name = script["name"].as_str().unwrap();
        let t0 = f(&script["t0"]);
        let preset = (!script["preset"].is_null()).then(|| script["preset"].to_string());
        let broken = script["storage"] == "broken";
        let mut book = HuntBook::new(preset.as_deref(), Some("acct1".into()), Some("char1".into()));
        let mut now = t0;
        for st in script["steps"].as_array().unwrap() {
            let step = st["step"].as_array().unwrap();
            let mut sent = VecDeque::new();
            let mut answer = Value::Null;
            match step[0].as_str().unwrap() {
                "report" => {
                    let region =
                        (!step[2].is_null()).then(|| f(&step[2])).filter(|r| r.fract() == 0.0).map(|r| r as i64);
                    let r = book.report(&s(&step[1]), region, now);
                    answer = json!(r.is_some());
                    sent.extend(r.unwrap_or_default());
                }
                "tick" => {
                    now = t0 + f(&step[1]);
                    sent.extend(book.tick(now));
                }
                "refresh" => sent.extend(book.refresh()),
                "state" => answer = book.state().map_or(Value::Null, |s| s.to_json()),
                "who" => book.set_who(step[1].as_str().map(String::from), step[2].as_str().map(String::from)),
                o => panic!("{o}"),
            }
            let label = format!("{name} {}", st["step"]);
            drain(&mut book, sent, st["calls"].as_array().unwrap(), now, &label);
            assert!(same(&answer, &st["answer"]), "{label}: answer js {} rust {answer}", st["answer"]);
            let state = book.state().map_or(Value::Null, |s| s.to_json());
            assert!(same(&state, &st["state"]), "{label}: state js {} rust {state}", st["state"]);
            assert_eq!(json!(book.closed()), st["closed"], "{label}: closed");
            assert_eq!(json!(book.kept(now)), st["kept"], "{label}: kept");
            assert_eq!(json!(book.waiting_day(now)), st["waitingDay"], "{label}: waitingDay");
            if !broken {
                let stored: Value = serde_json::from_str(&book.stored()).unwrap();
                let want = if st["stored"].is_null() { json!({}) } else { st["stored"].clone() };
                assert!(same(&stored, &want), "{label}: stored js {want} rust {stored}");
            }
            steps_seen += 1;
        }
    }
    assert!(steps_seen >= 60, "{steps_seen} book steps");
}

// ── the bounty host ──

#[derive(Default)]
struct World {
    now: f64,
    level: f64,
    social: Option<Social>,
    outside: Option<Pixel>,
    below: Option<Pixel>,
    pose: Option<Pixel>,
    said: Vec<String>,
    notices: Vec<Value>,
    script: VecDeque<&'static str>,
    stands: Vec<Value>,
}

impl World {
    fn stand(&mut self, o: &StandOrder, dungeon: bool) -> Option<Stood> {
        let how = self.script.pop_front().unwrap_or("far");
        let mut v = js(o);
        if dungeon {
            v["dungeon"] = true.into();
        }
        v["how"] = how.into();
        self.stands.push(v);
        match how {
            "none" => None,
            "far" => Some(Stood::Far { dx: 123.4, dz: -55.0 }),
            _ => Some(Stood::Foes { dx: 30.0, dz: 40.0, count: o.count as usize }),
        }
    }
}

impl BountyDeps for World {
    fn now(&self) -> f64 {
        self.now
    }
    fn level(&self) -> f64 {
        self.level
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        town_name(px, py)
    }
    fn region_at(&self, _px: i64, _py: i64) -> Option<i64> {
        Some(-1)
    }
    fn site_ok(&self, x: i64, y: i64) -> bool {
        site_ok(x, y)
    }
    fn dungeon_at(&self, x: i64, y: i64) -> Option<String> {
        dungeon_at(x, y)
    }
    fn graveyard_at(&self, x: i64, y: i64) -> Option<bool> {
        Some(graveyard_at(x, y))
    }
    fn places_version(&self) -> String {
        "v1".into()
    }
    fn wild_at(&self, px: i64, py: i64) -> Option<Vec<(f64, f64)>> {
        wild_of(px, py)
    }
    fn player_pixel(&self) -> Option<Pixel> {
        self.outside
    }
    fn dungeon_pixel(&self) -> Option<Pixel> {
        self.below
    }
    fn pose_pixel(&self) -> Option<Pixel> {
        self.pose
    }
    fn can_stand(&self) -> bool {
        true
    }
    fn can_stand_dungeon(&self) -> bool {
        true
    }
    fn stand_pack(&mut self, o: &StandOrder) -> Option<Stood> {
        self.stand(o, false)
    }
    fn stand_dungeon_pack(&mut self, o: &StandOrder) -> Option<Stood> {
        self.stand(o, true)
    }
    fn social(&self) -> Option<Social> {
        self.social.clone()
    }
    fn say(&mut self, line: &str) {
        self.said.push(line.into());
    }
    fn show_notice(&mut self, n: &Notice) -> bool {
        self.notices.push(host::notice_json(n));
        true
    }
    fn reward_now(&mut self, spoil: &Value) -> Option<(f64, Option<Value>, f64)> {
        Some((
            f(&spoil["w"]["g"]),
            Some(json!({ "name": "Iron Dagger", "maxCondition": 10, "currentCondition": 5 })),
            0.0,
        ))
    }
}

fn social(mates: Value) -> Option<Social> {
    Some(Social { acct: Some("m".into()), in_party: true, mates: mates.as_array().unwrap().clone() })
}

fn snapshot(h: &mut BountyHost, w: &mut World) -> Value {
    let packs: Vec<Value> = h
        .packs()
        .iter()
        .map(|(k, v)| match v {
            PackSlot::Pack(foes) => json!([
                k,
                foes.as_ref().map(|f| f.iter().map(|x| json!([x.dead, x.counted, x.in_pool])).collect::<Vec<_>>()),
                null
            ]),
            PackSlot::Retry(at) => json!([k, null, at]),
        })
        .collect();
    let held: Vec<Value> = h
        .held_rows(w)
        .into_iter()
        .map(|(id, _, killed, left, shared, from)| json!({ "id": id, "killed": killed, "left": left, "shared": shared, "from": from }))
        .collect();
    let board: Vec<Value> = h
        .board_rows(w, 120, 233, "Daggerfall")
        .into_iter()
        .map(|r| {
            json!({ "id": r.posting.id, "state": r.state, "mates": r.mates,
                "held": r.held.map(|(k, l, s)| json!({ "killed": k, "left": l, "shared": s })) })
        })
        .collect();
    let fulfilled = |l: &String| !l.starts_with("Bounty fulfilled:");
    json!({
        "said": w.said.drain(..).filter(fulfilled).collect::<Vec<_>>(), "notices": std::mem::take(&mut w.notices),
        "stands": std::mem::take(&mut w.stands), "ledger": h.ledger.to_json(), "pose": h.pose_field(), "quest": h.quest_log_entries(w),
        "farms": h.farms_wanted(w), "marks": h.map_marks(w), "held": held, "packs": packs, "board": board,
    })
}

fn kill(h: &mut BountyHost, id: &str, n: usize, corpse: Option<bool>) {
    if let Some(foes) = h.pack_mut(id) {
        for f in foes.iter_mut().take(n) {
            f.dead = true;
            if let Some(c) = corpse {
                f.corpse = c;
            }
        }
    }
}

#[test]
fn bounty_host() {
    let want = common::fixture("bounty", "host.json");
    let want = want.as_array().unwrap();
    let mut w = World { now: 1440.0 * 400.0 + 100.0, level: 5.0, ..World::default() };
    let mut h = BountyHost::new();
    let mut k = 0;
    let mut check = |h: &mut BountyHost, w: &mut World, answer: Value| {
        let mut got = snapshot(h, w);
        got["answer"] = answer;
        let mut js = want[k].clone();
        let op = js.as_object_mut().unwrap().remove("op").unwrap();
        if let Some(sd) = js["said"].as_array_mut() {
            sd.retain(|l| !l.as_str().unwrap().starts_with("Bounty fulfilled:"));
        }
        for key in js.as_object().unwrap().keys() {
            assert!(same(&got[key], &js[key]), "step {k} {op}: {key}\n  js:   {}\n  rust: {}", js[key], got[key]);
        }
        k += 1;
    };
    let day = bb::bounty_day(w.now);
    let id = |slot: f64, lv: f64| bb::bounty_id(day, 120.0, 233.0, slot, lv);
    let take = |h: &mut BountyHost, w: &mut World, x: &str| match h.take(w, x) {
        Ok(()) => json!({ "ok": true }),
        Err(t) => json!({ "ok": false, "text": t }),
    };
    let a = take(&mut h, &mut w, &id(0.0, 5.0));
    check(&mut h, &mut w, a);
    let a = take(&mut h, &mut w, &id(0.0, 5.0));
    check(&mut h, &mut w, a);
    let a = take(&mut h, &mut w, &id(1.0, 4.0));
    check(&mut h, &mut w, a);
    let a = take(&mut h, &mut w, "bad");
    check(&mut h, &mut w, a);
    let share = |h: &mut BountyHost, w: &mut World, x: &str| match h.share(w, x) {
        Some(shut) => {
            json!({ "ok": true, "shut": shut.iter().map(|(n, lv, low)| json!({ "name": n, "lv": lv, "low": low })).collect::<Vec<_>>() })
        }
        None => json!({ "ok": false }),
    };
    let a = share(&mut h, &mut w, &id(0.0, 5.0));
    check(&mut h, &mut w, a);
    w.social = social(
        json!([{ "acct": "k", "name": "Kara", "p": { "lv": 15, "px": 1, "py": 1 } }, { "acct": "z", "name": "Zed", "p": { "lv": 1 } }, { "acct": "q", "p": {} }]),
    );
    let a = share(&mut h, &mut w, &id(0.0, 5.0));
    check(&mut h, &mut w, a);
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    let p0 = h.posting_of(&w, &id(0.0, 5.0)).unwrap();
    w.outside = Some(Pixel { x: p0.target.px, y: p0.target.py });
    w.pose = w.outside;
    w.script.push_back("far");
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    h.tick(&mut w, 2.0);
    check(&mut h, &mut w, Value::Null);
    w.script.push_back("none");
    h.tick(&mut w, 2.0);
    check(&mut h, &mut w, Value::Null);
    w.script.push_back("foes");
    h.tick(&mut w, 5.0);
    check(&mut h, &mut w, Value::Null);
    kill(&mut h, &id(0.0, 5.0), 2, Some(true));
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    w.social = social(
        json!([{ "acct": "a", "name": "Ann", "p": { "lv": 5, "px": 0, "py": 0, "bq": [{ "i": id(2.0, 4.0), "s": 1 }, { "i": id(1.0, 5.0), "k": 3, "a": 1 }] } }]),
    );
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    w.social = social(
        json!([{ "acct": "a", "name": "Ann", "p": { "lv": 5, "px": 0, "py": 0, "bq": [{ "i": id(1.0, 5.0), "c": 1, "t": w.now }, { "i": id(3.0, 20.0), "s": 1 }] } }]),
    );
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    kill(&mut h, &id(0.0, 5.0), 99, None);
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    w.script.push_back("foes");
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    kill(&mut h, &id(0.0, 5.0), 99, Some(true));
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    let a = json!({ "ok": h.drop_bounty(&mut w, &id(2.0, 5.0)) });
    check(&mut h, &mut w, a);
    let a = take(&mut h, &mut w, &id(2.0, 5.0));
    check(&mut h, &mut w, a);
    let a = take(&mut h, &mut w, &id(1.0, 5.0));
    check(&mut h, &mut w, a);
    w.social = None;
    w.now += 1440.0;
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    w.now += 3000.0;
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    w.level = 12.0;
    let sites = bb::bounty_sites(120, 233, site_ok);
    let dl = bb::bounty_dungeons(120, 233, dungeon_at, Some(&graveyard_at));
    let wl = wild_of(120, 233);
    let posts = bb::board_postings(&BoardInput {
        day: bb::bounty_day(w.now) as i64,
        px: 120,
        py: 233,
        name: "Daggerfall",
        level: 12.0,
        sites: &sites,
        dungeons: &dl,
        wild: wl.as_deref(),
    });
    for p in &posts {
        let a = take(&mut h, &mut w, &p.id);
        check(&mut h, &mut w, a);
    }
    for p in &posts {
        let under = p.kind == "dungeon" && !p.graveyard;
        let px = Some(Pixel { x: p.target.px, y: p.target.py });
        w.outside = if under { None } else { px };
        w.below = if under { px } else { None };
        w.pose = w.below.or(w.outside);
        w.script.push_back("foes");
        h.tick(&mut w, 5.0);
        check(&mut h, &mut w, Value::Null);
    }
    let rec =
        json!({ "held": [{ "id": posts[0].id, "takenAt": w.now + 50.0, "killed": 1 }], "paid": [], "paidIds": ["x"] });
    h.reset(&rec);
    check(&mut h, &mut w, Value::Null);
    h.tick(&mut w, 0.5);
    check(&mut h, &mut w, Value::Null);
    assert_eq!(k, want.len(), "steps");
    // the one bounty paid (a mate's clear): the home is asked for its purse with the pack's words
    let paid = h.take_paid();
    assert_eq!(paid.len(), 1, "{paid:?}");
    assert_eq!(paid[0].spoil, json!({ "p": "bounty", "r": id(1.0, 5.0), "w": { "g": 60.0, "n": 6, "b": 4, "u": 0 } }));
    assert_eq!((paid[0].region, paid[0].by_mate.as_deref()), (Some(-1), Some("Ann")));
}

// ── the named mark ──

struct MarkWorld {
    wall: f64,
    level: f64,
    outside: Option<Pixel>,
    said: Vec<String>,
    notices: Vec<MarkNotice>,
    script: VecDeque<&'static str>,
}

impl MarkDeps for MarkWorld {
    fn wall_now(&self) -> f64 {
        self.wall
    }
    fn level(&self) -> f64 {
        self.level
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        town_name(px, py)
    }
    fn region_at(&self, px: i64, _py: i64) -> Option<i64> {
        Some(if px > 1000 { 2 } else { -1 })
    }
    fn sites_for(&self, px: i64, py: i64) -> Vec<(i64, i64)> {
        bb::bounty_sites(px, py, site_ok)
    }
    fn player_pixel(&self) -> Option<Pixel> {
        self.outside
    }
    fn can_stand(&self) -> bool {
        true
    }
    fn stand_pack(&mut self, _o: &StandOrder) -> Option<Stood> {
        match self.script.pop_front().unwrap_or("far") {
            "none" => None,
            "far" => Some(Stood::Far { dx: 1.0, dz: 1.0 }),
            _ => Some(Stood::Foes { dx: 3.0, dz: 4.0, count: 1 }),
        }
    }
    fn say(&mut self, line: &str) {
        self.said.push(line.into());
    }
    fn notice(&mut self, n: MarkNotice) {
        self.notices.push(n);
    }
    fn reward_now(&mut self, _spoil: &Value) -> Option<(f64, usize)> {
        None
    }
}

/// The fixture's fake account service: the state as it stands, each clear one more.
fn serve(m: &mut HuntersMark, w: &MarkWorld, clears: &mut i64) {
    let mut sent: VecDeque<HuntAsk> = m.take_asks().into();
    let Some(book) = m.book.as_mut() else { return };
    while let Some(a) = sent.pop_front() {
        let r = match &a {
            HuntAsk::State { .. } => {
                json!({ "ok": true, "data": { "clears": *clears, "marks": 0, "markDone": false, "regions": { "2": 7 } } })
            }
            HuntAsk::Clear { .. } => {
                *clears += 1;
                json!({ "ok": true, "data": { "clears": *clears, "marks": 1, "markDone": true, "regions": { "2": 8 } } })
            }
        };
        if let Some(n) = book.answer(&a, &r, w.wall) {
            sent.push_back(n);
        }
    }
}

fn rank_json(r: BoardRank) -> Value {
    match r {
        BoardRank::None => Value::Null,
        BoardRank::Reading => json!({ "reading": true }),
        BoardRank::Closed => json!({ "closed": true }),
        BoardRank::Rank { rung, clears, next, from, region, waiting } => json!({
            "rung": rung, "clears": clears, "next": next.map(|(id, at)| json!({ "id": id, "at": at })), "from": from, "region": region, "waiting": waiting,
        }),
    }
}

#[test]
fn named_mark() {
    let fx = common::fixture("bounty", "marks.json");
    let want = fx["steps"].as_array().unwrap();
    let t0 = f(&fx["t0"]);
    let mut w =
        MarkWorld { wall: t0, level: 8.0, outside: None, said: vec![], notices: vec![], script: VecDeque::new() };
    let mut m = HuntersMark::new(Some(HuntBook::new(None, Some("acct1".into()), Some("char1".into()))));
    let mut clears = 41;
    let mut k = 0;
    let mut step = |m: &mut HuntersMark, w: &mut MarkWorld, clears: &mut i64, answer: Value| {
        serve(m, w, clears);
        // the mark's purse, paid at once as the page's own roll does offline: its gold and a trophy
        for sp in m.take_spoils() {
            let id = sp["r"].as_str().unwrap().to_string();
            let gold = m.posting_of(w, &id).map_or(0.0, |p| p.gold);
            m.rewarded(w, &id, gold, 2);
        }
        let js = &want[k];
        let towns = [(120, 233), (1500, -20)];
        let boards: Vec<Value> = towns
            .iter()
            .map(|&(px, py)| {
                let b = m.board_mark(w, px, py).map(|(p, st)| json!({ "state": st, "posting": p }));
                json!({ "rank": rank_json(m.board_rank(w, px, py)), "mark": b })
            })
            .collect();
        let got = json!({
            "answer": answer, "said": std::mem::take(&mut w.said),
            "notices": std::mem::take(&mut w.notices).iter().map(|n| json!({ "title": n.title, "heading": n.heading, "story": n.story, "reward": n.reward })).collect::<Vec<_>>(),
            "held": m.held().map(|(id, t)| json!({ "id": id, "takenAt": t })), "done": m.done(), "quest": m.quest_log_entries(w), "marks": m.map_marks(w),
            "boards": boards, "book": m.book.as_ref().and_then(|b| b.state()).map(|s| s.to_json()), "kept": m.book.as_ref().map(|b| b.kept(w.wall)),
        });
        for key in got.as_object().unwrap().keys() {
            assert!(
                same(&got[key], &js[key]),
                "step {k} {}: {key}\n  js:   {}\n  rust: {}",
                js["op"],
                js[key],
                got[key]
            );
        }
        k += 1;
    };
    let res = |r: Result<(), &str>| match r {
        Ok(()) => json!({ "ok": true }),
        Err(t) => json!({ "ok": false, "text": t }),
    };
    step(&mut m, &mut w, &mut clears, Value::Null);
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    let week = hl::hunt_week_at(w.wall);
    let id0 = hl::hunt_mark_id(week, 120.0, 233.0, w.level);
    let id1 = hl::hunt_mark_id(week, 1500.0, -20.0, w.level);
    let stale = hl::hunt_mark_id(week - 1.0, 120.0, 233.0, w.level);
    let a = res(m.take(&mut w, &stale));
    step(&mut m, &mut w, &mut clears, a);
    let a = res(m.take(&mut w, &id1));
    step(&mut m, &mut w, &mut clears, a);
    let a = res(m.take(&mut w, &id0));
    step(&mut m, &mut w, &mut clears, a);
    let a = json!({ "ok": m.drop_mark(&mut w, Some("x")) });
    step(&mut m, &mut w, &mut clears, a);
    let a = json!({ "ok": m.drop_mark(&mut w, None) });
    step(&mut m, &mut w, &mut clears, a);
    let a = res(m.take(&mut w, &id0));
    step(&mut m, &mut w, &mut clears, a);
    let p = m.posting_of(&w, &id0).unwrap();
    w.outside = Some(Pixel { x: p.target.px, y: p.target.py });
    w.script.push_back("far");
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    w.script.push_back("none");
    m.tick(&mut w, 2.0);
    step(&mut m, &mut w, &mut clears, Value::Null);
    w.script.push_back("foes");
    m.tick(&mut w, 5.0);
    step(&mut m, &mut w, &mut clears, Value::Null);
    if let Some(foes) = m.pack_mut() {
        foes[0].dead = true;
        foes[0].corpse = true;
    }
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    let a = res(m.take(&mut w, &id1));
    step(&mut m, &mut w, &mut clears, a);
    w.wall += 7.0 * 86_400_000.0;
    let id2 = hl::hunt_mark_id(hl::hunt_week_at(w.wall), 1500.0, -20.0, 16.0);
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    let a = res(m.take(&mut w, &id2));
    step(&mut m, &mut w, &mut clears, a);
    w.wall += 7.0 * 86_400_000.0;
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    clears = 3;
    w.wall += 700_000.0;
    m.tick(&mut w, 0.5);
    step(&mut m, &mut w, &mut clears, Value::Null);
    let id3 = hl::hunt_mark_id(hl::hunt_week_at(w.wall), 1500.0, -20.0, 16.0);
    let a = res(m.take(&mut w, &id3));
    step(&mut m, &mut w, &mut clears, a);
    assert_eq!(k, want.len());
}

#[test]
fn clear_shapes() {
    let c = hl::hunt_clear_of(&json!("junk"), 0.0);
    assert_eq!(c, HuntClear::Refused { why: "id" });
}

/// A state and a clear out together, the state answered first: the clear's report stays kept until its own answer.
#[test]
fn hunt_book_answers_out_of_order() {
    let now = 1_795_176_000_000.0;
    let mut book = HuntBook::new(None, Some("acct1".into()), Some("char1".into()));
    let clear = book.report("1173.1.1.0.5", Some(3), now).unwrap().pop().unwrap();
    let state = book.refresh().unwrap();
    assert!(matches!(clear, HuntAsk::Clear { .. }) && matches!(state, HuntAsk::State { .. }));
    let data = json!({ "ok": true, "data": { "clears": 0, "marks": 0, "markDone": false, "regions": {} } });
    book.answer(&state, &data, now);
    assert_eq!(book.kept(now), vec!["1173.1.1.0.5".to_string()]);
    let done = json!({ "ok": true, "data": { "clears": 1, "marks": 0, "markDone": false, "regions": { "3": 1 } } });
    book.answer(&clear, &done, now);
    assert!(book.kept(now).is_empty());
    assert!(book.answer(&clear, &done, now).is_none(), "an ask answered twice is ignored");
}
