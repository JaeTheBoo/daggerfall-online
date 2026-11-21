//! The tavern's menu (src/systems/survival/tavernMenu.js): Climates & Calories' regional menus, the meal, the drink,
//! the water, the blackout and the house's refusals.
//!
//! The window, the gold and the fill's own law (src/systems/survival/items.js `drinkAtSource`) are the host's.

use crate::clock::day_of_year_from_minutes;
use crate::journey::essential_price;
use crate::js::{num_str, to_int32, JsMath};
use crate::survival::{hearty_meal, is_waterskin, water_in, CarriedItem, Survival, SurvivalRules, HARD_RULES};
use crate::survival::{PECKISH_AT, WATERSKIN_CAPACITY_KG};
use crate::travel::climate;

/// The regions' menu keys (regionMenuDay's first switch), by region index.
const MENU_KEY_BY_REGION: [(i64, &str); 44] = [
    (0, "s"),
    (1, "s"),
    (5, "n"),
    (9, "b"),
    (11, "s"),
    (16, "o"),
    (17, "n"),
    (18, "n"),
    (19, "n"),
    (20, "s"),
    (21, "n"),
    (22, "se"),
    (23, "ne"),
    (26, "o"),
    (32, "n"),
    (33, "ne"),
    (34, "ne"),
    (35, "ne"),
    (36, "n"),
    (37, "n"),
    (38, "n"),
    (39, "n"),
    (40, "n"),
    (41, "n"),
    (42, "n"),
    (43, "s"),
    (44, "s"),
    (45, "s"),
    (46, "s"),
    (47, "s"),
    (48, "s"),
    (49, "se"),
    (50, "se"),
    (51, "se"),
    (52, "se"),
    (53, "s"),
    (54, "s"),
    (55, "s"),
    (56, "s"),
    (57, "ne"),
    (58, "n"),
    (59, "n"),
    (60, "n"),
    (61, "s"),
];
fn index_key(table: &[(i64, &'static str)], i: f64) -> Option<&'static str> {
    if i.trunc() != i || !i.is_finite() {
        return None;
    }
    table.iter().find(|(k, _)| *k as f64 == i).map(|(_, v)| *v)
}
/// The climate's menu key, where the region names none (`menuKeyFor`): the Ocean and anything else the North's.
pub fn menu_key_for(climate_index: f64) -> &'static str {
    const BY_CLIMATE: [(i64, &str); 9] = [
        (climate::DESERT2, "s"),
        (climate::DESERT, "s"),
        (climate::SUBTROPICAL, "s"),
        (climate::RAINFOREST, "se"),
        (climate::SWAMP, "se"),
        (climate::WOODLANDS, "n"),
        (climate::HAUNTED_WOODLANDS, "n"),
        (climate::MOUNTAIN_WOODS, "n"),
        (climate::MOUNTAIN, "n"),
    ];
    index_key(&BY_CLIMATE, climate_index).unwrap_or("n")
}
/// The menu's key (`regionMenuDay`): the region's, else the climate's.
pub fn region_menu_day(region_index: f64, climate_index: f64) -> &'static str {
    index_key(&MENU_KEY_BY_REGION, region_index).unwrap_or_else(|| menu_key_for(climate_index))
}
/// The tier by the tavern's quality: under 5 low, under 13 mid, else high.
pub fn menu_tier(quality: f64) -> &'static str {
    if quality < 5.0 {
        "low"
    } else if quality < 13.0 {
        "mid"
    } else {
        "high"
    }
}
pub const BREAKFAST_FROM: f64 = 6.0;
pub const BREAKFAST_UNTIL: f64 = 10.0;
pub const KITCHEN_CLOSED_HOUR: f64 = 5.0;
pub fn breakfast_hours(hour: f64) -> bool {
    (BREAKFAST_FROM..=BREAKFAST_UNTIL).contains(&hour)
}
pub fn kitchen_closed(hour: f64) -> bool {
    hour < BREAKFAST_FROM
}
pub const MEAL_WORTH: f64 = 240.0;
pub const MEAL_MINUTES: f64 = 30.0;
pub const DRINK_MINUTES: f64 = 15.0;
pub const SOFT_DRINK_FATIGUE: f64 = 5.0;
pub const BLACKOUT_WAKE_HOUR: f64 = 6.0;
/// DFU's fatigue points to the pool's units (src/systems/statMods.js FATIGUE_MULTIPLIER).
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// A drink from the sixth on that costs over ten is free on Harvest's End and New Life.
pub const FREE_DRINK_FROM: usize = 5;
pub const FREE_DRINK_OVER: f64 = 10.0;

