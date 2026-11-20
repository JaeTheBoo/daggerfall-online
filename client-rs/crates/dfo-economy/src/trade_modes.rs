//! The counter's trade window and a pack's side of a player trade, as the client shows and predicts them:
//! `src/systems/tradeModes.js` (the five modes, the cost strip, the haggle, the offer box, the sale's purse, the click
//! rules, what a counter pays a piece on), `src/systems/tradeActs.js` (a paid service's floor and its realm rule) and
//! `src/systems/tradePack.js` (what may be offered, the offer's weight, a lot clamped whole).
//!
//! The page state the JS reads live (`isOnlinePage`, Roleplay & Realism: Items' condition prices, the wagon upkeep
//! tier) comes in on [`Counter`]. Callbacks the JS takes (a guild's discounts, `isBeingRepaired`, `accepts`) are
//! closures; a roll the JS draws from `Math.random` comes in as a list of draws.

use dfo_items::inventory::{is_found_marked, is_gold_pieces, is_summoned, item_is_identified, GOLD_PIECE_WEIGHT_KG};
use dfo_items::inventory::{COUNTER_PAID_MARK, COUNTER_VALUE_MARK, PATRON_COUNTER_MARK};
use dfo_items::law::ArenaData;
use dfo_items::lawdata::LawData;
use dfo_items::rarity::{affixes_worth, is_garment};
use dfo_items::value::{condition_percentage, found_sale_percentage};
use dfo_items::{Item, ItemRules};
use serde_json::Value;

use crate::js::{ceil, floor, is_int, max, min, num_text, round, trunc};

// ---- ids and art ----

/// `WINDOW_MODES`: DFU's WindowModes, by name and number.
pub const WINDOW_MODES: [(&str, u8); 6] =
    [("Inventory", 0), ("Sell", 1), ("Buy", 2), ("Repair", 3), ("Identify", 4), ("SellMagic", 5)];

/// `modeActionArt(mode)`: the action panel a mode loads; `None` for Inventory and any other word.
pub fn mode_action_art(mode: &str) -> Option<&'static str> {
    match mode {
        "Buy" => Some("INVE08I0.IMG"),
        "Sell" | "SellMagic" => Some("INVE10I0.IMG"),
        "Repair" => Some("INVE12I0.IMG"),
        "Identify" => Some("INVE14I0.IMG"),
        _ => None,
    }
}
/// `SELL_GOLD_ART`: loaded in every mode for the select button's selected state.
pub const SELL_GOLD_ART: &str = "INVE11I0.IMG";

/// `TRADE_MESSAGE_BASE_ID` (TEXT.RSC 260): the offer box's first record.
pub const TRADE_MESSAGE_BASE_ID: f64 = 260.0;
/// `NOT_ENOUGH_GOLD_ID` (TEXT.RSC 454).
pub const NOT_ENOUGH_GOLD_ID: f64 = 454.0;
/// `DOES_NOT_NEED_TO_BE_REPAIRED_TEXT_ID` (TEXT.RSC 24).
pub const DOES_NOT_NEED_TO_BE_REPAIRED_TEXT_ID: f64 = 24.0;
/// `MAGIC_ITEMS_CANNOT_BE_REPAIRED_TEXT_ID` (TEXT.RSC 33).
pub const MAGIC_ITEMS_CANNOT_BE_REPAIRED_TEXT_ID: f64 = 33.0;
/// `IDENTIFY_COST_MULTIPLIER`: CalculateItemIdentifyCost's numerator.
pub const IDENTIFY_COST_MULTIPLIER: f64 = 25.0;
/// `MIN_PRICE_PER_PIECE`: the least a purchase asks for each piece it buys or mends.
pub const MIN_PRICE_PER_PIECE: f64 = 1.0;
/// `DAEDRIC_SALE_SHARE`: a counter pays this share of a Daedric piece's own worth.
pub const DAEDRIC_SALE_SHARE: f64 = 0.5;

// ---- the words (English: the JS's fallbacks, which `localizedText` shows without a table) ----

/// `NOT_ENOUGH_SPELL_POINTS_TEXT`.
pub const NOT_ENOUGH_SPELL_POINTS_TEXT: &str = "You do not have enough spell points left.";
/// `LETTER_OF_CREDIT_TEXT`.
pub const LETTER_OF_CREDIT_TEXT: &str = "You are paid with a letter of credit.";
/// `DOESNT_NEED_IDENTIFY`.
pub const DOESNT_NEED_IDENTIFY: &str = "This does not need to be identified.";
/// `identifiedTallyText(successCount, total)`.
pub fn identified_tally_text(success_count: f64, total: f64) -> String {
    format!("{} out of {} identified.", num_text(success_count), num_text(total))
}

// ---- the calendar and the guilds the counter reads ----

/// `HOLIDAYS` ids the counter reads (`src/systems/holidayTables.js`).
pub mod holidays {
    pub const NONE: f64 = 0.0;
    pub const MERCHANTS_FESTIVAL: f64 = 29.0;
    pub const TALES_AND_TALLOW: f64 = 38.0;
    pub const WITCHES_FESTIVAL: f64 = 43.0;
    pub const WARRIORS_FESTIVAL: f64 = 49.0;
}
/// `GUILDS.MagesGuild.factionId`.
pub const MAGES_GUILD_FACTION_ID: f64 = 40.0;

// shortcut: private copy of src/systems/holidays.js getHolidayId (dfo-magic prices.rs holiday_id), dedupe at merge
const REGION_CELEBRATING_HOLIDAY: [u32; 53] = [
    0xff, 0x19, 0x01, 0xff, 0x1d, 0x05, 0x19, 0x06, 0x3c, 0xff, 0x29, 0x1a, 0xff, 0x02, 0x19, 0x01, 0x0e, 0x12, 0x14,
    0xff, 0xff, 0x1c, 0x21, 0x1f, 0x2c, 0xff, 0x12, 0x23, 0xff, 0x38, 0xff, 0x01, 0x30, 0x29, 0x0b, 0x16, 0xff, 0xff,
    0x11, 0x17, 0x14, 0x01, 0xff, 0x13, 0xff, 0x33, 0x3c, 0x2e, 0xff, 0xff, 0x01, 0x2d, 0x18,
];
const HOLIDAY_DAYS_OF_YEAR: [f64; 53] = [
    1.0, 2.0, 12.0, 15.0, 16.0, 18.0, 32.0, 35.0, 38.0, 46.0, 57.0, 58.0, 67.0, 69.0, 85.0, 86.0, 91.0, 103.0, 110.0,
    118.0, 127.0, 129.0, 140.0, 150.0, 151.0, 166.0, 173.0, 174.0, 190.0, 192.0, 200.0, 209.0, 212.0, 221.0, 224.0,
    231.0, 237.0, 243.0, 246.0, 252.0, 259.0, 275.0, 283.0, 293.0, 300.0, 303.0, 308.0, 318.0, 320.0, 345.0, 348.0,
    354.0, 355.0,
];

