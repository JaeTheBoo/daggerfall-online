//! The society rules against the JS: every case in conformance/fixtures/society.
//! Run `node conformance/run-all.mjs` first (the fixtures are written by the JS, not kept in git).

use dfo_sheet::jsval::{value_to_js_string, JsNum};
use dfo_society::automap::{automap_water_level, Aabb, AutomapModel, Discovery, Entry};
use dfo_society::guild_law::*;
use dfo_society::guild_rank::*;
use dfo_society::guild_shop::*;
use dfo_society::lw_seed::*;
use dfo_society::party_map::{PartyMapSender, SendInput, AMAP_RESYNC_MS, AMAP_SEND_MS};
use dfo_society::party_scale::*;
use dfo_society::regard::{regard_day_of, regard_standing, Entries, Relations};
use dfo_society::social::*;
use dfo_society::talk::*;
use dfo_society::talk_text::*;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn text(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society").join(name);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("{name} missing: run `node conformance/run-all.mjs` in client-rs first"))
}

fn must(name: &str) -> Value {
    serde_json::from_str(&text(name)).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry.
fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        Value::String(s) if s == "-0" => -0.0,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

/// Two JSON values equal as the JS sees them: numbers by value (0 and -0 alike), objects by keys.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}

// ─── GUILD LAW ────────────────────────────────────────────────────────────────────────────────────────────────────────

fn powers_json(p: &Powers) -> Value {
    Value::Object(p.iter().map(|(k, r)| ((*k).to_string(), json!(r))).collect())
}

#[test]
fn guild_law_cases() {
    let j = must("guild_law.json");
    for c in j["rankOk"].as_array().unwrap() {
        let nn = if c["n"].is_null() { 8.0 } else { n(&c["n"]) };
        assert_eq!(guild_rank_ok(&c["r"], nn), c["ok"].as_bool().unwrap(), "{c}");
    }
    for c in j["counts"].as_array().unwrap() {
        assert_eq!(guild_rank_count(&c["raw"]), c["n"].as_i64().unwrap(), "{c}");
    }
    for c in j["powers"].as_array().unwrap() {
        let got = powers_json(&guild_powers_of(&c["raw"], c["n"].as_i64().unwrap()));
        assert!(same(&got, &c["out"]), "{c} got {got}");
    }
    for c in j["editOut"].as_array().unwrap() {
        let got = guild_powers_edit_of(&c["raw"], n(&c["n"]))
            .map(|v| Value::Object(v.into_iter().map(|(k, r)| (k, json!(r))).collect()))
            .unwrap_or(Value::Null);
        assert!(same(&got, &c["out"]), "{c} got {got}");
    }
    let own = guild_powers_of(&json!({ "invite": [2, 3], "withdraw": [1] }), 6);
    let tables = [None, Some(&own)];
    for c in j["may"].as_array().unwrap() {
        let t = tables[c["t"].as_u64().unwrap() as usize];
        let rank = c["rank"].as_i64().unwrap();
        let p = s(&c["p"]).unwrap();
        assert_eq!(guild_may(rank, p, t), c["may"].as_bool().unwrap(), "{c}");
        if rank == 0 {
            assert_eq!(json!(guild_power_ranks(p, t)), c["ranks"], "{c}");
        }
    }
    for c in j["moves"].as_array().unwrap() {
        let t = tables[c["t"].as_u64().unwrap() as usize];
        let g = |k: &str| c[k].as_i64().unwrap();
        assert_eq!(guild_may_move(g("a"), g("f"), g("to"), t, g("n")), c["ok"].as_bool().unwrap(), "{c}");
    }
    for c in j["nameOut"].as_array().unwrap() {
        let name = s(&c["raw"]).and_then(guild_name_of);
        assert_eq!(name.as_deref(), s(&c["name"]), "{c}");
        let raw = if c["raw"].is_null() { String::new() } else { value_to_js_string(&c["raw"]) };
        assert_eq!(guild_name_key(&raw), s(&c["key"]).unwrap(), "{c}");
    }
    for c in j["tagOut"].as_array().unwrap() {
        assert_eq!(s(&c["raw"]).and_then(guild_tag_of).as_deref(), s(&c["tag"]), "{c}");
        assert_eq!(s(&c["raw"]).and_then(guild_tag_text).as_deref(), s(&c["text"]), "{c}");
    }
    for c in j["rankNames"].as_array().unwrap() {
        assert_eq!(guild_rank_names_of(&c["raw"]).map(|v| json!(v)).unwrap_or(Value::Null), c["out"], "{c}");
    }
    for c in j["rename"].as_array().unwrap() {
        let at = c["at"].as_f64();
        assert_eq!(guild_rename_at(at), c["when"].as_f64(), "{c}");
        assert_eq!(guild_rename_open(at, n(&c["now"])), c["open"].as_bool().unwrap(), "{c}");
    }
    for c in j["gold"].as_array().unwrap() {
        assert_eq!(guild_gold_ok(&c["n"]), c["ok"].as_bool().unwrap(), "{c}");
    }
}

// ─── GUILD SHOP ───────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn guild_shop_law() {
    let j = must("guild_shop.json");
    let wares: Vec<Value> = GUILD_SHOP_WARES
        .iter()
        .map(|w| {
            let mut o = json!({ "key": w.key, "kind": w.kind, "payer": w.payer, "price": w.price });
            for (k, v) in [("bit", w.bit.map(i64::from)), ("max", w.max), ("model", w.model)] {
                if let Some(v) = v {
                    o[k] = json!(v);
                }
            }
            o
        })
        .collect();
    assert_eq!(json!(wares), j["wares"]);
    assert_eq!(json!(guild_shop_keys()), j["keys"]);
    assert_eq!(json!(guild_furniture_models()), j["models"]);
    assert_eq!(json!(GUILD_LOGO_BODY_MAX), j["bodyMax"]);
    for c in j["of"].as_array().unwrap() {
        assert_eq!(s(&c["key"]).and_then(guild_ware_of).map(|w| w.key), s(&c["ware"]), "{c}");
    }
    for c in j["held"].as_array().unwrap() {
        assert_eq!(json!(guild_wares_held(c["bits"].as_f64())), c["keys"], "{c}");
    }
    for c in j["modelsOf"].as_array().unwrap() {
        assert_eq!(guild_ware_of_model(c["model"].as_f64()).map(|w| w.key), s(&c["ware"]), "{c}");
    }
    for c in j["room"].as_array().unwrap() {
        let w = guild_ware_of(s(&c["key"]).unwrap()).unwrap();
        assert_eq!(guild_ware_room(w, n(&c["owned"])), c["ok"].as_bool().unwrap(), "{c}");
    }
    for c in j["urls"].as_array().unwrap() {
        assert_eq!(guild_logo_url(s(&c["base"]), s(&c["id"])).as_deref(), s(&c["url"]), "{c}");
    }
    for c in j["paths"].as_array().unwrap() {
        assert_eq!(s(&c["p"]).and_then(guild_logo_path_of), s(&c["id"]), "{c}");
    }
    for c in j["shapes"].as_array().unwrap() {
        let m = &c["meta"];
        let meta = (!m.is_null()).then(|| LogoMeta {
            error: !m["error"].is_null(),
            format: s(&m["format"]).unwrap_or("").to_string(),
            w: m["w"].as_f64().unwrap_or(f64::NAN),
            h: m["h"].as_f64().unwrap_or(f64::NAN),
        });
        let got = match guild_logo_shape_of(meta.as_ref(), n(&c["bytes"])) {
            Ok((t, side)) => json!({ "type": t, "side": side }),
            Err(e) => json!({ "error": e }),
        };
        assert!(same(&got, &c["out"]), "{c} got {got}");
    }
}

