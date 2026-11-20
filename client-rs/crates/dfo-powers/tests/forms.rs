//! The forms rules against conformance/powers/forms.mjs: each case's entity built from its spec, the rule run with
//! the recorded draws, and the answer and the entity's changes compared with the JS's.

mod common;

use std::cell::Cell;
use std::collections::VecDeque;

use common::{check, f, num};
use dfo_powers::forms::lycanthropy as l;
use dfo_powers::forms::scenes::{self as sc, BayRow, CryptWorld, Place, Roar};
use dfo_powers::forms::vampirism as v;
use dfo_powers::forms::{
    BookSpell, Curse, FormsEntity, Held, LycanthropyCurse, Made, Pending, VampirismCurse, CURE_ADVANCE_MINUTES,
};
use serde_json::{json, Map, Value};

/// The fixture's spell records: every index but the sevens', `!Spell n` (4 is `Levitate`).
fn record_name(id: i64) -> Option<String> {
    if !(0..100).contains(&id) || id % 7 == 0 {
        return None;
    }
    Some(if id == 4 { "Levitate".into() } else { format!("!Spell {id}") })
}

fn opt_f(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
fn truthy(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn entity(s: &Value) -> FormsEntity {
    let mut e = FormsEntity {
        health: f(&s["health"]),
        max_health: opt_f(&s["maxHealth"]),
        raw_max_health: opt_f(&s["rawMaxHealth"]),
        max_health_limiter: opt_f(&s["maxHealthLimiter"]),
        renown_hp: f(&s["renownHp"]),
        level: f(&s["level"]),
        hood_up: truthy(&s["hood"]),
        career_sun_damage: truthy(&s["careerSun"]),
        race: s["race"].as_str().map(String::from),
        race_id: opt_f(&s["raceId"]),
        female: s["gender"] == "female",
        realm_book: truthy(&s["realmBook"]),
        ..Default::default()
    };
    if let Some(rings) = s["rings"].as_array() {
        for (i, r) in rings.iter().enumerate() {
            e.rings[i] = r.as_array().map(|r| r.iter().map(|p| (f(&p[0]) as i64, f(&p[1]) as i64)).collect());
        }
    }
    if let Some(hands) = s["hands"].as_array() {
        for (i, h) in hands.iter().enumerate() {
            e.hands[i] = (!h.is_null()).then(|| Held { hand_wraps: truthy(&h["wraps"]) });
        }
    }
    for sp in s["spells"].as_array().into_iter().flatten() {
        e.spells.push(BookSpell {
            tag: sp["tag"].as_str().map(String::from),
            name: sp["name"].as_str().unwrap_or("").into(),
            index: sp["index"].as_i64(),
        });
    }
    let p = &s["pending"];
    if !p.is_null() {
        e.pending = Some(Pending { lycanthropy: f(&p["lycanthropy"]) as i64, clan: f(&p["clan"]) as i64 });
    }
    let c = &s["curse"];
    e.curse = match c["racial"].as_str() {
        Some("lycanthropy") => Some(Curse::Lycanthropy(LycanthropyCurse {
            infection_type: f(&c["infectionType"]) as i64,
            is_transformed: truthy(&c["isTransformed"]),
            last_killed_innocent: f(&c["lastKilledInnocent"]),
            last_cast_morph_self: f(&c["lastCastMorphSelf"]),
            last_morph_heal: opt_f(&c["lastMorphHeal"]),
            wearing_hircine_ring: truthy(&c["wearingHircineRing"]),
            urge_to_kill_rising: truthy(&c["urgeToKillRising"]),
            last_urge_notify: f(&c["lastUrgeNotify"]),
            race_name_override: c["raceNameOverride"].as_str().map(String::from),
            move_sound_timer: opt_f(&c["moveSoundTimer"]),
            ..Default::default()
        })),
        Some("vampirism") => Some(Curse::Vampirism(VampirismCurse {
            clan: f(&c["clan"]) as i64,
            last_time_fed: f(&c["lastTimeFed"]),
            has_started_initial_vampire_quest: truthy(&c["hasStartedInitialVampireQuest"]),
            ..Default::default()
        })),
        _ => None,
    };
    e
}

fn mods<K: ToString>(m: &[(K, f64)]) -> Value {
    Value::Object(m.iter().map(|(k, v)| (k.to_string(), num(*v))).collect())
}
fn opt_num(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

fn snap(e: &FormsEntity) -> Value {
    let curse = match &e.curse {
        Some(Curse::Lycanthropy(c)) => json!({
            "racial": "lycanthropy", "infectionType": c.infection_type, "isTransformed": c.is_transformed,
            "lastKilledInnocent": num(c.last_killed_innocent), "lastCastMorphSelf": num(c.last_cast_morph_self),
            "lastMorphHeal": opt_num(c.last_morph_heal), "wearingHircineRing": c.wearing_hircine_ring,
            "urgeToKillRising": c.urge_to_kill_rising, "lastUrgeNotify": num(c.last_urge_notify),
            "raceNameOverride": c.race_name_override, "statMods": mods(&c.stat_mods), "skillMods": mods(&c.skill_mods),
            "moveSoundTimer": opt_num(c.move_sound_timer),
        }),
        Some(Curse::Vampirism(c)) => json!({
            "racial": "vampirism", "clan": c.clan, "lastTimeFed": num(c.last_time_fed),
            "hasStartedInitialVampireQuest": c.has_started_initial_vampire_quest,
            "statMods": mods(&c.stat_mods), "skillMods": mods(&c.skill_mods), "satiated": c.satiated,
        }),
        None => Value::Null,
    };
    json!({
        "curse": curse,
        "marker": e.curse.is_some(),
        "pending": e.pending.is_some(),
        "health": num(e.health),
        "maxHealthLimiter": opt_num(e.max_health_limiter),
        "minMetalToHit": e.min_metal_to_hit,
        "isInBeastForm": e.is_in_beast_form,
        "previousVampireClan": e.previous_vampire_clan,
        "hands": [e.hands[0].is_some(), e.hands[1].is_some()],
        "spells": e.spells.iter().map(|s| json!({"tag": s.tag, "name": s.name, "index": s.index})).collect::<Vec<_>>(),
    })
}

/// The snapshot's fields the rule changed (the fixture's `changed`).
fn changed(before: &Value, after: &Value) -> Value {
    let mut out = Map::new();
    for (k, a) in after.as_object().unwrap() {
        if !common::same(&before[k], a) {
            out.insert(k.clone(), a.clone());
        }
    }
    Value::Object(out)
}

fn travel(b: Option<v::TravelBlock>) -> Value {
    b.map_or(Value::Null, |b| json!({"text": b.text, "hint": b.hint}))
}
fn race(t: Option<&dfo_sheet::races::RaceTemplate>) -> Value {
    t.map_or(Value::Null, |t| {
        json!({"key": t.key, "name": t.name, "immunityFlags": t.immunity_flags, "specialAbilities": t.special_abilities,
               "resistanceFlags": t.resistance_flags})
    })
}
fn live_race(t: Option<v::LiveRace>) -> Value {
    t.map_or(Value::Null, |t| {
        json!({"key": t.key, "name": t.name, "immunityFlags": t.immunity_flags, "specialAbilities": t.special_abilities,
               "resistanceFlags": t.resistance_flags})
    })
}
/// The struck one's `health ?? hp ?? 0`, `None` for no target.
fn target_health(t: &Value) -> Option<f64> {
    if t.is_null() {
        return None;
    }
    Some(opt_f(&t["health"]).or(opt_f(&t["hp"])).unwrap_or(0.0))
}
fn mobile(v: &Value) -> Option<i64> {
    v.as_f64().map(|m| m as i64)
}

/// One entity rule, as the fixture's `run` reports it.
fn run_rule(name: &str, a: &[Value]) -> Value {
    let (spec, o) = (&a[0], &a[1]);
    let mut draws: VecDeque<f64> = a[2].as_array().unwrap().iter().map(f).collect();
    let short = Cell::new(false);
    let mut rolls = || {
        draws.pop_front().unwrap_or_else(|| {
            short.set(true);
            0.5
        })
    };
    let mut e = entity(spec);
    let before = snap(&e);
    let mut said: Vec<&str> = Vec::new();
    let mut heads = 0;
    let mut advanced: Vec<f64> = Vec::new();
    let mut asked = 0;
    let now = f(&o["now"]);
    let classic = truthy(&o["classic"]);
    // the host's half of a new curse: fillVitalSigns' health, and the realm asked
    let made = |e: &mut FormsEntity, m: Option<Made>, asked: &mut usize| {
        if let Some(m) = m {
            if m.cure_old_life {
                e.health = e.max_health.unwrap_or(e.health);
            }
            *asked += usize::from(m.asked_realm);
        }
        Value::Bool(m.is_some())
    };
    let ret = match name {
        "createLycanthropyCurse" => {
            let m = l::create_lycanthropy_curse(
                &mut e,
                f(&o["type"]) as i64,
                now,
                truthy(&o["restore"]),
                &mut rolls,
                &record_name,
            );
            made(&mut e, m, &mut asked)
        }
        "createVampirismCurse" => {
            let m = v::create_vampirism_curse(&mut e, f(&o["clan"]) as i64, now, truthy(&o["restore"]), &record_name);
            made(&mut e, m, &mut asked)
        }
        "consumeRacialOverridePending" => {
            let m = l::consume_racial_override_pending(&mut e, now, &mut rolls, &record_name);
            made(&mut e, m, &mut asked)
        }
        "consumeVampirismPending" => {
            let m = v::consume_vampirism_pending(&mut e, now, &record_name);
            made(&mut e, m, &mut asked)
        }
        "deployPending" => {
            let m = sc::deploy_pending(&mut e, now, &mut rolls, &record_name);
            made(&mut e, m, &mut asked);
            Value::Null
        }
        "lycanthropyMagicRound" => {
            let s = l::lycanthropy_magic_round(
                &mut e,
                now,
                f(&o["clock"]),
                f(&o["sky"]),
                truthy(&o["moonNight"]),
                &mut rolls,
            );
            said = s.said;
            heads += usize::from(s.refresh_head);
            Value::Null
        }
        "morphSelf" => match l::morph_self(&mut e, truthy(&o["force"]), now, &mut rolls) {
            l::Morph::Changed { .. } => {
                heads += 1;
                json!({"ok": true})
            }
            l::Morph::NotLycanthrope => json!({"ok": false, "refused": "not a lycanthrope"}),
            l::Morph::OncePerDay => {
                said.push(l::ONCE_PER_DAY);
                json!({"ok": false, "refused": l::ONCE_PER_DAY})
            }
        },
        "updateSatiation" => {
            l::update_satiation(&mut e, now);
            Value::Null
        }
        "killedInnocent" => {
            json!(l::killed_innocent(target_health(&o["target"]), truthy(&o["isCivilian"]), mobile(&o["mobileType"])))
        }
        "onLycanthropeHit" => {
            l::on_lycanthrope_hit(
                &mut e,
                target_health(&o["target"]),
                now,
                truthy(&o["isCivilian"]),
                mobile(&o["mobileType"]),
            );
            Value::Null
        }
        "currentMaxHealth" => num(l::current_max_health(&e)),
        "morphHeals" => e.lycanthropy().map_or(Value::Null, |c| json!(l::morph_heals(c, now))),
        "isWearingHircineRing" => json!(l::is_wearing_hircine_ring(&e)),
        "isTransformedLycanthrope" => json!(l::is_transformed_lycanthrope(&e)),
        "racialSuppressInventory" => l::racial_suppress_inventory(&e).map_or(Value::Null, |t| json!({"text": t})),
        "racialSuppressTalk" => l::racial_suppress_talk(&e).map_or(Value::Null, |t| json!({"text": t})),
        "racialSuppressCrime" => json!(l::racial_suppress_crime(&e)),
        "racialSuppressPopulationSpawns" => json!(l::racial_suppress_population_spawns(&e)),
        "frightenRoar" => json!(l::frighten_roar(&e)),
        "lycanthropeAttackVoice" => json!(l::lycanthrope_attack_voice(&e, &mut rolls)),
        "lycanthropeMoveSound" => json!(l::lycanthrope_move_sound(&mut e, f(&o["dt"]), &mut rolls)),
        "racialFpsWeapon" => json!(l::racial_fps_weapon(&e)),
        "cureLycanthropy" => {
            let c = l::cure_lycanthropy(&mut e, now);
            if let Some(c) = c {
                advanced.push(CURE_ADVANCE_MINUTES);
                heads += usize::from(c.refresh_head);
                asked += usize::from(c.asked_realm);
            }
            json!(c.is_some())
        }
        "vampirismMagicRound" => {
            let sheltered = truthy(&o["inside"]) || truthy(&o["prison"]);
            v::vampirism_magic_round(&mut e, now, f(&o["sky"]), sheltered);
            Value::Null
        }
        "isVampireSatiated" => json!(v::is_vampire_satiated(&e, now)),
        "onVampireHit" => {
            v::on_vampire_hit(&mut e, now);
            Value::Null
        }
        "racialRestBlock" => v::racial_rest_block(&e, now).map_or(Value::Null, |t| json!({"textId": t})),
        "vampireAttackVoice" => json!(v::vampire_attack_voice(&e, &mut rolls)),
        "racialOverrideHeadArt" => {
            v::racial_override_head_art(&e).map_or(Value::Null, |(file, r)| json!({"file": file, "record": num(r)}))
        }
        "racialPaperDollBackground" => json!(v::racial_paper_doll_background(&e)),
        "racialSuppressPaperDollBodyAndItems" => json!(v::racial_suppress_paper_doll_body_and_items(&e)),
        "birthRaceTemplate" => race(v::birth_race_template(&e)),
        "liveRaceTemplate" => live_race(v::live_race_template(&e)),
        "liveRaceName" => json!(v::live_race_name(&e)),
        "racialSunAverse" => json!(v::racial_sun_averse(&e)),
        "careerSunAverse" => json!(v::career_sun_averse(&e)),
        "racialFastTravelBlock" => travel(v::racial_fast_travel_block(&e, now, !classic)),
        "careerFastTravelBlock" => travel(v::career_fast_travel_block(&e, now, !classic)),
        "cureVampirism" => {
            let c = v::cure_vampirism(&mut e);
            if let Some(c) = c {
                advanced.push(CURE_ADVANCE_MINUTES);
                asked += usize::from(c.asked_realm);
            }
            json!(c.is_some())
        }
        "playerWeaponHitEntity" => {
            let t = &o["target"];
            let mt = mobile(&o["mobileType"]).or(mobile(&t["mobileType"]));
            sc::player_weapon_hit_entity(&mut e, target_health(t), now, truthy(&o["isCivilian"]), mt);
            Value::Null
        }
        "playerWeaponKillReported" => {
            sc::player_weapon_kill_reported(&mut e, now, truthy(&o["isCivilian"]), mobile(&o["mobileType"]));
            Value::Null
        }
        "suppressOptionalCombatVoices" => json!(sc::suppress_optional_combat_voices(&e)),
        "agelessCurse" => json!(sc::ageless_curse(&e)),
        "beastPose" => json!(sc::beast_pose(&e)),
        "sunAverseArrival" => json!(sc::sun_averse_arrival(&e)),
        "fastTravelDoor" => travel(sc::fast_travel_door(&e, now, !classic)),
        "townWatchEnabled" => json!(sc::town_watch_enabled(&e, truthy(&o["prefOn"]), truthy(&o["raidDefending"]))),
        "raidDefendersAllowed" => json!(sc::raid_defenders_allowed(&e, truthy(&o["crime"]))),
        "watchWalksAway" => json!(sc::watch_walks_away(&e, truthy(&o["crime"]), truthy(&o["arrested"]))),
        "standingLookBlocked" => json!(sc::standing_look_blocked(&e)),
        "haltBox" => json!(sc::halt_box(&e)),
        "fatalBlowSurrenders" => json!(sc::fatal_blow_surrenders(&e, f(&o["dmg"]))),
        "maySurrenderToChallenge" => json!(sc::may_surrender_to_challenge(&e, truthy(&o["inCourt"]))),
        "roarAtTheWatch" => {
            let r = sc::roar_at_the_watch(&e, opt_f(&o["guardLevel"]), &mut rolls);
            let (outcome, clip, chance) = match r {
                Roar::Fight => ("fight", None, None),
                Roar::Fled { clip, chance } => ("fled", clip, Some(chance)),
                Roar::Stood { clip, chance } => ("stood", clip, Some(chance)),
            };
            json!({"outcome": outcome, "roar": clip, "chance": opt_num(chance), "text": r.text()})
        }
        other => panic!("no rule {other}"),
    };
    let mut out = json!({
        "ret": ret, "entity": changed(&before, &snap(&e)), "said": said, "heads": heads,
        "advanced": advanced.iter().map(|m| num(*m)).collect::<Vec<_>>(), "asked": asked,
    });
    if short.get() || !draws.is_empty() {
        out["draws"] = json!("the draws differ");
    }
    out
}

struct World<'a> {
    at: (i64, i64),
    theatre: i64,
    regions: &'a [Value],
    places: Option<&'a [Value]>,
}
impl CryptWorld for World<'_> {
    fn theatre_at(&self, px: i64, py: i64) -> i64 {
        assert_eq!((px, py), self.at, "only the start's theatre is read");
        self.theatre
    }
    fn region_count(&self) -> i64 {
        self.regions.len() as i64
    }
    fn region_rows(&self, region: i64) -> Vec<BayRow> {
        let Some(r) = usize::try_from(region).ok().and_then(|r| self.regions.get(r)) else { return Vec::new() };
        r["mapTable"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| BayRow {
                dungeon_type: f(&row["dungeonType"]) as i64,
                longitude: f(&row["longitude"]),
                latitude: f(&row["latitude"]),
            })
            .collect()
    }
    fn has_places(&self) -> bool {
        self.places.is_some()
    }
    fn places_in_area(&self, area: i64) -> Vec<Place> {
        let Some(entry) = self.places.unwrap_or(&[]).iter().find(|e| e[0].as_i64() == Some(area)) else {
            return Vec::new();
        };
        entry[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| Place {
                px: f(&p["px"]) as i64,
                py: f(&p["py"]) as i64,
                map_id: f(&p["mapId"]),
                has_dungeon: truthy(&p["hasDungeon"]),
                dungeon_type: f(&p["dungeonType"]) as i64,
            })
            .collect()
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "frightenChance" => {
            let p = if a[0].is_null() { f64::NAN } else { f(&a[0]) };
            num(l::frighten_chance(p, opt_f(&a[1])))
        }
        "vampireStatMod" => num(v::vampire_stat_mod(f(&a[0]), truthy(&a[1]), truthy(&a[2]))),
        "vampireSpellIds" => json!(v::vampire_spell_ids(a[0].as_i64().unwrap_or(-1))),
        "bookSpellName" => json!(dfo_powers::forms::book_spell_name(a[0].as_str().unwrap())),
        "constants" => json!({
            "NEED_TO_KILL_PERIOD": l::NEED_TO_KILL_PERIOD,
            "NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE": l::NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE,
            "LYCANTHROPY_SPELL_ID": l::LYCANTHROPY_SPELL_ID, "HIRCINE_RING_SUBTYPE": l::HIRCINE_RING_SUBTYPE,
            "RAD": l::SPECIAL_ARTIFACT_EFFECT, "YOU_DREAM_OF_THE_MOON": l::YOU_DREAM_OF_THE_MOON,
            "YOU_NEED_TO_HUNT": l::YOU_NEED_TO_HUNT, "ONCE_PER_DAY": l::ONCE_PER_DAY,
            "SUNLIGHT_TRAVEL_TEXT": v::SUNLIGHT_TRAVEL_TEXT, "NOT_SATED_TEXT_ID": v::NOT_SATED_TEXT_ID,
            "Wereboar": dfo_powers::forms::WEREBOAR, "BEAST_HALT_LINES": sc::BEAST_HALT_LINES,
            "BEAST_FRIGHTENED_TEXT": sc::BEAST_FRIGHTENED_TEXT, "BEAST_STOOD_TEXT": sc::BEAST_STOOD_TEXT,
        }),
        "vampireCryptPixel" => {
            let at = (f(&a[0]["x"]) as i64, f(&a[0]["y"]) as i64);
            let world = World {
                at,
                theatre: f(&a[2]) as i64,
                regions: a[3].as_array().unwrap(),
                places: a[4].as_array().map(Vec::as_slice),
            };
            let mut draws: VecDeque<f64> = a[5].as_array().unwrap().iter().map(f).collect();
            let got = sc::vampire_crypt_pixel(at.0, at.1, f(&a[1]) as i64, &world, &mut || {
                draws.pop_front().expect("a draw the JS did not take")
            });
            assert!(draws.is_empty(), "the JS took more draws");
            got.map_or(Value::Null, |(x, y)| json!({"x": num(x), "y": num(y)}))
        }
        _ => run_rule(name, a),
    }
}

#[test]
fn forms_match_the_js() {
    check("forms.json", 4000, run);
}

#[test]
fn crypt_past_the_bay_finds_the_provinces_own() {
    struct Far;
    impl CryptWorld for Far {
        fn theatre_at(&self, _: i64, _: i64) -> i64 {
            3
        }
        fn region_count(&self) -> i64 {
            0
        }
        fn region_rows(&self, _: i64) -> Vec<BayRow> {
            Vec::new()
        }
        fn has_places(&self) -> bool {
            true
        }
        fn places_in_area(&self, _: i64) -> Vec<Place> {
            vec![Place { px: -1500, py: 2000, map_id: 7.0, has_dungeon: true, dungeon_type: sc::CEMETERY }]
        }
    }
    assert_eq!(sc::vampire_crypt_pixel(-1490, 2010, 70, &Far, &mut || 0.3), Some((-1500.0, 2000.0)));
}
