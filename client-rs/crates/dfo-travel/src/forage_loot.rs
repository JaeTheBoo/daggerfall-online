//! Foraging's law (src/systems/foraging/foragingLaw.js) past its baskets: the twelve templates' names, the six tools'
//! checks and refusals, the yields' draws and lines, the quests each tool starts, the foods, and the three loot hooks'
//! tables and draws.
//!
//! Every draw takes `rng`, answering [0, 1), as the JS's. FORAGE-FIX's quest patches are the quest loader's, not here.

use crate::foraging::{
    attribute_average, attribute_band, basket, basket_block, is_desert_climate, is_foraging_daylight,
};
use crate::foraging::{is_winter_month, pick_one_of};
use crate::js::to_uint32;
use crate::travel::climate;

/// The twelve templates.
pub mod ft {
    pub const WOOD_AXE: i64 = 1600;
    pub const PICK_AXE: i64 = 1601;
    pub const SICKLE: i64 = 1602;
    pub const FISHING_NET: i64 = 1603;
    pub const WOOD_BUNDLE: i64 = 1604;
    pub const FISH: i64 = 1605;
    pub const SPADE: i64 = 1606;
    pub const BASKET: i64 = 1607;
    pub const APPLE: i64 = 1608;
    pub const ORANGE: i64 = 1609;
    pub const MUSHROOM: i64 = 1610;
    pub const EGG: i64 = 1611;
}
pub const FORAGING_GROUP: &str = "UselessItems2";
/// The templates' names (vendor/foraging/ItemTemplates.json).
pub fn template_name(t: i64) -> Option<&'static str> {
    Some(match t {
        ft::WOOD_AXE => "Wood-Axe",
        ft::PICK_AXE => "Pick-Axe",
        ft::SICKLE => "Sickle",
        ft::FISHING_NET => "Fishing-Net",
        ft::WOOD_BUNDLE => "Wood Bundle",
        ft::FISH => "Fish",
        ft::SPADE => "Spade",
        ft::BASKET => "Basket",
        ft::APPLE => "Apple",
        ft::ORANGE => "Orange",
        ft::MUSHROOM => "Mushroom",
        ft::EGG => "Egg",
        _ => return None,
    })
}
pub fn is_foraging_template(t: f64) -> bool {
    (ft::WOOD_AXE as f64..=ft::EGG as f64).contains(&t)
}
/// The six tools, in the console command's order.
pub const TOOL_TEMPLATES: [i64; 6] = [ft::WOOD_AXE, ft::PICK_AXE, ft::SICKLE, ft::FISHING_NET, ft::SPADE, ft::BASKET];
pub fn is_foraging_tool(t: i64) -> bool {
    TOOL_TEMPLATES.contains(&t)
}

// ---- the checks ----

/// The High Rock sea coast's region (src/net/nodeLaw.js SEA_REGION).
pub const SEA_REGION: f64 = 31.0;
/// LOCATION_TYPES the checks read.
pub const GRAVEYARD: f64 = 12.0;
const TOWN_LOCATION_TYPES: [f64; 7] = [0.0, 1.0, 2.0, 3.0, 8.0, 6.0, 5.0];

