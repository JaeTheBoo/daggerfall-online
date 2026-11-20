//! Holds `dfo_realm::online` (homes, home mutes, checkpoints, the unsaved notice, the sync) to
//! `conformance/realm/online.mjs`.
mod common;

use common::{is_undef, n};
use dfo_realm::online::checkpoint::*;
use dfo_realm::online::home_mute::HomeMutes;
use dfo_realm::online::homes::{self, Door, Press};
use dfo_realm::online::lane::Prefs;
use dfo_realm::online::stranded;
use dfo_realm::online::sync::{self, Store, SyncRow};
use dfo_realm::save::slots::{MemStorage, Storage};
use dfo_realm::settings::mods::ModStore;
use dfo_realm::settings::Settings;
use serde_json::{json, Value};

fn arg(a: &[Value], i: usize) -> Option<&Value> {
    a.get(i).filter(|v| !is_undef(v))
}

fn door_of(w: &str) -> Door {
    match w {
        "own" => Door::Own,
        "enter" => Door::Enter,
        "locked" => Door::Locked,
        _ => Door::None,
    }
}

fn rows(r: Option<Vec<&str>>) -> Value {
    r.map_or(Value::Null, |v| json!(v))
}

/// The notice's words for a test's compare (the UI owns them).
fn said_text(s: Said) -> String {
    let mins = |m: i64| if m == 1 { "1 minute".to_string() } else { format!("{m} minutes") };
    match s {
        Said::Unsaved(m) => format!("Your progress has not reached the realm for {}. This device is keeping it. Play this character only here until the realm takes it.", mins(m)),
        Said::NotSent(m) => format!("Your progress has not been saved to the realm for {}. It is saved when what you are doing ends.", mins(m)),
        Said::SavedAgain => "Your progress reached the realm again.".into(),
    }
}

fn mute_run(raw: &str) -> Value {
    let mut m = HomeMutes::load(Some(raw));
    let mh = [
        json!({"buildingKey": 4, "owner": "Ann"}),
        json!({"buildingKey": 4}),
        json!({"buildingKey": 9, "owner": "Bo", "mine": true}),
        json!({"buildingKey": 1, "owner": "x"}),
    ];
    let script = [
        ("home-mute-hide", json!(7), 0),
        ("home-mute-hide", json!(7), 0),
        ("home-mute-hide", json!(7), 1),
        ("home-mute-hide", json!(7), 2),
        ("home-mute-show", json!(7), 0),
        ("other", json!(7), 0),
        ("home-mute-hide", json!("a"), 3),
        ("home-mute-show", json!("a"), 3),
    ];
    let mut stored = Some(raw.to_string());
    let mut out = vec![];
    for (verb, map, h) in script {
        let h = Some(&mh[h]);
        let r = m.press(verb, &map, h);
        let wrote = r.is_some_and(|(changed, _)| changed);
        if wrote {
            stored = Some(m.to_text());
        }
        out.push(json!([
            verb,
            map,
            h,
            r.is_some(),
            wrote,
            m.muted(&map, h),
            m.rows(h, &map),
            m.decor_shown_here(true, &map, h),
            stored
        ]));
    }
    json!(out)
}

fn clock_run() -> Value {
    let mut log: Vec<String> = vec![];
    let (mut last, mut gate_open, mut stands, mut lost, mut now) = (0.0, true, false, false, 0.0);
    let mut clock = CheckpointClock::default();
    let mut notice = UnsavedNotice::default();
    let state = |lost| SaveState { saved_at: 0.0, missed_since: None, busy: false, lost };
    let script: [(&str, f64); 15] = [
        ("frame", 1000.0),
        ("ask", 0.0),
        ("frame", 2000.0),
        ("stand", 0.0),
        ("shut", 0.0),
        ("frame", 3000.0),
        ("open", 0.0),
        ("frame", 4000.0),
        ("frame", 5000.0),
        ("frame", 304000.0),
        ("seatLost", 0.0),
        ("lose", 0.0),
        ("seatLost", 0.0),
        ("ask", 0.0),
        ("frame", 700000.0),
    ];
    for (op, t) in script {
        if op == "frame" {
            now = t;
        }
        let checkpoint = |log: &mut Vec<String>, last: &mut f64| {
            log.push("cp".into());
            if gate_open {
                *last = now;
            }
        };
        match op {
            "frame" => {
                match clock.frame(stands, t, last) {
                    FrameDo::Asked => {
                        let was = last;
                        if !lost {
                            checkpoint(&mut log, &mut last);
                        }
                        clock.asked_done(true, lost, last != was);
                    }
                    FrameDo::Periodic => {
                        log.push("idle".into());
                        checkpoint(&mut log, &mut last);
                    }
                    FrameDo::Nothing => {}
                }
                if notice.heard(state(lost), t).is_some() {
                    log.push("say".into());
                }
            }
            "ask" => clock.ask(),
            "stand" => stands = true,
            "shut" => gate_open = false,
            "open" => gate_open = true,
            "seatLost" => {
                if seat_lost_checkpoint(stands, true, lost) {
                    checkpoint(&mut log, &mut last);
                }
            }
            "lose" => lost = true,
            _ => {}
        }
        log.push(format!("{op}:{}", last as i64));
    }
    json!(log)
}