/// `getHolidayId(gameMinutes, regionIndex)` (`src/systems/holidays.js`): the holiday kept that day in that region, 0
/// for none. Every region 0..70 reads the table: one past the Bay keeps only the realm-wide days.
pub fn holiday_id(minutes: f64, region_index: f64) -> f64 {
    let day = floor((minutes % (360.0 * 1440.0)) / 1440.0) + 1.0;
    if day > 355.0 {
        return holidays::NONE;
    }
    for (i, (&region, &d)) in REGION_CELEBRATING_HOLIDAY.iter().zip(HOLIDAY_DAYS_OF_YEAR.iter()).enumerate() {
        if (region == 0xff || f64::from(region) == region_index + 1.0) && day == d {
            return i as f64 + 1.0;
        }
    }
    holidays::NONE
}

// ---- item kinds the counter asks ----

fn template_is(item: &Item, t: f64) -> bool {
    item.template_index() == Some(t)
}
/// `isPotion` (`src/systems/item/itemKinds.js`): a filled Glass Bottle.
fn is_potion(item: &Item) -> bool {
    item.in_group("UselessItems1") && template_is(item, 83.0)
}
/// `isCampfireKit` (`src/systems/survival/items.js`) and `isFirewood` (`src/systems/rest/restItems.js`): the rest's two essentials.
fn is_rest_essential(item: &Item) -> bool {
    template_is(item, 541.0) || template_is(item, 1702.0)
}
/// `TRANSPORT_SMALL_CART`, `TRANSPORT_HORSE` (`src/systems/item/itemTemplates.js`).
const SMALL_CART: f64 = 93.0;
const HORSE: f64 = 94.0;
/// `isBagItem` (`src/net/bagLaw.js`): the Materials Bag.
pub fn is_bag_item(item: &Item) -> bool {
    template_is(item, 600.0) && item.in_group("UselessItems2")
}
/// `BOAT_TEMPLATES` (`src/net/realm/realmTradeLaw.js`): a boat's deed and parts.
pub const BOAT_TEMPLATES: [f64; 2] = [1320.0, 1321.0];

/// `isEnchantedItem` (`src/systems/enchantments.js`): an enchantment list with a row that is not `None` (-1).
// shortcut: private copy of src/systems/enchantments.js isEnchantedItem, dedupe at merge
pub fn is_enchanted_item(item: &Item) -> bool {
    let Some(Value::Array(list)) = item.get("enchantments") else { return false };
    list.iter().any(|e| {
        dfo_items::js::truthy(Some(e)) && !matches!(e.get("type").and_then(Value::as_f64), Some(t) if t == -1.0)
    })
}

/// `activeWagonItem(items)` (`src/systems/wagon/wagonKinds.js`): the wagon a player drives, the best ranked (the first of a rank).
// shortcut: private copy of src/systems/wagon/wagonKinds.js activeWagonItem over Item (dfo-travel has it over its own
// CarriedItem), dedupe at merge
pub fn active_wagon_item(items: &[Item]) -> Option<usize> {
    let mut best = None;
    let mut rank = -1;
    for (i, it) in items.iter().enumerate() {
        if !template_is(it, SMALL_CART) {
            continue;
        }
        let r = match it.str("wagonKind") {
            Some("openWagon") => 1,
            Some("caravan") => 2,
            _ => 0,
        };
        if r > rank {
            best = Some(i);
            rank = r;
        }
    }
    best
}

// ---- the shop's price law (src/systems/shopStock.js), private copies ----

/// The haggler's two numbers (`{ mercantile, personality }`, 0 and 50 where the JS's defaults stand).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skills {
    pub mercantile: f64,
    pub personality: f64,
}
impl Default for Skills {
    fn default() -> Self {
        Skills { mercantile: 0.0, personality: 50.0 }
    }
}
/// `ONLINE_HAGGLE_MAX`: online the haggle reads a skill in 0..=100.
pub const ONLINE_HAGGLE_MAX: f64 = 100.0;
const BEST: Skills = Skills { mercantile: ONLINE_HAGGLE_MAX, personality: ONLINE_HAGGLE_MAX };
/// `ONLINE_SALE_SHARE`: online a counter pays at most half its least ask.
pub const ONLINE_SALE_SHARE: f64 = 0.5;
/// `ONLINE_SALE_SKILL_WEIGHT`: how strongly the seller's skills move a sale under that half.
pub const ONLINE_SALE_SKILL_WEIGHT: f64 = 0.5;
/// `ONLINE_ESSENTIALS_PRICE_SCALE`: online an essential costs half.
pub const ONLINE_ESSENTIALS_PRICE_SCALE: f64 = 0.5;
/// `REPAIR_COST_SCALE`: every repair costs a third of Daggerfall's price.
pub const REPAIR_COST_SCALE: f64 = 1.0 / 3.0;
/// Roleplay & Realism: Items' repair factor (`REPAIR_COST_FACTOR`); the port never charges the instant one.
const REPAIR_COST_FACTOR: f64 = 0.6;

fn shl8(x: f64) -> f64 {
    f64::from(dfo_items::js::to_int32(x).wrapping_shl(8))
}
fn shr(x: f64, n: u32) -> f64 {
    f64::from(dfo_items::js::to_int32(x) >> n)
}

/// `essentialPrice(price, { online })` (`src/systems/shopStock.js`): online an essential's rounded-up half, at least 1.
// shortcut: private copy of src/systems/shopStock.js essentialPrice (dfo-travel journey.rs), dedupe at merge
pub fn essential_price(price: f64, online: bool) -> f64 {
    if !online || price.is_nan() || price <= 0.0 {
        return price;
    }
    max(1.0, ceil(price * ONLINE_ESSENTIALS_PRICE_SCALE))
}

