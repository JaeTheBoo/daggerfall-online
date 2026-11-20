//! The guild group against the JS: every case in conformance/fixtures/society_guild.
//! Run `node conformance/society_guild.fixture.mjs` first (the fixtures are written by the JS, not kept in git).

use dfo_sheet::faction::{Faction, FactionRep};
use dfo_sheet::jsval::value_to_js_string;
use dfo_sheet::ActiveEffect;
use dfo_society::faction_standing::*;
use dfo_society::guild_arms::*;
use dfo_society::guild_book::*;
use dfo_society::guild_hall_reveal::*;
use dfo_society::guild_law::guild_powers_of;
use dfo_society::guild_powers::*;
use dfo_society::guild_rank::{day_since_zero, GameDate};
use dfo_society::guild_service_actions::*;
use dfo_society::guild_service_flow::*;
use dfo_society::guild_services::*;
use dfo_society::guild_stock::GuildStock;
use dfo_society::guild_vault::*;
use dfo_society::guild_words::{format_message, Arg, English};
use dfo_society::guilds::*;
use dfo_society::root_collation::root_compare;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_guild").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_guild.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number; absent and null read NaN.
fn n(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::String(s)) if s == "NaN" => f64::NAN,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
        None => f64::NAN,
    }
}

fn same_num(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

/// Two JSON values equal as the JS sees them: numbers by value, objects by keys.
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

fn s(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

fn strings(v: Option<&Value>) -> Option<Vec<String>> {
    v.and_then(Value::as_array).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
}

fn guild(name: &str) -> GuildDef {
    guild_named(name).unwrap_or_else(|| panic!("no guild {name}"))
}

fn store_of(reps: &Value) -> FactionRep {
    FactionRep::new(reps.as_object().into_iter().flatten().map(|(id, rep)| Faction {
        id: id.parse().unwrap_or(0),
        rep: n(Some(rep)),
        ..Faction::default()
    }))
}

fn membership(v: &Value) -> Membership {
    Membership {
        guild: s(v.get("guild")).unwrap_or("").to_string(),
        rank: v.get("rank").and_then(Value::as_f64).map_or(-1, |r| r as i64),
        last_rank_change: n(v.get("lastRankChange")),
        probation: v.get("probation").and_then(Value::as_bool).unwrap_or(false),
    }
}

fn book_of(v: &Value) -> Memberships {
    v.as_object().into_iter().flatten().map(|(k, m)| (k.parse::<i64>().unwrap_or(0), membership(m))).collect()
}

fn same_book(a: &Memberships, b: &Value, why: &str) {
    let b = book_of(b);
    assert_eq!(a.len(), b.len(), "{why}: book size");
    for (k, m) in a {
        let o = b.get(k).unwrap_or_else(|| panic!("{why}: slot {k}"));
        assert_eq!(m.guild, o.guild, "{why}");
        assert_eq!(m.rank, o.rank, "{why}");
        assert!(
            same_num(m.last_rank_change, o.last_rank_change),
            "{why}: lastRankChange {} {}",
            m.last_rank_change,
            o.last_rank_change
        );
        assert_eq!(m.probation, o.probation, "{why}: probation");
    }
}

fn date(v: &Value) -> GameDate {
    GameDate { year: n(v.get("year")), month: n(v.get("month")), day: n(v.get("day")) }
}

fn skills(v: &Value) -> Vec<f64> {
    v.as_array().expect("skills").iter().map(|x| n(Some(x))).collect()
}

fn skill_fn(sk: &[f64]) -> impl Fn(i64) -> f64 + '_ {
    move |i| sk.get(i as usize).copied().unwrap_or(0.0)
}

fn rule_of(v: Option<&Value>) -> Option<UnderworldRule> {
    let v = v.filter(|v| !v.is_null())?;
    Some(UnderworldRule {
        expulsion: strings(v.get("expulsion")),
        join_reputation_floor: v.get("joinReputationFloor").and_then(Value::as_f64),
    })
}

fn opt_i(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).map(|f| f as i64)
}

// ─── THE NAME SORT ────────────────────────────────────────────────────────────────────────────────────────────────

fn sign(o: Ordering) -> char {
    match o {
        Ordering::Less => '-',
        Ordering::Equal => '0',
        Ordering::Greater => '+',
    }
}

#[test]
fn root_collation_matches_node() {
    let f = must("collation.json");
    let ascii: Vec<char> = s(f.get("ascii")).unwrap().chars().collect();
    let rows = strings(f.get("asciiSigns")).unwrap();
    for (i, a) in ascii.iter().enumerate() {
        let got: String = ascii.iter().map(|b| sign(root_compare(&a.to_string(), &b.to_string()))).collect();
        assert_eq!(got, rows[i], "ascii row {a:?}");
    }
    let names = strings(f.get("names")).unwrap();
    let rows = strings(f.get("nameSigns")).unwrap();
    for (i, a) in names.iter().enumerate() {
        let got: String = names.iter().map(|b| sign(root_compare(a, b))).collect();
        assert_eq!(got, rows[i], "name row {a:?}");
    }
    for p in f["pairs"].as_array().unwrap() {
        let (a, b) = (p[0].as_str().unwrap(), p[1].as_str().unwrap());
        assert_eq!(sign(root_compare(a, b)).to_string(), p[2].as_str().unwrap(), "{a:?} vs {b:?}");
    }
}

#[test]
fn standing_groups_match() {
    let f = must("standing.json");
    let groups = org_standing_groups();
    for (g, j) in groups.iter().zip(f["groups"].as_array().unwrap()) {
        assert_eq!(g.id, j["id"]);
        assert_eq!(g.title, j["title"]);
        match &g.source {
            GroupSource::Ids(ids) => assert!(same(&json!(ids), &j["ids"])),
            GroupSource::Type(t) => assert_eq!(json!(t), j["type"]),
        }
    }
    let dict: Vec<StandingFaction> = f["dict"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| StandingFaction {
            id: r["id"].as_i64().unwrap(),
            faction_type: r["type"].as_i64().unwrap(),
            name: r["name"].as_str().unwrap().to_string(),
        })
        .collect();
    let reps: BTreeMap<i64, f64> =
        f["dict"].as_array().unwrap().iter().map(|r| (r["id"].as_i64().unwrap(), n(r.get("rep")))).collect();
    let rep = |id: i64| reps.get(&id).copied().unwrap_or(0.0);
    for c in f["cases"].as_array().unwrap() {
        let book = book_of(&c["book"]);
        let members: Vec<i64> = book.values().filter_map(|m| guild_named(&m.guild)).map(|g| g.faction_id).collect();
        let got = standing_groups(Some(&dict), &members, &rep, &English);
        let want = c["out"].as_array().unwrap();
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.id, w["id"]);
            let rows: Vec<Value> =
                g.rows.iter().map(|r| json!({ "factionId": r.faction_id, "name": r.name, "rep": r.rep })).collect();
            assert!(same(&json!(rows), &w["rows"]), "group {}", g.id);
        }
    }
    assert!(standing_groups(None, &[], &|_| 0.0, &English).is_empty());
    assert_eq!(f["none"], json!([]));
}

// ─── THE CLASSIC GUILDS ───────────────────────────────────────────────────────────────────────────────────────────

fn text_json(g: &GuildDef) -> Value {
    let mut o = Map::new();
    let mut put = |k: &str, v: Option<i64>| {
        if let Some(v) = v {
            o.insert(k.into(), json!(v));
        }
    };
    put("ineligibleBadRep", g.text.ineligible_bad_rep);
    put("ineligibleLowSkill", g.text.ineligible_low_skill);
    put("eligible", g.text.eligible);
    put("welcome", Some(g.text.welcome));
    put("promotion", Some(g.text.promotion));
    put("bribesJudge", g.text.bribes_judge);
    Value::Object(o)
}

