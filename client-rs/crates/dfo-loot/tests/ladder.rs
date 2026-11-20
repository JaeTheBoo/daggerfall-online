//! The loot ladder against the JS (`conformance/loot/ladder*.mjs`): the gate, the gems, the odds and every roll, each
//! roll's draws counted.
mod common;

use std::cell::Cell;

use common::{check, f, num};
use dfo_items::{Item, ItemRules};
use dfo_loot::gems;
use dfo_loot::level_gate::{drought_held, gate_level_value, legendary_gate, rare_gate};
use dfo_loot::rarity::affix::RollOpts;
use dfo_loot::rarity::{rarity_chances, Ladder, Source, Weight, Weights};
use dfo_loot::shared::seeded_rolls;
use serde_json::{json, Value};

/// The JS's `Number(v)` for a gate level.
fn level_num(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        _ => f(v),
    }
}

fn opt_num(v: Option<&Value>) -> Option<f64> {
    v.filter(|x| !x.is_null()).map(f)
}

fn weight(v: &Value) -> Weight {
    Weight { base: f(&v["base"]), per_tier: f(&v["perTier"]), cap: f(&v["cap"]) }
}

/// A source as the fixture writes it.
pub fn source(v: &Value) -> Source {
    let d = Source::default();
    Source {
        kind: v.get("kind").and_then(Value::as_str).unwrap_or("corpse").into(),
        tier: v.get("tier").map_or(0.0, f),
        boss: v.get("boss").and_then(Value::as_bool).unwrap_or(false),
        family: v.get("family").and_then(Value::as_str).map(String::from),
        quality_mult: v.get("qualityMult").map_or(1.0, f),
        weights: v.get("weights").filter(|w| w.is_object()).map(|w| Weights {
            magic: weight(&w["magic"]),
            rare: weight(&w["rare"]),
            legendary: weight(&w["legendary"]),
        }),
        legendary_tier: opt_num(v.get("legendaryTier")),
        legendary_quality: opt_num(v.get("legendaryQuality")),
        ladder: v.get("ladder").map_or(d.ladder, f),
        roller_level: opt_num(v.get("rollerLevel")),
    }
}

fn chances(c: dfo_loot::rarity::Chances) -> Value {
    json!({ "magic": num(c.magic), "rare": num(c.rare), "legendary": num(c.legendary) })
}

/// Seeded dice that count their draws.
pub struct Dice {
    pub n: Cell<u64>,
    roll: Box<dyn FnMut() -> f64>,
}

impl Dice {
    pub fn new(name: &str) -> Self {
        Dice { n: Cell::new(0), roll: Box::new(seeded_rolls(name)) }
    }
    pub fn draw(&mut self) -> f64 {
        self.n.set(self.n.get() + 1);
        (self.roll)()
    }
}

pub fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}

fn opts(v: &Value) -> RollOpts {
    let b = |k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    RollOpts { by_lines: b("byLines", true), lean: b("lean", true), fists: b("fists", true), flat: b("flat", false) }
}

#[test]
fn table_matches_the_js() {
    let all = common::cases("ladder-table.json");
    let want = &all[0][2];
    let have: Value = serde_json::from_str(dfo_loot::rarity::data::LADDER_JSON).unwrap();
    assert!(common::same(&have, want), "data/ladder.json differs from the fixture's dump: copy it again");
}

#[test]
fn ladder_matches_the_js() {
    let rules = ItemRules::default();
    let ladder = Ladder::new(&rules);
    check("ladder.json", 7000, |name, a| match name {
        "gate" => {
            let lv = level_num(&a[0]);
            let level = gate_level_value(Some(&a[0]));
            json!({ "rare": num(rare_gate(lv)), "legendary": num(legendary_gate(lv)), "level": level.map(num), "held": drought_held(level) })
        }
        "gem" => {
            let id = a[0].as_str().unwrap_or("");
            json!({ "kind": gems::gem_kind(id), "grade": gems::gem_grade(id), "name": gems::gem_name(id), "template": gems::gem_template_of(id) })
        }
        "gemPrice" => num(gems::graded_gem_price(f(&a[0]), a[1].as_str().unwrap_or(""))),
        "chances" => chances(rarity_chances(&source(&a[0]), f(&a[1]), f(&a[2]), opt_num(Some(&a[3])))),
        "luckMult" => num(dfo_loot::rarity::luck_mult(f(&a[0]))),
        "rollRarity" => {
            let mut s = source(&a[1]);
            s.roller_level = opt_num(Some(&a[4]));
            let mut d = Dice::new(a[0].as_str().unwrap());
            let got: Vec<&str> =
                (0..20).map(|_| ladder.roll_rarity(&s, f(&a[2]), f(&a[3]), &mut || d.draw())).collect();
            json!({ "got": got, "n": d.n.get() })
        }
        "pickLegendary" => {
            let ids: Vec<&str> = a[1].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            let pool: Vec<_> = ids.iter().filter_map(|id| ladder.legendary_by_id(id)).collect();
            let mut d = Dice::new(a[0].as_str().unwrap());
            let got = ladder.pick_legendary(&pool, a[2].as_str(), &mut || d.draw());
            json!({ "id": got.map(|r| r.id.clone()), "n": d.n.get() })
        }
        "foeFamily" => json!(dfo_loot::rarity::foe_family(opt_num(Some(&a[0])))),
        "rollAffixes" => {
            let mut d = Dice::new(a[0].as_str().unwrap());
            let got = ladder.roll_affixes(&item(&a[1]), a[2].as_str().unwrap(), &mut || d.draw(), opts(&a[3]));
            json!({ "got": got, "n": d.n.get() })
        }
        "applyRarity" => {
            let mut d = Dice::new(a[0].as_str().unwrap());
            let mut it = item(&a[1]);
            ladder.apply_rarity(
                &mut it,
                a[2].as_str().unwrap(),
                &mut || d.draw(),
                None,
                a[3].as_str(),
                None,
                RollOpts::default(),
            );
            json!({ "item": it.to_value(), "n": d.n.get() })
        }
        _ => Value::String(format!("no case {name}")),
    });
}

