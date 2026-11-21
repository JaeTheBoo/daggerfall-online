//! The graded gems (`src/systems/gems.js`): the thirty-two graded rows, a gem minted on its row, the world's chance at
//! a gem, the grade a source's tier gives, and the bosses' gems.
//!
//! Every roll takes its draws from `rolls` (the JS's `Math.random` stand-in), so the server can feed the same draws.
//! `on` is the loot ladder's switch (`src/systems/loot/lootRarity.js` lootRarityOn): with it off no graded gem is found.

// `!(x > 0)` is the JS's test: NaN fails it, as there
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_items::{Item, ItemRules, TemplateBook};

use crate::js::{floor, max, min, round};

// shortcut: private copy of src/systems/loot/gemGrades.js (GEM_IDS, GEM_GRADES, gemId, gemTemplateOf, GEM_NAMES,
// GEM_GRADE_PRICE, gradedGemPrice) and src/systems/loot/lootRarity.js (SOURCE_MULT, luckMult), dedupe at merge.

/// `GEM_IDS`: DFU's eight gems, the kinds, in their templates' order (0..7).
pub const GEM_IDS: [&str; 8] = ["ruby", "emerald", "sapphire", "diamond", "jade", "turquoise", "malachite", "amber"];
const GEM_KIND_NAMES: [&str; 8] = ["Ruby", "Emerald", "Sapphire", "Diamond", "Jade", "Turquoise", "Malachite", "Amber"];
/// `GEM_GRADES`: poorest first; "plain" is DFU's own gem.
pub const GEM_GRADES: [&str; 5] = ["chipped", "flawed", "plain", "flawless", "perfect"];
const GEM_GRADE_WORDS: [&str; 5] = ["Chipped", "Flawed", "", "Flawless", "Perfect"];
/// `GEM_ROW_GRADES`: the grades the port's rows carry, in their rows' order.
pub const GEM_ROW_GRADES: [&str; 4] = ["chipped", "flawed", "flawless", "perfect"];
/// `GEM_GRADE_TEMPLATE_BASE`: kind `k` at row grade `g` is row 1900 + g * 8 + k.
pub const GEM_GRADE_TEMPLATE_BASE: i64 = 1900;
/// `GEM_GRADE_PRICE`: a grade's price against its kind's DFU row, by GEM_GRADES' order.
pub const GEM_GRADE_PRICE: [f64; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
/// `GEM_GRADE_RARITY`: a grade's rarity against its kind's, by GEM_GRADES' order.
pub const GEM_GRADE_RARITY: [f64; 5] = [-2.0, -1.0, 0.0, 3.0, 6.0];

fn grade_at(grade: &str) -> Option<usize> {
    GEM_GRADES.iter().position(|&g| g == grade)
}

/// `gemId`: the kind alone for DFU's own grade, else "grade-kind".
pub fn gem_id(kind: &str, grade: &str) -> String {
    if grade == "plain" {
        kind.to_string()
    } else {
        format!("{grade}-{kind}")
    }
}
/// A gem id's kind and grade positions, or None for no gem id (`isGemId`).
fn parse_gem_id(id: &str) -> Option<(usize, usize)> {
    let (grade, kind) = match id.split_once('-') {
        Some((g, k)) if GEM_ROW_GRADES.contains(&g) => (g, k),
        Some(_) => return None,
        None => ("plain", id),
    };
    Some((GEM_IDS.iter().position(|&k| k == kind)?, grade_at(grade)?))
}
/// `gemTemplateOf`: the template a gem id is minted on (DFU's for a plain gem, the port's row for a graded one).
pub fn gem_template_of(id: &str) -> Option<i64> {
    let (k, g) = parse_gem_id(id)?;
    let grade = GEM_GRADES[g];
    Some(match GEM_ROW_GRADES.iter().position(|&r| r == grade) {
        None => k as i64,
        Some(row) => GEM_GRADE_TEMPLATE_BASE + row as i64 * 8 + k as i64,
    })
}
/// `GEM_NAMES[id]`: "Ruby", "Flawless Ruby".
pub fn gem_name(id: &str) -> Option<String> {
    let (k, g) = parse_gem_id(id)?;
    Some(format!("{} {}", GEM_GRADE_WORDS[g], GEM_KIND_NAMES[k]).trim().to_string())
}
/// `gradedGemPrice`: the grade's share of the kind's price, rounded, never under one gold.
pub fn graded_gem_price(base_price: f64, grade: &str) -> f64 {
    max(1.0, round(base_price * grade_at(grade).map_or(1.0, |g| GEM_GRADE_PRICE[g])))
}

/// One of the thirty-two graded rows (`GEM_GRADE_ROWS`), in ItemTemplates.txt's columns.
#[derive(Clone, Debug, PartialEq)]
pub struct GemRow {
    pub index: i64,
    pub name: String,
    pub base_weight: f64,
    pub hit_points: f64,
    pub base_price: f64,
    pub enchantment_points: Option<f64>,
    pub rarity: f64,
    pub world_texture_archive: Option<f64>,
    pub world_texture_record: Option<f64>,
}

/// `GEM_GRADE_ROWS`: each row grade over the eight kinds, off the kind's DFU row in `book`. Every row is an
/// ingredient, as every DFU gem is.
pub fn gem_grade_rows(book: &TemplateBook) -> Vec<GemRow> {
    let mut rows = vec![];
    for grade in GEM_ROW_GRADES {
        for (k, kind) in GEM_IDS.iter().enumerate() {
            let Some(dfu) = book.by_index(k as f64) else { continue };
            let id = gem_id(kind, grade);
            let g = grade_at(grade).unwrap_or(2);
            rows.push(GemRow {
                index: gem_template_of(&id).unwrap_or(0),
                name: gem_name(&id).unwrap_or_default(),
                base_weight: dfu.base_weight,
                hit_points: dfu.hit_points,
                base_price: graded_gem_price(dfu.base_price, grade),
                enchantment_points: dfu.enchantment_points,
                rarity: max(1.0, min(20.0, dfu.rarity.unwrap_or(f64::NAN) + GEM_GRADE_RARITY[g])),
                world_texture_archive: dfu.world_texture_archive,
                world_texture_record: dfu.world_texture_record,
            });
        }
    }
    rows
}

/// `mintGem`: one gem on its row (setItemFields then mintCondition: its name, value and condition), None for no gem.
pub fn mint_gem(rules: &ItemRules, id: &str) -> Option<Item> {
    let t = gem_template_of(id)?;
    let mut item = Item::new("Gems", t);
    if let Some(name) = rules.book.by_index(t as f64).and_then(|r| r.name.clone()) {
        item.set("name", name.into());
    }
    let value = rules.item_value_of(&item);
    item.set_num("value", value);
    rules.mint_condition(&mut item);
    Some(item)
}

/// `GEM_FIND`: the world's chance at a gem, per mille - `base` and `per_tier` a tier of the source, to `cap`.
pub const GEM_FIND_BASE: f64 = 10.0;
pub const GEM_FIND_PER_TIER: f64 = 2.0;
pub const GEM_FIND_CAP: f64 = 50.0;
/// `GEM_GRADE_BANDS`: from `tier` on, each grade's weight in GEM_GRADES' order.
pub const GEM_GRADE_BANDS: [(f64, [f64; 5]); 5] = [
    (0.0, [70.0, 30.0, 0.0, 0.0, 0.0]),
    (5.0, [30.0, 50.0, 20.0, 0.0, 0.0]),
    (10.0, [0.0, 30.0, 45.0, 25.0, 0.0]),
    (15.0, [0.0, 0.0, 35.0, 50.0, 15.0]),
    (20.0, [0.0, 0.0, 0.0, 60.0, 40.0]),
];
/// `GEM_BOSS_TIERS`: a boss reads the bands this much deeper.
pub const GEM_BOSS_TIERS: f64 = 4.0;
/// `BOSS_GEMS`: how many gems each boss's spoils carry.
pub const BOSS_GEMS: [(&str, usize); 3] = [("gate", 1), ("serpent", 1), ("abyss", 2)];
/// `BOSS_GEM_SOURCE`: a boss at the ladder's top tier.
pub const BOSS_GEM_SOURCE: GemSource<'static> = GemSource { kind: "corpse", tier: 21.0, boss: true, luck: 50.0 };

/// Where a gem is found (the ladder's source): its kind ("corpse", "pile"), tier, whether a boss, and the finder's
/// live Luck. `Default` is the JS's defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GemSource<'a> {
    pub kind: &'a str,
    pub tier: f64,
    pub boss: bool,
    pub luck: f64,
}

