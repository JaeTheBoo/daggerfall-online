//! src/ui/chargen.js ChargenFlow against conformance/fixtures/dfo-ruless/c_flow*.json: seeded walks of keys and
//! presses, the whole state compared after every step (the fixture keeps what changed; the test rebuilds the rest).

#![recursion_limit = "256"]

mod common;

use dfo_assets::bio::{Biog, BiogAnswer, BiogQuestion};
use dfo_ruless::flow::{Action, Career, ChargenFlow, FlowHost, Group, Hit, Sub};
use dfo_ruless::headless::STAT_KEYS;
use dfo_sheet::races::RaceTemplate;
use dfo_ui::msgbox::BoxRow;
use serde_json::{json, Map, Value};

/// cases.mjs mulberry32.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The fixture's page stubs.
struct Host {
    descr: bool,
    rep_box: bool,
    anim: f64,
    anim_left: f64,
    seeds: f64,
    clock: f64,
}

fn row(t: impl Into<String>) -> Vec<BoxRow> {
    vec![BoxRow { text: t.into(), center: false, highlight: false }]
}

impl FlowHost for Host {
    fn describe_race(&mut self, race: &RaceTemplate) -> Vec<BoxRow> {
        if self.descr {
            row(race.key)
        } else {
            vec![]
        }
    }
    fn describe_class(&mut self, i: usize) -> Option<Vec<BoxRow>> {
        self.descr.then(|| row(format!("class {i}")))
    }
    fn describe_text(&mut self, id: u32) -> Option<Vec<BoxRow>> {
        self.descr.then(|| row(format!("text {id}")))
    }
    fn build_backstory(&mut self, id: i32, effects: &[String], race: &RaceTemplate, seed: f64) -> Vec<String> {
        vec![format!("story {id} {} {} {seed}", effects.join("|"), race.key)]
    }
    fn rep_box_rows(&mut self, changed: &[f64]) -> Option<Vec<BoxRow>> {
        (self.rep_box && changed.iter().any(|c| *c != 0.0))
            .then(|| row(changed.iter().map(|c| dfo_js::num_str(*c)).collect::<Vec<_>>().join(",")))
    }
    fn seed_random(&mut self) -> f64 {
        self.seeds += 1.0;
        self.seeds
    }
    fn random_name(&mut self, _race: &str, _female: bool) -> String {
        unreachable!("the walks never press Random")
    }
    fn anim_start(&mut self, _w: usize) -> f64 {
        self.anim_left = self.anim;
        self.anim
    }
    fn anim_tick(&mut self, dt: f64) -> bool {
        self.anim_left -= dt;
        self.anim_left > 0.0
    }
    fn now(&mut self) -> f64 {
        self.clock
    }
}

fn rows(r: &Option<Vec<BoxRow>>) -> Value {
    r.as_ref().map_or(Value::Null, |r| json!(r.iter().map(|x| x.text.clone()).collect::<Vec<_>>()))
}

fn stats(s: Option<[f64; 8]>) -> Value {
    s.map_or(Value::Null, |s| Value::Object(STAT_KEYS.iter().zip(s).map(|(k, v)| ((*k).into(), json!(v))).collect()))
}

fn picks(l: &[dfo_ruless::flow::Pick]) -> Value {
    json!(l
        .iter()
        .map(|p| json!({"primary": p.primary, "secondary": p.secondary, "difficulty": p.difficulty}))
        .collect::<Vec<_>>())
}

