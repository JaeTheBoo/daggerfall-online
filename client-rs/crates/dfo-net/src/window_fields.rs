//! The window fields the JS fills from its own records and the net thread passes on: an item's dye, its enhanced
//! pack page, its condition and a shelf ware's price; the doll's armour numbers and overall figure; the remote list's
//! title (`Loot::title`); the travel map's bounty and lair circles.
//!
//! Each reads the JS record as the JS window reads it (`src/ui/enhanced/enhancedInventory.js`, `src/ui/armourCard.js`,
//! `src/ui/enhanced/enhancedTrade.js`, `src/ui/bounty/bountyMapMark.js`), so the Rust windows show what the JS ones show.

use dfo_combat::damage::pcaao::PCAAO_BODY_PARTS;
use dfo_combat::damage::stock::STRUCK_BODY_PARTS;
use dfo_economy::trade_modes::{CostOptions, Counter, Skills};
use dfo_intent::{Item, MapMark, MapMarkKind};
use dfo_scenerules::ui::top::pack_pages::{page_of, PACK_PAGES};
use dfo_travel::survival::{template, SURVIVAL_GROUP};
use serde_json::Value;

/// `REMOTE_TITLE`: the remote list's title by its kind.
const TITLE_WAGON: &str = "Wagon";
const TITLE_REWARD: &str = "Choose one";
const TITLE_CONTAINER: &str = "Loot";
const TITLE_STORAGE: &str = "Storage";
const TITLE_GROUND: &str = "Ground";
const TITLE_FATE: &str = "Fate";
const TITLE_BAG: &str = "Materials Bag";
/// `BOUNTY_LEGEND_TEXT` and `REVENANT_LEGEND_TEXT`: a circle's label when its mark names none.
const BOUNTY_LABEL: &str = "Bounty";
const REVENANT_LABEL: &str = "Revenant lair";
/// `readBountyMarks`' label cut, in UTF-16 units.
const MARK_LABEL_MAX: usize = 40;
/// src/ui/bounty/bountyMapMark.js `BOUNTY_MARKS_MAX`: the circles a map reads of each kind, the hunts and the lairs apart.
const BOUNTY_MARKS_MAX: usize = 8;

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// `isSurvivalItem` (src/systems/survival/items.js): a camping piece, its count of uses its condition.
fn is_survival_item(it: &Value) -> bool {
    let t = num(it, "templateIndex").unwrap_or(f64::NAN);
    let group = it.get("group");
    (template::CAMPING_EQUIPMENT as f64..=template::CAMPFIRE as f64).contains(&t)
        && group.is_none_or(|g| g.is_null() || g.as_str() == Some(SURVIVAL_GROUP))
}

/// Fills an item's dye, enhanced page and condition from its JS record.
/// - dye: src/systems/item/itemDye.js `itemDyeColor`, the DyeColors value the icon is tinted with (`inventoryItemImage(item).dye`),
///   only where `itemDyeTarget` names a tint (weapons, armour, clothing); other icons are drawn as they are.
/// - page: src/ui/packPages.js `pageOf`, as an index into `PACK_PAGES`.
/// - condition: `(currentCondition, maxCondition)` where the row shows a condition (`itemLine`: a positive
///   maxCondition, and not a survival piece, whose uses are said in words).
pub fn fill_item(it: &mut Item, js: &Value) {
    let item = dfo_items::Item::from_value(js);
    it.dye = item
        .filter(|i| dfo_items::picture::item_dye_target(i).is_some())
        .map(|i| dfo_items::picture::item_dye_color(&i))
        .filter(|d| d.fract() == 0.0 && (0.0..=255.0).contains(d))
        .map(|d| d as u8);
    let page = page_of(js);
    it.page = PACK_PAGES.iter().position(|(id, _)| *id == page).map(|i| i as u8);
    let max = num(js, "maxCondition").unwrap_or(0.0);
    it.condition =
        (max > 0.0 && !is_survival_item(js)).then(|| (num(js, "currentCondition").unwrap_or(0.0) as i32, max as i32));
}

