//! Alchemy and the enchanter's share, from `src/net/alchemyLaw.js`: DFU's twenty potions as an alchemy station lists
//! them, what a brew spends, how many potions it makes and its Potent chance, a Potent potion's settings, a brew's
//! and a disenchant's XP, an Essence's count, and the enchanter's discount.
//!
//! The account service decides a brew (its roll, its potions, its XP) and an enchant's gold; the client shows these
//! figures before it asks. The recipes are DFU's (`src/systems/potionRecipes.js`, kept as `data/potion-recipes.json`);
//! the Stores' ingredient keys, the counter's goods and each brew's first-make XP are the profession laws' tables,
//! kept as `data/alchemy-data.json`. The conformance test checks both against the JS.

use crate::record::SETTING_KEYS;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// A potion's tier by its DFU price: at most 50 is tier 1, ..., at most 250 tier 6, above that tier 7.
pub const POTION_PRICE_TIERS: [f64; 6] = [50.0, 75.0, 100.0, 125.0, 200.0, 250.0];
/// The rank each tier opens at (src/net/professionLaw.js TIER_RANKS).
pub const TIER_RANKS: [f64; 7] = [0.0, 10.0, 25.0, 40.0, 55.0, 70.0, 90.0];
pub const PROF_RANK_MAX: f64 = 100.0;
pub const JOURNEYMAN_RANK: f64 = 50.0;
/// A craft's XP a tier (src/net/recipeLaw.js CRAFT_XP_PER_TIER).
pub const CRAFT_XP_PER_TIER: f64 = 20.0;
/// The specialisations the brew reads.
pub const BREWER: &str = "brewer";
pub const DISTILLER: &str = "distiller";
pub const MASTER_ALCHEMIST: &str = "master-alchemist";
pub const DISENCHANTER: &str = "disenchanter";
pub const EFFICIENT: &str = "efficient";
/// A hundred enchantment points an Arcane Essence.
pub const ESSENCE_POINTS: f64 = 100.0;
/// A disenchant's XP an Essence, before the tier.
pub const DISENCHANT_XP: f64 = 5.0;

/// Potent's numbers: the chances (percent) and the shares of magnitude.
pub mod potent {
    pub const EXPERT: f64 = 10.0;
    pub const MASTER: f64 = 20.0;
    pub const EXPERT_RANK: f64 = 75.0;
    pub const UNBRUISED: f64 = 5.0;
    pub const DISTILLER: f64 = 10.0;
    pub const APOTHECARY: f64 = 10.0;
    pub const PCT: f64 = 25.0;
    pub const MASTER_PCT: f64 = 40.0;
}

/// The enchanter's discount (percent off DFU's item maker's gold).
pub mod enchant_discount {
    pub const JOURNEYMAN: f64 = 10.0;
    pub const MASTER: f64 = 20.0;
    pub const EFFICIENT: f64 = 5.0;
}

/// A recipe as DFU keeps it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub name: String,
    pub price: f64,
    pub ingredients: Vec<f64>,
    pub effect: String,
    pub display_name: String,
    #[serde(default)]
    pub secondary: Vec<String>,
    /// The settings that differ from DFU's default (every one 1).
    #[serde(default)]
    pub settings: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tables {
    counter_only: Vec<String>,
    keys: Vec<(String, f64)>,
    first_xp: BTreeMap<String, f64>,
}

/// DFU's twenty recipes, in DFU's order.
pub fn recipes() -> &'static [Recipe] {
    static R: OnceLock<Vec<Recipe>> = OnceLock::new();
    R.get_or_init(|| serde_json::from_str(include_str!("../data/potion-recipes.json")).unwrap_or_default())
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!("../data/alchemy-data.json")).unwrap_or(Tables {
            counter_only: Vec::new(),
            keys: Vec::new(),
            first_xp: BTreeMap::new(),
        })
    })
}

/// `potionTier(price)`.
pub fn potion_tier(price: f64) -> usize {
    POTION_PRICE_TIERS.iter().position(|p| price <= *p).map_or(POTION_PRICE_TIERS.len() + 1, |i| i + 1)
}

/// `topTierOf(rank)`: how many tiers a rank has opened.
pub fn top_tier_of(rank: f64) -> usize {
    TIER_RANKS.iter().filter(|r| rank >= **r).count()
}

/// `potionRecipeKey`: DFU's PotionRecipe.GetHashCode, int32 wrap and all; 0 for no ingredients.
pub fn potion_recipe_key(ingredients: &[f64]) -> i32 {
    if ingredients.is_empty() {
        return 0;
    }
    let mut hash: i32 = 17;
    for &id in ingredients {
        hash = dfo_sheet::js::to_int32(f64::from(hash.wrapping_mul(23)) + id);
    }
    hash
}

