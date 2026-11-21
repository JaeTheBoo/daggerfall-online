//! The loot ladder's rolls (`src/systems/loot/lootRarity.js`): a source's tier odds, the roll, the affix lines, the
//! Legendary records, the door's passes (procs, Exalted, curses, sockets, techniques), the corpse door, the won weapons'
//! sigils, and the card's words.
//!
//! The JS keeps the switch, the registries and the test seams as module state; here they are a [`Ladder`] the caller
//! builds and hands to every roll. The validators the item law reads live in `dfo_items::rarity`; this module reuses
//! them and the law's tables (`dfo_items::lawdata`). The ladder's own extra tables (the Legendary records' names, lore,
//! powers and families, the Rare flavours' retired marks, the dress classes) are `data/ladder.json`.

pub mod affix;
pub mod data;
pub mod fold;
pub mod mint;
pub mod show;
mod sigil;

use dfo_items::lawdata::LawData;
use dfo_items::{Item, ItemRules};
use serde_json::Value;

use crate::level_gate::{gate_level, legendary_gate, rare_gate};
use crate::shared::js;

pub use data::{LadderData, LegendaryRec};

/// Every tier, poorest first.
pub const RARITY_ORDER: [&str; 7] = ["common", "magic", "rare", "legendary", "aetheric", "artifact", "gilded"];
/// The tiers the ladder rolls.
pub const ROLLED_TIERS: [&str; 3] = ["magic", "rare", "legendary"];

/// A tier's rank, label, name colour and the native scroller's cell tint.
#[derive(Clone, Copy, Debug)]
pub struct Rarity {
    pub rank: usize,
    pub label: &'static str,
    pub colour: &'static str,
    pub tint: Option<[f64; 4]>,
}

const RARITIES: [Rarity; 7] = [
    Rarity { rank: 0, label: "Common", colour: "#e9e4d9", tint: None },
    Rarity { rank: 1, label: "Magic", colour: "#6f9ee8", tint: Some([0.22, 0.40, 0.80, 0.45]) },
    Rarity { rank: 2, label: "Rare", colour: "#e4c34f", tint: Some([0.80, 0.68, 0.18, 0.45]) },
    Rarity { rank: 3, label: "Legendary", colour: "#e07a2e", tint: Some([0.85, 0.42, 0.10, 0.50]) },
    Rarity { rank: 4, label: "Aetheric", colour: "#bfe8ff", tint: Some([0.62, 0.86, 1.00, 0.55]) },
    Rarity { rank: 5, label: "Artifact", colour: "#b57bee", tint: Some([0.60, 0.35, 0.85, 0.50]) },
    Rarity { rank: 6, label: "Gilded", colour: "#ff3b4a", tint: Some([1.00, 0.23, 0.29, 0.60]) },
];

/// `RARITIES[tier]`.
pub fn rarity(tier: &str) -> Option<&'static Rarity> {
    RARITY_ORDER.iter().position(|t| *t == tier).map(|i| &RARITIES[i])
}

/// `rarityOf(item)`: the tier a piece wears.
pub fn rarity_of(item: &Item) -> String {
    dfo_items::rarity::rarity_of(item)
}

/// `rarityRank(item)`.
pub fn rarity_rank(item: &Item) -> usize {
    rarity(&rarity_of(item)).map_or(0, |r| r.rank)
}

/// `CLOTHING_GROUPS`.
pub const CLOTHING_GROUPS: [&str; 2] = ["MensClothing", "WomensClothing"];
/// The record group the wardrobe's Legendaries name: either cut of clothing.
pub const GARMENT_RECORD_GROUP: &str = "Clothing";

/// `isGarment(item)`.
pub fn is_garment(item: &Item) -> bool {
    dfo_items::rarity::is_garment(item)
}

