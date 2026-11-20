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
    pub fn next(&mut self) -> f64 {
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
                (0..20).map(|_| ladder.roll_rarity(&s, f(&a[2]), f(&a[3]), &mut || d.next())).collect();
            json!({ "got": got, "n": d.n.get() })
        }
        "pickLegendary" => {
            let ids: Vec<&str> = a[1].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            let pool: Vec<_> = ids.iter().filter_map(|id| ladder.legendary_by_id(id)).collect();
            let mut d = Dice::new(a[0].as_str().unwrap());
            let got = ladder.pick_legendary(&pool, a[2].as_str(), &mut || d.next());
            json!({ "id": got.map(|r| r.id.clone()), "n": d.n.get() })
        }
        "foeFamily" => json!(dfo_loot::rarity::foe_family(opt_num(Some(&a[0])))),
        "rollAffixes" => {
            let mut d = Dice::new(a[0].as_str().unwrap());
            let got = ladder.roll_affixes(&item(&a[1]), a[2].as_str().unwrap(), &mut || d.next(), opts(&a[3]));
            json!({ "got": got, "n": d.n.get() })
        }
        "applyRarity" => {
            let mut d = Dice::new(a[0].as_str().unwrap());
            let mut it = item(&a[1]);
            ladder.apply_rarity(
                &mut it,
                a[2].as_str().unwrap(),
                &mut || d.next(),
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