/// `calculateTradePrice(cost, quality, skills, selling, { online })` (`src/systems/shopStock.js`): DFU's haggle, its skills held
/// to 0..100 online and a sale held under half the counter's least ask.
// shortcut: private copy of src/systems/shopStock.js calculateTradePrice (dfo-magic prices.rs), dedupe at merge
pub fn calculate_trade_price(cost: f64, quality: f64, s: Skills, selling: bool, online: bool) -> f64 {
    let (m, p) = if online {
        let c = |x: f64| min(max(x, 0.0), ONLINE_HAGGLE_MAX);
        (c(s.mercantile), c(s.personality))
    } else {
        (s.mercantile, s.personality)
    };
    let level = 5.0 * (quality - 10.0) + 50.0;
    if selling {
        let lead = trunc(shl8(100.0 - level) / 200.0) + 128.0;
        let dm = shr(lead * (trunc(shl8(m) / 200.0) + 128.0), 8);
        let dp = shr(lead * (trunc(shl8(p) / 200.0) + 128.0), 8);
        let sale = floor(((shr(179.0 * dm, 8) + shr(51.0 * dp, 8)) * cost) / 256.0);
        if !online {
            return sale;
        }
        let half = floor(calculate_trade_price(cost, quality, BEST, false, true) * ONLINE_SALE_SHARE);
        let top = calculate_trade_price(cost, quality, BEST, true, false);
        if top.is_nan() || top <= 0.0 {
            return min(sale, half);
        }
        let w = ONLINE_SALE_SKILL_WEIGHT;
        let slope = floor(half * (1.0 - w + (w * min(sale, top)) / top));
        return max(slope, min(min(sale, half), 1.0));
    }
    let lead = trunc(shl8(level) / 200.0) + 128.0;
    let dm = shr(lead * (trunc(shl8(100.0 - m) / 200.0) + 128.0), 8);
    let dp = shr(lead * (trunc(shl8(100.0 - p) / 200.0) + 128.0), 8);
    let dp = f64::from(dfo_items::js::to_int32(dp).wrapping_shl(6));
    floor(((shr(192.0 * dm, 8) + shr(dp, 8)) * cost) / 256.0)
}

/// `cureOfferMessageOffset(before, cost)` (`src/systems/guild/guildServiceActions.js`): the haggle's three bands.
// shortcut: private copy of src/systems/guild/guildServiceActions.js cureOfferMessageOffset (dfo-society), dedupe at
// merge
pub fn cure_offer_message_offset(before: f64, cost: f64) -> f64 {
    if floor(before / 2.0) <= cost {
        if before - floor(before / 4.0) <= cost {
            2.0
        } else {
            1.0
        }
    } else {
        0.0
    }
}

/// `calculateItemIdentifyCost(value, { holidayId, reducedIdentifyCost })`: `(25 * value) >> 8`, free on the Witches
/// Festival, a guild's discount after.
pub fn calculate_item_identify_cost(base_value: f64, holiday: f64, reduced: Option<&dyn Fn(f64) -> f64>) -> f64 {
    if holiday == holidays::WITCHES_FESTIVAL {
        return 0.0;
    }
    let cost = shr(IDENTIFY_COST_MULTIPLIER * base_value, 8);
    reduced.map_or(cost, |f| f(cost))
}

/// What the page reads live where the JS reads module state.
#[derive(Clone, Copy, Debug)]
pub struct Counter<'a> {
    pub rules: &'a ItemRules,
    /// `isOnlinePage()`.
    pub online: bool,
    /// `rriModule('conditionBasedPrices')`: Roleplay & Realism: Items prices by condition.
    pub condition_prices: bool,
    /// `wagonUpkeepRules()?.wearPrices`: the Hard tier on the enhanced skin; false on every other.
    pub wagon_wear_prices: bool,
}

/// `tradeCost`'s options, at the JS's defaults (quality 0, no holiday, no guild).
#[derive(Default)]
pub struct CostOptions<'a> {
    pub quality: f64,
    /// `priceAdjustment`; `None` is the JS's 1000.
    pub price_adjustment: Option<f64>,
    pub holiday: f64,
    /// The guild's faction id; `None` outside a guild.
    pub guild: Option<f64>,
    pub reduced_repair_cost: Option<&'a dyn Fn(f64) -> f64>,
    pub reduced_identify_cost: Option<&'a dyn Fn(f64) -> f64>,
    pub using_identify_spell: bool,
    pub is_being_repaired: Option<&'a dyn Fn(&Item) -> bool>,
}

/// The resale tally: the cost of the lot's pieces a counter sold, and what was paid for them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Resale {
    pub cost: f64,
    pub paid: f64,
}

/// `tradeCost`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TradeCost {
    pub cost: f64,
    pub mode_action_enabled: bool,
    pub pieces: f64,
    pub resale: Option<Resale>,
}

/// `ShowTradePopup` as a decision (`tradeDecision`).
#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    /// A buying mode short of gold: both records in one box, no Yes/No.
    NotEnoughGold { text_ids: [f64; 2], price: f64 },
    /// The Yes/No offer.
    Offer { text_id: f64, price: f64 },
}

/// `sellProceeds`: the purse, or a letter of credit where the coins would overload the seller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Proceeds {
    Gold(f64),
    LetterOfCredit(f64),
}

/// A click on the player's own item (`localClickDecision`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Stage,
    Unstage,
    Ignore,
    /// Refused: `'bagLoaded'`, `'identified'`, or the repair refusal (`'transport'`, `'magic'`, `'notRepairable'`,
    /// `'undamaged'`).
    Refuse(&'static str),
}

/// `localClickDecision`'s options. `is_used_wagon` is the JS's `usedWagon === item`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClickOptions {
    pub in_basket: bool,
    pub allow_magic_repairs: bool,
    pub using_identify_spell: bool,
    pub wagon_loaded: bool,
    pub is_used_wagon: bool,
    pub bag_loaded: bool,
}

/// `sellGuardOf(entity)`: what a counter's click reads off the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SellGuard {
    pub wagon_loaded: bool,
    pub bag_loaded: bool,
    /// The driven wagon's index in `items`.
    pub used_wagon: Option<usize>,
}

/// `sellGuardOf(entity)`: from the pack, and how many records the wagon and the Materials Bag hold.
pub fn sell_guard_of(items: &[Item], wagon_items: usize, bag_items: usize) -> SellGuard {
    SellGuard { wagon_loaded: wagon_items > 0, bag_loaded: bag_items > 0, used_wagon: active_wagon_item(items) }
}

