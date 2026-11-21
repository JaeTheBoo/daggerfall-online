//! Roleplay & Realism and its Items mod held to the JS (`conformance/realm/realism.mjs`).
mod common;

use common::{f, n, Xs128};
use dfo_realm::realism::riding::{self, Contact, Rider, RidingContacts, RidingEvent, Walker};
use dfo_realm::realism::rri_kits::{self, KitCareer, KitOrder, ShelfItem};
use dfo_realm::realism::rri_spells::{self, SpellPick};
use dfo_realm::realism::{install, quest_line as ql, rr, rri, variants as va, ModSwitches};
use serde_json::{json, Map, Value};

fn sw(v: &Value) -> ModSwitches {
    ModSwitches { values: v.as_object().cloned().unwrap_or_default() }
}

fn b(v: &Value) -> bool {
    v == &json!(true)
}

/// A fixture value that may be null or undefined.
fn opt(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !x.is_null() && !common::is_undef(x))
}

fn on(v: Option<&Value>) -> Option<f64> {
    opt(v).map(f)
}

fn nul(x: Option<f64>) -> Value {
    x.map_or(Value::Null, n)
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    let a = opt(Some(v))?.as_array()?;
    Some([f(a.first()?), f(a.get(1)?), f(a.get(2)?)])
}

fn j3(a: [f64; 3]) -> Value {
    json!([n(a[0]), n(a[1]), n(a[2])])
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().into_iter().flatten().map(f).collect()
}

fn cond_items(v: &Value) -> Vec<rri::CondItem> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|it| rri::CondItem {
            group: it["group"].as_str().unwrap_or("").into(),
            artifact: b(&it["artifact"]),
            max_condition: on(it.get("maxCondition")),
            current_condition: None,
            found_condition: None,
        })
        .collect()
}

fn cond_out(items: &[rri::CondItem]) -> Value {
    Value::Array(items.iter().map(|i| json!([nul(i.current_condition), nul(i.found_condition)])).collect())
}

fn career(v: &Value) -> KitCareer {
    KitCareer {
        luck: on(v.get("luck")),
        forbidden_materials: f(&v["forbiddenMaterialsFlags"]),
        weapon_armor_shields: f(&v["weaponArmorShieldsBitfield"]),
        primary_skills: nums(&v["primarySkills"]),
        major_skills: nums(&v["majorSkills"]),
    }
}

fn kit_out(orders: &[KitOrder]) -> Value {
    let mut gold = 0.0;
    let mut items = Vec::new();
    let stack = |s: Option<f64>| s.filter(|s| *s > 1.0).map_or(Value::Null, n);
    for o in orders {
        items.push(match o {
            KitOrder::Weapon { template, material, stack: s, .. } => json!(["Weapons", template, material, stack(*s)]),
            KitOrder::Armor { template, material } => json!(["Armor", template, material, null]),
            KitOrder::Clothing { female, template, .. } => {
                json!([if *female { "WomensClothing" } else { "MensClothing" }, template, null, null])
            }
            KitOrder::Item { group, template, stack: s } => json!([group, template, null, stack(*s)]),
            KitOrder::RandomPotion => json!(["UselessItems1", null, null, null]),
            KitOrder::RandomOf(g) => json!([g, null, null, null]),
            KitOrder::RandomBook => json!(["Books", null, null, null]),
            KitOrder::Gold(x) => {
                gold += x;
                continue;
            }
        });
    }
    json!({ "items": items, "gold": n(gold) })
}

fn spell_out(p: &[SpellPick]) -> Value {
    Value::Array(
        p.iter()
            .map(|s| match s {
                SpellPick::Rri(k) => json!(k),
                SpellPick::Classic(i) => json!(i),
            })
            .collect(),
    )
}

fn underworld_out(u: &rr::Underworld, level: f64) -> Value {
    let squad: Vec<Value> = u
        .squad(level)
        .iter()
        .map(|s| {
            json!({ "mobileType": s.mobile_type, "count": n(s.count), "minDistance": n(s.min_distance), "maxDistance": n(s.max_distance) })
        })
        .collect();
    json!({ "floor": n(u.join_reputation_floor), "squad": squad })
}