/// The fixture's `snap(f)`, from the Rust flow.
fn snap(f: &ChargenFlow) -> Value {
    let summary = matches!(f.state.key(), "summary" | "done");
    let custom = f.custom.as_ref().map(|c| {
        json!({
            "className": c.class_name, "hp": c.hp, "skills": c.skills,
            "stats": Value::Object(STAT_KEYS.iter().zip(c.stats).map(|(k, v)| ((*k).into(), json!(v))).collect()),
            "statPool": c.stat_pool, "statCursor": c.stat_cursor,
            "reps": {"merchants": c.reps[0], "peasants": c.reps[1], "scholars": c.reps[2], "nobility": c.reps[3], "underworld": c.reps[4]},
            "repPoints": c.rep_points, "advantages": picks(&c.advantages), "disadvantages": picks(&c.disadvantages),
            "advantageAdjust": c.advantage_adjust, "disadvantageAdjust": c.disadvantage_adjust,
            "pickList": c.pick_list, "pickPrimary": c.pick_primary, "pickItems": c.pick_items,
            "sub": c.sub.map(Sub::key), "pickSlot": c.pick_slot, "pickCursor": c.pick_cursor, "pickScroll": c.pick_scroll,
            "box": rows(&c.boxed),
        })
    });
    let derived = f.derived().map(|d| {
        json!({"damage": d[0], "encumbrance": d[1], "spellPoints": d[2], "magicResist": d[3], "toHit": d[4], "hitPoints": d[5], "healingRate": d[6]})
    });
    let has_skills = f.rolled_skills.is_some();
    json!({
        "state": f.state.key(), "name": f.name, "gender": if f.female { "female" } else { "male" },
        "raceIndex": f.race_index, "faceIndex": f.face_index, "facePick": f.face_pick,
        "classIndex": f.class_index, "classListIndex": f.class_list_index, "classScroll": f.class_scroll,
        "biogQuestionIndex": f.biog_question_index, "biographyEffects": f.biography_effects, "reflexes": f.reflexes,
        "backStory": f.back_story, "repChanges": f.rep_changes, "biogRepBox": rows(&f.biog_rep_box),
        "raceConfirm": rows(&f.race_confirm), "classConfirm": rows(&f.class_confirm),
        "methodCursor": f.method_cursor, "bioMethodCursor": f.bio_method_cursor, "custom": custom,
        "career": f.career(), "customReps": f.custom_reps, "isCustom": f.is_custom,
        "qIndices": if f.q_indices.is_empty() { Value::Null } else { json!(f.q_indices) },
        "qAnswered": f.q_answered, "qWeights": f.q_weights, "qClassIndex": f.q_class_index, "qConfirm": rows(&f.q_confirm),
        "qAnimIndex": f.q_anim_index, "qPaintBlues": f.q_paint_blues, "qLines": f.q_display.as_ref().map(|q| q.lines.clone()),
        "qLabelY": f.q_label_y, "qScrollFrame": f.q_scroll_frame, "cursor": f.cursor, "statCursor": f.stat_cursor,
        "skillCursor": f.skill_cursor, "sumStatPool": f.sum_stat_pool, "sumStatCursor": f.sum_stat_cursor,
        "skillSel": {"primary": f.skill_sel[0], "major": f.skill_sel[1], "minor": f.skill_sel[2]},
        "rolledStats": stats(f.rolled_stats), "stats": stats(f.stats),
        "statPool": if f.rolled_stats.is_some() { json!(f.stat_pool) } else { Value::Null },
        "rolledSkills": f.rolled_skills, "skills": f.skills,
        "pools": if has_skills { json!({"primary": f.pools[0], "major": f.pools[1], "minor": f.pools[2]}) } else { Value::Null },
        "poolBox": rows(&f.pool_box), "skillsNeedReroll": f.skills_need_reroll,
        "sumName": if summary { json!(f.sum_name) } else { Value::Null },
        "sumReflexes": if summary { json!(f.sum_reflexes) } else { Value::Null },
        "cancelled": f.cancelled, "derived": derived, "bar": f.pick_bar_state().map(|(s, d)| json!([s, d])),
        "result": if f.done() { f.result() } else { Value::Null },
    })
}

