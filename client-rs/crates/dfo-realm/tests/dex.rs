//! Daggerfall Enemy Expansion held to the JS (`conformance/realm/dex.mjs`).
mod common;

use common::{f, Xs128};
use dfo_realm::dex::{
    art, bodies, combat, csv, encounters::*, enums::*, equipment, ids, install, names, spells, switches, tables::*,
    troll,
};
use serde_json::{json, Map, Value};

/// A Rust answer in the fixtures' encoding (-0 as "-0").
fn enc(v: Value) -> Value {
    match v {
        Value::Number(n) if n.as_f64().is_some_and(|x| x == 0.0 && x.is_sign_negative()) => json!("-0"),
        Value::Array(a) => Value::Array(a.into_iter().map(enc).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, enc(v))).collect()),
        o => o,
    }
}

/// A fixture value back in the crate's encoding ("-0" as a float -0).
fn dec(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(dec).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), dec(v))).collect()),
        o => o.clone(),
    }
}

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}

fn pairs(t: &[(&str, i64)]) -> Value {
    Value::Object(t.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect())
}

fn res<T, E: ToString>(r: Result<T, E>, ok: impl FnOnce(T) -> Value) -> Result<Value, String> {
    r.map(ok).map_err(|e| e.to_string())
}

fn careers_out(c: &Careers, base: &Row) -> Value {
    Value::Array(
        c.0.iter()
            .map(|sp| {
                let b = sp.base.map_or(Value::Null, |(k, i)| json!({ "kind": k, "index": i }));
                if sp.edits.is_empty() {
                    json!({ "name": sp.name, "base": b })
                } else {
                    json!({ "name": sp.name, "base": b, "over": career_from_spec(sp, Some(base)), "fresh": career_from_spec(sp, None) })
                }
            })
            .collect(),
    )
}

fn enemies_out(r: &EnemyRead) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(
        "enemies".into(),
        r.enemies
            .iter()
            .map(|(id, e)| json!([jv(*id), { "row": e.row, "props": e.props.to_json(), "careerName": e.career_name }]))
            .collect(),
    );
    m.insert(
        "classic".into(),
        r.classic
            .iter()
            .map(|(id, c)| json!([jv(*id), { "row": c.row, "props": c.props.to_json(), "lines": c.lines.len() }]))
            .collect(),
    );
    m.insert(
        "spellbooks".into(),
        r.spellbooks.iter().map(|(n, ids)| json!([n, ids.iter().map(|x| jv(*x)).collect::<Vec<_>>()])).collect(),
    );
    m.insert("questFoes".into(), r.quest_foes.iter().map(|(id, n)| json!([jv(*id), n])).collect());
    m
}

fn opt_arr(v: &Option<Vec<f64>>) -> Value {
    v.as_ref().map_or(Value::Null, |a| a.iter().map(|x| jv(*x)).collect())
}

fn encounters_out(r: &EncounterRead) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(
        "tables".into(),
        r.tables
            .iter()
            .map(|(k, t)| {
                let t = &r.all[*t];
                json!([k, { "name": t.name, "tableIndices": opt_arr(&t.table_indices), "enemyIds": opt_arr(&t.enemy_ids) }])
            })
            .collect(),
    );
    m.insert(
        "byIndex".into(),
        r.by_index
            .iter()
            .map(|(i, l)| json!([jv(*i), l.iter().map(|t| r.all[*t].name.clone()).collect::<Vec<_>>()]))
            .collect(),
    );
    m
}

fn logger(logs: &mut Vec<Value>) -> impl FnMut(&str, &str) + '_ {
    |l, m| logs.push(json!([l, m]))
}

fn files_of(v: &Value) -> Vec<(String, String)> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|p| (p[0].as_str().unwrap_or("").to_string(), p[1].as_str().unwrap_or("").to_string()))
        .collect()
}