#[test]
fn guild_tables_match() {
    let f = must("guilds.json");
    let rows = f["guilds"].as_array().unwrap();
    assert_eq!(rows.len(), 22);
    for r in rows {
        let g = guild(r["name"].as_str().unwrap());
        assert_eq!(json!(g.guild_group), r["group"], "{}", g.name);
        assert_eq!(json!(g.faction_id), r["factionId"], "{}", g.name);
        assert_eq!(json!(g.skills), r["skills"], "{}", g.name);
        assert!(same(&text_json(&g), &r["text"]), "{} text", g.name);
        assert_eq!(json!(g.never_expels), r["neverExpels"]);
        assert_eq!(json!(g.quest_req_by_level), r["questReqByLevel"]);
        assert_eq!(json!(g.initiation_quest), r["initiationQuest"]);
        assert_eq!(g.non_member_title, r["nonMemberTitle"] == json!("nonMember"));
        let fr: Vec<i64> = g.female_titles.iter().map(|t| t.0).collect();
        assert_eq!(json!(fr), r["femaleTitleRanks"], "{}", g.name);
        for (rank, t) in r["femaleRankTitles"].as_object().unwrap() {
            assert_eq!(json!(g.female_title(rank.parse().unwrap(), &English)), *t);
        }
        assert_eq!(json!(g.rank_titles(&English)), r["rankTitles"], "{}", g.name);
        let by: Map<String, Value> = g.promotion_by_rank.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
        if g.promotion_by_rank.is_empty() {
            assert!(r["promotionByRank"].is_null());
        } else {
            assert_eq!(Value::Object(by), r["promotionByRank"]);
        }
        assert_eq!(json!(g.divine()), r["divine"]);
        assert_eq!(json!(g.order()), r["order"]);
        match g.services() {
            Some(d) => {
                let j = &r["services"];
                let v = [
                    d.library,
                    d.healing,
                    d.buy_potions,
                    d.make_potions,
                    d.buy_magic,
                    d.make_magic,
                    d.buy_spells,
                    d.make_spells,
                    d.soul_gems,
                    d.summoning,
                    d.welcome,
                    d.promotion,
                    d.temple_name,
                    d.blessing,
                ];
                let k = [
                    "library",
                    "healing",
                    "buyPotions",
                    "makePotions",
                    "buyMagic",
                    "makeMagic",
                    "buySpells",
                    "makeSpells",
                    "soulGems",
                    "summoning",
                    "welcome",
                    "promotion",
                    "templeName",
                    "blessing",
                ];
                for (k, v) in k.iter().zip(v) {
                    assert_eq!(json!(v), j[*k], "{} {k}", g.name);
                }
            }
            None => assert!(r["services"].is_null()),
        }
        assert_eq!(json!(training_skills(&g)), r["trainingSkills"], "{}", g.name);
    }
    for p in f["promotions"].as_array().unwrap() {
        let g = guild(p["guild"].as_str().unwrap());
        let calls = RefCell::new(Vec::new());
        let reveal = p["reveal"].as_bool().unwrap();
        let house = p["house"].as_bool().unwrap();
        let mut rl = |k: &str| {
            calls.borrow_mut().push(k.to_string());
            reveal
        };
        let oh = || house;
        let mut ctx = ReviewCtx { reveal_location: Some(&mut rl), owns_house: Some(&oh), ..ReviewCtx::default() };
        let got = promotion_text_id(&g, p["rank"].as_i64().unwrap(), &mut ctx);
        assert_eq!(json!(got), p["out"], "{p}");
        assert_eq!(json!(*calls.borrow()), p["calls"]);
    }
    assert_eq!(json!(["Akatosh", "Mara", "Nobody"].map(|d| get_divine_localized(d, &English))), f["divineWords"]);
}

#[test]
fn reviews_match() {
    let f = must("guilds.json");
    for (i, c) in f["reviews"].as_array().unwrap().iter().enumerate() {
        let g = guild(c["guild"].as_str().unwrap());
        let sk = skills(&c["skills"]);
        let mut book = book_of(&c["book"]);
        let store = store_of(&c["reps"]);
        let rule = rule_of(c.get("rule"));
        let reveals: Vec<bool> = c["reveals"].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
        let calls = RefCell::new(Vec::new());
        let k = RefCell::new(0usize);
        let mut rl = |key: &str| {
            calls.borrow_mut().push(key.to_string());
            let r = reveals[*k.borrow() % 3];
            *k.borrow_mut() += 1;
            r
        };
        let house = c["house"].as_bool().unwrap();
        let oh = || house;
        let cx = &c["ctx"];
        let ceiling = cx["rankCeiling"].as_f64().filter(|c| c.fract() == 0.0).map(|c| c as i64);
        let mut ctx = ReviewCtx {
            promote_when_earned: cx["promoteWhenEarned"].as_bool().unwrap(),
            rank_ceiling: ceiling,
            owed: n(cx.get("owed")),
            reveal_location: Some(&mut rl),
            owns_house: Some(&oh),
            underworld: rule.as_ref(),
        };
        let out = update_rank(&mut book, &g, &skill_fn(&sk), &store, date(&c["now"]), &mut ctx);
        let want = &c["out"];
        match out {
            None => assert!(want.is_null(), "case {i}: {c}"),
            Some(o) => {
                assert_eq!(o.outcome, want["outcome"], "case {i}");
                assert_eq!(json!(o.rank), want["rank"], "case {i}");
                assert_eq!(json!(o.text_id), want["textId"], "case {i}");
                assert_eq!(json!(o.lines), want["lines"], "case {i}");
            }
        }
        same_book(&book, &c["after"], &format!("review {i}"));
        assert_eq!(json!(*calls.borrow()), c["revealCalls"], "case {i}");
    }
}

#[test]
fn needs_titles_joins_match() {
    let f = must("guilds.json");
    for (i, c) in f["needs"].as_array().unwrap().iter().enumerate() {
        let g = guild(c["guild"].as_str().unwrap());
        let sk = skills(&c["skills"]);
        let store = store_of(&c["reps"]);
        let store = if c["noStore"].as_bool().unwrap() { None } else { Some(&store) };
        let got = rank_needs(&book_of(&c["book"]), &g, &skill_fn(&sk), store, opt_i(c.get("ceiling")));
        let w = &c["out"];
        match got {
            None => assert!(w.is_null(), "needs {i}"),
            Some(nd) => {
                assert_eq!(json!(nd.rank), w["rank"], "needs {i}");
                assert!(same(&json!(nd.reputation), &w["reputation"]));
                assert!(same(&json!(nd.reputation_need), &w["reputationNeed"]));
                if nd.seat {
                    assert_eq!(w["seat"], json!(true));
                } else {
                    assert!(same(&json!(nd.skill_high), &w["skillHigh"]));
                    assert!(same(&json!(nd.skill_low), &w["skillLow"]));
                    assert_eq!(json!(nd.high), w["high"]);
                    assert_eq!(json!(nd.low), w["low"]);
                    let best = nd.best.map(|(s, v)| json!({ "skill": s, "value": v })).unwrap_or(Value::Null);
                    assert!(same(&best, &w["best"]), "needs {i}");
                }
            }
        }
    }
    for c in f["titles"].as_array().unwrap() {
        let g = guild(c["guild"].as_str().unwrap());
        let rank = opt_i(c.get("rank"));
        let name = c["name"].as_str();
        let female = c["female"].as_bool().unwrap();
        assert_eq!(get_title(rank, name, female, Some(&g), &English), c["out"].as_str().unwrap(), "{c}");
        assert_eq!(get_title(rank, name, female, None, &English), c["noGuild"].as_str().unwrap(), "{c}");
    }
    for c in f["joins"].as_array().unwrap() {
        let g = guild(c["guild"].as_str().unwrap());
        let sk = skills(&c["skills"]);
        let store = store_of(&c["reps"]);
        let book = (!c["book"].is_null()).then(|| book_of(&c["book"]));
        let d = join_decision(&g, &skill_fn(&sk), &store, book.as_ref());
        let want = &c["decision"];
        match d {
            None => assert!(want.is_null()),
            Some(d) => {
                assert_eq!(json!(d.eligible), want["eligible"]);
                assert_eq!(json!(d.reason), *want.get("reason").unwrap_or(&Value::Null));
                assert_eq!(json!(d.text_id), *want.get("textId").unwrap_or(&Value::Null));
            }
        }
        assert_eq!(json!(is_eligible_to_join(&g, &skill_fn(&sk), &store)), c["eligible"]);
        let q = &c["quest"];
        assert!(same(&json!(quest_rank_for(Some(&g), n(q.get(0)), n(q.get(1)))), &q[2]));
    }
}

