//! A monster's own creature ingredients (`src/systems/loot/lootThemes.js`): a CreatureIngredients1/2/3 roll of a
//! listed monster picks from that monster's curated subset of the tier, or mints nothing for a tier it has none of.
//! Every other mobile type (the human classes, every monster not listed) keeps the whole tier.

/// A monster's tiers: each tier it has (`"C1"`, `"C2"`, `"C3"`) with its templates.
pub type Theme = &'static [(&'static str, &'static [i64])];

/// `CREATURE_INGREDIENT_THEME`: mobile type, then its tiers. A listed monster with no tiers mints no creature
/// ingredient at all.
pub const CREATURE_INGREDIENT_THEME: [(i64, Theme); 14] = [
    (1, &[("C1", &[53])]),
    (8, &[("C1", &[35]), ("C3", &[36])]),
    (10, &[("C1", &[35]), ("C3", &[36])]),
    (13, &[("C2", &[52])]),
    (16, &[("C1", &[50])]),
    (21, &[("C1", &[61])]),
    (28, &[]),
    (29, &[("C1", &[53])]),
    (30, &[]),
    (31, &[("C1", &[53])]),
    (32, &[("C1", &[45, 38, 39, 40]), ("C2", &[49])]),
    (33, &[("C1", &[45, 38, 39, 40]), ("C2", &[49])]),
    (41, &[]),
    (42, &[]),
];

/// `themedIngredientPool(mobileType, tier, vanillaPool)`: the templates a `tier` roll may pick from.
pub fn themed_ingredient_pool(mobile_type: Option<i64>, tier: &str, vanilla: &[i64]) -> Vec<i64> {
    let Some(theme) = mobile_type.and_then(|m| CREATURE_INGREDIENT_THEME.iter().find(|(t, _)| *t == m)) else {
        return vanilla.to_vec();
    };
    theme.1.iter().find(|(t, _)| *t == tier).map(|(_, l)| l.to_vec()).unwrap_or_default()
}
