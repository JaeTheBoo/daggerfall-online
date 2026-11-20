//! The magic rules against the JS: every case in conformance/fixtures/magic, written by
//! `node conformance/run-all.mjs`, must come out the same here.

use dfo_magic::record::{num, SpellEffect, SpellRecord};
use dfo_magic::{alchemy, casting, cost, enchant, maker, power, prices, record};
use dfo_sheet::character::Character;
use serde_json::{json, Value};
use std::path::PathBuf;

fn load(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/magic").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("{} is missing: run `node conformance/run-all.mjs` in client-rs/", p.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

fn n(v: &Value) -> f64 {
    num(Some(v))
}

/// The same number, bit for bit where it matters: NaN is NaN, -0 is -0.
fn same(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a == b && a.is_sign_negative() == b.is_sign_negative())
}

#[track_caller]
fn eq_num(what: &str, got: f64, want: &Value) {
    assert!(same(got, n(want)), "{what}: got {got}, want {want}");
}

fn spell_of(v: &Value) -> SpellRecord {
    SpellRecord::from_value(v)
}

fn skills_of(live: &Value) -> Vec<f64> {
    live.as_array().unwrap().iter().map(n).collect()
}

#[test]
fn costs_match_the_js() {
    let f = load("cost.json");
    for (i, c) in f["cases"].as_array().unwrap().iter().enumerate() {
        let spell = spell_of(&c["spell"]);
        let live = skills_of(&c["live"]);
        let skill_of = |id: usize| live.get(id).copied().unwrap_or(f64::NAN);
        for (side, online) in [("off", false), ("on", true)] {
            let want = &c[side];
            for (k, e) in spell.effects.iter().enumerate() {
                let got = cost::effect_cost(e, &skill_of, online);
                eq_num(&format!("{i} {side} effect {k} gold"), got.gold, &want["effects"][k]["gold"]);
                eq_num(&format!("{i} {side} effect {k} sp"), got.sp, &want["effects"][k]["sp"]);
                assert_eq!(cost::effect_school(e) as u64, want["schools"][k].as_u64().unwrap(), "{i} school {k}");
            }
            let got = cost::calculate_cast_cost(&spell, &skill_of, online);
            eq_num(&format!("{i} {side} cast gold"), got.gold, &want["cast"]["gold"]);
            eq_num(&format!("{i} {side} cast sp"), got.sp, &want["cast"]["sp"]);
            eq_num(
                &format!("{i} {side} classic"),
                cost::classic_casting_cost(&spell, Some(&skill_of), online),
                &want["classic"],
            );
            eq_num(
                &format!("{i} {side} classic item"),
                cost::classic_casting_cost(&spell, None, online),
                &want["classicItem"],
            );
        }
    }
    for s in f["scaled"].as_array().unwrap() {
        let got = cost::skill_scaled_cost(n(&s[0]), n(&s[1]), n(&s[2]), s[3].as_bool().unwrap());
        eq_num(&format!("scaled {s}"), got, &s[4]);
    }
    for m in f["mods"].as_array().unwrap() {
        let answers: Vec<Option<f64>> =
            m["answers"].as_array().unwrap().iter().map(|a| if a == "throw" { None } else { Some(n(a)) }).collect();
        let frees: Vec<Option<bool>> = m["frees"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| if a == "throw" { None } else { Some(a == &json!(true)) })
            .collect();
        let mods: Vec<Box<dyn Fn(f64) -> Option<f64>>> =
            answers.iter().map(|a| Box::new(move |_sp: f64| *a) as Box<dyn Fn(f64) -> Option<f64>>).collect();
        let free: Vec<Box<dyn Fn() -> Option<bool>>> =
            frees.iter().map(|a| Box::new(move || *a) as Box<dyn Fn() -> Option<bool>>).collect();
        let mod_refs: Vec<&dyn Fn(f64) -> Option<f64>> = mods.iter().map(|b| b.as_ref()).collect();
        let free_refs: Vec<&dyn Fn() -> Option<bool>> = free.iter().map(|b| b.as_ref()).collect();
        let base = n(&m["base"]);
        let got = if m["portMods"].as_bool().unwrap() {
            cost::apply_player_cost_mods(base, &mod_refs, &free_refs)
        } else {
            base
        };
        eq_num(&format!("mods {m}"), got, &m["sp"]);
    }
    // the table holds exactly the JS's keys
    let mut keys = Vec::new();
    for t in -1..60 {
        for s in 0..256 {
            if cost::cost_row(t, s).is_some() {
                keys.push(format!("{t},{s}"));
            }
        }
    }
    let mut want: Vec<String> =
        f["table"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_string()).collect();
    keys.sort();
    want.sort();
    assert_eq!(keys, want);
}

