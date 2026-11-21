//! The seven rest supplies (src/systems/rest/restItems.js, src/systems/rest/restItemRows.js): their rows, their card lines, their
//! uses, the shelves that sell them and the piles and foes that drop them.
//!
//! Item minting, the use handlers' registry and the loot hooks are the item crate's and the host's; this is the rules
//! they run. Rolls come in as an injected `roll` answering [0, 1), as the JS's `rolls`.
//!
//! Full paths of the JS this module ports: `src/systems/rest/restItemRows.js`.

use crate::js::{round, JsMath};
use crate::survival::{sleep_stage, waking_held, Survival, WAKING_DEBT_HOURS};

/// The templates (1700-1706).
pub mod item {
    pub const BEDROLL: i64 = 1700;
    pub const EMBER_JAR: i64 = 1701;
    pub const FIREWOOD: i64 = 1702;
    pub const TONIC: i64 = 1703;
    pub const CANDLE: i64 = 1704;
    pub const SALTS: i64 = 1705;
    pub const DRAUGHT: i64 = 1706;
}
pub const REST_ITEM_GROUP: &str = "UselessItems2";
pub const BEDROLL_NIGHTS: f64 = 10.0;
pub const FIREWOOD_NIGHTS: f64 = 3.0;
pub const CANDLE_USES: f64 = 3.0;
pub const SALTS_USES: f64 = 3.0;
pub const BEDROLL_CHANNEL_SECONDS: f64 = 10.0;
pub const EMBER_JAR_MINUTES: f64 = 180.0;
pub const TONIC_FATIGUE: f64 = 0.4;
pub const TONIC_SLEEP_HOURS: f64 = 4.0;
pub const CANDLE_MAGICKA: f64 = 0.5;
pub const SALTS_MINUTES: f64 = 60.0;
pub const SALTS_DEBT_HOURS: f64 = WAKING_DEBT_HOURS;
pub const DRAUGHT_SPENT_MINUTES: f64 = 60.0;

/// Is this one of the seven?
pub fn is_rest_item(template_index: i64) -> bool {
    (item::BEDROLL..=item::DRAUGHT).contains(&template_index)
}

/// A supply's row: what the item card and the shelves show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestItemRow {
    pub index: i64,
    pub name: &'static str,
    pub base_weight: f64,
    /// Its charges.
    pub hit_points: f64,
    pub base_price: f64,
    pub rarity: f64,
    pub icon: (i64, i64),
    pub stackable: bool,
}
impl RestItemRow {
    /// A charged supply is never mended.
    pub fn is_not_repairable(&self) -> bool {
        !self.stackable
    }
}
#[allow(clippy::too_many_arguments)]
const fn row(
    index: i64,
    name: &'static str,
    base_weight: f64,
    hit_points: f64,
    base_price: f64,
    rarity: f64,
    icon: (i64, i64),
    stackable: bool,
) -> RestItemRow {
    RestItemRow { index, name, base_weight, hit_points, base_price, rarity, icon, stackable }
}
/// The twigs' picture, shared with the professions' kindling.
pub const ICON_TWIGS: (i64, i64) = (254, 9);
pub const REST_ITEM_ROWS: [RestItemRow; 7] = [
    row(item::BEDROLL, "Bedroll", 2.5, BEDROLL_NIGHTS, 80.0, 1.0, (204, 8), false),
    row(item::EMBER_JAR, "Ember Jar", 0.5, 1.0, 15.0, 1.0, (218, 0), true),
    row(item::FIREWOOD, "Firewood", 1.5, 1.0, 8.0, 1.0, ICON_TWIGS, true),
    row(item::TONIC, "Restorative Tonic", 0.2, 1.0, 30.0, 2.0, (205, 11), true),
    row(item::CANDLE, "Meditation Candle", 0.3, CANDLE_USES, 35.0, 3.0, (210, 3), false),
    row(item::SALTS, "Waking Salts", 0.1, SALTS_USES, 40.0, 3.0, (205, 3), false),
    row(item::DRAUGHT, "Sleeping Draught", 0.2, 1.0, 45.0, 3.0, (211, 49), true),
];
pub fn rest_item_row(template_index: i64) -> Option<&'static RestItemRow> {
    REST_ITEM_ROWS.iter().find(|r| r.index == template_index)
}

