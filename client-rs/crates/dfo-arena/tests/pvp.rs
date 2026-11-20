//! Replays `conformance/arena-pvp.fixture.mjs`: every PvP rule the JS answered, asked again of the port. A number the
//! fixture wrote as `{ $f: hex }` is compared bit for bit.
use std::collections::BTreeMap;

use dfo_arena::pvp::remains_book::{ItemId, PileId, PileTag, PoolId, RemainsHost, RemainsRec, WildRemains};
use dfo_arena::pvp::{fight, flag, hud, kit, receipt, referee, remains, rules, set, text::Text, villain, vitals};
use serde_json::{json, Map, Value};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/arena-pvp/cases.json");

/// A fixture number: a JSON number, `{ $f: hex }`, or NaN for null.
fn f(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::Object(o) if o.contains_key("$f") => {
            f64::from_bits(u64::from_str_radix(o["$f"].as_str().unwrap(), 16).unwrap())
        }
        _ => f64::NAN,
    }
}
fn of(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
/// A number as the fixture writes it.
fn enc(x: f64) -> Value {
    if x.is_finite() && x.trunc() == x && x.abs() <= 9_007_199_254_740_991.0 && !(x == 0.0 && x.is_sign_negative()) {
        json!(x as i64)
    } else {
        let b = if x.is_nan() { 0x7ff8_0000_0000_0000 } else { x.to_bits() };
        json!({ "$f": format!("{:08x}{:08x}", b >> 32, b & 0xffff_ffff) })
    }
}
/// A value with every number as the fixture writes it.
fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => enc(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) if !o.contains_key("$f") => Value::Object(o.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        v => v,
    }
}
/// A fixture value with its `{ $f }` numbers back as numbers.
fn dec(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.contains_key("$f") => {
            serde_json::Number::from_f64(f(v)).map_or(Value::Null, Value::Number)
        }
        Value::Array(a) => Value::Array(a.iter().map(dec).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), dec(v))).collect()),
        v => v.clone(),
    }
}
fn txt(t: Option<Text>) -> Value {
    t.map_or(Value::Null, |t| Value::String(t.english()))
}
fn s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn slot_v(s: &kit::KitSlot) -> Value {
    json!({ "id": s.id, "pick": s.pick, "icon": s.icon })
}
fn slots_v(l: &[kit::KitSlot]) -> Value {
    Value::Array(l.iter().map(slot_v).collect())
}
fn slots_of(v: &Value) -> Vec<kit::KitSlot> {
    v.as_array().unwrap().iter().map(|x| kit::kit_slot_of(x, 0)).collect()
}
fn entry_v(e: &Option<set::SetEntry>) -> Value {
    match e {
        None => Value::Null,
        Some(set::SetEntry::Kit { kit, name }) => json!({ "type": "kit", "kit": slot_v(kit), "name": name }),
        Some(set::SetEntry::Item { kind, key, name }) => {
            json!({ "type": "item", "kind": kind, "key": key, "name": name })
        }
    }
}
fn store_v(st: &set::PvpStore) -> Value {
    json!({ "set": st.set.iter().map(entry_v).collect::<Vec<_>>(), "made": slots_v(&st.made) })
}
fn effects_v(fx: &[kit::KitEffect]) -> Value {
    serde_json::to_value(fx).unwrap()
}
fn kit_size(a: &Value) -> kit::KitSize {
    kit::KitSize {
        skill: f(&a["skill"]),
        level: f(&a["level"]),
        max_health: f(&a["maxHealth"]),
        max_magicka: if a.get("maxMagicka").is_some() { f(&a["maxMagicka"]) } else { 0.0 },
    }
}
fn effect_of(v: &Value) -> Option<rules::ActiveEffect> {
    let o = v.as_object()?;
    let flag = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
    Some(rules::ActiveEffect {
        kind: o["kind"].as_str().unwrap().to_owned(),
        permanent: flag("permanent"),
        bundle_duel: flag("bundleDuel"),
        bundle_kit: flag("bundleKit"),
        held_item: flag("heldItem"),
        bundle_self_cast: flag("bundleSelfCast"),
        bundle_ally: flag("bundleAlly"),
    })
}
/// An effect back as the fixture held it: its own keys alone.
fn effect_v(e: &Option<rules::ActiveEffect>, like: &Value) -> Value {
    let Some(e) = e else { return Value::Null };
    let mut o = Map::new();
    o.insert("kind".into(), e.kind.clone().into());
    let src = like.as_object();
    for (k, v) in [
        ("permanent", e.permanent),
        ("bundleDuel", e.bundle_duel),
        ("bundleKit", e.bundle_kit),
        ("heldItem", e.held_item),
        ("bundleSelfCast", e.bundle_self_cast),
        ("bundleAlly", e.bundle_ally),
    ] {
        if src.is_some_and(|s| s.contains_key(k)) {
            o.insert(k.into(), v.into());
        }
    }
    Value::Object(o)
}
fn effects_of(v: &Value) -> Vec<Option<rules::ActiveEffect>> {
    v.as_array().unwrap().iter().map(effect_of).collect()
}
/// Kept entries back in the fixture's shape: each matched to the first unused input entry it equals.
fn kept_v(kept: &[Option<rules::ActiveEffect>], src: &Value) -> Value {
    let srcs = src.as_array().unwrap();
    Value::Array(
        kept.iter()
            .map(|e| {
                let like = srcs.iter().find(|x| effect_of(x) == *e).cloned().unwrap_or(Value::Null);
                effect_v(e, &like)
            })
            .collect(),
    )
}

