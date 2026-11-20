//! The item generator (`src/systems/loot/loot.js`): LootTables' piles, ItemBuilder's random weapons, armour,
//! clothing, books, potions and magic items, the artifacts off MAGIC.DEF, a foe's and a pile's map, potion and recipe,
//! and the online pile's unlevelled gold.
//!
//! The JS module's registries are explicit state here: [`Gen`] holds the mods' custom rows, MAGIC.DEF, SPELLS.STD,
//! the book shelf and the switches; the handlers other systems hang on a pile or a foe are the caller's closures.
//! Every roll takes the caller's dice, so the same stream gives the same items as the JS.

use std::collections::HashMap;
use std::sync::OnceLock;

use dfo_items::armor::{ARMOR_CHAIN, ARMOR_LEATHER};
use dfo_items::inventory::{ARROW_TEMPLATE, GOLD_TEMPLATE};
use dfo_items::loot::ITEM_GROUP_NAME_BY_CLASS;
use dfo_items::rri::ClassKind;
use dfo_items::value::material_value;
use dfo_items::weapons::{weapon_max_damage, weapon_min_damage, HAND_WRAPS_TEMPLATE};
use dfo_items::{Item, ItemRules};
use dfo_magic::record::SpellRecord;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::shared::js;
use crate::themes::themed_ingredient_pool;

/// The plate band's first material (`ARMOR_MATERIAL.PLATE_BASE`, iron).
const PLATE_BASE: f64 = 0x200 as f64;

/// One LootChanceMatrix row (`LOOT_MATRICES[key]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[allow(non_snake_case)]
pub struct Matrix {
    pub MinGold: f64,
    pub MaxGold: f64,
    pub P1: f64,
    pub P2: f64,
    pub C1: f64,
    pub C2: f64,
    pub C3: f64,
    pub M1: f64,
    pub AM: f64,
    pub WP: f64,
    pub MI: f64,
    pub CL: f64,
    pub BK: f64,
    pub M2: f64,
    pub RL: f64,
}

/// The generator's constant tables (`data/gen-tables.json`, the JS's own, checked against the fixture's dump).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenTables {
    /// `LOOT_MATRICES`.
    pub matrices: HashMap<String, Matrix>,
    /// Roleplay & Realism: Items' `RRI_LOOT_MATRICES`.
    pub rri_matrices: HashMap<String, Matrix>,
    /// Roleplay & Realism: Items' `RRI_MOB_LOOT_KEYS`, by mobile type.
    pub rri_mob_keys: HashMap<String, String>,
    /// `ITEM_GROUPS`: the loot's twelve group lists.
    pub item_groups: HashMap<String, Vec<i64>>,
    /// `DUNGEON_LOOT_KEYS`: a dungeon type's pile key.
    pub dungeon_keys: Vec<String>,
    /// `CLOTHING_DYES`.
    pub clothing_dyes: Vec<f64>,
    /// `CLASSIC_RECIPE_KEYS`.
    pub recipe_keys: Vec<f64>,
    /// `WEAPONS_ENUM`, in order: the eighteen weapon slots' names and templates.
    pub weapons: Vec<(String, i64)>,
    /// `ARMOR_ENUM`'s eleven pieces.
    pub armor: Vec<i64>,
    /// `PILE_MAP_CHANCES`: keys J to O.
    pub pile_map_chances: Vec<f64>,
    /// The potion recipes: key, price and texture record (`potionRecipeByKey`).
    pub recipes: Vec<(f64, f64, Option<f64>)>,
    /// `ENEMY_BASICS[id].soulPts`, by mobile type.
    pub soul_pts: HashMap<String, f64>,
}

/// The JSON the tables are read from.
pub const GEN_TABLES_JSON: &str = include_str!("../data/gen-tables.json");

/// The generator's tables, read once.
pub fn tables() -> &'static GenTables {
    static T: OnceLock<GenTables> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(GEN_TABLES_JSON).expect("data/gen-tables.json is the fixture's table dump"))
}

/// One MAGIC.DEF row's enchantment.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Enchantment {
    #[serde(rename = "type")]
    pub kind: i64,
    pub param: i64,
}

/// One MAGIC.DEF record, as `readMagicDef` gives it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MagicTemplate {
    pub index: i64,
    pub name: String,
    /// 0 a regular magic item, 1 and 2 the artifacts.
    #[serde(rename = "type")]
    pub kind: i64,
    pub group: i64,
    pub group_index: i64,
    pub enchantments: Vec<Enchantment>,
    pub uses: f64,
    pub value: f64,
    pub material: f64,
}

/// The book shelf the loot's books draw from: the classic ids, and the prices the host read off their files.
#[derive(Clone, Debug, Default)]
pub struct Shelf {
    /// `BOOK_IDS`, in order.
    pub ids: Vec<f64>,
    /// `BookFile.Price` by id, where the host read it.
    pub prices: HashMap<i64, f64>,
}

/// A handler another system hangs on a pile or a foe's loot (`registerTabledLootHandler`, `registerEnemyLootExtra`):
/// it reads and grows the list on the roll's own dice.
pub type LootHandler<'a> = &'a mut dyn FnMut(&mut Vec<Item>, &mut dyn FnMut() -> f64);

/// A mod's override of `randomMaterial` or `randomArmorMaterial` (FormulaHelper's registry).
pub type MaterialOverride = fn(f64, &mut dyn FnMut() -> f64) -> f64;

