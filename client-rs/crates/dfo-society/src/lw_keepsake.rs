//! Carried home (`src/systems/livingWorld/keepsake.js`): a keepsake of one the deep kept - a locket, a ring, a brooch
//! or a charm, their own by their id, named for them and marking whose it was - and the one among what the player
//! carries that belongs to a household spoken with.
//!
//! The item is the port's own template (1800, registered by the JS item system at import); its fields are written out
//! here as the JS's `setItemFields` and `mintCondition` leave them for that template.

use crate::lw_seed::{lw_seed, text_seed};

/// The keepsake's template index, group and kinds.
pub const KEEPSAKE_TEMPLATE: f64 = 1800.0;
pub const KEEPSAKE_GROUP: &str = "UselessItems2";
pub const KEEPSAKE_KINDS: [&str; 4] = ["locket", "ring", "brooch", "charm"];
/// The template's own value and hit points.
pub const KEEPSAKE_VALUE: f64 = 1.0;
pub const KEEPSAKE_HIT_POINTS: f64 = 100.0;

/// Whose a keepsake was: their id, name, town and home.
#[derive(Clone, Debug, PartialEq)]
pub struct LivingKeepsake {
    pub id: String,
    pub name: String,
    pub town: u32,
    pub home: Option<f64>,
}

/// A keepsake as the item system holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Keepsake {
    pub group: &'static str,
    pub template_index: f64,
    pub material: f64,
    pub flags: f64,
    pub variant: f64,
    pub message: f64,
    pub stack_count: f64,
    pub name: String,
    pub value: f64,
    pub max_condition: f64,
    pub current_condition: f64,
    pub living_keepsake: LivingKeepsake,
}

/// `mintKeepsake(res)`: a fallen's keepsake.
pub fn mint_keepsake(id: &str, name: &str, town: f64, home: Option<f64>) -> Keepsake {
    let kind =
        KEEPSAKE_KINDS[lw_seed(&[f64::from(text_seed(id)), f64::from(0x6b656570)]) as usize % KEEPSAKE_KINDS.len()];
    Keepsake {
        group: KEEPSAKE_GROUP,
        template_index: KEEPSAKE_TEMPLATE,
        material: 0.0,
        flags: 0.0,
        variant: 0.0,
        message: 0.0,
        stack_count: 1.0,
        name: format!("{name}'s {kind}"),
        value: KEEPSAKE_VALUE,
        max_condition: KEEPSAKE_HIT_POINTS,
        current_condition: KEEPSAKE_HIT_POINTS,
        living_keepsake: LivingKeepsake { id: id.into(), name: name.into(), town: crate::town_js::u32_of(town), home },
    }
}

/// The town's word for the home of the place a keepsake names (`homeOf(id)`).
pub type HomeOf<'a> = &'a dyn Fn(&str) -> Option<f64>;

/// A carried item as `keepsakeFor` reads it: its template and its keepsake mark.
#[derive(Clone, Debug, PartialEq)]
pub struct CarriedItem {
    pub template_index: f64,
    pub living_keepsake: Option<LivingKeepsake>,
}

fn place_id_of(id: &str) -> &str {
    id.split('~').next().unwrap_or_default()
}

/// `keepsakeFor(items, town, home, holder, homeOf)`: the place among `items` of the keepsake of one who lived in
/// `town`'s `home` - never one of `holder`'s own place - or none. `home_of(id)` the town's word for the home of a
/// place whose keepsake names none.
pub fn keepsake_for(
    items: &[CarriedItem],
    town: f64,
    home: Option<f64>,
    holder: &str,
    home_of: Option<HomeOf>,
) -> Option<usize> {
    let home = home?;
    let town = crate::town_js::u32_of(town);
    items.iter().position(|it| {
        let Some(k) = it.living_keepsake.as_ref().filter(|_| it.template_index == KEEPSAKE_TEMPLATE) else {
            return false;
        };
        let their = k.home.or_else(|| home_of.and_then(|f| f(&k.id)));
        k.town == town && their == Some(home) && place_id_of(&k.id) != place_id_of(holder)
    })
}