type Dish = (&'static str, f64);
/// The dish lists, by the mod's names.
pub fn tavern_dishes(list: &str) -> &'static [Dish] {
    match list {
        "breakLow" => &[("Leftovers", 1.0)],
        "breakMid" => &[("Gruel", 2.0), ("Bread and Cheese", 5.0)],
        "breakHigh" => &[("Oatmeal with Berries", 5.0), ("Artisinal Pastries", 8.0), ("Royal Breakfast Plate", 10.0)],
        "nLow" => &[("Baked Apples", 6.0), ("Mystery Sausage", 8.0), ("Grilled Hare", 10.0)],
        "nMid" => &[
            ("Breton Pork Sausage", 7.0),
            ("Cheese Pork Schnitzel", 10.0),
            ("Hare in Garlic Sauce", 12.0),
            ("Highland Rabbit Stew", 15.0),
        ],
        "nHigh" => &[
            ("Gorapple Cheesecake", 10.0),
            ("Apple Cobbler Supreme", 13.0),
            ("Peacock Pie", 15.0),
            ("Rabbit Gnocchi Ragu", 18.0),
            ("Salmon Steak Supreme", 22.0),
        ],
        "neLow" => &[("Velothis Cabbage Soup", 6.0), ("Beetle-Cheese Poutine", 8.0), ("Eidar Radish Salad", 10.0)],
        "neMid" => &[
            ("Cabbage Biscuits", 7.0),
            ("Potato Porridge", 10.0),
            ("Dunmeri Jerked Horse Haunch", 12.0),
            ("Solstheim Elk and Scuttle", 15.0),
        ],
        "neHigh" => &[
            ("Indoril Radish Tartlets", 10.0),
            ("Vvardenfell Ash Yam Loaf", 13.0),
            ("Kwama Egg Quiche", 15.0),
            ("Millet-Stuffed Pork Loin", 18.0),
            ("Akaviri Pork Fried Rice", 22.0),
        ],
        "sLow" => &[("Cantaloupe Bread", 6.0), ("Fishy Stick", 8.0), ("Roasted Corn", 10.0)],
        "sMid" => &[
            ("Beets With Goat Cheese", 7.0),
            ("Venison Pie", 10.0),
            ("Antelope Stew", 12.0),
            ("Parmesan Eels in Watermelon", 15.0),
        ],
        "sHigh" => &[
            ("Roast Anteloupe", 10.0),
            ("Melon-Chevre Salad", 13.0),
            ("Pork Fried Rice", 15.0),
            ("Chili Cheese Corn", 18.0),
            ("Supreme Jambalaya", 22.0),
        ],
        "seLow" => &[("Banana Surprise", 6.0), ("Green Bananas With Garlic", 8.0), ("Banana Cornbread", 10.0)],
        "seMid" => &[
            ("Banana Millet Muffin", 7.0),
            ("Baked Sole With Bananas", 10.0),
            ("Chicken-and-Coconut Fried Rice", 12.0),
            ("Mistral Banana-Bunny Hash", 15.0),
        ],
        "seHigh" => &[
            ("Clan Mother's Banana Pilaf", 10.0),
            ("Stuffed Banana Leaves", 13.0),
            ("Jungle Snake Curry", 15.0),
            ("Banana-Radish Vichyssoise", 18.0),
            ("Spicy Grilled Lizard", 22.0),
        ],
        "balHigh" => &[
            ("Summerset Rainbow Pie", 10.0),
            ("Old Aldmeri Gruel", 13.0),
            ("Pickled Fish Bowl", 25.0),
            ("Direnni Rabbit Bisque", 18.0),
            ("Lillandril Summer Sausage", 22.0),
        ],
        "woMid" => &[
            ("Potato Porridge", 7.0),
            ("Orcish Bratwurst On Bun", 10.0),
            ("Jerall Carrot Cake", 12.0),
            ("Bruma Jugged Rabbit", 15.0),
        ],
        _ => &[],
    }
}
/// The drink lists, by the mod's names.
pub fn tavern_drinks(list: &str) -> &'static [Dish] {
    match list {
        "nLow" => &[("Goats Milk", 1.0), ("Spruce Tea", 2.0), ("Apple Cider", 2.0), ("Ale", 3.0), ("Moonshine", 4.0)],
        "nMid" => &[
            ("Cows Milk", 2.0),
            ("Herbal Tea", 4.0),
            ("Ale", 4.0),
            ("Bitter", 6.0),
            ("Mulled Wine", 8.0),
            ("Red Wine", 12.0),
            ("Rye Liquor", 14.0),
        ],
        "nHigh" => &[
            ("Berry Juice", 3.0),
            ("Herbal Tea", 6.0),
            ("Mint Tea", 6.0),
            ("Ale", 9.0),
            ("Bitter", 12.0),
            ("Port", 18.0),
            ("Mulled Wine", 21.0),
            ("Red Wine", 24.0),
            ("Nereid Wine", 30.0),
        ],
        "neLow" => {
            &[("Goats Milk", 1.0), ("Berry Juice", 2.0), ("Pear Cider", 2.0), ("Ale", 3.0), ("Morrowind Mazte", 4.0)]
        }
        "neMid" => &[
            ("Fruit Juice", 2.0),
            ("Mint Tea", 4.0),
            ("Ale", 4.0),
            ("Weat Beer", 6.0),
            ("Bitter", 8.0),
            ("Acai Mazte", 12.0),
            ("Vvrdenfell Flin", 14.0),
        ],
        "neHigh" => &[
            ("Fruit Juice", 3.0),
            ("Herbal Tea", 6.0),
            ("Mint Tea", 6.0),
            ("Golden Ale", 9.0),
            ("Stout", 12.0),
            ("Mulled Wine", 18.0),
            ("Port Wine", 21.0),
            ("Nereid Wine", 24.0),
            ("Cyrodiil Brandy", 30.0),
        ],
        "sLow" => &[("Camel Milk", 1.0), ("Coffee", 2.0), ("Beer", 2.0), ("Stout", 3.0), ("Rum", 4.0)],
        "sMid" => &[
            ("Fruit Juice", 2.0),
            ("Coffee", 4.0),
            ("Beer", 4.0),
            ("Stout", 6.0),
            ("Bitter", 8.0),
            ("Wine", 12.0),
            ("Rum", 14.0),
        ],
        "sHigh" => &[
            ("Fruit Juice", 3.0),
            ("Coffee", 6.0),
            ("Chai Tea", 6.0),
            ("Weat Beer", 9.0),
            ("Beer", 12.0),
            ("Stout", 18.0),
            ("Bitter", 21.0),
            ("Wine", 24.0),
            ("Summerset Wine", 30.0),
        ],
        "woLow" => &[("Goats Milk", 1.0), ("Berry Juice", 2.0), ("Ale", 2.0), ("Mead", 3.0), ("Orc Grog", 4.0)],
        "woMid" => &[
            ("Berry Juice", 2.0),
            ("Mint Tea", 4.0),
            ("Ale", 4.0),
            ("Mead", 6.0),
            ("Mulled Wine", 18.0),
            ("Red Wine", 12.0),
            ("Pine Rye", 14.0),
        ],
        _ => &[],
    }
}
const KEYS: [&str; 6] = ["n", "ne", "se", "s", "b", "o"];
fn by_key(key: &str, lists: [&'static str; 6]) -> &'static str {
    KEYS.iter().position(|k| *k == key).map_or("", |i| lists[i])
}
/// The food list a key serves at a tier (DoFood's switch).
pub fn food_menu(tier: &str, key: &str) -> &'static str {
    match tier {
        "low" => by_key(key, ["nLow", "neLow", "seLow", "sLow", "neLow", "neLow"]),
        "mid" => by_key(key, ["nMid", "neMid", "seMid", "sMid", "neMid", "woMid"]),
        _ => by_key(key, ["nHigh", "neHigh", "seHigh", "sHigh", "balHigh", "neHigh"]),
    }
}
pub fn breakfast_menu(tier: &str) -> &'static str {
    match tier {
        "low" => "breakLow",
        "mid" => "breakMid",
        _ => "breakHigh",
    }
}
/// The drink list a key pours at a tier (DoDrinks' switch).
pub fn drink_menu(tier: &str, key: &str) -> &'static str {
    match tier {
        "low" => by_key(key, ["nLow", "neLow", "sLow", "sLow", "neLow", "woLow"]),
        "mid" => by_key(key, ["nMid", "neMid", "sMid", "sMid", "neMid", "woMid"]),
        _ => by_key(key, ["nHigh", "neHigh", "sHigh", "sHigh", "neHigh", "neHigh"]),
    }
}
/// A drink's alcohol by its place in its tier's list; nought is a soft drink.
pub fn drink_alcohol(tier: &str) -> &'static [f64] {
    match tier {
        "low" => &[0.0, 0.0, 10.0, 12.0, 25.0],
        "mid" => &[0.0, 0.0, 10.0, 12.0, 15.0, 20.0, 30.0],
        _ => &[0.0, 0.0, 0.0, 10.0, 12.0, 15.0, 20.0, 20.0, 40.0],
    }
}