fn unsaved_run() -> Value {
    let mut s = SaveState::default();
    let mut w = UnsavedNotice::default();
    let mut lost = false;
    let steps: [(f64, Value); 12] = [
        (1000.0, json!({})),
        (300000.0, json!({})),
        (400000.0, json!({})),
        (600000.0, json!({})),
        (600001.0, json!({"busy": true})),
        (900000.0, json!({"busy": true})),
        (900000.0, json!({"missedSince": 5})),
        (1200000.0, json!({"missedSince": 5, "busy": true})),
        (1300000.0, json!({"savedAt": 1250000, "missedSince": null, "busy": false})),
        (1400000.0, json!({})),
        (1600000.0, json!({"lost": "x"})),
        (2000000.0, json!({"lost": null})),
    ];
    let mut out = vec![];
    for (t, ch) in steps {
        if let Some(v) = ch.get("savedAt") {
            s.saved_at = v.as_f64().unwrap_or(0.0);
        }
        if let Some(v) = ch.get("missedSince") {
            s.missed_since = v.as_f64();
        }
        if let Some(v) = ch.get("busy") {
            s.busy = v.as_bool().unwrap_or(false);
        }
        if let Some(v) = ch.get("lost") {
            lost = !v.is_null();
        }
        s.lost = lost;
        let said: Vec<String> = w.heard(s, t).map(said_text).into_iter().collect();
        out.push(json!([n(t), {"savedAt": n(s.saved_at), "missedSince": s.missed_since.map(n), "busy": s.busy, "lost": lost}, said]));
    }
    json!(out)
}

fn save_soon_run() -> Value {
    let mut s = SaveSoon::default();
    let (mut queue, mut saves) = (0i64, 0);
    let mut out = vec![];
    for w in
        ["changed", "changed", "run", "ready", "run", "changed", "changed", "run", "run", "ready", "changed", "run"]
    {
        let before = queue;
        match w {
            "changed" => queue += i64::from(s.changed()),
            "ready" => queue += i64::from(s.ready()),
            _ if queue > 0 => {
                queue -= 1;
                if s.run() {
                    saves += 1;
                }
            }
            _ => {}
        }
        out.push(json!([w, queue - before, saves, s.due]));
    }
    json!(out)
}

fn sync_row(v: &Value) -> SyncRow {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    SyncRow {
        id: s("id").unwrap_or_default(),
        store: match v["store"].as_str() {
            Some("prefs") => Store::Prefs,
            Some("settings") => Store::Settings,
            _ => Store::Mods,
        },
        section: s("section"),
        vendor: s("vendor"),
        key: s("key").unwrap_or_default(),
        online: v["online"].clone(),
        offline: v["offline"].clone(),
        same: v["same"].as_bool().unwrap_or(false),
    }
}

fn row_json(r: &SyncRow) -> Value {
    let mut m = serde_json::Map::new();
    m.insert("id".into(), json!(r.id));
    m.insert("store".into(), json!(r.store.word()));
    if let Some(s) = &r.section {
        m.insert("section".into(), json!(s));
    }
    if let Some(s) = &r.vendor {
        m.insert("vendor".into(), json!(s));
    }
    m.insert("key".into(), json!(r.key));
    m.insert("online".into(), r.online.clone());
    m.insert("offline".into(), r.offline.clone());
    m.insert("same".into(), json!(r.same));
    Value::Object(m)
}

