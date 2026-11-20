//! Part b's remaining files against the real JS (conformance/sysa/b_misc.mjs): every case bit for bit.

mod common;

use common::{check, f, num};
use dfo_combat::technique::world::World;
use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::{Ladder, Weights};
use dfo_sysa::create_item as ci;
use dfo_sysa::dialog_shortcuts as ds;
use dfo_sysa::feature_lanes::{self as fl, Prefs};
use dfo_sysa::flight_stop::flight_stop;
use dfo_sysa::foe_loot_cap::{self as flc, CapRules, KitRoll};
use dfo_sysa::footsteps::{self as fs, FootstepMachine, SpriteStep, StepMotion, StepPlace};
use dfo_sysa::graphics_presets as gp;
use dfo_sysa::guild_acts as ga;
use dfo_sysa::hand_wraps::create_hand_wraps;
use dfo_sysa::healing_supply as hs;
use dfo_sysa::js::jsmath;
use serde_json::{json, Map, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn replay(v: &Value) -> impl FnMut() -> f64 {
    let d: Vec<f64> = arr(v).iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        d.get(i - 1).copied().unwrap_or(f64::NAN)
    }
}
fn items(v: &Value) -> Vec<Item> {
    arr(v).iter().filter_map(|x| x.as_object().cloned().map(Item)).collect()
}
fn out(list: &[Item]) -> Value {
    json!(list.iter().map(|i| Value::Object(i.0.clone())).collect::<Vec<_>>())
}
fn item(i: &Option<Item>) -> Value {
    i.as_ref().map_or(Value::Null, |i| Value::Object(i.0.clone()))
}
fn seq(q: &ds::HotkeySequence) -> (Value, u32) {
    (q.code.as_ref().map_or(Value::Null, |c| json!(c)), q.modifiers)
}
fn keys(v: &Value) -> Option<Vec<String>> {
    v.as_array().map(|a| a.iter().map(|k| s(k).to_string()).collect())
}
fn weights(w: &Weights) -> Value {
    let t = |x: &dfo_loot::rarity::Weight| json!({ "base": x.base, "perTier": x.per_tier, "cap": x.cap });
    json!({ "magic": t(&w.magic), "rare": t(&w.rare), "legendary": t(&w.legendary) })
}

struct MapPrefs(Map<String, Value>);
impl Prefs for MapPrefs {
    fn get(&self, key: &str) -> Value {
        self.0.get(key).cloned().unwrap_or(Value::Null)
    }
    fn set(&mut self, key: &str, v: Value) {
        self.0.insert(key.into(), v);
    }
}