/// `enchanted(item)`: a non-empty `enchantments` or `customEnchantments`.
pub(crate) fn enchanted(item: &Item) -> bool {
    let length = |k: &str| match item.get(k) {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    length("enchantments") || length("customEnchantments")
}

/// `identified(item)`: an unenchanted piece always is; else its `isIdentified` mark.
pub fn identified(item: &Item) -> bool {
    !enchanted(item) || item.is_true("isIdentified")
}

/// The port's grading of DFU's nineteen dungeon kinds: the tier a pile in that kind rolls at.
pub const DUNGEON_RARITY_TIER: [f64; 19] =
    [9.0, 9.0, 6.0, 5.0, 15.0, 4.0, 4.0, 13.0, 14.0, 10.0, 7.0, 6.0, 5.0, 8.0, 18.0, 11.0, 18.0, 5.0, 3.0];
/// `dungeonRarityTier(dungeonType)`.
pub fn dungeon_rarity_tier(dungeon_type: f64) -> f64 {
    js::index_of(dungeon_type).and_then(|i| DUNGEON_RARITY_TIER.get(i as usize)).copied().unwrap_or(0.0)
}
/// A tavern's or a guild's treasure marker's tier.
pub const INTERIOR_RARITY_TIER: f64 = 4.0;
/// A monster of this level or over, or any Daedra, is a boss source.
pub const BOSS_LEVEL: f64 = 18.0;

/// The foe families by mobile type.
pub const FOE_FAMILIES: [(&str, &[i64]); 8] = [
    ("undead", &[15, 17, 18, 19, 23, 28, 30, 32, 33]),
    ("daedra", &[1, 22, 25, 26, 27, 29, 31, 35, 36, 37, 38]),
    ("dragon", &[34, 40]),
    ("beast", &[0, 2, 3, 4, 5, 6, 8, 9, 10, 11, 13, 14, 20, 41, 42]),
    ("brute", &[7, 12, 16, 21, 24]),
    ("caster", &[128, 129, 130, 131, 132, 133]),
    ("rogue", &[134, 135, 136, 137, 138, 139]),
    ("warrior", &[140, 141, 142, 143, 144, 145, 146]),
];

/// `foeFamily(mobileType)`: a foe's family, or `None`.
pub fn foe_family(mobile_type: Option<f64>) -> Option<&'static str> {
    let m = mobile_type.filter(|m| m.is_finite() && m.fract() == 0.0)?;
    FOE_FAMILIES.iter().find(|(_, l)| l.iter().any(|x| *x as f64 == m)).map(|(id, _)| *id)
}

/// A dungeon kind's family (DFRegion.DungeonTypes order).
pub const DUNGEON_FAMILY: [Option<&str>; 19] = [
    Some("undead"),
    Some("brute"),
    Some("warrior"),
    Some("rogue"),
    Some("daedra"),
    None,
    Some("beast"),
    Some("caster"),
    Some("undead"),
    Some("caster"),
    Some("beast"),
    Some("undead"),
    Some("beast"),
    Some("brute"),
    Some("dragon"),
    Some("warrior"),
    Some("daedra"),
    Some("beast"),
    Some("undead"),
];
/// `dungeonFamily(dungeonType)`.
pub fn dungeon_family(dungeon_type: f64) -> Option<&'static str> {
    js::index_of(dungeon_type).and_then(|i| DUNGEON_FAMILY.get(i as usize).copied().flatten())
}

/// How much a family's own records weigh against the rest in a pick from a source of that family.
pub const SIGNATURE_WEIGHT: f64 = 5.0;

/// One tier's threshold: per mille at tier 0, more per tier point, never over the cap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    pub base: f64,
    pub per_tier: f64,
    pub cap: f64,
}

/// A source's table of thresholds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights {
    pub magic: Weight,
    pub rare: Weight,
    pub legendary: Weight,
}