// ─── GUILD RANKS ──────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn guild_ranks() {
    let j = must("guild_rank.json");
    assert!(same(&json!(RANK_REQ_REPUTATION), &j["rep"]));
    assert!(same(&json!(RANK_REQ_SKILL_HIGH), &j["high"]));
    assert!(same(&json!(RANK_REQ_SKILL_LOW), &j["low"]));
    for (g, want) in GUILDS.iter().zip(j["guilds"].as_array().unwrap()) {
        let got =
            json!({ "name": g.name, "factionId": g.faction_id, "skills": g.skills, "neverExpels": g.never_expels });
        assert_eq!(&got, want);
    }
    for c in j["days"].as_array().unwrap() {
        let d = &c["date"];
        let date = GameDate { year: n(&d["year"]), month: n(&d["month"]), day: n(&d["day"]) };
        assert_eq!(day_since_zero(date), n(&c["since"]), "{c}");
        let last = JsNum::from_value(&c["last"]).num();
        assert_eq!(review_days_left(last, date), n(&c["left"]), "{c}");
    }
    for c in j["ranks"].as_array().unwrap() {
        let g = guild_named(s(&c["guild"]).unwrap()).unwrap();
        let values: Vec<f64> = c["skills"].as_array().unwrap().iter().map(n).collect();
        let skill = |id: i64| g.skills.iter().position(|&x| x == id).map_or(0.0, |i| values[i]);
        let rep = c["rep"].as_f64().unwrap_or(0.0);
        assert_eq!(calculate_new_rank(g, rep, skill), c["rank"].as_i64().unwrap(), "{c}");
        let (high, low) = num_high_low_skills(g, c["r"].as_u64().unwrap() as usize, skill);
        assert_eq!(json!({ "high": high, "low": low }), c["hl"], "{c}");
    }
}