/// The ledgers' digest, as the fixture hashes them.
fn vitals_hash(v: &Option<vitals::Vitals>) -> Value {
    let Some(v) = v else { return Value::Null };
    let mut xs = vec![if v.heard { 1.0 } else { 0.0 }, v.mp, v.fp, v.credit, v.credit_at, v.at];
    for u in [1u8, 2, 3] {
        xs.push(v.potion.get(&u).copied().unwrap_or(f64::NAN));
    }
    xs.extend([v.shield_to, v.absorb_to, v.regen_to, v.cast_c, v.cast_at, v.cast_to.len() as f64]);
    for t in &v.cast_to {
        xs.extend(t.encode_utf16().map(f64::from));
    }
    xs.extend([v.shafts, v.shaft_at, v.fast_k, v.fast_at]);
    for (k, (n, at)) in &v.swings {
        xs.extend(k.encode_utf16().map(f64::from));
        xs.extend([*n, *at]);
    }
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for x in xs {
        let x = if x.is_nan() { f64::NAN } else { x };
        for byte in x.to_le_bytes() {
            h = (h ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    json!(format!("{:08x}", h & 0xffff_ffff))
}

fn vitals_run(a: &Value) -> Value {
    let mut fi = vitals::VitalFighter::new(f(&a["max"]));
    let mut out = Vec::new();
    for op in a["ops"].as_array().unwrap() {
        let now = f(&op["now"]);
        let r: Value = match op["op"].as_str().unwrap() {
            "report" => {
                let rep = &op["report"];
                let uses = rep["use"].as_array().map(|l| l.iter().map(f).collect());
                let report = vitals::VitReport { mp: f(&rep["mp"]), fp: f(&rep["fp"]), uses };
                let o = &op["o"];
                let opts = vitals::VitReportOpts {
                    flagged: b(&o["flagged"]),
                    fresh: b(&o["fresh"]),
                    cl: of(&o["cl"]),
                    resto: f(&o["resto"]),
                };
                vitals::vitals_report(&mut fi, &report, now, &opts);
                Value::Null
            }
            "payMagicka" => vitals::pay_magicka(&mut fi, f(&op["pct"]), now).into(),
            "payFatigue" => vitals::pay_fatigue(&mut fi, f(&op["n"]), now).into(),
            "shaftPaid" => vitals::shaft_paid(&mut fi, now).into(),
            "bowFastCut" => enc(vitals::bow_fast_cut(&mut fi, f(&op["d"]), now, of(&op["w"]))),
            "swingPaid" => vitals::swing_paid(&mut fi, op["to"].as_str().unwrap(), now).into(),
            "creditHeal" => {
                vitals::credit_heal(&mut fi, f(&op["hp"]), now);
                Value::Null
            }
            "healCredit" => enc(vitals::heal_credit(&mut fi, now)),
            "spendCredit" => {
                vitals::spend_credit(&mut fi, f(&op["n"]), now);
                Value::Null
            }
            "shieldPaid" => vitals::shield_paid(&fi, now).into(),
            "kitLanded" => {
                vitals::kit_landed(&mut fi, op["id"].as_str().unwrap(), now, of(&op["hp"]), f(&op["resto"]));
                Value::Null
            }
            "castPaid" => vitals::cast_paid(&mut fi, of(&op["c"]), op["to"].as_str().unwrap(), now).into(),
            "absorbLanded" => {
                vitals::absorb_landed(&mut fi, now);
                Value::Null
            }
            "runPaid" => {
                vitals::run_paid(&mut fi, f(&op["m"]), f(&op["ms"]), now);
                Value::Null
            }
            "vitalsCarry" => {
                vitals::vitals_carry(&fi).map_or(Value::Null, |(mp, fp)| json!({ "mp": enc(mp), "fp": enc(fp) }))
            }
            "vitalsTake" => {
                let c = op["c"].as_object().map(|c| (f(&c["mp"]), f(&c["fp"])));
                vitals::vitals_take(&mut fi, c, now);
                Value::Null
            }
            o => panic!("vitals op {o}"),
        };
        out.push(json!({ "state": vitals_hash(&fi.vitals), "out": r }));
    }
    Value::Array(out)
}

fn body_v(b: Option<&fight::Body>) -> Value {
    b.map_or(Value::Null, |b| {
        norm(json!({ "s": b.s, "items": b.items, "sub": b.sub, "room": b.room, "at": b.at, "picked": b.picked, "offered": b.offered }))
    })
}

fn fight_run(ops: &Value) -> Value {
    let mut w = fight::WildFight::new();
    let (mut can, mut fair, mut mode) = (true, true, "ok".to_string());
    let peers = ["p1", "p2", "p3", "p4"];
    let mut out = Vec::new();
    for op in ops.as_array().unwrap() {
        let now = f(&op["now"]);
        let mut sent: Vec<Value> = Vec::new();
        let mut bodies: Vec<Value> = Vec::new();
        let ok = mode == "ok";
        let mut send = |d: &Value, room: Option<&str>| {
            sent.push(json!({ "d": d, "room": room }));
            ok
        };
        let r: Value = match op["op"].as_str().unwrap() {
            "can" => {
                can = b(&op["v"]);
                Value::Null
            }
            "fair" => {
                fair = b(&op["v"]);
                Value::Null
            }
            "send" => {
                mode = op["v"].as_str().unwrap().to_owned();
                Value::Null
            }
            "blow" => {
                let n = w.blow(
                    op["to"].as_str().unwrap(),
                    op["kind"].as_str().unwrap(),
                    op["body"].as_object().unwrap(),
                    can,
                    fair,
                    &mut send,
                );
                json!(n)
            }
            "offerWorn" => w
                .offer_worn(
                    op["killer"].as_str().unwrap(),
                    op["s"].as_str().unwrap(),
                    op["records"].as_array().unwrap(),
                    &mut send,
                )
                .into(),
            "fell" => {
                w.fell(op["peer"].as_str().unwrap(), op["r"].as_str().unwrap(), s(&op["room"]), now);
                Value::Null
            }
            "frame" => {
                if let Some(o) = w.on_frame(op["peer"].as_str().unwrap(), &op["d"], s(&op["sub"]), now) {
                    bodies.push(json!({ "from": o.from, "b": { "s": o.s, "items": o.items, "sub": o.sub } }));
                }
                Value::Null
            }
            "pick" => w.pick(op["peer"].as_str().unwrap(), f(&op["i"]), now, &mut send).into(),
            "tick" => {
                w.tick(now);
                Value::Null
            }
            "reset" => {
                w.reset();
                Value::Null
            }
            _ => Value::Null,
        };
        let body: Map<String, Value> = peers.iter().map(|p| (p.to_string(), body_v(w.body(p, now)))).collect();
        out.push(norm(json!({
            "out": r,
            "sent": sent,
            "bodies": bodies,
            "look": { "bodies": w.bodies(now), "body": body },
        })));
    }
    Value::Array(out)
}

fn flag_run(a: &Value) -> Value {
    let mut host = flag::PvpFlagHost::new();
    let mut ctx = flag::FlagCtx { now: 0.0, zone: true, level: f(&a["level"]), me: Some("me".into()) };
    let peers = ["me", "p1", "p2", "p3"];
    let mut res = Vec::new();
    for op in a["ops"].as_array().unwrap() {
        ctx.now = f(&op["now"]);
        let mut out = flag::FlagOut::default();
        let r: Value = match op["op"].as_str().unwrap() {
            "zone" => {
                ctx.zone = b(&op["v"]);
                Value::Null
            }
            "level" => {
                ctx.level = f(&op["v"]);
                Value::Null
            }
            "toggle" => host.toggle(&ctx, &mut out).into(),
            "leave" => host.leave(&ctx, &mut out).into(),
            "beat" => {
                host.beat(&ctx, &mut out);
                Value::Null
            }
            "name" => {
                host.note_name(op["id"].as_str().unwrap(), s(&op["name"]));
                Value::Null
            }
            "heard" => host.heard(&op["g"], &ctx, &mut out).into(),
            o => panic!("flag op {o}"),
        };
        let said: Vec<Value> = out
            .said
            .iter()
            .flat_map(|l| [json!(l.line.english()), json!(format!("talk:{}", l.line.english()))])
            .collect();
        let now = ctx.now;
        res.push(norm(json!({
            "out": r,
            "said": said,
            "flags": out.sent,
            "look": {
                "on": host.on(),
                "fair": host.on(),
                "left": host.fight_left(now),
                "villainy": host.villainy(),
                "hits": host.hits(),
                "mine": host.my_skull(now).map(flag::Skull::as_str),
                "skulls": peers.iter().map(|p| host.skull_of(p, now).map(flag::Skull::as_str)).collect::<Vec<_>>(),
                "foes": peers.iter().map(|p| host.foe_of(p, now)).collect::<Vec<_>>(),
                "flagOf": peers.iter().map(|p| host.flag_of(p)).collect::<Vec<_>>(),
                "names": peers.iter().map(|p| host.name_of(p)).collect::<Vec<_>>(),
            },
        })));
    }
    Value::Array(res)
}

fn spell_view(sp: &Value) -> rules::SpellView {
    rules::SpellView {
        pvp_kit: sp.get("pvpKit").is_some_and(|v| !v.is_null()),
        range_type: sp.get("rangeType").and_then(Value::as_f64),
        effect_types: sp
            .get("effects")
            .and_then(Value::as_array)
            .map(|l| l.iter().map(|e| e.get("type").and_then(Value::as_f64)).collect())
            .unwrap_or_default(),
    }
}

fn receipt_v(r: Option<receipt::ReadReceipt>) -> Value {
    r.map_or(Value::Null, |r| {
        let mut o = r.claims;
        o.insert("signed".into(), r.signed.into());
        norm(Value::Object(o))
    })
}

#[test]
fn pvp_matches_the_js() {
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(FIXTURE).expect("run the fixture")).unwrap();
    let mut rules_state = rules::PvpRulesState::new();
    let mut tick_state = rules::PvpRulesState::new();
    let mut tick_was = false;
    let mut items: Vec<Value> = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    for (n, c) in cases.iter().enumerate() {
        let a = &c["a"];
        let fname = c["fn"].as_str().unwrap();
        *seen.entry(fname.to_owned()).or_default() += 1;
        let arg = |i: usize| &a[i];
        let got: Value = match fname {
            "pvpFlagRefusal" => txt(flag::pvp_flag_refusal(&flag::FlagAsk {
                on: b(&a["on"]),
                level: f(&a["level"]),
                fight_at: f(&a["fightAt"]),
                now: f(&a["now"]),
                red: b(&a["red"]),
            })),
            "pvpFlagCanDrop" => flag::pvp_flag_can_drop(f(arg(0)), f(arg(1))).into(),
            "pvpAggroLeft" => enc(flag::pvp_aggro_left(f(arg(0)), f(arg(1)))),
            "pvpYoung" => flag::pvp_young(of(arg(0))).into(),
            "villainClamp" => enc(villain::villain_clamp(f(arg(0)))),
            "isVillain" => villain::is_villain(f(arg(0))).into(),
            "villainRaidLowers" => enc(villain::villain_raid_lowers(f(arg(0)))),
            "villainAfter" => enc(villain::villain_after(f(arg(0)), f(arg(1)))),
            "villainKillPoints" => enc(villain::villain_kill_points(&villain::KillAsk {
                killer: of(&a["killer"]),
                victim: of(&a["victim"]),
                flagged: b(&a["flagged"]),
                defended: b(&a["defended"]),
            })),
            "villainMonsterLowers" => enc(villain::villain_monster_lowers(f(arg(0)), f(arg(1)))),
            "villainQuestLowers" => enc(villain::villain_quest_lowers()),
            "huntDue" => {
                let (send, sent) = villain::hunt_due(f(arg(0)), f(arg(1)), f(arg(2)), f(arg(3)));
                json!({ "send": enc(send), "sent": enc(sent) })
            }
            "villainMirror" => {
                let skills: Vec<f64> = a["skills"].as_array().unwrap().iter().map(f).collect();
                let stats = &a["stats"];
                let m = villain::villain_mirror(f(&a["level"]), |id| skills[id as usize], |k| f(&stats[k]));
                mirror_v(&m)
            }
            "mirrorOnto" => {
                let e = &a["entity"];
                let mut g = villain::GuardSheet::default();
                if let Some(o) = e.get("skillOverrides").and_then(Value::as_object) {
                    g.skill_overrides = o.iter().map(|(k, v)| (k.parse().unwrap(), f(v))).collect();
                }
                if let Some(o) = e.get("stats").and_then(Value::as_object) {
                    g.stats = o.iter().map(|(k, v)| (k.clone(), f(v))).collect();
                }
                let m = &a["mirror"];
                let mirror = villain::VillainMirror {
                    level: f(&m["level"]),
                    skill_overrides: m["skillOverrides"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .map(|(k, v)| (k.parse().unwrap(), f(v)))
                        .collect(),
                    stats: m["stats"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), f(v))).collect(),
                };
                villain::mirror_onto(&mut g, &mirror);
                json!({
                    "skillOverrides": g.skill_overrides.iter().map(|(k, v)| (k.to_string(), enc(*v))).collect::<Map<_, _>>(),
                    "stats": g.stats.iter().map(|(k, v)| (k.clone(), enc(*v))).collect::<Map<_, _>>(),
                    "villainHunter": g.villain_hunter,
                })
            }
            "hunterTaken" => enc(villain::hunter_taken(b(arg(0)), f(arg(1)))),
            "villainHunted" => villain::villain_hunted(
                b(&a["meterRed"]),
                b(&a["zone"]),
                b(&a["outdoors"]),
                b(&a["settled"]),
                b(&a["alive"]),
            )
            .into(),
            "peaceFor" => villain::peace_for(b(arg(0)), b(arg(1))).into(),
            "streetsStrike" => villain::streets_strike(b(arg(0)), b(arg(1))).into(),
            "rulesStep" => {
                let st = &mut rules_state;
                let out: Value = match a["op"].as_str().unwrap() {
                    "reset" => {
                        st.reset();
                        Value::Null
                    }
                    "limited" => Value::Null,
                    "barred" => st.levitate_barred(b(&a["limited"])).into(),
                    "ground" => {
                        st.note_ground(b(&a["g"]), b(&a["l"]));
                        Value::Null
                    }
                    "spared" => st.fall_spared().into(),
                    "takeSpare" => st.take_fall_spare().into(),
                    "takeHeld" => st.take_held_taken().into(),
                    "strip" => {
                        if a["list"].is_null() {
                            json!({ "n": 0, "kept": null })
                        } else {
                            let mut list = effects_of(&a["list"]);
                            let n = st.strip_buffs(&mut list, b(&a["edge"]));
                            json!({ "n": n, "kept": kept_v(&list, &a["list"]) })
                        }
                    }
                    "refusal" => txt(rules::pvp_spell_refusal(&spell_view(&a["sp"]), b(&a["limited"]))),
                    o => panic!("rules op {o}"),
                };
                let want = &a["out"];
                if &out != want || a["state"]["spared"] != json!(st.fall_spared()) {
                    bad += 1;
                    if bad < 10 {
                        eprintln!("case {n} rulesStep {a}\n  got {out} spared {}", st.fall_spared());
                    }
                }
                continue;
            }
            "rulesTexts" => json!([
                rules::pvp_rest_text().english(),
                rules::pvp_ride_text().english(),
                rules::pvp_dispel_text().english()
            ]),
            "rulesTick" => {
                let limited = b(&a["on"]) && b(&a["inZone"]);
                let riding = matches!(a["mode"].as_str(), Some("Horse" | "Cart" | "Dragon"));
                let mut list = effects_of(&a["list"]);
                let t = tick_state.host_tick(
                    limited,
                    tick_was,
                    (b(&a["grounded"]), b(&a["levitating"]), riding),
                    &mut list,
                );
                tick_was = limited;
                json!({
                    "kept": kept_v(&list, &a["list"]),
                    "lines": t.lines.iter().map(Text::english).collect::<Vec<_>>(),
                    "limited": limited,
                    "spared": tick_state.fall_spared(),
                })
            }
            "kitSlotOf" => slot_v(&kit::kit_slot_of(&a["raw"], a["i"].as_u64().unwrap() as usize)),
            "kitBarOf" => slots_v(&kit::kit_bar_of(arg(0))),
            "kitSlotName" => kit::kit_slot_name(arg(0)).into(),
            "kitScale" => enc(kit::kit_scale(arg(0).as_str().unwrap(), f(arg(1)))),
            "kitCost" => enc(kit::kit_cost(arg(0).as_str().unwrap(), f(arg(1)))),
            "kitMagnitude" => {
                let m = kit::kit_magnitude(f(arg(0)), f(arg(1)));
                json!({
                    "magnitudeBaseLow": enc(m[0]),
                    "magnitudeBaseHigh": enc(m[1]),
                    "magnitudeLevelBase": enc(m[2]),
                    "magnitudeLevelHigh": enc(m[3]),
                    "magnitudePerLevel": enc(m[4]),
                })
            }
            "kitEffects" => {
                norm(effects_v(&kit::kit_effects(a["id"].as_str().unwrap(), a["pick"].as_i64().unwrap(), &kit_size(a))))
            }
            "kitSchool" => json!(kit::kit_school(a["id"].as_str().unwrap(), a["pick"].as_i64().unwrap())),
            "kitSpell" => {
                let sp = kit::kit_spell(&a["slot"], &kit_size(a));
                let mut o = json!({
                    "name": sp.name,
                    "icon": sp.icon,
                    "index": -1,
                    "custom": true,
                    "element": sp.element,
                    "rangeType": sp.range_type,
                    "effects": effects_v(&sp.effects),
                    "pvpKit": sp.pvp_kit,
                    "pvpKitCost": sp.pvp_kit_cost,
                });
                if let Some(r) = sp.pvp_reach {
                    o["pvpReach"] = json!(r);
                }
                norm(o)
            }
            "kitRefusal" => txt(kit::kit_refusal(kit::is_kit_spell(s(&a["kit"])), b(&a["active"]))),
            "kitEntry" => entry_v(&Some(set::kit_entry(arg(0)))),
            "kitMadeOf" => slots_v(&set::kit_made_of(arg(0))),
            "makeKit" => set::make_kit(&slots_of(arg(0)), arg(1)).map_or(Value::Null, |l| slots_v(&l)),
            "unmakeKit" => slots_v(&set::unmake_kit(&slots_of(arg(0)), f(arg(1)))),
            "pvpStoreOf" => set::pvp_store_of(arg(0)).map_or(Value::Null, |st| store_v(&st)),
            "pvpStoreFromV1" => store_v(&set::pvp_store_from_v1(arg(0), arg(1).as_array().unwrap())),
            "kitTag" => {
                let id = arg(0).as_str().unwrap();
                json!([set::kit_tag(id).english(), set::kit_cost_line(id).english()])
            }
            "pvpSetLockLine" => set::pvp_set_lock_line(f(arg(0))).english().into(),
            "pvpSlotMarks" => {
                let m = set::pvp_slot_marks(&set::SlotAsk {
                    kit: b(&a["kit"]),
                    cost: f(&a["cost"]),
                    magicka: f(&a["magicka"]),
                    last: b(&a["last"]),
                    cast_at: f(&a["castAt"]),
                    recover_ms: f(&a["recoverMs"]),
                    now: f(&a["now"]),
                    locked: b(&a["locked"]),
                });
                let mut o = Map::new();
                if let Some(c) = m.cost {
                    o.insert("cost".into(), enc(c));
                }
                if let Some(v) = m.short {
                    o.insert("short".into(), v.into());
                }
                if let Some(v) = m.last {
                    o.insert("last".into(), v.into());
                }
                if let Some(v) = m.cd {
                    o.insert("cd".into(), enc(v));
                }
                o.insert("lock".into(), m.lock.into());
                Value::Object(o)
            }
            "vitalsRun" => vitals_run(a),
            "healthCapAt" => enc(vitals::health_cap_at(of(arg(0)), f(arg(1)))),
            "potionHealAt" => enc(vitals::potion_heal_at(of(arg(0)))),
            "kitHealShare" => enc(vitals::kit_heal_share(f(arg(0)))),
            "fightRun" => fight_run(a),
            "sameGuild" => referee::same_guild(arg(0), arg(1)).into(),
            "wildKin" => {
                let g = a["guilds"].as_array().map(|g| (&g[0], &g[1]));
                referee::wild_kin(b(&a["party"]), b(&a["duel"]), g).into()
            }
            "wildStreetsBar" => {
                let v = |x: &Value| referee::StreetsView { streets: b(&x["streets"]), vi: f(&x["vi"]) };
                referee::wild_streets_bar(&v(arg(0)), &v(arg(1))).into()
            }
            "wildConsts" => {
                let r = referee::WILD_REF;
                norm(json!({
                    "WILD_REF": { "mendMs": r.mend_ms, "pickMs": r.pick_ms, "truceMs": r.truce_ms, "riseMs": r.rise_ms,
                        "awayMs": r.away_ms, "jumpMs": r.jump_ms, "fightersMax": r.fighters_max, "fallsMax": r.falls_max,
                        "creditMs": r.credit_ms },
                    "WILD_GRACE": { "ms": referee::WILD_GRACE_MS, "awayMs": referee::WILD_GRACE_AWAY_MS, "fightMs": referee::WILD_GRACE_FIGHT_MS },
                    "WILD_BAR": { "sayMs": referee::WILD_BAR_SAY_MS },
                    "down": referee::WILD_DOWN_SAY_MIN_MS,
                    "prefix": referee::WILD_FALL_PREFIX,
                }))
            }
            "readReceipts" => json!([
                receipt_v(receipt::read_wild_receipt(arg(0))),
                receipt_v(receipt::read_wild_collect(arg(0))),
                receipt_v(receipt::read_sea_wreck(arg(0))),
            ]),
            "wildFallGraceS" => enc(receipt::wild_fall_grace_s(Some(arg(0)))),
            "remainsItems" => {
                items = a.as_array().unwrap().iter().map(dec).collect();
                continue;
            }
            "recordFits" => remains::record_fits(&dec(arg(0))).into(),
            "remainsFit" => {
                let list: Option<Vec<Value>> = arg(0)
                    .as_array()
                    .map(|ix| ix.iter().map(|i| items[i.as_u64().unwrap() as usize].clone()).collect());
                json!(remains::remains_fit(list.as_deref()))
            }
            "remainsNamedFor" => remains::remains_named_for(s(&arg(0)["wk"]), f(&arg(0)["wi"]), f(arg(1)))
                .map_or(Value::Null, Value::from),
            "remainsMine" => {
                let m = arg(0);
                remains::remains_mine(
                    s(&m["os"]),
                    s(&m["oid"]),
                    m["r"].as_str().unwrap(),
                    s(arg(1)),
                    s(arg(2)),
                    s(arg(3)),
                )
                .into()
            }
            "wildSelf" => remains::wild_self(s(arg(0)), s(arg(1))).map_or(Value::Null, Value::from),
            "pvpLockSecs" => enc(hud::pvp_lock_secs(f(arg(0)))),
            "pvpRing" => {
                let kind = match arg(0).as_str() {
                    Some("white") => Some(flag::Skull::White),
                    Some("gold") => Some(flag::Skull::Gold),
                    Some("red") => Some(flag::Skull::Red),
                    _ => None,
                };
                let r = hud::pvp_ring(kind, f(arg(1)), f(arg(2)));
                json!({ "show": r.show, "frac": enc(r.frac), "dash": r.dash })
            }
            "pvpHitLine" => {
                let g = arg(0);
                let names = arg(2);
                hud::pvp_hit_line(
                    g["by"].as_str().unwrap(),
                    g["to"].as_str().unwrap(),
                    &dec(&g["d"]),
                    s(arg(1)),
                    |id| names.get(id).and_then(Value::as_str).map(str::to_owned),
                )
                .english()
                .into()
            }
            "pvpHitsAdd" => {
                let l: Vec<String> =
                    arg(0).as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_owned()).collect();
                json!(hud::pvp_hits_add(&l, arg(1).as_str().unwrap().to_owned()))
            }
            "hudTexts" => {
                let n = f(arg(0));
                json!([
                    hud::pvp_combat_label().english(),
                    hud::pvp_secs_text(n).english(),
                    hud::pvp_hits_title().english(),
                    hud::pvp_portal_lock_text(n).english(),
                    hud::pvp_rest_lock_text(n).english(),
                    hud::pvp_lock_over_text().english(),
                    hud::pvp_slew_text(Some("Ann")).english(),
                    hud::pvp_slew_text(None).english(),
                ])
            }
            "villainyLine" => villain::villainy_line(f(arg(0))).into(),
            "flagRun" => flag_run(a),
            "remainsRun" => remains_run(a),
            other => panic!("no replay for {other}"),
        };
        if got != c["out"] {
            bad += 1;
            if bad < 15 {
                match (got.as_array(), c["out"].as_array()) {
                    (Some(g), Some(w)) if g.len() == w.len() => {
                        let i = (0..g.len()).find(|&i| g[i] != w[i]).unwrap_or(0);
                        let op = a.as_array().map(|l| &l[i]).or_else(|| a.get("ops").map(|o| &o[i]));
                        eprintln!("case {n} {fname} step {i} {}\n  want {}\n  got  {}", op.unwrap_or(a), w[i], g[i]);
                    }
                    _ => eprintln!("case {n} {fname} {a}\n  want {}\n  got  {got}", c["out"]),
                }
            }
        }
    }
    eprintln!("cases by fn: {seen:?}");
    assert_eq!(bad, 0, "{bad} cases differ");
}