fn slot_of(v: &Value) -> Option<maker::Slot> {
    if v.is_null() {
        return None;
    }
    Some(maker::Slot {
        kind: v.get("type").and_then(Value::as_f64),
        sub_type: v.get("subType").and_then(Value::as_f64),
        settings: v
            .get("settings")
            .and_then(Value::as_object)
            .map(|o| o.iter().map(|(k, x)| (k.clone(), n(x))).collect())
            .unwrap_or_default(),
    })
}

fn settings_of(v: &Value) -> SpellEffect {
    let mut s = maker::blank_effect_settings();
    for k in record::SETTING_KEYS {
        if let Some(x) = v.get(k) {
            s.set_setting(k, n(x));
        }
    }
    s
}

fn key_of(v: &Value) -> Option<(i64, i64)> {
    v.as_str().map(|k| {
        let (a, b) = k.split_once(',').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    })
}

fn record_json(r: &SpellRecord) -> Value {
    let mut v = serde_json::to_value(r).unwrap();
    // the JS writes -0 as "-0" and NaN as "NaN"; the records here hold only whole numbers
    if let Some(o) = v.as_object_mut() {
        o.remove("custom");
        if let Some(raw) = &r.index_raw {
            o.insert("index".into(), raw.clone());
        }
    }
    v
}

fn json_same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(_), _) | (_, Value::Number(_)) => same(n(a), n(b)),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, p)| y.get(k).is_some_and(|q| json_same(p, q)))
        }
        _ => a == b,
    }
}