fn object(pairs: &[(&str, &str)]) -> Value {
    Value::Object(pairs.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect())
}

fn quest_tables() -> Value {
    let custom: Vec<Value> = ql::RR_CUSTOM_FACTIONS
        .iter()
        .map(|c| {
            json!({ "id": c.id, "parent": c.parent, "type": c.kind, "name": c.name, "summon": c.summon, "region": c.region,
                "power": c.power, "face": c.face, "race": c.race, "flat1": c.flat1, "sgroup": c.sgroup, "ggroup": c.ggroup,
                "children": c.children })
        })
        .collect();
    json!({ "text": object(ql::RR_TEXT), "places": ql::RR_PLACES_TABLE, "factions": ql::RR_FACTIONS_TABLE,
        "list": ql::RR_QUEST_LIST, "custom": custom })
}

fn loot_tables() -> Value {
    let mut m = Map::new();
    for (k, row) in rri::RRI_LOOT_MATRICES {
        m.insert((*k).into(), matrix(row));
    }
    let keys: Map<String, Value> = rri::RRI_MOB_LOOT_KEYS.iter().map(|(id, k)| (id.to_string(), json!(k))).collect();
    json!({ "matrices": m, "keys": keys })
}

fn matrix(row: &rri::LootMatrix) -> Value {
    Value::Object(rri::LOOT_COLUMNS.iter().zip(row).map(|(c, v)| ((*c).to_string(), n(*v))).collect())
}

/// The riding scenario: the same frames through the Rust contacts, events as the fixture logs them.
fn riding_case(a: &[Value]) -> Option<Value> {
    let trample = b(&a[0]);
    let r = &a[1];
    let mut rider = Rider {
        fatigue: f(&r["fatigue"]),
        h2h_min: f(&r["h2hMin"]),
        h2h_max: f(&r["h2hMax"]),
        agility: f(&r["agility"]),
        willpower: f(&r["willpower"]),
    };
    let mut walkers: Vec<Walker> = a[2]
        .as_array()?
        .iter()
        .map(|w| Walker {
            pos: v3(&w["pos"]),
            trampled: false,
            guard: b(&w["guard"]),
            female: b(&w["female"]),
            facing_yaw: on(w.get("facingYaw")),
        })
        .collect();
    // the JS sweeps the foes, then the guards
    let all: Vec<(usize, Contact)> = a[3]
        .as_array()?
        .iter()
        .enumerate()
        .map(|(i, c)| {
            (
                i,
                Contact {
                    feet: v3(&c["feet"]),
                    dead: b(&c["dead"]),
                    puppet: b(&c["puppet"]),
                    charged: b(&c["charged"]),
                    guard: b(&c["guard"]),
                },
            )
        })
        .collect();
    let (mut order, guards): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, c)| !c.guard);
    order.extend(guards);
    let ids: Vec<usize> = order.iter().map(|(i, _)| *i).collect();
    let mut foes: Vec<Contact> = order.into_iter().map(|(_, c)| c).collect();
    let mut rng = Xs128::new(f(&a[5]) as i32);
    let mut rolls = || rng.next();
    let mut rc = RidingContacts::default();
    let mut out = Vec::new();
    for fr in a[4].as_array()? {
        let ev = rc.contacts(
            v3(&fr["feet"]),
            f(&fr["yaw"]),
            trample,
            &mut walkers,
            &mut foes,
            &mut rider,
            riding::RIDING_VOLUME_SCALE,
            &mut rolls,
        );
        let log: Vec<Value> = ev
            .iter()
            .map(|e| match e {
                RidingEvent::Blood { pos, forward } => json!(["blood", j3(*pos), j3(*forward)]),
                RidingEvent::Clip { clip, volume } => json!(["clip", clip, n(*volume)]),
                RidingEvent::SpawnGuards => json!(["spawnGuards"]),
                RidingEvent::SpawnCityGuard { walker, pos, yaw, feet } => {
                    json!(["spawnCityGuard", walker, j3(*pos), n(*yaw), j3(*feet)])
                }
                RidingEvent::Crime(c) => json!(["crime", c]),
                RidingEvent::Retire(i) => json!(["retire", i]),
                RidingEvent::Charge { foe, direction, damage, guard, fatigue } => {
                    json!(["charge", ids[*foe], j3(*direction), n(*damage), guard, n(*fatigue)])
                }
            })
            .collect();
        out.push(Value::Array(log));
    }
    Some(Value::Array(out))
}