/// `identifySpellPass(items, chance, rolls)`: the Identify spell's tally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellPass {
    pub success_count: usize,
    pub total: usize,
    /// The indices the spell identified.
    pub identified: Vec<usize>,
    pub spend_magicka: bool,
}

/// `identifySpellPass(items, chance, rolls)`: a known piece counts as a success, every other takes one draw of
/// `rolls` (`Math.random`'s), and the magicka goes once for a list that is not empty. A missing draw fails.
pub fn identify_spell_pass(items: &[Item], chance: f64, rolls: &[f64]) -> SpellPass {
    let mut draws = rolls.iter();
    let mut out = SpellPass { success_count: 0, total: items.len(), identified: Vec::new(), spend_magicka: false };
    for (i, it) in items.iter().enumerate() {
        if item_is_identified(it) {
            out.success_count += 1;
            continue;
        }
        let r = draws.next().copied().unwrap_or(f64::NAN);
        if floor(r * 100.0) < chance {
            out.identified.push(i);
            out.success_count += 1;
        }
    }
    out.spend_magicka = !items.is_empty();
    out
}

/// `buyHolidayHalvesPrice(item, { holidayId, guildFactionId })`: the Buy arm's three holiday halvings.
pub fn buy_holiday_halves_price(item: &Item, holiday: f64, guild: Option<f64>) -> bool {
    let in_guild = guild.is_some();
    if holiday == holidays::MERCHANTS_FESTIVAL && !in_guild {
        return true;
    }
    if holiday == holidays::TALES_AND_TALLOW && guild == Some(MAGES_GUILD_FACTION_ID) {
        return true;
    }
    holiday == holidays::WARRIORS_FESTIVAL && !in_guild && item.in_group("Weapons")
}

fn is_sell(mode: &str) -> bool {
    mode == "Sell" || mode == "SellMagic"
}

/// `tradeMessageOffset(mode, cost, tradePrice)`: the haggle's band, the sale's three records further on.
pub fn trade_message_offset(mode: &str, cost: f64, trade_price: f64) -> f64 {
    let band = cure_offer_message_offset(cost, trade_price);
    if is_sell(mode) {
        band + 3.0
    } else {
        band
    }
}

/// `tradeDecision(mode, { cost, tradePrice, gold })`: a buying mode short of gold is refused before it is offered.
pub fn trade_decision(mode: &str, cost: f64, trade_price: f64, gold: f64) -> Decision {
    let text_id = TRADE_MESSAGE_BASE_ID + trade_message_offset(mode, cost, trade_price);
    if !is_sell(mode) && gold < trade_price {
        return Decision::NotEnoughGold { text_ids: [text_id, NOT_ENOUGH_GOLD_ID], price: trade_price };
    }
    Decision::Offer { text_id, price: trade_price }
}

/// `sellProceeds(tradePrice, { carriedWeightKg, maxEncumbranceKg })`: the coins weighed before they are paid.
pub fn sell_proceeds(trade_price: f64, carried_kg: f64, max_encumbrance_kg: f64) -> Proceeds {
    if carried_kg + trade_price * GOLD_PIECE_WEIGHT_KG <= max_encumbrance_kg {
        Proceeds::Gold(trade_price)
    } else {
        Proceeds::LetterOfCredit(trade_price)
    }
}

/// `localListAccepts(mode, item, { accepts, enchanted })`: Sell shows what the shop buys, SellMagic the enchanted.
pub fn local_list_accepts(
    mode: &str,
    item: &Item,
    accepts: &dyn Fn(&Item) -> bool,
    enchanted: &dyn Fn(&Item) -> bool,
) -> bool {
    match mode {
        "Sell" => accepts(item),
        "SellMagic" => enchanted(item),
        _ => true,
    }
}

/// `repairRefusal(item, { allowMagicRepairs })` (`src/systems/repairService.js`): why a smith will not take a piece, or `None`.
pub fn repair_refusal(rules: &ItemRules, item: &Item, allow_magic_repairs: bool) -> Option<&'static str> {
    if template_is(item, HORSE) || template_is(item, SMALL_CART) {
        return Some("transport");
    }
    if is_enchanted_item(item) && !allow_magic_repairs {
        return Some("magic");
    }
    if rules.book.of(item.template_index()).is_some_and(|t| t.is_not_repairable == Some(true)) {
        return Some("notRepairable");
    }
    if item.num_or("currentCondition", 0.0) == item.num_or("maxCondition", 0.0) {
        return Some("undamaged");
    }
    None
}

/// `localClickDecision(mode, item, opts)`: a click on the player's own piece stages it, unstages it, is dropped, or is
/// refused, by mode.
pub fn local_click_decision(rules: &ItemRules, mode: &str, item: &Item, o: ClickOptions) -> Click {
    match mode {
        "Sell" | "SellMagic" => {
            if is_bag_item(item) && o.bag_loaded {
                return Click::Refuse("bagLoaded");
            }
            if item.in_group("Transportation") && o.wagon_loaded && o.is_used_wagon {
                return Click::Ignore;
            }
            Click::Stage
        }
        "Repair" => repair_refusal(rules, item, o.allow_magic_repairs).map_or(Click::Stage, Click::Refuse),
        "Identify" => {
            if !item_is_identified(item) || o.using_identify_spell {
                Click::Stage
            } else {
                Click::Refuse("identified")
            }
        }
        "Buy" => {
            if o.in_basket {
                Click::Unstage
            } else {
                Click::Ignore
            }
        }
        _ => Click::Ignore,
    }
}

/// `socketsOf(item)`: the socket list, or the older single socket.
fn sockets_of(item: &Item) -> Vec<&Value> {
    match item.get("sockets") {
        Some(Value::Array(a)) => a.iter().collect(),
        _ => match item.get("socket") {
            Some(v @ Value::String(s)) if LawData::get().socket_values.iter().any(|x| x == s) => vec![v],
            _ => Vec::new(),
        },
    }
}