fn hit(h: &Value, clock: f64) -> Hit {
    let o = h.as_object().unwrap();
    let (k, v) = o.iter().next().unwrap();
    let i = || v.as_i64().unwrap();
    let rows = |r: &Value| {
        r.as_array().map(|a| {
            a.iter()
                .map(|x| BoxRow { text: x["text"].as_str().unwrap().into(), center: false, highlight: false })
                .collect()
        })
    };
    match k.as_str() {
        "setRace" => Hit::SetRace(v.as_str().unwrap().into(), rows(&h["describe"])),
        "confirmRace" => Hit::ConfirmRace,
        "cancelRace" => Hit::CancelRace,
        "setGender" => Hit::SetGender(v == "female"),
        "classMethod" => Hit::ClassMethod { questions: v == "questions" },
        "answerClass" => Hit::AnswerClass(i() as usize),
        "qScroll" => Hit::QScroll(i()),
        "confirmQClass" => Hit::ConfirmQClass,
        "cancelQClass" => Hit::CancelQClass,
        "confirmClass" => Hit::ConfirmClass,
        "cancelClass" => Hit::CancelClass,
        "customSkill" => Hit::CustomSkill(i() as usize),
        "customHp" => Hit::CustomHp(i()),
        "customHelp" => Hit::CustomHelp,
        "customAdvantage" => Hit::CustomAdvantage,
        "customDisadvantage" => Hit::CustomDisadvantage,
        "advAdd" => Hit::AdvAdd,
        "advExit" => Hit::AdvExit,
        "advRemove" => Hit::AdvRemove(i()),
        "customRep" => Hit::CustomRep,
        "customExit" => Hit::CustomExit,
        "pickRow" => {
            let now = h["now"].as_f64().unwrap();
            Hit::PickRow(i(), Some(if now == 0.0 { clock } else { now }))
        }
        "pickStep" => Hit::PickStep(i()),
        "pickBar" => Hit::PickBar(v[0].as_f64().unwrap(), v[1].as_f64().unwrap()),
        "repClick" => Hit::RepClick(v[0].as_f64().unwrap(), v[1].as_f64().unwrap()),
        "repStep" => Hit::RepStep(v["group"].as_str().unwrap().into(), v["dir"].as_f64().unwrap()),
        "repExit" => Hit::RepExit,
        "customStatCursor" => Hit::CustomStatCursor(i() as usize),
        "customStatStep" => Hit::CustomStatStep(i()),
        "customBox" => Hit::CustomBox,
        "bioMethod" => Hit::BioMethod { questions: v == "questions" },
        "answerBiography" => Hit::AnswerBiography(i() as usize),
        "faceStep" => Hit::FaceStep(i()),
        "saveRoll" => Hit::SaveRoll,
        "loadRoll" => Hit::LoadRoll,
        "setStatCursor" => Hit::SetStatCursor(i()),
        "statStep" => Hit::StatStep(i()),
        "setSkillCursor" => Hit::SetSkillCursor(i()),
        "skillStep" => Hit::SkillStep(
            i(),
            match h["group"].as_str() {
                Some("primary") => Some(Group::Primary),
                Some("major") => Some(Group::Major),
                Some("minor") => Some(Group::Minor),
                _ => None,
            },
        ),
        "setReflexes" => Hit::SetReflexes(i()),
        "restart" => Hit::Restart,
        other => panic!("unported hit {other}"),
    }
}

fn action(a: &str) -> Action {
    match a {
        "up" => Action::Up,
        "down" => Action::Down,
        "confirm" => Action::Confirm,
        "back" => Action::Back,
        "plus" => Action::Plus,
        "minus" => Action::Minus,
        "reroll" => Action::Reroll,
        "backspace" => Action::Backspace,
        _ => Action::Char(a.strip_prefix("char:").unwrap().into()),
    }
}

/// The first place two answers differ, for a readable failure.
fn diff(a: &Value, b: &Value, at: &str) -> Option<String> {
    if common::same(a, b) {
        return None;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x.keys().chain(y.keys()).find_map(|k| match (x.get(k), y.get(k)) {
            (Some(p), Some(q)) => diff(p, q, &format!("{at}.{k}")),
            (p, q) if p.is_none_or(Value::is_null) && q.is_none_or(Value::is_null) => None,
            (p, q) => Some(format!("{at}.{k}: js {p:?} rust {q:?}")),
        }),
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| diff(p, q, &format!("{at}[{i}]")))
        }
        _ => Some(format!("{at}: js {} rust {}", a, b)),
    }
}