/// The generator's state: what the JS keeps in module registries and mod settings.
#[derive(Clone, Debug)]
pub struct Gen {
    /// The item rules: the template book and Roleplay & Realism: Items' switches.
    pub rules: ItemRules,
    /// `customItemsForGroup(group)`: every mod's custom templates for a group, in registration order.
    pub customs: HashMap<String, Vec<i64>>,
    /// Roleplay & Realism: Items' `lootRebalance` (its own switch and `Enabled`).
    pub loot_rebalance: bool,
    /// Roleplay & Realism: Items' `conditionBasedPrices` (its own switch and `Enabled`).
    pub condition_based_prices: bool,
    /// `setMagicItemTemplates`: MAGIC.DEF, or `None` before it is read.
    pub magic: Option<Vec<MagicTemplate>>,
    /// `setSpellRecordsByIndex`: SPELLS.STD by index.
    pub spells: HashMap<i64, SpellRecord>,
    /// The book shelf.
    pub shelf: Shelf,
    /// `isOnlinePage()`.
    pub online: bool,
    /// `formulaOverride('randomMaterial')`.
    pub random_material_override: Option<MaterialOverride>,
    /// `formulaOverride('randomArmorMaterial')`.
    pub random_armor_material_override: Option<MaterialOverride>,
}

impl Gen {
    /// The generator as the client boots it before the files load: the given rules, no custom rows, no MAGIC.DEF.
    pub fn new(rules: ItemRules) -> Self {
        Gen {
            rules,
            customs: HashMap::new(),
            loot_rebalance: false,
            condition_based_prices: false,
            magic: None,
            spells: HashMap::new(),
            shelf: Shelf::default(),
            online: false,
            random_material_override: None,
            random_armor_material_override: None,
        }
    }
}

/// Who the loot is for: `{ level, gender }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    pub level: f64,
    pub female: bool,
}

/// `generateRandomLoot`'s options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootOpts {
    /// A flat multiplier over every item roll (not the gold); 1 is DFU's own rates.
    pub item_chance_scale: f64,
    /// The mobile type whose themed creature ingredients a roll reads.
    pub mobile_type: Option<i64>,
}

impl Default for LootOpts {
    fn default() -> Self {
        LootOpts { item_chance_scale: 1.0, mobile_type: None }
    }
}

/// Why a mint failed: the JS throws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MintError {
    /// A magic item subclass past the list.
    NoSubclass(i64),
    /// An artifact index past the list.
    NoArtifact(i64),
    /// No MAGIC.DEF registered.
    NoMagicDef,
}

/// `Dice100.SuccessRoll`: `floor(roll * 100) < chance`.
pub fn dice100(chance: f64, roll01: f64) -> bool {
    (roll01 * 100.0).floor() < chance
}

fn n(x: f64) -> Value {
    js::number(x)
}

fn item_of(pairs: &[(&str, Value)]) -> Item {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), v.clone());
    }
    Item(m)
}

/// `pick(list, rolls)`: one of the list, or `None` for an empty one (the draw is taken either way).
fn pick(list: &[i64], r: &mut dyn FnMut() -> f64) -> Option<i64> {
    let i = (r() * list.len() as f64).floor();
    list.get(i as usize).copied().filter(|_| i >= 0.0)
}

/// `MATERIALS_BY_MODIFIER`.
pub const MATERIALS_BY_MODIFIER: [f64; 10] = [64.0, 128.0, 10.0, 21.0, 13.0, 8.0, 5.0, 3.0, 2.0, 5.0];

/// The words Roleplay & Realism: Items' variant setters put before a name.
const MAIL_WORD: &str = "Mail ";
const FUR_WORD: &str = "Fur ";
const BRIGANDINE_WORD: &str = "Brigandine ";

impl Gen {
    fn customs_of(&self, group: &str) -> &[i64] {
        self.customs.get(group).map_or(&[], Vec::as_slice)
    }

    /// `ITEM_GROUPS[group]`.
    pub fn item_group(&self, group: &str) -> &[i64] {
        tables().item_groups.get(group).map_or(&[], Vec::as_slice)
    }

    /// `FormulaHelper.RandomMaterial`: a weapon or plate material by level.
    pub fn random_material(&self, level: f64, r: &mut dyn FnMut() -> f64) -> f64 {
        if let Some(o) = self.random_material_override {
            return o(level, r);
        }
        let mut lm = level - 10.0;
        lm *= if lm >= 0.0 { 2.0 } else { 4.0 };
        let rm = (r() * 256.0).floor();
        let mut combined = (lm + rm).clamp(0.0, 256.0);
        let mut material = 0usize;
        while material < MATERIALS_BY_MODIFIER.len() && MATERIALS_BY_MODIFIER[material] < combined {
            combined -= MATERIALS_BY_MODIFIER[material];
            material += 1;
        }
        material as f64
    }

    /// `RandomArmorMaterial`: leather, chain or a plate by level.
    pub fn random_armor_material(&self, level: f64, r: &mut dyn FnMut() -> f64) -> f64 {
        if let Some(o) = self.random_armor_material_override {
            return o(level, r);
        }
        let roll = 1.0 + (r() * 100.0).floor();
        if roll >= 70.0 {
            if roll >= 90.0 {
                return PLATE_BASE + self.random_material(level, r);
            }
            return ARMOR_CHAIN as f64;
        }
        ARMOR_LEATHER as f64
    }

    /// `weaponOfMaterial(templateIndex, material)`: SetItem's fresh weapon at a material, its condition minted.
    pub fn weapon_of_material(&self, template_index: i64, material: f64) -> Item {
        let material = if template_index == HAND_WRAPS_TEMPLATE { 0.0 } else { material };
        let t = self.rules.book.by_index(template_index as f64);
        let ti = Some(template_index as f64);
        let name = tables()
            .weapons
            .iter()
            .find(|(_, i)| *i == template_index)
            .map(|(k, _)| k.clone())
            .or_else(|| t.and_then(|t| t.name.clone()));
        let mut it = Item::default();
        if let Some(name) = name {
            it.set("name", Value::String(name));
        }
        it.set_num("templateIndex", template_index as f64);
        it.set("group", "Weapons".into());
        it.set_num("material", material);
        it.set_num("flags", 0.0);
        it.set_num("value", t.map_or(1.0, |t| material_value(t.base_price, Some(material))));
        it.set_num("minDamage", weapon_min_damage(ti, &self.rules.rri) as f64);
        it.set_num("maxDamage", weapon_max_damage(ti, &self.rules.rri) as f64);
        self.rules.mint_condition(&mut it);
        it
    }