pub mod text {
    pub const TONIC: &str = "You drink the tonic. Your weariness lifts.";
    pub const TONIC_SLEEP: &str =
        "You drink the tonic. Your weariness lifts, and you will not need sleep for a while longer.";
    pub const CANDLE_LIT: &str = "You light the candle. Rest to kneel and meditate before it.";
    pub const CANDLE_NOT_CARRIED: &str = "Carry the candle in your pack to light it.";
    pub const MEDITATED: &str = "You meditate before the candle. Your mind clears.";
    pub const CANDLE_OUT: &str = "The candle burns down to nothing.";
    pub const SALTS: &str =
        "The salts sting your nose and you are wide awake. Your weariness will not trouble you for an hour.";
    pub const SALTS_NOT_TIRED: &str = "You are not weary enough to need the salts.";
    pub const SALTS_ARC_OFF: &str = "The salts sting your nose, but you were not tired.";
    pub const SALTS_END: &str = "The salts wear off, and all your weariness returns at once.";
    pub const SALTS_HELD: &str = "The last dose of salts has not yet worn off.";
    pub const DRAUGHT: &str = "You drink the draught. Tonight you will sleep as well as in a bed.";
    pub const DRAUGHT_HELD: &str = "You have already taken a draught for tonight.";
    pub const BEDROLL_LAID: &str = "You lay out your bedroll.";
    pub const BEDROLL_WORN: &str = "Your bedroll is worn through.";
    pub const EMBER_LIT: &str = "You tip out the embers and a fire catches.";
    pub const FIREWOOD_FULL: &str = "Your Campfire cannot take any more fuel.";
    pub const FIREWOOD_NONE: &str = "You have no Campfire to feed.";
    pub const NOT_ONLINE: &str = "This cannot yet be used in the realm.";
}
/// "You feed the fire. It has 3 nights of fuel."
pub fn firewood_fed(n: f64) -> String {
    format!(
        "You feed the fire. It has {} {} of fuel.",
        crate::js::num_str(n),
        if n == 1.0 { "night" } else { "nights" }
    )
}

fn charges(n: f64, one: &str, many: &str) -> String {
    format!("{} {} left", crate::js::num_str(n), if n == 1.0 { one } else { many })
}
/// A supply's card lines (`restItemLines`): `condition` its charges left (none reads 0).
pub fn rest_item_lines(template_index: i64, condition: Option<f64>) -> Vec<String> {
    let n = condition.unwrap_or(0.0);
    let pct = |f: f64| crate::js::num_str(round(f * 100.0));
    match template_index {
        item::BEDROLL => vec![charges(n, "night", "nights"), "A rough night's sleep anywhere you could camp.".into()],
        item::EMBER_JAR => vec!["Makes a fire for one night. The fire cannot be carried.".into()],
        item::FIREWOOD => vec![format!("Adds {} nights of fuel to a Campfire.", crate::js::num_str(FIREWOOD_NIGHTS))],
        item::TONIC => vec![
            format!("Restores {}% of your fatigue.", pct(TONIC_FATIGUE)),
            format!("With Climates & Calories, sleep can wait {} hours more.", crate::js::num_str(TONIC_SLEEP_HOURS)),
        ],
        item::CANDLE => vec![
            charges(n, "use", "uses"),
            format!("Meditate by it to restore {}% of your magicka.", pct(CANDLE_MAGICKA)),
        ],
        item::SALTS => {
            vec![charges(n, "use", "uses"), "Keeps weariness away for an hour, then it returns all at once.".into()]
        }
        item::DRAUGHT => vec!["Your next night counts as sleeping in a bed.".into()],
        _ => vec![],
    }
}

/// One charge off (`spendCharge`): the charges left, never below 0. Answers whether the item is spent (and leaves
/// the list).
pub fn spend_charge(condition: &mut Option<f64>) -> bool {
    let n = 0f64.js_max(condition.unwrap_or(1.0) - 1.0);
    *condition = Some(n);
    // `n > 0` is false for NaN: a NaN charge is spent, as the JS's.
    n <= 0.0 || n.is_nan()
}

/// The tonic (`useTonic`): `fatigue` raised by 40% of `max_fatigue`; with Climates & Calories on (`survival`), the
/// sleep debt four hours lighter. Answers the line. CLIENT-DECIDES: the client writes the fatigue and the debt.
pub fn use_tonic(fatigue: &mut Option<f64>, max_fatigue: f64, survival: Option<&mut Survival>) -> &'static str {
    *fatigue = Some(max_fatigue.js_min(fatigue.unwrap_or(0.0) + round(max_fatigue * TONIC_FATIGUE)));
    let mut sleep = false;
    if let Some(s) = survival {
        sleep = s.sleep_debt > 0.0;
        s.sleep_debt = 0f64.js_max(s.sleep_debt - TONIC_SLEEP_HOURS);
    }
    if sleep {
        text::TONIC_SLEEP
    } else {
        text::TONIC
    }
}

/// What a dose of salts did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Salts {
    /// The arc off, or no character: nothing held.
    ArcOff,
    NotTired,
    /// A dose still holds.
    Held,
    /// Taken: an hour held, one charge spent.
    Taken,
}
impl Salts {
    pub fn text(self) -> &'static str {
        match self {
            Salts::ArcOff => text::SALTS_ARC_OFF,
            Salts::NotTired => text::SALTS_NOT_TIRED,
            Salts::Held => text::SALTS_HELD,
            Salts::Taken => text::SALTS,
        }
    }
}
/// The salts (`useSalts`): with the arc on, an hour of the character's clock with the sleep's penalties held off.
/// The caller spends a charge on [`Salts::Taken`].
pub fn use_salts(survival: Option<&mut Survival>, now: f64) -> Salts {
    let Some(s) = survival else { return Salts::ArcOff };
    if sleep_stage(s.sleep_debt) == "rested" {
        return Salts::NotTired;
    }
    if waking_held(s, now) {
        return Salts::Held;
    }
    s.waking_until = Some(s.waking_until.unwrap_or(0.0).js_max(now) + SALTS_MINUTES);
    Salts::Taken
}