/// `gemWorthOf(gem)` (`src/systems/loot/lootRarity.js`): a set gem's template price, 0 for anything that is no gem id.
fn gem_worth_of(rules: &ItemRules, gem: Option<&Value>) -> f64 {
    let Some(Value::String(id)) = gem else { return 0.0 };
    // SOCKET_VALUES is 'empty' then ALL_GEM_IDS: DFU's eight on templates 0..7, the graded rows from 1900 on
    let Some(at) = LawData::get().socket_values.iter().position(|x| x == id).filter(|&i| i > 0) else {
        return 0.0;
    };
    let k = (at - 1) as f64;
    let template = if k < 8.0 { k } else { 1900.0 + k - 8.0 };
    let mut gem = Item::default();
    gem.set("group", Value::from("Gems"));
    gem.set_num("templateIndex", template);
    rules.item_base_value(&gem)
}

/// `craftedRarityWorth(item)` (`src/systems/loot/lootRarity.js`): what a crafted (or imbued) piece's tier rolled onto its value.
// shortcut: private copy of src/systems/loot/lootRarity.js craftedRarityWorth, dedupe at merge
fn crafted_rarity_worth(item: &Item) -> f64 {
    let d = LawData::get();
    let crafted = item.str("provenance").is_some();
    if !crafted && !item.is_true("imbued") {
        return 0.0;
    }
    let Some(rarity) = item.str("rarity").filter(|r| d.rolled_tiers.iter().any(|t| t == r)) else {
        return 0.0;
    };
    let lines: Vec<&Value> = match item.get("affixes") {
        Some(Value::Array(a)) => a.iter().collect(),
        _ => Vec::new(),
    };
    let rare = if rarity == "rare" {
        round(d.rare_enchant_worth * if is_garment(item) { d.garment_worth_share } else { 1.0 })
    } else {
        0.0
    };
    let rolled = affixes_worth(&lines, item) + rare;
    if !crafted && item.is_integer("imbueWorth") {
        min(rolled, max(0.0, item.num_or("imbueWorth", 0.0)))
    } else {
        rolled
    }
}

/// `Number.isFinite(item.value)`: the piece's own value, where it carries one.
fn own_value(item: &Item) -> Option<f64> {
    item.num("value").filter(|v| v.is_finite())
}