fn mirror_v(m: &villain::VillainMirror) -> Value {
    json!({
        "level": enc(m.level),
        "skillOverrides": m.skill_overrides.iter().map(|(k, v)| (k.to_string(), enc(*v))).collect::<Map<_, _>>(),
        "stats": m.stats.iter().map(|(k, v)| (k.clone(), enc(*v))).collect::<Map<_, _>>(),
    })
}

/// The fixture's fake pool and pack, logging every call the book makes.
struct FakePile {
    id: PileId,
    items: Vec<ItemId>,
    feet: [f64; 3],
    tag: Option<PileTag>,
    dead: bool,
}
struct FakeHost {
    now: f64,
    me: Option<String>,
    send_ok: bool,
    purse: f64,
    deny: Vec<String>,
    items: Vec<Value>,
    pack: Vec<ItemId>,
    pools: [Vec<FakePile>; 2],
    next_pile: PileId,
    log: Vec<Value>,
}

impl FakeHost {
    fn new_item(&mut self, v: Value) -> ItemId {
        self.items.push(v);
        (self.items.len() - 1) as ItemId
    }
    fn desc(&self, it: ItemId) -> Value {
        let v = &self.items[it as usize];
        json!({ "n": v.get("name").cloned().unwrap_or(Value::Null), "c": v.get("stackCount").cloned().unwrap_or(Value::Null),
            "g": v.get("group").cloned().unwrap_or(Value::Null) })
    }
    fn pile(&mut self, id: PileId) -> &mut FakePile {
        self.pools.iter_mut().flatten().find(|p| p.id == id).expect("a pile")
    }
    fn stack(&self, it: ItemId) -> bool {
        self.items[it as usize].get("stack").and_then(Value::as_bool).unwrap_or(false)
    }
    fn name(&self, it: ItemId) -> Value {
        self.items[it as usize].get("name").cloned().unwrap_or(Value::Null)
    }
    /// The window's (and addItem's) drop into the pack: onto a stack of its kind, else on its own.
    fn drop_in_pack(&mut self, it: ItemId) {
        let m = if self.stack(it) {
            self.pack.iter().copied().find(|&x| x != it && self.name(x) == self.name(it) && self.stack(x))
        } else {
            None
        };
        match m {
            Some(m) => {
                let add = self.count(it).unwrap_or(1.0);
                let n = self.count(m).unwrap_or(1.0) + add;
                self.set_count(m, n);
            }
            None => self.pack.push(it),
        }
    }
}

