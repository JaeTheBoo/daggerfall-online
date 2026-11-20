//! Holds `dfo_actors::combat` to the JS: replays every case `conformance/actors/combat.mjs` recorded (the stats
//! card's terms, the drop arc, the Diverse Weapons index, the swap pace, the Meaner Monsters edit, the RRI picks and
//! the combat voices), numbers bit for bit.

mod common;
use common::*;
use dfo_actors::combat::{blood, diverse, rri, stats, swap, voices};
use dfo_actors::enemy::meaner;

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}

/// The draws a case handed out, replayed in order.
fn tape(v: &Value) -> impl FnMut() -> f64 {
    let t: Vec<f64> = v.as_array().unwrap().iter().map(n).collect();
    let mut i = 0;
    move || {
        i += 1;
        t[i - 1]
    }
}

fn check_crit(what: &str, c: &stats::Crit, w: &Value) {
    check(what, c.chance, &w["chance"]);
    check(what, c.hit_bonus, &w["hitBonus"]);
    check(what, c.damage_mult, &w["damageMult"]);
    assert_eq!(c.raises_damage, w["kind"] == "damage", "{what} kind");
}

#[test]
fn combat_matches_js() {
    let cases = load("combat");
    let mut counts = std::collections::BTreeMap::new();
    for (ci, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *counts.entry(f).or_insert(0) += 1;
        let what = format!("#{ci} {f} {a}");
        match f {
            "crit" => {
                let got = stats::critical_model(n(&a[0]), n(&a[1]), a[2].as_bool().unwrap(), a[3].as_bool().unwrap());
                check_crit(&what, &got, r);
            }
            "refFoe" => {
                let def = stats::REFERENCE_FOES.iter().find(|d| d.id == a[1].as_str().unwrap()).unwrap();
                check(&what, stats::reference_foe_armor(def), &r["armor"]);
                check(&what, stats::skills_level(n(&a[0])), &r["skills"]);
            }
            "card" => {
                let (overhaul, dmg) = (a["overhaul"].as_bool().unwrap(), a["dmg"].as_bool().unwrap());
                let st = &a["stats"];
                let crit = stats::critical_model(n(&a["crit"]), n(&a["luck"]), overhaul, dmg);
                check_crit(&what, &crit, &r["crit"]);
                check(&what, stats::backstab_chance(n(&a["backstab"])), &r["backstab"]);
                let eff = stats::attribute_hit_effects(n(&st["agility"]), n(&st["speed"]), n(&st["luck"]), overhaul);
                for (g, w) in eff.iter().zip(r["effects"].as_array().unwrap()) {
                    assert_eq!(g, w.as_str().unwrap(), "{what} effect");
                }
                for swing in r["swings"].as_array().unwrap() {
                    for b in swing.as_array().unwrap() {
                        let def = &stats::REFERENCE_FOES[n(&b["fi"]) as usize];
                        let armour = [stats::reference_foe_armor(def); 7];
                        let t = &b["terms"];
                        let odds = stats::hit_odds(n(&t["base"]), n(&t["other"]), &armour, overhaul, &crit);
                        check(&what, odds.hit, &b["hit"]);
                        check(&what, odds.hit_plain, &b["hitPlain"]);
                        check(&what, odds.hit_crit, &b["hitCrit"]);
                        check(&what, odds.armour, &t["armour"]);
                        check(
                            &what,
                            stats::per_swing(&odds, crit.chance, n(&b["avg"]), n(&b["critAvg"])),
                            &b["perSwing"],
                        );
                    }
                }
            }
            "signed" => assert_eq!(stats::signed(n(&a[0])), r.as_str().unwrap(), "{what}"),
            "dropArc" => {
                let launch = if a["drip"].as_bool().unwrap() { blood::DRIP_LAUNCH } else { blood::DROP_LAUNCH };
                let (from, to, g) = (v3(&a["from"]), v3(&a["to"]), n(&a["g"]));
                let got = blood::drop_arc(from, to, &mut tape(&a["tape"]), g, launch);
                match got {
                    None => assert!(r["arc"].is_null(), "{what}: no arc"),
                    Some(arc) => {
                        check(&what, arc.vy, &r["arc"]["vy"]);
                        check(&what, arc.t, &r["arc"]["T"]);
                        for (t, w) in a["ts"].as_array().unwrap().iter().zip(r["at"].as_array().unwrap()) {
                            let p = blood::drop_at(from, to, arc, n(t), g);
                            for k in 0..3 {
                                check(&what, p[k], &w[k]);
                            }
                        }
                    }
                }
            }
            "dwStems" => {
                let want = r.as_array().unwrap();
                assert_eq!(diverse::STEMS.len(), want.len(), "stem count");
                for ((k, b), w) in diverse::STEMS.iter().zip(want) {
                    assert_eq!(*k, w[0].as_str().unwrap());
                    assert_eq!(*b as f64, n(&w[1]), "{k}");
                }
            }
            "dwCount" => assert_eq!(diverse::diverse_weapons_sprite_count() as f64, n(r)),
            "dwIcons" => {
                let got = diverse::diverse_weapons_icon_entries();
                let want = r.as_array().unwrap();
                assert_eq!(got.len(), want.len(), "icon count");
                for (g, w) in got.iter().zip(want) {
                    assert_eq!(g.archive as f64, n(&w["archive"]));
                    assert_eq!(g.record, n(&w["record"]));
                    assert_eq!(g.frame, n(&w["frame"]));
                    assert_eq!(g.dye.map(f64::from), w["dye"].as_f64());
                    assert_eq!(g.file_name, w["fileName"].as_str().unwrap());
                }
            }
            "dwHas" => {
                assert_eq!(diverse::has_diverse_weapons_sprite(a[0].as_str().unwrap()), r.as_bool().unwrap(), "{what}")
            }
            "swapPace" => check(&what, swap::swap_pace(a[0].as_bool().unwrap()), r),
            "meaner" => {
                let e =
                    if a[1].as_bool().unwrap() { meaner::pcaao_meaner_monsters_edit(n(&a[0]) as i64) } else { None };
                let e = e.copied().unwrap_or_default();
                for (g, k, base) in [
                    (e.level, "level", true),
                    (e.min_health, "minHealth", true),
                    (e.max_health, "maxHealth", true),
                    (e.armor_value, "armorValue", true),
                    (e.min_damage, "minDamage", true),
                    (e.max_damage, "maxDamage", true),
                    (e.min_damage_2, "minDamage2", false),
                    (e.max_damage_2, "maxDamage2", false),
                    (e.min_damage_3, "minDamage3", false),
                    (e.max_damage_3, "maxDamage3", false),
                ] {
                    // The fixture's base row holds -1 in its six fields and lacks the second and third damage pairs.
                    let want = r.get(k).map(n);
                    let got = g.map(f64::from).or(if base { Some(-1.0) } else { None });
                    assert_eq!(got, want, "{what} {k}");
                }
            }
            "meanerCount" => assert_eq!(meaner::PCAAO_MEANER_MONSTERS.len() as f64, n(r)),
            "rriArmor" => {
                let got = rri::get_armor_template_index(
                    a["slot"].as_str().unwrap(),
                    a["chain"].as_bool().unwrap(),
                    a["leather"].as_bool().unwrap(),
                    a["newArmor"].as_bool().unwrap(),
                    &mut tape(&a["tape"]),
                );
                assert_eq!(got as f64, n(r), "{what}");
            }
            "orcish" => {
                let mob = n(&a["mob"]) as i32;
                let on = rri::orcish_converts_now(a["team"] == "Orcs", &mut tape(&a["tape"]));
                let b = &a["before"];
                let conv =
                    |m: f64, orcish: i32| if on && rri::orcish_material(m as i32, mob) { orcish as f64 } else { m };
                check(&what, conv(n(&b["r"]), rri::WEAPON_ORCISH), &r["r"]);
                if !b["l"].is_null() {
                    check(&what, conv(n(&b["l"]), rri::WEAPON_ORCISH), &r["l"]);
                }
                for (m, w) in b["a"].as_array().unwrap().iter().zip(r["a"].as_array().unwrap()) {
                    check(&what, conv(n(m), rri::ARMOR_ORCISH), w);
                }
            }
            "voiceRace" => check(&what, voices::roll_voice_race(&mut tape(&a["tape"])), r),
            "voice" => {
                let (race, male) = (n(&a["race"]) as i32, a["gender"] == "male");
                let (heavy, attack) = (a["heavy"].as_bool().unwrap(), a["attack"].as_bool().unwrap());
                let got_a = voices::race_gender_attack_sound(race, male, &mut tape(&a["t1"]));
                assert_eq!(got_a as f64, n(&r["a"]), "{what} attack");
                let got_p = voices::race_gender_pain_sound(race, male, heavy, &mut tape(&a["t2"]));
                assert_eq!(got_p as f64, n(&r["p"]), "{what} pain");
                for (v, k, t) in [
                    (voices::combat_voice(race, male, attack, heavy, &mut tape(&a["t3"])), "cv", "t3"),
                    (voices::player_voice(race, male, attack, heavy, &mut tape(&a["t4"])), "pv", "t4"),
                ] {
                    assert_eq!(v.clip as f64, n(&r[k]["clip"]), "{what} {k} {t}");
                    check(&what, v.pitch_lift, &r[k]["pitchLift"]);
                }
            }
            "heavy" => assert_eq!(voices::is_heavy_damage(n(&a[0]), n(&a[1])), r.as_bool().unwrap(), "{what}"),
            _ => panic!("unknown case {f}"),
        }
    }
    eprintln!("combat cases: {counts:?}");
}