impl Counter<'_> {
    /// `calculateCost(baseValue, quality, priceAdjustment, conditionPercentage)` (`src/systems/shopStock.js`): the counter's cost,
    /// by condition where Roleplay & Realism: Items prices so.
    // shortcut: private copy of src/systems/shopStock.js calculateCost, dedupe at merge
    pub fn calculate_cost(&self, base_value: f64, quality: f64, price_adjustment: f64, condition: f64) -> f64 {
        let mut cost = if self.condition_prices {
            let m = if condition == -1.0 { 1.0 } else { max(condition / 100.0, 0.2) };
            let c = trunc(base_value * m);
            if c < 1.0 {
                1.0
            } else {
                c
            }
        } else {
            base_value
        };
        if cost < 1.0 {
            cost = 1.0;
        }
        cost = trunc((cost * price_adjustment) / 1000.0);
        if cost < 1.0 {
            cost = 1.0;
        }
        2.0 * (trunc((cost * (quality - 10.0)) / 100.0) + cost)
    }

    /// `calculateItemRepairCost(value, quality, condition, max, { reducedRepairCost, priceAdjustment })`
    /// (`src/systems/repairService.js`): free at full condition, else a third of DFU's price, a gold at least.
    // shortcut: private copy of src/systems/repairService.js calculateItemRepairCost, dedupe at merge
    pub fn calculate_item_repair_cost(
        &self,
        base_value: f64,
        quality: f64,
        condition: f64,
        max_condition: f64,
        reduced: Option<&dyn Fn(f64) -> f64>,
        price_adjustment: f64,
    ) -> f64 {
        let cost = if condition == max_condition {
            0.0
        } else {
            let mut c = if self.condition_prices {
                let f = if max_condition > 0.0 {
                    (REPAIR_COST_FACTOR * (max_condition - condition)) / max_condition
                } else {
                    0.0
                };
                max(trunc(base_value * f), 1.0)
            } else {
                trunc((10.0 * base_value) / 100.0)
            };
            if c < 1.0 {
                c = 1.0;
            }
            c = self.calculate_cost(c, quality, price_adjustment, -1.0);
            reduced.map_or(c, |f| f(c))
        };
        if cost > 0.0 {
            max(1.0, round(cost * REPAIR_COST_SCALE))
        } else {
            cost
        }
    }

    /// `buyItemPrice(item, { quality, priceAdjustment, holidayId, guildFactionId })`: the stack's price, a holiday's
    /// half truncated after the multiply, and online an essential's half where no holiday halved it.
    pub fn buy_item_price(
        &self,
        item: &Item,
        quality: f64,
        price_adjustment: f64,
        holiday: f64,
        guild: Option<f64>,
    ) -> f64 {
        let price = self.calculate_cost(self.rules.item_value_of(item), quality, price_adjustment, -1.0)
            * item.num_or("stackCount", 1.0);
        let halved = buy_holiday_halves_price(item, holiday, guild);
        let held = if halved { trunc(price / 2.0) } else { price };
        if (is_potion(item) || is_rest_essential(item)) && !halved {
            essential_price(held, self.online)
        } else {
            held
        }
    }

    /// `saleConditionPercentage(item, { online })`: a wagon sells whole unless its wear prices it, offline a piece
    /// sells at its condition, online a found piece at its mark and a third of its owner's mends past it.
    pub fn sale_condition_percentage(&self, item: &Item, online: bool) -> f64 {
        if template_is(item, SMALL_CART) && !self.wagon_wear_prices {
            return 100.0;
        }
        if !online {
            return condition_percentage(item);
        }
        found_sale_percentage(item)
    }

    /// `isDaedricGear(item)`: a Daedric weapon (never ammunition) or a Daedric plate piece.
    pub fn is_daedric_gear(&self, item: &Item) -> bool {
        if item.in_group("Weapons") {
            return !self.rules.is_ammunition(item) && item.num("material") == Some(9.0);
        }
        if item.in_group("Armor") {
            return item.num("material").and_then(dfo_items::armor::plate_metal) == Some(9.0);
        }
        false
    }

    /// `daedricSaleValue(item, v)`: Daedric gear at half its own worth, a set gem at its whole.
    fn daedric_sale_value(&self, item: &Item, v: f64) -> f64 {
        if !self.is_daedric_gear(item) || !v.is_finite() {
            return v;
        }
        let gems = if own_value(item).is_some() {
            sockets_of(item)
                .into_iter()
                .map(|g| if dfo_items::js::truthy(Some(g)) { gem_worth_of(self.rules, Some(g)) } else { 0.0 })
                .fold(0.0, |a, b| a + b)
        } else {
            0.0
        };
        let own = max(0.0, v - gems);
        max(1.0, round(own * DAEDRIC_SALE_SHARE) + min(gems, v))
    }

    /// `counterValueOf(item)`: the value a counter pays on - its own, less a crafted tier's roll, Daedric gear halved.
    pub fn counter_value_of(&self, item: &Item) -> f64 {
        let v = self.rules.item_value_of(item);
        if own_value(item).is_none() {
            return self.daedric_sale_value(item, v);
        }
        let rolled = crafted_rarity_worth(item);
        self.daedric_sale_value(item, if rolled > 0.0 { max(1.0, v - rolled) } else { v })
    }

    /// `tradeCost(mode, staged, opts)`: the cost strip's number, whether the mode-action button lights, the pieces a
    /// purchase pays for, and online the resale tally of the pieces a counter sold.
    pub fn trade_cost(&self, mode: &str, staged: &[Item], o: &CostOptions) -> TradeCost {
        let adj = o.price_adjustment.unwrap_or(1000.0);
        let mut out = TradeCost { cost: 0.0, mode_action_enabled: false, pieces: 0.0, resale: None };
        for item in staged {
            let stack = item.num_or("stackCount", 1.0);
            match mode {
                "Buy" => {
                    out.mode_action_enabled = true;
                    out.cost += self.buy_item_price(item, o.quality, adj, o.holiday, o.guild);
                    out.pieces += stack;
                }
                "Sell" => {
                    out.mode_action_enabled = true;
                    let cond = self.sale_condition_percentage(item, self.online);
                    let c = self.calculate_cost(self.counter_value_of(item), o.quality, adj, cond) * stack;
                    out.cost += c;
                    self.sold(item, c, stack, &mut out.resale);
                }
                "SellMagic" => {
                    // DFU's own: SellMagic is Sell without the stack's multiply
                    out.mode_action_enabled = true;
                    let fenced = if self.online && is_found_marked(item) {
                        self.sale_condition_percentage(item, true)
                    } else {
                        -1.0
                    };
                    let c = self.calculate_cost(self.counter_value_of(item), o.quality, adj, fenced);
                    out.cost += c;
                    self.sold(item, c, stack, &mut out.resale);
                }
                "Repair" => {
                    if o.is_being_repaired.is_some_and(|f| f(item)) {
                        continue;
                    }
                    out.mode_action_enabled = true;
                    out.cost += self.calculate_item_repair_cost(
                        self.rules.item_value_of(item),
                        o.quality,
                        item.num_or("currentCondition", 0.0),
                        item.num_or("maxCondition", 0.0),
                        o.reduced_repair_cost,
                        adj,
                    ) * stack;
                    out.pieces += stack;
                }
                "Identify" => {
                    if item_is_identified(item) {
                        continue;
                    }
                    out.mode_action_enabled = true;
                    if !o.using_identify_spell {
                        let v = item.num_or_nan("value");
                        out.cost += calculate_item_identify_cost(v, o.holiday, o.reduced_identify_cost);
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// `sold`: online, a sold piece's set gems and a counter's own piece held to what they cost.
    fn sold(&self, item: &Item, c: f64, stack: f64, resale: &mut Option<Resale>) {
        if !self.online {
            return;
        }
        let now = self.counter_value_of(item);
        if let Some(Value::Array(bought)) = item.get("socketBought") {
            let sockets = sockets_of(item);
            for e in bought {
                let Value::Array(pair) = e else { continue };
                let gem = pair
                    .first()
                    .and_then(Value::as_f64)
                    .filter(|i| *i >= 0.0 && i.fract() == 0.0)
                    .and_then(|i| sockets.get(i as usize).copied());
                let w = gem_worth_of(self.rules, gem);
                let Some(paid) = pair.get(1).and_then(Value::as_f64) else { continue };
                // `!(w > 0) || !(now > 0)`: a NaN is no worth
                let positive = |x: f64| x > 0.0;
                if !positive(w) || !positive(now) {
                    continue;
                }
                let r = resale.get_or_insert_with(Resale::default);
                r.cost += round((c * min(w, now)) / now);
                r.paid += paid;
            }
        }
        if !item.is_true(PATRON_COUNTER_MARK) || !item.is_integer(COUNTER_PAID_MARK) {
            return;
        }
        let r = resale.get_or_insert_with(Resale::default);
        r.cost += match item.num(COUNTER_VALUE_MARK).filter(|x| is_int(*x)) {
            Some(was) if was < now && now > 0.0 => round((c * was) / now),
            _ => c,
        };
        r.paid += item.num_or(COUNTER_PAID_MARK, 0.0) * stack;
    }

    /// `getTradePrice(mode, cost, quality, skills, pieces, resale)`: a purchase haggled and never under a gold a piece,
    /// a sale haggled and never past what a counter was paid for its own pieces, Identify's cost as it stands. `None`
    /// where the JS throws (any other mode). `pieces` `None` is the JS's default (1 for a priced lot).
    pub fn get_trade_price(
        &self,
        mode: &str,
        cost: f64,
        quality: f64,
        skills: Skills,
        pieces: Option<f64>,
        resale: Option<Resale>,
    ) -> Option<f64> {
        let online = self.online;
        match mode {
            "Buy" | "Repair" => {
                let pieces = pieces.unwrap_or(if cost > 0.0 { 1.0 } else { 0.0 });
                Some(max(pieces * MIN_PRICE_PER_PIECE, calculate_trade_price(cost, quality, skills, false, online)))
            }
            "Sell" | "SellMagic" => {
                let whole = calculate_trade_price(cost, quality, skills, true, online);
                let Some(r) = resale.filter(|r| r.cost > 0.0) else { return Some(whole) };
                if calculate_trade_price(r.cost, quality, skills, true, online) <= r.paid {
                    return Some(whole);
                }
                let rest = calculate_trade_price(max(0.0, cost - r.cost), quality, skills, true, online);
                Some(min(whole, rest + r.paid))
            }
            "Identify" => Some(cost),
            _ => None,
        }
    }

    /// `markCounterBought(items, { online, price, holidayId, guildFactionId })`: a counter's lot marked as the buyer's,
    /// in place - its theft mark cleared, and online each piece marked as a counter's, with its share of `price`
    /// (`road_bought(i)`: a caravan's piece, which takes no paid mark) and the value it was bought at. Answers how many
    /// it marked.
    pub fn mark_counter_bought(
        &self,
        items: &mut [Item],
        price: Option<f64>,
        holiday: f64,
        guild: Option<f64>,
        road_bought: &dyn Fn(usize) -> bool,
    ) -> usize {
        for it in items.iter_mut() {
            it.0.remove("stolen");
        }
        if !self.online {
            return 0;
        }
        let stack_of = |it: &Item| it.num("stackCount").filter(|x| is_int(*x) && *x > 1.0).unwrap_or(1.0);
        let asks: Vec<f64> =
            items.iter().map(|it| max(self.buy_item_price(it, 10.0, 1000.0, holiday, guild), stack_of(it))).collect();
        let total = asks.iter().fold(0.0, |a, b| a + b);
        let price = price.filter(|p| p.is_finite() && *p >= 0.0);
        let paid = price.is_some() && total > 0.0;
        let pieces = items.iter().fold(0.0, |n, it| n + stack_of(it));
        let price = price.unwrap_or(0.0);
        let base = if paid && price >= pieces { 1.0 } else { 0.0 };
        let rest = if paid { price - base * pieces } else { 0.0 };
        for (i, it) in items.iter_mut().enumerate() {
            it.set(PATRON_COUNTER_MARK, Value::Bool(true));
            if paid && !road_bought(i) {
                let share = base + floor((rest * asks[i]) / total / stack_of(it));
                it.set_num(COUNTER_PAID_MARK, share);
            }
            let v = self.counter_value_of(it);
            if v.is_finite() && v >= 0.0 {
                it.set_num(COUNTER_VALUE_MARK, round(v));
            }
        }
        items.len()
    }
}

// ---- src/systems/tradeActs.js: a paid service as a realm act ----

/// `SERVICE_ACTS`: the acts a counter's paid services are, by mode.
pub fn service_act(mode: &str) -> Option<&'static str> {
    match mode {
        "Repair" => Some("repair"),
        "Identify" => Some("identify"),
        _ => None,
    }
}
/// `SERVICE_FLOOR_SHARE`: the least a service costs, as a share of the best haggler's price.
pub const SERVICE_FLOOR_SHARE: f64 = 0.15;
/// The realm's refusals (`t(...)`'s English).
pub const REALM_REFUSED_TEXT: &str = "The realm refused this change. Try again later.";
pub const SERVICE_UNHELD_TEXT: &str = "The realm does not hold one of those pieces yet. Try again in a moment.";
pub const SERVICE_CHEAP_TEXT: &str = "The realm refused that price for this work.";
pub const SERVICE_POOR_TEXT: &str = "You do not have enough gold.";

/// Where a service act is asked (`actPlaceOf(a)`): the page's own run, a seat no reader places, or a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ServicePlace {
    /// `null`: no seat - the page's own run, at the lowest quality in region 0.
    Unseated,
    /// `false`: a seat nobody can place.
    Unplaceable,
    /// A place: whether it is an interior, the building's quality (`None` where the files name none) and its region.
    At { interior: bool, quality: Option<f64>, region: f64 },
}

impl Counter<'_> {
    /// `serviceFloor(k, pieces, quality, region, minute)`: each piece's own work haggled by the best haggler, times
    /// SERVICE_FLOOR_SHARE; an identification is free about a Witches Festival.
    pub fn service_floor(&self, k: &str, pieces: &[Item], quality: f64, region: f64, minute: f64) -> f64 {
        if k == "identify"
            && [-1440.0, 0.0, 1440.0].iter().any(|d| holiday_id(minute + d, region) == holidays::WITCHES_FESTIVAL)
        {
            return 0.0;
        }
        let or = |n: f64, d: f64| if n.is_nan() || n == 0.0 { d } else { n };
        let mut sum = 0.0;
        for it in pieces {
            let stack = max(1.0, trunc(or(dfo_items::js::to_number(it.get("stackCount")), 1.0)));
            let haggled = if k == "repair" {
                let cost = self.calculate_item_repair_cost(
                    self.rules.item_value_of(it),
                    quality,
                    it.num_or("currentCondition", 0.0),
                    it.num_or("maxCondition", 0.0),
                    None,
                    1000.0,
                );
                calculate_trade_price(cost, quality, BEST, false, true)
            } else {
                let v = max(0.0, or(dfo_items::js::to_number(it.get("value")), 0.0));
                calculate_item_identify_cost(v, holidays::NONE, None)
            };
            sum += floor(haggled * SERVICE_FLOOR_SHARE) * stack;
        }
        sum
    }

    /// `serviceRule(k, entity, a)` without its writes: the pieces act `a` names (`u`, ids among `held` - the pack then
    /// the pieces left at a shop), their state, the price `g` against the floor, then the gold (`gold`, coins and
    /// letters). Answers the pieces' indices in `held`; the realm then takes `g` and, for an identification, marks
    /// them known.
    #[allow(clippy::too_many_arguments)]
    pub fn service_verdict(
        &self,
        k: &str,
        place: ServicePlace,
        held: &[Item],
        u: &Value,
        g: f64,
        gold: f64,
        minute: f64,
    ) -> Result<Vec<usize>, &'static str> {
        let (quality, region) = match place {
            ServicePlace::Unplaceable | ServicePlace::At { interior: false, .. } => return Err(REALM_REFUSED_TEXT),
            ServicePlace::Unseated => (1.0, 0.0),
            ServicePlace::At { quality, region, .. } => (quality.unwrap_or(1.0), region),
        };
        let picks = pieces_of(held, u).ok_or(SERVICE_UNHELD_TEXT)?;
        let open = |it: &Item| {
            if k == "repair" {
                it.num_or("currentCondition", 0.0) < it.num_or("maxCondition", 0.0)
                    && matches!(it.get("repairData"), None | Some(Value::Null))
            } else {
                !item_is_identified(it)
            }
        };
        if !picks.iter().all(|&i| open(&held[i])) {
            return Err(REALM_REFUSED_TEXT);
        }
        let pieces: Vec<Item> = picks.iter().map(|&i| held[i].clone()).collect();
        if g < self.service_floor(k, &pieces, quality, region, minute) {
            return Err(SERVICE_CHEAP_TEXT);
        }
        if gold < g {
            return Err(SERVICE_POOR_TEXT);
        }
        Ok(picks)
    }
}