/// The JS's collider: a wall at one distance, and a plane of ground (or none).
struct Collider {
    wall: f64,
    ground: Option<[f64; 3]>,
}
impl World for Collider {
    fn raycast(&self, _o: [f64; 3], _d: [f64; 3], _max: f64) -> f64 {
        self.wall
    }
    fn ground_at(&self, x: f64, z: f64) -> f64 {
        self.ground.map_or(f64::NAN, |[a, b, c]| a * x + b * z + c)
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn b_misc() {
    let gen = Gen::new(ItemRules::new(Rri::OFF)); // the JS boots with Roleplay & Realism: Items off
    let ladder = Ladder::new(&gen.rules);
    check("b_misc.json", 950, |name, a| {
        match name {
        // ---- dialogShortcuts
        "keyCode" => json!(ds::key_code(s(&a[0]))),
        "fromString" => {
            let q = ds::from_string(a[0].as_str());
            let (c, m) = seq(&q);
            json!([c, m, ds::sequence_string(&q)])
        }
        "getKeyModifiers" => json!(ds::get_key_modifiers(b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]), b(&a[4]), b(&a[5]))),
        "keyboardModifiers" => {
            let k = keys(&a[1]);
            let k: Option<Vec<&str>> = k.as_ref().map(|k| k.iter().map(String::as_str).collect());
            json!(ds::keyboard_modifiers((!a[0].is_null()).then_some(&a[0]), k.as_deref()))
        }
        "checkSetModifiers" => json!(ds::check_set_modifiers(f(&a[0]) as u32, f(&a[1]) as u32)),
        "bindings" => json!(ds::SHORTCUTS
            .iter()
            .map(|(btn, _)| {
                let (c, m) = seq(&ds::shortcut_binding(btn, None));
                json!([btn, c, m])
            })
            .collect::<Vec<_>>()),
        "normalizeCode" => json!(ds::normalize_code(s(&a[0]), !a[1].is_null())),
        "hotkeyHit" => {
            let k = keys(&a[3]);
            let k: Option<Vec<&str>> = k.as_ref().map(|k| k.iter().map(String::as_str).collect());
            json!(ds::hotkey_hit(s(&a[0]), s(&a[1]), (!a[2].is_null()).then_some(&a[2]), k.as_deref(), None))
        }
        "firstHotkey" => {
            let row: Vec<String> = arr(&a[0]).iter().map(|x| s(x).to_string()).collect();
            let row: Vec<&str> = row.iter().map(String::as_str).collect();
            json!(ds::first_hotkey(&row, s(&a[1]), Some(&json!({})), None, None))
        }
        // ---- featureLanes
        "featureLane" => {
            let mut p = MapPrefs(a[1].as_object().cloned().unwrap_or_default());
            let read = |p: &MapPrefs| match s(&a[0]) {
                "wind" => json!(fl::wind_read(p)),
                "quickSlots" => json!(fl::quick_slots_read(p)),
                _ => json!(fl::blood_read(p)),
            };
            let was = read(&p);
            match s(&a[0]) {
                "wind" => fl::wind_write(&mut p, &a[2]),
                "quickSlots" => fl::quick_slots_write(&mut p, &a[2]),
                _ => fl::blood_write(&mut p, &a[2]),
            }
            json!([was, read(&p), Value::Object(p.0.clone())])
        }
        // ---- graphicsPresets
        "GRAPHICS_PRESETS" => json!(gp::graphics_presets()
            .iter()
            .map(|p| json!({
                "id": p.id, "label": p.label,
                "values": Value::Object(gp::PRESET_ROWS.iter().zip(&p.values).map(|(k, v)| (k.to_string(), v.clone())).collect()),
                "parts": { "steadyShadows": p.parts[0] }
            }))
            .collect::<Vec<_>>()),
        "presetNow" => {
            let (vals, parts) = (a[0].clone(), a[1].clone());
            let as_read = |id: &str, v: &Value| {
                if id == "land-view-distance" {
                    json!(jsmath::min(f(v), 4.0))
                } else {
                    v.clone()
                }
            };
            json!(gp::preset_now(&|id| vals[id].clone(), &|k| parts[k].clone(), &as_read).map(|p| p.id))
        }
        // ---- footsteps
        "pickFootstepKind" => {
            let c = &a[0];
            let p = StepPlace {
                inside: b(&c["inside"]),
                in_building: b(&c["inBuilding"]),
                winter: b(&c["winter"]),
                climate_index: opt(&c["climateIndex"]),
                on_exterior_water: b(&c["onExteriorWater"]),
                on_exterior_path: b(&c["onExteriorPath"]),
                on_static_geometry: b(&c["onStaticGeometry"]),
                dungeon_swimming: b(&c["dungeonSwimming"]),
                dungeon_shallow: b(&c["dungeonShallow"]),
            };
            json!([fs::pick_footstep_kind(&p), fs::pick_footstep_set(&p)])
        }
        "footstepRun" => {
            let mut m = FootstepMachine::default();
            json!(arr(&a[0])
                .iter()
                .map(|st| match s(&st[0]) {
                    "rebase" => {
                        m.rebase();
                        Value::Null
                    }
                    "water" => json!(m.water_step(f(&st[1]), opt(&st[2]), b(&st[3]))),
                    _ => {
                        let mo = &st[2];
                        let sprite = mo.get("spriteStep").map(|sp| SpriteStep { fell: b(&sp["fell"]), volume_scale: opt(&sp["volumeScale"]) });
                        let motion = StepMotion {
                            grounded: b(&mo["grounded"]),
                            standing_still: b(&mo["standingStill"]),
                            swimming: b(&mo["swimming"]),
                            levitating: b(&mo["levitating"]),
                            on_foot: mo["onFoot"].as_bool().unwrap_or(true),
                            on_exterior_water: b(&mo["onExteriorWater"]),
                            half_speed: b(&mo["halfSpeed"]),
                            sprite_step: sprite,
                        };
                        let set = [f(&st[3][0]) as u32, f(&st[3][1]) as u32];
                        m.update(v3(&st[1]), &motion, set)
                            .map_or(Value::Null, |(c, v)| json!({ "clip": c, "volume": num(v) }))
                    }
                })
                .collect::<Vec<_>>())
        }
        // ---- flightStop
        "flightStop" => {
            let g = &a[2];
            let w = Collider { wall: f(&a[0]), ground: (!g.is_null()).then(|| [f(&g["a"]), f(&g["b"]), f(&g["c"])]) };
            let st = flight_stop(&w, v3(&a[3]), v3(&a[4]), f(&a[5]), f(&a[6]), b(&a[7]), f(&a[1]));
            json!({ "stop": num(st.stop), "advance": num(st.advance) })
        }
        // ---- healingSupply
        "recipeKeys" => json!([hs::healing_recipe_key(), hs::magicka_recipe_key()]),
        "healingSupplyChances" => {
            let c = hs::healing_supply_chances(f(&a[0]));
            json!({ "enemy": { "healing": c.enemy_healing, "magicka": c.enemy_magicka }, "pile": { "healing": c.pile_healing, "magicka": c.pile_magicka } })
        }
        "healingShelfCount" => num(hs::healing_shelf_count(f(&a[0]), f(&a[1]))),
        "maybeAddPotion" => {
            let mut list = Vec::new();
            let mut r = replay(&a[1]);
            let x = hs::maybe_add_healing_potion(&gen, &mut list, f(&a[0]), &mut r);
            let y = hs::maybe_add_magicka_potion(&gen, &mut list, f(&a[0]), &mut r);
            json!([x, y, out(&list)])
        }
        // ---- guildActs
        "guildActsNoBook" => {
            let ok = ga::no_book_answer();
            let o = json!({ "ok": ok.ok, "text": ok.text });
            json!([o, o, false, false, false])
        }
        // ---- createItem
        "createItemLabels" => json!(ci::create_item_labels()),
        "CANNOT_REMOVE_ITEM_TEXT" => json!(ci::CANNOT_REMOVE_ITEM_TEXT),
        "createTempItem" => item(&ci::create_temp_item(&gen, f(&a[0]), b(&a[1]), f(&a[2]), f(&a[3]), &mut replay(&a[4]))),
        "grantCreatedItem" => {
            let mut pack = Vec::new();
            for op in arr(&a[0]) {
                ci::grant_created_item(&gen, &mut pack, f(&op[0]), false, f(&op[1]), 10.0, &mut replay(&op[2]));
            }
            out(&pack)
        }
        "removeExpiredItems" => json!(ci::expired_items(&items(&a[0]), f(&a[1]))),
        // ---- foeLootCap
        "plainFoeRarityWeights" => weights(&flc::plain_foe_rarity_weights(f(&a[0]))),
        "plainFoeLootRule" => flc::plain_foe_loot_rule(&a[0], opt(&a[1]), a[2].as_str(), f(&a[3]))
            .map_or(Value::Null, |r| json!({ "cap": r.cap, "plainLadder": r.plain_ladder })),
        "titledFoe" => json!(flc::titled_foe(&a[0])),
        "capLootList" => {
            let mut list = items(&a[0]);
            let dropped = flc::cap_loot_list(&mut list, f(&a[1]), &CapRules { rarity_on: true, supplies: &[] });
            json!([out(&list), out(&dropped)])
        }
        "capFoeLoot" => {
            let mut list = items(&a[0]["items"]);
            let dropped = flc::cap_foe_loot(&a[0], &mut list, &CapRules { rarity_on: true, supplies: &[] });
            json!([out(&list), out(&dropped)])
        }
        "summoned" => {
            let src = vec![
                (json!({ "entity": { "summoned": true } }), false),
                (json!({ "entity": { "summoned": true } }), true),
                (json!({ "entity": {} }), false),
                (json!({ "entity": { "summoned": true } }), false),
            ];
            let outs = vec![json!({ "i": 4 }), json!({ "i": 5 }), json!({ "i": 6 }), Value::Null];
            let word = |w: Option<Vec<Value>>| w.map_or(json!({}), |sm| json!({ "sm": sm }));
            let (mut r1, mut r2) = (json!({ "i": 4 }), json!({ "i": 7 }));
            flc::summoned_record(&mut r1, &[json!(4)]);
            flc::summoned_record(&mut r2, &[json!(4)]);
            let f0 = json!({ "entity": { "items": [1], "summoned": false } });
            let mut restored = f0.clone();
            flc::restored_summon(&mut restored, &json!({ "summoned": true }));
            let mut body = f0.clone();
            flc::summoned_body(&mut body);
            let mut g = json!({ "entity": { "items": [2] } });
            flc::mark_summoned(&mut g, &json!({ "sm": 1 }));
            json!([
                word(flc::summoned_word(&src, &outs)),
                word(flc::summoned_word(&[(json!({ "entity": {} }), false)], &[json!({ "i": 1 })])),
                r1,
                r2,
                flc::saved_summon(&json!({ "entity": { "summoned": true } }), &json!({ "a": 1 })),
                flc::saved_summon(&json!({ "entity": {} }), &json!({ "a": 1 })),
                restored,
                body,
                g
            ])
        }
        "rollCorpseKit" => {
            let e = &a[0];
            let mut list = items(&e["items"]);
            let k = KitRoll {
                revenant: e.get("revenant").is_some_and(b),
                basics_level: opt(&a[1]),
                affinity: a[2].as_str().map(str::to_string),
                level: f(&e["level"]),
                mobile_type: opt(&e["mobileType"]),
                luck: f(&a[5]),
                quarters: f(&a[3]),
                find: None,
            };
            let kit = flc::roll_corpse_kit(&ladder, &mut list, &k, &mut replay(&a[4]));
            json!([out(&kit), out(&list)])
        }
        // ---- handWraps and fletching mints
        "createHandWraps" => Value::Object(create_hand_wraps(&gen).0),
        "fletch" => {
            let mut list = items(&a[0]);
            let said = dfo_sysa::fletching::fletch(&gen, &mut list, 0, None);
            json!([said, out(&list)])
        }
        other => panic!("unknown case {other}"),
    }
    });
}
