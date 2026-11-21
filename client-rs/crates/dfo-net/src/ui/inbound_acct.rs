//! pkg-panels-acct: the account-side windows' state, read from what dfo-net already receives (the character record
//! the account service and the relay hand over). Each reader names the JS rule it ports.

use serde_json::Value;

use super::Ask;

/// src/systems/court.js `totalGoldAmount`: the purse and the letters of credit.
pub fn total_gold(record: &Value) -> f64 {
    dfo_rulesd::systems::act_place::total_gold_amount(record)
}

/// The pack's items, in the record's order.
pub fn pack_items(record: &Value) -> impl Iterator<Item = &Value> {
    record.get("items").and_then(Value::as_array).into_iter().flatten()
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// src/ui/item/itemMakerWindow.js `itemMakerFilter`: whether `item` is listed on `tab` (the tab's JS name).
// shortcut: keptEnchantments is read as "no enchantments, not legendary"; a crafted jewel, an identified Rare and a
// Gilded piece (enchanting.js craftedJewelRecipe/rareKeeps/gildedKeeps) are refused here. Upgrade when those three
// are ported to Rust.
pub fn item_maker_filter(item: &Value, tab: &str) -> bool {
    if s(item, "rarity") == "legendary" || s(item, "rarity") == "aetheric" {
        return false;
    }
    if item.get("enchantments").and_then(Value::as_array).is_some_and(|l| !l.is_empty()) {
        return false;
    }
    let group = s(item, "group");
    if group == "UselessItems2" || item.get("potionRecipe").is_some_and(|p| !p.is_null()) {
        return false;
    }
    let weapon_or_armor =
        (group == "Weapons" || group == "Armor") && !(group == "Weapons" && s(item, "name") == "Arrow");
    match tab {
        "WeaponsAndArmor" => weapon_or_armor,
        "Ingredients" => group == "Gems",
        "ClothingAndMisc" => matches!(group, "MensClothing" | "WomensClothing" | "Jewellery"),
        _ => false,
    }
}

/// An item's stack (`stackCount`, 1 when absent).
pub fn stack_count(item: &Value) -> u32 {
    item.get("stackCount").and_then(Value::as_u64).unwrap_or(1) as u32
}

/// src/ui/holdingsPages.js `stableProviderFor`'s `hasHorse`/`hasCart` over the record's pack (inventory_session's
/// has_horse/has_cart, as pane_feed's transport rows read them).
pub fn stable_owned(record: &Value) -> (bool, bool) {
    let items = record.get("items").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let o = crate::pane_feed::transport_owned(items, false);
    (o.horse, o.cart)
}

/// The account answers the account-side windows read, kept as dfo-net hears them (`NetWorld::acct`). Each answer is
/// kept whole (its `data`), the latest one standing; the windows read them in dfo-app's `fill_acct`.
#[derive(Debug, Default)]
pub struct AcctBook {
    /// `accountDecor.list` (POST /v1/homes/decor): the room's decor view (src/ui/decorPanel.js `view`).
    pub decor: Option<Value>,
    /// `accountHomes.rooms` (POST /v1/homes/rooms): the house's rooms to rent (decorPanel.js Rent view).
    pub rooms: Option<Value>,
    /// `realmLineages` (POST /v1/realm/lineages): the account's families (src/systems/realmSaves.js `realmLineages`).
    pub lineages: Option<Vec<Value>>,
    /// The festival as the service last said it (src/systems/festival/festivalClient.js `learn`).
    pub festival: Festival,
    /// The festival town's answer (`accountFestival.town`, POST /v1/festival/town): its Hearth Offerings.
    pub town: Option<Value>,
    /// The character's Firmament record (src/net/firmament/firmamentBook.js `apply`), from `accountFirmament.*`.
    pub firmament: Option<Firmament>,
    /// The house the decor asks name: its map id and building key (the home door's row, set by the game layer).
    pub house: Option<(Value, Value)>,
    /// The window shown now ([`AcctBook::shown`]).
    shown: Option<String>,
    asks: Vec<Ask>,
}

/// festivalClient.js `_state`: every count `None` until an answer says it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Festival {
    pub cakes: Option<i64>,
    pub bowls: Option<i64>,
    pub wares: Vec<String>,
    pub given: Option<i64>,
    pub taken: Option<i64>,
    pub open: Option<bool>,
    pub today: Option<i64>,
    /// The UTC day `today` was said in, and the day the service said the finds are all found.
    pub today_day: Option<f64>,
    pub full_day: Option<f64>,
    /// Whether any answer was heard.
    pub heard: bool,
}