/// `piecesOf(entity, u)`: each id's piece, once; the last record holding an id wins, as the JS's Map is built.
fn pieces_of(held: &[Item], u: &Value) -> Option<Vec<usize>> {
    let Value::Array(ids) = u else { return None };
    let mut out = Vec::with_capacity(ids.len());
    for (n, id) in ids.iter().enumerate() {
        // a repeated id is no lot; an id that is not a string names no piece (no record keys by one)
        if ids[..n].iter().any(|x| dfo_items::js::strict_eq(Some(x), Some(id))) {
            return None;
        }
        let Value::String(id) = id else { return None };
        out.push(held.iter().rposition(|it| it.str("uid") == Some(id))?);
    }
    Some(out)
}

// ---- src/systems/tradePack.js: what may go on the table ----

/// `BAG_TRADE_TEXT`.
pub const BAG_TRADE_TEXT: &str = "Your Materials Bag stays with you. Every General Store sells one.";
/// `WAGON_LOADED_TRADE_TEXT`.
pub const WAGON_LOADED_TRADE_TEXT: &str = "Empty your wagon before it changes hands.";
/// `WAGON_LOADED_MARKET_WORDS`.
pub const WAGON_LOADED_MARKET_WORDS: &str = "your wagon. Empty it first";
/// `BOUND_TRADE_TEXT` (`src/systems/item/itemBound.js`).
pub const BOUND_TRADE_TEXT: &str = "Bound items cannot be traded.";
/// The realm lock's trade refusal (`realm.locked.trade`).
pub const REALM_LOCKED_TRADE_TEXT: &str = "A piece the realm locked cannot be traded.";