pub mod text {
    pub const CLOSED: &str = "Sorry, breakfast starts at dawn.";
    pub const CLOSED_NIGHT: &str = "Sorry, the kitchen is closed for the night.";
    pub const TOO_FULL: &str = "You are too full to finish your meal. The rest goes to waste.";
    pub const INVIGORATED: &str = "You feel invigorated by the meal. You are well fed.";
    pub const FORTIFIED: &str = "The drink fortifies you.";
    pub const REFRESHED: &str = "The drink refreshes you.";
    pub const GETTING_DRUNK: &str = "You are getting drunk...";
    pub const VERY_DRUNK: &str = "You are very drunk...";
    pub const BLACKOUT: &str = "The room spins. You black out.";
    pub const WOKE: &str = "You wake on the tavern floor at dawn, stiff and sore.";
    pub const WOKE_NO_DAWN: &str = "You wake on the tavern floor, stiff and sore.";
    pub const CUT_OFF: &str = "The barkeep shakes their head: that one would put you on the floor.";
    pub const FULL_FOR_MEAL: &str = "You are too full to eat a meal yet.";
    pub const NO_GOLD: &str = "You do not have enough gold.";
    pub const DRINKS_HEADER: &str = "--- Drinks ---";
    pub const WATER: &str = "Fill your waterskins";
    pub const NO_SKIN: &str = "You carry no waterskin.";
    pub const SKINS_FULL: &str = "Your waterskins are full.";
}