// ─── PARTY SCALE ──────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn party_scale_law() {
    let j = must("party_scale.json");
    for c in j["sizes"].as_array().unwrap() {
        let x = n(&c["n"]);
        assert_eq!(party_size_of(x), n(&c["size"]), "{c}");
        assert_eq!(party_toughness(x), n(&c["tough"]), "{c}");
        assert_eq!(party_damage_factor(x), n(&c["dmg"]), "{c}");
        assert_eq!(party_extra_foes(x), n(&c["extra"]), "{c}");
        assert_eq!(json!(party_group_members(&[11, 12, 13], x)), c["members"], "{c}");
        assert_eq!(json!(party_group_members::<i64>(&[], x)), c["none"], "{c}");
    }
    for run in j["runs"].as_array().unwrap() {
        let x = n(&run["n"]);
        let (mut foe, mut victim) = (FoeCarry::default(), 0.0);
        for st in run["steps"].as_array().unwrap() {
            let a = n(&st["amount"]);
            let got = match s(&st["kind"]).unwrap() {
                "lose" => party_foe_loses(Some(&mut foe.lose), a, x),
                "heal" => party_foe_heals(Some(&mut foe.heal), a, x),
                "hit" => party_foe_hits(a, x, Some(&mut victim)),
                _ => party_foe_hits(a, x, None),
            };
            assert_eq!(got, n(&st["got"]), "{st}");
        }
    }
    for steps in j["fights"].as_array().unwrap() {
        let mut f = Fighters::default();
        for st in steps.as_array().unwrap() {
            let who = match s(&st["who"]).unwrap() {
                "me" => Striker::Me,
                w => Striker::Peer(w.to_string()),
            };
            f.note(who, n(&st["now"]));
            let at = n(&st["at"]);
            // the JS asks foeFighters first, which forgets the stale; the other two read after it
            assert_eq!(f.count(at), n(&st["n"]), "{st}");
            assert_eq!(f.count_up_to(at, 40.0), n(&st["upTo"]), "{st}");
            let names: Vec<String> = f
                .strikers(at, 3)
                .into_iter()
                .map(|w| match w {
                    Striker::Me => "me".to_string(),
                    Striker::Peer(p) => p,
                })
                .collect();
            assert_eq!(json!(names), st["strikers"], "{st}");
        }
    }
}