/// What the checks ask the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForagingWorld {
    pub inside: bool,
    pub inside_dungeon: bool,
    pub inside_castle: bool,
    pub location_type: f64,
    pub in_location_rect: bool,
    pub hour: f64,
    pub climate: f64,
    pub region: f64,
    pub enemies_near: bool,
    pub carried_weight: f64,
    pub max_encumbrance: f64,
    pub swimming: bool,
    /// "None", "Swimming" or "WaterWalking".
    pub exterior_water: String,
}
/// The net's water: any one passes (`netHasWater`).
pub fn net_has_water(w: &ForagingWorld) -> bool {
    w.swimming
        || w.exterior_water == "Swimming"
        || w.exterior_water == "WaterWalking"
        || w.climate == climate::OCEAN as f64
        || w.region == SEA_REGION
}
fn check_fails(check: &str, w: &ForagingWorld) -> bool {
    match check {
        "inside" => w.inside || w.inside_dungeon || w.inside_castle,
        "dungeon" => w.inside_dungeon && !(w.swimming && w.climate == climate::OCEAN as f64),
        "town" => TOWN_LOCATION_TYPES.contains(&w.location_type) && w.in_location_rect && !w.inside,
        "daylight" => !is_foraging_daylight(w.hour),
        "sea" => w.climate == climate::OCEAN as f64,
        "enemies" => w.enemies_near,
        // an unordered compare (NaN) passes, as the IL's blt.un
        "encumbered" => w.carried_weight >= w.max_encumbrance,
        "cemetery" => !(w.in_location_rect && w.location_type == GRAVEYARD),
        "water" => !net_has_water(w),
        _ => false,
    }
}
/// Each tool's checks, in the order its UseItem asks them.
pub fn check_order(t: i64) -> &'static [&'static str] {
    const COMMON: [&str; 6] = ["inside", "town", "daylight", "sea", "enemies", "encumbered"];
    match t {
        ft::WOOD_AXE | ft::PICK_AXE | ft::SICKLE | ft::BASKET => &COMMON,
        ft::FISHING_NET => &["inside", "dungeon", "town", "daylight", "enemies", "encumbered", "water"],
        ft::SPADE => &["inside", "town", "cemetery", "enemies", "encumbered"],
        _ => &[],
    }
}
/// A tool's refusal for a check, verbatim.
pub fn foraging_refusal_text(t: i64, check: &str) -> Option<&'static str> {
    Some(match (t, check) {
        (ft::WOOD_AXE, "inside") => "You cannot find wood to chop in here!",
        (ft::WOOD_AXE, "town") => "You cannot chop wood in a settlement!",
        (ft::WOOD_AXE, "daylight") => "You need daylight to chop wood effectively!",
        (ft::WOOD_AXE, "sea") => "You cannot find wood to chop out here!",
        (ft::WOOD_AXE, "enemies") => "You cannot chop wood with enemies nearby!",
        (ft::WOOD_AXE, "encumbered") => "You cannot chop wood when fully encumbered!",
        (ft::PICK_AXE, "inside") => "You cannot mine in here!",
        (ft::PICK_AXE, "town") => "You cannot mine in a settlement!",
        (ft::PICK_AXE, "daylight") => "You need daylight to mine effectively!",
        (ft::PICK_AXE, "sea") => "You cannot mine out here!",
        (ft::PICK_AXE, "enemies") => "You cannot mine with enemies nearby!",
        (ft::PICK_AXE, "encumbered") => "You cannot mine when fully encumbered!",
        (ft::SICKLE, "inside") => "You cannot forage for plants in here!",
        (ft::SICKLE, "town") => "You cannot forage for plants in a settlement!",
        (ft::SICKLE, "daylight") => "You need daylight to forage for plants effectively!",
        (ft::SICKLE, "sea") => "You cannot forage for plants out here!",
        (ft::SICKLE, "enemies") => "You cannot forage for plants with enemies nearby!",
        (ft::SICKLE, "encumbered") => "You cannot forage for plants when fully encumbered!",
        (ft::FISHING_NET, "inside") => "You cannot fish in here!",
        (ft::FISHING_NET, "town") => "You cannot fish in a settlement!",
        (ft::FISHING_NET, "daylight") => "You need daylight to fish effectively!",
        (ft::FISHING_NET, "enemies") => "You cannot fish with enemies nearby!",
        (ft::FISHING_NET, "encumbered") => "You cannot fish when fully encumbered!",
        (ft::FISHING_NET, "water") => "You need to be in water or on the ocean to fish!",
        (ft::SPADE, "inside") => "You cannot dig up a grave here!",
        (ft::SPADE, "town") => "You cannot dig up a grave in a settlement!",
        (ft::SPADE, "cemetery") => "You can only dig up a grave in a cemetery!",
        (ft::SPADE, "enemies") => "You cannot dig up a grave with enemies nearby!",
        (ft::SPADE, "encumbered") => "You cannot dig up a grave when fully encumbered!",
        (ft::BASKET, "inside") => "You cannot forage for food here!",
        (ft::BASKET, "town") => "You cannot forage for food in a settlement!",
        (ft::BASKET, "daylight") => "You need daylight to forage for food effectively!",
        (ft::BASKET, "sea") => "You cannot forage for food out here!",
        (ft::BASKET, "enemies") => "You cannot forage for food with enemies nearby!",
        (ft::BASKET, "encumbered") => "You cannot forage for food when fully encumbered!",
        _ => return None,
    })
}
/// The first refusal a tool gives here (`foragingRefusal`), or none; `skip` the checks a profession's node is not
/// asked. The net's inside check reads inside or a castle (its dungeon arm follows, in the inside's words).
pub fn foraging_refusal(t: i64, w: &ForagingWorld, skip: &[&str]) -> Option<&'static str> {
    for &check in check_order(t) {
        if skip.contains(&check) {
            continue;
        }
        let fails =
            if check == "inside" && t == ft::FISHING_NET { w.inside || w.inside_castle } else { check_fails(check, w) };
        if fails {
            return foraging_refusal_text(t, if check == "dungeon" { "inside" } else { check });
        }
    }
    None
}