/// The draught (`useDraught`): the next night a bed's. Answers whether it was taken (one off the stack).
pub fn use_draught(draught: &mut bool) -> bool {
    if *draught {
        return false;
    }
    *draught = true;
    true
}

/// The candle's kneel held to its end (`meditate`): `magicka` raised by half its max. Answers the wake line by
/// whether the charge spent was its last.
pub fn meditate(magicka: &mut Option<f64>, max_magicka: Option<f64>, condition: &mut Option<f64>) -> String {
    let max = max_magicka.unwrap_or(0.0);
    *magicka = Some(max.js_min(magicka.unwrap_or(0.0) + round(max * CANDLE_MAGICKA)));
    if spend_charge(condition) {
        format!("{} {}", text::MEDITATED, text::CANDLE_OUT)
    } else {
        text::MEDITATED.into()
    }
}

/// A shop's rest shelf: each template's count range, inclusive.
pub const GENERAL_STORE_SHELF: [(i64, f64, f64); 4] =
    [(item::BEDROLL, 0.0, 1.0), (item::EMBER_JAR, 1.0, 3.0), (item::FIREWOOD, 2.0, 5.0), (item::TONIC, 0.0, 2.0)];
pub const ALCHEMIST_SHELF: [(i64, f64, f64); 4] =
    [(item::TONIC, 1.0, 3.0), (item::SALTS, 0.0, 2.0), (item::DRAUGHT, 1.0, 2.0), (item::CANDLE, 1.0, 2.0)];
pub fn rest_shelf(kind: &str) -> &'static [(i64, f64, f64)] {
    match kind {
        "GeneralStore" => &GENERAL_STORE_SHELF,
        "Alchemist" => &ALCHEMIST_SHELF,
        _ => &[],
    }
}
/// The shelf's stock (`restItemsStock`): the templates, one entry an item. `available` is `restItemsAvailable`
/// (online the switch, offline Climates & Calories); a Bedroll's count is drawn offline but none is stocked.
pub fn rest_items_stock(
    kind: &str,
    quality: f64,
    roll: &mut dyn FnMut() -> f64,
    online: bool,
    available: bool,
) -> Vec<i64> {
    if !available {
        return vec![];
    }
    let mut out = vec![];
    for &(t, lo, hi) in rest_shelf(kind) {
        let n = lo + (roll() * (hi - lo + 1.0)).floor() + if quality >= 15.0 && hi > 0.0 { 1.0 } else { 0.0 };
        if t == item::BEDROLL && !online {
            continue;
        }
        let mut i = 0.0;
        while i < n {
            out.push(t);
            i += 1.0;
        }
    }
    out
}

/// A deep pile's (keys J-O) chances, percent.
pub const REST_PILE_CHANCES: [(i64, f64); 6] = [
    (item::EMBER_JAR, 6.0),
    (item::TONIC, 6.0),
    (item::FIREWOOD, 4.0),
    (item::CANDLE, 2.0),
    (item::SALTS, 2.0),
    (item::DRAUGHT, 2.0),
];
/// A looting foe's chances, percent.
pub const REST_FOE_CHANCES: [(i64, f64); 5] =
    [(item::EMBER_JAR, 3.0), (item::TONIC, 3.0), (item::CANDLE, 1.0), (item::SALTS, 1.0), (item::DRAUGHT, 1.0)];

/// A knob `quarters` of the loot buff's way from `before` to `after` (src/systems/renownLoot.js `lootEased`), to nine places.
pub fn loot_eased(before: f64, after: f64, quarters: f64) -> f64 {
    round((before + ((after - before) * quarters) / 4.0) * 1e9) / 1e9
}
/// A table at `quarters` of the buff (`restLootChances`): online the step starts from none.
pub fn rest_loot_chances(chances: &[(i64, f64)], quarters: f64) -> Vec<(i64, f64)> {
    if quarters == 4.0 {
        return chances.to_vec();
    }
    chances.iter().map(|&(t, pct)| (t, loot_eased(0.0, pct, quarters))).collect()
}
/// A pile's or a foe's roll (`rollRestLoot`): each template at its chance, one roll each. CLIENT-DECIDES: offline the
/// client rolls its own loot.
pub fn roll_rest_loot(chances: &[(i64, f64)], roll: &mut dyn FnMut() -> f64, available: bool) -> Vec<i64> {
    if !available {
        return vec![];
    }
    chances.iter().filter(|&&(_, pct)| roll() * 100.0 < pct).map(|&(t, _)| t).collect()
}
/// A pile key in LootTables' J-O window (`isDeepPileKey`), by its first UTF-16 unit.
pub fn is_deep_pile_key(key: &str) -> bool {
    key.encode_utf16().next().is_some_and(|c| (74..=79).contains(&c))
}