    /// `createWeapon(templateIndex, material, rolls)`: the arrow's arm (a stack of 1-20, unworn) or the melee one.
    pub fn create_weapon(&self, template_index: i64, material: f64, r: &mut dyn FnMut() -> f64) -> Item {
        if template_index != ARROW_TEMPLATE {
            return self.weapon_of_material(template_index, material);
        }
        let t = self.rules.book.by_index(ARROW_TEMPLATE as f64);
        let probe =
            item_of(&[("group", "Weapons".into()), ("templateIndex", n(ARROW_TEMPLATE as f64)), ("material", n(0.0))]);
        let stack = 1.0 + (r() * 20.0).floor();
        item_of(&[
            ("group", "Weapons".into()),
            ("name", Value::String(t.and_then(|t| t.name.clone()).unwrap_or_else(|| "Arrow".into()))),
            ("templateIndex", n(ARROW_TEMPLATE as f64)),
            ("material", n(0.0)),
            ("flags", n(0.0)),
            ("stackCount", n(stack)),
            ("maxCondition", n(t.map_or(0.0, |t| t.hit_points))),
            ("currentCondition", n(0.0)),
            ("value", n(self.rules.item_base_value(&probe))),
        ])
    }

    /// `createRandomWeapon(playerLevel, rolls)`: uniform over the nineteen weapon slots and the mods' custom weapons;
    /// the material is drawn for every slot, the arrow's thrown away.
    pub fn create_random_weapon(&self, level: f64, r: &mut dyn FnMut() -> f64) -> Item {
        let customs = self.customs_of("Weapons");
        let gi = (r() * (19 + customs.len()) as f64).floor() as usize;
        let material = self.random_material(level, r);
        if gi >= 19 {
            let mut it = self.create_weapon(customs.get(gi - 19).copied().unwrap_or(-1), material, r);
            it.set("group", "Weapons".into());
            return it;
        }
        if gi == 18 {
            return self.create_weapon(ARROW_TEMPLATE, 0.0, r);
        }
        let ti = tables().weapons.get(gi).map_or(-1, |(_, i)| *i);
        self.create_weapon(ti, material, r)
    }

    /// `rriVariantFields(item)`: the fields Roleplay & Realism: Items' variant setter writes on a fresh piece of one
    /// of its armour classes, or `None`.
    fn rri_variant_fields(&self, item: &Item) -> Option<Map<String, Value>> {
        let cls = self.rules.rri.class(item.template_index())?;
        let raw = item.num("material").unwrap_or(0.0);
        let msg = item.num("message").unwrap_or(0.0);
        let name = item.str("name").unwrap_or("").to_string();
        let mut out = Map::new();
        match cls.kind {
            ClassKind::Chain => {
                if raw >= PLATE_BASE {
                    out.insert("name".into(), Value::String(format!("{MAIL_WORD}{name}")));
                }
            }
            ClassKind::Light => {
                let chain = ARMOR_CHAIN as f64;
                let word = if raw == chain || (raw == 0.0 && msg == 1.0) {
                    FUR_WORD
                } else if raw >= PLATE_BASE {
                    BRIGANDINE_WORD
                } else {
                    ""
                };
                if raw == chain {
                    out.insert("material".into(), n(ARMOR_LEATHER as f64));
                    out.insert("message".into(), n(1.0));
                    let stored = match item.num("weightInKg") {
                        Some(w) if w.is_finite() => w,
                        _ => self.rules.book.by_index(cls.index as f64).map_or(0.0, |t| t.base_weight),
                    };
                    out.insert("weightInKg".into(), n(if cls.index == 520 { stored - 2.0 } else { stored }));
                }
                if !word.is_empty() {
                    out.insert("name".into(), Value::String(format!("{word}{name}")));
                }
            }
            ClassKind::Weapon { .. } => return None,
        }
        Some(out)
    }

    /// `rriStoredWeight(item)`: the weight the fur fold stored, for a piece folded before the field was written.
    fn rri_stored_weight(&self, item: &Item) -> Option<f64> {
        let cls = self.rules.rri.class(item.template_index())?;
        let ti = item.template_index()?;
        if !item.in_group("Armor") || item.num("message") != Some(1.0) || ti < 520.0 {
            return None;
        }
        let base = self.rules.book.by_index(cls.index as f64)?.base_weight;
        Some(if ti == 520.0 { base - 2.0 } else { base })
    }

    /// `setItemFields(item)`: SetItem's name and value, and the mod class's variant writes once.
    pub fn set_item_fields(&self, item: &Item) -> Item {
        let mut named = item.clone();
        if !named.has("name") {
            match self.rules.book.of(item.template_index()).and_then(|t| t.name.clone()) {
                Some(name) => named.set("name", Value::String(name)),
                None => {
                    named.0.remove("name");
                }
            }
        }
        if named.is_template(HAND_WRAPS_TEMPLATE) {
            named.set_num("material", 0.0);
        }
        let variant = if named.truthy("rriVariant") { None } else { self.rri_variant_fields(&named) };
        let legacy_weight = if named.truthy("rriVariant") && !named.num("weightInKg").is_some_and(f64::is_finite) {
            self.rri_stored_weight(&named)
        } else {
            None
        };
        let value = self.rules.item_value_of(&named);
        let mut out = named;
        if let Some(v) = variant {
            for (k, x) in v {
                out.set(&k, x);
            }
            out.set("rriVariant", Value::Bool(true));
        }
        if let Some(w) = legacy_weight {
            out.set_num("weightInKg", w);
        }
        out.set_num("value", value);
        out
    }