// ─── PARTY MAP ────────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn party_map_sender() {
    let j = must("party_map.json");
    for run in j["runs"].as_array().unwrap() {
        let mut sender = PartyMapSender::new(AMAP_SEND_MS, run["max"].as_u64().unwrap() as usize, AMAP_RESYNC_MS);
        for st in run["steps"].as_array().unwrap() {
            let i = &st["input"];
            let rows: Vec<String> = serde_json::from_value(i["rows"].clone()).unwrap();
            let input = SendInput {
                active: i["active"].as_bool().unwrap(),
                in_dungeon: i["inDungeon"].as_bool().unwrap(),
                partied: i["partied"].as_bool().unwrap(),
                key: s(&i["key"]),
                visited: Some(&rows),
                now_ms: n(&i["nowMs"]),
            };
            let frame = sender.next(&input);
            let got = frame.as_ref().map_or(Value::Null, |f| json!({ "k": f.k, "r": f.r }));
            assert_eq!(got, st["frame"], "{st}");
            if st["commit"].as_bool().unwrap() {
                sender.commit(frame.as_ref().unwrap(), input.now_ms);
            }
            assert_eq!(sender.sent_count() as u64, st["sent"].as_u64().unwrap(), "{st}");
        }
    }
}

// ─── THE SOCIAL PICTURE ───────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn social_picture() {
    let j = must("social.json");
    for run in j["runs"].as_array().unwrap() {
        let blocked: Rc<RefCell<Vec<String>>> =
            Rc::new(RefCell::new(serde_json::from_value(run["blocked"].clone()).unwrap()));
        let mut st = SocialState::new(s(&run["expect"]));
        let b = blocked.clone();
        st.hears = Some(Box::new(move |a: &str| !b.borrow().iter().any(|x| x == a)));
        st.set_clock_offset(n(&run["offset"]));
        for step in run["steps"].as_array().unwrap() {
            let clock = n(&step["clock"]);
            let res: Value = if !step["f"].is_null() {
                json!(st.apply(&step["f"], clock))
            } else if let Some(acct) = s(&step["act"]["pose"]) {
                let p = step["act"]["p"].clone();
                json!(st.apply_party(acct, (!p.is_null()).then_some(p)))
            } else {
                blocked.borrow_mut().push(s(&step["act"]["block"]).unwrap().to_string());
                json!(st.refilter())
            };
            assert_eq!(res, step["res"], "{step}");
            assert_eq!(st.version, step["version"].as_u64().unwrap(), "version {step}");
            assert_eq!(st.pose_version, step["poseVersion"].as_u64().unwrap());
            assert_eq!(st.acct.as_deref(), s(&step["acct"]));
            assert_eq!(st.name.as_deref(), s(&step["name"]));
            assert_eq!(st.last_error.as_deref(), s(&step["lastError"]));
            assert!(same(&json!(st.friends), &step["friends"]), "friends {step}");
            let accts = |r: &[PendingRow]| json!(r.iter().map(|x| x.row.acct.clone()).collect::<Vec<_>>());
            assert_eq!(accts(&st.incoming), step["in"]);
            assert_eq!(accts(&st.outgoing), step["out"]);
            assert!(same(&json!(st.party), &step["party"]), "party {step} got {}", json!(st.party));
            let inv: Vec<Value> = st.invites.iter().map(|i| json!([i.party, i.got])).collect();
            assert!(same(&json!(inv), &step["invites"]), "invites {step}");
            if !step["live"].is_null() {
                let live: Vec<String> = st.live_invites(clock).into_iter().map(|i| i.party).collect();
                assert_eq!(json!(live), step["live"]);
            }
            if !step["pending"].is_null() {
                assert_eq!(json!(st.pending_count(clock)), step["pending"]);
            }
            let others: Vec<&str> = st.others().iter().map(|m| m.row.acct.as_str()).collect();
            assert_eq!(json!(others), step["others"]);
            assert_eq!(json!(st.leads()), step["leads"]);
            assert_eq!(json!(st.seats_free()), step["seats"]);
            let accts_all = ["me", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"];
            let rel: Vec<&str> = accts_all.iter().map(|a| st.relation(Some(a))).collect();
            assert_eq!(json!(rel), step["relation"]);
            let peers = ["me-p1", "me-p2", "a1-p1", "a2-p2", "a3-p1", "a5-p2", "a9-p1", "x-p9", ""];
            for (k, p) in peers.iter().enumerate() {
                let a = st.actions_for(p);
                let want = json!({ "acct": a.acct, "relation": a.relation, "canFriend": a.can_friend, "canInvite": a.can_invite,
                    "whyNotFriend": a.why_not_friend, "whyNotInvite": a.why_not_invite });
                assert_eq!(want, step["actions"][k], "actions {p} {step}");
                assert!(same(&json!([st.color_of(p), st.css_color_of(p)]), &step["colors"][k]), "colors {p}");
            }
            assert_eq!(json!(st.party_peers()), step["partyPeers"]);
        }
    }
    for c in j["ago"].as_array().unwrap() {
        assert_eq!(ago_ladder(n(&c["ms"])), s(&c["text"]).unwrap(), "{c}");
    }
    for c in j["last"].as_array().unwrap() {
        let seen = if c["seen"].is_null() { None } else { Some(n(&c["seen"])) };
        assert_eq!(last_online_text(c["online"].as_bool().unwrap(), seen, n(&c["now"])), s(&c["text"]).unwrap());
    }
    for c in j["notes"].as_array().unwrap() {
        let o = &c["note"];
        let note = Note {
            code: s(&o["code"]).unwrap().into(),
            acct: s(&o["acct"]).map(Into::into),
            name: s(&o["name"]).map(Into::into),
        };
        assert_eq!(note_text(Some(&note), Some("me")), s(&c["text"]).unwrap(), "{c}");
    }
    assert_eq!(note_text(None, None), s(&j["nullNote"]).unwrap());
}