/// firmamentBook.js `state`'s record: the tree and the purses.
#[derive(Debug, Clone, PartialEq)]
pub struct Firmament {
    pub tree: dfo_powers::firmament::Tree,
    pub renown: f64,
    pub stars: f64,
    pub craft: f64,
}

fn safe_int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0).map(|n| n as i64)
}

impl Festival {
    /// festivalClient.js `learn(d)` at the wall instant `now_ms` (the day a count was said in).
    pub fn learn(&mut self, d: &Value, now_ms: f64) {
        if !d.is_object() {
            return;
        }
        self.heard = true;
        let day = dfo_trades::festival::rest::utc_day(now_ms / 1000.0);
        let count = |k: &str| safe_int(d.get(k)).filter(|n| *n >= 0);
        if let Some(c) = count("cakes") {
            self.cakes = Some(c);
        }
        if let Some(b) = count("bowls") {
            self.bowls = Some(b);
        }
        if let Some(w) = d.get("wares").and_then(Value::as_array) {
            let col: Vec<String> = w.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)).collect();
            self.wares = dfo_trades::festival::festival_wares_held(&col.join(" "));
        }
        if let Some(g) = safe_int(d.get("given")) {
            self.given = Some(g);
        }
        if let Some(t) = safe_int(d.get("taken")) {
            self.taken = Some(t);
        }
        if let Some(o) = d.get("open").and_then(Value::as_bool) {
            self.open = Some(o);
        }
        if let Some(t) = count("today") {
            self.today = Some(t);
            self.today_day = Some(day);
        }
        if d.get("capped") == Some(&Value::Bool(true)) || d.get("error").and_then(Value::as_str) == Some("capped") {
            self.full_day = Some(day);
        }
    }
}

impl Firmament {
    /// firmamentBook.js `apply(data)` over the record kept (or the empty one): each field the answer says.
    pub fn apply(prev: Option<&Firmament>, d: &Value) -> Firmament {
        let mut f = prev.cloned().unwrap_or(Firmament {
            tree: dfo_powers::firmament::Tree::default(),
            renown: 1.0,
            stars: 0.0,
            craft: 0.0,
        });
        f.tree = dfo_powers::firmament::law::unpack_tree(d.get("tree").and_then(Value::as_str).unwrap_or(""));
        let int = |k: &str| safe_int(d.get(k)).map(|n| n as f64);
        f.renown = int("renown").unwrap_or(f.renown);
        f.stars = int("stars").unwrap_or(f.stars);
        f.craft = int("craft").unwrap_or(f.craft);
        f
    }
}

impl AcctBook {
    /// The service's answer to `ask`: kept when it is one the windows read. Whether it was.
    pub fn heard(&mut self, ask: &Ask, answer: &Value, now_ms: f64) -> bool {
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let data = answer.get("data").unwrap_or(&Value::Null);
        match ask.route {
            "accountDecor.list" if ok => self.decor = Some(data.clone()),
            "accountHomes.rooms" if ok => self.rooms = Some(data.clone()),
            // realmSaves.js realmLineages: `Array.isArray(r.data?.lineages) ? r.data.lineages : []`
            "realmLineages" if ok => {
                self.lineages = Some(data.get("lineages").and_then(Value::as_array).cloned().unwrap_or_default());
            }
            "accountFestival.town" if ok => {
                self.festival.learn(data, now_ms);
                self.town = Some(data.clone());
            }
            // festivalClient.js: every festival answer is learnt (a refusal's `capped` too)
            r if r.starts_with("accountFestival.") => {
                self.festival.learn(if ok { data } else { answer }, now_ms);
                return false;
            }
            "accountFirmament.state" | "accountFirmament.set" | "accountFirmament.respec" if ok => {
                // firmamentBook.js: `set` and `respec` answer the tree as it stands now, as `state` does
                if data.get("tree").is_some() {
                    self.firmament = Some(Firmament::apply(self.firmament.as_ref(), data));
                }
            }
            _ => return false,
        }
        true
    }