// ---- the yields ----

fn pick<T: Copy>(list: &[T], rng: &mut dyn FnMut() -> f64) -> Option<T> {
    pick_one_of(list.len(), rng()).map(|i| list[i])
}
fn band(a: f64, b: f64) -> usize {
    attribute_band(attribute_average(a, b))
}
const WOOD_DESERT: [[u8; 5]; 4] = [[0, 0, 0, 0, 1], [0, 0, 0, 1, 1], [0, 0, 1, 1, 1], [0, 1, 1, 1, 2]];
const WOOD_OTHER: [[u8; 5]; 4] = [[0, 0, 0, 1, 2], [0, 0, 1, 2, 3], [0, 1, 2, 3, 4], [1, 2, 3, 4, 4]];
/// The Wood-Axe's bundles, by (INT + STR) / 2's band; none for a draw out of range.
pub fn wood_axe_bundles(intelligence: f64, strength: f64, climate: i64, rng: &mut dyn FnMut() -> f64) -> Option<u8> {
    let t = if is_desert_climate(climate) { &WOOD_DESERT } else { &WOOD_OTHER };
    pick(&t[band(intelligence, strength)], rng)
}
const COUNT_WORDS: [&str; 5] = ["", "one", "two", "three", "four"];
fn plural(n: f64) -> &'static str {
    if n == 1.0 {
        ""
    } else {
        "s"
    }
}
fn word(n: f64) -> &'static str {
    if n.trunc() == n && (0.0..=4.0).contains(&n) {
        COUNT_WORDS[n as usize]
    } else {
        "undefined"
    }
}
pub fn wood_axe_message(n: f64) -> String {
    if n <= 0.0 {
        return "You were unable to chop and gather any usable wood!".into();
    }
    format!("You were able to chop and gather {} Wood Bundle{}!", word(n), plural(n))
}
pub const MINING_QUESTS: [&str; 4] = ["MiningQuestWeakest", "MiningQuestWeaker", "MiningQuestWeak", "MiningQuest"];
/// The Pick-Axe's quest, by (INT + AGI) / 2.
pub fn pick_axe_quest(intelligence: f64, agility: f64) -> &'static str {
    MINING_QUESTS[band(intelligence, agility)]
}
/// The Sickle's plant quest by climate, then by the 0-based month.
pub fn sickle_quest(climate: i64, month: f64) -> &'static str {
    if is_desert_climate(climate) {
        "ForageAridPlantsQuest"
    } else if climate == climate::SUBTROPICAL || climate == climate::MOUNTAIN {
        "ForageWinterPlantsQuest"
    } else if climate == climate::SWAMP || climate == climate::RAINFOREST || !is_winter_month(month) {
        "ForageSummerPlantsQuest"
    } else {
        "ForageWinterPlantsQuest"
    }
}
const FISH: [[u8; 6]; 4] = [[0, 0, 0, 1, 1, 2], [0, 0, 1, 1, 2, 2], [0, 1, 2, 2, 3, 3], [1, 2, 2, 3, 3, 4]];
/// The Fishing-Net's catch, by (INT + AGI) / 2's band.
pub fn fishing_count(intelligence: f64, agility: f64, rng: &mut dyn FnMut() -> f64) -> Option<u8> {
    pick(&FISH[band(intelligence, agility)], rng)
}
pub fn fishing_message(n: f64) -> String {
    if n <= 0.0 {
        return "You cast your Fishing Net, but don't catch any Fish!".into();
    }
    format!("You cast your Fishing Net and catch {} Fish!", word(n))
}
pub const GRAVE_QUESTS: [&str; 4] =
    ["GraveRobbingQuestWeakest", "GraveRobbingQuestWeaker", "GraveRobbingQuestWeak", "GraveRobbingQuest"];