/// `RARITY_WEIGHTS`.
pub const RARITY_WEIGHTS: Weights = Weights {
    magic: Weight { base: 100.0, per_tier: 15.0, cap: 600.0 },
    rare: Weight { base: 15.0, per_tier: 6.0, cap: 260.0 },
    legendary: Weight { base: 1.0, per_tier: 1.2, cap: 45.0 },
};

/// `SOURCE_MULT[kind] ?? 1`.
pub fn source_mult(kind: &str) -> f64 {
    match kind {
        "pile" => 1.3,
        "boss" => 2.5,
        _ => 1.0,
    }
}

pub const LUCK_PCT_PER_POINT: f64 = 1.0;
pub const LUCK_MULT_MIN: f64 = 0.5;
pub const LUCK_MULT_MAX: f64 = 1.5;

/// `luckMult(luck)`: 1 at 50, 0.5 at 0, 1.5 at 100, held to those ends.
pub fn luck_mult(luck: f64) -> f64 {
    let l = f64::from(js::to_int32(luck));
    LUCK_MULT_MIN.max(LUCK_MULT_MAX.min(1.0 + ((l - 50.0) * LUCK_PCT_PER_POINT) / 100.0))
}

/// A loot source: what the JS spreads into `rarityChances` (luck and the finders' word are the roll's own).
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub kind: String,
    pub tier: f64,
    pub boss: bool,
    pub family: Option<String>,
    pub quality_mult: f64,
    pub weights: Option<Weights>,
    pub legendary_tier: Option<f64>,
    pub legendary_quality: Option<f64>,
    pub ladder: f64,
    pub roller_level: Option<f64>,
}

impl Default for Source {
    fn default() -> Self {
        Source {
            kind: "corpse".into(),
            tier: 0.0,
            boss: false,
            family: None,
            quality_mult: 1.0,
            weights: None,
            legendary_tier: None,
            legendary_quality: None,
            ladder: 1.0,
            roller_level: None,
        }
    }
}

/// `corpseSource(basics, entityLevel, mobileType)`: a foe's own level (else the entity's), boss for a Daedra or a
/// level of `BOSS_LEVEL` or more, and its family.
pub fn corpse_source(
    basics_level: Option<f64>,
    affinity: Option<&str>,
    entity_level: f64,
    mobile_type: Option<f64>,
) -> Source {
    let level = 1f64.max(f64::from(js::to_int32(basics_level.unwrap_or(entity_level))));
    let boss = affinity == Some("Daedra") || level >= BOSS_LEVEL;
    Source {
        kind: "corpse".into(),
        tier: level,
        boss,
        family: foe_family(mobile_type).map(String::from),
        ..Source::default()
    }
}

/// `pileSource(tier, boss)`.
pub fn pile_source(tier: f64, boss: bool) -> Source {
    Source { kind: "pile".into(), tier: 0f64.max(f64::from(js::to_int32(tier))), boss, ..Source::default() }
}

/// A champion's Legendary threshold two tiers more and a quarter again; its Magic and Rare at half.
pub const CHAMPION_SOURCE_TIER: f64 = 2.0;
pub const CHAMPION_SOURCE_QUALITY: f64 = 1.25;
pub const CHAMPION_SOURCE_LADDER: f64 = 0.5;

/// `championSource(source, qualityMult)`.
pub fn champion_source(source: &Source, quality_mult: f64) -> Source {
    Source {
        quality_mult,
        ladder: CHAMPION_SOURCE_LADDER,
        legendary_tier: Some(source.tier + CHAMPION_SOURCE_TIER),
        legendary_quality: Some(quality_mult * CHAMPION_SOURCE_QUALITY),
        ..source.clone()
    }
}

/// The three thresholds, per mille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chances {
    pub magic: f64,
    pub rare: f64,
    pub legendary: f64,
}