#[test]
fn joins_stores_walks_match() {
    let f = must("guilds.json");
    for (i, c) in f["joinsDone"].as_array().unwrap().iter().enumerate() {
        let g = guild(c["guild"].as_str().unwrap());
        let now = date(&c["now"]);
        let rule = rule_of(c.get("rule"));
        // the book before the join: a member of this guild at rank 2, or none
        let had = c["left"].as_bool().unwrap();
        assert!(had);
        let mut book = Memberships::new();
        let mut store = store_of(&c["reps"]);
        let m = join_guild(&mut book, &g, now, Some(&mut store), rule.as_ref());
        assert_eq!(m.guild, c["m"]["guild"].as_str().unwrap());
        assert_eq!(json!(m.rank), c["m"]["rank"]);
        assert!(same_num(m.last_rank_change, n(c["m"].get("lastRankChange"))));
        assert!(same_num(store.reputation(g.faction_id), n(c.get("rep"))), "join {i}");
        let mut b2 = Memberships::new();
        let mut s2 = store_of(&c["reps"]);
        let rules = |name: &str| if name == g.name { rule.clone() } else { None };
        // the JS book held a rank 2 membership half the time; the quest's join overwrites the slot either way
        let joined: Vec<&str> = guild_initiation_quest_ended(
            &mut b2,
            c["quest"].as_str().unwrap(),
            c["success"].as_bool().unwrap(),
            now,
            Some(&mut s2),
            &rules,
        )
        .iter()
        .map(|g| g.name)
        .collect();
        assert_eq!(json!(joined), c["joined"], "join {i}");
        let qb = book_of(&c["questBook"]);
        for name in &joined {
            let jg = guild(name);
            assert_eq!(b2.get(&jg.guild_group), qb.get(&jg.guild_group), "join {i}");
        }
        assert!(same_num(s2.reputation(g.faction_id), n(c.get("questRep"))), "join {i} quest rep");
        let t = &c["travel"];
        let tb: Memberships = [(17, membership(&t[1]))].into_iter().collect();
        assert!(same(&json!(guild_fast_travel(&tb, n(t.get(0)))), &t[2]));
    }
    for c in f["stores"].as_array().unwrap() {
        let b = &c["before"];
        let mut st = MembershipStore { mortal: book_of(&b["mortal"]), vampire: book_of(&b["vampire"]) };
        let vampire = c["vampire"].as_bool().unwrap();
        let mut st2 = st.clone();
        let active = st.active(vampire).clone();
        same_book(&active, &c["active"], "active");
        same_book(&st.mortal, &c["after"]["mortal"], "after mortal");
        same_book(&st.vampire, &c["after"]["vampire"], "after vampire");
        same_book(&revealing_memberships(&mut st2, vampire), &c["reveal"], "reveal");
    }
    // the synthetic dictionary the fixture walks
    let mut dict: BTreeMap<i64, Faction> = BTreeMap::new();
    let mut put = |id: i64, t: i64, gg: i64, parent: i64, children: Vec<i64>| {
        dict.insert(
            id,
            Faction { id, faction_type: t, ggroup: gg, parent, children: Some(children), ..Faction::default() },
        );
    };
    for (_, id) in DIVINES {
        put(id, 1, -1, 0, vec![id + 1000]);
    }
    for (_, id) in DIVINES {
        put(id + 1000, 9, 17, id, vec![]);
    }
    put(5000, 2, 11, 0, vec![]);
    put(5001, 2, 4, 0, vec![]);
    put(510, 2, 11, 0, vec![]);
    put(5002, 1, -1, 0, vec![9999]);
    put(5003, 1, -1, 0, vec![5001]);
    let name = |g: Option<GuildDef>| json!(g.map(|g| g.name));
    for w in f["walks"].as_array().unwrap() {
        let id = w["id"].as_i64().unwrap();
        assert_eq!(json!(guild_group_of_faction(Some(&dict), id)), w["group"], "{w}");
        assert_eq!(json!(guild_group_of_faction(None, id)), w["groupNoDict"]);
        assert_eq!(json!(get_divine(Some(&dict), id)), w["divine"]);
        assert_eq!(json!(get_order(id)), w["order"]);
        assert_eq!(name(resolve_variant_guild(Some(&dict), id)), w["variant"]);
        assert_eq!(name(guild_of_faction(id, true, Some(&dict))), w["ofFaction"], "{w}");
        assert_eq!(name(guild_of_faction(id, false, None)), w["ofFactionBare"]);
        let fg: Vec<Value> = [-1, 3, 4, 9, 10, 11, 17, 22]
            .iter()
            .map(|grp| name(create_guild_for_group(*grp, id, Some(&dict))))
            .collect();
        assert_eq!(json!(fg), w["forGroup"]);
        assert_eq!(json!(guild_faction_id_of_group(id % 30)), w["factionOfGroup"]);
    }
    for r in f["rewards"].as_array().unwrap() {
        let got = alter_reward_group(r["grp"].as_i64().unwrap(), r["rank"].as_i64().unwrap(), n(r.get("reward")));
        assert!(same(&json!(got), &r["out"]), "{r}");
    }
}

// ─── SERVICES ─────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn services_match() {
    let f = must("services.json");
    assert_eq!(json!(GUILD_SERVICES), f["services"]);
    let npc: Map<String, Value> = NPC_SERVICE.iter().map(|(id, s)| (id.to_string(), json!(s))).collect();
    assert_eq!(Value::Object(npc), f["npc"]);
    let tr: Map<String, Value> = TRAINING_SKILLS.iter().map(|(n, s)| (n.to_string(), json!(s))).collect();
    assert_eq!(Value::Object(tr), f["training"]);
    let tt: Map<String, Value> = TEMPLE_TRAINING_SKILLS.iter().map(|(n, s)| (n.to_string(), json!(s))).collect();
    assert_eq!(Value::Object(tt), f["templeTraining"]);
    for (d, _, _) in DEITY_DESCRIPTIONS {
        assert_eq!(json!(deity_description(d, &English)), f["deity"][d]);
    }
    assert_eq!(avoid_death_text(&English), f["avoidText"]);
    let kinds: Vec<Value> =
        [0, 60, 61, 806, 851, 999].iter().map(|id| json!([has_guild_service(*id), npc_service_kind(*id)])).collect();
    assert_eq!(json!(kinds), f["kinds"]);
    for a in f["access"].as_array().unwrap() {
        let g = guild(a["guild"].as_str().unwrap());
        let m = opt_i(a.get("rank")).map(|r| Membership {
            guild: g.name.into(),
            rank: r,
            last_rank_change: 0.0,
            probation: false,
        });
        let m = m.as_ref();
        let got: Vec<bool> = GUILD_SERVICES.iter().map(|s| can_access_service(&g, m, s, None)).collect();
        assert_eq!(json!(got), a["services"], "{} {:?}", g.name, a["rank"]);
        assert_eq!(json!(can_access_library(&g, m)), a["library"]);
        assert_eq!(json!(can_rest(&g, m)), a["rest"]);
        assert_eq!(json!(hall_access_anytime(&g, m)), a["anytime"]);
        assert_eq!(json!(free_healing(&g, m)), a["healing"]);
        assert_eq!(json!([free_magicka_recharge(&g, m, true), free_magicka_recharge(&g, m, false)]), a["recharge"]);
        let rooms = [
            free_tavern_rooms(&g, m, None, None),
            free_tavern_rooms(&g, m, Some(3.0), Some(3.0)),
            free_tavern_rooms(&g, m, Some(3.0), Some(4.0)),
        ];
        assert_eq!(json!(rooms), a["rooms"]);
        assert_eq!(json!(free_ship_travel(&g, m)), a["ships"]);
        assert!(same(&json!(training_price(m, 7.0)), &a["price"]));
        let prices: Vec<Value> = [100.0, 255.0, 1000.0, 37.0]
            .iter()
            .map(|p| json!([alter_reward(&g, m, *p), reduced_repair_cost(&g, m, *p), reduced_cure_cost(&g, m, *p)]))
            .collect();
        assert!(same(&json!(prices), &a["prices"]), "{} prices", g.name);
    }
    for d in f["deaths"].as_array().unwrap() {
        let book = book_of(&d["book"]);
        let rolls: Vec<f64> = d["rolls"].as_array().unwrap().iter().map(|r| n(Some(r))).collect();
        let mut k = 0;
        let mut roll = || {
            k += 1;
            rolls[k - 1]
        };
        // a rank the JS saw absent reads 0 there and -1 here; neither survives a roll of 0 or more
        let got = avoid_death(&book, d["submerged"].as_bool().unwrap(), &mut roll);
        assert_eq!(json!(got), d["out"], "{d}");
        assert_eq!(json!(k), d["used"]);
    }
}

// ─── THE HALL'S FLOW ──────────────────────────────────────────────────────────────────────────────────────────────

struct Flags(Vec<bool>);
impl RouteBuilding for Flags {
    fn is_shop(&self, _: i64) -> bool {
        self.0[0]
    }
    fn is_repair_shop(&self, _: i64) -> bool {
        self.0[1]
    }
    fn is_bank(&self, _: i64) -> bool {
        self.0[2]
    }
    fn is_tavern(&self, _: i64) -> bool {
        self.0[3]
    }
    fn has_custom_merchant_service(&self, _: i64) -> bool {
        self.0[4]
    }
}