pub const GRAVE_CN_QUESTS: [&str; 4] =
    ["GraveRobbingCNQuestWeakest", "GraveRobbingCNQuestWeaker", "GraveRobbingCNQuestWeak", "GraveRobbingCNQuest"];
/// The Spade's quest, by (INT + END) / 2; Cheb's Necromancy's family when that mod is on.
pub fn spade_quest(intelligence: f64, endurance: f64, chebs: bool) -> &'static str {
    (if chebs { GRAVE_CN_QUESTS } else { GRAVE_QUESTS })[band(intelligence, endurance)]
}
/// The Basket's two draws: the count by INT alone, then the food.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BasketDraw {
    pub block: char,
    pub count: Option<u8>,
    pub food: Option<u8>,
}
pub fn basket_draw(intelligence: f64, climate: i64, month: f64, rng: &mut dyn FnMut() -> f64) -> BasketDraw {
    let block = basket_block(climate, month);
    let Some(b) = basket(block) else { return BasketDraw { block, count: None, food: None } };
    let count = pick(&b.counts[attribute_band(intelligence)], rng);
    let food = pick(b.foods, rng);
    BasketDraw { block, count, food }
}
/// Climates & Calories' own fruit and fish, when it is on.
pub fn fish_template(cc: bool) -> i64 {
    if cc {
        crate::survival::template::RAW_FISH
    } else {
        ft::FISH
    }
}
pub fn fruit_template(fruit: &str, cc: bool) -> i64 {
    match (cc, fruit == "Apple") {
        (true, true) => crate::survival::template::APPLE,
        (true, false) => crate::survival::template::ORANGE,
        (false, true) => ft::APPLE,
        (false, false) => ft::ORANGE,
    }
}
/// A Basket find (`basketFind`): the template (none for nothing), how many, the line.
pub fn basket_find(d: &BasketDraw, cc: bool) -> (Option<i64>, f64, String) {
    let count = d.count.map_or(f64::NAN, f64::from);
    if count.is_nan() || count <= 0.0 || count > 4.0 {
        return (None, 0.0, "You could not find any food to forage!".into());
    }
    if d.food == Some(4) {
        return (Some(ft::EGG), count, format!("You manage to find {} Egg{}!", word(count), plural(count)));
    }
    let name = if d.food == Some(3) { "Mushroom" } else { basket(d.block).map_or("undefined", |b| b.fruit) };
    let t = if d.food == Some(3) { ft::MUSHROOM } else { fruit_template(name, cc) };
    (Some(t), count, format!("You manage to pick {} {name}{}!", word(count), plural(count)))
}
/// The quest each tool starts after its yield (the Pick-Axe, Sickle and Spade pick theirs above).
pub fn tool_quest(t: i64) -> Option<&'static str> {
    match t {
        ft::WOOD_AXE => Some("ChopWoodQuest"),
        ft::FISHING_NET => Some("FishingQuest"),
        ft::BASKET => Some("ForageFoodQuest"),
        _ => None,
    }
}
/// "Your Wood-Axe broke." - by the template's name, else `name`, else "tool".
pub fn broke_message(t: i64, name: Option<&str>) -> String {
    format!("Your {} broke.", template_name(t).or(name).unwrap_or("tool"))
}
/// A food eaten: its line, fatigue points, health, magicka.
pub fn forage_food(t: i64) -> Option<(&'static str, f64, f64, f64)> {
    Some(match t {
        ft::FISH => ("You eat a fish and feel better for it!", 15.0, 5.0, 0.0),
        ft::APPLE => ("You eat an Apple and feel better for it!", 10.0, 5.0, 0.0),
        ft::ORANGE => ("You eat an Orange and feel better for it!", 10.0, 5.0, 0.0),
        ft::MUSHROOM => ("You eat a Mushroom and feel better for it!", 5.0, 0.0, 10.0),
        ft::EGG => ("You eat an Egg and feel better for it!", 15.0, 10.0, 0.0),
        _ => return None,
    })
}
/// Quest Actions Extension's RaiseTime, in seconds.
pub fn raise_time_seconds(hours: f64, minutes: f64) -> f64 {
    use crate::js::JsMath;
    0f64.js_max(hours) * 3600.0 + 0f64.js_max(minutes) * 60.0
}
/// ReducePlayerFatigue: the fatigue left, at least 1. CLIENT-DECIDES: the quest's client writes it.
pub fn reduce_fatigue_by(current: f64, max: f64, percent: f64) -> f64 {
    use crate::js::JsMath;
    1f64.js_max((current - (max * percent) / 100.0).trunc())
}

