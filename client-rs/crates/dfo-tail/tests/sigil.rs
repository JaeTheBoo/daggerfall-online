//! Holds `dfo_tail::sigil` to the JS: `conformance/tail/sigil.mjs` runs `src/systems/sigil` and
//! `src/scenes/sigilBrokerPool.js` and records every answer; each must come out the same here.

mod common;

use std::sync::OnceLock;

use common::{dec, load, same_bits};
use dfo_items::sigils::SigilSession;
use dfo_items::{Item, ItemRules};
use dfo_tail::js::num;
use dfo_tail::sigil::{broker, grow, pool, reach, sets};
use serde_json::{json, Value};

fn fx() -> &'static Value {
    static F: OnceLock<Value> = OnceLock::new();
    F.get_or_init(|| load("sigil.json"))
}

fn cases<'a>(part: &str, k: &str) -> &'a [Value] {
    fx()[part][k].as_array().unwrap_or_else(|| panic!("{part}.{k}"))
}

fn session(c: &Value) -> SigilSession {
    SigilSession {
        online: c["online"].as_bool().unwrap_or(false),
        renown: c["renown"].as_i64(),
        dueling: c["dueling"].as_bool().unwrap_or(false),
    }
}

/// A recorded roll sequence, replayed.
fn replay(draws: &Value) -> impl FnMut() -> f64 + '_ {
    let mut i = 0;
    move || {
        let x = draws[i].as_f64().expect("a draw");
        i += 1;
        x
    }
}

fn item(v: &Value) -> Item {
    Item::from_value(v).expect("an item")
}

fn slots(v: &Value) -> Vec<Option<Item>> {
    v.as_array()
        .expect("slots")
        .iter()
        .map(|s| s.as_str().map(|t| item(&serde_json::from_str(t).expect("item JSON"))))
        .collect()
}

fn wire(slots: &[Option<Item>]) -> Value {
    Value::Array(slots.iter().map(|s| s.as_ref().map_or(Value::Null, |it| json!(it.to_value().to_string()))).collect())
}

fn report(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} cases differ, first: {:#?}", bad.len(), &bad[..bad.len().min(5)]);
}

fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| dec(v))
}

#[test]
fn constants_are_the_js() {
    let g = &fx()["grow"]["consts"];
    assert_eq!(
        [dec(&g[0]), dec(&g[1]), dec(&g[2])],
        [grow::SIGIL_CHANCE_BASE, grow::SIGIL_CHANCE_PER, grow::SIGIL_XP_MAX]
    );
    let b = &fx()["broker"];
    let c = &b["consts"];
    assert_eq!(dec(&c[0]), broker::BROKER_DAY_MS);
    assert_eq!(dec(&c[1]), broker::BROKER_LEGENDARY_IN);
    assert_eq!(dec(&c[2]) as usize, broker::OWED_MAX);
    assert_eq!(dec(&c[3]), broker::BROKER_DISMANTLE_SHARE);
    assert_eq!(dec(&c[4]), broker::SIGIL_STONE_TEMPLATE);
    assert_eq!(
        b["vendors"],
        json!([broker::BROKER_OWED_VENDOR, broker::BROKER_SAVE_VENDOR, reach::SET_REACH_SAVE_VENDOR])
    );
    assert_eq!(b["owedText"], json!(broker::BROKER_OWED_TEXT));
    assert_eq!(b["refusals"], json!(broker::BROKER_REFUSALS.iter().map(|(k, t)| [k, t]).collect::<Vec<_>>()));
    let prices: Vec<Value> = broker::BROKER_PRICES.iter().map(|(k, p)| json!([k, num(*p)])).collect();
    assert_eq!(b["prices"], Value::Array(prices));
    let ins: Vec<Value> = broker::INSIGNIA_PRICES.iter().map(|(k, p)| json!([k, num(*p)])).collect();
    assert_eq!(b["insignia"], Value::Array(ins), "net/insignia.js INSIGNIA changed: copy its ids and prices");
    assert_eq!(b["panoply"], json!(broker::EG_PANOPLY_IDS));
    assert_eq!(dec(&b["sink"]), broker::EG_SINK_EMBERS);
    assert_eq!(b["places"], json!(broker::BROKER_ARMOR_PLACES));
    assert_eq!(b["shields"], json!(broker::BROKER_SHIELDS));
    assert_eq!(b["weapons"], json!(broker::BROKER_WEAPONS));
    assert_eq!(dec(&fx()["sets"]["join"]), sets::SET_WEAPON_JOIN_IN);
    assert_eq!(fx()["sets"]["worldSetIds"], json!(sets::world_set_ids()));
    let p = &fx()["pool"];
    assert_eq!(
        p["text"],
        json!([
            pool::text::NAME,
            pool::text::TRADE,
            pool::text::CAGED,
            pool::text::INFO,
            pool::text::STEAL,
            pool::text::HELD,
            pool::text::LOST,
            pool::text::FREED,
            pool::text::GONE
        ])
    );
    let want = [
        pool::BROKER_MOBILE as f64,
        pool::CAGE_R,
        pool::CAGE_TURN,
        pool::BROKER_REACH,
        pool::BROKER_NOTICE_M,
        pool::BROKER_TURN_RATE,
        pool::BROKER_FREED_SAY_M,
        pool::BROKER_SHUT_SEEN_MS,
        pool::BROKER_GROUND_EVERY as f64,
        pool::BROKER_BODY_R,
        pool::BROKER_BODY_H,
        pool::BROKER_BOX_HX,
        pool::BROKER_BOX_HZ,
        pool::BROKER_BOX_H,
    ];
    for (i, w) in want.iter().enumerate() {
        assert!(same_bits(dec(&p["consts"][i]), *w), "pool const {i}: {} vs {w}", p["consts"][i]);
    }
}