impl RemainsHost for FakeHost {
    fn now(&mut self) -> f64 {
        self.now
    }
    fn send(&mut self, frame: &Value, room: Option<&str>) -> bool {
        self.log.push(json!(["send", frame, room]));
        self.send_ok
    }
    fn to_scene(&mut self, p: &Value) -> [f64; 3] {
        [f(&p[0]) + 10.0, f(&p[1]), f(&p[2]) - 5.0]
    }
    fn mine(&mut self, rec: &RemainsRec) -> bool {
        rec.os == json!("meAcct")
    }
    fn can_take(&mut self, rec: &RemainsRec) -> bool {
        !self.deny.contains(&rec.r)
    }
    fn me(&mut self) -> Option<String> {
        self.me.clone()
    }
    fn mint(&mut self, rec: &Value) -> Option<ItemId> {
        let ok = rec.is_object() && !rec.get("bad").is_some_and(|b| b.as_bool() == Some(true));
        ok.then(|| self.new_item(rec.clone()))
    }
    fn is_gold(&mut self, rec: &Value) -> bool {
        rec.get("group") == Some(&json!("Currency")) && rec.get("templateIndex").and_then(Value::as_f64) == Some(276.0)
    }
    fn gold_stack(&mut self, n: f64) -> ItemId {
        self.new_item(
            json!({ "group": "Currency", "templateIndex": 276, "name": "Gold Pieces", "value": 1, "stackCount": n }),
        )
    }
    fn count(&mut self, item: ItemId) -> Option<f64> {
        self.items[item as usize].get("stackCount").filter(|v| !v.is_null()).map(f)
    }
    fn set_count(&mut self, item: ItemId, n: f64) {
        self.items[item as usize]["stackCount"] = json!(n);
    }
    fn is_currency(&mut self, item: ItemId) -> bool {
        self.items[item as usize].get("group") == Some(&json!("Currency"))
    }
    fn piece_kg(&mut self, item: ItemId, n: f64) -> f64 {
        let v = self.items[item as usize].clone();
        self.record_kg(&v, n)
    }
    fn record_kg(&mut self, rec: &Value, n: f64) -> f64 {
        let w = if self.is_gold(rec) { 0.0025 } else { rec.get("weightInKg").and_then(Value::as_f64).unwrap_or(0.0) };
        n.max(0.0) * w
    }
    fn seed_pile(&mut self, pool: PoolId, items: &[ItemId], feet: [f64; 3], tag: &PileTag) -> PileId {
        let name = if pool == 1 { "A" } else { "B" };
        let d: Vec<Value> = items.iter().map(|&i| self.desc(i)).collect();
        self.log.push(
            json!(["seed", name, d, feet, { "archive": 216, "record": 0 }, { "unsaved": true, "owner": "wild" }]),
        );
        self.next_pile += 1;
        let id = self.next_pile;
        self.pools[(pool - 1) as usize].push(FakePile {
            id,
            items: items.to_vec(),
            feet,
            tag: Some(tag.clone()),
            dead: false,
        });
        id
    }
    fn remove_pile(&mut self, pool: PoolId, pile: PileId) {
        let piles = &mut self.pools[(pool - 1) as usize];
        let i = piles.iter().position(|p| p.id == pile);
        if let Some(i) = i {
            piles.remove(i);
        }
        let name = if pool == 1 { "A" } else { "B" };
        self.log.push(json!(["remove", name, i.map_or(-1, |i| i as i64)]));
    }
    fn pile_dead(&mut self, pile: PileId) -> bool {
        self.pile(pile).dead
    }
    fn pile_items(&mut self, pile: PileId) -> Vec<ItemId> {
        self.pile(pile).items.clone()
    }
    fn pile_push(&mut self, pile: PileId, item: ItemId) {
        self.pile(pile).items.push(item);
    }
    fn pile_remove(&mut self, pile: PileId, item: ItemId) {
        self.pile(pile).items.retain(|&x| x != item);
    }
    fn pack(&mut self) -> Vec<ItemId> {
        self.pack.clone()
    }
    fn pack_remove(&mut self, item: ItemId) {
        self.pack.retain(|&x| x != item);
    }
    fn stacks_with(&mut self, held: ItemId, item: ItemId) -> bool {
        self.name(held) == self.name(item) && self.stack(held)
    }
    fn unequip(&mut self, item: ItemId) {
        let d = self.desc(item);
        self.log.push(json!(["unequip", d]));
    }
    fn unpurse(&mut self, n: f64) -> f64 {
        let t = n.min(self.purse);
        self.purse -= t;
        self.log.push(json!(["unpurse", n, t]));
        t
    }
    fn add_item(&mut self, item: ItemId) {
        let d = self.desc(item);
        self.log.push(json!(["add", d]));
        self.drop_in_pack(item);
    }
    fn say(&mut self, line: String) {
        self.log.push(json!(["say", line]));
    }
    fn name_of(&mut self, item: ItemId) -> String {
        self.name(item).as_str().unwrap_or("it").to_owned()
    }
    fn collect(&mut self, cr: &Value, r: &str, i: &Value, rec: Option<Value>) {
        self.log.push(json!(["collect", cr, r, i, rec]));
    }
}