use dfo_loot::rarity::mint::{Basics, Corpse, CorpseOpts};
use dfo_loot::rarity::show::LinesOpts;
use dfo_loot::rarity::{PerTier, Tuning, UniqueFind};

fn hot_tuning() -> Tuning {
    Tuning {
        proc_per_mille: PerTier { magic: 1000.0, rare: 1000.0, legendary: 0.0 },
        technique_per_mille: PerTier { magic: 1000.0, rare: 1000.0, legendary: 1000.0 },
        exalted_per_mille: 500.0,
        curse_in: 1.0,
        socket_per_mille: Some(1000.0),
        weapon_sockets: Some((1000.0, 600.0)),
        final_finds_off: false,
    }
}

fn mk(group: &str, ti: i64, material: Option<i64>) -> Item {
    let mut it = Item::new(group, ti);
    if let Some(m) = material {
        it.set("material", json!(m));
    }
    it
}

/// The ladder as `ladder-door.mjs` registers it.
fn door_ladder(rules: &ItemRules) -> Ladder<'_> {
    let mut l = Ladder::new(rules);
    let find = |id: &str,
                min_tier: f64,
                weight: f64,
                weights: Option<Weight>,
                late: bool,
                final_: bool,
                mint: dfo_loot::rarity::FindMint<'static>| UniqueFind {
        id: id.into(),
        min_tier,
        weight,
        weights,
        late,
        final_,
        mint,
    };
    let mints = common::cases("ladder-door.json")
        .into_iter()
        .find(|c| c[0] == "mints")
        .map(|c| c[2].clone())
        .unwrap_or_default();
    let pellets: Vec<Item> = mints["pellets"].as_array().cloned().unwrap_or_default().iter().map(item).collect();
    let (welkynd, varla) = (item(&mints["welkynd"]), item(&mints["varla"]));
    l.unique_finds = vec![
        find(
            "dwarven-thunderlock",
            4.0,
            1.0,
            None,
            false,
            false,
            Box::new(|r: &mut dyn FnMut() -> f64| {
                r();
                Vec::new()
            }),
        ),
        find(
            "dwemer-pellets",
            1.0,
            1.0,
            Some(Weight { base: 6.0, per_tier: 2.5, cap: 60.0 }),
            false,
            true,
            Box::new(move |r: &mut dyn FnMut() -> f64| {
                let n = 4 + 8f64.min((r() * 9.0).floor()) as usize;
                pellets.get(n).cloned().into_iter().collect()
            }),
        ),
        find(
            "welkynd-stone",
            6.0,
            1.0,
            None,
            true,
            false,
            Box::new(move |_: &mut dyn FnMut() -> f64| vec![welkynd.clone()]),
        ),
        find(
            "varla-stone",
            10.0,
            1.0,
            None,
            true,
            false,
            Box::new(move |_: &mut dyn FnMut() -> f64| vec![varla.clone()]),
        ),
        find(
            "test-blade",
            2.0,
            40.0,
            None,
            false,
            false,
            Box::new(|r: &mut dyn FnMut() -> f64| vec![mk("Weapons", 113 + (r() * 18.0).floor() as i64, Some(3))]),
        ),
        find(
            "test-cloth",
            1.0,
            60.0,
            None,
            false,
            false,
            Box::new(|_: &mut dyn FnMut() -> f64| vec![mk("MensClothing", 143, None), mk("Weapons", 131, None)]),
        ),
        find(
            "test-late",
            1.0,
            1.0,
            Some(Weight { base: 100.0, per_tier: 10.0, cap: 500.0 }),
            true,
            false,
            Box::new(|_: &mut dyn FnMut() -> f64| vec![mk("Gems", 3, None)]),
        ),
        find(
            "test-final",
            0.0,
            1.0,
            Some(Weight { base: 200.0, per_tier: 0.0, cap: 200.0 }),
            false,
            true,
            Box::new(|_: &mut dyn FnMut() -> f64| vec![mk("Weapons", 131, None)]),
        ),
    ];
    l.gem_find = Some(Box::new(|s: &Source, _luck: f64, r: &mut dyn FnMut() -> f64| {
        if r() * 1000.0 < 300.0 + f64::from(dfo_loot::shared::js::to_int32(s.tier)) {
            vec![mk("Gems", 1900 + (r() * 32.0).floor() as i64, None)]
        } else {
            Vec::new()
        }
    }));
    l.finders = vec![1.5];
    l.sigil_online = true;
    let names: serde_json::Map<String, Value> = common::cases("ladder-door.json")
        .into_iter()
        .find(|c| c[0] == "names")
        .and_then(|c| c[2].as_object().cloned())
        .unwrap_or_default();
    l.hooks.enchantment_names = Some(Box::new(move |key: &str, p: &Value| {
        let k = format!("{key}|{}", dfo_loot::shared::js::value_to_string(p));
        let pair = names.get(&k).and_then(Value::as_array);
        let s = |i: usize| pair.and_then(|a| a.get(i)).and_then(Value::as_str).unwrap_or("").to_string();
        (s(0), s(1))
    }));
    l
}

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(item).collect()
}