impl Default for GemSource<'_> {
    fn default() -> Self {
        GemSource { kind: "corpse", tier: 0.0, boss: false, luck: 50.0 }
    }
}

/// `SOURCE_MULT` (`src/systems/loot/lootRarity.js`): a source kind's multiplier, 1 for any other.
fn source_mult(kind: &str, boss: bool) -> f64 {
    if boss {
        return 2.5;
    }
    match kind {
        "corpse" => 1.0,
        "pile" => 1.3,
        "boss" => 2.5,
        _ => 1.0,
    }
}
/// `luckMult` (`src/systems/loot/lootRarity.js`): 1 at 50, half at 0, half again at 100, clamped.
pub fn luck_mult(luck: f64) -> f64 {
    max(0.5, min(1.5, 1.0 + (f64::from(dfo_items::js::to_int32(luck)) - 50.0) / 100.0))
}

/// `gemFindChance`: per mille that a source finds a gem; 0 with the ladder off.
pub fn gem_find_chance(source: &GemSource, on: bool) -> f64 {
    if !on {
        return 0.0;
    }
    let mult = source_mult(source.kind, source.boss);
    max(
        0.0,
        min(GEM_FIND_CAP, (GEM_FIND_BASE + GEM_FIND_PER_TIER * max(0.0, source.tier)) * mult * luck_mult(source.luck)),
    )
}
/// `gemGradeBand`: the band a source's tier reads (a boss GEM_BOSS_TIERS deeper), by its position.
pub fn gem_grade_band(tier: f64, boss: bool) -> usize {
    let t = max(0.0, f64::from(dfo_items::js::to_int32(tier))) + if boss { GEM_BOSS_TIERS } else { 0.0 };
    GEM_GRADE_BANDS.iter().rposition(|&(from, _)| t >= from).unwrap_or(0)
}

