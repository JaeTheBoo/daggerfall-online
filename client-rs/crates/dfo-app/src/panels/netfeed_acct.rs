//! pkg-panels-acct: the account-side windows' rows online, read from the character's record (the entity the account
//! service and the relay hand over). Each state reads the record as the JS window's deps read it; a window whose rows
//! the record does not carry stays closed online (its sample shows only offline).

use dfo_economy::bank::{ship_model_id, ship_price};
use dfo_net::intent::NetWorld;
use dfo_sysa::appearances as ap;
use dfo_ui::hud::Art;
use dfo_ui::inventory::ItemCell;
use dfo_ui_desk::bank::{price_row, PurchaseRow};
use dfo_ui_desk::itemmaker::{EnchantRow, ItemMakerState, MakerLabels, MakerTab, TAB_PAGES};
use dfo_ui_systems::collections::{
    AccountStage, CollectionsState, Gathered, GatheredRow, LookGroup, LookRow, WardrobeEntry, WardrobeKind,
};
use dfo_ui_systems::growth::{GrowthState, LevelFacts, Section, SpecModel, SECTIONS};
use dfo_ui_systems::wardrobe::{LookOffer, WardrobeCard, WardrobePiece, WardrobeState};
use serde_json::Value;

use super::netfeed::PaneRows;
use super::Feed;

/// The account-side windows' rows into `feed`, from the record in `rows`. No record: the fields are left as they were
/// (closed online).
pub fn fill_acct(feed: &mut Feed, _world: &mut NetWorld, rows: &PaneRows) {
    let Some(e) = rows.entity else { return };
    feed.wardrobe = Some(Box::new(Wardrobe::of(e)));
    feed.collections = Some(Box::new(Looks::of(e)));
    feed.growth = Some(Box::new(Growth::of(e)));
    feed.bank = Some((true, ship_rows()));
    feed.item_maker = Some(Box::new(Maker::of(e)));
    feed.stable = Some(Box::new(Stable(dfo_net::ui::inbound_acct::stable_owned(e))));
}

/// src/ui/holdingsPages.js `stableProviderFor(...).stable` over the record: what the pack owns.
// shortcut: `hcc` is read as off and `view` as none (runtime.stableView is the Horse Cart and Cargo runtime's, local,
// not on the wire), so the page shows ownership and the mod's turn-on line; wagonKind is read as a plain wagon
// (stableWagonName's default). Upgrade when the app hands its horse-cart runtime's view over.
struct Stable((bool, bool));

impl dfo_ui_social::holdings::HoldingsState for Stable {
    fn stable(&self) -> dfo_ui_social::holdings::StableModel {
        dfo_ui_social::holdings::StableModel {
            hcc: false,
            has_horse: self.0 .0,
            has_cart: self.0 .1,
            view: None,
            wagon_name: "Your wagon".into(),
            wagon_kind: None,
        }
    }
}

/// src/ui/item/itemMakerWindow.js over the record: the pack through `itemMakerFilter` (inbound_acct), the gold label.
// shortcut: no icons (the item art is the inventory screen's, not the feed's) and nothing selected; the window's own
// pick, lists and costs are the app's once it holds the maker. Upgrade when the feed carries the item art.
struct Maker {
    tabs: [Vec<u32>; 4],
    gold: f64,
}

impl Maker {
    fn of(e: &Value) -> Self {
        use dfo_net::ui::inbound_acct as ia;
        let tab = |t: &str| ia::pack_items(e).filter(|i| ia::item_maker_filter(i, t)).map(ia::stack_count).collect();
        Maker {
            tabs: [tab("WeaponsAndArmor"), tab("MagicItems"), tab("ClothingAndMisc"), tab("Ingredients")],
            gold: dfo_net::ui::inbound_acct::total_gold(e),
        }
    }
}