#[test]
fn realism_matches_js() {
    common::run("realism", |func, a| {
        let num = |i: usize| f(&a[i]);
        let out = match func {
            "hitChance" => n(rr::rr_adjust_weapon_hit_chance_mod(num(0), num(1), on(a.get(2)))),
            "attackDamage" => n(rr::rr_adjust_weapon_attack_damage(num(0), num(1), on(a.get(2)))),
            "parkour" => json!(rr::rr_parkour_refusal(b(&a[0]), b(&a[1]))),
            "climb" => {
                let o = &a[1];
                let c = rr::Climber {
                    climbing: f(&o["climbing"]),
                    luck: f(&o["luck"]),
                    khajiit: b(&o["khajiit"]),
                    enhanced: b(&o["enhanced"]),
                    weapon_drawn: b(&o["weaponDrawn"]),
                    weapon_melee: b(&o["weaponMelee"]),
                };
                let (chance, said) = rr::rr_climbing_chance(num(0), &c);
                json!([n(chance), said])
            }
            "toHit" => n(rr::rr_weapon_to_hit(on(a.first()))),
            "condDamage" => {
                let r = rr::rr_condition_damage_through_physical_hit(a[0].as_str(), num(1));
                json!([r.is_some(), nul(r)])
            }
            "dmgMod" => n(rr::rr_damage_modifier_classic(num(0))),
            "loan" => {
                let s = sw(&a[0]);
                json!([n(rr::rr_loan_max_per_level(&s)), nul(rr::rr_max_bank_loan(&s, num(1)))])
            }
            "ship" => json!(rr::rr_ship_available(&sw(&a[0]), b(&a[1]), b(&a[2]), a[3].as_bool(), b(&a[4]))),
            "douse" => json!(rr::rr_douse_on_dungeon_exit(&sw(&a[0]), b(&a[1]), b(&a[2]))),
            "underworld" => json!(rr::rr_underworld_rule(&sw(&a[0]), a[1].as_str()?).map(|u| u.expulsion)),
            "switches" => {
                let s = sw(&a[0]);
                json!([
                    rr::bed_sleeping_on(&s),
                    riding::rr_riding_on(&s),
                    riding::rr_riding_setting(&s, "TrampleCivilians"),
                    rr::rr_refined_training_on(&s)
                ])
            }
            "enc" => rr::rr_encumbrance_effect(num(0), num(1), num(2), num(3), num(4)).map_or(Value::Null, |e| {
                json!({ "encPc": n(e.enc_pc), "encOver": n(e.enc_over), "speedEffect": n(e.speed_effect), "fatigueEffect": n(e.fatigue_effect) })
            }),
            "rrBandage" => n(rr::rr_bandage_heal(num(0), num(1))),
            "potionRecipes" => rr::rr_potion_recipes(),
            "appearanceTable" => Value::Object(rr::rr_enemy_appearance().into_iter().map(|(k, v)| (k.to_string(), v)).collect()),
            "appearanceRow" => {
                let row = a[1].as_object()?;
                Value::Object(rr::rr_appearance_row(num(0), row).unwrap_or_else(|| row.clone()))
            }
            "squad" => {
                let u = if a[0] == "ThievesGuild" { rr::THIEVES_GUILD } else { rr::DARK_BROTHERHOOD };
                underworld_out(&u, num(1))
            }
            "bed" => json!(rr::is_bed_model(num(0))),
            "canRun" => json!(riding::rr_can_run_riding(a[0].as_str()?, b(&a[1]), b(&a[2]), b(&a[3]))),
            "inputLimits" => {
                let l = riding::rr_riding_input_limits(b(&a[0]), a[1].as_str()?);
                json!({ "negVertical": n(l[0]), "negHorizontal": n(l[1]), "posHorizontal": n(l[2]) })
            }
            "neck" => {
                let l = riding::rr_riding_neck_band(num(0));
                json!({ "u0": n(l[0]), "u1": n(l[1]), "v0": n(l[2]), "v1": n(l[3]), "widthTrim": n(l[4]) })
            }
            "chargeDamage" => n(riding::rr_charge_damage(num(0), num(1), num(2), num(3), num(4))),
            "trample" => {
                let o = riding::rr_trample_outcome(b(&a[0]), b(&a[1]));
                json!({ "chargeGuard": o.charge_guard, "spawnGuards": o.spawn_guards, "blood": o.blood, "clip": o.clip,
                    "crime": o.crime, "remove": o.remove })
            }
            "trainingCost" => n(rr::rr_training_cost(num(0), num(1), num(2), b(&a[3]))),
            "intensiveCost" => n(rr::rr_intensive_cost(num(0), num(1))),
            "intensiveOffered" => json!(rr::rr_intensive_offered(b(&a[0]), num(1), num(2))),
            "trainingLines" => object(rr::RR_TRAINING_LINES),
            "riding" => riding_case(a)?,
            "fort" => json!(ql::rr_fort_proximity_lines(num(0), num(1))),
            "armKey" => json!(ql::rr_master_arm_building_key(num(0))),
            "armKeyIn" => json!(ql::rr_master_arm_building_key_in(opt(a.first()))),
            "discovery" => ql::rr_master_armorer_discovery(opt(a.first()), b(&a[1]))
                .map_or(Value::Null, |(k, name)| json!({ "buildingKey": k, "name": name })),
            "armorMaterials" => Value::Array(ql::rr_custom_armor_materials(num(0)).into_iter().map(n).collect()),
            "armorVariants" => ql::rr_custom_armor_variants(num(0), num(1)).map_or(Value::Null, |(l, h)| json!([n(l), n(h)])),
            "armorStock" => {
                let at: Vec<(f64, f64)> = a[1].as_array()?.iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
                let s = ql::rr_custom_armor_stock(num(0), &at, &nums(&a[2]));
                Value::Array(s.iter().map(|o| json!([n(o.template_index), n(o.material), common::on(o.variant)])).collect())
            }
            "questTables" => quest_tables(),
            "record182" => json!(va::rr_record_182_0(num(0))),
            "buildingKinds" => json!([va::rr_shop_tavern_record(182.0, 0.0, num(0), 10.0) > -1, va::is_residence(num(0))]),
            "shopTavern" => json!(va::rr_shop_tavern_record(num(0), num(1), num(2), num(3))),
            "residentGender" => json!(va::rr_resident_gender(num(0), num(1))),
            "residentVariant" => va::rr_resident_variant(num(0), num(1), num(2), num(3), a[4].as_str()?).map_or(Value::Null, |v| {
                json!({ "textureArchive": v.texture_archive, "textureRecord": v.texture_record, "faceIndex": n(v.face_index), "gender": v.gender })
            }),
            "variantPerson" => {
                let p = &a[1];
                let pn = va::InteriorPerson {
                    texture_archive: f(&p["textureArchive"]),
                    texture_record: f(&p["textureRecord"]),
                    faction_id: f(&p["factionID"]),
                };
                let v = va::rr_variant_person(&sw(&a[0]), &pn, num(2), num(3), num(4), on(a.get(5)), b(&a[6]));
                let pick = v.map_or(Value::Null, |v| json!({ "textureArchive": v.texture_archive, "textureRecord": v.texture_record }));
                json!([pick, nul(v.and_then(|v| v.face_override))])
            }
            "lootTables" => loot_tables(),
            "lootMatrix" => rri::rri_loot_matrix(&sw(&a[0]), a[1].as_str()?).map_or(Value::Null, matrix),
            "lootKey" => json!(rri::rri_enemy_loot_table_key(&sw(&a[0]), num(1), a[2].as_str()?)),
            "rriOn" => {
                let s = sw(&a[0]);
                json!([rri::condition_based_prices_on(&s), rri::store_quality_on(&s), rri::alchemist_potions_on(&s), rri::loot_rebalance_on(&s)])
            }
            "bandageHeal" => n(rri::bandage_heal(num(0), num(1))),
            "shelfStack" => {
                let mut g = Xs128::new(num(1) as i32);
                n(rri::shelf_bandage_stack(num(0), &mut || g.next()))
            }
            "condLoot" => {
                let mut items = cond_items(&a[0]);
                let mut g = Xs128::new(num(1) as i32);
                rri::random_condition_loot_items(&mut items, &mut || g.next());
                cond_out(&items)
            }
            "storeCond" => {
                let mut items = cond_items(&a[0]);
                let mut g = Xs128::new(num(2) as i32);
                rri::store_quality_item_condition(&mut items, num(1), &mut || g.next());
                cond_out(&items)
            }
            "condCost" => n(rri::condition_cost_base(num(0), num(1))),
            "repairCost" => n(rri::condition_repair_cost_base(num(0), num(1), num(2), b(&a[3]))),
            "storeLow" => nul(rri::store_quality_low(num(0))),
            "potionCount" => {
                let mut g = Xs128::new(num(1) as i32);
                n(rri::alchemist_potion_count(num(0), &mut || g.next()))
            }
            "spell" => rri_spells::rri_spell(a[0].as_str()?).unwrap_or(Value::Null),
            "spellbook" => {
                let have: Vec<i64> = nums(&a[2]).into_iter().map(|x| x as i64).collect();
                spell_out(&rri_spells::assign_skill_spellbook(&nums(&a[0]), &nums(&a[1]), &|id| have.contains(&id)))
            }
            "skillItems" => {
                let s = sw(&a[0]);
                let k = num(4);
                kit_out(&rri_kits::assign_skill_items(&career(&a[1]), b(&a[2]), num(3), s.module("newWeapons"), &mut || k))
            }
            "skillEquipment" => {
                let s = sw(&a[0]);
                let k = num(4);
                kit_out(&rri_kits::assign_skill_equipment(&career(&a[1]), b(&a[2]), s.module("newWeapons"), b(&a[3]), &mut || k))
            }
            "shelf" => {
                let s = sw(&a[0]);
                let mut items: Vec<ShelfItem> = a[1]
                    .as_array()?
                    .iter()
                    .zip(cond_items(&a[1]))
                    .map(|(it, cond)| ShelfItem { cond, template: on(it.get("templateIndex")), stack_count: on(it.get("stackCount")) })
                    .collect();
                let mut g = Xs128::new(num(5) as i32);
                let potions = rri_kits::on_shop_shelf_stocked(&s, &mut items, num(2), num(3), num(4), &mut || g.next());
                let rows: Vec<Value> = items
                    .iter()
                    .map(|i| json!([nul(i.stack_count), nul(i.cond.current_condition), nul(i.cond.found_condition)]))
                    .collect();
                json!({ "items": rows, "potions": potions })
            }
            "bandage" => {
                let held = b(&a[1]);
                rri_kits::use_bandage(&sw(&a[0]), held, b(&a[2]), on(a.get(3)), num(4), on(a.get(5)), on(a.get(6))).map_or(Value::Null, |r| {
                    json!([n(r.healed), n(r.stack_after), if held { n(r.health_after) } else { Value::Null }])
                })
            }
            "canRunOverride" => {
                let mode = a[1].as_str()?;
                json!(install::rr_can_run_override(&sw(&a[0]), mode, b(&a[2]), b(&a[3])).unwrap_or(mode == "Foot"))
            }
            "encumbranceDrain" => {
                let mut carry = None;
                let mut drained = Vec::new();
                if let Some(fx) = on(a.first()) {
                    for _ in 0..f(&a[1]) as usize {
                        let (cost, c) = install::rr_encumbrance_drain(fx, carry);
                        carry = c;
                        if cost > 0.0 {
                            drained.push(n(cost));
                        }
                    }
                }
                json!([drained, nul(carry)])
            }
            _ => return None,
        };
        Some(Ok(out))
    });
}
