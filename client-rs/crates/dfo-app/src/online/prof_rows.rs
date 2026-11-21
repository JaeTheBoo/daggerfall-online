//! The professions book's window rows online (pkg-winrows-profwords): the potion maker's door, its grid and cauldron,
//! the station's work, and the crafting writs the Work tab read. The book is `world.prof.book` (online/prof.rs, read
//! from the account service at entry and rejoin); the pack is the picked save's entity.

use dfo_trades::professions::book::ProfBook;
use serde_json::Value;

use crate::hosts::windows::craft_writ::Writ;
use crate::hosts::windows::feed::HostWord;
use crate::hosts::windows::potion::{Door, Unit};

/// The Mages Guild service whose maker brews (worldModes.js `alchemyHere`'s GuildHall row).
const MAKE_POTIONS: &str = "MakePotions";
/// DFU's potion recipe sheet (MiscItems, loot.js `POTION_RECIPE_TEMPLATE_INDEX`).
const RECIPE_SHEET: f64 = 278.0;

/// One cell of the maker's grid: what it puts in the cauldron, and how many it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub unit: Unit,
    pub count: u32,
}

/// What the rows keep across frames: the maker's cauldron and station, and the writs heard.
#[derive(Clone, Debug, Default)]
pub struct ProfRows {
    /// Whether the maker opened at an alchemy station.
    pub station: bool,
    pub cauldron: Vec<Unit>,
    /// The recipe the cauldron was filled from (`name` on the window).
    pub picked: String,
    /// The crafting writs (`crafts.writs`) of the Work tab's last read.
    pub writs: Vec<Value>,
}

/// The frame's rows the book gives the window hosts.
#[derive(Clone, Debug, Default)]
pub struct ProfFrame {
    pub door: Option<Door>,
    pub mix: Option<String>,
    pub cauldron: Vec<Unit>,
    pub words: Vec<HostWord>,
    pub writs: Vec<Value>,
    pub items: Vec<Value>,
    pub potion: Option<(dfo_ui_panes::classic::potion::PotionView, Vec<String>)>,
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

/// systems/potions.js `isIngredient`: templates 0..=77 of an ingredient group.
fn ingredient(it: &Value) -> bool {
    let g = it.get("group").and_then(Value::as_str).unwrap_or("");
    g.contains("Ingredients") && dfo_scenerules::ui::top::pack_pages::is_ingredient_template(it.get("templateIndex"))
}

fn carried(entity: Option<&Value>) -> Vec<Value> {
    let Some(e) = entity else { return Vec::new() };
    ["items", "wagonItems", "bagItems"]
        .iter()
        .filter_map(|k| e.get(*k).and_then(Value::as_array))
        .flatten()
        .cloned()
        .collect()
}

impl ProfRows {
    /// The maker's grid (potionMakerHost.js: the carried ingredients, and at a station the Stores' rows, `storeItems`),
    /// each less what the cauldron holds of it.
    pub fn grid(&self, book: &ProfBook, entity: Option<&Value>) -> Vec<Cell> {
        let mut cells: Vec<Cell> = Vec::new();
        for it in carried(entity).iter().filter(|it| ingredient(it)) {
            let unit = Unit {
                stores: None,
                template: num(it.get("templateIndex")),
                group: it.get("group").and_then(Value::as_str).map(str::to_string),
            };
            let n = num(it.get("stackCount")).max(1.0) as u32;
            match cells.iter_mut().find(|c| c.unit == unit) {
                Some(c) => c.count += n,
                None => cells.push(Cell { unit, count: n }),
            }
        }
        if self.station {
            for (key, template) in dfo_magic::alchemy::ingredient_key_table() {
                let n = book.stores_workable(key).max(0.0).trunc() as u32;
                if n > 0 {
                    let unit = Unit { stores: Some(key.clone()), template: *template, group: None };
                    cells.push(Cell { unit, count: n });
                }
            }
        }
        for u in &self.cauldron {
            if let Some(c) = cells.iter_mut().find(|c| &c.unit == u) {
                c.count = c.count.saturating_sub(1);
            }
        }
        cells.retain(|c| c.count > 0);
        cells
    }

    /// The recipes the carried recipe sheets name (potionMakerHost.js `recipeKeys`), by name.
    pub fn recipes(entity: Option<&Value>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for it in carried(entity) {
            let sheet = it.get("group").and_then(Value::as_str) == Some("MiscItems")
                && num(it.get("templateIndex")) == RECIPE_SHEET;
            let key = num(it.get("potionRecipeKey")) as i32;
            if !sheet || key == 0 {
                continue;
            }
            if let Some(p) = dfo_magic::alchemy::potions().iter().find(|p| p.key == key) {
                if !out.contains(&p.name) {
                    out.push(p.name.clone());
                }
            }
        }
        out
    }

