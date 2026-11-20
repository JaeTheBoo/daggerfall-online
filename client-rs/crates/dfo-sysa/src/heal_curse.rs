//! `src/systems/healCurse.js`: the temple's second row under Cure Disease, the curse lifted: vampirism and lycanthropy
//! turned, and either one still in the blood. A rite, priced at HEAL_CURSE_BASE through the region's adjustment and the
//! hall's quality.

use serde_json::Value;

use crate::js::{jsmath, locale_en, round, to_int32, truthy};

pub const HEAL_CURSE_BASE: f64 = 12000.0;
pub const HEAL_CURSE_ROW: &str = "Heal Curse";
pub const HEAL_CURSE_KEY: &str = "KeyH";

/// `curseOf(entity)`: turned vampire, turned beast, and the curses caught but not yet turned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Curse {
    pub vampire: bool,
    pub were: bool,
    pub blood: usize,
}

fn effects(entity: &Value) -> &[Value] {
    entity.get("activeEffects").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// `/vamp|lycan|were/i` over an infection's `key ?? infection`.
fn blood_curse(e: &Value) -> bool {
    let k = match e.get("key").filter(|v| !v.is_null()) {
        Some(v) => crate::js::js_string(v),
        None => e.get("infection").filter(|v| !v.is_null()).map(crate::js::js_string).unwrap_or_default(),
    }
    .to_lowercase();
    ["vamp", "lycan", "were"].iter().any(|w| k.contains(w))
}

fn live_infection(e: &Value) -> bool {
    e.get("infection").is_some_and(truthy) && !e.get("ended").is_some_and(truthy)
}

fn live_racial(entity: &Value, racial: &str) -> bool {
    effects(entity).iter().any(|a| {
        a.get("kind").and_then(Value::as_str) == Some("racialOverride")
            && a.get("racial").and_then(Value::as_str) == Some(racial)
            && !a.get("ended").is_some_and(truthy)
    })
}

/// `curseOf(entity)`.
pub fn curse_of(entity: &Value) -> Curse {
    Curse {
        vampire: live_racial(entity, "vampirism"),
        were: live_racial(entity, "lycanthropy"),
        blood: effects(entity).iter().filter(|e| live_infection(e) && blood_curse(e)).count(),
    }
}

/// `bearsCurse(entity)`.
pub fn bears_curse(entity: &Value) -> bool {
    let c = curse_of(entity);
    c.vampire || c.were || c.blood > 0
}

/// `healCursePrice({ priceAdjustment, quality })`: per thousand, and a tenth either way for the hall's quality.
pub fn heal_curse_price(price_adjustment: f64, quality: f64) -> f64 {
    let q = jsmath::max(0.0, jsmath::min(20.0, f64::from(to_int32(quality))));
    jsmath::max(1.0, round(HEAL_CURSE_BASE * (price_adjustment / 1000.0) * (1.1 - q * 0.01)))
}

/// `healCurseOffer` / `healCursePaid`'s answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CurseRite {
    None,
    Offer {
        cost: f64,
        curse: Curse,
    },
    NotEnoughGold {
        cost: f64,
    },
    /// Paid: the caller deducts `cost` and lifts the curse ([`heal_curse_lift_blood`] and the two cures).
    Lifted {
        cost: f64,
    },
}

/// `healCurseOffer(entity, deps)`.
pub fn heal_curse_offer(entity: &Value, price_adjustment: f64, quality: f64) -> CurseRite {
    let curse = curse_of(entity);
    if !curse.vampire && !curse.were && curse.blood == 0 {
        return CurseRite::None;
    }
    CurseRite::Offer { cost: heal_curse_price(price_adjustment, quality), curse }
}

/// `healCursePaid(entity, deps)`'s decision over the purse (`totalGoldAmount`).
pub fn heal_curse_paid(entity: &Value, price_adjustment: f64, quality: f64, gold: f64) -> CurseRite {
    match heal_curse_offer(entity, price_adjustment, quality) {
        CurseRite::Offer { cost, .. } if gold < cost => CurseRite::NotEnoughGold { cost },
        CurseRite::Offer { cost, .. } => CurseRite::Lifted { cost },
        _ => CurseRite::None,
    }
}

/// `healCurseLift`'s first part: every live blood curse ended, and the turn it counted toward cancelled. Answers how
/// many went; `cureLycanthropy` and `cureVampirism` (dfo-powers' forms) end the turned curses after it.
pub fn heal_curse_lift_blood(entity: &mut Value) -> usize {
    let mut went = 0;
    if let Some(list) = entity.get_mut("activeEffects").and_then(Value::as_array_mut) {
        for e in list.iter_mut() {
            if live_infection(e) && blood_curse(e) {
                e["ended"] = Value::Bool(true);
                went += 1;
            }
        }
    }
    if went > 0 {
        entity["timeToBecomeVampireOrWerebeast"] = Value::from(0);
    }
    went
}

/// `healCurseText.none`.
pub const HEAL_CURSE_TEXT_NONE: &str = "You bear no curse that the Divines need lift.";
/// `healCurseText.lifted`.
pub const HEAL_CURSE_TEXT_LIFTED: &str =
    "The priests chant over you through the long hours. When it is done, the curse is gone.";

/// `healCurseText.offer(cost, curse)`.
pub fn heal_curse_offer_text(cost: f64, c: &Curse) -> [String; 3] {
    let what = if c.vampire {
        "The blood-hunger of the vampire"
    } else if c.were {
        "The beast within you"
    } else {
        "A curse in your blood"
    };
    [
        format!("{what} can be lifted here."),
        "Every gift and every weakness it gave you will go with it.".into(),
        format!("The rite costs {} gold. Will you have it done?", locale_en(cost)),
    ]
}

/// `healCurseText.poor(cost)`.
pub fn heal_curse_poor_text(cost: f64) -> String {
    format!("The rite costs {} gold, more than you carry.", locale_en(cost))
}