/// `rarityChances({...source, luck, find, rollerLevel})`: the thresholds for one source at one luck, the Legendary one
/// times `find` (never past Rare's), Rare and Legendary held by the level gate when a level is named.
pub fn rarity_chances(s: &Source, luck: f64, find: f64, roller_level: Option<f64>) -> Chances {
    let pos = |x: f64| x.is_finite() && x > 0.0;
    let kind_mult = if s.boss { source_mult("boss") } else { source_mult(&s.kind) };
    let mult = kind_mult * if pos(s.quality_mult) { s.quality_mult } else { 1.0 };
    let lk = luck_mult(luck);
    let at = |w: &Weight| js::max(0.0, js::min(w.cap, (w.base + w.per_tier * js::max(0.0, s.tier)) * mult * lk));
    let w = s.weights.unwrap_or(RARITY_WEIGHTS);
    let lad = if pos(s.ladder) { s.ladder } else { 1.0 };
    let magic = at(&w.magic) * lad;
    let rare = js::min(magic, at(&w.rare) * lad);
    let leg_at = |w: &Weight| {
        if s.legendary_tier.is_none() && s.legendary_quality.is_none() {
            return at(w);
        }
        let lt = s.legendary_tier.filter(|x| x.is_finite()).unwrap_or(s.tier);
        let lq = s.legendary_quality.filter(|x| pos(*x)).unwrap_or(1.0);
        js::max(0.0, js::min(w.cap, (w.base + w.per_tier * js::max(0.0, lt)) * (kind_mult * lq) * lk))
    };
    let legendary = js::min(rare, leg_at(&w.legendary) * if pos(find) { find } else { 1.0 });
    let Some(lv) = roller_level.and_then(gate_level) else {
        return Chances { magic, rare, legendary };
    };
    let rare_g = js::min(magic, rare * rare_gate(lv));
    Chances { magic, rare: rare_g, legendary: js::min(rare_g, legendary * legendary_gate(lv)) }
}

/// A unique find's mint: `rolls -> items`.
pub type FindMint<'a> = Box<dyn Fn(&mut dyn FnMut() -> f64) -> Vec<Item> + 'a>;

/// A registered unique find: an item no loot roll can produce, rolled once a list.
pub struct UniqueFind<'a> {
    pub id: String,
    pub min_tier: f64,
    pub weight: f64,
    pub weights: Option<Weight>,
    /// Rolled after the sockets' pass (`rollLateFinds`).
    pub late: bool,
    /// Rolled as the door's very last draw (`rollFinalFinds`).
    pub final_: bool,
    pub mint: FindMint<'a>,
}

/// `UNIQUE_WEIGHTS`.
pub const UNIQUE_WEIGHTS: Weight = Weight { base: 0.0, per_tier: 0.35, cap: 6.0 };

/// `uniqueFindChance(find, {kind, tier, boss, luck})`: per mille that a source yields this find.
pub fn unique_find_chance(find: &UniqueFind, s: &Source, luck: f64) -> f64 {
    if s.tier < find.min_tier {
        return 0.0;
    }
    let mult = if s.boss { source_mult("boss") } else { source_mult(&s.kind) };
    let l = f64::from(js::to_int32(luck));
    let luck_mod = (0f64.max(100f64.min(l)) - 50.0) * 0.02;
    let w = find.weights.unwrap_or(UNIQUE_WEIGHTS);
    js::max(0.0, js::min(w.cap, (w.base + w.per_tier * js::max(0.0, s.tier)) * mult * find.weight + luck_mod))
}

/// The world's graded gem find (`registerGemFind`): `(source, luck, rolls) -> items`.
pub type GemFind<'a> = Box<dyn Fn(&Source, f64, &mut dyn FnMut() -> f64) -> Vec<Item> + 'a>;

/// Per-tier chances, per mille (a tier the table leaves out is 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerTier {
    pub magic: f64,
    pub rare: f64,
    pub legendary: f64,
}

