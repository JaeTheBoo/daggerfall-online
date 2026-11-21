//! `src/systems/naval/navalPlunder.js`: what a taken ship gives. The lots in her hold (and strongboxes), the salvage and
//! flotsam a sunk one leaves, and the four choices offered on her deck with what each does.
//!
//! A ship class stays the host's JSON (`faction`, `cargo`, `legend`, `flagship`, `fisher`, `hullHp`, `hull`). Left
//! out: src/systems/naval/navalShips.js's modded hull builds (`MOD_BUILDS`); a hull's gun is read from the stock builds.

use crate::js::{jsmath, round, to_int32, to_number, truthy, value_to_string};
use dfo_arena::wild::halls::mulberry32;
use dfo_sea::boat::HULL_PRICES;
use dfo_sea::gunnery::hull_build;
use dfo_sea::yard::STORE_POINTS;
use serde_json::{json, Value};

/// The lots each faction's hold draws from (`HOLD_KEYS`); merchant for any other.
pub fn hold_keys_of(faction: Option<&str>) -> &'static [&'static str] {
    match faction {
        Some("pirate") => &["S", "E", "Q"],
        Some("navy") => &["T", "F", "J"],
        _ => &["Q", "N", "P", "J"],
    }
}
pub const STRONGBOX_KEY: &str = "J";
pub const LEGEND_STRONGBOXES: usize = 2;
/// Every lot a hold can hold (`LOT_KEYS`).
pub const LOT_KEYS: [&str; 8] = ["S", "E", "Q", "N", "P", "J", "T", "F"];
pub const CHOICES: [&str; 4] = ["repair", "powder", "press", "papers"];
/// `PAPERS_NOTORIETY`: src/systems/naval/navalLaw.js `NOTORIETY.board`.
pub const PAPERS_NOTORIETY: f64 = super::naval_law::NOTORIETY_BOARD;
pub const REPAIR_SHARE: f64 = 0.4;
pub const PRESS_SHARE: f64 = 0.6;
pub const FLOTSAM_OF: f64 = 0.5;
pub const PRIZE_DEED_SHARE: f64 = 0.25;
pub const STRONGBOX_RARITY_TIER: f64 = 11.0;
pub const SALVAGE_LOT: &str = "salvage";
pub const SALVAGE_SHARE: f64 = 0.4;
pub const SALVAGE_BARRELS: f64 = 2.0;
pub const PIRATE_PAPERS_TITLE: &str = "Hand the crew to the crown";

fn faction(cls: &Value) -> Option<&str> {
    cls.get("faction").and_then(Value::as_str)
}

/// A class's strongboxes (`strongboxesOf`): two for a legend, one for a flagship.
pub fn strongboxes_of(cls: &Value) -> usize {
    if truthy(cls.get("legend")) {
        LEGEND_STRONGBOXES
    } else if truthy(cls.get("flagship")) {
        1
    } else {
        0
    }
}

/// A prize deed's worth (`prizeDeedValue`); NaN for no such hull (`undefined * share`).
pub fn prize_deed_value(hull: usize) -> f64 {
    HULL_PRICES.get(hull).map_or(f64::NAN, |p| round(p * PRIZE_DEED_SHARE))
}

/// The rarity tier of a hold's lot (`holdTier`).
pub fn hold_tier(cls: &Value, strongbox: bool) -> f64 {
    if strongbox {
        return STRONGBOX_RARITY_TIER;
    }
    match faction(cls) {
        Some("pirate") => 6.0,
        Some("navy") => 8.0,
        _ => 5.0,
    }
}

/// The lots in a ship's hold (`holdKeys`): one to four drawn off the seed, the last ones her strongboxes.
pub fn hold_keys(cls: &Value, seed: f64) -> Vec<&'static str> {
    let keys = hold_keys_of(faction(cls));
    let mut rng = mulberry32((to_int32(seed) ^ 16413) as u32);
    let lots = jsmath::max(1.0, jsmath::min(4.0, f64::from(to_int32(to_number(cls.get("cargo")))))) as usize;
    let mut out: Vec<&str> =
        (0..lots).map(|_| keys[(jsmath::floor(rng() * keys.len() as f64) as usize) % keys.len()]).collect();
    for k in out.iter_mut().skip(lots.saturating_sub(strongboxes_of(cls))) {
        *k = STRONGBOX_KEY;
    }
    out
}

pub fn is_salvage(lot: &str) -> bool {
    lot == SALVAGE_LOT
}

/// What a sunk ship leaves to salvage (`salvageOf`): stores, and powder barrels where she had guns.
pub fn salvage_of(cls: Option<&Value>) -> (f64, f64) {
    let Some(cls) = cls.filter(|c| truthy(Some(c))) else { return (0.0, 0.0) };
    let stores = jsmath::max(1.0, round(to_number(cls.get("hullHp")) * SALVAGE_SHARE / STORE_POINTS));
    // HULL_BUILDS[hull] reads the hull as a property key: only a canonical index string ("2", not "02" or "true")
    // finds a build; anything else is the Rowboat's
    let key = cls.get("hull").map_or_else(|| "undefined".to_string(), value_to_string);
    let hull = key.parse::<u32>().ok().filter(|n| n.to_string() == key).map_or(0, i64::from);
    let gun = hull_build(hull).gun.is_some();
    (stores, if gun { SALVAGE_BARRELS } else { 0.0 })
}