    /// The window shown now (its `PanelId` name), and the character played. A window opened sends the reads its JS
    /// sends on opening, once per opening (the answers land through [`AcctBook::heard`]).
    pub fn shown(&mut self, panel: Option<&str>, character: Option<&str>) {
        if self.shown.as_deref() == panel {
            return;
        }
        self.shown = panel.map(str::to_string);
        use crate::account_routes as r;
        let null = Value::Null;
        let ch = character.map_or(Value::Null, |c| Value::String(c.into()));
        let asks: Vec<Result<Ask, _>> = match panel {
            // decorPanel.js: the room's view and, for an owner, its rooms (decorHost's `load`)
            // shortcut: asked only once the game layer names the house (`house`); online no home row reaches the feed
            // yet (online/mod.rs frame_hooks). Upgrade when the house door's row is handed over.
            Some("decor") => match &self.house {
                Some((m, b)) => vec![r::account_decor_list(m, b, &null, &null), r::account_homes_rooms(m, b, &ch)],
                None => vec![],
            },
            // familyPages.js setFamilyProvider: the provider reads the lines realmLine.js `pull` keeps
            Some("family") => vec![r::realm_lineages()],
            // witchesHost.js wyrd deps `load`: refreshFestival (accountFestival.mine)
            Some("wyrd") => vec![r::account_festival_mine()],
            // firmamentBook.js `read`: the character's tree and purses
            Some("firmament" | "sky" | "growth") if character.is_some() => vec![r::account_firmament_state(&ch)],
            _ => vec![],
        };
        self.asks.extend(asks.into_iter().flatten());
    }

    /// The reads owed the service now, oldest first.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maker_lists_plain_weapons_not_arrows_or_enchanted() {
        let sword = json!({"group": "Weapons", "name": "Longsword"});
        assert!(item_maker_filter(&sword, "WeaponsAndArmor"));
        assert!(!item_maker_filter(&json!({"group": "Weapons", "name": "Arrow"}), "WeaponsAndArmor"));
        assert!(!item_maker_filter(&json!({"group": "Armor", "enchantments": [{"type": 1}]}), "WeaponsAndArmor"));
        assert!(item_maker_filter(&json!({"group": "Gems"}), "Ingredients"));
        assert!(!item_maker_filter(&sword, "MagicItems"));
    }

    #[test]
    fn the_book_keeps_the_windows_answers_and_asks_on_opening() {
        let mut b = AcctBook::default();
        b.shown(Some("family"), Some("c1"));
        b.shown(Some("family"), Some("c1"));
        let asks = b.take_asks();
        assert_eq!(asks.len(), 1);
        assert!(b.heard(&asks[0], &json!({"ok": true, "data": {"lineages": [{"id": "l1"}]}}), 0.0));
        assert_eq!(b.lineages.as_ref().map(Vec::len), Some(1));
        b.shown(Some("firmament"), Some("c1"));
        let a = b.take_asks().remove(0);
        assert!(b.heard(&a, &json!({"ok": true, "data": {"tree": "", "stars": 4, "renown": 3}}), 0.0));
        assert_eq!(b.firmament.as_ref().map(|f| f.stars), Some(4.0));
        b.shown(Some("wyrd"), None);
        let a = b.take_asks().remove(0);
        assert!(!b.heard(&a, &json!({"ok": true, "data": {"cakes": 12, "today": 3}}), 0.0));
        assert_eq!((b.festival.cakes, b.festival.today), (Some(12), Some(3)));
    }
}