#[test]
fn party_and_chance_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("grow", "party") {
        // NaN and the infinities come as strings, which no finite-number check takes either
        let p = (c["missing"] != json!(true)).then_some(&c["party"]);
        let got = [grow::sigil_party(p), grow::sigil_chance(p)];
        if got != [dec(&c["sigilParty"]), dec(&c["chance"])] {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    report(bad);
}

#[test]
fn a_sigil_record_is_read_as_the_js() {
    let mut bad = Vec::new();
    for c in cases("grow", "blows") {
        let s = Some(&c["sigil"]);
        let got = json!({ "hasBlow": grow::sigil_has_blow(s), "setId": grow::sigil_set_id(s) });
        if got["hasBlow"] != c["hasBlow"] || got["setId"] != c["setId"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn rolls_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("grow", "rolls") {
        let mut r = replay(&c["draws"]);
        let got = grow::roll_sigil(c["tier"].as_str().expect("tier"), Some(&c["party"]), &mut r).unwrap_or(Value::Null);
        if got != c["out"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    for c in cases("sets", "rolls") {
        let mut r = replay(&c["draws"]);
        let tier = c["tier"].as_str().expect("tier");
        let got = match c["kind"].as_str() {
            Some("world") => json!(sets::roll_world_set(&mut r)),
            Some("set") => sets::roll_set_sigil(tier, Some(&c["party"]), &mut r).unwrap_or(Value::Null),
            _ => json!(sets::roll_set_join(&mut r)),
        };
        if got != c["out"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn renown_opens_as_the_js() {
    let mut bad = Vec::new();
    for c in cases("grow", "opens") {
        let got = grow::renown_opens(dec(&c["min"]), c["online"] == json!(true), c["renown"].as_f64());
        if json!(got) != c["out"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn a_drink_is_the_js() {
    let mut bad = Vec::new();
    for c in cases("grow", "drinks") {
        let s = session(c);
        let mut it = (!c["item"].is_null()).then(|| item(&c["item"]));
        let out = grow::drink_sigil(it.as_mut(), dec(&c["xp"]), &s);
        let after = it.map_or(Value::Null, |i| i.to_value());
        // as text: a Map's equality ignores its key order, the JSON's text does not
        #[allow(clippy::cmp_owned)]
        let same = after.to_string() == c["after"].to_string();
        if json!(out) != c["out"] || !same {
            bad.push(format!("{c} -> {out:?} {after}"));
        }
    }
    report(bad);
}

#[test]
fn a_blow_is_the_js() {
    let mut bad = Vec::new();
    for run in cases("grow", "blowRuns") {
        let s = session(run);
        let weapon = (!run["weapon"].is_null()).then(|| item(&run["weapon"]));
        let wraps = (!run["wraps"].is_null()).then(|| item(&run["wraps"]));
        let held = weapon.as_ref().or(wraps.as_ref());
        let mut carry = 0.0;
        for st in run["steps"].as_array().expect("steps") {
            let a = &st["attacker"];
            let sides = grow::BlowSides {
                attacker_is_player: a["isPlayer"] == json!(true),
                attacker_peer: a["peer"] == json!(true),
                target: !st["target"].is_null(),
                target_is_player: st["target"]["isPlayer"] == json!(true),
            };
            let (pct, room) = (dec(&st["pct"]), dec(&st["room"]));
            let mut asked = None;
            let out = grow::sigil_blow(
                held,
                &mut carry,
                dec(&st["damage"]),
                sides,
                &s,
                |p| {
                    asked = Some(p);
                    room
                },
                st["estimate"] == json!(true),
            );
            if !same_bits(out, dec(&st["out"])) || asked.is_some_and(|p| !same_bits(p, pct)) {
                bad.push(format!("{run} step {st} -> {out}"));
                break;
            }
        }
    }
    report(bad);
}

#[test]
fn catch_up_and_reach_records_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("reach", "catchUp") {
        let got = reach::catch_up_xp(dec(&c["xp"]), dec(&c["have"]), dec(&c["reach"]));
        if !same_bits(got, dec(&c["out"])) {
            bad.push(format!("{c} -> {got}"));
        }
    }
    for c in cases("reach", "valid") {
        let got: Vec<Value> = reach::valid_reach_record(Some(&c["r"])).iter().map(|(k, v)| json!([k, v])).collect();
        if Value::Array(got.clone()) != c["out"] {
            bad.push(format!("{c} -> {got:?}"));
        }
        let restored = reach::SetReach::restore(Some(&c["r"]));
        if restored.record().len() != got.len() {
            bad.push(format!("restore {c}"));
        }
    }
    let ids = &dfo_items::sigils::SigilData::get().set_ids;
    for steps in cases("reach", "notes") {
        let mut r = reach::SetReach::default();
        for st in steps.as_array().expect("steps") {
            let worn: Vec<(String, Vec<usize>)> = st["worn"]
                .as_array()
                .expect("worn")
                .iter()
                .map(|w| {
                    let ranks = w[1].as_array().expect("ranks").iter().map(|x| x.as_u64().expect("rank") as usize);
                    (w[0].as_str().expect("id").to_string(), ranks.collect())
                })
                .collect();
            let out: Vec<Value> = r.note(&worn).iter().map(|(k, v)| json!([k, v])).collect();
            let recorded: Vec<i64> = ids.iter().map(|id| r.recorded(id)).collect();
            if Value::Array(out.clone()) != st["out"] || json!(recorded) != st["recorded"] {
                bad.push(format!("{st} -> {out:?} {recorded:?}"));
            }
        }
    }
    report(bad);
}

#[test]
fn stage_values_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("sets", "stageValues") {
        let got = sets::stage_value(dec(&c["pair"][0]), dec(&c["pair"][1]), dec(&c["stage"]));
        if !same_bits(got, dec(&c["out"])) {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn the_fold_is_the_js() {
    let rules = ItemRules::default();
    let mut bad = Vec::new();
    for c in cases("sets", "folds") {
        let sl = slots(&c["slots"]);
        let tiers = sets::awake_tiers(&rules, &sl, c["me"] == json!(true), &session(c));
        let tiers_json = tiers.as_ref().map_or(Value::Null, |t| {
            Value::Array(
                t.iter()
                    .map(|(id, ts)| {
                        let ts: Vec<Value> = ts
                            .iter()
                            .map(|t| {
                                t.map_or(Value::Null, |v| {
                                    Value::Array(v.iter().map(|(k, x)| json!([k, num(*x)])).collect())
                                })
                            })
                            .collect();
                        json!([id, ts])
                    })
                    .collect(),
            )
        });
        let f = sets::set_fold(tiers.as_ref());
        let fold = json!({
            "empty": f.empty,
            "armorParts": vec![num(f.armor); 7],
            "stats": f.stats.iter().map(|(k, v)| json!([k, num(*v)])).collect::<Vec<_>>(),
            "skills": f.skills.iter().map(|(k, v)| json!([k, num(*v)])).collect::<Vec<_>>(),
            "resist": f.resist.iter().map(|(k, v)| json!([k, num(*v)])).collect::<Vec<_>>(),
            "magicka": num(f.magicka),
        });
        if tiers_json != c["tiers"] || fold != c["fold"] {
            bad.push(format!("{c} -> {tiers_json} {fold}"));
        }
    }
    report(bad);
}

#[test]
fn the_whole_drink_is_the_js() {
    let rules = ItemRules::default();
    let ids = &dfo_items::sigils::SigilData::get().set_ids;
    let mut bad = Vec::new();
    for c in cases("sets", "drinks") {
        let mut sl = slots(&c["slots"]);
        let mut r = reach::SetReach::default();
        for p in c["pre"].as_array().expect("pre") {
            let rank = p[1][0].as_u64().expect("rank") as usize;
            r.note(&[(p[0].as_str().expect("id").to_string(), vec![rank, rank])]);
        }
        let held = c["held"].as_u64().map(|s| s as usize);
        let name_of = |it: &Item| it.str("name").map_or("weapon".to_string(), str::to_string);
        let out = sets::drink_worn(&rules, &mut sl, held, dec(&c["xp"]), &mut r, &session(c), name_of);
        let reached: Vec<i64> = ids.iter().map(|id| r.recorded(id)).collect();
        let after = wire(&sl);
        let same_slots = after == c["after"];
        if json!(out.lines) != c["lines"] || json!(out.rose) != c["rose"] || !same_slots || json!(reached) != c["reach"]
        {
            bad.push(format!("{c} -> {:?} {} {after} {reached:?}", out.lines, out.rose));
        }
    }
    report(bad);
}

#[test]
fn the_brokers_day_is_the_js() {
    let mut bad = Vec::new();
    for c in cases("broker", "days") {
        let t = dec(&c["t"]);
        let got = [broker::broker_day(t), broker::broker_turns_in(t)];
        if !same_bits(got[0], dec(&c["day"])) || !same_bits(got[1], dec(&c["turns"])) {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    report(bad);
}

#[test]
fn the_purse_is_the_js() {
    let mut bad = Vec::new();
    for c in cases("broker", "packs") {
        let pack = &c["pack"];
        let idx = |v: Vec<usize>| json!(v);
        let price = dec(&c["price"]);
        let take: Vec<Value> = broker::stones_to_take(pack, price).iter().map(|(i, n)| json!([i, enc(*n)])).collect();
        let count = broker::stone_count(pack);
        let mut list = c["list"].clone();
        let spent = broker::spend_stones(&mut list, price);
        let ok = idx(broker::stones_in(pack)) == c["stones"]
            && idx(broker::stones_locked(pack, false)) == c["spendable"]
            && idx(broker::stones_locked(pack, true)) == c["locked"]
            && same_bits(count, dec(&c["count"]))
            && Value::Array(take.clone()) == c["take"]
            && json!(spent) == c["spent"]
            && list == c["after"];
        if !ok {
            bad.push(format!("{c} -> {take:?} {count} {spent} {list}"));
        }
    }
    report(bad);
}

/// `enc` for a number.
fn enc(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else {
        num(x)
    }
}

#[test]
fn an_offer_asks_as_the_js() {
    let mut bad = Vec::new();
    for c in cases("broker", "offers") {
        let offer = (c["offer"] != json!("undef")).then_some(&c["offer"]);
        let bought: Vec<String> =
            c["bought"].as_array().expect("bought").iter().map(|b| b.as_str().expect("id").to_string()).collect();
        let day = opt_f(&c["day"]);
        let mut got = broker::broker_offer_state(offer, &c["items"], &bought, day);
        if let Some(h) = got.get("have").and_then(Value::as_f64) {
            got["have"] = enc(h);
        }
        if got != c["out"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn the_record_and_the_owed_list_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("broker", "valid") {
        let (day, ids) = broker::valid_broker_record(Some(&c["r"]));
        let got = json!({ "day": num(day), "ids": ids });
        if got != c["out"] {
            bad.push(format!("{c} -> {got}"));
        }
    }
    let mut b = broker::BrokerBought::default();
    for c in cases("broker", "marks") {
        if c["none"] != json!(true) {
            b.mark(c["id"].as_str().expect("id"), dec(&c["day"]));
        }
        let got: Vec<Vec<String>> = [3.0, 4.0, 5.0, -1.0].iter().map(|d| b.bought(*d)).collect();
        if json!(got) != c["bought"] {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    for c in cases("broker", "owedCases") {
        let got = broker::valid_owed(Some(&c["r"]));
        if Value::Array(got.clone()) != c["out"] {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    for c in cases("broker", "unheard") {
        let r = (c["r"] != json!("undef")).then_some(&c["r"]);
        if json!(broker::insignia_unheard(r)) != c["out"] {
            bad.push(format!("unheard {c}"));
        }
    }
    report(bad);
}

#[test]
fn the_dismantle_and_the_words_are_the_js() {
    let mut bad = Vec::new();
    for c in cases("broker", "dismantle") {
        let realm: Vec<String> =
            c["realm"].as_array().expect("realm").iter().map(|r| r.as_str().expect("key").to_string()).collect();
        let it = (!c["item"].is_null()).then_some(&c["item"]);
        let stones = broker::dismantle_stones(it);
        let refusal = it.and_then(|i| broker::dismantle_refusal(i, &realm));
        if !same_bits(stones, dec(&c["stones"])) || json!(refusal) != c["refusal"] {
            bad.push(format!("{c} -> {stones} {refusal:?}"));
        }
    }
    for c in cases("broker", "words") {
        let n = dec(&c["n"]);
        let got = json!({
            "n": c["n"],
            "stones": broker::stones_text(n),
            "ask": broker::dismantle_ask("The Warden", n),
            "instead": broker::dismantle_instead(n),
            "done": broker::dismantled("Ebony Helm", n),
        });
        if &got != c {
            bad.push(format!("{c} -> {got}"));
        }
    }
    for c in cases("broker", "names") {
        let it = (!c["item"].is_null()).then_some(&c["item"]);
        let offer = it.and_then(|i| i.get("sigil"));
        let got = [broker::ware_name("The Warden", it), broker::offer_set_name(offer)];
        if json!(got) != json!([c["ware"], c["offer"]]) {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    if fx()["broker"]["worn"] != json!(broker::dismantle_worn("Ebony Helm")) {
        bad.push("DISMANTLE_WORN".into());
    }
    for (k, _) in broker::BROKER_REFUSALS {
        if broker::refusal_text(k).is_none() {
            bad.push(format!("refusal {k}"));
        }
    }
    report(bad);
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([dec(&a[0]), dec(&a[1]), dec(&a[2])])
}

fn v2(v: &Value) -> [f64; 2] {
    [dec(&v[0]), dec(&v[1])]
}

fn same_spot(s: pool::CageSpot, v: &Value) -> bool {
    same_bits(s.x, dec(&v["x"])) && same_bits(s.z, dec(&v["z"])) && same_bits(s.facing, dec(&v["facing"]))
}

#[test]
fn where_she_stands_is_the_js() {
    let mut bad = Vec::new();
    for c in cases("pool", "spots") {
        let s = pool::cage_spot(v2(&c["rite"]), v2(&c["gate"]));
        if !same_spot(s, &c["out"]) {
            bad.push(format!("{c} -> {s:?}"));
        }
    }
    for c in cases("pool", "places") {
        let site = &c["site"];
        let site = (!site.is_null()).then(|| {
            let day = site["day"].as_f64().unwrap_or(f64::NAN);
            (day, dec(&site["px"]), dec(&site["py"]))
        });
        let spot = if c["spot"].is_null() {
            pool::CageSpot { x: 0.0, z: 0.0, facing: 0.0 }
        } else {
            pool::CageSpot { x: dec(&c["spot"]["x"]), z: dec(&c["spot"]["z"]), facing: dec(&c["spot"]["facing"]) }
        };
        let ground = dec(&c["ground"]);
        let t = v3(&c["t"]).expect("t");
        let got = pool::broker_place(site, c["stands"] == json!(true), spot, t, |x, z| ground + x * 0.001 - z * 0.002);
        let want = &c["out"];
        let same = match got {
            None => want.is_null(),
            Some(p) => {
                !want.is_null()
                    && same_bits(p.day, dec(&want["day"]))
                    && same_bits(p.px, dec(&want["px"]))
                    && same_bits(p.py, dec(&want["py"]))
                    && v3(&want["feet"]).is_some_and(|f| f.iter().zip(p.feet).all(|(a, b)| same_bits(*a, b)))
                    && same_bits(p.rest, dec(&want["rest"]))
            }
        };
        if !same {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    for c in cases("pool", "traps") {
        let (at, f, rest) = (v3(&c["at"]), v3(&c["f"]), dec(&c["rest"]));
        let got = [pool::cage_traps(at, rest, f), pool::post_traps(at, f)];
        if json!(got) != json!([c["cage"], c["post"]]) {
            bad.push(format!("{c} -> {got:?}"));
        }
    }
    for c in cases("pool", "facing") {
        let got = pool::broker_facing(v3(&c["at"]).expect("at"), dec(&c["rest"]), v3(&c["feet"]));
        if !same_bits(got, dec(&c["out"])) {
            bad.push(format!("{c} -> {got}"));
        }
    }
    for c in cases("pool", "turns") {
        let got = pool::turn_toward(dec(&c["yaw"]), dec(&c["want"]), dec(&c["dt"]), dec(&c["rate"]));
        if !same_bits(got, dec(&c["out"])) {
            bad.push(format!("{c} -> {got}"));
        }
    }
    report(bad);
}

#[test]
fn her_door_and_her_presses_are_the_js() {
    let mut bad = Vec::new();
    for run in cases("pool", "runs") {
        let day = dec(&run["day"]);
        let spot = pool::cage_spot(v2(&run["rite"]), v2(&run["gate"]));
        let until = dec(&run["until"]);
        let mut door = pool::CageDoor::default();
        for f in run["frames"].as_array().expect("frames") {
            let t = dec(&f["t"]);
            let place =
                pool::broker_place(Some((day, 1500.0, 700.0)), !f["at"].is_null(), spot, [10.0, 0.0, -20.0], |_, _| {
                    4.0
                });
            let mut said: Vec<&str> = Vec::new();
            let mut press = Vec::new();
            let mut hover = Value::Null;
            if let Some(p) = place {
                let feet_same =
                    v3(&f["at"]["feet"]).is_some_and(|w| w.iter().zip(p.feet).all(|(a, b)| same_bits(*a, b)));
                if !feet_same {
                    bad.push(format!("feet {f} -> {p:?}"));
                }
                let near = v3(&f["feet"]).map(|ft| dfo_motor::jsmath::hypot2(ft[0] - p.feet[0], ft[2] - p.feet[2]));
                if door.tend(day, t, f["freed"] == json!(true), dec(&f["freedAt"]), near) {
                    said.push(pool::text::FREED);
                }
                match pool::press(f["mode"].as_str().expect("mode"), door.open, t, until) {
                    pool::Press::Say(s) => press.push(s),
                    pool::Press::Open => press.push("<open>"),
                }
                hover = json!(door.hover_sub());
            }
            let stands = place.is_some() && door.open;
            if json!(said) != f["said"]
                || json!(press) != f["press"]
                || json!(stands) != f["stands"]
                || hover != f["hover"]
            {
                bad.push(format!("{f} -> {said:?} {press:?} {stands} {hover}"));
            }
        }
    }
    report(bad);
}