// ─── TALK ─────────────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn talk_rules() {
    let j = must("talk.json");
    for c in j["dirs"].as_array().unwrap() {
        assert_eq!(direction_hint(n(&c[0]), n(&c[1])), s(&c[2]).unwrap(), "{c}");
    }
    for c in j["keys"].as_array().unwrap() {
        let g = |k: &str| c[k].as_i64().unwrap() as i32;
        assert_eq!(make_building_key(g("x"), g("y"), g("r")), c["key"].as_i64().unwrap());
    }
    for c in j["knows"].as_array().unwrap() {
        let g = |k: &str| c[k].as_u64().unwrap();
        let got = npc_knows_about_item(g("seed") as u32, g("key") as u32, g("group") as usize, g("q") as usize);
        assert_eq!(got, c["knows"].as_bool().unwrap(), "{c}");
    }
    for c in j["tone"].as_array().unwrap() {
        assert_eq!(
            i64::from(tone_taste(c["t"].as_i64().unwrap(), c["g"].as_i64().unwrap())),
            c["taste"].as_i64().unwrap(),
            "{c}"
        );
    }
    for c in j["tiers"].as_array().unwrap() {
        let ask = ReactionAsk {
            personality: n(&c["personality"]),
            npc_seed: c["npcSeed"].as_u64().unwrap() as u32,
            social_group: c["socialGroup"].as_i64().unwrap(),
            question_index: c["questionIndex"].as_i64().unwrap(),
            tone_index: c["toneIndex"].as_u64().unwrap() as usize,
            skill_value: n(&c["skillValue"]),
        };
        let mut session: Option<[f64; 3]> = serde_json::from_value(c["session"].clone()).unwrap();
        let (tier, tally) = reaction_tier_012(ask, session.as_mut(), n(&c["roll"]));
        assert_eq!(u64::from(tier), c["tier"].as_u64().unwrap(), "{c}");
        assert_eq!(json!(tally.into_iter().collect::<Vec<_>>()), c["tallies"], "{c}");
        assert!(same(&json!(session), &c["after"]), "{c}");
    }
    for c in j["where"].as_array().unwrap() {
        let p3 = |v: &Value| [n(&v[0]), n(&v[1]), n(&v[2])];
        let tier = c["tier"].as_u64().map(|t| t as u8);
        let w = where_is_answer(
            p3(&c["p"]),
            c["b"]["buildingKey"].as_u64().unwrap_or(0) as u32,
            p3(&c["b"]["position"]),
            n(&c["personality"]),
            c["seed"].as_u64().unwrap() as u32,
            c["g"].as_u64().unwrap() as usize,
            tier,
        );
        let o = &c["out"];
        assert_eq!(w.text_id, o["textId"].as_i64(), "{c}");
        assert_eq!(w.direction, s(&o["direction"]).unwrap(), "{c}");
        assert_eq!(u64::from(w.tier), o["tier"].as_u64().unwrap(), "{c}");
        assert_eq!(w.knows, o["knows"].as_bool().unwrap(), "{c}");
    }
    for c in j["hints"].as_array().unwrap() {
        let (reveal, id) = building_hint(n(&c["r"]), c["inside"].as_bool().unwrap());
        assert_eq!(json!({ "reveal": reveal, "textId": id }), c["out"], "{c}");
    }
    let cats: Vec<Value> = TOPIC_CATEGORIES.iter().map(|(t, c)| json!([t, c])).collect();
    assert_eq!(json!(cats), j["categories"]);
}