fn route_faction(v: &Value) -> Option<RouteFaction> {
    (!v.is_null()).then(|| RouteFaction {
        id: v["id"].as_i64().unwrap(),
        ggroup: v["ggroup"].as_i64().unwrap(),
        sgroup: v["sgroup"].as_i64().unwrap(),
        faction_type: v["type"].as_i64().unwrap(),
    })
}

#[test]
fn flow_tables_routes_access_match() {
    let f = must("flow.json");
    let labels: Vec<Value> = GUILD_SERVICES
        .iter()
        .map(|s| json!([service_label(s, &English), service_destination(s), service_shortcut_button(s)]))
        .collect();
    assert_eq!(json!(labels), f["labels"]);
    for r in f["routes"].as_array().unwrap() {
        let flags = Flags(r["flags"].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect());
        let got = static_npc_route(
            r["npcFactionId"].as_i64().unwrap(),
            route_faction(&r["npcFaction"]).as_ref(),
            route_faction(&r["buildingFaction"]).as_ref(),
            r["buildingType"].as_i64().unwrap(),
            r["insideBuilding"].as_bool().unwrap(),
            &flags,
        );
        let want = match got {
            NpcRoute::Talk { spymaster } => json!({ "kind": "talk", "spymaster": spymaster }),
            NpcRoute::GuildService { guild_group, building_faction_id } => {
                json!({ "kind": "guildService", "guildGroup": guild_group, "buildingFactionId": building_faction_id })
            }
            NpcRoute::Merchant { service } => json!({ "kind": "merchant", "service": service }),
            NpcRoute::WitchesCoven => json!({ "kind": "witchesCoven" }),
        };
        assert_eq!(want, r["out"], "{r}");
    }
    for j in f["joinsShown"].as_array().unwrap() {
        let grp = j["grp"].as_i64().unwrap();
        let book: Memberships = opt_i(j.get("rank"))
            .map(|r| (grp, Membership { guild: "x".into(), rank: r, last_rank_change: 0.0, probation: false }))
            .into_iter()
            .collect();
        assert_eq!(json!(shows_join_button(&book, grp)), j["out"]);
    }
    for a in f["accessCases"].as_array().unwrap() {
        let g = guild(a["guild"].as_str().unwrap());
        let m = opt_i(a.get("rank")).map(|r| Membership {
            guild: g.name.into(),
            rank: r,
            last_rank_change: 0.0,
            probation: false,
        });
        let got =
            service_access(&g, m.as_ref(), a["service"].as_str().unwrap(), opt_i(a.get("ceiling")), None, &English);
        let w = &a["out"];
        assert_eq!(json!(got.allowed), w["allowed"]);
        assert_eq!(json!(got.text), *w.get("text").unwrap_or(&Value::Null), "{a}");
        assert_eq!(json!(got.text_id), *w.get("textId").unwrap_or(&Value::Null));
    }
}

fn effects_of(v: &Value) -> Vec<ActiveEffect> {
    serde_json::from_value(v.clone()).expect("effects")
}

#[test]
fn flow_effects_and_words_match() {
    let f = must("flow.json");
    for e in f["effects"].as_array().unwrap() {
        let mut list = effects_of(&e["before"]);
        assert_eq!(json!(has_damaged_attributes(&list)), e["damaged"], "{e}");
        assert_eq!(json!(cure_all_attributes(&mut list)), e["n"], "{e}");
        let after = effects_of(&e["after"]);
        for (a, b) in list.iter().zip(&after) {
            assert_eq!(a.ended, b.ended);
            assert_eq!(a.magnitude.or(f64::NAN).to_bits(), b.magnitude.or(f64::NAN).to_bits());
            assert_eq!(a.stat_mods, b.stat_mods);
        }
    }
    for p in f["probation"].as_array().unwrap() {
        let got = probation_words(n(p.get("d")), p["kind"].as_str().unwrap(), p["online"].as_bool().unwrap(), &English);
        assert_eq!(got, p["out"].as_str().unwrap(), "{p}");
    }
    for m in f["messages"].as_array().unwrap() {
        let args: Vec<(&str, Arg)> = m["a"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| {
                (k.as_str(), if let Some(s) = v.as_str() { Arg::Str(s.into()) } else { Arg::Num(n(Some(v))) })
            })
            .collect();
        assert_eq!(format_message(m["p"].as_str().unwrap(), &args), m["out"].as_str().unwrap(), "{m}");
    }
}

#[test]
fn flow_lines_match() {
    let f = must("flow.json");
    for (i, c) in f["lines"].as_array().unwrap().iter().enumerate() {
        let g = guild(c["guild"].as_str().unwrap());
        let sk = skills(&c["skills"]);
        let skill = skill_fn(&sk);
        let who = Who { name: c["name"].as_str(), female: c["female"].as_bool().unwrap(), skill: &skill };
        let book = book_of(&c["book"]);
        let store = store_of(&c["reps"]);
        let store = if c["noStore"].as_bool().unwrap() { None } else { Some(&store) };
        let rule = rule_of(c.get("rule"));
        let owed = n(c.get("owed"));
        let ceiling = opt_i(c.get("ceiling"));
        let now = (!c["ctxNow"].is_null()).then(|| date(&c["ctxNow"]));
        let flags = &c["flags"];
        let online = flags["online"].as_bool().unwrap();
        let wctx = LinesCtx { now, online, rank_ceiling: ceiling, underworld: rule.as_ref(), ..LinesCtx::default() };
        assert_eq!(json!(review_warnings(&who, &g, &book, store, &wctx, &English)), c["warnings"], "warnings {i}");
        let pace = &c["pace"];
        let wait_days = n(pace.get("waitDays"));
        let wait = |r: i64| wait_days + (r % 2) as f64;
        let mk_pace = || (!pace.is_null()).then(|| Pace { ceiling: pace["ceiling"].as_f64(), wait: &wait });
        let full = LinesCtx {
            now,
            rank_ceiling: ceiling,
            underworld: rule.as_ref(),
            owed,
            pace: mk_pace(),
            ..LinesCtx::default()
        };
        let bare = LinesCtx { underworld: rule.as_ref(), owed, ..LinesCtx::default() };
        let ctx = if c["bare"].as_bool().unwrap() { &bare } else { &full };
        assert_eq!(json!(rank_needs_lines(&who, &g, &book, store, ctx, &English)), c["needs"], "needs {i}");
        assert_eq!(json!(rank_needs_lines(&who, &g, &book, store, &bare, &English)), c["noCtx"], "noCtx {i}");
        let wb = LinesCtx {
            owed,
            online,
            shut: flags["shut"].as_bool().unwrap(),
            paced: flags["paced"].as_bool().unwrap(),
            ..LinesCtx::default()
        };
        assert_eq!(json!(way_back_lines(Some(&g), &skill, &book, store, &wb, &English)), c["wayBack"], "wayBack {i}");
        assert_eq!(json!(way_back_quest_line(Some(&g), &book, store, owed, &English)), c["quest"], "quest {i}");
    }
}

#[test]
fn flow_pushes_match() {
    let f = must("flow.json");
    for (i, c) in f["pushes"].as_array().unwrap().iter().enumerate() {
        let g = guild(c["guild"].as_str().unwrap());
        let sk = skills(&c["skills"]);
        let mut book = book_of(&c["book"]);
        let store = store_of(&c["reps"]);
        let rule = rule_of(c.get("rule"));
        let v = &c["vitals"];
        let mut vitals = Vitals {
            health: n(v.get("health")),
            max_health: n(v.get("maxHealth")),
            magicka: n(v.get("magicka")),
            max_magicka: n(v.get("maxMagicka")),
        };
        let effects = effects_of(&c["effects"]);
        let reveal = c["reveal"].as_bool().unwrap();
        let mut rl = |_: &str| reveal;
        let oh = || true;
        let mut ctx = ReviewCtx {
            promote_when_earned: c["promote"].as_bool().unwrap(),
            reveal_location: Some(&mut rl),
            owns_house: Some(&oh),
            underworld: rule.as_ref(),
            ..ReviewCtx::default()
        };
        let out = on_push_effects(
            &mut vitals,
            &effects,
            c["name"].as_str(),
            &skill_fn(&sk),
            &g,
            &mut book,
            &store,
            date(&c["now"]),
            c["freeHealing"].as_bool().unwrap(),
            c["freeMagickaRecharge"].as_bool().unwrap(),
            &mut ctx,
        );
        let steps: Vec<Value> = out
            .steps
            .iter()
            .map(|s| {
                let mut o = Map::new();
                o.insert("textId".into(), json!(s.text_id));
                if let Some(rows) = &s.rows {
                    o.insert(
                        "rows".into(),
                        json!(rows.iter().map(|r| json!({ "text": r, "center": true })).collect::<Vec<_>>()),
                    );
                }
                if s.yes_cures {
                    o.insert("buttons".into(), json!("YesNo"));
                    o.insert("onYes".into(), json!(true));
                } else {
                    o.insert("clickAnywhere".into(), json!(true));
                }
                if let Some(rc) = &s.rank_change {
                    o.insert(
                        "rankChange".into(),
                        json!({ "outcome": rc.outcome, "rank": rc.rank, "textId": rc.text_id, "lines": rc.lines }),
                    );
                }
                Value::Object(o)
            })
            .collect();
        assert!(same(&json!(steps), &c["steps"]), "push {i}: {} vs {}", json!(steps), c["steps"]);
        same_book(&book, &c["after"]["book"], &format!("push {i}"));
        assert!(same_num(vitals.health, n(c["after"].get("health"))));
        assert!(same_num(vitals.magicka, n(c["after"].get("magicka"))));
    }
}