#[test]
fn online_match_js() {
    let cases = common::load("online");
    let forced: Vec<(String, bool)> = cases
        .iter()
        .find(|c| c.func == "forcedPrefs")
        .and_then(|c| c.out.as_ref().ok())
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|e| (e[0].as_str().unwrap_or("").to_string(), e[1].as_bool().unwrap_or(false))).collect())
        .unwrap_or_default();
    let prefs = Prefs { forced: forced.clone(), ..Prefs::default() };
    common::run("online", |f, a| {
        let h = arg(a, 0);
        Some(Ok(match f {
            "homeRetryMs" => n(homes::home_retry_ms(common::f(&a[0]))),
            "homeCandidate" => json!(homes::home_candidate(h.unwrap_or(&Value::Null))),
            "homePurchasable" => json!(homes::home_purchasable(h.unwrap_or(&Value::Null), false, a[1].as_bool()?)),
            "homeSceneOf" => match homes::home_scene_of(a[0].as_str().unwrap_or("")) {
                Some((m, k)) => json!({"mapId": n(m), "buildingKey": n(k)}),
                None => Value::Null,
            },
            "homeSceneName" => json!(homes::home_scene_name(common::f(&a[0]), common::f(&a[1]))),
            "homeRefund" => n(homes::home_refund(h)),
            "homeSaleOffer" => n(homes::home_sale_offer(h.unwrap_or(&Value::Null), arg(a, 1))),
            "homeTownBlocks" => n(homes::home_town_blocks(h.unwrap_or(&Value::Null))),
            "homeFootprintM2" => n(homes::home_footprint_m2(h.unwrap_or(&Value::Null), common::f(&a[1]))),
            "homeDoorAnswer" => json!(homes::home_door_answer(h, a[1].as_bool()?, a[2].as_bool()?).word()),
            "homeOutsideKept" => json!(homes::home_outside_kept(h)),
            "homeStationsServe" => json!(homes::home_stations_serve(h)),
            "homeVotable" => json!(homes::home_votable(h)),
            "homeVoteRows" => json!(homes::home_vote_rows(h)),
            "homeVoteChoices" => {
                json!(homes::home_vote_choices(h).iter().map(|(c, v)| json!([c, v])).collect::<Vec<_>>())
            }
            "homeVotePressable" => json!(homes::home_vote_pressable(h, common::f(&a[1]))),
            "hallManaged" => json!([homes::hall_entry_turnable(h), homes::hall_sellable(h), homes::hall_managed(h)]),
            "homeVisitorRows" => rows(homes::home_visitor_rows(h, door_of(a[1].as_str()?), common::f(&a[2]))),
            "homeVoteOfVerb" => json!(homes::home_vote_of_verb(a[0].as_str()?)),
            "rows" => json!({"buy": homes::BUY_ROWS, "owner": homes::OWNER_ROWS}),
            "homeHallBuyRow" => json!(homes::home_hall_buy_row(h)),
            "homeDoorPrompt" => {
                let o = &a[0];
                json!(homes::home_door_prompt(Press {
                    door: door_of(o["door"].as_str()?),
                    mode: o["mode"].as_str()?,
                    price: common::f(&o["price"]),
                    declined: o["declined"].as_bool()?,
                    asked: o["asked"].as_bool()?,
                    is_bash: o["isBash"].as_bool()?,
                    hall_menu: o["hallMenu"].as_bool()?,
                }))
            }
            "checkpointLanded" => json!(homes::checkpoint_landed(h)),
            "muteRun" => mute_run(a[0].as_str()?),
            "muteCap" => {
                let mut m = HomeMutes::default();
                for i in 0..505 {
                    m.set(&json!(1), Some(&json!({"buildingKey": i + 1, "owner": "o"})), true);
                }
                json!(m.keys[..2])
            }
            "muteLoad" => {
                let mut m = HomeMutes::load(a[0].as_str());
                m.set(&json!(1), Some(&json!({"buildingKey": 2})), true);
                json!(m.to_text())
            }
            "checkpointAllowed" => {
                let o = &a[0];
                let b = |k: &str| o.get(k) == Some(&Value::Bool(true));
                json!(checkpoint_allowed(Gate {
                    online: b("online"),
                    spawned: b("spawned"),
                    seat_out: b("seatOut"),
                    duel: b("duel"),
                    walk_waiting: b("walkWaiting"),
                    realm: b("realm"),
                }))
            }
            "checkpointDue" => json!(checkpoint_due(common::f(&a[0]), common::f(&a[1]))),
            "saveSoon" => save_soon_run(),
            "clock" => clock_run(),
            "unsaved" => unsaved_run(),
            "unsavedText" => json!([
                said_text(Said::Unsaved(1)),
                said_text(Said::Unsaved(7)),
                said_text(Said::NotSent(1)),
                said_text(Said::SavedAgain)
            ]),
            "hasStranded" => {
                let mut st = MemStorage::default();
                st.set_item("dagger.realm.stranded.c1.at", "5");
                json!(stranded::has_stranded(&st, a[0].as_str()?))
            }
            "forcedPrefs" => json!(forced.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()),
            "syncPlan" => {
                let settings = Settings::load(a[0].as_str(), false);
                let (store, _) = ModStore::load(a[1].as_str());
                let off = a[2].clone();
                let get = move |k: &str| off.get(k).cloned().unwrap_or(Value::Null);
                let plan = sync::online_sync_plan(false, &prefs, &get, &settings, &store)?;
                json!(plan.iter().map(row_json).collect::<Vec<_>>())
            }
            "syncPlanOnline" => {
                let st = ModStore::default();
                json!(sync::online_sync_plan(true, &prefs, &|_| Value::Null, &Settings::load(None, false), &st)
                    .map(|_| 0))
            }
            "syncRecord" => {
                let plan: Vec<SyncRow> = a[0].as_array()?.iter().map(sync_row).collect();
                let last = sync::last_online_sync(a[1].as_str());
                json!(sync::online_sync_record(&plan, last.as_ref(), 12345.0))
            }
            "lastOnlineSync" => json!(sync::last_online_sync(a[0].as_str())),
            _ => return None,
        }))
    });
}

#[test]
fn undo_rows_pass_over_bad_ones() {
    let rec = sync::last_online_sync(Some(
        r#"{"rows":[{"store":"prefs","key":"a"},{"store":"x","key":"b"},{"store":"mods","key":3},null]}"#,
    ));
    let rec = rec.unwrap_or_default();
    assert_eq!(sync::undo_rows(&rec).len(), 1);
}