    /// The frame: the shop's service press opens the maker, the panel's presses fill its cauldron, a Mix at a station
    /// is the station's work. `shop` is the popup the server has open, `intents` the frame's presses.
    pub fn frame(
        &mut self,
        book: &ProfBook,
        entity: Option<&Value>,
        shop: Option<&dfo_intent::Shop>,
        intents: &[dfo_intent::Intent],
        gold: u64,
    ) -> ProfFrame {
        use dfo_intent::{Intent, ShopAsk, ShopKind};
        let mut words = Vec::new();
        let hall = matches!(shop.map(|s| &s.kind), Some(ShopKind::Hall { service, .. }) if service == MAKE_POTIONS);
        // shortcut: the door's station is the Mages Guild hall's Make Potions only (an Alchemist's, a home's and a
        // caravan's alchemy station are not routed); route them when the interior's building reaches the client.
        let fee = dfo_trades::professions::law::ALCHEMY_FEE;
        let door = |station: bool| Door {
            station,
            rank: num(book.state.tracks.get("alchemy").and_then(|t| t.get("rank"))),
            fee: if station { fee } else { 0.0 },
        };
        for i in intents {
            match i {
                // potionMakerHost.js: the maker mounted over the world at the hall's service
                Intent::Shop(ShopAsk::Service) if hall => {
                    *self = Self { station: true, writs: std::mem::take(&mut self.writs), ..Self::default() };
                    words.push(HostWord::PotionOpen);
                }
                Intent::Ui(a) if a.screen == crate::hosts::windows::potion::SCREEN => {
                    let arg = a.args.first().map_or("", String::as_str);
                    match a.verb.as_str() {
                        // ui/potionMakerWindow.js _add / _remove (CLIENT-DECIDES: the cauldron is the window's own)
                        "Add" => {
                            let grid = self.grid(book, entity);
                            if let Some(c) = arg.parse::<usize>().ok().and_then(|i| grid.get(i)) {
                                self.cauldron.push(c.unit.clone());
                            }
                        }
                        "Remove" => {
                            if let Some(i) = arg.parse::<usize>().ok().filter(|i| *i < self.cauldron.len()) {
                                self.cauldron.remove(i);
                            }
                        }
                        // _pick: the cauldron filled from the recipe's ingredients the grid holds
                        "Pick" => {
                            self.cauldron.clear();
                            self.picked = arg.to_string();
                            let want = dfo_magic::alchemy::potions()
                                .iter()
                                .find(|p| p.name == arg)
                                .map(|p| p.ingredients.clone());
                            for t in want.unwrap_or_default() {
                                let grid = self.grid(book, entity);
                                if let Some(c) = grid.iter().find(|c| c.unit.template == t) {
                                    self.cauldron.push(c.unit.clone());
                                }
                            }
                        }
                        // stationFeeHost.js createStationFees press: the brew at the station is a work, its fee asked
                        "Mix" => {
                            if self.station {
                                words.push(HostWord::StationWork {
                                    // shortcut: actThroughHome() read as the book's `stations`; read the home's hold
                                    // when it reaches the client.
                                    through_home: book.state.stations,
                                    station: "alchemy".into(),
                                    fee,
                                    free_room: None,
                                });
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        let units = self.cauldron.clone();
        let templates: Vec<f64> = units.iter().map(|u| u.template).collect();
        let mix = crate::hosts::windows::potion::mixed_of(&templates);
        // the mix asked is answered by the service; the window empties (CLIENT-DECIDES)
        if intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.screen == "potion" && a.verb == "Mix")) {
            self.cauldron.clear();
            self.picked.clear();
        }
        let cell = |n: u32| dfo_ui::inventory::ItemCell { stack: n, ..Default::default() };
        // shortcut: the grid's cells carry counts only (no item icons); draw the items' art when the pack's art is read online.
        let view = dfo_ui_panes::classic::potion::PotionView {
            ingredients: self.grid(book, entity).iter().map(|c| cell(c.count)).collect(),
            cauldron: self.cauldron.iter().map(|_| cell(1)).collect(),
            name: self.picked.clone(),
            gold,
        };
        ProfFrame {
            door: Some(door(self.station)),
            mix,
            cauldron: units,
            words,
            writs: self.writs.clone(),
            items: entity.and_then(|e| e.get("items")).and_then(Value::as_array).cloned().unwrap_or_default(),
            potion: Some((view, Self::recipes(entity))),
        }
    }

    /// The Work tab's read heard (`/v1/writs/list`'s `crafts.writs`): kept until the next.
    pub fn heard(&mut self, reply: &Value) {
        let data = reply.get("data").unwrap_or(reply);
        if let Some(w) = data.get("crafts").and_then(|c| c.get("writs")).and_then(Value::as_array) {
            self.writs = w.clone();
        }
    }
}

/// craftWritLaw.js `craftProductOf`, read off the key alone (`kind:id`): a potion's DFU key, a dish's id, a kit's key.
// shortcut: tier/faction/name are not read (craftProducts' table not ported); the delivery reads only kind, id and key.
pub fn craft_book(writs: &[Value]) -> dfo_economy::craft_writ::CraftBook {
    use dfo_economy::craft_writ::{CraftBook, CraftProduct};
    let mut b = CraftBook::default();
    for w in writs {
        let Some(key) = w.get("product").and_then(Value::as_str) else { continue };
        let (kind, id) = key.split_once(':').unwrap_or((key, ""));
        let potion_key =
            (kind == "potion").then(|| dfo_magic::alchemy::potion_by_id(id).map(|p| f64::from(p.key))).flatten();
        let p = CraftProduct {
            key: key.into(),
            kind: kind.into(),
            id: id.into(),
            name: String::new(),
            tier: 0.0,
            faction: 0.0,
            potion_key,
        };
        b.products.insert(key.into(), p);
    }
    b.dish_recipes = dfo_rulesd::net::recipe_law::recipes()
        .iter()
        .filter(|r| r.get("kind").and_then(Value::as_str) == Some("dish"))
        .filter_map(|r| r.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    b
}

/// A writ as craftWritHost.js reads it (`w.id`, `kind`, `product`, `qty`, `brewed`, `pieces`).
pub fn writ_of(w: &Value) -> Writ {
    let s = |k: &str| w.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Writ {
        id: s("id"),
        kind: s("kind"),
        product: s("product"),
        qty: num(w.get("qty")),
        brewed: num(w.get("brewed")),
        pieces: w
            .get("pieces")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Intent, Shop, ShopAsk, ShopKind, UiAsk};
    use serde_json::json;

    fn hall() -> Shop {
        let kind = ShopKind::Hall {
            member: true,
            service: MAKE_POTIONS.into(),
            key: None,
            reforge: false,
            lift: false,
            heal_curse: false,
        };
        Shop { kind, portal: None, wardrobe: None }
    }
    fn ui(verb: &str, a: &str) -> Intent {
        Intent::Ui(UiAsk { screen: "potion".into(), verb: verb.into(), args: vec![a.into()] })
    }

    #[test]
    fn the_hall_service_opens_the_maker_at_a_station_and_mix_is_a_station_work() {
        let book = ProfBook::new(0.0);
        let e = json!({ "items": [
            { "group": "PlantIngredients1", "templateIndex": 1, "stackCount": 2 },
            { "group": "MiscItems", "templateIndex": 278, "potionRecipeKey": dfo_magic::alchemy::potions()[0].key }
        ] });
        let mut r = ProfRows::default();
        let f = r.frame(&book, Some(&e), Some(&hall()), &[Intent::Shop(ShopAsk::Service)], 10);
        assert!(matches!(f.words[..], [HostWord::PotionOpen]));
        assert!(f.door.as_ref().unwrap().station);
        let (v, recipes) = f.potion.unwrap();
        assert_eq!(v.ingredients.len(), 1);
        assert_eq!(recipes, vec![dfo_magic::alchemy::potions()[0].name.clone()]);
        let f = r.frame(&book, Some(&e), None, &[ui("Add", "0")], 10);
        assert_eq!(f.cauldron.len(), 1);
        assert_eq!(f.potion.unwrap().0.ingredients[0].stack, 1);
        let f = r.frame(&book, Some(&e), None, &[ui("Mix", "")], 10);
        assert!(matches!(&f.words[..], [HostWord::StationWork { station, .. }] if station == "alchemy"));
        assert!(r.cauldron.is_empty());
    }

    #[test]
    fn offline_shop_no_open_and_writs_are_kept() {
        let book = ProfBook::new(0.0);
        let mut r = ProfRows::default();
        let f = r.frame(&book, None, None, &[Intent::Shop(ShopAsk::Service)], 0);
        assert!(f.words.is_empty() && !f.door.unwrap().station);
        r.heard(&json!({ "ok": true, "data": { "crafts": { "writs": [
            { "id": "w1", "kind": "potion", "product": "potion:healing", "qty": 2, "brewed": 1 }
        ] } } }));
        let w = writ_of(&r.writs[0]);
        assert_eq!((w.id.as_str(), w.qty, w.brewed), ("w1", 2.0, 1.0));
        let b = craft_book(&r.writs);
        assert_eq!(
            b.writ_potion_key("potion:healing").is_some(),
            dfo_magic::alchemy::potion_by_id("healing").is_some()
        );
    }
}