    /// `createRandomArmor(playerLevel, rolls)`: uniform over the eleven pieces and the mods' custom armour, at
    /// RandomArmorMaterial.
    pub fn create_random_armor(&self, level: f64, r: &mut dyn FnMut() -> f64) -> Item {
        let customs = self.customs_of("Armor");
        let pieces = &tables().armor;
        let i = (r() * (pieces.len() + customs.len()) as f64).floor() as usize;
        let piece = if i < pieces.len() { pieces[i] } else { customs.get(i - pieces.len()).copied().unwrap_or(-1) };
        let material = self.random_armor_material(level, r);
        let it = item_of(&[("group", "Armor".into()), ("templateIndex", n(piece as f64)), ("material", n(material))]);
        self.set_item_fields(&it)
    }

    /// `createRandomOfGroup(group, rolls)`: a uniform template of one of the loot's groups, bare.
    pub fn create_random_of_group(&self, group: &str, r: &mut dyn FnMut() -> f64) -> Item {
        let mut it = item_of(&[("group", group.into())]);
        if let Some(ti) = pick(self.item_group(group), r) {
            it.set_num("templateIndex", ti as f64);
        }
        it
    }

    /// `createRandomClothing(gender, rolls)`: a template of the gender's group, a dye, then a variant.
    pub fn create_random_clothing(&self, female: bool, r: &mut dyn FnMut() -> f64) -> Item {
        let group = if female { "WomensClothing" } else { "MensClothing" };
        let ti = pick(self.item_group(group), r);
        let dyes = &tables().clothing_dyes;
        let d = (r() * dyes.len() as f64).floor() as usize;
        let variants = ti.and_then(|i| self.rules.book.by_index(i as f64)).and_then(|t| t.variants).unwrap_or(0.0);
        let variant = (r() * variants).floor();
        let mut it = item_of(&[("group", group.into())]);
        if let Some(ti) = ti {
            it.set_num("templateIndex", ti as f64);
        }
        if let Some(&dye) = dyes.get(d) {
            it.set_num("dye", dye);
        }
        it.set_num("variant", variant);
        it
    }

    /// `bookValue(id)`: the book file's price, or the template's where the host read none.
    pub fn book_value(&self, id: f64) -> f64 {
        let key = if id == 10000.0 { 5.0 } else { id };
        if let Some(&p) = js::index_of(key).and_then(|k| self.shelf.prices.get(&k)) {
            return p;
        }
        self.rules.book.by_index(BOOK_TEMPLATE as f64).map_or(0.0, |t| t.base_price)
    }

    /// `createRandomBook(rolls)`: the book's id, then its variant, then its file's price.
    pub fn create_random_book(&self, r: &mut dyn FnMut() -> f64) -> Item {
        let ids = &self.shelf.ids;
        let i = (r() * ids.len() as f64).floor() as usize;
        let message = ids.get(i).copied();
        let t = self.rules.book.by_index(BOOK_TEMPLATE as f64);
        let variant = (r() * t.and_then(|t| t.variants).unwrap_or(0.0)).floor();
        let mut it = item_of(&[("group", "Books".into()), ("templateIndex", n(BOOK_TEMPLATE as f64))]);
        if let Some(name) = t.and_then(|t| t.name.clone()) {
            it.set("name", Value::String(name));
        }
        if let Some(m) = message {
            it.set_num("message", m);
        }
        it.set_num("variant", variant);
        it.set_num("value", message.map_or(f64::NAN, |m| self.book_value(m)));
        self.rules.mint_condition(&mut it);
        it
    }

    /// `generateRandomLoot(matrix, who, rolls, opts)`: LootTables.GenerateRandomLoot's flow - the gold, then each
    /// category's halving ladder.
    pub fn generate_random_loot(&self, m: &Matrix, who: Who, r: &mut dyn FnMut() -> f64, opts: LootOpts) -> Vec<Item> {
        let mut items = Vec::new();
        let level = f64::from(js::to_int32(who.level).max(1));
        let gold = (m.MinGold + (r() * (m.MaxGold + 1.0 - m.MinGold)).floor()) * level;
        if gold > 0.0 {
            items.push(self.gold_stack(gold));
        }
        let scale = opts.item_chance_scale;
        let halving = |items: &mut Vec<Item>,
                       r: &mut dyn FnMut() -> f64,
                       chance: f64,
                       make: &mut dyn FnMut(&mut dyn FnMut() -> f64) -> Option<Item>| {
            let mut c = chance * scale;
            while dice100(c.trunc(), r()) {
                if let Some(it) = make(r) {
                    let mut it = self.set_item_fields(&it);
                    self.rules.mint_condition(&mut it);
                    items.push(it);
                }
                c *= 0.5;
            }
        };
        halving(&mut items, r, m.WP, &mut |r| Some(self.create_random_weapon(level, r)));
        halving(&mut items, r, m.AM, &mut |r| Some(self.create_random_armor(level, r)));
        for (chance, group, tier) in [
            (m.C1 * level, "CreatureIngredients1", "C1"),
            (m.C2 * level, "CreatureIngredients2", "C2"),
            (m.C3, "CreatureIngredients3", "C3"),
        ] {
            let pool = themed_ingredient_pool(opts.mobile_type, tier, self.item_group(group));
            halving(&mut items, r, chance, &mut |r| {
                if pool.is_empty() {
                    return None;
                }
                let ti = pick(&pool, r)?;
                Some(item_of(&[("group", group.into()), ("templateIndex", n(ti as f64))]))
            });
        }
        for (chance, group) in [
            (m.P1 * level, "PlantIngredients1"),
            (m.P2 * level, "PlantIngredients2"),
            (m.M1, "MiscellaneousIngredients1"),
            (m.M2, "MiscellaneousIngredients2"),
        ] {
            halving(&mut items, r, chance, &mut |r| Some(self.create_random_of_group(group, r)));
        }
        if self.magic.is_some() {
            halving(&mut items, r, m.MI, &mut |r| self.create_regular_magic_item(level, who.female, r, -1).ok());
        }
        halving(&mut items, r, m.CL, &mut |r| Some(self.create_random_clothing(who.female, r)));
        halving(&mut items, r, m.BK, &mut |r| Some(self.create_random_book(r)));
        halving(&mut items, r, m.RL, &mut |r| Some(self.create_random_of_group("ReligiousItems", r)));
        items
    }