#[test]
fn talk_compass() {
    let j = must("talk.json");
    let list: Vec<ListedBuilding> = j["list"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| ListedBuilding {
            building_key: b["buildingKey"].as_i64().unwrap(),
            position: [n(&b["position"][0]), n(&b["position"][1]), n(&b["position"][2])],
        })
        .collect();
    for c in j["compass"].as_array().unwrap() {
        let player = (!c["player"].is_null()).then(|| [n(&c["player"][0]), n(&c["player"][1]), n(&c["player"][2])]);
        let got = building_compass_direction(
            &list,
            player,
            c["inside"].as_bool().unwrap(),
            c["current"].as_i64().unwrap(),
            c["key"].as_i64().unwrap(),
        );
        assert_eq!(got, s(&c["out"]).unwrap(), "{c}");
    }
}

// ─── LIVING WORLD SEEDS ───────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn living_world_seeds() {
    let j = must("lw_seed.json");
    for c in j["hashes"].as_array().unwrap() {
        let parts: Vec<f64> = c["parts"].as_array().unwrap().iter().map(n).collect();
        assert_eq!(f64::from(hash32(&parts)), n(&c["h"]), "{c}");
        assert_eq!(f64::from(lw_seed(&parts)), n(&c["lw"]), "{c}");
        assert_eq!(lw_roll(&parts), n(&c["roll"]), "{c}");
        let mut g = lw_rng(&parts);
        for d in c["draws"].as_array().unwrap() {
            assert_eq!(g.next_f64(), n(d), "{c}");
        }
    }
    for c in j["rngs"].as_array().unwrap() {
        let mut g = SeededRng::new(c["s"].as_u64().unwrap() as u32);
        let list: Vec<String> = serde_json::from_value(c["list"].clone()).unwrap();
        let weights: Vec<(String, f64)> =
            c["weights"].as_array().unwrap().iter().map(|e| (s(&e[0]).unwrap().to_string(), n(&e[1]))).collect();
        for d in c["draws"].as_array().unwrap() {
            assert_eq!(roll_int(&mut g, n(&c["lo"]), n(&c["hi"])), n(&d["int"]), "{c}");
            assert_eq!(pick_of(&mut g, &list).map(String::as_str), s(&d["of"]), "{c}");
            assert_eq!(pick_weighted(&mut g, &weights).map(String::as_str), s(&d["w"]), "{c}");
        }
    }
    for c in j["texts"].as_array().unwrap() {
        assert_eq!(f64::from(text_seed(s(&c["s"]).unwrap())), n(&c["h"]), "{c}");
    }
}