/// `rollGem`: the grade by the band's weights, then the kind evenly over the eight - two draws. None where a draw
/// past [0, 1) names no kind.
pub fn roll_gem(rules: &ItemRules, source: &GemSource, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let weights = GEM_GRADE_BANDS[gem_grade_band(source.tier, source.boss)].1;
    let total: f64 = weights.iter().sum();
    let mut r = rolls() * total;
    let mut g = 0;
    while g < weights.len() - 1 && r >= weights[g] {
        r -= weights[g];
        g += 1;
    }
    let k = min(7.0, floor(rolls() * 8.0));
    // GEM_IDS[k] is undefined for a negative or NaN position, and no gem is minted
    if !(k >= 0.0) {
        return None;
    }
    mint_gem(rules, &gem_id(GEM_IDS[k as usize], GEM_GRADES[g]))
}
/// `rollGemFind`: one draw for the chance, two more when it lands. Most often nothing.
pub fn roll_gem_find(rules: &ItemRules, source: &GemSource, on: bool, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let chance = gem_find_chance(source, on);
    if !(chance > 0.0) || !(rolls() * 1000.0 < chance) {
        return vec![];
    }
    roll_gem(rules, source, rolls).into_iter().collect()
}
/// `bossGems`: a boss's gems at BOSS_GEM_SOURCE, two draws a gem; none with the ladder off or for another boss.
pub fn boss_gems(rules: &ItemRules, boss: &str, on: bool, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    if !on {
        return vec![];
    }
    let n = BOSS_GEMS.iter().find(|(b, _)| *b == boss).map_or(0, |&(_, n)| n);
    (0..n).filter_map(|_| roll_gem(rules, &BOSS_GEM_SOURCE, rolls)).collect()
}