    /// `goldStack(n)`: a pile of gold, worth its own count.
    pub fn gold_stack(&self, count: f64) -> Item {
        let name = self
            .rules
            .book
            .by_index(GOLD_TEMPLATE as f64)
            .and_then(|t| t.name.clone())
            .unwrap_or_else(|| "Gold Pieces".into());
        item_of(&[
            ("group", "Currency".into()),
            ("templateIndex", n(GOLD_TEMPLATE as f64)),
            ("name", Value::String(name)),
            ("value", n(1.0)),
            ("stackCount", n(count)),
        ])
    }

    /// `magicItemBase`: the group off the template's group byte, then that group's minter.
    fn magic_item_base(&self, group: i64, level: f64, female: bool, r: &mut dyn FnMut() -> f64) -> Item {
        const G0: [i64; 7] = [2, 3, 6, 10, 12, 14, 25];
        const G1: [i64; 5] = [2, 3, 6, 12, 25];
        let gid = match group {
            0 => G0.get((r() * 7.0).floor() as usize).copied().unwrap_or(-1),
            1 => G1.get((r() * 5.0).floor() as usize).copied().unwrap_or(-1),
            _ => 3,
        };
        match gid {
            3 => {
                let mut base = self.create_random_weapon(level, r);
                while base.str("name") == Some("Arrow") {
                    base = self.create_random_weapon(level, r);
                }
                base
            }
            2 => self.create_random_armor(level, r),
            6 | 12 => self.create_random_clothing(female, r),
            10 => self.create_random_of_group("ReligiousItems", r),
            14 => self.create_random_of_group("Gems", r),
            _ => self.create_random_of_group("Jewellery", r),
        }
    }

    /// `createRegularMagicItem(templates, playerLevel, gender, rolls, chosenItem)`: a MAGIC.DEF regular row (`chosen`
    /// -1 for a random one) on a base off its group byte; a power that works worn takes a base a slot takes. The
    /// value is the enchantments' sum.
    pub fn create_regular_magic_item(
        &self,
        level: f64,
        female: bool,
        r: &mut dyn FnMut() -> f64,
        chosen: i64,
    ) -> Result<Item, MintError> {
        let templates = self.magic.as_deref().ok_or(MintError::NoMagicDef)?;
        let regular: Vec<&MagicTemplate> = templates.iter().filter(|t| t.kind == 0).collect();
        if chosen > regular.len() as i64 {
            return Err(MintError::NoSubclass(chosen));
        }
        let chosen = if chosen == -1 { (r() * regular.len() as f64).floor() as i64 } else { chosen };
        let magic = usize::try_from(chosen).ok().and_then(|i| regular.get(i)).ok_or(MintError::NoSubclass(chosen))?;
        let enchantments: Vec<Enchantment> = magic.enchantments.iter().copied().filter(|e| e.kind != -1).collect();
        let mut base = self.magic_item_base(magic.group, level, female, r);
        if powers_need_wearing(&enchantments) {
            let mut i = 1;
            while i < MAGIC_BASE_DRAWS && !self.wearable(&base) {
                base = self.magic_item_base(magic.group, level, female, r);
                i += 1;
            }
            if !self.wearable(&base) {
                base = self.create_random_armor(level, r);
            }
        }
        let mut out = base;
        out.set("name", Value::String(magic.name.clone()));
        out.set("magic", Value::Bool(true));
        out.set("enchantments", enchantments_value(&enchantments));
        out.set_num("value", self.legacy_enchantment_value(&enchantments));
        out.set_num("maxCondition", magic.uses);
        out.set_num("currentCondition", magic.uses);
        Ok(out)
    }

    /// `wearableItem(item)`: a slot on an empty table takes it.
    pub fn wearable(&self, item: &Item) -> bool {
        self.rules.wearable(item, false)
    }

    /// `legacyEnchantmentValue(enchantments)`: ItemBuilder's closing value sum - a cast at ten times its classic
    /// casting cost, a bound soul at its points, the rest at the catalogue's cost.
    pub fn legacy_enchantment_value(&self, enchantments: &[Enchantment]) -> f64 {
        let mut value = 0.0;
        for e in enchantments {
            if e.kind == -1 || e.kind >= 16 {
                continue;
            }
            if (0..=2).contains(&e.kind) {
                value += self
                    .spells
                    .get(&e.param)
                    .map_or(0.0, |s| 10.0 * dfo_magic::cost::classic_casting_cost(s, None, self.online));
            } else if e.kind == 15 {
                value += tables().soul_pts.get(&e.param.to_string()).copied().unwrap_or(0.0);
            } else {
                let name = ENCHANTMENT_TYPE_NAMES.get(e.kind as usize).copied().unwrap_or("");
                let param = if NO_PARAM_VALUE_TYPES.contains(&e.kind) { None } else { Some(n(e.param as f64)) };
                value += dfo_items::enchant::enchantment_cost(name, param.as_ref()).unwrap_or(0.0);
            }
        }
        value
    }