#[test]
fn chargen_flow() {
    let data = common::cases("c_flow0.json")[0][2].clone();
    let careers: Vec<Career> = data["careers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Career { name: c["name"].as_str().map(String::from), career: c["career"].clone() })
        .collect();
    let biogs: Vec<Option<Biog>> = data["biogs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            (!b.is_null()).then(|| Biog {
                backstory_id: b["backstoryId"].as_i64().unwrap() as i32,
                questions: b["questions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|q| BiogQuestion {
                        text: [q["text"][0].as_str().unwrap().into(), q["text"][1].as_str().unwrap().into()],
                        answers: q["answers"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|a| BiogAnswer {
                                text: a["text"].as_str().unwrap().into(),
                                effects: serde_json::from_value(a["effects"].clone()).unwrap(),
                            })
                            .collect(),
                    })
                    .collect(),
            })
        })
        .collect();
    let library: Vec<String> = serde_json::from_value(data["questionLibrary"].clone()).unwrap();
    let classes: Vec<u8> = serde_json::from_value(data["classesData"].clone()).unwrap();
    let (mut walks, mut steps, mut done) = (0, 0, 0);
    for part in 0.. {
        let file = format!("c_flow{part}.json");
        let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance/fixtures/dfo-ruless")
            .join(&file);
        if !p.exists() {
            break;
        }
        for case in common::cases(&file).iter().filter(|c| c[0] == "walk") {
            walks += 1;
            let (cfg, ops, want) = (&case[1][0], case[1][1].as_array().unwrap(), case[2].as_array().unwrap());
            let mut host = Host {
                descr: cfg["descr"] == true,
                rep_box: cfg["repBox"] == true,
                anim: cfg["anim"].as_f64().unwrap(),
                anim_left: 0.0,
                seeds: 0.0,
                clock: 1000.0,
            };
            let mut f = ChargenFlow::new(
                careers.clone(),
                mulberry32(cfg["seed"].as_u64().unwrap() as u32),
                cfg["online"] == true,
            );
            f.biogs = biogs.clone();
            f.question_library = library.clone();
            f.classes_data = Some(classes.clone());
            f.class_calm = cfg["calm"] == true;
            let mut js = Map::new();
            for (n, (step, changed)) in ops.iter().zip(want).enumerate() {
                steps += 1;
                let (op, clock, answer) = (&step[0], step[1].as_f64().unwrap(), &step[2]);
                host.clock = clock;
                let kind = op[0].as_str().unwrap();
                let got = match kind {
                    "key" => {
                        f.input(&action(op[1].as_str().unwrap()), &mut host);
                        Value::Null
                    }
                    "ctrlU" => {
                        f.input(&Action::ResetBonusPool, &mut host);
                        Value::Null
                    }
                    "hit" => json!(f.apply(&hit(&op[1], clock), &mut host)),
                    "tick" => {
                        f.tick(op[1].as_f64().unwrap(), &mut host);
                        Value::Null
                    }
                    "wait" => Value::Null,
                    "wheel" => {
                        f.wheel(op[1].as_i64().unwrap());
                        Value::Null
                    }
                    "click" => json!(f.click_class_row(op[1].as_i64().unwrap(), clock, &mut host)),
                    "pickRow" => json!(f.apply(&Hit::PickRow(op[1].as_i64().unwrap(), Some(clock)), &mut host)),
                    "pickRow2" => {
                        let r = op[1].as_i64().unwrap();
                        f.apply(&Hit::PickRow(r, Some(clock)), &mut host);
                        json!(f.apply(&Hit::PickRow(r, Some(clock + 100.0)), &mut host))
                    }
                    "bar" => json!(f.apply(&Hit::PickBar(op[1].as_f64().unwrap(), op[2].as_f64().unwrap()), &mut host)),
                    "hover" => {
                        f.hover(0.0, op[1].as_f64().unwrap(), op[2] == true);
                        Value::Null
                    }
                    "release" => {
                        f.release_pick_bar();
                        Value::Null
                    }
                    other => panic!("unported op {other}"),
                };
                for (k, v) in changed.as_object().unwrap() {
                    js.insert(k.clone(), v.clone());
                }
                let at = format!("{file} walk {walks} step {n} {op}");
                assert!(common::same(answer, &got), "{at}: answer js {answer} rust {got}");
                if let Some(d) = diff(&Value::Object(js.clone()), &snap(&f), &at) {
                    panic!("{d}");
                }
            }
            done += usize::from(f.done());
        }
    }
    assert!(walks >= 60 && steps >= 5000 && done >= 40, "c_flow shrank: {walks} walks, {steps} steps, {done} done");
}