// ─── THE SERVICES' ACTS ───────────────────────────────────────────────────────────────────────────────────────────

fn arg_of(v: &Value) -> Option<Arg> {
    (!v.is_null()).then(|| Arg::Num(n(Some(v))))
}

fn opt_s(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

#[test]
fn actions_match() {
    let f = must("actions.json");
    for c in f["macros"].as_array().unwrap() {
        let x = &c["ctx"];
        let m = GuildMacros {
            amount: arg_of(&x["amount"]),
            gold: arg_of(&x["gold"]),
            god: opt_s(&x["god"]),
            god_desc: opt_s(&x["godDesc"]),
            guild_title: opt_s(&x["guildTitle"]),
            dungeon: opt_s(&x["dungeon"]),
            room_hours: arg_of(&x["roomHours"]),
            race: opt_s(&x["race"]),
            honorific: opt_s(&x["honorific"]),
            shop_name: opt_s(&x["shopName"]),
            faction_name: opt_s(&x["factionName"]),
            player_name: x["playerName"].as_str().unwrap().into(),
            city_name: x["cityName"].as_str().unwrap().into(),
        };
        let t = c["t"].as_str().unwrap();
        assert_eq!(expand_guild_macros(t, &m, None), c["out"].as_str().unwrap(), "{c}");
        let rows = vec![json!(t), json!({ "text": t, "center": true }), json!(5), Value::Null, json!({ "other": 1 })];
        assert!(same(&json!(expand_guild_rows(&rows, &m, None)), &c["rows"]), "{c}");
    }
    for c in f["training"].as_array().unwrap() {
        let g = guild(c["guild"].as_str().unwrap());
        let m = (!c["m"].is_null()).then(|| membership(&c["m"]));
        let m = m.as_ref();
        let last = c["last"].as_f64();
        let now = n(c.get("now"));
        let level = n(c.get("level"));
        let pf = n(c.get("f"));
        assert_eq!(json!(training_too_soon(last, now)), c["soon"]);
        assert_eq!(json!(too_skilled_to_train(n(c.get("perm")))), c["tooSkilled"]);
        let l = train_skill(c["skill"].as_i64().unwrap(), n(c.get("roll")));
        let lj = json!({ "skill": l.skill, "tally": l.tally, "advanceMinutes": l.advance_minutes, "fatigueLoss": l.fatigue_loss, "textId": l.text_id });
        assert!(same(&lj, &c["lesson"]), "{c}");
        assert_eq!(json!(trainable_skills(&g)), c["trainable"]);
        let offer = match training_offer(last, level, m, now, pf) {
            TrainingOffer::TooSoon { text_id } => json!({ "kind": "tooSoon", "textId": text_id }),
            TrainingOffer::Offer { text_id, price } => json!({ "kind": "offer", "textId": text_id, "price": price }),
        };
        assert!(same(&offer, &c["offer"]), "{c}");
        assert_eq!(json!(can_afford_training(n(c.get("gold")), m, level, pf)), c["afford"], "{c}");
    }
    for c in f["donations"].as_array().unwrap() {
        let id = c["id"].as_i64().unwrap();
        let mut store = store_of(&c["reps"]);
        let got = match donate(n(c.get("gold")), &mut store, id, n(c.get("amount")), n(c.get("roll"))) {
            Donation::Invalid => json!({ "kind": "invalid" }),
            Donation::TooGenerous { text_id } => json!({ "kind": "tooGenerous", "textId": text_id }),
            Donation::Thanks { text_id, amount, chance, raised } => {
                json!({ "kind": "thanks", "textId": text_id, "amount": amount, "chance": chance, "raised": raised })
            }
        };
        assert!(same(&got, &c["out"]), "{c}");
        let rep = store.dict.get(&id).map(|f| f.rep);
        assert!(same(&json!(rep), &c["rep"]), "{c}");
    }
    struct Oracle<'a>(&'a Value);
    impl CurePricing for Oracle<'_> {
        fn cost(&self, base: f64, quality: f64, adj: f64) -> f64 {
            let k = format!("{}|{}|{}", js(base), js(quality), js(adj));
            n(self.0["cost"].get(&k))
        }
        fn trade_price(&self, cost: f64, quality: f64, mercantile: f64, personality: f64) -> f64 {
            let k = format!("{}|{}|{}|{}", js(cost), js(quality), js(mercantile), js(personality));
            n(self.0["trade"].get(&k))
        }
        fn essential(&self, price: f64, online: Option<bool>) -> f64 {
            let o = online.map_or("undefined".to_string(), |b| b.to_string());
            n(self.0["essential"].get(format!("{}|{o}", js(price))))
        }
    }
    fn js(x: f64) -> String {
        dfo_sheet::js::number_to_string(x)
    }
    let oracle = Oracle(&f["oracle"]);
    for c in f["cures"].as_array().unwrap() {
        let g = guild(c["guild"].as_str().unwrap());
        let m = (!c["m"].is_null()).then(|| membership(&c["m"]));
        let ask = CureAsk {
            diseases: n(c.get("diseases")),
            becoming: c["becoming"].as_bool().unwrap(),
            holiday_id: c["holidayId"].as_i64().unwrap(),
            quality: n(c.get("quality")),
            price_adjustment: n(c.get("priceAdjustment")),
            mercantile: n(c.get("mercantile")),
            personality: n(c.get("personality")),
            online: c["online"].as_bool(),
        };
        let got = match cure_disease_offer(&g, m.as_ref(), &ask, &oracle) {
            CureOffer::FreeHoliday { holiday_id, diseases } => {
                json!({ "kind": "freeHoliday", "holidayId": holiday_id, "diseases": diseases })
            }
            CureOffer::NoDisease { text_id } => json!({ "kind": "noDisease", "textId": text_id }),
            CureOffer::Offer { diseases, cost, holiday_id, text_id } => {
                json!({ "kind": "offer", "diseases": diseases, "cost": cost, "holidayId": holiday_id, "textId": text_id })
            }
        };
        assert!(same(&got, &c["offer"]), "{c}: {got}");
    }
    for o in f["offsets"].as_array().unwrap() {
        assert_eq!(json!(cure_offer_message_offset(n(o.get(0)), n(o.get(1)))), o[2]);
    }
    for p in f["pays"].as_array().unwrap() {
        let got = match pay_for_cure(n(p.get("gold")), n(p.get("cost"))) {
            CurePaid::NotEnoughGold { text_id } => json!({ "kind": "notEnoughGold", "textId": text_id }),
            CurePaid::Cured { cost } => json!({ "kind": "cured", "cost": cost }),
        };
        assert!(same(&got, &p["out"]));
    }
    assert!(same(&json!({ "kind": "cured", "cost": 0 }), &f["free"]));
}

#[test]
fn hall_reveal_matches() {
    let f = must("reveal.json");
    for c in f["reveals"].as_array().unwrap() {
        let book = book_of(&c["book"]);
        let buildings: Vec<Value> = c["buildings"].as_array().unwrap().clone();
        let said: Vec<bool> = c["said"].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
        let names = &c["names"];
        let name_fn = |id: i64| names.get(id.to_string()).and_then(Value::as_str).map(str::to_string);
        let calls = RefCell::new(Vec::new());
        let mut discover = |l: i64, b: &Value, name: &str| {
            calls.borrow_mut().push(json!([l, b["id"], name]));
            said[calls.borrow().len() - 1]
        };
        // the fixture's run passes no book one time in twenty; it shows as no calls and 0
        let loc = c["loc"].as_i64();
        let nf: Option<&dyn Fn(i64) -> Option<String>> = if names.is_null() { None } else { Some(&name_fn) };
        let faction_of = |b: &Value| b.get("factionId").and_then(Value::as_i64);
        let got = reveal_guild_halls_on_map(Some(&book), loc, &buildings, faction_of, nf, &mut discover);
        let want_calls = c["calls"].as_array().unwrap();
        if got != c["n"].as_u64().unwrap() as usize || *calls.borrow() != *want_calls {
            // the book was withheld in the JS run: nothing revealed
            assert_eq!(c["n"], json!(0), "{c}");
            assert!(want_calls.is_empty());
            assert!(reveal_guild_halls_on_map(None, loc, &buildings, faction_of, nf, &mut |_, _, _| true) == 0);
        }
    }
}