    /// `createArtifact(templates, artifactIndex, { gender })`: SetArtifact over MAGIC.DEF's artifact rows.
    pub fn create_artifact(&self, artifact_index: i64, female: bool) -> Result<Item, MintError> {
        let templates = self.magic.as_deref().ok_or(MintError::NoMagicDef)?;
        let magic = usize::try_from(artifact_index)
            .ok()
            .and_then(|i| templates.iter().filter(|t| t.kind == 1 || t.kind == 2).nth(i))
            .ok_or(MintError::NoArtifact(artifact_index))?;
        let group = usize::try_from(magic.group).ok().and_then(|g| ITEM_GROUP_NAME_BY_CLASS.get(g)).copied();
        let ti = group.and_then(|g| {
            let (_, list) = self.rules.book.groups.iter().find(|(name, _)| name == g)?;
            usize::try_from(magic.group_index).ok().and_then(|j| list.get(j)).copied()
        });
        let material = if magic.group == 2 { PLATE_BASE + magic.material } else { magic.material };
        let (archive, record) = artifact_texture_indices(artifact_index, female);
        let mut it = Item::default();
        if let Some(g) = group {
            it.set("group", g.into());
        }
        if let Some(ti) = ti {
            it.set_num("templateIndex", ti as f64);
        }
        it.set("name", Value::String(magic.name.clone()));
        it.set("magic", Value::Bool(true));
        it.set("artifact", Value::Bool(true));
        it.set("isIdentified", Value::Bool(true));
        it.set_num("artifactIndexBitfield", f64::from((js::to_int32(artifact_index as f64) << 1) | 1));
        it.set_num("material", material);
        let ench: Vec<Enchantment> = magic.enchantments.iter().copied().filter(|e| e.kind != -1).collect();
        it.set("enchantments", enchantments_value(&ench));
        it.set_num("maxCondition", magic.uses);
        it.set_num("currentCondition", magic.uses);
        for k in ["playerTextureArchive", "worldTextureArchive"] {
            it.set_num(k, archive);
        }
        for k in ["playerTextureRecord", "worldTextureRecord"] {
            it.set_num(k, record);
        }
        it.set_num("value", magic.value);
        Ok(it)
    }

    /// `lootMatrix(key)`: the key's row - Roleplay & Realism: Items' table while its rebalance is on - or `'-'`'s.
    pub fn loot_matrix(&self, key: &str) -> Matrix {
        let t = tables();
        let table = if self.loot_rebalance { &t.rri_matrices } else { &t.matrices };
        table.get(key).or_else(|| table.get("-")).copied().unwrap_or_default()
    }

    /// `enemyLootTableKey(mobileType, key)`: the key a mobile rolls with.
    pub fn enemy_loot_table_key(&self, mobile_type: i64, key: &str) -> String {
        if self.loot_rebalance {
            if let Some(k) = tables().rri_mob_keys.get(&mobile_type.to_string()) {
                return k.clone();
            }
        }
        key.to_string()
    }

    /// `generateItems(lootTableKey, who, rolls, opts)`.
    pub fn generate_items(&self, key: &str, who: Who, r: &mut dyn FnMut() -> f64, opts: LootOpts) -> Vec<Item> {
        self.generate_random_loot(&self.loot_matrix(key), who, r, opts)
    }

    /// `createPotion(recipeKey)`: a bottle carrying the key, at the recipe's price and icon.
    pub fn create_potion(&self, recipe_key: f64) -> Item {
        let mut it = item_of(&[
            ("group", "UselessItems1".into()),
            ("templateIndex", n(POTION_TEMPLATE_INDEX as f64)),
            ("potionRecipeKey", n(recipe_key)),
        ]);
        match recipe_of(recipe_key) {
            None => {
                let v = self.rules.item_base_value(&it);
                it.set_num("value", v);
            }
            Some((price, record)) => {
                it.set_num("value", price);
                it.set_num("worldTextureRecord", record.unwrap_or(POTION_DEFAULT_TEXTURE_RECORD));
            }
        }
        self.rules.mint_condition(&mut it);
        it
    }

    /// `createRandomPotion(rolls)`: one of the classic recipes.
    pub fn create_random_potion(&self, r: &mut dyn FnMut() -> f64) -> Item {
        let keys = &tables().recipe_keys;
        let k = keys.get((r() * keys.len() as f64).floor() as usize).copied().unwrap_or(f64::NAN);
        self.create_potion(k)
    }

    /// `randomlyAddMap(chance, items, rolls)`: a dungeon map on a Dice100 success.
    pub fn randomly_add_map(&self, chance: f64, items: &mut Vec<Item>, r: &mut dyn FnMut() -> f64) -> Option<Item> {
        if !dice100(chance, r()) {
            return None;
        }
        let mut map = item_of(&[("group", "MiscItems".into()), ("templateIndex", n(MAP_TEMPLATE_INDEX as f64))]);
        let v = self.rules.item_base_value(&map);
        map.set_num("value", v);
        self.rules.mint_condition(&mut map);
        items.push(map.clone());
        Some(map)
    }

    /// `randomlyAddPotion(chance, items, rolls)`.
    pub fn randomly_add_potion(&self, chance: f64, items: &mut Vec<Item>, r: &mut dyn FnMut() -> f64) -> Option<Item> {
        if !dice100(chance, r()) {
            return None;
        }
        let p = self.create_random_potion(r);
        items.push(p.clone());
        Some(p)
    }

    /// `randomlyAddPotionRecipe(chance, items, rolls)`: a recipe sheet priced by the potion it teaches.
    pub fn randomly_add_potion_recipe(
        &self,
        chance: f64,
        items: &mut Vec<Item>,
        r: &mut dyn FnMut() -> f64,
    ) -> Option<Item> {
        if !dice100(chance, r()) {
            return None;
        }
        let keys = &tables().recipe_keys;
        let key = keys.get((r() * keys.len() as f64).floor() as usize).copied().unwrap_or(f64::NAN);
        let mut row = item_of(&[
            ("group", "MiscItems".into()),
            ("templateIndex", n(POTION_RECIPE_TEMPLATE_INDEX as f64)),
            ("potionRecipeKey", n(key)),
        ]);
        let v = recipe_of(key).map_or_else(|| self.rules.item_base_value(&row), |(p, _)| p);
        row.set_num("value", v);
        self.rules.mint_condition(&mut row);
        items.push(row.clone());
        Some(row)
    }