fn base_career() -> Row {
    let mut b = new_career("Base");
    b.insert("strength".into(), json!(41));
    b.insert("resistanceFlags".into(), json!(12));
    b.insert("attackModifierFlags".into(), json!(255));
    b.insert("luck".into(), json!(3));
    b
}

fn dex_careers() -> Careers {
    let mut c = classic_careers();
    read_career_table(&install::table_text("CareerBase.cdb.csv").unwrap(), &mut c, "CareerBase.cdb", &mut |_, _| {});
    c
}

#[test]
fn dex_matches_js() {
    let mut basics: Map<String, Value> = Map::new();
    let mut vanilla: Vec<Vec<f64>> = Vec::new();
    let mut read: Option<install::DexRead> = None;
    let careers = dex_careers();
    let mut sprite_entries: Option<Vec<art::SpriteEntry>> = None;
    common::run("dex", |func, a| {
        let rows_of = |basics: &Map<String, Value>| {
            let b = basics.clone();
            move |id: f64| b.get(&dfo_realm::js::num_to_string(id)).and_then(|v| dec(v).as_object().cloned())
        };
        let out: Result<Value, String> = match func {
            "table" => Ok(match s(&a[0]).unwrap_or("") {
                "MOBILE_TYPES" => pairs(MOBILE_TYPES),
                "MOBILE_TEAMS" => json!(MOBILE_TEAMS),
                "MOBILE_BEHAVIOUR" => pairs(MOBILE_BEHAVIOUR),
                "WEAPON_MATERIALS" => pairs(WEAPON_MATERIALS),
                "ENEMY_GROUPS" => pairs(ENEMY_GROUPS),
                "GROUP_BITS" => json!(GROUP_BITS),
                "EFFECT_FLAGS" => Value::Object(EFFECT_FLAGS.iter().map(|(k, v)| ((*k).into(), json!(v))).collect()),
                "SKILLS" => pairs(SKILLS),
                "DUNGEON_TYPES" => {
                    let mut m: Map<String, Value> =
                        DUNGEON_TYPES.iter().enumerate().map(|(i, n)| ((*n).into(), json!(i))).collect();
                    m.insert("NoDungeon".into(), json!(255));
                    Value::Object(m)
                }
                "CLIMATE" => CLIMATE_TABLE.iter().map(|(c, b)| json!([c, b])).collect(),
                "MONSTER_SPELL_LISTS" => {
                    Value::Object(spells::MONSTER_SPELL_LISTS.iter().map(|(k, l)| (k.to_string(), json!(l))).collect())
                }
                "CLASSIC_HIT_ARM" => {
                    Value::Object(combat::CLASSIC_HIT_ARM.iter().map(|(k, l)| (k.to_string(), json!(l))).collect())
                }
                "MOBILE_AFFINITY" => json!(MOBILE_AFFINITY),
                "DEX_DEFAULT_TABLES" => json!(dex_default_tables()),
                "CAREER_SKILLS" => pairs(&career_skills()),
                _ => return None,
            }),
            "tableText" => {
                Ok(Value::Object(install::all_table_text().into_iter().map(|(k, v)| (k, json!(v))).collect()))
            }
            "splitCsvLine" => Ok(json!(csv::split_csv_line(s(&a[0])?))),
            "splitCsvHeader" => Ok(json!(csv::split_csv_header(s(&a[0])?))),
            "csvLines" => Ok(json!(csv::csv_lines(s(&a[0])?))),
            "parseCsInt" => match s(&a[0]) {
                Some(t) => res(csv::parse_cs_int(t, "ctx"), |x| enc(jv(x))),
                None => res(csv::parse_cs_int("null", "ctx"), |x| enc(jv(x))),
            },
            "parseArrayArg" => res(csv::parse_array_arg(s(&a[0]), "ctx"), |v| enc(v.into_iter().map(jv).collect())),
            "parseFloatArrayArg" => {
                res(csv::parse_float_array_arg(s(&a[0]), "ctx"), |v| enc(v.into_iter().map(jv).collect()))
            }
            "parseBool" => res(csv::parse_bool(s(&a[0]), "ctx"), |b| json!(b)),
            "parseEnum" => {
                let names: Vec<(&str, i64)> = match s(&a[1])? {
                    "TOLERANCE" => TOLERANCE.iter().enumerate().map(|(i, n)| (*n, i as i64)).collect(),
                    "MOBILE_BEHAVIOUR" => MOBILE_BEHAVIOUR.to_vec(),
                    "ENEMY_GROUPS" => ENEMY_GROUPS.to_vec(),
                    _ => WEAPON_MATERIALS.to_vec(),
                };
                let tok = s(&a[0]).unwrap_or("null");
                res(parse_enum(&names, tok, a[2] == json!(true), s(&a[1])?), enc)
            }
            "readCareerTables" => {
                let mut logs = Vec::new();
                let mut c = classic_careers();
                for (i, t) in a[0].as_array()?.iter().enumerate() {
                    read_career_table(t.as_str()?, &mut c, &format!("c{i}"), &mut logger(&mut logs));
                }
                Ok(enc(json!({ "careers": careers_out(&c, &base_career()), "logs": logs })))
            }
            "basics" => {
                basics = a[0].as_object().cloned().unwrap_or_default();
                Ok(json!(true))
            }
            "vanilla" => {
                vanilla =
                    a[0].as_array()?.iter().map(|t| t.as_array().into_iter().flatten().map(f).collect()).collect();
                Ok(json!(true))
            }
            "readEnemyTables" => {
                let mut logs = Vec::new();
                let foes: Vec<String> = a[1].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                let live = rows_of(&basics);
                let ctx = EnemyCtx {
                    live_row: &live,
                    has_foe: &|n| foes.iter().any(|f| f == n),
                    classic_name: &|id| Some(format!("Classic{}", dfo_realm::js::num_to_string(id))),
                };
                let r = read_enemy_tables(&files_of(&a[0]), &careers, &ctx, &mut logger(&mut logs));
                let mut m = enemies_out(&r);
                m.insert("logs".into(), json!(logs));
                Ok(enc(Value::Object(m)))
            }
            "encounterTables" => {
                let mut logs = Vec::new();
                let mut r = read_encounter_tables(&files_of(&a[0]), &mut logger(&mut logs));
                let v = vanilla.clone();
                add_default_encounter_tables(
                    &mut r,
                    &|i| v.get(i).cloned().unwrap_or_default(),
                    &mut logger(&mut logs),
                );
                let mut m = encounters_out(&r);
                m.insert("logs".into(), json!(logs));
                Ok(enc(Value::Object(m)))
            }
            "selector" => {
                let files: Vec<(String, String)> =
                    install::all_table_text().into_iter().filter(|(n, _)| n.ends_with(".tdb.csv")).collect();
                let mut er = read_encounter_tables(&files, &mut |_, _| {});
                let v = vanilla.clone();
                add_default_encounter_tables(&mut er, &|i| v.get(i).cloned().unwrap_or_default(), &mut |_, _| {});
                let mut r = Xs128::new(f(&a[0]) as i32);
                let mut sel = DexEncounterSelector::default();
                let mut out = Vec::new();
                let ids = |x: Option<Vec<f64>>| x.map_or(Value::Null, |v| v.into_iter().map(jv).collect());
                for _ in 0..120 {
                    let what = (r.next() * 5.0).floor() as i64;
                    let index = (r.next() * 40.0).floor();
                    let climate = 222.0 + (r.next() * 13.0).floor();
                    match what {
                        0 => {
                            let u2 = (r.next() * 200000.0).floor() - 50000.0;
                            let region = (r.next() * 300.0).floor() - 20.0;
                            let t = sel.table(&er, index, Some(DungeonSeed { unknown2: u2, region }));
                            out.push(json!(["dungeon", jv(index), ids(t)]));
                        }
                        1 => out.push(json!(["table", jv(index), ids(sel.table(&er, index, None))])),
                        2 => {
                            sel.climate_tables(&er, climate, &mut || r.next());
                            out.push(json!(["climate", jv(climate)]));
                        }
                        3 => {
                            sel.enter_location_rect(&er, climate, &mut || r.next());
                            out.push(json!(["enter", jv(climate)]));
                        }
                        _ => {
                            let c = DexEncounterSelector::choices(&er, index)
                                .map_or(Value::Null, |l| l.into_iter().map(|v| ids(Some(v))).collect());
                            out.push(json!(["choices", jv(index), c]));
                        }
                    }
                }
                Ok(enc(json!(out)))
            }
            "dexRead" => {
                let live = rows_of(&basics);
                let v = vanilla.clone();
                let game = install::GameTables {
                    live_row: &live,
                    vanilla: &|i| v.get(i).cloned().unwrap_or_default(),
                    classic_name: &|_| None,
                };
                let mudex = a[0] == json!(true);
                let r = install::DexRead::read(mudex, &game, &mut |_, _| {});
                let mut m = enemies_out(&r.enemies);
                m.insert("careers".into(), careers_out(&r.careers, &base_career()));
                m.insert("encounters".into(), Value::Object(encounters_out(&r.encounters)));
                if !mudex {
                    read = Some(r.clone());
                }
                Ok(enc(Value::Object(m)))
            }
            "dexClassicRow" => {
                let live = rows_of(&basics);
                let v = vanilla.clone();
                let game = install::GameTables {
                    live_row: &live,
                    vanilla: &|i| v.get(i).cloned().unwrap_or_default(),
                    classic_name: &|_| None,
                };
                let r = install::DexRead::read(a[2] == json!(true), &game, &mut |_, _| {});
                let row = dec(&a[1]).as_object().cloned().unwrap_or_default();
                Ok(enc(Value::Object(r.classic_row(f(&a[0]), &row))))
            }
            _ => {
                let r = read.as_ref()?;
                let props_of = |id: f64| {
                    r.enemies
                        .enemy(id)
                        .map(|e| e.props.clone())
                        .or_else(|| r.enemies.classic_of(id).map(|c| c.props.clone()))
                };
                let id = a.first().map_or(f64::NAN, f);
                match func {
                    "dexClassTable" => {
                        Ok(enc(equipment::dex_class_table(id, props_of(id).as_ref()).map_or(Value::Null, jv)))
                    }
                    "dexEnemyNameText" => Ok(json!(names::dex_enemy_name_text(id))),
                    "dexClassTableOf" => {
                        let p = Props { equipment_table: s(&a[0]).map(String::from), ..Props::default() };
                        Ok(enc(equipment::dex_class_table(5.0, Some(&p)).map_or(Value::Null, jv)))
                    }
                    "dexArmorTemplateIndex" => {
                        let career = json!({ "weaponArmorShieldsBitfield": dec(&a[1]) });
                        let roll = f(&a[2]);
                        Ok(json!(equipment::dex_armor_template_index(
                            s(&a[0])?,
                            Some(&career),
                            a[3] == json!(true),
                            &mut || roll
                        )))
                    }
                    "spellbookLogs" | "spellbook" | "spellbookTables" => {
                        let ids = spell_ids(r);
                        let mut logs = Vec::new();
                        let books =
                            spells::DexSpellbooks::new(&r.enemies.spellbooks, &props_of, &ids, &mut logger(&mut logs));
                        Ok(match func {
                            "spellbookLogs" => json!(logs),
                            "spellbook" => books.spellbook(props_of(id).as_ref(), f(&a[1])).map_or(Value::Null, |v| v.into_iter().map(jv).collect()),
                            _ => spells::dex_spellbook_tables()
                                .into_iter()
                                .map(|(n, t)| {
                                    json!([n, t.iter().map(|b| json!({ "spellIds": b.spell_ids.iter().map(|x| jv(*x)).collect::<Vec<_>>(), "minLevel": jv(b.min_level) })).collect::<Vec<_>>()])
                                })
                                .collect(),
                        })
                    }
                    "monsterHitSpells" => {
                        let mut p = props_of(id);
                        if !a[1].is_null() {
                            let mut q = p.unwrap_or_default();
                            q.on_hit_effect = f(&a[1]);
                            p = Some(q);
                        }
                        Ok(match combat::dex_monster_hit(id, p.as_ref()) {
                            combat::HitArm::Classic(3) => json!([66]),
                            combat::HitArm::ReadySpell(s) => json!([s]),
                            _ => json!([]),
                        })
                    }
                    "skeletal" => Ok(json!(combat::dex_skeletal(id, props_of(id).as_ref()))),
                    "group" => Ok(combat::dex_group(&r.enemies, id).unwrap_or(Value::Null)),
                    "language" => Ok(combat::dex_language(&r.enemies, id).unwrap_or(Value::Null)),
                    "gender" => Ok(json!(combat::dex_gender(props_of(id).as_ref()))),
                    "DEX_ENEMY_IDS" => Ok(json!(ids::dex_enemy_ids().iter().map(|x| jv(*x)).collect::<Vec<_>>())),
                    "switches" => {
                        let latch = a[0].as_bool();
                        let mlatch = a[2].as_bool();
                        Ok(json!([
                            switches::dex_loaded(latch, a[1] == json!(true)),
                            switches::mudex_loaded(mlatch),
                            switches::meaner_monsters_alone(a[3] == json!(true), latch)
                        ]))
                    }
                    "DEX_CREATURE_MATCH" => Ok(Value::Object(
                        bodies::DEX_CREATURE_MATCH
                            .iter()
                            .map(|(k, m)| {
                                let mut o = Map::new();
                                if !m.creature.is_empty() {
                                    o.insert("creature".into(), json!(m.creature));
                                }
                                if let Some(x) = m.miss {
                                    o.insert("miss".into(), json!(x));
                                }
                                if m.veil {
                                    o.insert("veil".into(), json!(true));
                                }
                                (k.to_string(), Value::Object(o))
                            })
                            .collect(),
                    )),
                    "DEX_PERSON_FOES" => Ok(Value::Object(
                        bodies::DEX_PERSON_FOES
                            .iter()
                            .map(|(k, p)| {
                                let o = match (p.race, p.sprite) {
                                    (Some(r), _) => json!({ "race": r }),
                                    (_, Some(s)) => json!({ "sprite": s }),
                                    _ => json!({}),
                                };
                                (k.to_string(), o)
                            })
                            .collect(),
                    )),
                    "spriteFlags" => Ok(json!(true)),
                    "dexSpriteEntries" => {
                        let e = sprite_entries.get_or_insert_with(art::dex_sprite_entries);
                        Ok(e.iter()
                            .map(|e| {
                                json!([
                                    e.archive,
                                    e.record,
                                    e.frame,
                                    e.map,
                                    e.file_name,
                                    matches!(e.source, art::Source::Derived(_)) as i64
                                ])
                            })
                            .collect())
                    }
                    "dexXmlScales" => Ok(art::dex_xml_scales()),
                    "TROLL_CORPSE" => {
                        let t = troll::troll_corpse();
                        Ok(json!({
                            "archive": t.archive, "record": t.record, "respawnTime": t.respawn_time,
                            "ash": { "archive": t.ash_archive, "record": t.ash_record, "centre": t.ash_centre },
                            "radius": troll::TROLL_TRIGGER_RADIUS,
                        }))
                    }
                    "trollCorpseEntity" => Ok(troll::troll_corpse_entity(a.first().filter(|v| !common::is_undef(v)))),
                    _ => return None,
                }
            }
        };
        Some(out)
    });
}

fn spell_ids(r: &install::DexRead) -> Vec<f64> {
    let mut v: Vec<f64> = r.enemies.enemies.iter().map(|(k, _)| *k).collect();
    v.extend(r.enemies.classic.iter().map(|(k, _)| *k));
    v.extend([0.0, 15.0, 146.0, 9999.0]);
    v
}
