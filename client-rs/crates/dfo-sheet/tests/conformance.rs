//! The sheet rules against the JS: every number in conformance/fixtures/sheet, bit for bit.
//! Run `node conformance/run-all.mjs` first (the fixtures are written by the JS, not kept in git).

use dfo_sheet::advance::*;
use dfo_sheet::character::{Bank, Character, LayerExtra, PerStat, Stat};
use dfo_sheet::derived::*;
use dfo_sheet::dfrandom::{new_ruler_draws, DfRandom};
use dfo_sheet::effects::*;
use dfo_sheet::faction::{Faction, FactionRep};
use dfo_sheet::gs_sheet::{gs_sheet_of, read_gs_sheet, HandWeapon};
use dfo_sheet::jsval::JsNum;
use dfo_sheet::level::*;
use dfo_sheet::master::*;
use dfo_sheet::mentor::*;
use dfo_sheet::races::RACE_TEMPLATES;
use dfo_sheet::record::parse_character_record;
use dfo_sheet::rolls::SeededRolls;
use dfo_sheet::sheet_slice::*;
use dfo_sheet::skills::*;
use dfo_sheet::softcap::*;
use dfo_sheet::special::spell_point_multiplier;
use dfo_sheet::spread::*;
use dfo_sheet::stats::*;
use dfo_sheet::vitals::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture(name: &str) -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/sheet")
        .join(name);
    let text = std::fs::read_to_string(&p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture JSON"))
}

fn must(name: &str) -> Value {
    fixture(name).unwrap_or_else(|| {
        panic!("{name} missing: run `node conformance/run-all.mjs` in client-rs first")
    })
}

/// A number as the fixture writes it: NaN, the infinities and -0 as strings, null as NaN. `None` for any other
/// value (a string JS `+` built from a string in the save).
fn try_num(v: &Value) -> Option<f64> {
    Some(match v {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => return None,
        },
        Value::Null => f64::NAN,
        _ => return None,
    })
}

/// The two raised words read by index, as the fixture prints them.
fn words(c: &Character) -> Value {
    Value::Array(
        (0..2)
            .map(|i| jv(&c.skills_recently_raised.at(i)))
            .collect(),
    )
}

/// A number the fixture wrote as an input.
fn num(v: &Value) -> f64 {
    try_num(v).unwrap_or_else(|| panic!("not a number: {v}"))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// A JS value written by `n()` from an f64, null kept apart.
fn opt(v: Option<f64>) -> Value {
    match v {
        None => Value::Null,
        Some(x) if x.is_nan() => json!("NaN"),
        Some(x) if x.is_infinite() => json!(if x > 0.0 { "Infinity" } else { "-Infinity" }),
        Some(x) if x == 0.0 && x.is_sign_negative() => json!("-0"),
        Some(x) => json!(x),
    }
}

struct Check {
    fails: Vec<String>,
    count: usize,
    /// Sections the JS threw on (a save it cannot read there), not compared.
    skipped: usize,
}

impl Check {
    fn new() -> Check {
        Check {
            fails: Vec::new(),
            count: 0,
            skipped: 0,
        }
    }
    /// A section the JS threw on: skipped (the port's answer there is not the JS's to judge).
    fn thrown(&mut self, want: &Value) -> bool {
        if want == "throw" {
            self.skipped += 1;
            return true;
        }
        false
    }
    fn throws(&mut self, what: &str, port_threw: bool) {
        self.count += 1;
        if !port_threw {
            self.fails
                .push(format!("{what}: the JS threw, the port did not"));
        }
    }
    fn fail(&mut self, what: &str, why: &str) {
        self.count += 1;
        self.fails.push(format!("{what}: {why}"));
    }
    fn num(&mut self, what: &str, got: f64, want: &Value) {
        if self.thrown(want) {
            return;
        }
        self.count += 1;
        if !try_num(want).is_some_and(|w| same(got, w)) {
            self.fails.push(format!("{what}: got {got:?}, JS {want}"));
        }
    }
    fn nums(&mut self, what: &str, got: &[f64], want: &Value) {
        if self.thrown(want) {
            return;
        }
        let w = want.as_array().unwrap_or_else(|| panic!("{what}: {want}"));
        if w.len() != got.len() {
            self.fails
                .push(format!("{what}: length {} vs JS {}", got.len(), w.len()));
            return;
        }
        for (i, (g, w)) in got.iter().zip(w).enumerate() {
            self.num(&format!("{what}[{i}]"), *g, w);
        }
    }
    fn eq(&mut self, what: &str, got: Value, want: &Value) {
        if want == "throw" && got != "throw" {
            self.skipped += 1;
            return;
        }
        self.count += 1;
        if !json_same(&got, want) {
            self.fails.push(format!("{what}: got {got}, JS {want}"));
        }
    }
    fn done(self, what: &str) {
        assert!(self.count > 0, "{what}: nothing checked");
        if !self.fails.is_empty() {
            let shown: Vec<_> = self.fails.iter().take(40).cloned().collect();
            panic!(
                "{what}: {} of {} differ:\n{}",
                self.fails.len(),
                self.count,
                shown.join("\n")
            );
        }
        eprintln!(
            "{what}: {} values match ({} sections the JS threw on, skipped)",
            self.count, self.skipped
        );
    }
}

/// JSON equal, numbers by bits (strings for the special numbers compare as strings).
fn json_same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => same(x.as_f64().unwrap(), y.as_f64().unwrap()),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_same(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| json_same(v, w)))
        }
        _ => a == b,
    }
}

fn layer_extra(v: &Value) -> Option<LayerExtra> {
    if v.is_null() {
        return None;
    }
    Some(LayerExtra {
        hp: num(&v["hp"]),
        mp: num(&v["mp"]),
        end: num(&v["end"]),
    })
}