/// The lots that float free of a sunk ship (`flotsamKeys`): half her hold's, at least one; none for a fisher.
pub fn flotsam_keys(cls: &Value, seed: f64) -> Vec<&'static str> {
    if truthy(cls.get("fisher")) {
        return Vec::new();
    }
    let mut keys = hold_keys(cls, seed);
    let n = jsmath::max(1.0, round(keys.len() as f64 * FLOTSAM_OF)) as usize;
    keys.truncate(n);
    keys
}

/// A ship's hold (`drawHold`): each lot's items from `generate(lot, tier)`.
pub fn draw_hold<T>(cls: &Value, seed: f64, generate: &mut dyn FnMut(&str, f64) -> Vec<T>) -> Vec<T> {
    let keys = hold_keys(cls, seed);
    let boxes = strongboxes_of(cls);
    let n = keys.len();
    let mut items = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let strongbox = i + boxes >= n;
        items.extend(generate(key, hold_tier(cls, strongbox)));
    }
    items
}

/// The player's own ship, as the choices read her.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mine {
    pub hull: f64,
    pub max_hull: f64,
    pub sail: f64,
    pub max_sail: f64,
    pub crew: f64,
    pub max_crew: f64,
}

/// What a choice does (`choiceEffect`), as the JS's object.
pub fn choice_effect(choice: &str, mine: &Mine, barrel_stock: f64, notoriety: f64) -> Value {
    let n = crate::js::number;
    match choice {
        "repair" => json!({ "repair": {
            "hull": n(round(mine.max_hull * REPAIR_SHARE)),
            "sail": n(round(mine.max_sail * REPAIR_SHARE)),
        } }),
        "powder" => json!({ "barrels": n(barrel_stock), "reload": true }),
        "press" => json!({ "crew": n(jsmath::ceil((mine.max_crew - mine.crew) * PRESS_SHARE)) }),
        "papers" => json!({ "notoriety": n(-jsmath::min(jsmath::max(0.0, notoriety), PAPERS_NOTORIETY)) }),
        _ => json!({}),
    }
}

/// A choice's card on the deck.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub id: String,
    pub title: String,
    pub useful: bool,
    pub detail: String,
}

/// What the player's guns hold, for the powder choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guns {
    pub barrel_stock: f64,
    pub barrels: f64,
    pub barrel_guns: bool,
    pub loaded: bool,
    pub guns: bool,
}

impl Default for Guns {
    fn default() -> Self {
        Guns { barrel_stock: 0.0, barrels: 0.0, barrel_guns: false, loaded: false, guns: true }
    }
}

/// A choice's card (`choiceOffer`): its title, whether it helps, and what it would do.
pub fn choice_offer(choice: &str, mine: &Mine, g: &Guns, notoriety: f64, lawful: bool, crown: &str) -> Offer {
    let title = match choice {
        "papers" if !lawful => PIRATE_PAPERS_TITLE,
        "repair" => "Timber and cordage",
        "powder" => "Powder and shot",
        "press" => "Press the crew",
        "papers" => "Burn the papers",
        c => c,
    }
    .to_string();
    let offer = |useful: bool, detail: String| Offer { id: choice.to_string(), title: title.clone(), useful, detail };
    let s = crate::js::number_to_string;
    match choice {
        "repair" => {
            let h =
                jsmath::max(0.0, jsmath::min(round(mine.max_hull * REPAIR_SHARE), round(mine.max_hull - mine.hull)));
            let w =
                jsmath::max(0.0, jsmath::min(round(mine.max_sail * REPAIR_SHARE), round(mine.max_sail - mine.sail)));
            let useful = h > 0.0 || w > 0.0;
            let parts: Vec<String> =
                [(h > 0.0).then(|| format!("{} of hull", s(h))), (w > 0.0).then(|| format!("{} of canvas", s(w)))]
                    .into_iter()
                    .flatten()
                    .collect();
            offer(useful, if useful { format!("Mend {}", parts.join(" and ")) } else { "Your ship is sound".into() })
        }
        "powder" => {
            if !g.guns {
                return offer(false, "No guns aboard".into());
            }
            let useful = !g.loaded || (g.barrel_guns && g.barrels < g.barrel_stock);
            let barrels =
                if g.barrel_guns { format!(" - fire barrels to {}", s(g.barrel_stock)) } else { String::new() };
            offer(useful, if useful { format!("Every gun loaded{barrels}") } else { "Your guns are loaded".into() })
        }
        "press" => {
            let n = jsmath::max(0.0, f64::from(to_int32(jsmath::ceil((mine.max_crew - mine.crew) * PRESS_SHARE))));
            let detail = if mine.max_crew <= 0.0 {
                "No berths for them".into()
            } else if n > 0.0 {
                format!("{} {} to your guns", s(n), if n == 1.0 { "hand" } else { "hands" })
            } else {
                "Your crew is whole".into()
            };
            offer(n > 0.0, detail)
        }
        "papers" => {
            let n = jsmath::min(jsmath::max(0.0, notoriety), PAPERS_NOTORIETY);
            let waters = if crown.is_empty() { "these waters".to_string() } else { format!("{crown}'s waters") };
            let detail = if n > 0.0 {
                format!("Your notoriety in {waters} falls by {}", s(n))
            } else {
                format!("No one hunts you in {waters}")
            };
            offer(n > 0.0, detail)
        }
        _ => offer(false, String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hull_is_a_property_key() {
        let barrels = |hull: Value| salvage_of(Some(&json!({ "hullHp": 100, "hull": hull }))).1;
        let galleon = barrels(json!(2));
        assert!(galleon > 0.0);
        assert_eq!(barrels(json!("2")), galleon);
        assert_eq!(barrels(json!("02")), 0.0);
        assert_eq!(barrels(json!(true)), 0.0);
    }
}