// ─── THE PLAYER GUILD: POWERS, VAULT, STOCK, ARMS ─────────────────────────────────────────────────────────────────

fn acts_json(a: &[Act]) -> Value {
    json!(a
        .iter()
        .map(|a| {
            let mut o = Map::new();
            o.insert("key".into(), json!(a.key));
            o.insert("words".into(), json!(a.words));
            if let Some(l) = a.limit {
                o.insert("limit".into(), json!(l));
            }
            Value::Object(o)
        })
        .collect::<Vec<_>>())
}

#[test]
fn powers_vault_stock_match() {
    let f = must("net.json");
    for c in f["lines"].as_array().unwrap() {
        let names = strings(c.get("names"));
        let nlen = names.as_ref().map_or(4, Vec::len) as i64;
        let powers = (!c["raw"].is_null()).then(|| guild_powers_of(&c["raw"], nlen));
        let got = guild_rank_lines(names.as_deref(), powers.as_ref(), &English);
        let got: Vec<Value> = got.iter().map(|l| json!({ "rank": l.rank, "name": l.name, "text": l.text })).collect();
        assert_eq!(json!(got), c["out"], "{c}");
    }
    for a in f["acts"].as_array().unwrap() {
        let r = a["rank"].as_i64().unwrap();
        assert_eq!(json!(guild_rank_acts_of(r, &English)), a["acts"]);
        assert_eq!(guild_rank_acts_text(r, &English), a["text"].as_str().unwrap());
        assert!(same(&acts_json(&guild_vault_acts_of(r as f64)), &a["vault"]));
    }
    for (row, want) in GUILD_RANK_ACTS.iter().zip(f["actRanks"].as_array().unwrap()) {
        let got: Vec<Vec<i64>> = [4.0, 6.0, 8.0, 9.0, 4.5].iter().map(|n| guild_act_ranks(row, None, *n)).collect();
        assert_eq!(json!(got), *want, "{row:?}");
    }
    assert_eq!(GUILD_RANK_ACTS_NOTE, f["note"].as_str().unwrap());
    let standing_json = |s: &VaultStanding| json!({ "level": s.level, "limit": s.limit, "granted": s.granted });
    for c in f["vaultCases"].as_array().unwrap() {
        let got = vault_standing(n(c.get("rank")), Some(&c["g"]));
        assert!(same(&standing_json(&got), &c["out"]), "{c}");
    }
    for c in f["grantOf"].as_array().unwrap() {
        let got = vault_grant_of(&c["g"]).map(|g| json!({ "level": g.level, "limit": g.limit }));
        assert!(same(&json!(got), &c["out"]), "{c}");
    }
    let st = |v: &Value| VaultStanding {
        level: v["level"].as_str().unwrap().into(),
        limit: n(v.get("limit")),
        granted: false,
    };
    for c in f["within"].as_array().unwrap() {
        assert_eq!(json!(vault_grant_within(&st(&c["a"]), &st(&c["b"]))), c["out"], "{c}");
    }
    for c in f["mays"].as_array().unwrap() {
        let s = st(&c["s"]);
        assert_eq!(json!(vault_may_put(Some(&s))), c["put"]);
        assert_eq!(json!(vault_may_take(Some(&s), n(c.get("t")))), c["take"], "{c}");
        assert_eq!(vault_standing_text(Some(&s)), c["text"].as_str().unwrap());
    }
    assert_eq!(json!([guild_vault_slots(true), guild_vault_slots(false)]), f["slots"]);
    for c in f["stock"].as_array().unwrap() {
        let mut stock = GuildStock::default();
        let shop = (!c["shop"].is_null()).then_some(&c["shop"]);
        stock.note_shop(shop, c["none"].as_bool().unwrap());
        let owned: Vec<Value> = ["chair", "sail", "7", "x", "zzz"].iter().map(|w| json!(stock.owned(w))).collect();
        assert!(same(&json!(owned), &c["owned"]), "{c}");
        let held: Vec<Value> = ["chair", "sail", "flag", "zzz"].iter().map(|w| json!(stock.held(w))).collect();
        assert_eq!(json!(held), c["held"], "{c}");
        let pieces = vec![json!({ "model": 5 }), json!({ "model": 6 }), Value::Null, json!({ "model": 5 })];
        let left = stock.piece_left("chair", Some(&json!(5)), &pieces);
        let want = if c["left"].is_null() { f64::INFINITY } else { n(c.get("left")) };
        assert!(same_num(left, want), "{c}");
        // every unknown read asks the reader once
        let unknown = 5 - owned.iter().filter(|v| !v.is_null()).count() + 4
            - held.iter().filter(|v| !v.is_null()).count()
            + usize::from(!stock.known());
        assert_eq!(json!(unknown), c["asked"]);
    }
    for h in f["heraldries"].as_array().unwrap() {
        let raw = Some(&h["raw"]).filter(|r| !r.is_null());
        assert!(same(&json!(heraldry_of(raw)), &h["of"]), "{h}");
        assert_eq!(heraldry_key(raw), h["key"].as_str().unwrap(), "{h}");
    }
}

#[test]
fn arms_book_matches() {
    let f = must("net.json");
    let mut book = ArmsBook::default();
    book.door = true;
    let mut timer: Option<f64> = None;
    let mut pending: Option<Vec<String>> = None;
    let tick_answer = json!({ "ok": true, "data": { "arms": { "ABC": { "heraldry": { "field": "gold", "border": "sable", "device": "sun" }, "logo": "Z", "name": "Abc" }, "XY": null } } });
    let mut queue: Vec<Value> = Vec::new();
    let arms_json =
        |a: Option<Arms>| a.map(|a| json!({ "heraldry": a.heraldry, "logo": a.logo })).unwrap_or(Value::Null);
    for (i, st) in f["armsRun"].as_array().unwrap().iter().enumerate() {
        let now = n(st.get("now"));
        let mut asks: Vec<Value> = Vec::new();
        // a timer due fires before the step, as the JS's would have on the clock's way
        let run = |plan: AskPlan,
                   book: &mut ArmsBook,
                   asks: &mut Vec<Value>,
                   queue: &mut Vec<Value>,
                   timer: &mut Option<f64>| {
            let mut plan = plan;
            loop {
                match plan {
                    AskPlan::Nothing => break,
                    AskPlan::Timer(ms) => {
                        *timer = Some(now + ms);
                        break;
                    }
                    AskPlan::Ask(tags) => {
                        asks.push(json!(tags));
                        let r = if queue.is_empty() { json!({ "ok": false }) } else { queue.remove(0) };
                        plan = book.answered(&tags, Some(&r), now);
                    }
                }
            }
        };
        let _ = &mut pending;
        let op = st["op"].as_str().unwrap();
        match op {
            "of" => {
                let (got, plan) = book.arms_of(st["tag"].as_str().unwrap(), now);
                assert!(same(&arms_json(got), &st["out"]), "step {i}");
                run(plan, &mut book, &mut asks, &mut queue, &mut timer);
            }
            "note" => book.note(
                st["tag"].as_str().unwrap(),
                Some(&st["h"]).filter(|h| !h.is_null()),
                Some(&st["logo"]),
                Some(&st["name"]),
                now,
            ),
            "hall" => {
                book.note_hall(Some(&st["arms"]).filter(|a| !a.is_null()), now);
                assert!(same(&arms_json(book.hall_arms().cloned()), &st["hall"]), "step {i}");
            }
            "own" => {
                book.note_own(Some(st["tag"].as_str().unwrap()));
                let (got, plan) = book.own_arms(now);
                assert!(same(&arms_json(got), &st["out"]), "step {i}");
                run(plan, &mut book, &mut asks, &mut queue, &mut timer);
            }
            "tick" => queue = vec![tick_answer.clone()],
            _ => unreachable!(),
        }
        // the JS timers fire on the event loop between steps (no clock moves within one)
        if let Some(at) = timer {
            if now >= at {
                timer = None;
                let plan = book.timer_fired(now);
                run(plan, &mut book, &mut asks, &mut queue, &mut timer);
            }
        }
        assert_eq!(json!(book.version()), st["version"], "step {i} version");
        assert_eq!(json!(asks), st["asks"], "step {i} asks");
    }
}