fn apply_layer(c: &mut Character, layer: &Value) {
    set_online_layer_extra(c, layer_extra(&layer["extra"]));
    set_renown_layer(c, layer["level"].as_f64());
}

fn ask(v: &Value) -> Option<LevelUpAsk> {
    if v.is_null() {
        return None;
    }
    Some(LevelUpAsk {
        to: v["to"].as_f64(),
        s: v["s"].as_array().map(|a| a.iter().map(num).collect()),
    })
}

/// `o[k]`, or the `"throw"` marker itself where a section above it threw in the JS.
fn sub<'a>(v: &'a Value, k: &str) -> &'a Value {
    if v == "throw" {
        v
    } else {
        &v[k]
    }
}

/// A JS value as the fixture writes it with `n(x ?? null)`.
fn jv(v: &JsNum) -> Value {
    match v {
        JsNum::Undefined | JsNum::Null => Value::Null,
        JsNum::Num(n) => opt(Some(*n)),
        JsNum::Bool(b) => json!(b),
        JsNum::Str(s) => json!(s),
        JsNum::Obj(o) => o.clone(),
    }
}

fn jvs(list: &[JsNum]) -> Value {
    Value::Array(list.iter().map(jv).collect())
}

fn characters(file: &str, ck: &mut Check) {
    let Some(cases) = fixture(file) else {
        eprintln!("{file}: not written (no ARENA2), skipped");
        return;
    };
    for (n, case) in cases.as_array().unwrap().iter().enumerate() {
        let raw = &case["entity"];
        let e: Character =
            serde_json::from_value(raw.clone()).unwrap_or_else(|err| panic!("case {n}: {err}"));
        let o = &case["out"];
        let w = |k: &str| format!("{file}#{n}.{k}");
        let ids: Vec<usize> = (0..SKILL_COUNT).collect();

        let live: Vec<f64> = Stat::ALL.iter().map(|&s| live_stat(&e, s)).collect();
        ck.nums(&w("liveStat"), &live, sub(o, "liveStat"));
        let skips: Vec<Value> = ["survival", "racialOverride", "disease", "fortifyAttribute"]
            .iter()
            .map(|k| {
                Value::Array(
                    Stat::ALL
                        .iter()
                        .map(|&s| opt(Some(live_stat_skipping(&e, s, Some(k)))))
                        .collect(),
                )
            })
            .collect();
        ck.eq(&w("liveSkip"), Value::Array(skips), sub(o, "liveSkip"));
        ck.eq(
            &w("anyZero"),
            json!(any_live_stat_zero(&e)),
            sub(o, "anyZero"),
        );
        ck.num(&w("maxFatigue"), max_fatigue(&e), sub(o, "maxFatigue"));
        let cf: Vec<f64> = [-5.0, 0.0, 3000.0, 99999.0]
            .iter()
            .map(|&v| clamp_fatigue(&e, v))
            .collect();
        ck.nums(&w("clampFatigue"), &cf, sub(o, "clampFatigue"));
        ck.num(&w("maxBreath"), max_breath(&e), sub(o, "maxBreath"));
        let per = |f: &dyn Fn(usize) -> f64| ids.iter().map(|&i| f(i)).collect::<Vec<_>>();
        ck.nums(
            &w("permanentSkill"),
            &per(&|i| permanent_skill_value(&e, i)),
            sub(o, "permanentSkill"),
        );
        ck.nums(
            &w("skillValue"),
            &per(&|i| skill_value(&e, i)),
            sub(o, "skillValue"),
        );
        ck.nums(
            &w("skillMod"),
            &per(&|i| skill_mod_of(&e, i)),
            sub(o, "skillMod"),
        );
        ck.nums(
            &w("displaySkill"),
            &per(&|i| display_skill_value(&e, i)),
            sub(o, "displaySkill"),
        );
        ck.nums(
            &w("realSkill"),
            &per(&|i| real_skill_value(&e, i)),
            sub(o, "realSkill"),
        );
        let texts: Vec<Value> = ids
            .iter()
            .map(|&i| json!(skill_value_text(&e, i)))
            .collect();
        ck.eq(&w("skillText"), Value::Array(texts), sub(o, "skillText"));
        ck.num(&w("jump"), jump_speed_multiplier(&e), sub(o, "jump"));
        let lus = level_up_skill_sum(&e).map_or(json!("throw"), |v| opt(Some(v)));
        ck.eq(&w("levelUpSkillSum"), lus, sub(o, "levelUpSkillSum"));
        {
            let r = sub(o, "recent");
            let mut c = e.clone();
            let got: Vec<Value> = ids
                .iter()
                .map(|&i| json!(get_skill_recently_increased(&mut c, i)))
                .collect();
            ck.eq(&w("recent.got"), Value::Array(got), sub(r, "got"));
            let set = set_skill_recently_increased(&mut c, 31)
                .and_then(|()| set_skill_recently_increased(&mut c, 34));
            let after_set = words(&c);
            let reset = set.and_then(|()| reset_skills_recently_raised(&mut c));
            if r == "throw" {
                ck.throws(&w("recent"), reset.is_none());
            } else if reset.is_none() {
                ck.fail(&w("recent"), "the port read a throw");
            }
            ck.eq(&w("recent.afterSet"), after_set, sub(r, "afterSet"));
            ck.eq(&w("recent.afterReset"), words(&c), sub(r, "afterReset"));
            ck.eq(
                &w("recent.readAfterReset"),
                json!(get_skill_recently_increased(&mut c, 31)),
                sub(r, "readAfterReset"),
            );
        }
        let d = derived_stats(&e, true);
        ck.nums(
            &w("formulas"),
            &[
                d.damage_modifier,
                d.max_encumbrance,
                d.entity_max_encumbrance,
                d.magic_resist,
                d.to_hit_modifier,
                d.hit_points_modifier,
                d.healing_rate_modifier,
                d.spell_points,
                pcaao_damage_modifier(live_stat(&e, Stat::Strength)),
            ],
            sub(o, "formulas"),
        );
        {
            let v = sub(o, "vitals");
            ck.num(&w("maxHealth"), max_health(&e), sub(v, "maxHealth"));
            ck.num(&w("maxMagicka"), max_magicka(&e), sub(v, "maxMagicka"));
            ck.num(
                &w("rawMaxHealth"),
                raw_max_health(&e),
                sub(v, "rawMaxHealth"),
            );
            let mut f = e.clone();
            fill_vital_signs(&mut f);
            ck.nums(
                &w("filled"),
                &[f.health.num(), f.fatigue.num(), f.magicka.num()],
                sub(v, "filled"),
            );
            let mut c = e.clone();
            if !raw["layer"].is_null() {
                let l = sub(v, "layer");
                apply_layer(&mut c, &raw["layer"]);
                ck.eq(&w("layer.renownHp"), jv(&c.renown_hp), sub(l, "renownHp"));
                ck.eq(&w("layer.renownMp"), jv(&c.renown_mp), sub(l, "renownMp"));
                ck.nums(
                    &w("layer.max"),
                    &[max_health(&c), max_magicka(&c)],
                    &json!([sub(l, "maxHealth"), sub(l, "maxMagicka")]),
                );
                ck.eq(&w("layer.evenHp"), jv(&c.even_hp), sub(l, "evenHp"));
                ck.eq(&w("layer.health"), jv(&c.health), sub(l, "health"));
                ck.eq(&w("layer.magicka"), jv(&c.magicka), sub(l, "magicka"));
                let mut r = c.clone();
                r.max_health = JsNum::Num(raw_max_health(&r) + 7.0);
                refresh_online_layer(&mut r, raw["layer"]["keep"] == true);
                ck.eq(
                    &w("layer.refresh"),
                    json!([
                        jv(&r.health),
                        opt(Some(max_health(&r))),
                        jv(&r.renown_hp),
                        jv(&r.even_hp)
                    ]),
                    sub(l, "refresh"),
                );
            }
            if e.career
                .as_ref()
                .is_some_and(|c| !c.falsy && !c.hit_points_per_level.nullish())
            {
                let (lv, mh, gain) =
                    level_health_preview(&c, Some(&[0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0]));
                ck.nums(&w("preview"), &[lv, mh, gain], sub(v, "preview"));
            }
        }
        ck.nums(
            &w("mentor"),
            &[
                effective_level(&e),
                casting_level(&e),
                mentor_power_scale(&e),
                mentor_gear_scale(&e),
                mentor_damage_taken_mult(&e),
                mentor_armor_value(&e, 40.0),
                mentor_armor_value(&e, 100.0),
                mentor_scaled(&e, 37.0),
            ],
            sub(o, "mentor"),
        );
        let ms: Vec<f64> = [0.0, 25.0, 30.0, 31.0, 55.0, 100.0, 150.0, 200.0]
            .iter()
            .map(|&v| mentored_skill(&e, v))
            .collect();
        ck.nums(&w("mentoredSkill"), &ms, sub(o, "mentoredSkill"));
        {
            let m = sub(o, "master");
            ck.eq(
                &w("master.active"),
                json!(master_skills_active(&e)),
                sub(m, "active"),
            );
            let groups: Vec<Value> = ids
                .iter()
                .map(|&i| json!(career_group_of(&e, i).map(|g| g.as_str())))
                .collect();
            ck.eq(&w("master.group"), Value::Array(groups), sub(m, "group"));
            let slots: Vec<Value> = CareerGroup::ALL
                .iter()
                .map(|&g| {
                    let s = mastery_slots(&e, g);
                    json!([s.used, s.max, s.left])
                })
                .collect();
            ck.eq(&w("master.slots"), Value::Array(slots), sub(m, "slots"));
            ck.eq(
                &w("master.masterable"),
                json!(masterable_count(
                    &e,
                    &[19, 20, 22, 28, 29, 30, 31, 32, 33, 34]
                )),
                sub(m, "masterable"),
            );
            let pass: Vec<Value> = ids
                .iter()
                .map(|&i| json!(skill_can_pass_cap(&e, i)))
                .collect();
            ck.eq(&w("master.canPass"), Value::Array(pass), sub(m, "canPass"));
            let refusal: Vec<Value> = ids
                .iter()
                .map(|&i| json!(mastery_refusal(&e, i).map(|r| r.text())))
                .collect();
            ck.eq(
                &w("master.refusal"),
                Value::Array(refusal),
                sub(m, "refusal"),
            );
            let capped: Vec<f64> = ids
                .iter()
                .map(|&i| {
                    let raw = if e.skill_list().is_some() {
                        e.skill_or0(i)
                    } else {
                        150.0
                    };
                    master_capped_skill(&e, raw, Some(i))
                })
                .collect();
            ck.nums(&w("master.capped"), &capped, sub(m, "capped"));
            ck.num(
                &w("master.cappedAny"),
                master_capped_skill(&e, 150.0, None),
                sub(m, "cappedAny"),
            );
        }
        if e.has_career() && e.skill_list().is_some() {
            ck.num(
                &w("priceLevel"),
                raise_price_level(&e),
                sub(o, "priceLevel"),
            );
            for &i in &ids {
                let got = match skill_advance_progress(&e, i, Some(4000.0)) {
                    None => json!("throw"),
                    Some(p) => json!([
                        opt(Some(p.have)),
                        opt(Some(p.need)),
                        p.ready,
                        p.held.map(|h| h.as_str()),
                        opt(Some(p.wait))
                    ]),
                };
                ck.eq(&w(&format!("progress[{i}]")), got, &o["progress"][i]);
            }
            let waits: Vec<f64> = [None, Some(0.0), Some(4000.0), Some(5361.0)]
                .iter()
                .map(|&t| skill_check_wait(&e, t))
                .collect();
            ck.nums(&w("wait"), &waits, sub(o, "wait"));
            let ready = skills_ready_to_improve(&e).map_or(json!("throw"), |r| json!(r));
            ck.eq(&w("ready"), ready, sub(o, "ready"));
            let counts: Vec<Value> = [None, Some(4000.0), Some(9000.0)]
                .iter()
                .map(|&t| json!(count_ready_to_improve(&e, t, 0.0)))
                .collect();
            let counts = if counts.iter().any(Value::is_null) {
                json!("throw")
            } else {
                Value::Array(counts)
            };
            ck.eq(&w("readyCount"), counts, sub(o, "readyCount"));
            let am = already_mastered_a_skill(&e).map_or(json!("throw"), |b| json!(b));
            ck.eq(&w("alreadyMastered"), am, sub(o, "alreadyMastered"));
            ck.num(&w("earned"), earned_level(&e), sub(o, "earned"));
            {
                let mut c = e.clone();
                let up = check_for_level_up(&mut c);
                ck.eq(
                    &w("check"),
                    json!([up, jv(&c.ready_to_level_up), jv(&c.pending_level)]),
                    sub(o, "check"),
                );
            }
            let r = sub(o, "raise");
            let mut c = e.clone();
            if r == "throw" {
                ck.throws(&w("raise"), raise_skills(&mut c, 1e9).is_none());
            } else {
                match raise_skills(&mut c, num(&r["at"])) {
                    None => ck.fail(&w("raise"), "the port read a throw"),
                    Some(out) => {
                        ck.eq(&w("raise.raised"), json!(out.raised), &r["raised"]);
                        ck.eq(&w("raise.leveled"), json!(out.level_up), &r["leveled"]);
                        ck.eq(
                            &w("raise.skills"),
                            jvs(c.skill_list().map_or(&[], |l| l)),
                            &r["skills"],
                        );
                        let uses = c.skill_uses.as_deref().map_or(Value::Null, jvs);
                        let uses = if raw["skillUses"].is_array() {
                            uses
                        } else {
                            Value::Null
                        };
                        ck.eq(&w("raise.skillUses"), uses, &r["skillUses"]);
                        let prog = if c.skill_progress == Bank::None {
                            Value::Null
                        } else {
                            Value::Array((0..35).map(|i| jv(&c.skill_progress.at(i))).collect())
                        };
                        ck.eq(&w("raise.skillProgress"), prog, &r["skillProgress"]);
                        let recent = words(&c);
                        ck.eq(&w("raise.recent"), recent, &r["recent"]);
                        ck.eq(
                            &w("raise.current"),
                            jv(&c.current_level_up_skill_sum),
                            &r["current"],
                        );
                        ck.eq(&w("raise.ready"), jv(&c.ready_to_level_up), &r["ready"]);
                        ck.eq(&w("raise.pending"), jv(&c.pending_level), &r["pending"]);
                        ck.eq(&w("raise.last"), jv(&c.last_skill_check_time), &r["last"]);
                    }
                }
            }
        }
        {
            let l = sub(o, "level");
            ck.eq(&w("level.atCap"), json!(at_level_cap(&e)), sub(l, "atCap"));
            // `Number.isFinite` does not coerce: only a number is an endurance here.
            let end = e
                .stats
                .as_ref()
                .and_then(|s| s.raw(Stat::Endurance).number())
                .unwrap_or(f64::NAN);
            ck.num(
                &w("level.evenFloor"),
                even_hp_floor(e.career.as_ref(), &e.level, end),
                sub(l, "evenFloor"),
            );
            ck.num(
                &w("level.evenOf"),
                even_hp_of(&e, e.max_health.number(), end),
                sub(l, "evenOf"),
            );
            ck.eq(&w("level.held"), jv(&held_sum(&e)), sub(l, "held"));
            ck.eq(
                &w("level.sumsFinite"),
                json!(sums_finite(&e)),
                sub(l, "sumsFinite"),
            );
            ck.eq(
                &w("level.birthOk"),
                json!(birth_skill_ok(&e, false)),
                sub(l, "birthOk"),
            );
            ck.eq(
                &w("level.birthOkLegacy"),
                json!(birth_skill_ok(&e, true)),
                sub(l, "birthOkLegacy"),
            );
            let mut c = e.clone();
            ck.eq(
                &w("level.released"),
                json!(release_cap_latch(&mut c)),
                sub(l, "released"),
            );
            if e.has_career() && e.skill_list().is_some() {
                let (now, max) = online_level_raw_points(&e);
                ck.nums(&w("level.rawPoints"), &[now, max], sub(l, "rawPoints"));
                ck.eq(&w("level.owed"), json!(level_owed(&e)), sub(l, "owed"));
                let next = num(&l["next"]);
                let asks = [
                    Value::Null,
                    json!({"to": next, "s": [5, 0, 0, 0, 0, 0, 0, 0]}),
                    json!({"to": next, "s": [1, 1, 1, 1, 1, 0, 0, 0]}),
                    json!({"to": 3, "s": [0, 0, 0, 0, 0, 0, 0, 0]}),
                ];
                let refusals: Vec<Value> = asks
                    .iter()
                    .map(|a| json!(level_up_refusal(&e, ask(a).as_ref()).map(|r| r.text())))
                    .collect();
                ck.eq(
                    &w("level.refusal"),
                    Value::Array(refusals),
                    sub(l, "refusal"),
                );
                if !e
                    .career
                    .as_ref()
                    .is_some_and(|c| c.hit_points_per_level.nullish())
                {
                    ck.num(
                        &w("level.healthGain"),
                        level_health_gain(&e),
                        sub(l, "healthGain"),
                    );
                }
                let act_of = |c: &Character| {
                    json!({
                        "level": jv(&c.level),
                        "maxHealth": opt(Some(max_health(c))),
                        "health": jv(&c.health),
                        "stats": Stat::ALL.iter().map(|&s| c.stats.as_ref().map_or(Value::Null, |m| jv(m.raw(s)))).collect::<Vec<_>>(),
                        "ready": jv(&c.ready_to_level_up),
                        "pending": jv(&c.pending_level),
                        "current": jv(&c.current_level_up_skill_sum),
                        "oghma": c.oghma_level_up,
                    })
                };
                {
                    let mut c = e.clone();
                    let a = LevelUpAsk {
                        to: Some(c.level.or(1.0) + 1.0),
                        s: Some(lowest_spread(c.stats.as_ref(), 5.0).to_vec()),
                    };
                    let answer = level_up_act(&mut c, &a);
                    let mut got = act_of(&c);
                    got["ok"] = json!(answer.ok);
                    got["text"] = json!(answer.text);
                    got["spread"] = json!(a.s);
                    ck.eq(&w("level.act"), got, sub(l, "act"));
                }
                {
                    let mut c = e.clone();
                    let rolls =
                        SeededRolls::new(&format!("apply:{}", e.character_id.to_js_string()));
                    let took =
                        apply_level_up(&mut c, &[1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 1.0], rolls);
                    let mut got = act_of(&c);
                    got["took"] = json!(took);
                    ck.eq(&w("level.apply"), got, sub(l, "apply"));
                }
            }
        }
        {
            let s = sub(o, "spread");
            let stats = e.stats.as_ref();
            ck.eq(
                &w("spread.allMax"),
                json!(all_stats_max(stats)),
                sub(s, "allMax"),
            );
            let lows: Vec<Value> = [0.0, 1.0, 5.0, 30.0]
                .iter()
                .map(|&p| json!(lowest_spread(stats, p)))
                .collect();
            ck.eq(&w("spread.lowest"), Value::Array(lows), sub(s, "lowest"));
            let asks: [Option<Vec<f64>>; 9] = [
                Some(vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0]),
                Some(vec![5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                Some(vec![0.0; 8]),
                Some(vec![6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                Some(vec![1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0]),
                Some(vec![1.0, 1.0]),
                None,
                Some(vec![0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.5]),
                Some(vec![30.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            ];
            let refusals: Vec<Value> = asks
                .iter()
                .map(|a| json!(spread_refusal(stats, a.as_deref(), 5.0).map(|r| r.text())))
                .collect();
            ck.eq(
                &w("spread.refusal"),
                Value::Array(refusals),
                sub(s, "refusal"),
            );
            let working = e.mods.as_ref().and_then(|m| m.stats.as_ref());
            ck.nums(&w("spread.of"), &spread_of(stats, working), sub(s, "of"));
        }
        {
            let f = sub(o, "fx");
            let kinds = [
                "invisNormal",
                "invisTrue",
                "chameleonNormal",
                "chameleonTrue",
                "shadeNormal",
                "shadeTrue",
                "freeAction",
                "jumping",
                "climbing",
                "paralyze",
                "waterWalking",
                "waterWalkingSilent",
                "levitate",
                "slowfall",
            ];
            let has: Vec<Value> = kinds
                .iter()
                .map(|k| json!(has_active_effect(&e, k)))
                .collect();
            ck.eq(&w("fx.has"), Value::Array(has), sub(f, "has"));
            for (k, got) in [
                ("invisible", json!(is_invisible(&e))),
                ("blending", json!(is_blending(&e))),
                ("shade", json!(is_a_shade(&e))),
                ("concealed", json!(is_magically_concealed(&e))),
                ("bits", json!(conceal_bits(&e))),
                ("paralyzed", json!(entity_is_paralyzed(&e))),
                ("immune", json!(is_immune_to_paralysis(&e))),
                ("waterWalking", json!(is_entity_water_walking(&e))),
                ("enhancedJumping", json!(is_enhanced_jumping(&e))),
            ] {
                ck.eq(&w(&format!("fx.{k}")), got, sub(f, k));
            }
            // the fixture maps only an array; a list the JS cannot walk is one unreadable entry here
            let walked = if raw["activeEffects"].is_array() {
                e.effects()
            } else {
                &[]
            };
            let buffs: Vec<Value> = walked
                .iter()
                .map(|a| json!(buff_kind(&a.effect_type, &a.sub_type)))
                .collect();
            ck.eq(&w("fx.buffs"), Value::Array(buffs), sub(f, "buffs"));
            let rounds: Vec<JsNum> = e
                .effects()
                .iter()
                .map(|a| a.rounds_remaining.clone())
                .collect();
            ck.num(
                &w("fx.rounds"),
                max_rounds_remaining(&rounds),
                sub(f, "rounds"),
            );
            ck.eq(
                &w("fx.expiring"),
                json!(bundle_expiring(&rounds)),
                sub(f, "expiring"),
            );
        }
        {
            let items = raw["items"].as_array().cloned().unwrap_or_default();
            let fx = raw["activeEffects"].as_array().cloned().unwrap_or_default();
            let s = sheet_slice_of(&items, &fx);
            ck.eq(
                &w("slice"),
                json!({"worn": s.worn, "fx": s.fx}),
                sub(o, "slice"),
            );
        }
        if !o["gs"].is_null() {
            let g = sub(o, "gs");
            let hand = g["hand"].as_array().map(|h| HandWeapon {
                template: num(&h[0]),
                material: num(&h[1]),
                skill: h[2].as_u64().map(|s| s as usize),
            });
            let got = gs_sheet_of(&e, hand).map_or(Value::Null, |sheet| {
                let mut got = json!({"sk": sheet.sk, "st": sheet.st});
                if let Some((t, m)) = sheet.w {
                    got["w"] = json!([t, m]);
                }
                got
            });
            ck.eq(&w("gs"), got, sub(g, "sheet"));
        }
    }
}

#[test]
fn characters_match_the_js() {
    let mut ck = Check::new();
    characters("characters.json", &mut ck);
    ck.done("characters");
}

#[test]
fn odd_saves_match_the_js() {
    let mut ck = Check::new();
    characters("characters-odd.json", &mut ck);
    ck.done("odd saves");
}

#[test]
fn odd_typed_saves_read_without_failing() {
    // Strings, arrays and objects in number fields: the port reads them with JS `Number(x)`, where JS `+`
    // concatenates. The values differ there by design, so this file checks that every rule runs on every save
    // and reports how many values still agree.
    let mut ck = Check::new();
    characters("characters-odd-types.json", &mut ck);
    assert!(ck.count > 0, "odd typed saves: nothing checked");
    eprintln!(
        "odd typed saves: {} of {} values agree with the JS",
        ck.count - ck.fails.len(),
        ck.count
    );
}

#[test]
fn arena2_classes_match_the_js() {
    let mut ck = Check::new();
    characters("characters-arena2.json", &mut ck);
    if ck.count > 0 {
        ck.done("characters-arena2");
    }
}

#[test]
fn tables_match_the_js() {
    let t = must("tables.json");
    let mut ck = Check::new();
    ck.eq("skillKeys", json!(SKILL_KEYS.as_slice()), &t["skillKeys"]);
    ck.eq(
        "statKeys",
        json!(dfo_sheet::character::STAT_KEYS),
        &t["statKeys"],
    );
    ck.eq(
        "skillNames",
        json!(SKILL_NAMES_EN.as_slice()),
        &t["skillNames"],
    );
    ck.eq("magicSkills", json!(MAGIC_SKILLS), &t["magicSkills"]);
    let ws: serde_json::Map<String, Value> = WEAPON_SKILL
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    ck.eq("weaponSkill", Value::Object(ws), &t["weaponSkill"]);
    ck.nums(
        "advancementMultiplier",
        &SKILL_ADVANCEMENT_MULTIPLIER,
        &t["advancementMultiplier"],
    );
    let range: Vec<f64> = (0..231).map(|v| v as f64 - 10.0).collect();
    ck.nums(
        "effectiveSkill",
        &range
            .iter()
            .map(|&v| effective_skill(v))
            .collect::<Vec<_>>(),
        &t["effectiveSkill"],
    );
    ck.num(
        "effectiveSkillMax",
        effective_skill_max(),
        &t["effectiveSkillMax"],
    );
    ck.nums(
        "costMult",
        &range
            .iter()
            .map(|&v| softcap_cost_multiplier(v))
            .collect::<Vec<_>>(),
        &t["costMult"],
    );
    let titles: Vec<Value> = range
        .iter()
        .map(|&v| json!(milestone_at(v).map(|m| m.title)))
        .collect();
    ck.eq("milestoneAt", Value::Array(titles), &t["milestoneAt"]);
    ck.nums(
        "milestoneBonus",
        &range
            .iter()
            .map(|&v| milestone_bonus(v))
            .collect::<Vec<_>>(),
        &t["milestoneBonus"],
    );
    let cl: Vec<f64> = [-5.0, 0.0, 50.0, 250.0, f64::NAN, f64::INFINITY]
        .iter()
        .map(|&v| clamp_skill(v))
        .collect();
    ck.nums("clampSkill", &cl, &t["clampSkill"]);
    let cs: Vec<f64> = [0.0, 99.0, 100.0, 101.0, 120.0, 140.0, 150.0, f64::NAN]
        .iter()
        .map(|&v| overcap_climb_speed(v))
        .collect();
    ck.nums("climbSpeed", &cs, &t["climbSpeed"]);
    let cats: Vec<Value> = (0..SKILL_COUNT)
        .map(|i| json!(skill_category(i).as_str()))
        .collect();
    ck.eq("category", Value::Array(cats), &t["category"]);
    for row in t["uses"].as_array().unwrap() {
        let r: Vec<f64> = row.as_array().unwrap().iter().map(num).collect();
        ck.num(
            &format!("uses {row}"),
            skill_uses_for_advancement(r[0], r[1], r[2], r[3]),
            &row[4],
        );
        ck.num(
            &format!("softcapUses {row}"),
            softcap_uses_for_advancement(r[0], r[1], r[2], r[3]),
            &row[5],
        );
    }
    let pow: Vec<f64> = (0..126)
        .map(|l| dfo_sheet::jspow::pow(1.04, l as f64 - 5.0))
        .collect();
    ck.nums("pow", &pow, &t["pow"]);
    for row in t["powRandom"].as_array().unwrap() {
        ck.num(
            &format!("pow {row}"),
            dfo_sheet::jspow::pow(num(&row[0]), num(&row[1])),
            &row[2],
        );
    }
    for row in t["playerLevel"].as_array().unwrap() {
        let s = num(&row[0]);
        let c = num(&row[1]);
        ck.num("playerLevel", calculate_player_level(s, c), &row[2]);
        ck.num(
            "anchor",
            level_up_skill_sum_anchor(c, num(&row[3])),
            &row[4],
        );
    }
    for row in t["onlineLevel"].as_array().unwrap() {
        let s = num(&row[0]);
        let c = num(&row[1]);
        ck.num(
            &format!("onlineLevelFor {row}"),
            online_level_for(s, c),
            &row[2],
        );
        if !row[3].is_null() {
            ck.num(
                &format!("fraction {row}"),
                online_level_fraction(s, c),
                &row[3],
            );
            let (now, max) = online_level_points(s, c);
            ck.nums(
                &format!("points {row}"),
                &[now, max],
                &json!([row[4], row[5]]),
            );
        }
    }
    let sm: Vec<f64> = (0..256)
        .map(|h| spell_point_multiplier(f64::from(h * 256)))
        .collect();
    ck.nums("spellMult", &sm, &t["spellMult"]);
    let hp1: Vec<f64> = [0.0, 8.0, 30.0]
        .iter()
        .map(|&h| {
            roll_max_health_level1(&dfo_sheet::Career {
                hit_points_per_level: JsNum::Num(h),
                ..Default::default()
            })
        })
        .collect();
    ck.nums("hpLevel1", &hp1, &t["hpLevel1"]);
    for row in t["averageLevelHp"].as_array().unwrap() {
        ck.num(
            &format!("averageLevelHp {row}"),
            average_level_hp(num(&row[0]), num(&row[1])),
            &row[2],
        );
    }
    for row in t["keepFraction"].as_array().unwrap() {
        ck.num(
            &format!("keepFraction {row}"),
            keep_fraction(num(&row[0]), num(&row[1]), num(&row[2])),
            &row[3],
        );
    }
    for row in t["dfRandom"].as_array().unwrap() {
        let mut r = DfRandom::default();
        r.srand(row[0].as_i64().unwrap());
        r.bump_seed(3547);
        let raw: Vec<f64> = (0..12).map(|_| f64::from(r.rand())).collect();
        ck.nums(&format!("dfRandom raw {row}"), &raw, &row[1]);
        for (i, (a, b)) in [(0.0, 50.0), (5.0, 5.0), (-3.0, 9.0), (7.0, 6.0)]
            .into_iter()
            .enumerate()
        {
            let got = [r.random_range_inclusive(a, b), r.random_range(a, b)];
            ck.nums(&format!("dfRandom range {i} {row}"), &got, &row[2][i]);
        }
        let d = new_ruler_draws(&mut r);
        ck.num(&format!("ruler power {row}"), d.power_bonus, &row[3]);
        ck.num(
            &format!("ruler name seed {row}"),
            f64::from(d.name_seed),
            &row[4],
        );
        ck.num(
            &format!("dfRandom seed after {row}"),
            f64::from(r.seed),
            &row[5],
        );
    }
    let races: Vec<Value> = RACE_TEMPLATES
        .iter()
        .map(|r| {
            json!({
                "key": r.key, "name": r.name, "id": r.id, "artIndex": r.art_index,
                "descriptionId": r.description_id, "clipId": r.clip_id, "morphology": r.morphology,
                "morphologyIndex": r.morphology_index, "background": r.background(),
                "bodyMale": r.body_male(), "bodyFemale": r.body_female(),
                "headsMale": r.heads_male(), "headsFemale": r.heads_female(),
                "resistanceFlags": r.resistance_flags, "immunityFlags": r.immunity_flags,
                "lowToleranceFlags": r.low_tolerance_flags, "criticalWeaknessFlags": r.critical_weakness_flags,
                "specialAbilities": r.special_abilities,
            })
        })
        .collect();
    ck.eq("races", Value::Array(races), &t["races"]);
    for row in t["buffKinds"].as_array().unwrap() {
        let k = buff_kind(&JsNum::from_value(&row[0]), &JsNum::from_value(&row[1]));
        ck.eq(&format!("buffKind {row}"), json!(k), &row[2]);
    }
    for row in t["buffOdd"].as_array().unwrap() {
        let k = buff_kind(&JsNum::from_value(&row[0]), &JsNum::from_value(&row[1]));
        ck.eq(&format!("buffKind {row}"), json!(k), &row[2]);
    }
    for row in t["rounds"].as_array().unwrap() {
        let rounds: Vec<JsNum> = row[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                x.get("roundsRemaining")
                    .map_or(JsNum::Undefined, JsNum::from_value)
            })
            .collect();
        ck.num(
            &format!("maxRoundsRemaining {row}"),
            max_rounds_remaining(&rounds),
            &row[1],
        );
    }
    for row in t["numberText"].as_array().unwrap() {
        let x = num(&row[0]);
        ck.eq(
            &format!("String({row})"),
            json!(dfo_sheet::js::number_to_string(x)),
            &row[1],
        );
        if x.is_finite() {
            ck.eq(
                &format!("Intl({row})"),
                json!(dfo_sheet::js::intl_number(x)),
                &row[2],
            );
        }
    }
    for row in t["stringNumber"].as_array().unwrap() {
        ck.num(
            &format!("Number({row})"),
            dfo_sheet::js::string_to_number(row[0].as_str().unwrap()),
            &row[1],
        );
    }
    for row in t["statUpDown"].as_array().unwrap() {
        let r: Vec<f64> = row.as_array().unwrap().iter().map(num).collect();
        let (uw, up) = stat_up(r[0], r[1]);
        let (dw, dp) = stat_down(r[0], r[2], r[1]);
        ck.nums(
            &format!("statUp/Down {row}"),
            &[uw, up, dw, dp],
            &json!(row.as_array().unwrap()[3..]),
        );
    }
    let ex: Vec<f64> = [0.0, 1.0, 5.0, 45.0]
        .iter()
        .map(|&l| expected_skill_at(l))
        .collect();
    ck.nums("expectedSkillAt", &ex, &t["expectedSkillAt"]);
    ck.nums(
        "rolledStart",
        &[
            rolled_start_min(),
            ROLLED_START_AVERAGE,
            rolled_start_max(),
            legacy_start_max(),
            level_sum_top(),
            raw_per_point_past(),
        ],
        &t["rolledStart"],
    );
    for row in t["rolls"].as_array().unwrap() {
        let mut r = SeededRolls::new(row[0].as_str().unwrap());
        let got: Vec<f64> = (0..8).map(|_| r.next_roll()).collect();
        ck.nums(&format!("rolls {}", row[0]), &got, &row[1]);
    }
    for row in t["hpPerLevel"].as_array().unwrap() {
        let career = dfo_sheet::Career {
            hit_points_per_level: JsNum::Num(num(&row[2])),
            ..Default::default()
        };
        let mut stats = PerStat::default();
        stats.set(Stat::Endurance, num(&row[3]));
        let e = Character {
            character_id: JsNum::Str(row[0].as_str().unwrap().into()),
            level: JsNum::Num(num(&row[1])),
            career: Some(career.clone()),
            stats: Some(stats),
            ..Default::default()
        };
        ck.num(
            &format!("levelHealthGain {row}"),
            level_health_gain(&e),
            &row[4],
        );
        let roll = SeededRolls::new("x").next_roll();
        ck.num(
            &format!("hitPointsPerLevelUp {row}"),
            hit_points_per_level_up(&career, num(&row[3]), roll),
            &row[5],
        );
    }
    ck.done("tables");
}

#[test]
fn drains_match_the_js() {
    let mut ck = Check::new();
    for c in must("drain.json").as_array().unwrap() {
        let stats: PerStat = serde_json::from_value(c["stats"].clone()).unwrap();
        let stat = Stat::from_key(c["stat"].as_str().unwrap()).unwrap();
        let got =
            increase_drain_magnitude(stats.get(stat), num(&c["magnitude"]), num(&c["amount"]));
        ck.num("drain", got, &c["after"]);
    }
    ck.done("drain");
}

#[test]
fn sheet_frames_match_the_js() {
    let mut ck = Check::new();
    for (n, f) in must("frames.json").as_array().unwrap().iter().enumerate() {
        let m = &f["frame"];
        ck.eq(&format!("#{n} ok"), json!(sheet_frame_ok(m)), &f["ok"]);
        ck.eq(
            &format!("#{n} pairsOk"),
            json!(worn_pairs_ok(&m["worn"])),
            &f["pairsOk"],
        );
        ck.eq(
            &format!("#{n} listOk"),
            json!(worn_list_ok(&m["worn"])),
            &f["listOk"],
        );
        if !f["applied"].is_null() {
            let worn: Vec<(String, f64)> = m["worn"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p[0].as_str().unwrap().to_string(), num(&p[1])))
                .collect();
            let slice = SheetSlice {
                worn,
                fx: m["fx"].as_array().unwrap().clone(),
            };
            let mut save = f["save"].clone();
            let moved = sheet_applied(&mut save, &slice);
            ck.eq(&format!("#{n} moved"), json!(moved), &f["applied"]["moved"]);
            ck.eq(&format!("#{n} save"), save, &f["applied"]["save"]);
        }
    }
    ck.done("frames");
}

#[test]
fn sheet_claims_match_the_js() {
    let mut ck = Check::new();
    for (n, c) in must("claims.json").as_array().unwrap().iter().enumerate() {
        let got = read_gs_sheet(&c["raw"])
            .map(|s| json!({"sk": s.sk, "st": s.st, "w": s.w.map(|(a, b)| [a, b])}));
        ck.eq(&format!("claim #{n}"), json!(got), &c["read"]);
    }
    ck.done("claims");
}

#[test]
fn reputation_matches_the_js() {
    let f = must("factions.json");
    let start: Vec<Faction> = serde_json::from_value(f["start"].clone()).unwrap();
    let ids: Vec<i64> = start.iter().map(|x| x.id).collect();
    let mut store = FactionRep::new(start);
    let mut ck = Check::new();
    let mut thrown = 0;
    for (n, op) in f["ops"].as_array().unwrap().iter().enumerate() {
        let id = op[1].as_i64().unwrap();
        let amount = num(&op[2]);
        let apply = |store: &mut FactionRep| match op[0].as_str().unwrap() {
            "change" => store.change_reputation(id, amount, false),
            "changeProp" => store.change_reputation(id, amount, true),
            "set" => store.set_reputation(id, amount * 4.0),
            "power" => store.change_power(id, amount * 3.0),
            _ => store.set_flag(id, (amount.abs() as i64) & 7),
        };
        if op[3] == "throw" {
            // the JS ran out of stack here and undid the op; the port must end, its answer is not compared
            apply(&mut store.clone());
            thrown += 1;
            continue;
        }
        apply(&mut store);
        let reps: Vec<f64> = ids.iter().map(|&i| store.reputation(i)).collect();
        ck.nums(&format!("op #{n} reps"), &reps, &op[3]);
        let powers: Vec<f64> = ids.iter().map(|i| store.dict[i].power).collect();
        ck.nums(&format!("op #{n} powers"), &powers, &op[4]);
        let flags: Vec<i64> = ids.iter().map(|i| store.dict[i].flags).collect();
        ck.eq(&format!("op #{n} flags"), json!(flags), &op[5]);
        ck.eq(&format!("op #{n} flag"), json!(store.flag(id, 2)), &op[6]);
    }
    eprintln!("reputation: {thrown} ops the JS could not finish, run for termination only");
    ck.done("reputation");
}

#[test]
fn character_records_match_the_js() {
    let mut ck = Check::new();
    for (n, r) in must("records.json").as_array().unwrap().iter().enumerate() {
        let hex = r["hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let got = parse_character_record(&bytes)
            .map_or(json!("throw"), |d| serde_json::to_value(d).unwrap());
        ck.eq(&format!("record #{n}"), got, &r["parsed"]);
    }
    ck.done("records");
}