    /// `addEnemyLootExtras(items, basics, rolls)`: EnemyEntity's tail - the map, then for a foe with a loot table
    /// the potion, the recipe and the port's own extras (`extras`, in registration order).
    pub fn add_enemy_loot_extras(
        &self,
        items: &mut Vec<Item>,
        basics: &EnemyLootBasics,
        r: &mut dyn FnMut() -> f64,
        extras: &mut [LootHandler<'_>],
    ) {
        self.randomly_add_map(basics.map_chance, items, r);
        if basics.loot_table_key.as_deref().is_some_and(|k| !k.is_empty() && k != "-") {
            self.randomly_add_potion(3.0, items, r);
            self.randomly_add_potion_recipe(2.0, items, r);
            for f in extras.iter_mut() {
                f(items, r);
            }
        }
    }

    /// `addPileLootExtras(items, lootTableKey, rolls, opts)`: online the gold unlevelled, keys J to O's map, potion
    /// and recipe, then the pile's subscribers for any key but `'-'` - Roleplay & Realism: Items' condition roll
    /// first, then `handlers` in registration order.
    pub fn add_pile_loot_extras(
        &self,
        items: &mut Vec<Item>,
        key: &str,
        r: &mut dyn FnMut() -> f64,
        level: f64,
        online: bool,
        handlers: &mut [LootHandler<'_>],
    ) {
        if key.is_empty() {
            return;
        }
        if online {
            unlevel_pile_gold(items, level);
        }
        let alphabet = f64::from(key.encode_utf16().next().unwrap_or(0)) - 64.0;
        if (10.0..=15.0).contains(&alphabet) {
            let chance = tables().pile_map_chances.get(alphabet as usize - 10).copied().unwrap_or(0.0);
            self.randomly_add_map(chance, items, r);
            self.randomly_add_potion(4.0, items, r);
            self.randomly_add_potion_recipe(2.0, items, r);
        }
        if key != "-" {
            if self.condition_based_prices {
                random_condition_loot_items(items, r);
            }
            for f in handlers.iter_mut() {
                f(items, r);
            }
        }
    }
}

/// What `addEnemyLootExtras` reads off a foe's basics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnemyLootBasics {
    /// `mapChance` (0 when absent).
    pub map_chance: f64,
    /// `lootTableKey`: `None` or `'-'` is no table.
    pub loot_table_key: Option<String>,
}

/// `randomConditionLootItems(items, rolls)`: Roleplay & Realism: Items wears a pile's armour, weapons and books to
/// 20-75%, and marks the condition it was found at.
pub fn random_condition_loot_items(items: &mut [Item], r: &mut dyn FnMut() -> f64) {
    for it in items.iter_mut() {
        if (it.in_group("Armor") || it.in_group("Weapons") || it.in_group("Books")) && !it.truthy("artifact") {
            let m = 0.2 + r() * (0.75 - 0.2);
            let c = (it.num("maxCondition").unwrap_or(0.0) * m).trunc();
            it.set_num("currentCondition", c);
            it.set_num("foundCondition", c);
        }
    }
}

/// `unlevelPileGold(items, level)`: online a pile's gold divided back by the level, never under one piece.
pub fn unlevel_pile_gold(items: &mut [Item], level: f64) {
    let t = level.trunc();
    let by = if t.is_nan() || t == 0.0 { 1.0 } else { t }.max(1.0);
    for it in items.iter_mut() {
        if it.in_group("Currency") {
            let c = (it.num("stackCount").unwrap_or(0.0) / by).trunc().max(1.0);
            it.set_num("stackCount", c);
        }
    }
}

/// `powersNeedWearing(rows)`: a row that does not work off the body (no Used payload).
pub fn powers_need_wearing(rows: &[Enchantment]) -> bool {
    rows.iter().any(|e| !works_unworn(e.kind))
}

/// `worksUnworn(e)`: the enchantment types whose payload includes Used (Cast When Used, Health Leech, the artifacts').
pub fn works_unworn(kind: i64) -> bool {
    matches!(kind, 0 | 21 | 26)
}

/// `MAGIC_BASE_DRAWS`: the draws a held power's base takes before the stream is called dead.
pub const MAGIC_BASE_DRAWS: i32 = 64;

/// ENCHANTMENT_TYPES by value (0..26).
pub const ENCHANTMENT_TYPE_NAMES: [&str; 27] = [
    "CastWhenUsed",
    "CastWhenHeld",
    "CastWhenStrikes",
    "ExtraSpellPts",
    "PotentVs",
    "RegensHealth",
    "VampiricEffect",
    "IncreasedWeightAllowance",
    "RepairsObjects",
    "AbsorbsSpells",
    "EnhancesSkill",
    "FeatherWeight",
    "StrengthensArmor",
    "ImprovesTalents",
    "GoodRepWith",
    "SoulBound",
    "ItemDeteriorates",
    "UserTakesDamage",
    "VisionProblems",
    "WalkingProblems",
    "LowDamageVs",
    "HealthLeech",
    "BadReactionsFrom",
    "ExtraWeight",
    "WeakensArmor",
    "BadRepWith",
    "SpecialArtifactEffect",
];

/// The types the value sum reads at their first param (RepairsObjects, AbsorbsSpells, EnhancesSkill,
/// FeatherWeight, StrengthensArmor).
const NO_PARAM_VALUE_TYPES: [i64; 5] = [8, 9, 10, 11, 12];

fn enchantments_value(rows: &[Enchantment]) -> Value {
    Value::Array(
        rows.iter()
            .map(|e| {
                let mut m = Map::new();
                m.insert("type".into(), n(e.kind as f64));
                m.insert("param".into(), n(e.param as f64));
                Value::Object(m)
            })
            .collect(),
    )
}

/// `potionRecipeByKey(key)`: the recipe's price and texture record.
fn recipe_of(key: f64) -> Option<(f64, Option<f64>)> {
    tables().recipes.iter().find(|(k, _, _)| *k == key).map(|(_, p, t)| (*p, *t))
}

/// Books.Book0..3's one template.
pub const BOOK_TEMPLATE: i64 = 277;
/// MiscItems.Map.
pub const MAP_TEMPLATE_INDEX: i64 = 287;
/// MiscItems' potion recipe.
pub const POTION_RECIPE_TEMPLATE_INDEX: i64 = 278;
/// UselessItems1's glass bottle, the potion.
pub const POTION_TEMPLATE_INDEX: i64 = 83;
/// `POTION_DEFAULT_TEXTURE_RECORD`.
pub const POTION_DEFAULT_TEXTURE_RECORD: f64 = 11.0;

/// `ITEM_IDENTIFIED_MASK` and `ITEM_ARTIFACT_MASK`: the classic flags word's two bits.
pub const ITEM_IDENTIFIED_MASK: i64 = 0x20;
pub const ITEM_ARTIFACT_MASK: i64 = 0x800;

/// `ARTIFACT_SUB_TYPE_NAMES`: ArtifactsSubTypes by name, in value order.
pub const ARTIFACT_SUB_TYPE_NAMES: [(&str, i64); 24] = [
    ("None", -1),
    ("Masque_of_Clavicus", 0),
    ("Mehrunes_Razor", 1),
    ("Mace_of_Molag_Bal", 2),
    ("Hircine_Ring", 3),
    ("Sanguine_Rose", 4),
    ("Oghma_Infinium", 5),
    ("Wabbajack", 6),
    ("Ring_of_Namira", 7),
    ("Skull_of_Corruption", 8),
    ("Azuras_Star", 9),
    ("Volendrung", 10),
    ("Warlocks_Ring", 11),
    ("Auriels_Bow", 12),
    ("Necromancers_Amulet", 13),
    ("Chrysamere", 14),
    ("Lords_Mail", 15),
    ("Staff_of_Magnus", 16),
    ("Ring_of_Khajiit", 17),
    ("Ebony_Mail", 18),
    ("Auriels_Shield", 19),
    ("Spell_Breaker", 20),
    ("Skeletons_Key", 21),
    ("Ebony_Blade", 22),
];

/// `legacyGetArtifactSubType(shortName)`: the first subtype whose name the cleaned short name contains, or -1.
pub fn legacy_get_artifact_sub_type(short_name: &str) -> i64 {
    let key = short_name.replace('\'', "").replace(' ', "_");
    ARTIFACT_SUB_TYPE_NAMES.iter().find(|(name, _)| key.contains(name)).map_or(-1, |(_, v)| *v)
}

/// `legacyArtifactIndexBitfieldCheck(item)`: an artifact with no index bit gets its index back off its name.
pub fn legacy_artifact_index_bitfield_check(item: &mut Item) {
    if !item.truthy("artifact") {
        return;
    }
    if js::to_int32(item.num("artifactIndexBitfield").unwrap_or(0.0)) & 1 != 0 {
        return;
    }
    let name = match item.get("shortName").filter(|v| !v.is_null()).or_else(|| item.get("name")) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(Value::Number(x)) => js::number_to_string(x.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => String::new(),
    };
    let sub = legacy_get_artifact_sub_type(&name);
    if sub != -1 {
        item.set_num("artifactIndexBitfield", ((sub << 1) | 1) as f64);
    }
}

/// `ARTIFACT_TEXTURE_INDEX_MAPPINGS`.
pub const ARTIFACT_TEXTURE_INDEX_MAPPINGS: [f64; 23] = [
    12.0, 13.0, 10.0, 8.0, 19.0, 16.0, 25.0, 18.0, 21.0, 2.0, 24.0, 26.0, 0.0, 15.0, 3.0, 9.0, 23.0, 17.0, 7.0, 1.0,
    22.0, 20.0, 5.0,
];

/// `artifactTextureIndices(artifactIndex, gender)`: the gender's archive and the subtype's record.
pub fn artifact_texture_indices(artifact_index: i64, female: bool) -> (f64, f64) {
    let archive = if female { 433.0 } else { 432.0 };
    let record = usize::try_from(artifact_index)
        .ok()
        .and_then(|i| ARTIFACT_TEXTURE_INDEX_MAPPINGS.get(i))
        .copied()
        .unwrap_or(0.0);
    (archive, record)
}

/// `shownSpellName(spell)`: a stock spell's name in the player's language while it is still the record's own (or
/// that with its `!` dropped); a path's signature spell under its English name in the player's; anything else as it
/// is. `signature(index)` gives a signature spell's English and shown names; `localized(index, name)` is
/// `getLocalizedSpellName`.
pub fn shown_spell_name(
    gen: &Gen,
    name: Option<&str>,
    index: Option<f64>,
    signature: &dyn Fn(f64) -> Option<(String, String)>,
    localized: &dyn Fn(f64, &str) -> String,
) -> Option<String> {
    let int_index = index.filter(|i| i.is_finite() && i.fract() == 0.0);
    if let Some((en, shown)) = int_index.and_then(signature) {
        return if name == Some(en.as_str()) { Some(shown) } else { name.map(str::to_string) };
    }
    let name = name?;
    let Some(i) = int_index.filter(|&i| i >= 0.0) else {
        return Some(name.to_string());
    };
    let Some(stock) = gen.spells.get(&(i as i64)) else {
        return Some(name.to_string());
    };
    let own = stock.name.as_str();
    if name == own || own.strip_prefix('!').unwrap_or(own) == name {
        Some(localized(i, name))
    } else {
        Some(name.to_string())
    }
}

/// `RANDOM_TREASURE_MARKER_RECORD`: RDBLayout's random treasure flat.
pub const RANDOM_TREASURE_MARKER_RECORD: i64 = 19;

/// `LOOT_NEWER_TEXT`: a container whose room word this build cannot read.
pub const LOOT_NEWER_TEXT: &str = "Something in here is from a newer version of the game. Reload to open it.";
/// `LOOT_NEWER_TAKE_TEXT`: a body's pile a peer granted that this build cannot read.
pub const LOOT_NEWER_TAKE_TEXT: &str = "Something on this body is from a newer version of the game. Reload to take it.";

/// `DUNGEON_LOOT_KEYS[dungeonType]`: GenerateLoot's pile key for a dungeon type.
pub fn dungeon_loot_key(dungeon_type: usize) -> Option<&'static str> {
    tables().dungeon_keys.get(dungeon_type).map(String::as_str)
}