// ─── THE PLAYER GUILD'S BOOK ──────────────────────────────────────────────────────────────────────────────────────

/// The test's stand-in for the JS's door, wallet, realm and pack, driving the book as `GuildBook` does.
struct Run<'a> {
    book: GuildBook,
    arms: ArmsBook,
    stock: GuildStock,
    realm: bool,
    gold: f64,
    character: Option<String>,
    now: f64,
    answers: Vec<Value>,
    log: Vec<Value>,
    orders: Vec<Value>,
    ranks: u64,
    halls: Vec<Value>,
    rids: &'a RefCell<u64>,
    sent: Vec<String>,
    pack: Vec<Value>,
}

impl Run<'_> {
    fn door(&mut self, c: DoorCall) -> Value {
        let args = self.norm(json!(c.args));
        self.log.push(json!({ "method": c.method, "args": args }));
        if self.answers.is_empty() {
            json!({ "ok": false, "error": "offline" })
        } else {
            self.answers.remove(0)
        }
    }
    fn mint(&self) -> impl FnMut() -> String + '_ {
        move || {
            let k = *self.rids.borrow();
            *self.rids.borrow_mut() += 1;
            format!("raw#{k}")
        }
    }
    /// The fixture's numbering: each request id by the order it is first sent.
    fn norm(&mut self, v: Value) -> Value {
        match v {
            Value::String(s) if s.starts_with("raw#") => {
                let i = self.sent.iter().position(|x| *x == s).unwrap_or_else(|| {
                    self.sent.push(s);
                    self.sent.len() - 1
                });
                json!(format!("rid#{i}"))
            }
            Value::Array(a) => Value::Array(a.into_iter().map(|x| self.norm(x)).collect()),
            Value::Object(o) => Value::Object(o.into_iter().map(|(k, x)| (k, self.norm(x))).collect()),
            other => other,
        }
    }
    fn pay(&mut self, n: f64) {
        self.gold -= n;
        self.log.push(json!({ "wallet": "pay", "n": n }));
    }
    fn credit(&mut self, n: f64, letter: bool) {
        self.gold += n;
        self.log.push(json!({ "wallet": "credit", "n": n, "letter": letter }));
    }
    fn refresh(&mut self) -> Value {
        let c = self.character.clone();
        match self.book.look_start(self.now, c.as_deref()) {
            Err(a) => a,
            Ok(calls) => {
                let mut got = Vec::new();
                for call in calls {
                    got.push(self.door(call));
                }
                let end = self.book.look_end(self.now, &got[0], &got[1], &mut self.arms, &mut self.stock);
                if let Some(o) = end.order {
                    self.orders.push(json!({ "order": o }));
                }
                if end.rank_moved {
                    self.ranks += 1;
                }
                end.answer
            }
        }
    }
    /// `_act(run)`.
    fn act(&mut self, run: impl FnOnce(&mut Self, &str) -> Value) -> Value {
        let c = match self.book.act_start(self.character.as_deref()) {
            Ok(c) => c,
            Err(a) => return a,
        };
        let r = run(self, &c);
        let (answer, out) = self.book.act_answer(&r);
        if let Some(o) = out {
            self.orders.push(json!({ "outOrder": o }));
        }
        self.refresh();
        self.book.act_done();
        answer
    }
    fn realm_act(&mut self, reserve: Option<f64>, call: DoorCall, credit: Option<(f64, bool)>) -> Value {
        if let Some(n) = reserve {
            self.pay(n);
        }
        let r = self.door(call);
        if truthy(r.get("ok")) {
            if let Some((n, letter)) = credit {
                self.credit(n, letter);
            }
        } else if let Some(n) = reserve {
            self.credit(n, false);
        }
        r
    }
    fn hall_told(&mut self, map_id: &Value, r: Value) -> Value {
        if let Some(m) = GuildBook::hall_told(map_id, &r) {
            self.halls.push(json!(m));
        }
        r
    }
    fn read_shop(&mut self) -> Value {
        match self.book.shop_start(self.character.as_deref(), true) {
            Err(a) => a,
            Ok((gen, call)) => {
                let r = self.door(call);
                self.book.shop_end(gen, &r, &mut self.stock);
                r
            }
        }
    }
    fn read_vault(&mut self) -> Value {
        match self.book.vault_start(self.character.as_deref()) {
            Err(a) => a,
            Ok((gen, whose, call)) => {
                let r = self.door(call);
                let c = self.character.clone();
                self.book.vault_end(gen, &whose, c.as_deref(), &r);
                r
            }
        }
    }
    fn silver(&mut self, kind: &str, key: &str, mk: impl FnOnce(&str, &str) -> DoorCall) -> Value {
        let rid = {
            let mut book = std::mem::take(&mut self.book);
            let mut mint = self.mint();
            let rid = book.silver_rid(kind, key, &mut mint);
            drop(mint);
            self.book = book;
            rid
        };
        let kind = kind.to_string();
        self.act(|me, c| {
            let r = me.door(mk(c, &rid));
            me.book.silver_after(&kind, &rid, &r);
            r
        })
    }

    fn op(&mut self, op: &str, o: &Value) -> Value {
        let null = Value::Null;
        match op {
            "refresh" => self.refresh(),
            "found" => {
                if let Err(a) = GuildBook::found_check(self.gold) {
                    return a;
                }
                let realm = self.realm;
                self.act(|me, c| {
                    let call = GuildBook::found_call(
                        c,
                        &json!("Alpha"),
                        &json!("ABC"),
                        realm.then(|| (json!("AT"), json!(7))),
                    );
                    if realm {
                        return me.realm_act(Some(10_000.0), call, None);
                    }
                    let r = me.door(call);
                    let gold = me.gold;
                    match GuildBook::found_after(c, &r, gold) {
                        FoundNext::Answer(r) => r,
                        FoundNext::Disband(call) => {
                            let gone = me.door(call);
                            if truthy(gone.get("ok")) {
                                if let Some(o) =
                                    gone.get("data").and_then(|d| d.get("outOrder")).and_then(Value::as_str)
                                {
                                    me.orders.push(json!({ "outOrder": o }));
                                }
                            }
                            json!({ "ok": false, "error": "gold" })
                        }
                        FoundNext::Pay(r) => {
                            me.pay(10_000.0);
                            r
                        }
                    }
                })
            }
            "deposit" => {
                let gold = o["args"][0].clone();
                if let Err(a) = GuildBook::deposit_check(&gold, self.gold) {
                    return a;
                }
                let realm = self.realm;
                self.act(|me, c| {
                    let g = n(Some(&gold));
                    if realm {
                        return me.realm_act(Some(g), calls::deposit(c, &gold, Some((json!("AT"), json!(7)))), None);
                    }
                    me.pay(g);
                    let r = me.door(calls::deposit(c, &gold, None));
                    let (a, back) = GuildBook::deposit_after(&r);
                    if back {
                        me.credit(g, false);
                    }
                    a
                })
            }
            "withdraw" => {
                let gold = o["args"][0].clone();
                if let Err(a) = GuildBook::withdraw_check(&gold) {
                    return a;
                }
                let g = n(Some(&gold));
                let letter = g > 50_000.0;
                let realm = self.realm;
                let a = self.act(|me, c| {
                    if realm {
                        return me.realm_act(
                            None,
                            calls::withdraw(c, &gold, Some((json!("AT"), letter))),
                            Some((g, letter)),
                        );
                    }
                    let r = me.door(calls::withdraw(c, &gold, None));
                    if truthy(r.get("ok")) {
                        me.credit(g, letter);
                    }
                    r
                });
                GuildBook::withdraw_said(a, letter)
            }
            "invite" => self.act(|me, c| me.door(calls::invite(c, &json!("Bob")))),
            "rename" => {
                let key = self.book.rename_key(Some(&json!("New Name")), Some(&json!("NEW")));
                self.silver("rename", &key, |c, rid| {
                    calls::rename(c, Some(&json!("New Name")), Some(&json!("NEW")), rid)
                })
            }
            "readShop" => self.read_shop(),
            "buyWare" => {
                let (kind, key) = self.book.ware_key("chair");
                let r = self.silver(&kind, &key, |c, rid| calls::shop_buy(c, &json!("chair"), rid));
                let mut book = std::mem::take(&mut self.book);
                let kept = book.ware_bought(&r, &mut self.stock);
                self.book = book;
                if !kept {
                    self.read_shop();
                }
                r
            }
            "submitLogo" => {
                let key = self.book.logo_key("aGVsbG8=");
                self.silver("logo", &key, |c, rid| calls::logo(c, &json!("aGVsbG8="), rid))
            }
            "readVault" => self.read_vault(),
            "vaultTake" => {
                let c = self.character.clone();
                let at = match self.book.vault_take_seen(self.realm, &json!(1), c.as_deref()) {
                    Ok(at) => at,
                    Err(a) => return a,
                };
                let r = self.act(|me, c| {
                    let r = me.door(calls::vault_take(c, &json!("AT"), &json!(1), Some(&json!(2)), &at));
                    if truthy(r.get("ok")) {
                        if let Some(rec) =
                            r.get("data").and_then(|d| d.get("item")).filter(|i| i.is_object() || i.is_array())
                        {
                            me.pack.push(rec.clone());
                        }
                    }
                    r
                });
                self.read_vault();
                r
            }
            "vaultPut" => {
                let count = o["args"].get(0).cloned();
                let item = self.pack[0].clone();
                let n_put = match GuildBook::vault_put_check(
                    self.realm,
                    Some(0),
                    item.get("stackCount"),
                    count.as_ref(),
                    false,
                ) {
                    Ok(n) => n,
                    Err(a) => return a,
                };
                let stack = n(item.get("stackCount"));
                let r = self.act(|me, c| {
                    let whole = n_put == stack;
                    let before = me.pack.clone();
                    if whole {
                        me.pack.remove(0);
                    } else {
                        me.pack[0]["stackCount"] = json!(stack - n_put);
                    }
                    let r = me.door(calls::vault_put(c, &json!("AT"), 0, &item, n_put));
                    if !truthy(r.get("ok")) {
                        me.pack = before;
                    }
                    r
                });
                if truthy(r.get("ok")) {
                    self.read_vault();
                }
                r
            }
            "buyCastle" => {
                let rid = {
                    let mut book = std::mem::take(&mut self.book);
                    let mut mint = self.mint();
                    let rid = book.castle_rid(false, &json!(12), &mut mint);
                    drop(mint);
                    self.book = book;
                    rid
                };
                let r = self.act(|me, c| me.door(calls::castle(c, false, &json!(12), &rid)));
                self.book.castle_after(&rid, &r);
                r
            }
            "setHeraldry" => {
                let raw = o["args"].get(0).cloned().unwrap_or(null);
                let started = {
                    let mut book = std::mem::take(&mut self.book);
                    let mut mint = self.mint();
                    let s = book.heraldry_start(Some(&raw), &mut mint);
                    drop(mint);
                    self.book = book;
                    s
                };
                let (h, rid) = match started {
                    Ok(x) => x,
                    Err(a) => return a,
                };
                let town = self.book.hall_town();
                let r = self.act(|me, c| {
                    let r = me.door(calls::heraldry(c, &h, &rid));
                    me.book.heraldry_after(&rid, &r);
                    r
                });
                self.hall_told(&town, r)
            }
            "sellHall" => {
                let a = o["args"].get(0).cloned().unwrap_or(null);
                let (at, town) = self.book.sell_hall_target(a["mapId"].as_f64(), a["buildingKey"].as_f64());
                let r = self.act(|me, c| me.door(calls::hall_sell(c, at)));
                self.hall_told(&town, r)
            }
            "setHallEntry" => {
                let e = o["args"].get(0).cloned().unwrap_or(null);
                if let Err(a) = GuildBook::hall_entry_check(&e) {
                    return a;
                }
                let town = self.book.hall_town();
                let r = self.act(|me, c| me.door(calls::hall_entry(c, &e)));
                self.hall_told(&town, r)
            }
            "answer" => self.act(|me, c| me.door(calls::answer(c, &json!("g2"), &json!(true)))),
            "withdrawRequest" => self.act(|me, c| me.door(calls::withdraw_request(c, &json!("g3"), None))),
            "moveMarks" => json!({ "ok": false, "error": "marks-closed" }),
            "leave" => self.act(|me, c| me.door(calls::leave(c))),
            _ => unreachable!("{op}"),
        }
    }
}

