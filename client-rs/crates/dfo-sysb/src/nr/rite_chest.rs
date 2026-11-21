//! The rite's chest (src/systems/riteChest.js): what one chest holds for its opener's level, and the day's memory a
//! character keeps of the rite. The pieces' mint (setItemFields, mintCondition) and the brand's armour
//! (createRandomArmor, applyRarity) are the loot crates'; this answers what the rolls draw. CLIENT-DECIDES: the
//! page rolls the chest's gold, reagents and brand.

use crate::js::round;
use serde_json::{Map, Value};

/// Gold a level of the opener's, the low and high of the roll.
pub const RITE_CHEST_GOLD: [f64; 2] = [20.0, 40.0];
/// The rite's reagents: (template, group).
pub const RITE_REAGENTS: [(f64, &str); 4] = [
    (69.0, "MetalIngredients"),
    (64.0, "MiscellaneousIngredients1"),
    (39.0, "CreatureIngredients1"),
    (45.0, "CreatureIngredients1"),
];
pub const RITE_REAGENTS_MIN: f64 = 2.0;
pub const RITE_REAGENTS_MAX: f64 = 4.0;
/// A Daedra's Heart: src/net/professionLaw.js `DAEDRA_HEART`.
pub const RITE_HEART: (f64, &str) = (53.0, "CreatureIngredients1");
pub const RITE_HEART_CHANCE: f64 = 0.08;
/// A piece of Dagon's Brand, one chest in this many.
pub const RITE_BRAND_IN: f64 = 20.0;
/// The set the brand bears.
pub const RITE_BRAND_SET: &str = "dagon";

/// What one chest holds: its gold, its reagents in order, and whether a brand comes last.
#[derive(Clone, Debug, PartialEq)]
pub struct RiteChest {
    pub gold: f64,
    pub reagents: Vec<(f64, &'static str)>,
    /// The brand's level: the roll gave one (`riteBrand(level, rolls)` mints it on the same rolls, after these).
    pub brand: Option<f64>,
}

/// `riteChestItems(level, rolls)`'s draws.
pub fn rite_chest_items(level: f64, rolls: &mut dyn FnMut() -> f64) -> RiteChest {
    let lv = crate::js::to_number(Some(&Value::from(level)));
    let lv = crate::js::max(1.0, (if lv.is_nan() || lv == 0.0 { 1.0 } else { lv }).floor());
    let [lo, hi] = RITE_CHEST_GOLD;
    let gold = round(lv * (lo + rolls() * (hi - lo)));
    let n = RITE_REAGENTS_MIN + (rolls() * (RITE_REAGENTS_MAX - RITE_REAGENTS_MIN + 1.0)).floor();
    let mut reagents = Vec::new();
    let mut i = 0.0;
    while i < n {
        let r = if rolls() < RITE_HEART_CHANCE {
            RITE_HEART
        } else {
            RITE_REAGENTS[((rolls() * 4.0).floor() as usize) % RITE_REAGENTS.len()]
        };
        reagents.push(r);
        i += 1.0;
    }
    let brand = (rolls() * RITE_BRAND_IN < 1.0).then_some(lv);
    RiteChest { gold, reagents, brand }
}

/// The mod-save vendor of the day's chest.
pub const RITE_CHEST_SAVE_VENDOR: &str = "RiteChest";
/// The mod-save vendor of the day's memory.
pub const RITE_DAY_SAVE_VENDOR: &str = "RiteDay";
/// The most of one career a day's faithful hold.
const SLAIN_MAX: f64 = 9.0;

/// The day's chest this character opened (`riteChestOpened`, `markRiteChest`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiteChestDay(pub f64);

impl Default for RiteChestDay {
    fn default() -> Self {
        RiteChestDay(-1.0)
    }
}

impl RiteChestDay {
    /// `riteChestOpened(day)`.
    pub fn opened(&self, day: f64) -> bool {
        self.0 == day
    }
    /// `markRiteChest(day)`: a whole day alone.
    pub fn mark(&mut self, day: f64) {
        if crate::js::is_safe_integer(day) {
            self.0 = day;
        }
    }
    /// The save's restore: a whole day, else -1.
    pub fn restore(r: &Value) -> Self {
        RiteChestDay(crate::js::safe_int_v(r.get("day")).unwrap_or(-1.0))
    }
}

/// The day's memory of the rite (`riteMemory`'s record).
#[derive(Clone, Debug, PartialEq)]
pub struct RiteDay {
    pub d: f64,
    /// Slain of each career (key: up to four digits), at most 9.
    pub slain: Map<String, Value>,
    pub fell: f64,
    pub struck: f64,
    pub passed: f64,
    pub said_broken: f64,
}

impl RiteDay {
    /// A blank day `d`.
    pub fn blank(d: f64) -> Self {
        RiteDay { d, slain: Map::new(), fell: 0.0, struck: 0.0, passed: 0.0, said_broken: 0.0 }
    }
    /// `riteMemory(day)`: this character's memory of `day`, a new day's begun blank.
    pub fn memory(&mut self, day: f64) -> &mut Self {
        if self.d != day {
            *self = RiteDay::blank(day);
        }
        self
    }
    /// `riteSeen(day)`: read, never begun.
    pub fn seen(&self, day: f64) -> Option<&Self> {
        (self.d == day).then_some(self)
    }
    /// The save's restore of a record: anything unreadable is a blank day -1.
    pub fn restore(r: &Value) -> Self {
        let Some(d) = crate::js::safe_int_v(r.get("d")) else { return RiteDay::blank(-1.0) };
        let mut slain = Map::new();
        // Object.entries reads an array's slots as keys "0", "1", ...
        let entries: Vec<(String, &Value)> = match r.get("slain") {
            Some(Value::Object(o)) => o.iter().map(|(k, v)| (k.clone(), v)).collect(),
            Some(Value::Array(a)) => a.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
            _ => Vec::new(),
        };
        {
            for (k, v) in entries {
                let key_ok = (1..=4).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_digit());
                if let Some(n) = crate::js::safe_int_v(Some(v)).filter(|&n| key_ok && n > 0.0) {
                    slain.insert(k, crate::js::number(crate::js::min(n, SLAIN_MAX)));
                }
            }
        }
        let bit = |k: &str| if r.get(k).and_then(Value::as_f64) == Some(1.0) { 1.0 } else { 0.0 };
        RiteDay {
            d,
            slain,
            fell: bit("fell"),
            struck: bit("struck"),
            passed: bit("passed"),
            said_broken: bit("saidBroken"),
        }
    }
}