fn remains_run(a: &Value) -> Value {
    let mut h = FakeHost {
        now: 5000.0,
        me: a["me0"].as_str().map(str::to_owned),
        send_ok: true,
        purse: 100.0,
        deny: Vec::new(),
        items: Vec::new(),
        pack: Vec::new(),
        pools: [Vec::new(), Vec::new()],
        next_pile: 0,
        log: Vec::new(),
    };
    let mut book = WildRemains::new();
    let mut cur: Option<usize> = None;
    let mut out = Vec::new();
    for op in a["ops"].as_array().unwrap() {
        h.log.clear();
        match op["op"].as_str().unwrap() {
            "time" => h.now += f(&op["v"]),
            "sendOk" => h.send_ok = b(&op["v"]),
            "me" => h.me = op["v"].as_str().map(str::to_owned),
            "deny" => {
                let r = op["r"].as_str().unwrap().to_owned();
                match h.deny.iter().position(|x| *x == r) {
                    Some(i) => {
                        h.deny.remove(i);
                    }
                    None => h.deny.push(r),
                }
            }
            "rooms" => {
                let keys: Vec<Option<&str>> = op["v"].as_array().unwrap().iter().map(Value::as_str).collect();
                book.set_rooms(&mut h, &keys);
            }
            "pool" => {
                cur = match op["v"].as_str() {
                    Some("A") => Some(0),
                    Some("B") => Some(1),
                    _ => None,
                };
                book.set_pool(&mut h, cur.map(|c| c as PoolId + 1));
            }
            "word" => {
                let w = dec(&op["w"]);
                let from = op.get("from").map(Value::as_str);
                book.on_word(&mut h, &w, from);
            }
            "win" => {
                let (pi, j) = (op["pi"].as_i64().unwrap(), op["j"].as_i64().unwrap());
                let kind = op["kind"].as_str().unwrap();
                if kind != "none" {
                    let pile = &mut h.pools[cur.unwrap()][pi as usize];
                    let it = pile.items[j as usize];
                    match kind {
                        "kill" => pile.dead = true,
                        "part" => {
                            let k = f(&op["k"]);
                            let c = h.count(it).unwrap_or(1.0);
                            h.set_count(it, c - k);
                            let mut copy = h.items[it as usize].clone();
                            copy["stackCount"] = json!(k);
                            let id = h.new_item(copy);
                            h.drop_in_pack(id);
                        }
                        _ => {
                            pile.items.remove(j as usize);
                            if h.is_currency(it) {
                                h.purse += h.count(it).unwrap_or(1.0);
                            } else {
                                h.drop_in_pack(it);
                            }
                        }
                    }
                }
            }
            "tick" => book.tick(&mut h),
            "clear" => book.clear(&mut h),
            o => panic!("remains op {o}"),
        }
        let piles: Vec<Value> = h
            .pools
            .iter()
            .map(|p| {
                Value::Array(
                    p.iter()
                        .map(|pl| {
                            let tag = pl.tag.as_ref().unwrap();
                            json!({
                                "items": pl.items.iter().map(|&i| h.desc(i)).collect::<Vec<_>>(),
                                "feet": pl.feet,
                                "label": tag.label,
                                "wild": { "r": tag.r, "name": tag.name, "mine": tag.mine },
                                "dead": pl.dead,
                            })
                        })
                        .collect(),
                )
            })
            .collect();
        let list: Vec<Value> = book
            .list()
            .iter()
            .map(|m| json!({ "r": m.r, "p": m.p, "nm": m.nm, "mine": m.mine, "until": m.until }))
            .collect();
        let has: Vec<bool> = ["r1", "r2", "r3", "r4"].iter().map(|r| book.has(r)).collect();
        let kg = book.claimed_kg(true).filter(|k| k.is_finite() && *k > 0.0).unwrap_or(0.0);
        out.push(norm(json!({
            "log": h.log,
            "look": {
                "pack": h.pack.iter().map(|&i| h.desc(i)).collect::<Vec<_>>(),
                "purse": h.purse,
                "piles": piles,
                "list": list,
                "has": has,
                "hasMine": book.has_mine(),
                "kg": kg,
            },
        })));
    }
    Value::Array(out)
}