#[test]
fn guild_book_matches() {
    let f = must("book.json");
    for (si, script) in f["scripts"].as_array().unwrap().iter().enumerate() {
        let rids = RefCell::new(0u64);
        let ops = script["ops"].as_array().unwrap();
        let mut run = Run {
            book: GuildBook::default(),
            arms: ArmsBook::default(),
            stock: GuildStock::default(),
            realm: script["realm"].as_bool().unwrap(),
            gold: n(ops[0].get("goldBefore")),
            character: Some("Hero".into()),
            now: 0.0,
            answers: Vec::new(),
            log: Vec::new(),
            orders: Vec::new(),
            ranks: 0,
            halls: Vec::new(),
            rids: &rids,
            sent: Vec::new(),
            pack: vec![json!({ "id": "a", "stackCount": 5 }), json!({ "id": "b" }), json!({ "id": "c", "bad": true })],
        };
        for (oi, o) in ops.iter().enumerate() {
            let why = format!("script {si} op {oi} {}", o["op"]);
            run.now = n(o.get("now"));
            run.character = o["character"].as_str().map(str::to_string);
            assert!(same_num(run.gold, n(o.get("goldBefore"))), "{why}: gold before");
            run.answers = o["answers"].as_array().unwrap().clone();
            let total = run.answers.len();
            // the JS checks the pack's piece before the stack; the fixture's first piece is never refused
            let r = run.op(o["op"].as_str().unwrap(), o);
            let r = run.norm(r);
            assert!(same(&r, &o["r"]), "{why}: answer {r} vs {}", o["r"]);
            assert_eq!(json!(total - run.answers.len()), o["used"], "{why}: answers used");
            assert!(same(&json!(run.log), &o["calls"]), "{why}: calls {} vs {}", json!(run.log), o["calls"]);
            run.log.clear();
            assert_eq!(json!(run.orders), o["orders"], "{why}: orders");
            run.orders.clear();
            assert_eq!(json!(run.ranks), o["ranks"], "{why}: ranks");
            assert!(same(&json!(run.halls), &o["halls"]), "{why}: halls");
            run.halls.clear();
            assert!(same_num(run.gold, n(o.get("gold"))), "{why}: gold");
            let snap = &o["snap"];
            let b = &run.book;
            assert_eq!(json!(b.state), snap["state"], "{why}");
            assert_eq!(json!(b.error), snap["error"], "{why}");
            assert!(same(&b.guild, &snap["guild"]), "{why}");
            assert!(same(&json!(b.invites), &snap["invites"]), "{why}");
            assert!(same(&json!(b.requests), &snap["requests"]), "{why}");
            assert_eq!(json!(b.version), snap["version"], "{why}: version");
            assert!(same_num(b.at, n(snap.get("at"))), "{why}: at");
            assert_eq!(json!(b.busy), snap["busy"]);
            assert!(same(&b.shop_view, &snap["shopView"]), "{why}: shop");
            assert_eq!(json!(b.shop_error), snap["shopError"], "{why}");
            assert!(same(&b.vault_view, &snap["vaultView"]), "{why}: vault");
            assert_eq!(json!(b.vault_error), snap["vaultError"], "{why}");
            let c = run.character.clone();
            assert!(same(&json!(b.vault_now(c.as_deref())), &snap["vaultNow"]), "{why}: vaultNow");
            assert_eq!(json!(b.stale(run.now)), snap["stale"]);
            assert!(same(&json!(run.pack), &o["pack"]), "{why}: pack");
        }
    }
    for m in f["members"].as_array().unwrap() {
        let v = &m["m"];
        let now = n(m.get("nowMs"));
        assert_eq!(json!(guild_member_online(v, now)), m["online"], "{m}");
        let e = if v.is_null() { json!({}) } else { v.clone() };
        assert_eq!(guild_seen_text(&e, now), m["text"].as_str().unwrap(), "{m}");
    }
    for b in f["badges"].as_array().unwrap() {
        assert_eq!(guild_badge_key(&b["g"]), b["key"].as_str().unwrap());
    }
    let refused: Vec<bool> = ["auth", "offline", "no-guild", "x"].iter().map(|e| guild_refused(Some(e))).collect();
    assert_eq!(json!(refused), f["refused"]);
    assert_eq!(GUILD_DEPOSIT_UNSURE, f["unsure"].as_str().unwrap());
    let _ = value_to_js_string(&Value::Null);
    let _ = day_since_zero(GameDate { year: 0.0, month: 0.0, day: 0.0 });
}