impl ItemMakerState for Maker {
    fn items(&self, tab: MakerTab) -> Vec<ItemCell> {
        let i = TAB_PAGES.iter().position(|t| *t == tab).unwrap_or(0);
        self.tabs[i].iter().map(|&stack| ItemCell { icon: None, background: None, stack }).collect()
    }
    fn selected(&self) -> Option<ItemCell> {
        None
    }
    fn powers(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn side_effects(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn labels(&self) -> MakerLabels {
        MakerLabels { available_gold: (self.gold.max(0.0).trunc() as i64).to_string(), ..MakerLabels::default() }
    }
}

/// src/ui/bankPurchaseWindow.js `rows` over SHIP_LIST (PopulatePriceList's ships arm): each ship type at its flat price.
// shortcut: the ships arm only; the houses arm needs the region's houses on the market (`hooks.houses`, read from
// ARENA2 blocks). Upgrade when the bank window hands its region's houses over.
pub fn ship_rows() -> Vec<PurchaseRow> {
    [0.0, 1.0]
        .iter()
        .map(|&s| PurchaseRow {
            text: price_row("Price : %s gold", &(ship_price(s) as i64).to_string()),
            model: Some(ship_model_id(s) as u32),
        })
        .collect()
}

/// src/systems/equip.js `equipTableOf` as the wire carries it: each item in the pack names its slot (`equipSlot`).
fn equip_table(e: &Value) -> Vec<Value> {
    let mut t = vec![Value::Null; 27];
    for it in e.get("items").and_then(Value::as_array).into_iter().flatten() {
        if let Some(s) = it.get("equipSlot").and_then(Value::as_i64).filter(|s| (0..27).contains(s)) {
            t[s as usize] = it.clone();
        }
    }
    t
}

fn name_of(it: &Value) -> String {
    it.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

/// src/ui/wardrobe/wardrobeWindow.js `draw` and `card` over the record.
struct Wardrobe {
    e: Value,
    gold: f64,
    pieces: Vec<(usize, &'static str, Value)>,
}

impl Wardrobe {
    fn of(e: &Value) -> Self {
        let table = equip_table(e);
        let pieces = ap::wardrobe_pieces(&table).into_iter().map(|(s, k)| (s, k, table[s].clone())).collect();
        Wardrobe { e: e.clone(), gold: dfo_net::ui::inbound_acct::total_gold(e), pieces }
    }
}

impl WardrobeState for Wardrobe {
    fn gold(&self) -> i64 {
        self.gold.max(0.0).trunc() as i64
    }
    fn pieces(&self) -> Vec<WardrobePiece> {
        let rules = crate::itemart::rules();
        self.pieces
            .iter()
            .map(|(slot, _, it)| {
                let line = ap::look_line(rules, it);
                WardrobePiece {
                    name: name_of(it),
                    slot: ap::slot_name(*slot as i64),
                    look_now: (!line.is_empty()).then(|| line.trim_start_matches("Looks like ").to_string()),
                }
            })
            .collect()
    }
    fn card(&self, piece: usize) -> WardrobeCard {
        let rules = crate::itemart::rules();
        let Some((_, kind, it)) = self.pieces.get(piece) else { return WardrobeCard::default() };
        let group = ap::look_groups(&self.e).into_iter().find(|g| g.kind == *kind);
        let worn = ap::appearance_of(it);
        let who = ap::Wearer { worn: true, gold: self.gold };
        let looks = ap::looks_for_piece(&self.e, it)
            .into_iter()
            .map(|l| {
                let on = worn == Some(l);
                let why = if on { None } else { ap::wear_refusal(rules, &self.e, who, it, Some(&l.to_field())) };
                LookOffer {
                    name: ap::look_name(rules, l),
                    fee: ap::wardrobe_fee(rules, l) as i64,
                    on,
                    why: why.map(str::to_string),
                }
            })
            .collect();
        WardrobeCard {
            kind_count: group.map(|g| (ap::kind_name(kind), g.held as i64, g.total as i64)),
            wears_other: worn.is_some(),
            looks,
        }
    }
    // shortcut: no figure online (the preview rig is the JS's three.js body). Upgrade when the paperdoll draws a
    // piece in a look.
    fn preview(&self, _: usize, _: Option<Option<usize>>) -> Option<(Art, String)> {
        None
    }
}

/// src/ui/collectionsPage.js's Looks part over the record (`lookGroups`).
// shortcut: the wardrobe kinds' entries (titles, auras, ...) need wardrobeCatalogue.js WARDROBE/wardrobeAvail (883
// lines, flagged to the rules thread) and the gathered parts need the hub's trophy and fish books; both are empty.
struct Looks {
    groups: Vec<LookGroup>,
}

impl Looks {
    fn of(e: &Value) -> Self {
        let rules = crate::itemart::rules();
        let worn: Vec<&'static ap::Look> = equip_table(e).iter().filter_map(ap::appearance_of).collect();
        let groups = ap::look_groups(e)
            .into_iter()
            .map(|g| LookGroup {
                kind: ap::kind_name(g.kind),
                held: g.held as i64,
                total: g.total as i64,
                looks: g
                    .looks
                    .iter()
                    .map(|(l, held)| LookRow {
                        key: l.code(),
                        name: ap::look_name(rules, l),
                        held: *held,
                        worn: worn.contains(l),
                        every_mint_makes: false,
                        fee: ap::wardrobe_fee(rules, l) as i64,
                    })
                    .collect(),
            })
            .collect();
        Looks { groups }
    }
}

impl CollectionsState for Looks {
    fn account(&self) -> AccountStage {
        AccountStage::In { busy: false, said: None }
    }
    fn entries(&self, _: WardrobeKind) -> Vec<WardrobeEntry> {
        Vec::new()
    }
    fn festival_until(&self) -> String {
        String::new()
    }
    fn look_groups(&self) -> Vec<LookGroup> {
        self.groups.clone()
    }
    fn gathered(&self, _: Gathered) -> Vec<GatheredRow> {
        Vec::new()
    }
}

/// src/ui/growth/growthTab.js `growthSections`, `growthDue` and `levelPage` over the record.
// shortcut: the Specs page's model (pathChoices, martialChoices) and the Firmament's stars are not read; the Level page
// and its owed mark are. Upgrade when the master-skill paths are ported to Rust.
struct Growth {
    level: u32,
    owed: bool,
}

impl Growth {
    fn of(e: &Value) -> Self {
        let level = e.get("level").and_then(Value::as_f64).unwrap_or(1.0).max(1.0) as u32;
        Growth {
            level,
            owed: e.get("readyToLevelUp").is_some_and(|v| v.as_bool().unwrap_or(v.as_f64().is_some_and(|n| n != 0.0))),
        }
    }
}

impl GrowthState for Growth {
    fn sections(&self) -> Vec<Section> {
        // no captain's sky handed over online (growthSections drops Captain)
        SECTIONS.iter().copied().filter(|s| *s != Section::Captain).collect()
    }
    fn due(&self, s: Section) -> u32 {
        u32::from(s == Section::Level && self.owed)
    }
    fn level(&self) -> LevelFacts {
        let cap = dfo_sheet::level::LEVEL_CAP as u32;
        LevelFacts {
            level: self.level,
            owed: self.owed,
            at_cap: self.level >= cap,
            level_cap: cap,
            ..LevelFacts::default()
        }
    }
    fn firmament_online(&self) -> bool {
        true
    }
    fn spec_model(&self) -> SpecModel {
        SpecModel::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_fills_the_account_windows() {
        let e = serde_json::json!({ "level": 7, "readyToLevelUp": true, "goldPieces": 300, "items": [] });
        let rows = PaneRows { entity: Some(&e), online: true, ..PaneRows::default() };
        let mut f = Feed::default();
        fill_acct(&mut f, &mut NetWorld::default(), &rows);
        let g = f.growth.as_deref().unwrap();
        assert_eq!((g.level().level, g.due(Section::Level)), (7, 1));
        assert!(f.wardrobe.as_deref().unwrap().pieces().is_empty());
        let (ships, rows) = f.bank.unwrap();
        assert!(ships && rows.len() == 2 && rows[0].text == "Price : 100000 gold");
    }
}
