//! The item law's tables, as the JS holds them: `data/law.json` is `conformance/itemlaw.fixture.mjs`'s `law.json`
//! (the item fields' kinds, the affix kinds and bands, the Legendary, Aetheric and Gilded records, the sigil's bands, the
//! enchantment catalogue's costs, the cards, the looks, the misc templates). The law's logic is in `law.rs` and its
//! helpers; only the tables are read from data, so a change in the JS's tables is a copy, not a port.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

/// A value as a property key (`ToPropertyKey`).
pub fn prop_key(v: &Value) -> String {
    crate::js::value_to_string(v)
}

/// The embedded copy of the fixture's `law.json`.
pub const LAW_JSON: &str = include_str!("../data/law.json");

/// One declared item field (src/systems/item/itemFields.js ITEM_FIELDS): its kind and bounds.
#[derive(Debug, Deserialize)]
pub struct FieldDef {
    pub kind: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub values: Option<Vec<Value>>,
}

/// An affix kind (src/systems/loot/lootRarity.js AFFIX_KINDS): the groups that carry it and the params it names.
#[derive(Debug, Deserialize)]
pub struct AffixKind {
    pub groups: Vec<String>,
    pub params: Option<Vec<Value>>,
    pub proc: bool,
    pub technique: bool,
}

/// An enchantment row's kind and param, both numbers.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Row {
    #[serde(rename = "type")]
    pub kind: f64,
    pub param: f64,
}

/// A Legendary record (src/systems/loot/lootRarity.js allLegendaries): its group, the templates it claims, its lines, its enchantment,
/// and its power's kind (`Some("")` a power with no kind, `None` no power).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Legendary {
    pub id: String,
    pub group: String,
    pub templates: Option<Vec<f64>>,
    pub exclusive: bool,
    pub affixes: Vec<Value>,
    pub enchantment: Option<Row>,
    pub power: Option<String>,
}

/// A gem's line on a weapon and on anything else.
#[derive(Debug, Deserialize)]
pub struct GemLines {
    pub weapon: Value,
    pub other: Value,
}

/// A curse's drawback row (src/systems/loot/lootRarity.js CURSE_DRAWBACKS).
#[derive(Debug, Deserialize)]
pub struct Drawback {
    #[serde(rename = "type")]
    pub kind: f64,
    pub params: Vec<f64>,
    pub metal: Option<Vec<f64>>,
    pub groups: Option<Vec<String>>,
}

/// An Aetheric or Gilded record: the piece it mints and its lines.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: String,
    pub group: String,
    pub template_index: f64,
    pub material: f64,
    pub affixes: Vec<Value>,
    pub set: Option<String>,
    pub power: Option<Value>,
}

/// An enchantment's cost row (src/systems/enchantmentCatalogue.js ENCHANTMENT_COSTS): by param, by spell, over a domain, or one.
#[derive(Debug, Deserialize)]
pub struct CostRow {
    pub costs: Option<Vec<f64>>,
    pub spells: Option<Vec<(f64, f64)>>,
    pub domain: Option<f64>,
    pub cost: Option<f64>,
}

/// A forced row of a bound soul (SOUL_FORCED_ENCHANTMENTS): the catalogue's key and a param.
#[derive(Debug, Deserialize)]
pub struct Forced {
    #[serde(rename = "type")]
    pub kind: String,
    pub param: f64,
}

/// The pairs a row may not stand beside (ENCHANTMENT_EXCLUSIONS).
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exclusion {
    #[serde(default)]
    pub pairs: Vec<String>,
    #[serde(default)]
    pub same_param: Vec<String>,
}

/// A jeweller's recipe: its template and the share its hand adds (no hand, the Goldsmith's, the Gemcutter's).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JewelRecipe {
    pub id: String,
    pub template_index: f64,
    pub pct: [f64; 3],
}

/// A wagon kind's first shelf price (its floor) and its price.
#[derive(Debug, Deserialize)]
pub struct Wagon {
    pub floor: Option<f64>,
    pub value: f64,
}

/// An artifact's record (src/systems/item/itemLaw.js ARTIFACT_RECORDS): its ItemGroups number, its index there, its rows' kinds.
#[derive(Debug, Deserialize)]
pub struct Artifact {
    pub group: i64,
    pub index: usize,
    pub types: Vec<f64>,
}

/// A weapon's sockets by its size (src/systems/loot/lootRarity.js WEAPON_SOCKETS).
#[derive(Debug, Deserialize)]
pub struct WeaponSockets {
    pub short: f64,
    pub one: f64,
    pub two: f64,
}

/// The law's single numbers and templates.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Consts {
    pub str_max: usize,
    pub list_max: usize,
    pub keys_max: usize,
    pub depth_max: usize,
    pub stack_max: f64,
    pub gold_int_max: f64,
    pub classic_value_max: f64,
    pub worth_margin: f64,
    pub small_cart: f64,
    pub horse: f64,
    pub dragon_mount: f64,
    pub repair_kit: f64,
    pub masterwork: f64,
    pub master_lines: usize,
    pub master_procs_max: usize,
    pub iliac_card: f64,
    pub card_binder: f64,
    pub binder_decks_max: usize,
    pub bandage: f64,
    pub glass_bottle: f64,
    pub letter: f64,
    pub gold: f64,
    pub arrow: f64,
    pub party_max: f64,
    pub book: f64,
    pub potion_recipe: f64,
    pub reforges_max: f64,
}