impl PerTier {
    /// `table[tier] ?? 0`.
    pub fn get(&self, tier: Option<&str>) -> f64 {
        match tier {
            Some("magic") => self.magic,
            Some("rare") => self.rare,
            Some("legendary") => self.legendary,
            _ => 0.0,
        }
    }
}

/// The chances the JS's test seams may change, at their shipped values by default.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    pub proc_per_mille: PerTier,
    pub technique_per_mille: PerTier,
    pub exalted_per_mille: f64,
    pub curse_in: f64,
    /// `_setSocketForTests`: every tier's socket chance, or the table.
    pub socket_per_mille: Option<f64>,
    /// `_setWeaponSocketsForTests`: `(first, more)` for every tier, or the tables.
    pub weapon_sockets: Option<(f64, f64)>,
    /// `_holdFinalFindsForTests`.
    pub final_finds_off: bool,
}

/// `PROC_PER_MILLE`.
pub const PROC_PER_MILLE: PerTier = PerTier { magic: 200.0, rare: 350.0, legendary: 0.0 };
pub const EXALTED_PER_MILLE: f64 = 100.0;
pub const CURSE_IN: f64 = 12.0;

/// `TECHNIQUE_PER_MILLE` (src/combat/technique/techniqueRoster.js).
pub fn technique_per_mille() -> PerTier {
    let get = |t: &str| {
        dfo_combat::technique::roster::TECHNIQUE_PER_MILLE.iter().find(|(k, _)| *k == t).map_or(0.0, |(_, v)| *v)
    };
    PerTier { magic: get("magic"), rare: get("rare"), legendary: get("legendary") }
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            proc_per_mille: PROC_PER_MILLE,
            technique_per_mille: technique_per_mille(),
            exalted_per_mille: EXALTED_PER_MILLE,
            curse_in: CURSE_IN,
            socket_per_mille: None,
            weapon_sockets: None,
            final_finds_off: false,
        }
    }
}

/// A crafting recipe as the ladder's names read it (`recipeById`): its kind and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub kind: String,
    pub name: String,
}

/// A reader of a piece that answers words.
pub type ItemWords<'a> = Box<dyn Fn(&Item) -> Vec<String> + 'a>;

/// An enchantment's name and its param's, by catalogue key.
pub type NameHook<'a> = Box<dyn Fn(&str, &Value) -> (String, String) + 'a>;
/// A crafted piece's recipe, by id.
pub type RecipeHook<'a> = Box<dyn Fn(&Value) -> Option<Recipe> + 'a>;
/// A piece's lore line.
pub type LoreHook<'a> = Box<dyn Fn(&Item) -> Option<String> + 'a>;
/// A record's power, by id.
pub type PowerHook<'a> = Box<dyn Fn(&str) -> Option<Value> + 'a>;

/// What the card's words read from systems this crate does not own.
#[derive(Default)]
pub struct Hooks<'a> {
    /// `enchantmentName(key)` and `enchantmentParamName(key, param)`.
    pub enchantment_names: Option<NameHook<'a>>,
    /// `recipeById(id)`.
    pub recipe: Option<RecipeHook<'a>>,
    /// `setSigilLines(item)` and `setLines(item)` (the sigil crate's, with the player's session).
    pub sigil_lines: Option<ItemWords<'a>>,
    pub set_lines: Option<ItemWords<'a>>,
    /// `registerAethericLore`.
    pub aetheric_lore: Option<LoreHook<'a>>,
    /// `registerGildedRecords`: a Gilded record's power and lore.
    pub gilded_power: Option<PowerHook<'a>>,
    pub gilded_lore: Option<LoreHook<'a>>,
}