/// `potionKeyFromCauldron`: the key of the ingredients sorted.
pub fn potion_key_from_cauldron(templates: &[f64]) -> i32 {
    let mut t = templates.to_vec();
    dfo_js::sort_by(&mut t, |a, b| a - b);
    potion_recipe_key(&t)
}

/// A potion as the station lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Potion {
    /// The recipe's name ('healing').
    pub id: String,
    pub name: String,
    pub tier: usize,
    /// The rank its tier opens at.
    pub rank: f64,
    /// DFU's dictionary key over the ingredients.
    pub key: i32,
    pub price: f64,
    pub ingredients: Vec<f64>,
}

/// `POTIONS`: DFU's twenty, in DFU's order.
pub fn potions() -> &'static [Potion] {
    static P: OnceLock<Vec<Potion>> = OnceLock::new();
    P.get_or_init(|| {
        recipes()
            .iter()
            .map(|r| {
                let tier = potion_tier(r.price);
                Potion {
                    id: r.name.clone(),
                    name: r.display_name.clone(),
                    tier,
                    rank: TIER_RANKS[tier - 1],
                    key: potion_recipe_key(&r.ingredients),
                    price: r.price,
                    ingredients: r.ingredients.clone(),
                }
            })
            .collect()
    })
}

/// `potionById`.
pub fn potion_by_id(id: &str) -> Option<&'static Potion> {
    potions().iter().find(|p| p.id == id)
}

fn recipe_of(p: &Potion) -> Option<&'static Recipe> {
    recipes().iter().find(|r| r.name == p.id)
}

/// `INGREDIENT_KEYS`: every Stores key that holds a DFU ingredient, with the template it holds.
pub fn ingredient_key_table() -> &'static [(String, f64)] {
    &tables().keys
}

/// `ingredientKeys(template)`: the keys an ingredient is held under - an herb's two groups, else its row's one.
pub fn ingredient_keys(template: f64) -> Vec<&'static str> {
    let keys = ingredient_key_table();
    let herbs: Vec<&str> = keys
        .iter()
        .filter(|(k, t)| *t == template && (k.starts_with("p1:") || k.starts_with("p2:")))
        .map(|(k, _)| k.as_str())
        .collect();
    if !herbs.is_empty() {
        return herbs;
    }
    keys.iter()
        .find(|(k, t)| *t == template && !k.starts_with("p1:") && !k.starts_with("p2:"))
        .map(|(k, _)| k.as_str())
        .into_iter()
        .collect()
}

/// `keyTemplate(key)`: the template a Stores key holds, None for a key that holds no ingredient.
pub fn key_template(key: &str) -> Option<f64> {
    ingredient_key_table().iter().find(|(k, _)| k == key).map(|(_, t)| *t)
}

/// `brewSpends`: what a cauldron of these keys spends for this potion, `(key, count)` in first-seen order, or None for
/// a key the Stores never hold, a cauldron of another size, or one that is not this recipe's own ingredients. A key
/// that was no string is None.
pub fn brew_spends(potion: Option<&Potion>, keys: &[Option<&str>]) -> Option<Vec<(String, u32)>> {
    let p = potion?;
    if keys.len() != p.ingredients.len() {
        return None;
    }
    let templates: Vec<f64> = keys.iter().map(|k| k.and_then(key_template)).collect::<Option<_>>()?;
    if potion_key_from_cauldron(&templates) != p.key {
        return None;
    }
    let sorted = |a: &[f64]| {
        let mut v = a.to_vec();
        dfo_js::sort_by(&mut v, |x, y| x - y);
        v
    };
    if sorted(&templates) != sorted(&p.ingredients) {
        return None;
    }
    let mut out: Vec<(String, u32)> = Vec::new();
    for k in keys.iter().flatten() {
        match out.iter_mut().find(|(o, _)| o == k) {
            Some((_, n)) => *n += 1,
            None => out.push((k.to_string(), 1)),
        }
    }
    Some(out)
}

/// `brewKeys`: the cauldron a station fills - each ingredient's key, an herb's the group the Stores hold more of.
pub fn brew_keys(potion: Option<&Potion>, held: &dyn Fn(&str) -> f64) -> Vec<Option<&'static str>> {
    let Some(p) = potion else { return Vec::new() };
    p.ingredients
        .iter()
        .map(|&t| {
            let keys = ingredient_keys(t);
            let mut best = *keys.first()?;
            for k in &keys {
                if held(k) > held(best) {
                    best = k;
                }
            }
            Some(best)
        })
        .collect()
}