/// Fills an item's loot tier and Materials Bag answer ([`loot_facts`]) from its JS record.
pub fn fill_loot_facts(it: &mut Item, js: &Value, bag: &dfo_sysa::materials_bag::MaterialsBag) {
    let f = loot_facts(js, bag);
    (it.rarity, it.material_item) = (f.rarity, f.material_item);
}

/// What the loot filter reads of a piece that the net Item does not carry: its tier and whether the Materials Bag
/// takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LootFacts {
    /// src/systems/loot/lootRarity.js `rarityOf`: an artifact, its own rolled tier, Magic for an enchanted piece, else Common.
    pub rarity: String,
    /// src/systems/materialsBag.js `isMaterialItem`: a piece the bag's mint makes, unworn, unenchanted and fresh.
    pub material_item: bool,
}

/// `rarityOf(item)` and `isMaterialItem(item)` on an item's JS record. `bag` is built once per rules
/// (`MaterialsBag::new(rules, survivalOn())`).
pub fn loot_facts(js: &Value, bag: &dfo_sysa::materials_bag::MaterialsBag) -> LootFacts {
    match dfo_items::Item::from_value(js) {
        Some(it) => LootFacts { rarity: dfo_items::rarity::rarity_of(&it), material_item: bag.is_material_item(&it) },
        None => LootFacts { rarity: "common".into(), material_item: false },
    }
}

/// A shelf ware's price at a counter that sells (src/ui/enhanced/enhancedTrade.js `rowPrice` in Buy mode, `quotePriceFor`'s remote
/// side): the one ware's lot cost (`tradeCost`), haggled (`getTradePrice`). None where the JS throws.
pub fn shelf_price(counter: &Counter, ware: &Value, opts: &CostOptions, skills: Skills) -> Option<i64> {
    let item = dfo_items::Item::from_value(ware)?;
    let lot = counter.trade_cost("Buy", &[item], opts);
    let price = counter.get_trade_price("Buy", lot.cost, opts.quality, skills, Some(lot.pieces), lot.resale)?;
    price.is_finite().then_some(price as i64)
}

/// src/ui/armourCard.js `dollArmour`: the doll's seven numbers, `armorLabelValue(armorValues[part] ?? 100, displayMod)`:
/// `trunc((100 - av) / 5)` plus the part's display mod (src/systems/entityMods.js `entityArmorDisplayMod`, which the caller folds).
pub fn doll_armour(armor_values: &Value, display_mods: &[f64; 7]) -> [i32; 7] {
    std::array::from_fn(|part| {
        let av = armor_values.get(part).and_then(Value::as_f64).unwrap_or(100.0);
        (((100.0 - av) / 5.0).trunc() + display_mods[part]) as i32
    })
}

/// src/ui/armourCard.js `tenth(overallArmour(parts, struckBodyPartTable()))`: each part's number weighed by how often a blow
/// lands there, to the tenth. `redone` is the combat overhaul's switch (`armorHitFormulaRedone`), whose table wins.
pub fn armour_figure(parts: &[i32; 7], redone: bool) -> f32 {
    let table = if redone { &PCAAO_BODY_PARTS } else { &STRUCK_BODY_PARTS };
    let sum: f64 = table.iter().map(|&p| f64::from(parts[p as usize])).sum();
    // + 0.0 turns -0 into 0, as toFixed(1) prints it
    (dfo_js::round(sum / table.len() as f64 * 10.0) / 10.0 + 0.0) as f32
}

/// What the enhanced pack's remote side shows (src/ui/enhanced/enhancedInventory.js `remoteModel`'s inputs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remote<'a> {
    /// A beaten revenant's choice (`deps.fate`): Some, with its name if it has one.
    pub fate: Option<Option<&'a str>>,
    pub using_bag: bool,
    pub using_wagon: bool,
    /// A choose-one reward (`state.chooseOne`): Some, with its title if it names one.
    pub choose_one: Option<Option<&'a str>>,
    /// An opened container (`deps.loot`): whether it is the player's own storage, and its title.
    pub loot: Option<(bool, Option<&'a str>)>,
}