/// `isRealmLocked(item)` (`src/systems/item/itemBound.js`): its ledger key (a craft's provenance, or its id) among `locked`.
pub fn is_realm_locked(item: &Item, locked: &[String]) -> bool {
    let has = |k: &str| item.str(k).is_some_and(|s| locked.iter().any(|l| l == s));
    !locked.is_empty() && (has("provenance") || has("uid"))
}

fn bound_by_nature(rules: &ItemRules, item: &Item) -> bool {
    item.is_true("bound") || rules.book.of(item.template_index()).is_some_and(|t| t.bound == Some(true))
}

/// `isBound(item)`: bound by its own mark, its template's row, or the realm's lock.
pub fn is_bound(rules: &ItemRules, item: &Item, locked: &[String]) -> bool {
    bound_by_nature(rules, item) || is_realm_locked(item, locked)
}

/// `tradeRefusal(item)`: why a piece may not go on the table, in words a player can act on, or `None`. `locked` is
/// the realm's locked ledger keys (none offline).
pub fn trade_refusal(rules: &ItemRules, item: Option<&Item>, locked: &[String]) -> Option<&'static str> {
    let Some(item) = item else { return Some("That is not an item.") };
    if !matches!(item.get("equipSlot"), None | Some(Value::Null)) {
        return Some("Unequip that first.");
    }
    if item.truthy("questItem") {
        return Some("Quest items cannot be traded.");
    }
    if is_summoned(item) {
        return Some("Summoned items cannot be traded.");
    }
    if is_gold_pieces(item) {
        return Some("Offer gold with the gold box.");
    }
    if is_bound(rules, item, locked) {
        return Some(if bound_by_nature(rules, item) { BOUND_TRADE_TEXT } else { REALM_LOCKED_TRADE_TEXT });
    }
    if item.template_index().is_some_and(|t| BOAT_TEMPLATES.contains(&t)) {
        return Some("Boat deeds and boat parts cannot be traded.");
    }
    if is_bag_item(item) {
        return Some(BAG_TRADE_TEXT);
    }
    None
}

/// `wagonLoadedHeld(item, entity)`: piece `at` of `items` is the wagon the player drives, with goods in its store.
pub fn wagon_loaded_held(items: &[Item], at: usize, wagon_items: usize) -> bool {
    at < items.len() && active_wagon_item(items) == Some(at) && wagon_items > 0
}

/// `packTradeRefusal(item, entity)`: `tradeRefusal`'s, and the loaded wagon the player drives. `at` is the piece's
/// index in `items`.
pub fn pack_trade_refusal(
    rules: &ItemRules,
    items: &[Item],
    at: usize,
    wagon_items: usize,
    locked: &[String],
) -> Option<&'static str> {
    trade_refusal(rules, items.get(at), locked)
        .or_else(|| wagon_loaded_held(items, at, wagon_items).then_some(WAGON_LOADED_TRADE_TEXT))
}

/// `wholeLot(records)`: a peer-borne lot through the wire's clamp, or `None` when any record of it does not pass.
pub fn whole_lot(rules: &ItemRules, records: &Value, arena: &dyn ArenaData) -> Option<Vec<Item>> {
    let n = records.as_array()?.len();
    rules.valid_loot_list(records, arena).filter(|items| items.len() == n)
}

/// The pack's `unwire(records)`: the peer's lot as this game mints it, or `None` when any piece is no item or bound.
pub fn unwire_lot(rules: &ItemRules, records: &Value, arena: &dyn ArenaData, locked: &[String]) -> Option<Vec<Item>> {
    whole_lot(rules, records, arena).filter(|items| !items.iter().any(|it| is_bound(rules, it, locked)))
}

/// `offerWeight(entries, gold)`: the kilograms an offer takes out of the pack, each entry at its count.
pub fn offer_weight(rules: &ItemRules, entries: &[(&Item, f64)], gold: f64) -> f64 {
    let mut w = gold * GOLD_PIECE_WEIGHT_KG;
    for (item, count) in entries {
        let mut it = (*item).clone();
        it.set_num("stackCount", *count);
        w += rules.item_weight(&it);
    }
    w
}

/// The pack's `fits(theirItems, theirGold, mineEntries, mineGold)`: whether the pack carries the peer's lot once its
/// own offer has left. `carried_kg` is `carriedWeight(entity)`, `max_kg` `entityMaxEncumbrance(entity)`.
#[allow(clippy::too_many_arguments)]
pub fn pack_fits(
    rules: &ItemRules,
    their_items: &[Item],
    their_gold: f64,
    mine: &[(&Item, f64)],
    mine_gold: f64,
    carried_kg: f64,
    max_kg: f64,
) -> bool {
    let incoming = rules.total_weight(their_items) + their_gold * GOLD_PIECE_WEIGHT_KG;
    carried_kg - offer_weight(rules, mine, mine_gold) + incoming <= max_kg
}