/// The ladder's state: the item rules, the switches, the registries and the seams the JS keeps as module state.
pub struct Ladder<'a> {
    pub rules: &'a ItemRules,
    /// `lootRarityOn()`.
    pub on: bool,
    /// `survivalOn()`.
    pub survival: bool,
    /// `sigilOnline()`.
    pub sigil_online: bool,
    /// `rollerLevel()`: the registered or scoped level, `None` for none.
    pub roller_level: Option<f64>,
    /// Each registered finder's answer now (`registerLegendaryFind`).
    pub finders: Vec<f64>,
    pub unique_finds: Vec<UniqueFind<'a>>,
    pub gem_find: Option<GemFind<'a>>,
    /// `registerLegendary`: a mod's records after the port's.
    pub custom_legendaries: Vec<LegendaryRec>,
    pub tuning: Tuning,
    pub hooks: Hooks<'a>,
}

impl<'a> Ladder<'a> {
    /// The ladder as the client boots it: on, survival on, offline, no level, no registrations.
    pub fn new(rules: &'a ItemRules) -> Self {
        Ladder {
            rules,
            on: true,
            survival: true,
            sigil_online: false,
            roller_level: None,
            finders: Vec::new(),
            unique_finds: Vec::new(),
            gem_find: None,
            custom_legendaries: Vec::new(),
            tuning: Tuning::default(),
            hooks: Hooks::default(),
        }
    }

    /// `legendaryFindMult()`: the finders' product; nonsense answers count 1.
    pub fn legendary_find_mult(&self) -> f64 {
        self.finders.iter().filter(|v| v.is_finite() && **v > 0.0).product()
    }