/// `remoteModel(deps, state).title`: the remote list's window title, in the JS's order of claims.
pub fn remote_title(r: &Remote) -> String {
    if let Some(name) = r.fate {
        return name.unwrap_or(TITLE_FATE).to_string();
    }
    let own = |t: Option<&str>, fallback: &str| t.filter(|t| !t.is_empty()).unwrap_or(fallback).to_string();
    if r.using_bag {
        TITLE_BAG.into()
    } else if r.using_wagon {
        TITLE_WAGON.into()
    } else if let Some(t) = r.choose_one {
        own(t, TITLE_REWARD)
    } else {
        match r.loot {
            Some((true, t)) => own(t, TITLE_STORAGE),
            Some((false, _)) => TITLE_CONTAINER.into(),
            None => TITLE_GROUND.into(),
        }
    }
}

/// A box of map pixels the marks are read over (src/ui/bounty/bountyMapMark.js `readBountyMarksIn`'s `{ x0, y0, w, h }`): the held
/// map's continent frame while it is shown, the Bay's own sheet else (src/ui/heldMap.js `_marksBox`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarksBox {
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// The Bay's own sheet (`{ x0: 0, y0: 0, w: MAP_WIDTH, h: MAP_HEIGHT }`), the box the travel map reads its marks over
/// while it shows the Bay. The continent or zone map reads them over the continent's frame instead (src/ui/heldMap.js
/// _marksBox).
// BAY-OWN: the Bay sheet's own size, used only while the Bay's sheet is shown
pub const BAY_SHEET: MarksBox = MarksBox { x0: 0.0, y0: 0.0, w: 1000.0, h: 500.0 };

/// `readBountyMarksIn(fn, box, fallback)`: each mark moved into the box, checked (finite, a positive radius, on the
/// box), labelled and moved back; at most `BOUNTY_MARKS_MAX`, counted after the bounds, so a mark off the box never
/// takes an on-map mark's place.
fn read_marks(list: &[Value], kind: MapMarkKind, fallback: &str, b: MarksBox) -> Vec<MapMark> {
    list.iter()
        .filter_map(|m| {
            let (cx, cy, r) = (num(m, "cx")? - b.x0, num(m, "cy")? - b.y0, num(m, "r")?);
            if ![cx, cy, r].iter().all(|v| v.is_finite()) || r <= 0.0 {
                return None;
            }
            if cx + r < 0.0 || cy + r < 0.0 || cx - r > b.w || cy - r > b.h {
                return None;
            }
            let label = match m.get("label") {
                None | Some(Value::Null) => fallback.to_string(),
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
                Some(Value::Bool(b)) => b.to_string(),
                // shortcut: an object or list label words as the fallback, not as JS String(); the hosts only write text
                Some(_) => fallback.to_string(),
            };
            let cut: Vec<u16> = label.encode_utf16().take(MARK_LABEL_MAX).collect();
            Some(MapMark { kind, cx: cx + b.x0, cy: cy + b.y0, r, label: String::from_utf16_lossy(&cut) })
        })
        .take(BOUNTY_MARKS_MAX)
        .collect()
}

/// The travel map's circles (`Player::map_marks`): the world's bounty marks (src/scenes/world.js `bounties`: the hunts held, the
/// named mark, the house's fallen) then the lairs heard of (src/systems/revenant/revenant.js `revenantMapMarks`), each read over the map's
/// box `b` as src/ui/bounty/bountyMapMark.js `readBountyMarksIn` reads it (finite, a positive radius, on the box, the label cut to
/// 40, at most `BOUNTY_MARKS_MAX` of each kind, counted after the bounds).
pub fn map_marks(bounties: &[Value], revenants: &[Value], b: MarksBox) -> Vec<MapMark> {
    let mut out = read_marks(bounties, MapMarkKind::Bounty, BOUNTY_LABEL, b);
    out.extend(read_marks(revenants, MapMarkKind::Revenant, REVENANT_LABEL, b));
    out
}