/// The water's price (`innWaterPrice`): the list's cheapest soft drink, else its cheapest. `(price, strength)`.
pub fn inn_water_price(drinks: &[(f64, f64)]) -> f64 {
    let soft: Vec<f64> = drinks.iter().filter(|d| to_int32(d.1) <= 0).map(|d| d.0).collect();
    let prices = if soft.is_empty() { drinks.iter().map(|d| d.0).collect() } else { soft };
    prices.into_iter().fold(f64::INFINITY, JsMath::js_min)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Food,
    Header,
    Water,
    Drink,
}
/// A row of the picker: food carries its `worth`, a drink its `strength`.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuRow {
    pub text: String,
    pub kind: RowKind,
    pub name: Option<&'static str>,
    pub price: f64,
    pub worth: Option<f64>,
    pub strength: Option<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TavernMenu {
    pub rows: Vec<MenuRow>,
    pub closed: bool,
    pub closed_text: Option<&'static str>,
    pub key: &'static str,
    pub tier: &'static str,
    pub list: &'static str,
}
fn priced(price: f64, name: &str) -> String {
    format!("{:>2} gold   {name}", num_str(price))
}
/// Harvest's End or New Life on the world's classic minute (src/systems/holidays.js `getHolidayId`): days 237 and 1, both kept in
/// every region.
pub fn free_drink_day(minutes: f64) -> bool {
    let day = day_of_year_from_minutes(minutes);
    day == 1.0 || day == 237.0
}
/// The menu as the picker shows it (`tavernMenu`): the food (breakfast six to ten), the drinks header, the water, the
/// drinks. `minutes` is the world's classic minute, for the holidays; online every row costs its essential half.
pub fn tavern_menu(
    climate_index: f64,
    region_index: f64,
    quality: f64,
    hour: f64,
    minutes: Option<f64>,
    online: bool,
) -> TavernMenu {
    let cost = |p: f64| essential_price(p, online);
    let key = region_menu_day(region_index, climate_index);
    let tier = menu_tier(quality);
    let closed = kitchen_closed(hour);
    let closed_text = closed.then_some(if hour == KITCHEN_CLOSED_HOUR { text::CLOSED } else { text::CLOSED_NIGHT });
    let list = if breakfast_hours(hour) { breakfast_menu(tier) } else { food_menu(tier, key) };
    let mut rows = vec![];
    if !closed {
        for &(name, price) in tavern_dishes(list) {
            rows.push(MenuRow {
                text: priced(cost(price), name),
                kind: RowKind::Food,
                name: Some(name),
                price: cost(price),
                worth: Some(MEAL_WORTH),
                strength: None,
            });
        }
    }
    rows.push(MenuRow {
        text: text::DRINKS_HEADER.into(),
        kind: RowKind::Header,
        name: None,
        price: 0.0,
        worth: None,
        strength: None,
    });
    let alcohol = drink_alcohol(tier);
    let drinks: Vec<(&'static str, f64, f64)> = tavern_drinks(drink_menu(tier, key))
        .iter()
        .enumerate()
        .map(|(i, &(n, p))| (n, p, alcohol.get(i).copied().unwrap_or(f64::NAN)))
        .collect();
    let water = inn_water_price(&drinks.iter().map(|d| (d.1, d.2)).collect::<Vec<_>>());
    rows.push(MenuRow {
        text: priced(cost(water), text::WATER),
        kind: RowKind::Water,
        name: Some(text::WATER),
        price: cost(water),
        worth: None,
        strength: None,
    });
    let holiday = minutes.is_some_and(|m| m.is_finite() && free_drink_day(m));
    for (i, &(name, p, strength)) in drinks.iter().enumerate() {
        let price = if holiday && i >= FREE_DRINK_FROM && p > FREE_DRINK_OVER { 0.0 } else { p };
        rows.push(MenuRow {
            text: priced(cost(price), name),
            kind: RowKind::Drink,
            name: Some(name),
            price: cost(price),
            worth: None,
            strength: Some(strength),
        });
    }
    TavernMenu { rows, closed, closed_text, key, tier, list }
}

/// The hunger a meal is eaten at: at its end, its half hour passed (`mealHunger`).
pub fn meal_hunger(s: Option<&Survival>, now: f64) -> f64 {
    now + MEAL_MINUTES - s.map_or(now + MEAL_MINUTES, |s| s.last_ate)
}
/// The meal's answer: served or wasted, its line, its minutes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Served {
    pub ok: bool,
    pub text: &'static str,
    pub minutes: f64,
}
/// The meal eaten (`tavernEat`): too full wastes it (charged, the eater left fed); else the worth banks, never more
/// than four hours ahead, and the meal's hold starts. CLIENT-DECIDES: the client writes the hunger.
pub fn tavern_eat(s: &mut Survival, now: f64, worth: f64) -> Served {
    let end = now + MEAL_MINUTES;
    let hunger = meal_hunger(Some(s), now);
    if hunger < worth {
        s.last_ate = end;
        return Served { ok: false, text: text::TOO_FULL, minutes: MEAL_MINUTES };
    }
    if hunger > worth + PECKISH_AT {
        s.last_ate = end - PECKISH_AT;
    }
    s.last_ate += worth;
    hearty_meal(s, end);
    Served { ok: true, text: text::INVIGORATED, minutes: MEAL_MINUTES }
}
fn rules_of(rules: Option<&SurvivalRules>) -> &SurvivalRules {
    rules.unwrap_or(&HARD_RULES)
}
/// Whether the barkeep pours (`tavernPour`): the refusal's line, or none. A tier with the blackout always pours; one
/// without refuses the drink past the endurance; a soft drink always pours.
pub fn tavern_pour(
    s: Option<&Survival>,
    strength: f64,
    endurance: f64,
    rules: Option<&SurvivalRules>,
) -> Option<&'static str> {
    let st = f64::from(to_int32(strength));
    if rules_of(rules).blackout || st <= 0.0 {
        return None;
    }
    (s.map_or(0.0, |s| s.drunk) + st > endurance).then_some(text::CUT_OFF)
}
/// Whether the house serves this row (`tavernOrder`), asked before the coin: the refusal's line, or none. `items` is
/// the player's pack, for the water.
pub fn tavern_order(
    s: Option<&Survival>,
    now: f64,
    row: &MenuRow,
    endurance: f64,
    rules: Option<&SurvivalRules>,
    items: &[CarriedItem],
) -> Option<&'static str> {
    match row.kind {
        RowKind::Drink => tavern_pour(s, row.strength.unwrap_or(f64::NAN), endurance, rules),
        RowKind::Water => inn_water_order(items),
        RowKind::Food if !rules_of(rules).wasted_meal && meal_hunger(s, now) < row.worth.unwrap_or(0.0) => {
            Some(text::FULL_FOR_MEAL)
        }
        _ => None,
    }
}
/// Whether there is a skin to fill: none carried, or all full, refuses.
pub fn inn_water_order(items: &[CarriedItem]) -> Option<&'static str> {
    let skins: Vec<&CarriedItem> = items.iter().filter(|i| is_waterskin(i)).collect();
    if skins.is_empty() {
        Some(text::NO_SKIN)
    } else if skins.iter().all(|i| WATERSKIN_CAPACITY_KG - water_in(i) <= 0.0) {
        Some(text::SKINS_FULL)
    } else {
        None
    }
}

