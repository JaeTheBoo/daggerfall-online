//! The potion maker window's rules (`src/ui/potionMakerWindow.js`, DFU's DaggerfallPotionMakerWindow): the grid's
//! ingredients less the units in the pot, the pot's limit and its refusals while a brew is asked, a recipe's fill, the
//! scroll's clamp, and what a press on Mix does. The mix's law (`src/systems/potions.js`) and the stack merge
//! (`src/systems/inventory.js`) are another worker's: their answers come in from the host. The panel and the picker are
//! the drawing thread's.

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::js::{template_string, to_number};

pub const POTION_MIXED: &str = "Your potion has been mixed.";
pub const POTION_FAILED: &str = "Those ingredients did not concoct an effective potion.";
pub const NO_RECIPES: &str = "You have no recipes.";
pub const REQ_INGREDIENTS: &str = "You do not have the ingredients required.";
/// `CAULDRON_CAPACITY` (src/systems/potions.js): two columns of four.
pub const CAULDRON_CAPACITY: usize = 8;
pub const INGREDIENT_ROWS: f64 = 4.0;
pub const INGREDIENT_COLS: f64 = 3.0;

/// A unit's source: a Stores row's key (or none for what is carried) and its template.
fn source_of(it: &Value) -> String {
    let stores = match it.get("stores") {
        None | Some(Value::Null) => String::new(),
        v => template_string(v),
    };
    format!("{stores}|{}", template_string(it.get("templateIndex")))
}

/// `ingredients()`: the carried stacks (already merged by the host's AddItem) and then the Stores' rows, each less
/// the units of its source in the pot; a stack the pot took whole is gone.
pub fn ingredients_left(carried: &[Value], stores: &[Value], cauldron: &[Value]) -> Vec<Value> {
    let mut potted: HashMap<String, f64> = HashMap::new();
    for c in cauldron {
        *potted.entry(source_of(c)).or_insert(0.0) += 1.0;
    }
    let mut out = Vec::new();
    for it in carried.iter().chain(stores) {
        let held = match it.get("stackCount") {
            None | Some(Value::Null) => 1.0,
            v => to_number(v),
        };
        let at = source_of(it);
        let in_pot = potted.get(&at).copied().unwrap_or(0.0);
        let take = crate::js::min(in_pot, held);
        if take > 0.0 {
            potted.insert(at, in_pot - take);
        }
        let left = held - take;
        if left > 0.0 {
            if left == held {
                out.push(it.clone());
            } else {
                let mut part = it.clone();
                part["stackCount"] = crate::js::number(left);
                out.push(part);
            }
        }
    }
    out
}

/// `_scrollIngredients(dir)`: the row index stepped and held to [0, rows - 4].
pub fn scroll_ingredients(scroll: f64, count: usize, dir: f64) -> f64 {
    let rows = (count as f64 / INGREDIENT_COLS).ceil();
    crate::js::max(0.0, crate::js::min(crate::js::max(0.0, rows - INGREDIENT_ROWS), scroll + dir))
}

/// The pot: its units, the name label and whether the station's brew is being asked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pot {
    pub cauldron: Vec<Value>,
    pub name_label: String,
    pub brewing: bool,
}

impl Pot {
    /// `_addToCauldron(item)`: one unit of it, while the pot has room and no brew is asked; the label clears.
    pub fn add(&mut self, item: &Value) -> bool {
        if self.cauldron.len() >= CAULDRON_CAPACITY || self.brewing {
            return false;
        }
        self.name_label.clear();
        let mut one = item.clone();
        if let Some(o) = one.as_object_mut() {
            o.insert("stackCount".into(), json!(1));
        }
        self.cauldron.push(one);
        true
    }

    /// `_removeFromCauldron(slot)`.
    pub fn remove(&mut self, slot: usize) -> bool {
        if slot >= self.cauldron.len() || self.brewing {
            return false;
        }
        self.name_label.clear();
        self.cauldron.remove(slot);
        true
    }

    /// `_fillFrom(recipe)`: any ingredient missing from `avail` refuses the whole recipe (REQ_INGREDIENTS) and adds
    /// nothing; else the pot is emptied, each ingredient goes in from the list, and the label takes the recipe's name.
    /// Ok(false) while a brew is asked.
    pub fn fill_from(
        &mut self,
        ingredients: &[f64],
        display_name: &str,
        avail: &[Value],
    ) -> Result<bool, &'static str> {
        if self.brewing {
            return Ok(false);
        }
        let mut pool: Vec<Value> = avail.to_vec();
        let mut found = Vec::new();
        {
            let mut ids: Vec<Option<f64>> =
                pool.iter().map(|it| it.get("templateIndex").and_then(Value::as_f64)).collect();
            for &id in ingredients {
                match ids.iter().position(|x| *x == Some(id)) {
                    Some(at) => {
                        ids.remove(at);
                        found.push(id);
                    }
                    None => return Err(REQ_INGREDIENTS),
                }
            }
        }
        self.cauldron.clear();
        for id in found {
            if let Some(at) = pool.iter().position(|it| it.get("templateIndex").and_then(Value::as_f64) == Some(id)) {
                let it = pool.remove(at);
                self.add(&it);
            }
        }
        self.name_label = display_name.to_string();
        Ok(true)
    }
}

/// The mix's law's answer (`mixCauldron`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixResult {
    Mixed,
    Failed,
}

/// The host's door's answer to a mix (`hooks.brew`).
#[derive(Debug, Clone, PartialEq)]
pub enum BrewDoor {
    /// No door: DFU's mix.
    None,
    /// DFU's mix, and why it earned nothing (said beside the mixed line).
    Classic(Option<String>),
    /// The door takes it: refused at once, or the station's brew asked.
    Door,
}

/// What a press on Mix does.
#[derive(Debug, Clone, PartialEq)]
pub enum MixStep {
    /// An empty pot or a brew being asked: nothing.
    Nothing,
    /// Through the host's door (its refusal, or its brew).
    ThroughDoor,
    /// A potion mixed where acts go through a home: the realm's act is asked with the classic word.
    Ask(Option<String>),
    /// The failed box; the walk then spends the pot.
    Failed,
    /// The potion minted and the mixed box with the word; the walk then spends the pot.
    Mixed(Option<String>),
}

/// `_mix()` without its sound: the door first, then the realm's act for a made potion (`acts_through_home`), then
/// DFU's own mix. A pot that mixed or failed by DFU's mix is then spent (`consumeCauldron`), emptied only when every
/// unit was found.
pub fn mix_step(pot: &Pot, result: MixResult, door: BrewDoor, acts_through_home: bool) -> MixStep {
    if pot.cauldron.is_empty() || pot.brewing {
        return MixStep::Nothing;
    }
    let word = match door {
        BrewDoor::Door => return MixStep::ThroughDoor,
        BrewDoor::Classic(w) => w,
        BrewDoor::None => None,
    };
    if result == MixResult::Mixed && acts_through_home {
        return MixStep::Ask(word);
    }
    match result {
        MixResult::Failed => MixStep::Failed,
        MixResult::Mixed => MixStep::Mixed(word.filter(|w| !w.is_empty())),
    }
}