fn values(items: &[Item]) -> Value {
    Value::Array(items.iter().map(Item::to_value).collect())
}

fn band(b: Option<[f64; 2]>) -> Value {
    b.map_or(Value::Null, |[lo, hi]| json!([num(lo), num(hi)]))
}

#[test]
fn doors_match_the_js() {
    let rules = ItemRules::default();
    let mut ladder = door_ladder(&rules);
    let dump = std::env::var("LADDER_DUMP").ok();
    let mut out = dump.as_ref().map(|p| std::fs::File::create(p).unwrap());
    check("ladder-door.json", 8000, |name, a| {
        let got = door_case(&mut ladder, &rules, name, a);
        if let Some(o) = out.as_mut() {
            use std::io::Write;
            writeln!(o, "{}", got).unwrap();
        }
        got
    });
}

fn door_case(ladder: &mut Ladder, rules: &ItemRules, name: &str, a: &[Value]) -> Value {
    {
        let seed = a.first().and_then(Value::as_str).unwrap_or("").to_string();
        let mut d = Dice::new(&seed);
        let idx: usize = seed.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
        ladder.tuning = Tuning::default();
        match name {
            "door" => {
                if a[1] == true {
                    ladder.tuning = hot_tuning();
                }
                let mut list = items(&a[2]);
                ladder.roll_loot_rarity(
                    &mut list,
                    &source(&a[3]),
                    &mut || d.draw(),
                    f(&a[4]),
                    opt_num(Some(&a[5])),
                    opt_num(Some(&a[6])),
                );
                json!({ "items": values(&list), "n": d.n.get() })
            }
            "corpse" => {
                if a[1] == true {
                    ladder.tuning = hot_tuning();
                }
                let mut body = Corpse {
                    items: items(&a[2]),
                    worn: a[3].as_array().unwrap().iter().map(|w| w == true).collect(),
                    level: opt_num(Some(&a[4])),
                    mobile_type: opt_num(Some(&a[5])),
                    champion: a[6].as_str().map(String::from),
                };
                let basics = Basics {
                    level: opt_num(a[7].get("level")),
                    affinity: a[7].get("affinity").and_then(Value::as_str).map(String::from),
                };
                let opts = CorpseOpts {
                    luck: f(&a[8]),
                    quality_mult: f(&a[9]),
                    level: opt_num(Some(&a[10])),
                    ..CorpseOpts::default()
                };
                ladder.roll_corpse_loot(&mut body, &basics, &mut || d.draw(), &opts);
                json!({ "items": values(&body.items), "n": d.n.get() })
            }
            "eligible" => json!(ladder.rarity_eligible(&item(&a[0]))),
            "names" | "mints" => common::cases("ladder-door.json")
                .into_iter()
                .find(|c| c[0] == name)
                .map(|c| c[2].clone())
                .unwrap_or_default(),
            "words" => {
                let x = item(&a[0]);
                let n = x.get("affixes").and_then(Value::as_array).map_or(0, Vec::len);
                let plain = LinesOpts { technique: false, lore: false, ..LinesOpts::default() };
                let orig = x.clone();
                json!({
                    "lines": ladder.rarity_lines(&x, LinesOpts::default()), "noTech": ladder.rarity_lines(&x, plain),
                    "label": ladder.tier_label(&x), "curse": ladder.curse_line(&x), "colour": ladder.rarity_colour(&x),
                    "tint": ladder.rarity_tint(&x), "attr": ladder.rarity_attr(&x), "perfect": ladder.is_perfect(&x),
                    "imprint": ladder.imprint_line(&x), "bands": (0..n).map(|j| band(ladder.affix_band(&x, j))).collect::<Vec<_>>(),
                    "dmg": num(ladder.affix_weapon_damage(&x, 37.0)), "validCurse": dfo_loot::rarity::show::valid_curse(&x),
                    "eligible": ladder.rarity_eligible(&orig), "best": dfo_loot::rarity::show::best_rarity(&[orig.clone(), x.clone()]),
                })
            }
            op => {
                let mut x = item(&a[1]);
                let answer = match op {
                    "addProcLine" => json!(ladder.add_proc_line(&mut x, &mut || d.draw())),
                    "exaltLegendary" => json!(ladder.exalt_legendary(&mut x, &mut || d.draw())),
                    "cursePiece" => json!(ladder.curse_piece(&mut x, &mut || d.draw(), idx.is_multiple_of(2))),
                    "addTechniqueLine" => json!(ladder.add_technique_line(&mut x, &mut || d.draw(), None)),
                    "sockets" => {
                        ladder.tuning.weapon_sockets = Some((1000.0, 700.0));
                        let one = std::slice::from_mut(&mut x);
                        let a1 = ladder.weapon_socket_pass(one, &mut || d.draw()).len();
                        ladder.tuning = Tuning { socket_per_mille: Some(1000.0), ..Tuning::default() };
                        let b1 = ladder.socket_pass(one, &mut || d.draw()).len();
                        json!([a1, b1])
                    }
                    "gems" => {
                        ladder.tuning.weapon_sockets = Some((1000.0, 1000.0));
                        ladder.weapon_socket_pass(std::slice::from_mut(&mut x), &mut || d.draw());
                        ladder.tuning = Tuning { socket_per_mille: Some(1000.0), ..Tuning::default() };
                        ladder.socket_pass(std::slice::from_mut(&mut x), &mut || d.draw());
                        ladder.tuning = Tuning::default();
                        let all = dfo_loot::gems::all_gem_ids();
                        let gems = [&all[idx % 40], &all[(idx * 7) % 40], &all[(idx * 13) % 40]];
                        let set: Vec<Value> =
                            gems.iter().map(|g| ladder.set_gem(&mut x, g, None).unwrap_or(Value::Null)).collect();
                        let lines = ladder.rarity_lines(&x, LinesOpts::default());
                        let read = dfo_loot::rarity::show::read_lines(&x);
                        let un = ladder.unset_gem(&mut x, if idx % 2 == 1 { Some(0) } else { None });
                        json!({ "set": set, "lines": lines, "read": read, "un": un, "cap": dfo_loot::rarity::show::gem_cap_line(&x), "valid": rules.valid_socket(&x) })
                    }
                    "reforge" => {
                        let ls = ladder.reforgeable_lines(&x);
                        let out: Vec<Value> = ls
                            .iter()
                            .map(|&l| ladder.reforge_affix(&mut x, l, &mut || d.draw()).unwrap_or(Value::Null))
                            .collect();
                        json!({ "ls": ls, "out": out, "count": num(Ladder::reforge_count(&x)) })
                    }
                    "hone" => {
                        let ls = ladder.honeable_lines(&x);
                        let out: Vec<Value> = ls
                            .iter()
                            .map(|&l| ladder.hone_affix(&mut x, l, &mut || d.draw()).unwrap_or(Value::Null))
                            .collect();
                        json!({ "ls": ls, "out": out })
                    }
                    "passes" => {
                        if idx.is_multiple_of(2) {
                            ladder.tuning = hot_tuning();
                        }
                        let one = std::slice::from_mut(&mut x);
                        ladder.last_pass(one, &mut || d.draw(), true);
                        ladder.curse_pass(one, &mut || d.draw());
                        ladder.damn_pass(one, &mut || d.draw());
                        ladder.technique_pass(one, &mut || d.draw());
                        ladder.tuning = Tuning::default();
                        json!(ladder.rarity_lines(&x, LinesOpts::default()))
                    }
                    "stamp" => json!(ladder.stamp_won_weapons(
                        std::slice::from_mut(&mut x),
                        1.0 + (idx % 6) as f64,
                        &mut || d.draw()
                    )),
                    _ => Value::String(format!("no case {op}")),
                };
                json!({ "item": x.to_value(), "answer": answer, "n": d.n.get() })
            }
        }
    }
}