/// Every table the law reads.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LawData {
    pub fields: HashMap<String, FieldDef>,
    pub types: HashMap<String, f64>,
    pub affix_kinds: HashMap<String, AffixKind>,
    pub garment_stats: Vec<Value>,
    pub affix_ranges: HashMap<String, HashMap<String, [f64; 2]>>,
    pub affix_counts: HashMap<String, [f64; 2]>,
    pub affix_worth: HashMap<String, f64>,
    pub garment_worth_share: f64,
    pub rare_enchant_worth: f64,
    pub exalted_worth: f64,
    pub rarities: Vec<String>,
    pub rolled_tiers: Vec<String>,
    pub clothing_groups: Vec<String>,
    pub rare_flavours: HashMap<String, Vec<Row>>,
    pub legendaries: Vec<Legendary>,
    pub techniques: HashMap<String, Vec<String>>,
    pub gauntlets: f64,
    pub guns: Vec<f64>,
    pub hoods: Vec<f64>,
    pub socket_values: Vec<String>,
    pub socket_groups: Vec<String>,
    pub weapon_sockets: WeaponSockets,
    pub gem_lines: HashMap<String, GemLines>,
    pub curse_drawbacks: Vec<Drawback>,
    pub damned: Row,
    pub aetheric: Vec<Record>,
    pub regalia_set: String,
    pub aetheric_worth: f64,
    pub maker_era_aetheric: HashSet<String>,
    pub gilded: Vec<Record>,
    pub gilded_eras: Vec<Record>,
    pub gilded_worth: f64,
    pub sigil_bands: HashMap<String, [f64; 2]>,
    pub sigil_set_ids: Vec<String>,
    pub sigil_xp_max: f64,
    pub world_set_ids: Vec<String>,
    pub aetheric_sets: Vec<String>,
    pub broker_stones: Vec<f64>,
    pub enchant_costs: HashMap<String, CostRow>,
    pub soul_forced: HashMap<String, Vec<Forced>>,
    pub maker_effect_flags: HashMap<String, i64>,
    pub maker_flags: HashMap<String, i64>,
    pub exclusions: HashMap<String, Exclusion>,
    pub max_enchantments: usize,
    pub soul_count: f64,
    pub weapon_enchant_mult: HashMap<String, f64>,
    pub armor_enchant_mult: HashMap<String, f64>,
    pub jewel_recipes: Vec<JewelRecipe>,
    pub jewel_hands: [f64; 2],
    pub wagons: HashMap<String, Wagon>,
    pub summoned: HashSet<String>,
    pub cards: HashSet<String>,
    pub looks: HashSet<String>,
    pub artifacts: Vec<Artifact>,
    pub regular_magic_types: Vec<f64>,
    pub potion_prices: Vec<(f64, Option<f64>)>,
    pub port_books: Vec<(f64, Option<f64>)>,
    pub receiver_marks: Vec<String>,
    pub value_is_identity: Vec<f64>,
    pub boats: Vec<f64>,
    pub dex_enemy_ids: HashSet<i64>,
    pub potent_shares: Vec<f64>,
    pub consts: Consts,
}

impl LawData {
    /// The embedded tables, read once.
    pub fn get() -> &'static LawData {
        static DATA: OnceLock<LawData> = OnceLock::new();
        DATA.get_or_init(|| serde_json::from_str(LAW_JSON).unwrap_or_else(|e| panic!("data/law.json: {e}")))
    }

    /// An enchantment type's number by its catalogue key (ENCHANTMENT_TYPES).
    pub fn t(&self, key: &str) -> f64 {
        self.types.get(key).copied().unwrap_or(f64::NAN)
    }

    /// TYPE_KEY: the catalogue key of a row's type, read as a property key.
    pub fn type_key(&self, v: Option<&Value>) -> Option<&str> {
        let k = crate::js::template_string(v);
        self.types.iter().find(|(_, n)| crate::js::number_to_string(**n) == k).map(|(name, _)| name.as_str())
    }

    /// `legendaryById(id)`.
    pub fn legendary(&self, id: Option<&Value>) -> Option<&Legendary> {
        let id = id?.as_str()?;
        self.legendaries.iter().find(|l| l.id == id)
    }

    /// `aethericById(id)`.
    pub fn aetheric_by_id(&self, id: Option<&Value>) -> Option<&Record> {
        let id = id?.as_str()?;
        self.aetheric.iter().find(|r| r.id == id)
    }

    /// `gildedById(id)`.
    pub fn gilded_by_id(&self, id: Option<&Value>) -> Option<&Record> {
        let id = id?.as_str()?;
        self.gilded.iter().find(|r| r.id == id)
    }

    /// The range of an affix kind on a tier (`AFFIX_RANGES[id]?.[tier]`).
    pub fn band(&self, id: Option<&Value>, tier: &str) -> Option<[f64; 2]> {
        self.affix_ranges.get(&prop_key(id?))?.get(tier).copied()
    }

    /// `AFFIX_KINDS[id]`: an own key, the id read as a property key (`["damage"]` is `"damage"`).
    pub fn kind(&self, id: Option<&Value>) -> Option<&AffixKind> {
        self.affix_kinds.get(&prop_key(id?))
    }
}