// ─── REGARDS ──────────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn regards() {
    let raw = text("regard.json");
    let j: Value = serde_json::from_str(&raw).unwrap();
    for c in j["standing"].as_array().unwrap() {
        assert_eq!(regard_standing(n(&c["r"])), s(&c["s"]).unwrap(), "{c}");
    }
    for c in j["days"].as_array().unwrap() {
        assert_eq!(regard_day_of(n(&c["m"])), n(&c["d"]), "{c}");
    }
    // the people's order matters (a crowd past the cap trims by it): read each snapshot's keys in written order
    #[derive(serde::Deserialize)]
    struct Step {
        people: Option<Entries>,
    }
    #[derive(serde::Deserialize)]
    struct Run {
        steps: Vec<Step>,
    }
    #[derive(serde::Deserialize)]
    struct All {
        runs: Vec<Run>,
    }
    let ordered: All = serde_json::from_str(&raw).unwrap();
    for (run, oruns) in j["runs"].as_array().unwrap().iter().zip(&ordered.runs) {
        // the record as the JS wrote it, so its people keep their order
        let mut rel = s(&run["record"]).map_or_else(Relations::default, Relations::from_record_json);
        for (st, ost) in run["steps"].as_array().unwrap().iter().zip(&oruns.steps) {
            let id = s(&st["id"]).unwrap();
            let day = n(&st["day"]);
            let amount = (!st["amount"].is_null()).then(|| n(&st["amount"]));
            let got = match s(&st["op"]).unwrap() {
                "note" => json!(rel.note(id, s(&st["kind"]).unwrap(), day, amount)),
                "inherit" => json!(rel.inherit(id, amount.unwrap(), day)),
                "seen" => {
                    rel.seen(id, day);
                    Value::Null
                }
                _ => {
                    let deed = rel.deed_day(id, s(&st["kind"]).unwrap());
                    json!([rel.regard(id, day), rel.standing(id, day), rel.known(id), deed])
                }
            };
            assert!(same(&got, &st["got"]), "{st} got {got}");
            if let Some(want) = &ost.people {
                let mine = rel.snapshot_people();
                let keys: Vec<&str> = mine.iter().map(|(k, _)| k.as_str()).collect();
                let wkeys: Vec<&str> = want.0.iter().map(|(k, _)| k.as_str()).collect();
                assert_eq!(keys, wkeys, "order at {st}");
                for ((_, m), (_, w)) in mine.iter().zip(&want.0) {
                    assert!(same(&Value::Object(m.clone()), w), "{st}: {m:?} vs {w}");
                }
            }
        }
    }
}

// ─── AUTOMAP ──────────────────────────────────────────────────────────────────────────────────────────────────────────

/// The host's rows as `buildAutomapModel` takes them: a row without a key or a readable box is left out.
fn entry_of(e: &Value) -> Option<Entry> {
    let key = s(&e["key"])?.to_string();
    let a = &e["aabb"];
    let six: Vec<f64> = match a {
        Value::Array(v) if v.len() == 6 => v.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect(),
        Value::Object(_) => {
            a["min"].as_array()?.iter().chain(a["max"].as_array()?).map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
        }
        _ => return None,
    };
    let aabb = Aabb::from_six(six.try_into().ok()?)?;
    let i = |k: &str| e[k].as_i64().unwrap_or(-1);
    Some(Entry {
        key,
        aabb,
        block_index: i("blockIndex"),
        block_name: s(&e["blockName"]).unwrap_or("").to_string(),
        element_index: i("elementIndex"),
        model_index: i("modelIndex"),
        water_level: None,
    })
}