#[test]
fn the_maker_matches_the_js() {
    let f = load("maker.json");
    for a in f["allowed"].as_array().unwrap() {
        let (t, s) = (a[0].as_i64().unwrap(), a[1].as_i64().unwrap());
        assert_eq!(u64::from(maker::allowed_targets_of(t, s)), a[2].as_u64().unwrap(), "targets {a}");
        assert_eq!(u64::from(maker::allowed_elements_of(t, s)), a[3].as_u64().unwrap(), "elements {a}");
    }
    for b in f["buttons"].as_array().unwrap() {
        let slots: Vec<Option<(i64, i64)>> = b["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.get("type").and_then(Value::as_i64).map(|t| (t, s["subType"].as_i64().unwrap())))
            .collect();
        let got = maker::update_allowed_buttons(&slots);
        assert_eq!(json!({"targets": got.targets, "elements": got.elements, "forced": got.forced}), b["out"], "{b}");
    }
    for r in f["flags"].as_array().unwrap() {
        let (fl, idx) = (r[0].as_u64().unwrap() as u8, r[1].as_u64().unwrap() as u8);
        let first = maker::first_allowed_index(fl).map_or(-1, i64::from);
        assert_eq!(first, r[2].as_i64().unwrap(), "first {r}");
        assert_eq!(u64::from(maker::enforce_selected(idx, fl)), r[3].as_u64().unwrap(), "enforce {r}");
        assert_eq!(u64::from(maker::cycle_allowed(idx, true, fl)), r[4].as_u64().unwrap(), "cycle+ {r}");
        assert_eq!(u64::from(maker::cycle_allowed(idx, false, fl)), r[5].as_u64().unwrap(), "cycle- {r}");
    }
    for c in f["settings"].as_array().unwrap() {
        let s = settings_of(&c["s"]);
        let field = c["f"].as_str().unwrap();
        let ek = key_of(&c["ek"]);
        let range = maker::spinner_range(field, ek);
        let want_range = c["range"].as_array().map(|r| (n(&r[0]), n(&r[1])));
        assert_eq!(range, want_range, "range {c}");
        let typed = match &c["v"] {
            Value::String(t) => t.parse::<f64>().unwrap_or(f64::NAN),
            v => n(v),
        };
        eq_num(&format!("clamp {c}"), maker::clamp_setting(field, typed, ek), &c["clamp"]);
        let step = maker::step_setting(&s, field, n(&c["d"]), ek);
        let set = maker::set_setting(&s, field, typed, ek);
        for k in record::SETTING_KEYS {
            eq_num(&format!("step {k} {c}"), step.setting(k).unwrap(), &c["step"][k]);
            eq_num(&format!("set {k} {c}"), set.setting(k).unwrap(), &c["set"][k]);
        }
    }
    for b in f["builds"].as_array().unwrap() {
        let i = &b["in"];
        let slots: Vec<Option<maker::Slot>> = i["slots"].as_array().unwrap().iter().map(slot_of).collect();
        let mut mint = maker::CustomIndexMint::default();
        let got = maker::build_custom_spell(
            &slots,
            n(&i["rangeType"]),
            n(&i["element"]),
            i["name"].as_str().unwrap(),
            n(&i["icon"]),
            Some(n(&i["index"])),
            &mut mint,
        );
        let mut want = b["spell"].clone();
        want.as_object_mut().unwrap().remove("custom");
        assert!(json_same(&record_json(&got), &want), "build {b}\n got {}", record_json(&got));
        let live = skills_of(&b["live"]);
        let skill_of = |id: usize| live.get(id).copied().unwrap_or(f64::NAN);
        for (k, sl) in slots.iter().enumerate() {
            let c = maker::edited_effect_cost(sl.as_ref(), &skill_of, false);
            eq_num(&format!("edited gold {k}"), c.gold, &b["edited"][k]["gold"]);
            eq_num(&format!("edited sp {k}"), c.sp, &b["edited"][k]["sp"]);
        }
    }
    for b in f["buys"].as_array().unwrap() {
        let slots: Vec<Option<f64>> =
            b["slots"].as_array().unwrap().iter().map(|s| s.get("type").and_then(Value::as_f64)).collect();
        let got = maker::validate_spell_purchase(
            b["book"].as_bool().unwrap(),
            &slots,
            n(&b["total"]),
            n(&b["goldCost"]),
            b["name"].as_str(),
        );
        let want = if b["ok"] == json!(true) {
            maker::Purchase::Ok
        } else if let Some(id) = b["textId"].as_u64() {
            maker::Purchase::Refused(id as u32)
        } else {
            assert_eq!(b["text"], maker::NO_EFFECTS_TEXT);
            maker::Purchase::NoEffects
        };
        assert_eq!(got, want, "buy {b}");
    }
    for m in f["mades"].as_array().unwrap() {
        let s = &m["s"];
        let spell = spell_of(s);
        let input = maker::MadeInput {
            spell: spell.clone(),
            name: s["name"].as_str().map(str::to_string),
            no_icon: s.get("noIcon").and_then(Value::as_bool),
        };
        assert_eq!(maker::made_by_maker(&spell), m["by"].as_bool().unwrap(), "madeByMaker {s}");
        assert_eq!(maker::what_it_does(&spell), m["what"].as_str().unwrap(), "whatItDoes {s}");
        match maker::made_spell_held(&input) {
            None => assert!(m["held"].is_null(), "held {s}"),
            Some(h) => {
                let mut want = m["held"].clone();
                let w = want.as_object_mut().unwrap();
                assert_eq!(w.remove("noIcon").and_then(|v| v.as_bool()), h.no_icon, "noIcon {s}");
                w.remove("custom");
                assert!(json_same(&record_json(&h.spell), &want), "held {s}\n got {}", record_json(&h.spell));
            }
        }
    }
    for r in f["indexes"].as_array().unwrap() {
        let i = n(&r[0]);
        assert_eq!(maker::is_ready_made_spell_index(i), r[1].as_bool().unwrap(), "ready-made {r}");
        eq_num(&format!("lastMade {r}"), maker::last_made_index_of(i), &r[2]);
    }
    for s in f["shops"].as_array().unwrap() {
        let rec = (!s[0].is_null()).then(|| SpellRecord {
            name: s[0].get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
            ..SpellRecord::default()
        });
        assert_eq!(maker::sold_in_shops(rec.as_ref()), s[1].as_bool().unwrap(), "shops {s}");
    }
    // the maker's effect list is the JS's own
    let want: Vec<maker::MakerEffect> = serde_json::from_value(load("maker-effects.json")).unwrap();
    assert_eq!(maker::maker_effects(), want.as_slice(), "data/maker-effects.json is stale: copy the fixture's");
}

#[test]
fn the_mint_steps_past_loaded_spells() {
    let mut mint = maker::CustomIndexMint::default();
    let loaded = [-1.0, -7.0, -45001.0, 3.0].map(|index| SpellRecord { index, ..SpellRecord::default() });
    mint.seed(loaded.iter());
    assert_eq!(mint.mint(), -8.0);
    assert_eq!(mint.mint(), -9.0);
}

#[test]
fn prices_match_the_js() {
    let f = load("prices.json");
    for h in f["holidays"].as_array().unwrap() {
        assert_eq!(u64::from(prices::holiday_id(n(&h[0]), n(&h[1]))), h[2].as_u64().unwrap(), "holiday {h}");
    }
    for p in f["presented"].as_array().unwrap() {
        eq_num(&format!("presented {p}"), prices::presented_cost(n(&p[0]), n(&p[1])), &p[2]);
    }
    for t in f["trades"].as_array().unwrap() {
        let sk = &t["sk"];
        let h = prices::Haggler {
            mercantile: sk.get("mercantile").map_or(0.0, n),
            personality: sk.get("personality").map_or(50.0, n),
        };
        let online = t["online"].as_bool().unwrap();
        eq_num(&format!("trade {t}"), prices::trade_buy_price(n(&t["c"]), n(&t["q"]), h, online), &t["trade"]);
        let shop = prices::Shop { quality: n(&t["q"]), factor: n(&t["factor"]) };
        eq_num(&format!("shop {t}"), prices::shop_price(n(&t["c"]), shop, h, online), &t["shop"]);
    }
    for c in f["chapter"].as_array().unwrap() {
        eq_num(&format!("chapter {c}"), prices::chapter_priced(n(&c[0]), n(&c[1])), &c[2]);
    }
}

#[test]
fn power_matches_the_js() {
    let f = load("power.json");
    for c in f["climbs"].as_array().unwrap() {
        let ev = &c["e"];
        let e: Character = serde_json::from_value(ev.clone()).unwrap();
        let school = c["school"].as_u64().unwrap() as usize;
        let online = c["online"].as_bool().unwrap();
        let who = |v: &Value| power::Who {
            is_player: v["isPlayer"] == json!(true),
            peer: v["peer"] == json!(true),
            served_player: v["servedPlayer"] == json!(true),
        };
        let caster = who(ev);
        let target = (!c["target"].is_null()).then(|| who(&c["target"]));
        let climb = power::fighting_climb(&e, school);
        eq_num(&format!("climb {c}"), climb, &c["climb"]);
        let potency = power::school_potency(caster.is_player, online, climb);
        eq_num(&format!("potency {c}"), potency, &c["potency"]);
        let own = power::own_spell_at(caster, target);
        assert_eq!(own, c["own"].as_bool().unwrap(), "own {c}");
        let destruction =
            power::school_potency(caster.is_player, online, power::fighting_climb(&e, cost::skills::DESTRUCTION));
        let pcts: Vec<f64> = c["pct"].as_array().unwrap().iter().map(n).collect();
        eq_num(&format!("mult {c}"), power::spell_power_mult(own, destruction, &pcts), &c["mult"]);
        let on_self = power::own_spell_on_self(caster, true, false);
        eq_num(&format!("self {c}"), if on_self { potency } else { 1.0 }, &c["self"]);
        eq_num(&format!("at {c}"), if own { potency } else { 1.0 }, &c["at"]);
        let pierce: Vec<f64> = c["pierce"].as_array().unwrap().iter().map(n).collect();
        eq_num(&format!("pierce {c}"), power::spell_pierce(own, &pierce), &c["pierced"]);
    }
}

#[test]
fn casting_matches_the_js() {
    let f = load("casting.json");
    for r in f["rates"].as_array().unwrap() {
        eq_num(&format!("speedRate {r}"), casting::speed_cast_rate(n(&r["spd"])), &r["speedRate"]);
        let e: Option<Character> = (!r["e"].is_null()).then(|| serde_json::from_value(r["e"].clone()).unwrap());
        let mods: Vec<f64> = r["mods"].as_array().unwrap().iter().map(n).collect();
        eq_num(&format!("rate {r}"), casting::cast_rate(e.as_ref(), &mods), &r["rate"]);
        eq_num(&format!("valid {r}"), casting::valid_cast_rate(n(&r["r"])), &r["valid"]);
        eq_num(&format!("release {r}"), casting::cast_release_s(n(&r["r"])), &r["release"]);
        eq_num(&format!("end {r}"), casting::cast_end_s(n(&r["r"])), &r["end"]);
    }
    for (i, ops) in f["anims"].as_array().unwrap().iter().enumerate() {
        let mut a = casting::SpellCastAnim::default();
        let mut holds: Vec<bool> = Vec::new();
        let mut at = 0usize;
        let mut fired = 0u64;
        for (k, op) in ops.as_array().unwrap().iter().enumerate() {
            if let Some(el) = op.get("play") {
                let h = op["holds"].as_array().map(|l| l.iter().map(|b| b == &json!(true)).collect::<Vec<_>>());
                let ok = a.play_one_shot(n(el), h.is_some(), n(&op["rate"]));
                assert_eq!(ok, op["ok"].as_bool().unwrap(), "{i}/{k} play");
                if ok {
                    holds = h.unwrap_or_default();
                    at = 0;
                }
            } else {
                let mut ask = || {
                    let b = holds.get(at).copied().unwrap_or(false);
                    at += 1;
                    b
                };
                let t = a.tick(n(&op["tick"]), &mut ask);
                assert_eq!(t.released, op["released"].as_bool().unwrap(), "{i}/{k} released");
                fired += u64::from(t.fired);
            }
            assert_eq!(fired, op["fired"].as_u64().unwrap(), "{i}/{k} fired");
            assert_eq!(i64::from(a.current_frame()), op["frame"].as_i64().unwrap(), "{i}/{k} frame");
            assert_eq!(i64::from(a.frame_index()), op["index"].as_i64().unwrap(), "{i}/{k} index");
            assert_eq!(a.is_playing(), op["playing"].as_bool().unwrap(), "{i}/{k} playing");
            assert_eq!(a.recovering(), op["recovering"].as_bool().unwrap(), "{i}/{k} recovering");
            assert_eq!(a.release_held(), op["held"].as_bool().unwrap(), "{i}/{k} held");
        }
    }
    for r in f["readied"].as_array().unwrap() {
        let sp = (!r[0].is_null()).then(|| (n(&r[0]["rangeType"]), n(&r[0]["element"])));
        let got = casting::readied_hands_frame(sp, r[1].as_bool().unwrap()).map_or(-1, i64::from);
        assert_eq!(got, r[2].as_i64().unwrap(), "readied {r}");
    }
    for r in f["files"].as_array().unwrap() {
        assert_eq!(casting::magic_anim_filename(n(&r[0])), r[1].as_str(), "file {r}");
    }
    for r in f["rolls"].as_array().unwrap() {
        let e = SpellEffect::from_value(&r["e"]);
        let draws: Vec<f64> = r["draws"].as_array().unwrap().iter().map(n).collect();
        let mut k = 0;
        let mut roll = || {
            k += 1;
            draws[k - 1]
        };
        eq_num(&format!("roll {r}"), casting::roll_magnitude(&e, n(&r["lvl"]), &mut roll), &r["got"]);
    }
}

#[test]
fn the_ready_gate_keeps_dfus_order() {
    use casting::{ready_spell, Ready, ReadyAsk};
    let ask = ReadyAsk { magicka: 10.0, cost: 20.0, range_type: 2.0, ..ReadyAsk::default() };
    assert_eq!(ready_spell(ReadyAsk { barred: true, silenced: true, ..ask }), Ready::Barred);
    assert_eq!(ready_spell(ReadyAsk { silenced: true, cast_in_progress: true, ..ask }), Ready::Silenced);
    assert_eq!(ready_spell(ReadyAsk { cast_in_progress: true, ..ask }), Ready::Busy);
    assert_eq!(ready_spell(ask), Ready::NoSpellPoints { cost: 20.0 });
    assert_eq!(
        ready_spell(ReadyAsk { free: true, silenced: true, ..ask }),
        Ready::Readied { cost: 0.0, caster_only: false }
    );
    assert_eq!(
        ready_spell(ReadyAsk { magicka: 20.0, range_type: 0.0, ..ask }),
        Ready::Readied { cost: 20.0, caster_only: true }
    );
}

fn settings_map(v: &Value) -> alchemy::PotionSettings {
    alchemy::PotionSettings(v.as_object().unwrap().iter().map(|(k, x)| (k.clone(), n(x))).collect())
}

#[test]
fn alchemy_matches_the_js() {
    let f = load("alchemy.json");
    let pots = alchemy::potions();
    let want = f["potions"].as_array().unwrap();
    assert_eq!(pots.len(), want.len());
    for (p, w) in pots.iter().zip(want) {
        assert_eq!(p.id, w["id"].as_str().unwrap());
        assert_eq!(p.name, w["name"].as_str().unwrap());
        assert_eq!(p.tier as u64, w["tier"].as_u64().unwrap(), "{}", p.id);
        eq_num(&format!("rank {}", p.id), p.rank, &w["rank"]);
        assert_eq!(i64::from(p.key), w["key"].as_i64().unwrap(), "{}", p.id);
        eq_num(&format!("price {}", p.id), p.price, &w["price"]);
        assert_eq!(alchemy::potent_lasts(Some(p)), w["lasts"].as_bool().unwrap(), "lasts {}", p.id);
        assert_eq!(alchemy::potent_able(Some(p)), w["able"].as_bool().unwrap(), "able {}", p.id);
        eq_num(&format!("firstXp {}", p.id), alchemy::brew_first_xp(p), &w["firstXp"]);
    }
    for k in f["keys"].as_array().unwrap() {
        let key = k[0].as_str().unwrap();
        assert_eq!(alchemy::key_template(key), k[1].as_f64(), "{k}");
        assert!(alchemy::ingredient_keys(k[1].as_f64().unwrap()).contains(&key) || !key.starts_with('p'), "{k}");
    }
    for s in f["spends"].as_array().unwrap() {
        let p = s["id"].as_str().and_then(alchemy::potion_by_id);
        let got = match s["keys"].as_array() {
            None => None,
            Some(l) => alchemy::brew_spends(p, &l.iter().map(Value::as_str).collect::<Vec<_>>()),
        };
        let got = got.map(|l| l.into_iter().map(|(key, n)| json!({"key": key, "n": n})).collect::<Vec<_>>());
        assert_eq!(json!(got), s["out"], "spends {s}");
    }
    for b in f["brewKeys"].as_array().unwrap() {
        let p = b["id"].as_str().and_then(alchemy::potion_by_id);
        let held = |k: &str| b["held"].get(k).map_or(0.0, n);
        assert_eq!(json!(alchemy::brew_keys(p, &held)), b["out"], "brewKeys {b}");
    }
    for c in f["counts"].as_array().unwrap() {
        let rank = n(&c["rank"]);
        let p = c["id"].as_str().and_then(alchemy::potion_by_id);
        let spec = c["spec"].as_str();
        assert_eq!(u64::from(alchemy::brew_count(rank, spec, p)), c["count"].as_u64().unwrap(), "count {c}");
        let chance =
            alchemy::potent_chance(rank, c["distiller"].as_bool().unwrap(), n(&c["unbruised"]), n(&c["steps"]));
        eq_num(&format!("chance {c}"), chance, &c["chance"]);
        if let Some(p) = p {
            eq_num(&format!("xp {c}"), alchemy::brew_xp(p, rank), &c["xp"]);
        }
        let r = (!c["tier"].is_null())
            .then(|| alchemy::PieceRecipe { tier: n(&c["tier"]), counter_made: c["counter"].as_bool().unwrap() });
        let dxp = alchemy::disenchant_xp(r, rank, n(&c["ess"]), c["own"].as_bool().unwrap());
        eq_num(&format!("dxp {c}"), dxp, &c["dxp"]);
        eq_num(&format!("discount {c}"), alchemy::enchant_discount_pct(rank, None), &c["discount"]);
        eq_num(&format!("efficient {c}"), alchemy::enchant_discount_pct(rank, Some("efficient")), &c["efficient"]);
    }
    for p in f["potent"].as_array().unwrap() {
        let got = alchemy::potent_effect(&settings_map(&p["e"]), n(&p["pct"]), n(&p["lvl"]));
        let want = settings_map(&p["out"]);
        let keys = |s: &alchemy::PotionSettings| s.0.keys().cloned().collect::<Vec<_>>();
        assert_eq!(keys(&got), keys(&want), "potent keys {p}");
        for (k, v) in &want.0 {
            assert!(same(got.0[k], *v), "potent {k} {p}: got {}", got.0[k]);
        }
    }
    for g in f["gold"].as_array().unwrap() {
        eq_num(&format!("gold {g}"), alchemy::enchant_gold(n(&g[0]), n(&g[1])), &g[2]);
    }
    for e in f["essence"].as_array().unwrap() {
        eq_num(&format!("essence {e}"), alchemy::essence_of(n(&e[0]), false), &e[1]);
        eq_num(&format!("essence x2 {e}"), alchemy::essence_of(n(&e[0]), true), &e[2]);
    }
    for t in f["tiers"].as_array().unwrap() {
        assert_eq!(alchemy::potion_tier(n(&t[0])) as u64, t[1].as_u64().unwrap(), "tier {t}");
    }
    // the embedded tables are the JS's own
    let recipes: Vec<alchemy::Recipe> = serde_json::from_value(load("potion-recipes.json")).unwrap();
    assert_eq!(alchemy::recipes(), recipes.as_slice(), "data/potion-recipes.json is stale: copy the fixture's");
    let data = load("alchemy-data.json");
    let embedded: Value = serde_json::from_str(include_str!("../data/alchemy-data.json")).unwrap();
    assert_eq!(embedded, data, "data/alchemy-data.json is stale: copy the fixture's");
}

fn row_of(v: &Value) -> enchant::Row {
    enchant::Row {
        enchant_cost: v.get("enchantCost").map(n),
        forced: v.get("parentEnchantment").is_some_and(|p| n(p) != 0.0),
        soul: (v["type"] == "SoulBound").then(|| v["param"].as_str().unwrap_or_default().to_string()),
    }
}

#[test]
fn enchanting_matches_the_js() {
    let f = load("enchant.json");
    for m in f["mult"].as_array().unwrap() {
        let got = if m[0] == "w" {
            enchant::weapon_enchantment_multiplier(n(&m[1]))
        } else {
            enchant::armor_enchantment_multiplier(n(&m[1]))
        };
        eq_num(&format!("mult {m}"), got, &m[2]);
    }
    for l in f["lists"].as_array().unwrap() {
        let powers: Vec<enchant::Row> = l["powers"].as_array().unwrap().iter().map(row_of).collect();
        let sides: Vec<enchant::Row> = l["sides"].as_array().unwrap().iter().map(row_of).collect();
        eq_num("list", enchant::enchantment_list_cost(&powers, false), &l["list"]);
        eq_num("forced", enchant::enchantment_list_cost(&powers, true), &l["forced"]);
        eq_num("total", enchant::total_enchantment_cost(&powers, &sides), &l["total"]);
        eq_num("goldCost", enchant::total_gold_cost(&powers), &l["goldCost"]);
        let item = &l["item"];
        let has = !item.is_null();
        let group = item["group"].as_str().unwrap_or_default();
        let material = n(&item["material"]);
        if has {
            eq_num(
                &format!("power {l}"),
                enchant::item_enchantment_power(n(&l["basePower"]), group, material),
                &l["power"],
            );
        }
        let picker = enchant::open_picker_decision(l["sel"].as_bool().unwrap(), has, powers.len(), sides.len());
        match picker {
            None => assert_eq!(l["picker"]["kind"], "open", "{l}"),
            Some(t) => assert_eq!(l["picker"]["text"], t, "{l}"),
        }
        // the decision's lookup finds no template, so its base is 0
        let maker_item = has.then(|| enchant::MakerItem {
            aetheric: item["rarity"] == "aetheric",
            power: enchant::item_enchantment_power(0.0, group, material),
            kept_cost: 0.0,
        });
        let souls: Option<Vec<String>> =
            l["souls"].as_array().map(|s| s.iter().map(|x| x.as_str().unwrap().to_string()).collect());
        let got = enchant::enchant_decision(
            maker_item,
            &powers,
            &sides,
            n(&l["gold"]),
            n(&l["discountPct"]),
            souls.as_deref(),
        );
        let d = &l["decision"];
        let kind = match got {
            enchant::Enchant::NoItem => "noItem",
            enchant::Enchant::Refused => "refused",
            enchant::Enchant::NoEnchantments => "noEnchantments",
            enchant::Enchant::SoulGone => "soulGone",
            enchant::Enchant::NoGold { gold_cost } => {
                eq_num("goldCost", gold_cost, &d["goldCost"]);
                "noGold"
            }
            enchant::Enchant::OverLimit { cost, power } => {
                eq_num("cost", cost, &d["cost"]);
                eq_num("power", power, &d["power"]);
                "overLimit"
            }
            enchant::Enchant::Enchant { gold_cost, cost, power } => {
                eq_num("goldCost", gold_cost, &d["goldCost"]);
                eq_num("cost", cost, &d["cost"]);
                eq_num("power", power, &d["power"]);
                "enchant"
            }
        };
        assert_eq!(d["kind"], kind, "decision {l}");
        assert_eq!(d["text"], got.text(), "decision text {l}");
        assert_eq!(l["refuses"].as_bool().unwrap(), item["rarity"] == "aetheric");
    }
}

struct Files(Vec<SpellRecord>);
impl record::SpellFiles for Files {
    fn spells_std(&self) -> Vec<SpellRecord> {
        self.0.clone()
    }
}

#[test]
fn records_match_the_js() {
    let f = load("records.json");
    for m in f["merges"].as_array().unwrap() {
        let mut records: Vec<SpellRecord> = m["records"].as_array().unwrap().iter().map(spell_of).collect();
        let assets: Vec<Vec<Value>> =
            m["assets"].as_array().unwrap().iter().map(|a| a.as_array().unwrap().clone()).collect();
        record::merge_spell_records(&mut records, &assets);
        let got: Vec<Value> = records.iter().map(record_json).collect();
        assert!(json_same(&json!(got), &m["out"]), "merge {m}\n got {}", json!(got));
        let by =
            record::standard_spells(&Files(m["records"].as_array().unwrap().iter().map(spell_of).collect()), &assets);
        let keys: Vec<Value> = by.iter().map(|r| record_json(r)["index"].clone()).collect();
        assert!(json_same(&json!(keys), &m["byIndex"]), "byIndex {m}\n got {}", json!(keys));
    }
    let one = record::spell_record_from_json(&json!({"spellName": "Solo", "index": 5}), None);
    assert!(json_same(&record_json(&one), &f["one"]), "one: {}", record_json(&one));
}

fn opt_num(got: Option<f64>, want: &Value) -> bool {
    match got {
        None => want.is_null(),
        Some(g) => !want.is_null() && same(g, n(want)),
    }
}

#[test]
fn item_maker_tables_match_the_js() {
    for (name, text) in [
        ("enchanting-data.json", include_str!("../data/enchanting-data.json")),
        ("paths-data.json", include_str!("../data/paths-data.json")),
    ] {
        let embedded: Value = serde_json::from_str(text).unwrap();
        assert_eq!(embedded, load(name), "data/{name} is stale: copy the fixture's");
    }
    let f = load("enchant2.json");
    for c in f["costs"].as_array().unwrap() {
        let key = c["k"].as_str().unwrap();
        let param = (c["given"] == json!(true)).then_some(&c["p"]);
        let cost = enchant::enchantment_cost(key, param);
        assert!(opt_num(cost, &c["cost"]), "cost {c}: got {cost:?}");
        // enchantmentSettings' param: the one given, else the row's default
        let p = cost.map(|_| param.map_or_else(|| json!(enchant::default_param(key)), Value::clone));
        assert!(json_same(&p.unwrap_or(Value::Null), &c["settings"]), "settings {c}");
    }
    let mut templates = enchant::Templates { rri_armor: true, ..Default::default() };
    for c in f["customs"].as_array().unwrap() {
        templates.customs.insert(c[0].as_i64().unwrap(), c[1].as_f64());
    }
    for p in f["pieces"].as_array().unwrap() {
        let item = &p["item"];
        assert_eq!(json!(enchant::crafted_jewel_recipe(item).map(|r| r.id)), p["jewel"], "jewel {p}");
        assert!(opt_num(enchant::crafted_jewel_points(item, &templates), &p["jewelPoints"]), "jewelPoints {p}");
        eq_num(&format!("power {p}"), enchant::item_enchantment_power_of(item, &templates), &p["power"]);
        let rows = item["enchantments"].as_array().map_or(&[][..], Vec::as_slice);
        for (e, want) in rows.iter().zip(p["rowCost"].as_array().unwrap()) {
            assert!(opt_num(enchant::enchantment_row_cost(e), want), "rowCost {e} {p}");
        }
        for (on, k) in [(false, "off"), (true, "on")] {
            let w = &p[k];
            assert_eq!(enchant::rare_keeps(item, on), w["rare"] == json!(true), "rare {k} {p}");
            assert_eq!(enchant::gilded_keeps(item, on), w["gilded"] == json!(true), "gilded {k} {p}");
            assert!(opt_num(enchant::kept_cost(item, on), &w["kept"]), "kept {k} {p}");
            let powers = [enchant::Row { enchant_cost: Some(100.0), ..Default::default() }];
            let got = enchant::enchant_decision(
                Some(enchant::MakerItem::of(item, &templates, on)),
                &powers,
                &[],
                1e9,
                0.0,
                None,
            );
            let want = &w["decision"];
            let ok = match got {
                enchant::Enchant::Refused => want["kind"] == "refused",
                enchant::Enchant::OverLimit { cost, power } => {
                    want["kind"] == "overLimit" && same(cost, n(&want["cost"])) && same(power, n(&want["power"]))
                }
                enchant::Enchant::Enchant { gold_cost, cost, power } => {
                    want["kind"] == "enchant"
                        && same(gold_cost, n(&want["goldCost"]))
                        && same(cost, n(&want["cost"]))
                        && same(power, n(&want["power"]))
                }
                _ => false,
            };
            assert!(ok, "decision {k} {p}\n got {got:?}");
        }
    }
    let rri = enchant::Templates {
        overrides: (0..2000).map(|i| (i, Some(1000.0))).collect(),
        rri_armor: true,
        ..Default::default()
    };
    for r in f["rriPowers"].as_array().unwrap() {
        eq_num(&format!("rri {r}"), enchant::item_enchantment_power_of(&r["item"], &rri), &r["power"]);
    }
    for j in f["jewelPcts"].as_array().unwrap() {
        let r = enchant::jewel_by_id(j[0].as_str().unwrap()).unwrap();
        for (k, hand) in [None, Some(1.0), Some(2.0)].into_iter().enumerate() {
            eq_num(&format!("pct {j}"), enchant::jewel_points_pct(r, hand), &j[1][k]);
            eq_num(&format!("points {j}"), enchant::jewel_points(r, 1800.0, hand), &j[2][k]);
        }
    }
}

#[test]
fn signature_school_matches_the_js() {
    let f = load("enchant2.json");
    for c in f["casts"].as_array().unwrap() {
        let ev = &c["e"];
        let e: Character = serde_json::from_value(ev.clone()).unwrap();
        let who = power::Who {
            is_player: ev["isPlayer"] == json!(true),
            peer: ev["peer"] == json!(true),
            served_player: false,
        };
        let path = ev["arcanePath"].as_str();
        let spell = SpellRecord::from_value(&c["spell"]);
        let school = c["school"].as_u64().unwrap() as usize;
        assert_eq!(json!(power::path_held(&e, who, path).map(|p| &p.0)), c["held"], "held {c}");
        assert_eq!(json!(power::path_cast_school(&e, who, path, &spell, school)), c["got"], "school {c}");
    }
}

#[test]
fn shop_sales_match_the_js() {
    let f = load("enchant2.json");
    assert_eq!(f["consts"], json!({"share": prices::ONLINE_SALE_SHARE, "weight": prices::ONLINE_SALE_SKILL_WEIGHT}));
    for s in f["sales"].as_array().unwrap() {
        let h = prices::Haggler { mercantile: n(&s["sk"]["mercantile"]), personality: n(&s["sk"]["personality"]) };
        let got = prices::trade_sell_price(n(&s["c"]), n(&s["q"]), h, s["online"] == json!(true));
        eq_num(&format!("sale {s}"), got, &s["got"]);
    }
}