// ---- the loot hooks ----

pub const LOOT_COMMON: [i64; 7] = [1600, 1601, 1602, 1603, 1604, 1606, 1607];
pub const LOOT_PRISON_MINE: [i64; 11] = [1600, 1600, 1601, 1601, 1601, 1602, 1603, 1604, 1606, 1606, 1607];
pub const LOOT_STRONGHOLD: [i64; 10] = [1600, 1600, 1601, 1601, 1602, 1603, 1604, 1604, 1606, 1607];
pub const LOOT_TEMPLE_COVEN: [i64; 7] = [1600, 1601, 1602, 1602, 1603, 1606, 1607];
pub const LOOT_HAUNT: [i64; 6] = TOOL_TEMPLATES;
pub const FORAGING_ITEM_CODES: [i64; 7] = [1, 2, 3, 4, 5, 6, 7];
pub const FORAGING_ITEM_RARITIES: [f64; 7] = [10.0; 7];

/// DetermineForagingItem: code 1-7 to its template; anything else 0.
pub fn determine_foraging_item(code: Option<i64>) -> i64 {
    match code {
        Some(c @ 1..=7) => LOOT_COMMON[(c - 1) as usize],
        _ => 0,
    }
}
/// RollForagingItemUsed's copies of a code (`foragingItemCount`): single-float arithmetic, as the IL's; `quality` -1
/// for none.
pub fn foraging_item_count(rarity: f64, luck: f64, quality: f64) -> f64 {
    use crate::js::JsMath;
    use dfo_motor::jsmath::fround;
    let w = -(rarity * 5.0 - 101.0);
    let luck_mod = fround(fround(luck - 50.0) / 5.0);
    let m = if quality == -1.0 { luck_mod } else { fround(fround(quality) + luck_mod) };
    let raw = if w >= 60.0 {
        fround(fround(w * 2.5) + fround(m * 2.0))
    } else if w >= 35.0 {
        fround(fround(w * 1.5) + m)
    } else {
        fround(w - m)
    };
    400f64.js_min(1f64.js_max(raw.ceil())).trunc()
}
/// RollForagingItemUsed: each code weighed by its copies, one drawn; none for an empty list or a draw out of range.
pub fn roll_foraging_item_used(codes: &[i64], luck: f64, quality: f64, rng: &mut dyn FnMut() -> f64) -> Option<i64> {
    let mut list = vec![];
    for (i, &r) in FORAGING_ITEM_RARITIES.iter().enumerate().take(codes.len()) {
        let n = foraging_item_count(r, luck, quality);
        let mut k = 0.0;
        while k < n {
            list.push(i);
            k += 1.0;
        }
    }
    if list.is_empty() {
        return Some(-1);
    }
    pick(&list, rng).map(|i| codes[i])
}
/// One item of a hook's loop: the table's pick (a gate the tables always pass), then the roll; none when the gate
/// fails. CLIENT-DECIDES: offline the client rolls Foraging's loot.
pub fn foraging_loot_item(table: &[i64], luck: f64, quality: f64, rng: &mut dyn FnMut() -> f64) -> Option<i64> {
    let picked = pick(table, rng).map_or(f64::NAN, |p| p as f64);
    if !(to_uint32(picked - ft::WOOD_AXE as f64) <= 4 || to_uint32(picked - ft::SPADE as f64) <= 1) {
        return None;
    }
    Some(determine_foraging_item(roll_foraging_item_used(&FORAGING_ITEM_CODES, luck, quality, rng)))
}