    /// `rollRarity(source, rolls)`: one roll in [0, 1000) against the thresholds, highest tier first.
    pub fn roll_rarity(&self, s: &Source, luck: f64, find: f64, rolls: &mut dyn FnMut() -> f64) -> &'static str {
        let c = rarity_chances(s, luck, find, s.roller_level.or(self.roller_level));
        let r = rolls() * 1000.0;
        if r < c.legendary {
            "legendary"
        } else if r < c.rare {
            "rare"
        } else if r < c.magic {
            "magic"
        } else {
            "common"
        }
    }

    fn finds(
        &self,
        s: &Source,
        luck: f64,
        rolls: &mut dyn FnMut() -> f64,
        which: fn(&UniqueFind) -> bool,
    ) -> Vec<Item> {
        let mut out = Vec::new();
        for find in self.unique_finds.iter().filter(|f| which(f)) {
            let chance = unique_find_chance(find, s, luck);
            if chance > 0.0 && rolls() * 1000.0 < chance {
                out.extend((find.mint)(rolls));
            }
        }
        out
    }

    /// `rollUniqueFinds(source, rolls)`: every find that is neither late nor final.
    pub fn roll_unique_finds(&self, s: &Source, luck: f64, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
        self.finds(s, luck, rolls, |f| !f.late && !f.final_)
    }

    /// `rollLateFinds(source, rolls)`.
    pub fn roll_late_finds(&self, s: &Source, luck: f64, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
        self.finds(s, luck, rolls, |f| f.late && !f.final_)
    }

    /// `rollFinalFinds(source, rolls)`.
    pub fn roll_final_finds(&self, s: &Source, luck: f64, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
        if self.tuning.final_finds_off {
            return Vec::new();
        }
        self.finds(s, luck, rolls, |f| f.final_)
    }

    /// `allLegendaries()`: the port's records, then a mod's.
    pub fn all_legendaries(&self) -> impl Iterator<Item = &LegendaryRec> {
        LadderData::get().legendaries.iter().chain(self.custom_legendaries.iter())
    }

    /// `legendaryById(id)`.
    pub fn legendary_by_id(&self, id: &str) -> Option<&LegendaryRec> {
        self.all_legendaries().find(|l| l.id == id)
    }

    /// `foundAmong(id)`: where a record is found.
    pub fn found_among(&self, id: &str) -> Option<&str> {
        self.legendary_by_id(id).and_then(|r| r.found.as_deref())
    }

    /// `powerOf(id)`: the port's table's power, else the record's own, else a Gilded record's.
    pub fn power_of(&self, id: &str) -> Option<Value> {
        if let Some(p) = LadderData::get().powers.get(id) {
            return Some(p.clone());
        }
        if let Some(p) = self.legendary_by_id(id).and_then(|r| r.power.clone()) {
            return Some(p);
        }
        self.hooks.gilded_power.as_ref().and_then(|f| f(id))
    }

    /// `recordFitsGroup(rec, item)`.
    pub fn record_fits_group(rec: &LegendaryRec, item: &Item) -> bool {
        item.group() == Some(rec.group.as_str()) || (rec.group == GARMENT_RECORD_GROUP && is_garment(item))
    }

    /// `legendariesFor(item)`: the records a piece may become; a record that claims its templates shadows the rest.
    pub fn legendaries_for(&self, item: &Item) -> Vec<&LegendaryRec> {
        let ti = item.get("templateIndex").and_then(Value::as_f64);
        let pool: Vec<&LegendaryRec> = self
            .all_legendaries()
            .filter(|l| {
                Self::record_fits_group(l, item)
                    && l.templates.as_ref().is_none_or(|t| ti.is_some_and(|x| t.contains(&x)))
            })
            .collect();
        let claimed: Vec<&LegendaryRec> = pool.iter().copied().filter(|l| l.exclusive).collect();
        if claimed.is_empty() {
            pool
        } else {
            claimed
        }
    }

    /// `pickLegendary(pool, family, rolls)`: one roll; a family's own records weigh `SIGNATURE_WEIGHT` each.
    pub fn pick_legendary<'r>(
        &self,
        pool: &[&'r LegendaryRec],
        family: Option<&str>,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Option<&'r LegendaryRec> {
        let w: Vec<f64> = pool
            .iter()
            .map(|r| if family.is_some() && r.found.as_deref() == family { SIGNATURE_WEIGHT } else { 1.0 })
            .collect();
        let total: f64 = w.iter().sum();
        let mut r = rolls() * total;
        for (i, rec) in pool.iter().enumerate() {
            if r < w[i] {
                return Some(rec);
            }
            r -= w[i];
        }
        pool.last().copied()
    }

    /// `rarityEligible(item)`: a weapon that is no ammunition, armour, jewellery, or (the ladder on) a garment - never
    /// a quest's item, an artifact, a DFU magic item, a rolled, enchanted or worn piece, or one no slot takes.
    pub fn rarity_eligible(&self, item: &Item) -> bool {
        if item.truthy("questItem")
            || item.truthy("artifact")
            || item.truthy("magic")
            || item.truthy("rarity")
            || enchanted(item)
            || item.get("equipSlot").is_some_and(|v| !v.is_null())
        {
            return false;
        }
        if !self.rules.wearable(item, false) {
            return false;
        }
        if item.in_group("Weapons") {
            return !self.rules.is_ammunition(item);
        }
        if is_garment(item) {
            return self.on;
        }
        item.in_group("Armor") || item.in_group("Jewellery")
    }

    /// `garmentOnFeet(item)`: a garment worn on the feet.
    pub fn garment_on_feet(&self, item: &Item) -> bool {
        let empty: Vec<Option<Item>> = vec![None; dfo_items::equip::slot::COUNT];
        is_garment(item) && self.rules.equip_slot(&empty, item, false) == dfo_items::equip::slot::FEET
    }
}

/// `dressClassOf(item)`: a garment's dress class ('common', 'fine', 'religious'), or `None`.
pub fn dress_class_of(item: &Item) -> Option<&'static str> {
    if !is_garment(item) {
        return None;
    }
    let t = item.get("templateIndex").and_then(Value::as_f64)?;
    if t.fract() != 0.0 {
        return None;
    }
    LadderData::get().dress_class.get(&(t as i64)).map(String::as_str)
}

/// The law's enchantment type number by its catalogue key.
pub(crate) fn t(key: &str) -> f64 {
    LawData::get().t(key)
}