#[test]
fn automap_model() {
    let j = must("automap.json");
    for run in j["runs"].as_array().unwrap() {
        let m = AutomapModel::new(run["entries"].as_array().unwrap().iter().filter_map(entry_of).collect());
        let rows: Vec<Value> =
            m.rows.iter().map(|r| json!([r.key, r.block_index, r.element_index, r.model_index])).collect();
        assert_eq!(json!(rows), run["rows"]);
        assert_eq!(json!(m.block_names), run["blockNames"]);
        for p in run["points"].as_array().unwrap() {
            let pt = [n(&p["p"][0]), n(&p["p"][1]), n(&p["p"][2])];
            let q: Vec<&str> = m.query_point(pt, 0.05).iter().map(|r| r.key.as_str()).collect();
            assert_eq!(json!(q), p["q"], "{p}");
            assert_eq!(m.resolve_at(pt, 0.05).map(|r| r.key.as_str()), s(&p["at"]), "{p}");
        }
        let set = |v: &Value| v.as_array().unwrap().iter().map(|x| s(x).unwrap().to_string()).collect();
        let rec = Discovery { revealed: set(&run["revealed"]), visited_this_run: set(&run["visited"]) };
        let (a, b, c) = m.partition(&rec);
        let keys = |v: Vec<&Entry>| v.into_iter().map(|r| r.key.clone()).collect::<Vec<_>>();
        assert_eq!(json!([keys(a), keys(b), keys(c)]), run["part"]);
        assert_eq!(m.explored_percentage(&rec), n(&run["explored"]));
        let names = m.block_names.clone();
        let mut extra = names.clone();
        extra.push(Some("X".into()));
        let mut first = names.clone();
        if let Some(f) = first.first_mut() {
            *f = Some("Z".into());
        }
        let saved = [Some(names.clone()), Some(extra), Some(names.clone()), None, Some(first)];
        let got: Vec<bool> = saved.iter().map(|s| m.restore_matches_layout(s.as_deref())).collect();
        assert_eq!(json!(got), run["matches"]);
    }
    for c in j["water"].as_array().unwrap() {
        assert!(same(&json!(automap_water_level(c["w"].as_f64())), &c["y"]), "{c}");
    }
}

// ─── TALK TEXT ────────────────────────────────────────────────────────────────────────────────────────────────────────

struct OneRecord(Vec<TextToken>);
impl TextRecords for OneRecord {
    fn random_tokens(&self, record: i64) -> Option<Vec<TextToken>> {
        (record == 7).then(|| self.0.clone())
    }
}

#[test]
fn talk_text() {
    let j = must("talk_text.json");
    let values: Vec<(String, Option<String>)> = serde_json::from_value(j["values"].clone()).unwrap();
    let value_of = |asked: &mut Vec<String>, name: &str| {
        let (k, v) = values.iter().find(|(k, _)| k == name)?;
        asked.push(k.clone());
        Some(v.clone().unwrap_or_default())
    };
    for c in j["macros"].as_array().unwrap() {
        let mut tokens: Vec<TextToken> =
            c["before"].as_array().unwrap().iter().map(|t| TextToken { text: s(t).map(str::to_string) }).collect();
        let original = tokens.clone();
        let mut asked = Vec::new();
        expand_talk_macros(&mut tokens, |name| value_of(&mut asked, name));
        let out: Vec<Option<&str>> = tokens.iter().map(|t| t.text.as_deref()).collect();
        assert_eq!(json!(out), c["out"], "{c}");
        assert_eq!(json!(asked), c["asked"], "{c}");
        assert_eq!(tokens_to_string(&tokens, false), s(&c["joined"]).unwrap(), "{c}");
        assert_eq!(tokens_to_string(&tokens, true), s(&c["spaced"]).unwrap(), "{c}");
        let spoken: Vec<Option<String>> = tokens.iter().map(|t| t.text.as_deref().map(speakable)).collect();
        assert_eq!(json!(spoken), c["spoken"], "{c}");
        let whole = expand_random_text_record(&OneRecord(original), 7, |name| value_of(&mut Vec::new(), name));
        assert_eq!(whole, speakable(s(&c["joined"]).unwrap()), "{c}");
    }
}