/// Dice100.SuccessRoll: `floor(roll * 100) < chance`.
pub fn dice100(chance: f64, roll01: f64) -> bool {
    (roll01 * 100.0).floor() < chance
}
/// LOOT_CONTAINER_TYPES the hook reads.
pub const SHOP_SHELVES: f64 = 4.0;
pub const HOUSE_CONTAINERS: f64 = 5.0;
/// BUILDING_TYPES the hook reads.
pub const PAWN_SHOP: f64 = 12.0;
pub const GENERAL_STORE: f64 = 9.0;
pub const PALACE: f64 = 16.0;

/// A container's draw (`containerLootDraw`): how many items from the common table.
pub fn container_loot_draw(container_type: f64, building_type: f64, rng: &mut dyn FnMut() -> f64) -> f64 {
    if container_type == SHOP_SHELVES {
        if building_type == PAWN_SHOP {
            return (rng() * 1.0).floor();
        }
        if building_type == GENERAL_STORE {
            return (rng() * 2.0).floor();
        }
        return 0.0;
    }
    if container_type == HOUSE_CONTAINERS {
        let (chance, max) = if building_type == PALACE { (30.0, 1.0) } else { (15.0, 2.0) };
        return if dice100(chance, rng()) { (rng() * max).floor() } else { 0.0 };
    }
    0.0
}
/// A dungeon's arm by its type: the chance, the most items, the table.
pub fn dungeon_loot_arm(location_index: f64) -> Option<(f64, f64, &'static [i64])> {
    Some(match location_index as i64 {
        _ if location_index.trunc() != location_index => return None,
        3 | 5 => (25.0, 5.0, &LOOT_PRISON_MINE[..]),
        1 | 2 | 15 => (20.0, 4.0, &LOOT_STRONGHOLD[..]),
        0 | 11 | 18 => (15.0, 3.0, &LOOT_COMMON[..]),
        4 | 7 => (10.0, 2.0, &LOOT_TEMPLE_COVEN[..]),
        8 | 9 => (5.0, 1.0, &LOOT_HAUNT[..]),
        _ => return None,
    })
}
/// A pile's roll, then its count (`dungeonLootDraw`): the table and how many.
pub fn dungeon_loot_draw(location_index: f64, rng: &mut dyn FnMut() -> f64) -> (&'static [i64], f64) {
    let Some((chance, max, table)) = dungeon_loot_arm(location_index) else { return (&[], 0.0) };
    if !dice100(chance, rng()) {
        return (table, 0.0);
    }
    (table, (rng() * max).floor())
}
pub const CORPSE_CLASS_CAREERS: [f64; 6] = [1.0, 8.0, 13.0, 14.0, 15.0, 16.0];
pub const CORPSE_MONSTER_CAREERS: [f64; 3] = [7.0, 12.0, 16.0];
const CORPSE_CLASS_COUNTS: [u8; 5] = [1, 1, 1, 1, 2];
const CORPSE_MONSTER_COUNTS: [u8; 4] = [1, 1, 1, 2];
/// A corpse's draw (`corpseLootDraw`): the count, then the roll; a foe of no listed career draws nothing. NaN for a
/// count drawn out of range.
pub fn corpse_loot_draw(is_class: bool, career_index: f64, rng: &mut dyn FnMut() -> f64) -> f64 {
    let careers: &[f64] = if is_class { &CORPSE_CLASS_CAREERS } else { &CORPSE_MONSTER_CAREERS };
    if !careers.contains(&career_index) {
        return 0.0;
    }
    let count = if is_class { pick(&CORPSE_CLASS_COUNTS, rng) } else { pick(&CORPSE_MONSTER_COUNTS, rng) };
    let chance = (5.0_f64 * if is_class { 1.0 } else { 0.5 }).floor();
    if dice100(chance, rng()) {
        count.map_or(f64::NAN, f64::from)
    } else {
        0.0
    }
}