/// A drink's answer: the line, a blackout, the minutes, and what it gives the body (fatigue points, magicka).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drunk {
    pub text: &'static str,
    pub blackout: bool,
    pub minutes: f64,
    pub fatigue: Option<f64>,
    pub magicka: Option<f64>,
}
/// The drink (`tavernDrink`): the thirst quenched whole, the counter up; past the endurance the blackout (a tier
/// with one), past half the drunk lines, else it fortifies or refreshes. CLIENT-DECIDES: the client writes the
/// thirst and the drunk counter.
pub fn tavern_drink(s: &mut Survival, strength: f64, endurance: f64, rules: Option<&SurvivalRules>) -> Drunk {
    let st = f64::from(to_int32(strength));
    s.thirst = 0.0;
    s.drunk += st;
    let d = |text, blackout, gives: Option<(f64, f64)>| Drunk {
        text,
        blackout,
        minutes: DRINK_MINUTES,
        fatigue: gives.map(|g| g.0),
        magicka: gives.map(|g| g.1),
    };
    if s.drunk > endurance && rules_of(rules).blackout {
        return d(text::BLACKOUT, true, None);
    }
    if s.drunk > endurance / 2.0 {
        return d(if s.drunk > endurance - 10.0 { text::VERY_DRUNK } else { text::GETTING_DRUNK }, false, None);
    }
    if st > 0.0 {
        return d(text::FORTIFIED, false, Some((st, st)));
    }
    d(text::REFRESHED, false, Some((SOFT_DRINK_FATIGUE, 0.0)))
}
/// What a drink gives the body (`tavernRefresh`): its fatigue points in the pool's units and its magicka, each up to
/// its pool. CLIENT-DECIDES: the client writes the vitals.
pub fn tavern_refresh(
    fatigue: &mut Option<f64>,
    max_fatigue: f64,
    magicka: &mut Option<f64>,
    max_magicka: Option<f64>,
    r: &Drunk,
) {
    if let Some(f) = r.fatigue.filter(|f| *f > 0.0) {
        *fatigue = Some(max_fatigue.js_min(fatigue.unwrap_or(0.0) + f * FATIGUE_MULTIPLIER));
    }
    if let Some(m) = r.magicka.filter(|m| *m > 0.0) {
        *magicka = Some(max_magicka.unwrap_or(f64::INFINITY).js_min(magicka.unwrap_or(0.0) + m));
    }
}
fn sky_minute(sky: f64) -> f64 {
    ((sky % 1440.0) + 1440.0) % 1440.0
}
/// The blackout's night (`blackout`): the counter down to a hangover's worth; answers the minutes to the sky's six.
pub fn blackout(s: &mut Survival, sky: f64, endurance: f64) -> f64 {
    s.drunk = (endurance / 4.0).trunc();
    let minute = sky_minute(sky);
    let wake = BLACKOUT_WAKE_HOUR * 60.0;
    wake - minute + if minute >= wake { 1440.0 } else { 0.0 }
}
/// The waking line: "at dawn" only under a sky at six (`blackoutWaking`).
pub fn blackout_waking(sky: f64) -> &'static str {
    if (sky_minute(sky) / 60.0).trunc() == BLACKOUT_WAKE_HOUR {
        text::WOKE
    } else {
        text::WOKE_NO_DAWN
    }
}