/// `brewFirstPays`: a brew's first time pays unless it is made wholly of goods only a counter sells.
pub fn brew_first_pays(p: &Potion) -> bool {
    let counter = &tables().counter_only;
    !p.ingredients.iter().all(|&t| ingredient_keys(t).iter().all(|k| counter.iter().any(|c| c == k)))
}

/// `brewFirstXp`: a brew's first time's XP (Provisioning's first-make share for it).
pub fn brew_first_xp(p: &Potion) -> f64 {
    tables().first_xp.get(&p.id).copied().unwrap_or(0.0)
}

/// `brewCount`: the potions a brew makes - 1 for a counter's-goods brew, 2 below Master (a Brewer's 3 from
/// Journeyman), 3 at Master.
pub fn brew_count(rank: f64, spec50: Option<&str>, potion: Option<&Potion>) -> u32 {
    if potion.is_some_and(|p| !brew_first_pays(p)) {
        return 1;
    }
    if rank >= PROF_RANK_MAX {
        return 3;
    }
    if rank >= JOURNEYMAN_RANK {
        return if spec50 == Some(BREWER) { 3 } else { 2 };
    }
    2
}

fn safe_positive(x: f64) -> f64 {
    if dfo_sheet::js::is_safe_integer(x) && x > 0.0 {
        x
    } else {
        0.0
    }
}

/// `potentChance`: the rank's (none below Expert, 10 at Expert, 20 at Master), +5 an unbruised herb, +10 a
/// Distiller's, +10 a step of the town's Apothecary; at most 100.
pub fn potent_chance(rank: f64, distiller: bool, unbruised: f64, steps: f64) -> f64 {
    let base = if rank >= PROF_RANK_MAX {
        potent::MASTER
    } else if rank >= potent::EXPERT_RANK {
        potent::EXPERT
    } else {
        0.0
    };
    let d = if distiller { potent::DISTILLER } else { 0.0 };
    dfo_sheet::js::min(
        100.0,
        base + potent::UNBRUISED * safe_positive(unbruised) + d + potent::APOTHECARY * safe_positive(steps),
    )
}

/// `potentPct`: a Potent potion's share, a Master Alchemist's 40.
pub fn potent_pct(spec100: Option<&str>) -> f64 {
    if spec100 == Some(MASTER_ALCHEMIST) {
        potent::MASTER_PCT
    } else {
        potent::PCT
    }
}

/// `potentOk`: a share a brew may carry.
pub fn potent_ok(pct: f64) -> bool {
    pct == potent::PCT || pct == potent::MASTER_PCT
}

/// The magnitude fields Potent raises.
pub const POTENT_FIELDS: [&str; 4] =
    ["magnitudeBaseLow", "magnitudeBaseHigh", "magnitudeLevelBase", "magnitudeLevelHigh"];
const CHANCE_FIELDS: [&str; 3] = ["chanceBase", "chanceMod", "chancePerLevel"];

/// A potion's effect settings as a bundle carries them: each of the eleven may be missing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionSettings(pub BTreeMap<String, f64>);

impl PotionSettings {
    fn get(&self, k: &str) -> Option<f64> {
        self.0.get(k).copied()
    }
}

/// `magnitudeDefault`: every magnitude field DFU's default 1 (a missing one reads 1).
pub fn magnitude_default(s: &PotionSettings) -> bool {
    POTENT_FIELDS.iter().all(|f| s.get(f).unwrap_or(1.0) == 1.0)
}

fn chance_own(s: &PotionSettings) -> bool {
    CHANCE_FIELDS.iter().any(|f| s.get(f).unwrap_or(1.0) != 1.0)
}

/// `potentEffect`: a Potent potion as it is drunk - its magnitudes raised by the share and rounded; where its
/// magnitude is the default, its duration (and its own chance) raised by the share of what DFU gives at the level.
pub fn potent_effect(effect: &PotionSettings, pct: f64, caster_level: f64) -> PotionSettings {
    use dfo_sheet::js;
    if !potent_ok(pct) {
        return effect.clone();
    }
    let mut out = effect.clone();
    if !magnitude_default(&out) {
        for f in POTENT_FIELDS {
            if let Some(v) = out.get(f).filter(|v| v.is_finite()) {
                out.0.insert(f.to_string(), js::round((v * (100.0 + pct)) / 100.0));
            }
        }
        return out;
    }
    let level = if caster_level.is_finite() { js::max(0.0, caster_level) } else { 1.0 };
    let raise = |base: Option<f64>, plus: Option<f64>, per: Option<f64>, min1: bool| -> Option<f64> {
        let b = base?;
        let p = plus.unwrap_or(f64::NAN);
        if !b.is_finite() || !p.is_finite() {
            return Some(b);
        }
        let per = per.filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(1.0);
        let mut mult = (level / js::max(1.0, per)).floor();
        if min1 && mult < 1.0 {
            mult = 1.0;
        }
        Some(b + js::round(((b + p * mult) * pct) / 100.0))
    };
    let set = |out: &mut PotionSettings, k: &str, v: Option<f64>| match v {
        Some(v) => {
            out.0.insert(k.to_string(), v);
        }
        None => {
            out.0.remove(k);
        }
    };
    let d = raise(out.get("durationBase"), out.get("durationMod"), out.get("durationPerLevel"), true);
    set(&mut out, "durationBase", d);
    if chance_own(&out) {
        let c = raise(out.get("chanceBase"), out.get("chanceMod"), out.get("chancePerLevel"), false);
        set(&mut out, "chanceBase", c);
    }
    out
}

