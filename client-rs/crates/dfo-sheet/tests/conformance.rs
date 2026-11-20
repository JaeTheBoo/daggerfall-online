//! The sheet rules against the JS: every number in conformance/fixtures/sheet, bit for bit.
//! Run `node conformance/run-all.mjs` first (the fixtures are written by the JS, not kept in git).

use dfo_sheet::advance::*;
use dfo_sheet::character::{Character, LayerExtra, PerStat, Stat};
use dfo_sheet::derived::*;
use dfo_sheet::dfrandom::{new_ruler_draws, DfRandom};
use dfo_sheet::effects::*;
use dfo_sheet::faction::{Faction, FactionRep};
use dfo_sheet::gs_sheet::{gs_sheet_of, read_gs_sheet, HandWeapon};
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

/// A number as the fixture writes it: NaN, the infinities and -0 as strings, null as NaN.
fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        Value::Null => f64::NAN,
        _ => panic!("not a number: {v}"),
    }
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
}

impl Check {
    fn new() -> Check {
        Check {
            fails: Vec::new(),
            count: 0,
        }
    }
    fn num(&mut self, what: &str, got: f64, want: &Value) {
        self.count += 1;
        if !same(got, num(want)) {
            self.fails.push(format!("{what}: got {got:?}, JS {want}"));
        }
    }
    fn nums(&mut self, what: &str, got: &[f64], want: &Value) {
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
        eprintln!("{what}: {} values match", self.count);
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
        ck.nums(&w("liveStat"), &live, &o["liveStat"]);
        ck.num(&w("maxFatigue"), max_fatigue(&e), &o["maxFatigue"]);
        let cf: Vec<f64> = [-5.0, 0.0, 3000.0, 99999.0]
            .iter()
            .map(|&v| clamp_fatigue(&e, v))
            .collect();
        ck.nums(&w("clampFatigue"), &cf, &o["clampFatigue"]);
        ck.num(&w("maxBreath"), max_breath(&e), &o["maxBreath"]);
        let per = |f: &dyn Fn(usize) -> f64| ids.iter().map(|&i| f(i)).collect::<Vec<_>>();
        ck.nums(
            &w("permanentSkill"),
            &per(&|i| permanent_skill_value(&e, i)),
            &o["permanentSkill"],
        );
        ck.nums(
            &w("skillValue"),
            &per(&|i| skill_value(&e, i)),
            &o["skillValue"],
        );
        ck.nums(
            &w("skillMod"),
            &per(&|i| skill_mod_of(&e, i)),
            &o["skillMod"],
        );
        ck.nums(
            &w("displaySkill"),
            &per(&|i| display_skill_value(&e, i)),
            &o["displaySkill"],
        );
        ck.nums(
            &w("realSkill"),
            &per(&|i| real_skill_value(&e, i)),
            &o["realSkill"],
        );
        let texts: Vec<Value> = ids
            .iter()
            .map(|&i| json!(skill_value_text(&e, i)))
            .collect();
        ck.eq(&w("skillText"), Value::Array(texts), &o["skillText"]);
        ck.num(&w("jump"), jump_speed_multiplier(&e), &o["jump"]);
        let lus = level_up_skill_sum(&e).map_or(json!("throw"), |v| opt(Some(v)));
        ck.eq(&w("levelUpSkillSum"), lus, &o["levelUpSkillSum"]);
        {
            let mut c = e.clone();
            let recent: Vec<Value> = ids
                .iter()
                .map(|&i| json!(get_skill_recently_increased(&mut c, i)))
                .collect();
            ck.eq(&w("recent"), Value::Array(recent), &o["recent"]);
            set_skill_recently_increased(&mut c, 31);
            set_skill_recently_increased(&mut c, 34);
            ck.eq(
                &w("recentAfterSet"),
                json!(c.skills_recently_raised),
                &o["recentAfterSet"],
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
            ],
            &o["formulas"],
        );
        ck.num(&w("maxHealth"), max_health(&e), &o["maxHealth"]);
        ck.num(&w("maxMagicka"), max_magicka(&e), &o["maxMagicka"]);
        ck.num(&w("rawMaxHealth"), raw_max_health(&e), &o["rawMaxHealth"]);
        {
            let mut f = e.clone();
            fill_vital_signs(&mut f);
            ck.nums(
                &w("filled"),
                &[f.health.unwrap(), f.fatigue.unwrap(), f.magicka.unwrap()],
                &o["filled"],
            );
        }
        {
            let mut c = e.clone();
            if !raw["layer"].is_null() {
                apply_layer(&mut c, &raw["layer"]);
                let l = &o["layer"];
                ck.eq(&w("layer.renownHp"), opt(c.renown_hp), &l["renownHp"]);
                ck.eq(&w("layer.renownMp"), opt(c.renown_mp), &l["renownMp"]);
                ck.nums(
                    &w("layer.max"),
                    &[max_health(&c), max_magicka(&c)],
                    &json!([l["maxHealth"], l["maxMagicka"]]),
                );
                ck.eq(&w("layer.evenHp"), opt(c.even_hp), &l["evenHp"]);
                ck.eq(&w("layer.health"), opt(c.health), &l["health"]);
                ck.eq(&w("layer.magicka"), opt(c.magicka), &l["magicka"]);
            }
            if e.career
                .as_ref()
                .is_some_and(|c| c.hit_points_per_level.is_some())
            {
                let (lv, mh, gain) =
                    level_health_preview(&c, Some(&[0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0]));
                ck.nums(&w("preview"), &[lv, mh, gain], &o["preview"]);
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
            &o["mentor"],
        );
        let ms: Vec<f64> = [0.0, 25.0, 30.0, 31.0, 55.0, 100.0, 150.0, 200.0]
            .iter()
            .map(|&v| mentored_skill(&e, v))
            .collect();
        ck.nums(&w("mentoredSkill"), &ms, &o["mentoredSkill"]);
        {
            let m = &o["master"];
            ck.eq(
                &w("master.active"),
                json!(master_skills_active(&e)),
                &m["active"],
            );
            let groups: Vec<Value> = ids
                .iter()
                .map(|&i| json!(career_group_of(&e, i).map(|g| g.as_str())))
                .collect();
            ck.eq(&w("master.group"), Value::Array(groups), &m["group"]);
            let slots: Vec<Value> = CareerGroup::ALL
                .iter()
                .map(|&g| {
                    let s = mastery_slots(&e, g);
                    json!([s.used, s.max, s.left])
                })
                .collect();
            ck.eq(&w("master.slots"), Value::Array(slots), &m["slots"]);
            ck.eq(
                &w("master.masterable"),
                json!(masterable_count(
                    &e,
                    &[19, 20, 22, 28, 29, 30, 31, 32, 33, 34]
                )),
                &m["masterable"],
            );
            let pass: Vec<Value> = ids
                .iter()
                .map(|&i| json!(skill_can_pass_cap(&e, i)))
                .collect();
            ck.eq(&w("master.canPass"), Value::Array(pass), &m["canPass"]);
            let refusal: Vec<Value> = ids
                .iter()
                .map(|&i| json!(mastery_refusal(&e, i).map(|r| r.text())))
                .collect();
            ck.eq(&w("master.refusal"), Value::Array(refusal), &m["refusal"]);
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
            ck.nums(&w("master.capped"), &capped, &m["capped"]);
            ck.num(
                &w("master.cappedAny"),
                master_capped_skill(&e, 150.0, None),
                &m["cappedAny"],
            );
        }
        if e.career.is_some() && e.skill_list().is_some() {
            ck.num(&w("priceLevel"), raise_price_level(&e), &o["priceLevel"]);
            let prog: Vec<Value> = ids
                .iter()
                .map(|&i| match skill_advance_progress(&e, i, Some(4000.0)) {
                    None => json!("throw"),
                    Some(p) => json!([
                        opt(Some(p.have)),
                        opt(Some(p.need)),
                        p.ready,
                        p.held.map(|h| h.as_str()),
                        opt(Some(p.wait))
                    ]),
                })
                .collect();
            ck.eq(&w("progress"), Value::Array(prog), &o["progress"]);
            let waits: Vec<f64> = [None, Some(0.0), Some(4000.0), Some(5361.0)]
                .iter()
                .map(|&t| skill_check_wait(&e, t))
                .collect();
            ck.nums(&w("wait"), &waits, &o["wait"]);
            match skills_ready_to_improve(&e) {
                None => ck.eq(&w("ready"), json!("throw"), &o["ready"]),
                Some(r) => {
                    ck.eq(&w("ready"), json!(r), &o["ready"]);
                    let counts: Vec<Value> = [None, Some(4000.0), Some(9000.0)]
                        .iter()
                        .map(|&t| json!(count_ready_to_improve(&e, t, 0.0)))
                        .collect();
                    ck.eq(&w("readyCount"), Value::Array(counts), &o["readyCount"]);
                }
            }
            ck.eq(
                &w("alreadyMastered"),
                json!(already_mastered_a_skill(&e)),
                &o["alreadyMastered"],
            );
            ck.num(&w("earned"), earned_level(&e), &o["earned"]);
            {
                let mut c = e.clone();
                let up = check_for_level_up(&mut c);
                ck.eq(
                    &w("check"),
                    json!([up, c.ready_to_level_up, opt(c.pending_level)]),
                    &o["check"],
                );
            }
            let r = &o["raise"];
            if r == "throw" {
                ck.eq(
                    &w("raise"),
                    json!(raise_skills(&mut e.clone(), 1e9).is_none()),
                    &json!(true),
                );
            } else {
                let mut c = e.clone();
                let out = raise_skills(&mut c, num(&r["at"])).expect("raise");
                ck.eq(&w("raise.raised"), json!(out.raised), &r["raised"]);
                ck.eq(&w("raise.leveled"), json!(out.level_up), &r["leveled"]);
                let skills: Vec<Value> = c.skill_list().unwrap().iter().map(|v| opt(*v)).collect();
                ck.eq(&w("raise.skills"), Value::Array(skills), &r["skills"]);
                ck.nums(
                    &w("raise.skillUses"),
                    c.skill_uses.as_ref().unwrap(),
                    &r["skillUses"],
                );
                match &c.skill_progress {
                    None => ck.eq(&w("raise.skillProgress"), Value::Null, &r["skillProgress"]),
                    Some(p) => ck.nums(&w("raise.skillProgress"), p, &r["skillProgress"]),
                }
                ck.eq(
                    &w("raise.recent"),
                    json!(c.skills_recently_raised),
                    &r["recent"],
                );
                ck.eq(
                    &w("raise.current"),
                    opt(c.current_level_up_skill_sum),
                    &r["current"],
                );
                ck.eq(&w("raise.ready"), json!(c.ready_to_level_up), &r["ready"]);
                ck.eq(&w("raise.pending"), opt(c.pending_level), &r["pending"]);
                ck.eq(&w("raise.last"), opt(c.last_skill_check_time), &r["last"]);
            }
        }
        {
            let l = &o["level"];
            ck.eq(&w("level.atCap"), json!(at_level_cap(&e)), &l["atCap"]);
            let end = e
                .stats
                .as_ref()
                .and_then(|s| s.get(Stat::Endurance))
                .unwrap_or(f64::NAN);
            ck.num(
                &w("level.evenFloor"),
                even_hp_floor(e.career.as_ref(), e.level, end),
                &l["evenFloor"],
            );
            ck.num(
                &w("level.evenOf"),
                even_hp_of(&e, e.max_health, end),
                &l["evenOf"],
            );
            ck.eq(&w("level.held"), opt(held_sum(&e)), &l["held"]);
            ck.eq(
                &w("level.sumsFinite"),
                json!(sums_finite(&e)),
                &l["sumsFinite"],
            );
            ck.eq(
                &w("level.birthOk"),
                json!(birth_skill_ok(&e, false)),
                &l["birthOk"],
            );
            ck.eq(
                &w("level.birthOkLegacy"),
                json!(birth_skill_ok(&e, true)),
                &l["birthOkLegacy"],
            );
            if e.career.is_some() && e.skill_list().is_some() {
                let (now, max) = online_level_raw_points(&e);
                ck.nums(&w("level.rawPoints"), &[now, max], &l["rawPoints"]);
                ck.eq(&w("level.owed"), json!(level_owed(&e)), &l["owed"]);
                let next = e.level_or1() + 1.0;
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
                ck.eq(&w("level.refusal"), Value::Array(refusals), &l["refusal"]);
                if e.career
                    .as_ref()
                    .is_some_and(|c| c.hit_points_per_level.is_some())
                {
                    ck.num(
                        &w("level.healthGain"),
                        level_health_gain(&e),
                        &l["healthGain"],
                    );
                }
                let mut c = e.clone();
                let a = LevelUpAsk {
                    to: Some(c.level_or1() + 1.0),
                    s: Some(lowest_spread(c.stats.as_ref(), 5.0).to_vec()),
                };
                let answer = level_up_act(&mut c, &a);
                let la = &l["act"];
                ck.eq(&w("act.ok"), json!(answer.ok), &la["ok"]);
                ck.eq(&w("act.text"), json!(answer.text), &la["text"]);
                ck.eq(&w("act.spread"), json!(a.s), &la["spread"]);
                ck.eq(&w("act.level"), opt(c.level), &la["level"]);
                ck.num(&w("act.maxHealth"), max_health(&c), &la["maxHealth"]);
                ck.eq(&w("act.health"), opt(c.health), &la["health"]);
                let st: Vec<Value> = Stat::ALL
                    .iter()
                    .map(|&s| opt(c.stats.as_ref().and_then(|m| m.get(s))))
                    .collect();
                ck.eq(&w("act.stats"), Value::Array(st), &la["stats"]);
                ck.eq(&w("act.ready"), json!(c.ready_to_level_up), &la["ready"]);
                ck.eq(&w("act.pending"), opt(c.pending_level), &la["pending"]);
                ck.eq(
                    &w("act.current"),
                    opt(c.current_level_up_skill_sum),
                    &la["current"],
                );
            }
            let mut c = e.clone();
            ck.eq(
                &w("level.released"),
                json!(release_cap_latch(&mut c)),
                &l["released"],
            );
        }
        {
            let s = &o["spread"];
            let stats = e.stats.as_ref();
            ck.eq(
                &w("spread.allMax"),
                json!(all_stats_max(stats)),
                &s["allMax"],
            );
            let lows: Vec<Value> = [0.0, 1.0, 5.0, 30.0]
                .iter()
                .map(|&p| json!(lowest_spread(stats, p)))
                .collect();
            ck.eq(&w("spread.lowest"), Value::Array(lows), &s["lowest"]);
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
            ck.eq(&w("spread.refusal"), Value::Array(refusals), &s["refusal"]);
        }
        {
            let f = &o["fx"];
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
            ck.eq(&w("fx.has"), Value::Array(has), &f["has"]);
            let got = json!({
                "invisible": is_invisible(&e),
                "blending": is_blending(&e),
                "shade": is_a_shade(&e),
                "concealed": is_magically_concealed(&e),
                "bits": conceal_bits(&e),
                "paralyzed": entity_is_paralyzed(&e),
                "immune": is_immune_to_paralysis(&e),
                "waterWalking": is_entity_water_walking(&e),
                "enhancedJumping": is_enhanced_jumping(&e),
            });
            let mut want = f.clone();
            want.as_object_mut().unwrap().remove("has");
            ck.eq(&w("fx"), got, &want);
        }
        {
            let items = raw["items"].as_array().cloned().unwrap_or_default();
            let fx = raw["activeEffects"].as_array().cloned().unwrap_or_default();
            let s = sheet_slice_of(&items, &fx);
            ck.eq(
                &w("slice"),
                json!({"worn": s.worn, "fx": s.fx}),
                &o["slice"],
            );
        }
        if !o["gs"].is_null() {
            let g = &o["gs"];
            let hand = g["hand"].as_array().map(|h| HandWeapon {
                template: num(&h[0]),
                material: num(&h[1]),
                skill: h[2].as_u64().map(|s| s as usize),
            });
            let sheet = gs_sheet_of(&e, hand);
            let mut got = json!({"sk": sheet.sk, "st": sheet.st});
            if let Some((t, m)) = sheet.w {
                got["w"] = json!([t, m]);
            }
            ck.eq(&w("gs"), got, &g["sheet"]);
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
    let sm: Vec<f64> = (0..256).map(|h| spell_point_multiplier(h * 256)).collect();
    ck.nums("spellMult", &sm, &t["spellMult"]);
    let hp1: Vec<f64> = [0.0, 8.0, 30.0]
        .iter()
        .map(|&h| {
            roll_max_health_level1(&dfo_sheet::Career {
                hit_points_per_level: Some(h),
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
        let k = buff_kind(row[0].as_i64().unwrap(), row[1].as_i64().unwrap());
        ck.eq(&format!("buffKind {row}"), json!(k), &row[2]);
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
            hit_points_per_level: Some(num(&row[2])),
            ..Default::default()
        };
        let mut stats = PerStat::default();
        stats.set(Stat::Endurance, num(&row[3]));
        let e = Character {
            character_id: Some(row[0].as_str().unwrap().into()),
            level: Some(num(&row[1])),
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
    for (n, op) in f["ops"].as_array().unwrap().iter().enumerate() {
        let id = op[1].as_i64().unwrap();
        let amount = num(&op[2]);
        match op[0].as_str().unwrap() {
            "change" => store.change_reputation(id, amount, false),
            "changeProp" => store.change_reputation(id, amount, true),
            "set" => store.set_reputation(id, amount * 4.0),
            "power" => store.change_power(id, amount * 3.0),
            _ => store.set_flag(id, (amount.abs() as i64) & 7),
        };
        let reps: Vec<f64> = ids.iter().map(|&i| store.reputation(i)).collect();
        ck.nums(&format!("op #{n} reps"), &reps, &op[3]);
        let powers: Vec<f64> = ids.iter().map(|i| store.dict[i].power).collect();
        ck.nums(&format!("op #{n} powers"), &powers, &op[4]);
        let flags: Vec<i64> = ids.iter().map(|i| store.dict[i].flags).collect();
        ck.eq(&format!("op #{n} flags"), json!(flags), &op[5]);
        ck.eq(&format!("op #{n} flag"), json!(store.flag(id, 2)), &op[6]);
    }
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