fn recipe_settings(r: &Recipe) -> PotionSettings {
    PotionSettings(
        r.settings.iter().filter(|(k, _)| SETTING_KEYS.contains(&k.as_str())).map(|(k, v)| (k.clone(), *v)).collect(),
    )
}

/// `potentLasts`: a potion whose Potent lasts longer (its magnitude DFU's default) rather than striking harder.
pub fn potent_lasts(p: Option<&Potion>) -> bool {
    p.and_then(recipe_of).is_some_and(|r| magnitude_default(&recipe_settings(r)))
}

/// `potentAble`: whether a potion can be Potent at all - not a Cure of the default magnitude with no second effect.
pub fn potent_able(p: Option<&Potion>) -> bool {
    let Some(r) = p.and_then(recipe_of) else { return false };
    !(r.effect.starts_with("3,") && r.secondary.is_empty() && magnitude_default(&recipe_settings(r)))
}

/// `craftXp(tier, rank)`: 20 a tier, quartered more than two tiers below the rank's top.
pub fn craft_xp(tier: f64, rank: f64) -> f64 {
    let xp = CRAFT_XP_PER_TIER * tier;
    if tier < top_tier_of(rank) as f64 - 2.0 {
        (xp / 4.0).floor()
    } else {
        xp
    }
}

/// `brewXp`: a brew is one unit at its potion's tier.
pub fn brew_xp(p: &Potion, rank: f64) -> f64 {
    craft_xp(p.tier as f64, rank)
}

/// `essenceOf`: the Arcane Essences a piece of these points yields (a Disenchanter's twice). A non-number reads 0.
pub fn essence_of(points: f64, disenchanter: bool) -> f64 {
    let p = if points.is_nan() { 0.0 } else { points };
    (dfo_sheet::js::max(0.0, p) / ESSENCE_POINTS).floor() * if disenchanter { 2.0 } else { 1.0 }
}

/// The piece's recipe as a disenchant reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieceRecipe {
    pub tier: f64,
    /// Made wholly of the goods a counter sells (src/net/recipeLaw.js counterMade).
    pub counter_made: bool,
}

/// `disenchantXp`: 5 an Essence times the piece's tier, quartered more than two tiers below the rank's top; none for
/// no recipe or a counter's-goods piece that is not the maker's `own`.
pub fn disenchant_xp(r: Option<PieceRecipe>, rank: f64, essence: f64, own: bool) -> f64 {
    let Some(r) = r else { return 0.0 };
    if (r.counter_made && !own) || !dfo_sheet::js::is_safe_integer(r.tier) {
        return 0.0;
    }
    let xp = DISENCHANT_XP * r.tier * safe_positive(essence);
    if r.tier < top_tier_of(rank) as f64 - 2.0 {
        (xp / 4.0).floor()
    } else {
        xp
    }
}

/// `enchantDiscountPct`: 10 at Journeyman, 20 at Master, an Efficient's 5 more from Journeyman.
pub fn enchant_discount_pct(rank: f64, spec50: Option<&str>) -> f64 {
    let r = if dfo_sheet::js::is_safe_integer(rank) { rank } else { 0.0 };
    let base = if r >= PROF_RANK_MAX {
        enchant_discount::MASTER
    } else if r >= JOURNEYMAN_RANK {
        enchant_discount::JOURNEYMAN
    } else {
        0.0
    };
    base + if r >= JOURNEYMAN_RANK && spec50 == Some(EFFICIENT) { enchant_discount::EFFICIENT } else { 0.0 }
}

/// `enchantGold`: DFU's gold with the share off, rounded up.
pub fn enchant_gold(gold: f64, pct: f64) -> f64 {
    if pct > 0.0 {
        ((dfo_sheet::js::max(0.0, gold) * (100.0 - pct)) / 100.0).ceil()
    } else {
        gold
    }
}
