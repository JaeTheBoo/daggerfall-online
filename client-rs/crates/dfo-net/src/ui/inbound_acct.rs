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
    /// The Reforge's last act answered (craftAsk.js `pressed`): a count that moves with each, the press as asked,
    /// and the realm's refusal (`None` on a yes); the window is told it once (reforgeWindow.js `say`).
    pub forge_told: Option<(u64, ForgeAsk, Option<String>)>,
    forge_n: u64,
    /// firmamentWindow.js loadBuild's line (`say`): the words and whether they are good news.
    pub firm_said: Option<(String, bool)>,
    /// The region stood in (the wallet's `region`, firmamentBook.js respec), set by the feed: an index into the
    /// world's regions (0..70), or none.
    pub firm_region: Option<i64>,
    /// A respec waiting on its answer (realmSaves.js realmGoldAct): the ask, the tries made, when the next goes
    /// (the feed's clock, ms; 0 while one is out, negative: the wait not yet started), and the sequence it was asked at.
    firm_respec: Option<(Ask, u32, f64, f64)>,
    /// A Family window press, for the feed to take over the save and the world it stands in (legacyHost.js).
    pub family_asked: Option<FamilyAsk>,
    /// pkg-panels-acct: the join's save state as the driver reads it (`lost`, `busy`), None while a home holds it.
    pub save_state: Option<(bool, bool)>,
    /// pkg-panels-acct: the questline claims asked and not yet answered (the quest host's layer `pending`), whose
    /// refusals the journal says under their steps.
    pub ql_pending: Vec<dfo_quest::questlines::layer::Claim>,
    /// The mantle passed and its tombstone kept: the Succession waits on the player's choice (legacyHost.js
    /// passMantle's `outcome`, world.js openLegacySuccession).
    pub heir_wait: bool,
    /// The Succession window to open (taken by the client).
    pub open_succession: bool,
    /// The Succession window's press while `heir_wait` holds: the chosen key, or `None` for End the line.
    pub heir_asked: Option<Option<String>>,
    /// The character to play next (legacyHost.js switchTo's `play`, world.js `loadCharacter`: online a member is a
    /// realm character of their own, joined as any is); `Some(None)`: back to the characters (the mantle passed).
    pub leave: Option<Option<String>>,
    /// Lines for the player (legacyHost.js `deps.say`), taken by the driver.
    pub said: Vec<String>,
    /// The Scry row pressed (renderScry's press), for the feed to scry over the region's rows.
    pub scry_asked: Option<usize>,
    /// The places scried this session (discovery.js `discoverLocation`): map id, region and name.
    pub scried: Vec<(f64, String, String)>,
    /// skyWindow's Accept (revenantCompanions.js `setSwornStars`): the sworn revenant's stars, for the app's revenant
    /// book to write (taken by the feed).
    pub sworn_stars: Option<Vec<String>>,
    /// captainTreeWindow's Accept (captainLedger `setTree`): the captain's stars, read over the save's ledger tree.
    pub captain_tree: Option<Vec<String>>,
    /// The realm record joined (`/v1/realm/join`'s `{ id, lease, seq }`), for realmSaves.js `realmGoldAct`.
    pub realm: Option<(String, String, f64)>,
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
    /// The account's wardrobe (`readAccount`'s `data.wardrobe`, and each wear's answer, which is the wardrobe after
    /// it): what the Collections page and the Wyrd Sister read as held and worn.
    pub wardrobe: Option<Value>,
    /// The house the decor asks name: its map id and building key (the home door's row, set by the game layer).
    pub house: Option<(Value, Value)>,
    /// The Firmament window's edits not yet accepted (firmamentWindow.js `pending`): `None` is the record's tree.
    pub firm_pending: Option<dfo_powers::firmament::Tree>,
    /// worldModes.js openHomeTransfer: the owner's menu's T pressed at (map id, building key), for the client to
    /// take with the door's home row and open the transfer window.
    pub transfer_asked: Option<(i64, i64)>,
    /// The door the transfer window stands for, with the town's homes row for it (the feed's `rows.home`).
    pub transfer_home: Option<(i64, i64, Value)>,
    /// The Item Maker's own state (itemMakerWindow.js `tab`, `selected`, `_picks`), kept while it stands.
    pub maker: MakerSel,
    /// decorTool.js's presses (Place, Move, the turns, the switches, the station, Offer, the painter, the bar), for the
    /// app's placement tool (it knows the catalogue and where the player stands) to answer.
    pub decor_tool: Vec<dfo_intent::UiAsk>,
    /// Horse Cart and Cargo is on (the app reads its mod setting each frame).
    pub hcc: bool,
    /// The Stable's acts, for the app to run on the save (inbound_acct_stable.rs), and the last one's word.
    pub stable_asked: Vec<dfo_intent::UiAsk>,
    pub stable_said: Option<(String, bool)>,
    /// The character played, as the last [`AcctBook::shown`] named it.
    character: Option<String>,
    /// The window shown now ([`AcctBook::shown`]).
    shown: Option<String>,
    asks: Vec<Ask>,
}

/// The Item Maker's state online: the tab (its JS name), the piece's index on it, and the picks
/// (`[effect, setting, list]`, list 0 the powers, 1 the side effects).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MakerSel {
    pub tab: String,
    pub sel: Option<usize>,
    pub picks: Vec<(String, i64, u8)>,
    /// The name typed in the rename box (itemMakerWindow.js `itemName`), empty for none.
    pub name: String,
    /// The Enchanting share off, a whole percent (itemMakerWindow.js `goldDiscountPct`), 0 for none.
    // shortcut: nothing online fills it yet (profPages.js enchantGoldPct reads the profession book, which this
    // client does not hold online). Upgrade when the feed carries the book's enchanting track.
    pub discount: f64,
}

impl MakerSel {
    /// itemMakerWindow.js `_setTab`, `_select`, `_removeRow`: a new tab or piece clears the picks.
    /// The pickers and the rename box are the app panel's; it sends `Pick [kind, param, list]` and `Rename [text]`.
    pub fn press(&mut self, verb: &str, args: &[String]) {
        let n = |i: usize| args.get(i).and_then(|a| a.trim().parse::<usize>().ok());
        match verb {
            "Tab" => {
                self.tab = args.first().map(|t| t.trim().to_string()).unwrap_or_default();
                self.sel = None;
                self.clear();
            }
            "SelectItem" => {
                self.sel = n(0);
                self.clear();
            }
            "Deselect" => {
                self.sel = None;
                self.clear();
            }
            // itemMakerWindow.js `_add` (the chosen row, in the order picked) and `_openRename`'s onSubmit
            "Pick" => {
                let kind = args.first().map(|a| a.trim().to_string()).unwrap_or_default();
                let param = args.get(1).and_then(|a| a.trim().parse::<f64>().ok());
                if let (false, Some(p)) = (kind.is_empty(), param) {
                    self.picks.push((kind, p as i64, u8::from(args.get(2).map(|a| a.trim()) == Some("1"))));
                }
            }
            "Rename" => {
                if let Some(t) = args.first() {
                    self.name = t.chars().take(MAX_ITEM_NAME).collect();
                }
            }
            "Remove" => {
                let list = u8::from(args.first().map(|a| a.trim()) != Some("true"));
                let mine: Vec<usize> = (0..self.picks.len()).filter(|&i| self.picks[i].2 == list).collect();
                if let Some(&i) = n(1).and_then(|r| mine.get(r)) {
                    self.picks.remove(i);
                }
            }
            _ => {}
        }
    }

    fn clear(&mut self) {
        self.picks.clear();
        self.name.clear();
    }

    /// The tab's JS name (WeaponsAndArmor first, as the window opens).
    pub fn tab_name(&self) -> &str {
        if self.tab.is_empty() {
            "WeaponsAndArmor"
        } else {
            &self.tab
        }
    }

    /// The piece selected, off the record's pack through `itemMakerFilter`.
    pub fn piece<'a>(&self, record: &'a Value) -> Option<&'a Value> {
        pack_items(record).filter(|i| item_maker_filter(i, self.tab_name())).nth(self.sel?)
    }

    /// itemMakerWindow.js `_enchant` -> `_enchantAsked`: the `enchant` act (actKinds.js `{u, e, nm, d}`), or the
    /// maker's refusal words (enchanting.js enchantDecision's first rungs).
    /// craftAsk.js `enchant`: the piece by its realm uid, else a stacking kind by its key (`k`), with the new name
    /// (`nm`) and the share off (`d`) when there are. The gold and soul rungs are the realm's to refuse.
    pub fn enchant(&self, record: &Value) -> Result<Value, &'static str> {
        use dfo_magic::enchant as en;
        let Some(piece) = self.piece(record) else { return Err(en::ITEM_MUST_BE_SELECTED) };
        if s(piece, "rarity") == "aetheric" {
            return Err(en::AETHERIC_TAKES_NO_ENCHANTMENT);
        }
        if self.picks.is_empty() {
            return Err(en::NO_ENCHANTMENTS_PREPARED);
        }
        let e: Vec<Value> = self.picks.iter().map(|(k, p, l)| serde_json::json!([k, p, l])).collect();
        let mut a = serde_json::Map::new();
        let it = dfo_items::Item(piece.as_object().cloned().unwrap_or_default());
        match piece.get("uid").and_then(Value::as_str) {
            Some(u) if piece_uid_ok(u) => a.insert("u".into(), u.into()),
            _ if forge_gen().rules.piece_stacks(&it) => {
                a.insert("k".into(), dfo_items::piece::stack_key_of(&it).into())
            }
            _ => return Err(UNNAMED_PIECE),
        };
        a.insert("e".into(), e.into());
        let shown = piece.get("shortName").or(piece.get("name")).and_then(Value::as_str).unwrap_or_default();
        if !self.name.is_empty() && self.name != shown && !maker_keeps_name(piece) {
            a.insert("nm".into(), self.name.clone().into());
        }
        if self.discount > 0.0 {
            a.insert("d".into(), self.discount.into());
        }
        Ok(Value::Object(a))
    }
}

/// DFU's `MAX_ITEM_NAME`: the rename box's most characters.
pub const MAX_ITEM_NAME: usize = 31;

/// craftAsk.js `unnamedText`: a piece the realm does not hold yet.
pub const UNNAMED_PIECE: &str = "The realm does not hold one of those pieces yet. Try again in a moment.";

/// pieceBook.js `PIECE_UID_RE`: 16 lower-case hex digits.
fn piece_uid_ok(u: &str) -> bool {
    u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// itemMakerWindow.js `makerKeepsName`: a Gilded piece's name is its record's.
pub fn maker_keeps_name(piece: &Value) -> bool {
    s(piece, "rarity") == "gilded"
}

/// holdingsPages.js stableAct's answer online, the mod off: the pair's acts name the switch; the rest is "Not here.".
pub fn stable_said(verb: &str) -> String {
    match verb {
        "Summon" | "SendAway" | "SaveName" => {
            let at = dfo_ui_social::holdings::option_path("feat:mod-horse-cart-and-cargo");
            format!("Turn on Horse Cart and Cargo ({at}) to call your horse and wagon.")
        }
        _ => "Not here.".into(),
    }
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
    /// A Reforge act answered: kept for the window to be told (the feed words it over the save as it now stands).
    pub fn forge_heard(&mut self, ask: ForgeAsk, refused: Option<String>) {
        self.forge_n += 1;
        self.forge_told = Some((self.forge_n, ask, refused));
    }

    /// The service's answer to `ask`: kept when it is one the windows read. Whether it was.
    pub fn heard(&mut self, ask: &Ask, answer: &Value, now_ms: f64) -> bool {
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        if ask.route == "accountFirmament.respec" && self.firm_respec_heard(ok, answer) {
            return true;
        }
        let data = answer.get("data").unwrap_or(&Value::Null);
        match ask.route {
            "accountDecor.list" if ok => self.decor = Some(data.clone()),
            // decorTool.js's acts: the room (and its rooms) read again, a refusal said
            "accountDecor.remove"
            | "accountDecor.place"
            | "accountDecor.move"
            | "accountHomes.offerRoom"
            | "accountHomes.look"
            | "accountHomes.collectRent"
            | "accountHomes.withdrawRoom" => {
                if !ok {
                    let e = answer.get("error").and_then(Value::as_str).unwrap_or("server");
                    self.said.push(crate::account::account_refusal_text(e).into());
                }
                self.decor_again();
            }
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
            // accountFlow.js / festivalClient.js loadWardrobe: the account's wardrobe
            "readAccount" if ok => match data.get("wardrobe") {
                Some(w) if w.is_object() => self.wardrobe = Some(w.clone()),
                _ => return false,
            },
            // accountClient.js equipTitle/equipAura/equipIcon/equipArmory: the wardrobe after the write
            "equipTitle" | "equipAura" | "equipIcon" | "equipArmory" if ok && data.is_object() => {
                let w = self.wardrobe.get_or_insert_with(|| Value::Object(Default::default()));
                if let (Some(w), Some(d)) = (w.as_object_mut(), data.as_object()) {
                    w.extend(d.iter().map(|(k, v)| (k.clone(), v.clone())));
                }
                return false;
            }
            // realmLineagePut: the line written; the list is read again (realmLine.js `pull`)
            "realmLineagePut" => {
                if !ok {
                    self.said.push("The realm did not keep that change to your family. Try again.".into());
                }
                self.asks.extend(crate::account_routes::realm_lineages());
            }
            // legacyHost.js entomb: the retired elder's character is the realm's tombstone; back to the characters
            "realmDie" => {
                if ok {
                    self.heir_wait = true;
                    self.open_succession = true;
                } else {
                    self.said.push(
                        "The realm has not recorded this death yet. It will try again before anyone carries on.".into(),
                    );
                }
            }
            "accountFirmament.state" | "accountFirmament.set" | "accountFirmament.respec" if ok => {
                // realmGoldAct: the service says when the record moved (`data.realm.seq`)
                if let (Some(r), Some(seq)) = (self.realm.as_mut(), data.pointer("/realm/seq").and_then(Value::as_f64))
                {
                    r.2 = seq;
                }
                // firmamentBook.js: `set` and `respec` answer the tree as it stands now, as `state` does
                if data.get("tree").is_some() {
                    self.firmament = Some(Firmament::apply(self.firmament.as_ref(), data));
                    // the window's edits are what was sent: the record now stands for them
                    if ask.route != "accountFirmament.state" {
                        self.firm_pending = None;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// The realm join's answer (`data`): the record's id, lease and sequence (realmSaves.js `rejoin`).
    pub fn joined(&mut self, data: &Value) {
        let id = data.get("id").and_then(Value::as_str);
        let lease = data.get("lease").and_then(Value::as_str);
        let seq = data.get("seq").and_then(Value::as_f64);
        self.realm = match (id, lease, seq) {
            (Some(i), Some(l), Some(q)) => Some((i.into(), l.into(), q)),
            _ => None,
        };
    }

    /// Online, the room the player stands in (`online.room`): a building's room names its house, as worldModes.js's
    /// interior `stand` asks the decor of `homeTownOf(b)` and `b.buildingKey` (service_acts.rs `tavernSeat` reads the
    /// pair back from the room key). Any other room names none.
    pub fn stood(&mut self, room: Option<&str>) {
        let house = room.and_then(dfo_rulesd::systems::service_acts::tavern_seat).map(|(m, b)| (m.into(), b.into()));
        if house != self.house {
            self.house = house;
            // the decor window reads again for the new house
            self.shown = None;
        }
    }

    /// The Firmament window's tree as it stands (the pending edits, else the record's).
    pub fn firm_tree(&self) -> Option<dfo_powers::firmament::Tree> {
        self.firm_pending.clone().or_else(|| self.firmament.as_ref().map(|f| f.tree.clone()))
    }

    /// A Firmament window press (src/ui/firmamentWindow.js `allocate`, `refund`, the bar's Discard, Accept and Respec):
    /// Learn and Remove change the pending tree here; Accept sends it (firmamentBook.js `commit`/`send`, under a fresh
    /// `mintFirmRid` id), Respec asks the service (`respec`). `None` for a press that is not the Firmament's.
    pub fn press(&mut self, ask: &dfo_intent::UiAsk) -> Option<super::UiRoute> {
        use super::UiRoute;
        use dfo_powers::firmament::tree::{firm_node, Kind};
        use dfo_powers::firmament::{law, Tree};
        match (ask.screen.as_str(), ask.verb.as_str()) {
            ("sky", "Commit") => {
                self.sworn_stars = Some(sky_ids(&ask.args));
                return Some(UiRoute::Window);
            }
            // lootScry.js scryPlace is the host's own (actKinds.js names no scry act); the feed scries
            ("reforge", "Press") if ask.args.iter().any(|a| a.trim() == "page: Scry") => {
                let at = ask.args.iter().find_map(|a| a.trim().strip_prefix("at: Row("));
                self.scry_asked = at.and_then(|r| r.trim_end_matches(')').parse().ok());
                return Some(UiRoute::Window);
            }
            // world.js openLegacySuccession's choose(key) -> succeed, and End -> endLine, while the mantle's waits
            ("succession", v @ ("Choose" | "End")) if self.heir_wait => {
                self.heir_asked = Some((v == "Choose").then(|| ask.args.first().cloned().unwrap_or_default()));
                return Some(UiRoute::Window);
            }
            // familyPages.js's presses: legacyHost.js switchTo, passMantle, moveFamilySeat, markHome
            ("family", v) => {
                let n = ask.args.first().and_then(|a| a.trim().parse::<i64>().ok());
                self.family_asked = match (v, n) {
                    ("PlayAs", Some(id)) => Some(FamilyAsk::Play(id)),
                    ("PassMantle", _) => Some(FamilyAsk::Mantle),
                    ("MoveSeat", _) => Some(FamilyAsk::Seat),
                    ("MakeHome", Some(i)) => Some(FamilyAsk::Home(i.max(0) as usize)),
                    _ => return None,
                };
                return Some(UiRoute::Window);
            }
            // worldModes.js menu KeyT -> homeTransferWindow.js openHomeTransfer: the name box opens first; nothing
            // is asked of the service until a name is typed
            ("homes", "transfer") => {
                let n = |i: usize| ask.args.get(i).and_then(|a| a.trim().parse::<i64>().ok());
                self.transfer_asked = n(0).zip(n(1));
                return Some(UiRoute::Window);
            }
            // itemMakerWindow.js's own presses: the tab, the piece, a row off. Enchant is the driver's realm act.
            ("itemmaker", v @ ("Tab" | "SelectItem" | "Deselect" | "Remove" | "Picker" | "Rename")) => {
                self.maker.press(v, &ask.args);
                return Some(UiRoute::Window);
            }
            ("decor", "Start" | "Act" | "Bar" | "Slot") => {
                self.decor_press(ask);
                return Some(UiRoute::Window);
            }
            // holdingsPages.js stableAct: run by the app on the save (inbound_acct_stable.rs stable_act)
            ("stable", "Summon" | "SendAway" | "SaveName" | "HorseCare" | "WagonCare") => {
                self.stable_asked.push(ask.clone());
                return Some(UiRoute::Window);
            }
            ("captain", "setTree") => {
                self.captain_tree = Some(sky_ids(&ask.args));
                return Some(UiRoute::Window);
            }
            ("firmament", _) => {}
            _ => return None,
        }
        let f = self.firmament.as_ref()?;
        let (stars, craft) = (f.stars, f.craft);
        let mut t = self.firm_tree().unwrap_or_default();
        let key = ask.args.first().map(String::as_str).unwrap_or("");
        let kind = firm_node(key).map(|n| n.kind);
        match ask.verb.as_str() {
            "Learn" => {
                if t.start.is_none() {
                    // a birthsign first
                    if kind != Some(Kind::Start) {
                        return Some(UiRoute::Window);
                    }
                    t = Tree { start: Some(key.into()), keys: Vec::new() };
                } else {
                    // refusalOf: a way open, and the purse fits it (law `fits`)
                    let path = law::path_to(&t, key);
                    let mut keys = t.keys.clone();
                    keys.extend(path.iter().cloned());
                    if path.is_empty() || !law::fits(&keys, stars, craft) {
                        return Some(UiRoute::Window);
                    }
                    t.keys = keys;
                }
            }
            "Remove" => {
                if kind == Some(Kind::Start) {
                    if t.start.as_deref() == Some(key) {
                        t = Tree::default();
                    }
                } else {
                    let takes = law::refund_takes(&t, key);
                    t.keys.retain(|k| !takes.contains(k));
                }
            }
            "Discard" => {
                self.firm_pending = None;
                return Some(UiRoute::Window);
            }
            // openShare: the build code is on the side panel (CLIENT-DECIDES)
            "Share" => return Some(UiRoute::Window),
            // firmamentWindow.js loadBuild: treeOfCode, then treeFault over this character's purses; the tree becomes
            // the window's changes. A refused code is Refused (the box's words are not said here).
            "Load" => {
                let (ok, words) = match law::tree_of_code(key) {
                    Err(e) => (false, build_refusal(e).to_string()),
                    Ok(tree) => {
                        let v = serde_json::json!({ "start": tree.start, "keys": tree.keys });
                        match law::tree_fault(&v, stars, craft) {
                            Some("firm-points") => (false, points_line(&tree.keys, stars, craft)),
                            Some(fault) => (false, build_refusal(fault).to_string()),
                            None => {
                                // changes(): only the committed sky's stars left out cost silver (refundSilver)
                                let d = law::tree_diff(&f.tree, &tree);
                                let removed = if f.tree.start.is_some() { d.removed.len() as f64 } else { 0.0 };
                                let silver = law::refund_silver(removed, Some(f.renown));
                                self.firm_pending = Some(tree);
                                let words = if d.added.is_empty() && removed == 0.0 {
                                    "You already have that build.".to_string()
                                } else if silver > 0.0 {
                                    format!("{BUILD_LOADED} Removing the stars it leaves out costs {silver} silver.")
                                } else {
                                    BUILD_LOADED.to_string()
                                };
                                (true, words)
                            }
                        }
                    }
                };
                self.firm_said = Some((words, ok));
                return Some(if ok { UiRoute::Window } else { UiRoute::Refused });
            }
            "Accept" | "Respec" => {
                let ch = self.character.clone().map_or(Value::Null, Value::String);
                let mut b = [0u8; 15];
                // CLIENT-DECIDES: the id's bytes from the OS (the JS's crypto.getRandomValues)
                let _ = getrandom::fill(&mut b);
                let rid = Value::String(dfo_powers::firmament::book::mint_firm_rid(&b));
                let a = if ask.verb == "Accept" {
                    crate::account_routes::account_firmament_set(&ch, &Value::String(law::pack_tree(&t)), &rid)
                } else {
                    // firmamentBook.js `respec` through realmSaves.js `realmGoldAct`: the realm record's
                    // { id, lease, seq } as joined. No realm: 'realm-needed', asked of no one.
                    // REALM_ACT_TRIES: a transient word is asked again (firm_heard_refusal, firm_tick).
                    if self.firm_respec.is_some() {
                        return Some(UiRoute::Refused);
                    }
                    let Some(at) = self.realm.as_ref() else { return Some(UiRoute::Refused) };
                    let seq = at.2;
                    let at = serde_json::json!({ "id": at.0, "lease": at.1, "seq": at.2 });
                    let region = self.firm_region.map_or(Value::Null, Value::from);
                    let a = crate::account_routes::account_firmament_respec(&ch, &rid, &at, &region);
                    if let Ok(a) = &a {
                        self.firm_respec = Some((a.clone(), 1, 0.0, seq));
                    }
                    a
                };
                return Some(a.map_or(UiRoute::Refused, |a| {
                    self.asks.push(a);
                    UiRoute::Window
                }));
            }
            _ => return None,
        }
        self.firm_pending = (Some(&t) != self.firmament.as_ref().map(|f| &f.tree)).then_some(t);
        Some(UiRoute::Window)
    }

    /// The window shown now (its `PanelId` name), and the character played. A window opened sends the reads its JS
    /// sends on opening, once per opening (the answers land through [`AcctBook::heard`]).
    pub fn shown(&mut self, panel: Option<&str>, character: Option<&str>) {
        if self.shown.as_deref() == panel {
            return;
        }
        // the Item Maker opens empty (itemMakerWindow.js's constructor)
        self.maker = MakerSel::default();
        self.shown = panel.map(str::to_string);
        // a window opened fresh says no answer of an earlier one
        if matches!(panel, Some("reforge" | "lift")) {
            self.forge_told = None;
        }
        if panel == Some("firmament") {
            self.firm_said = None;
        }
        self.character = character.map(str::to_string);
        use crate::account_routes as r;
        let null = Value::Null;
        let ch = character.map_or(Value::Null, |c| Value::String(c.into()));
        let asks: Vec<Result<Ask, _>> = match panel {
            // decorPanel.js: the room's view and, for an owner, its rooms (decorHost's `load`)
            // asked once the house is known (`house`: the home door's row offline, the stood room online, `stood`)
            Some("decor") => match &self.house {
                Some((m, b)) => vec![r::account_decor_list(m, b, &null, &null), r::account_homes_rooms(m, b, &ch)],
                None => vec![],
            },
            // familyPages.js setFamilyProvider: the provider reads the lines realmLine.js `pull` keeps
            Some("family") => vec![r::realm_lineages()],
            // witchesHost.js wyrd deps `load`: refreshFestival (accountFestival.mine)
            Some("wyrd") => vec![r::account_festival_mine(), r::read_account()],
            // collectionsPage.js: the account's wardrobe (accountFlow.js readAccount)
            Some("collections") => vec![r::read_account()],
            // firmamentBook.js `read`: the character's tree and purses
            Some("firmament" | "sky" | "growth") if character.is_some() => vec![r::account_firmament_state(&ch)],
            _ => vec![],
        };
        self.asks.extend(asks.into_iter().flatten());
    }

    /// decorPanel.js's presses as decorTool.js answers them online: a placed piece taken down (decorRemove), a room's
    /// offer withdrawn (homeRent withdrawRoom) and its rent collected (collectRent), asked of the service.
    /// The placement tool's presses go to `decor_tool` for the app (panels/decor_tool_acct.rs).
    fn decor_press(&mut self, ask: &dfo_intent::UiAsk) {
        use crate::account_routes as r;
        let word = |k: &str| ask.args.iter().find_map(|a| a.trim().strip_prefix(k)).map(str::trim).unwrap_or("");
        let (mode, act) = (word("mode:"), word("act:"));
        let row: Option<usize> = word("row:").parse().ok();
        let Some((m, b)) = self.house.clone() else { return };
        let ch = self.character.clone().map_or(Value::Null, Value::String);
        let a = match (ask.verb.as_str(), mode, act) {
            ("Act", "Room", "Remove") => {
                let list = self.decor.as_ref().and_then(|d| d.get("pieces")).and_then(Value::as_array);
                let Some(id) = list.and_then(|l| l.get(row?)).and_then(|p| p.get("id")).cloned() else { return };
                r::account_decor_remove(&serde_json::json!({ "mapId": m, "buildingKey": b, "character": ch, "id": id }))
            }
            ("Act", "Rent", "Collect") => {
                r::account_homes_collect_rent(&serde_json::json!({ "mapId": m, "buildingKey": b, "character": ch }))
            }
            ("Act", "Rent", "Withdraw") => {
                let rooms = self.rooms.as_ref().and_then(|d| d.get("rooms")).and_then(Value::as_array);
                let Some(room) = rooms.and_then(|l| l.get(row?)).and_then(|p| p.get("id")).cloned() else { return };
                let body = serde_json::json!({ "mapId": m, "buildingKey": b, "character": ch, "room": room });
                r::account_homes_withdraw_room(&body)
            }
            _ => {
                self.decor_tool.push(ask.clone());
                return;
            }
        };
        if let Ok(a) = a {
            self.asks.push(a);
        }
    }

    /// The decor window's reads again (decorHost's `load`), once an act is answered.
    fn decor_again(&mut self) {
        use crate::account_routes as r;
        let Some((m, b)) = self.house.clone() else { return };
        let ch = self.character.clone().map_or(Value::Null, Value::String);
        self.asks.extend(
            [r::account_decor_list(&m, &b, &Value::Null, &Value::Null), r::account_homes_rooms(&m, &b, &ch)]
                .into_iter()
                .flatten(),
        );
    }

    /// The character played, as the last [`AcctBook::shown`] named it.
    pub fn character(&self) -> Option<&str> {
        self.character.as_deref()
    }

    /// An act the app's placement tool asks of the service; the decor window's reads follow its answer.
    pub fn decor_ask(&mut self, a: Ask) {
        self.asks.push(a);
    }

    /// The window shown now, as the last [`AcctBook::shown`] named it. // pkg-panels-open
    pub fn shown_panel(&self) -> Option<&str> {
        self.shown.as_deref() // pkg-panels-open
    }

    /// The reads owed the service now, oldest first.
    /// legacyHost.js `store()` online: the line written past its rev (realmSaves.js realmLineagePut, `base` the rev).
    pub fn lineage_put(&mut self, id: &Value, record: &Value, base: &Value) {
        self.asks.extend(crate::account_routes::realm_lineage_put(id, record, base));
    }

    /// legacyHost.js `entomb()` (realmSaves.js `die`): the played character's tombstone under the joined lease.
    /// Whether it was asked (no realm joined, none).
    pub fn ask_die(&mut self, why: &str) -> bool {
        let Some((id, lease, _)) = self.realm.clone() else { return false };
        let a = crate::account_routes::realm_die(&id.into(), &lease.into(), &why.into(), &serde_json::json!({}));
        a.map(|a| self.asks.push(a)).is_ok()
    }

    /// realmSaves.js realmGoldAct over a respec's answer. A transient word (REALM_ACT_TRANSIENT) is asked again after
    /// REALM_ACT_RETRY_MS times the try, up to REALM_ACT_TRIES. A `seq` one on, after a try lost, is this act landed:
    /// the tree is read again. Whether the answer was taken here.
    fn firm_respec_heard(&mut self, ok: bool, answer: &Value) -> bool {
        const TRIES: u32 = 4;
        const RETRY_MS: f64 = 1_000.0;
        const TRANSIENT: [&str; 3] = ["offline", "server", "rate"];
        let Some((a, tries, _, seq)) = self.firm_respec.take() else { return false };
        if ok {
            return false;
        }
        let error = answer.get("error").and_then(Value::as_str).unwrap_or("offline");
        if error == "seq" && tries > 1 && answer.get("seq").and_then(Value::as_f64) == Some(seq + 1.0) {
            if let Some(r) = self.realm.as_mut() {
                r.2 = seq + 1.0;
            }
            let ch = self.character.clone().map_or(Value::Null, Value::String);
            self.asks.extend(crate::account_routes::account_firmament_state(&ch));
            return true;
        }
        if TRANSIENT.contains(&error) && tries < TRIES {
            // the wait is anchored on the feed's clock at its next tick (a negative due: the wait still to start)
            self.firm_respec = Some((a, tries + 1, -RETRY_MS * f64::from(tries), seq));
            return true;
        }
        false
    }

    /// A respec's next try, once its wait is over (the feed calls this each frame with the wall clock).
    pub fn firm_tick(&mut self, now_ms: f64) {
        if let Some((a, _, due, _)) = self.firm_respec.as_mut() {
            if *due < 0.0 {
                *due = now_ms - *due;
            } else if *due > 0.0 && now_ms >= *due {
                *due = 0.0;
                self.asks.push(a.clone());
            }
        }
    }

    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }
}

pub use dfo_rulesd::systems::questlines::line_rows::LineRow;

/// qlLineRunner.js `rows()` over the save's quest envelope (`quest.questlines.lines`, the runner's snapshot), read as
/// the layer's `restore` reads it (dfo-quest layer.rs restore_lines), through dfo-rulesd line_rows::rows.
/// Each step's quest is read off the save's machine (runningStep).
/// The claims' refusals are read off `pending`, the quest host's layer's claims not yet answered (qlLineRunner.js rows).
// shortcut: the needs (Renown, the Starfall, the rule switches) read as not holding.
// Upgrade when the quest bridge's questLog reaches the client.
pub fn ql_line_rows(record: &Value, pending: &[dfo_quest::questlines::layer::Claim]) -> Vec<LineRow> {
    use dfo_quest::questlines::layer::LineRecord;
    use dfo_quest::questlines::lines::{line_by_id, LineProbe, Need};
    struct Probe<'a>(i64, &'a std::collections::BTreeMap<String, LineRecord>);
    impl LineProbe for Probe<'_> {
        fn level(&self) -> i64 {
            self.0
        }
        fn line_done(&self, id: &str) -> bool {
            self.1.get(id).is_some_and(|r| r.done)
        }
        fn online(&self) -> bool {
            true
        }
        fn registered(&self) -> bool {
            true
        }
        fn need(&self, _: Need) -> bool {
            false
        }
    }
    let mut lines = std::collections::BTreeMap::new();
    for (id, r) in record.pointer("/quest/questlines/lines").and_then(Value::as_object).into_iter().flatten() {
        let (Some(l), true) = (line_by_id(id), r.is_object()) else { continue };
        let b = |k: &str| {
            r.get(k).is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.0))
        };
        let step = safe_int(r.get("step")).unwrap_or(0).clamp(0, l.steps.len() as i64) as usize;
        let num = |k: &str| r.get(k).and_then(Value::as_f64).filter(|f| f.is_finite()).unwrap_or(0.0);
        let map = |k: &str| r.get(k).and_then(Value::as_object);
        lines.insert(
            id.clone(),
            LineRecord {
                step,
                done: b("done") || step >= l.steps.len(),
                wait: num("wait"),
                begun: num("begun"),
                lettered: num("lettered"),
                stalled: b("stalled"),
                retry: b("retry"),
                aside: b("aside"),
                taken: true,
                outcomes: map("outcomes")
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                    .unwrap_or_default(),
                claims: map("claims")
                    .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect())
                    .unwrap_or_default(),
            },
        );
    }
    let level = record.get("level").and_then(Value::as_f64).unwrap_or(1.0).max(1.0) as i64;
    let probe = Probe(level, &lines);
    // qlLineRunner.js runningStep over the save's machine: the step's quest running (not ended), or scheduled, and
    // whether it is set aside (`shelvedAt`)
    let m = record.pointer("/quest/machine");
    let list = |k: &str| m.and_then(|m| m.get(k)).and_then(Value::as_array).cloned().unwrap_or_default();
    let (quests, waiting) = (list("quests"), list("toInvoke"));
    let step_quest = |name: &str| {
        let named = |q: &&Value| q.get("questName").and_then(Value::as_str) == Some(name);
        let live = |q: &&Value| !truthy(q.get("questComplete")) && !truthy(q.get("questTombstoned"));
        let q = quests.iter().filter(named).find(live).or_else(|| waiting.iter().find(named))?;
        Some(q.get("shelvedAt").is_some_and(|v| !v.is_null()))
    };
    dfo_rulesd::systems::questlines::line_rows::rows(
        &lines,
        &probe,
        &step_quest,
        &dfo_rulesd::systems::questlines::line_rows::refused_in(pending),
    )
}

fn truthy(v: Option<&Value>) -> bool {
    v.is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.0))
}

/// A questLog row's `ql` (qlLayer.js `rowOf`), read off the save's machine.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QlQuestRow {
    pub title: String,
    pub tier: i64,
    /// Each objective shown: its words, state ("done", "failed", "open"), optional, and its `any`.
    pub objectives: Vec<(String, String, bool, Option<String>)>,
    pub choices: Vec<(String, String)>,
    pub outcome: Option<(String, bool)>,
    /// qlLayer.js gearOf: the quest can still pay a choice of gear.
    pub gear: bool,
}

/// qlLayer.js `rowOf` for each stamped quest the save's machine holds (`quest.machine.quests`, restored bare as
/// restoreSaveData does): readObjectives, the choices taken, the outcome latched.
// Each line is expanded through the quest's macros as questLens.js quietText does (a line that will not expand reads
// as written).
pub fn ql_quest_rows(record: &Value) -> Vec<QlQuestRow> {
    use dfo_quest::questlines::{law, sheets::sheet_for};
    struct Still;
    impl dfo_quest::Dice for Still {
        fn draw(&mut self, _: &str) -> f64 {
            0.0
        }
    }
    let m = record.pointer("/quest/machine");
    let mut globals = dfo_quest::quest::Globals::default();
    for g in m.and_then(|m| m.get("globalVars")).and_then(Value::as_array).into_iter().flatten() {
        if let (Some(id), Some(v)) = (g.get(0).and_then(Value::as_i64), g.get(1).and_then(Value::as_bool)) {
            globals.insert(id as i32, v);
        }
    }
    let quests = m.and_then(|m| m.get("quests")).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut world = dfo_quest::Headless;
    let mut out = Vec::new();
    for data in quests.iter().filter(|q| !truthy(q.get("questTombstoned"))) {
        let Some(sheet) = data.get("questName").and_then(Value::as_str).and_then(sheet_for) else { continue };
        let Ok(mut q) = dfo_quest::quest::Quest::from_save(data, Box::new(Still), &mut world) else { continue };
        let Some(st) = q.ql.as_ref() else { continue };
        let probe = law::Probe { world: &world, globals: &globals, ending: law::is_ending(&q) };
        let objectives: Vec<_> = law::read_objectives(&q, sheet, &probe)
            .into_iter()
            .filter(|o| o.state != "hidden")
            .map(|o| (o.text, o.state.to_string(), o.optional, o.any.as_str().map(str::to_string)))
            .collect();
        let choices: Vec<(String, String)> = sheet
            .branches
            .iter()
            .filter_map(|b| {
                let c = st.choices.get(&b.id)?;
                Some((
                    b.text.clone(),
                    b.choices.iter().find(|x| &x.id == c).map(|x| x.text.clone()).unwrap_or_default(),
                ))
            })
            .collect();
        let outcome = law::outcome_of(&q, sheet).map(|o| (o.text.clone(), o.failure));
        let tier = st.tier;
        let gear = dfo_quest::questlines::layer::Layer::gear_of(&q);
        let mut quiet = |t: String| quiet_text(&mut q, &t, &mut world);
        let objectives = objectives.into_iter().map(|(t, a, b, c)| (quiet(t), a, b, c)).collect();
        let choices = choices.into_iter().map(|(a, b)| (quiet(a), quiet(b))).collect();
        let outcome = outcome.map(|(t, f)| (quiet(t), f));
        let title = q.display_name.clone().unwrap_or_else(|| q.name.clone());
        out.push(QlQuestRow { title, tier, objectives, choices, outcome, gear });
    }
    out
}

/// questLens.js `quietText`: one line through expandQuestMessage, its spaces folded; as written when it will not expand.
fn quiet_text(q: &mut dfo_quest::Quest, raw: &str, w: &mut dyn dfo_quest::World) -> String {
    let mut tokens = vec![dfo_quest::Token { formatting: dfo_quest::Formatting::Text, text: raw.to_string() }];
    match dfo_quest::macros::expand_quest_message(q, &mut tokens, false, w) {
        Ok(()) => tokens[0].text.split_whitespace().collect::<Vec<_>>().join(" "),
        Err(_) => raw.to_string(),
    }
}

/// A sky's Commit arguments: the ids, or one `["a", "b"]` list as the window's request prints it.
fn sky_ids(args: &[String]) -> Vec<String> {
    match args {
        [one] if one.starts_with('[') => serde_json::from_str(one).unwrap_or_default(),
        _ => args.to_vec(),
    }
}

/// One piece a Reforge page lists (src/ui/reforgeWindow.js `mountReforgeWindow`'s rows), as reforge.js's law reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ForgeRow {
    /// The piece's id (`it.uid`), which a realm act names (craftAsk.js `pressed`).
    pub uid: String,
    /// `nameOf(it)` (itemLongName) and `tierLabel(it)`.
    pub name: String,
    pub tier: String,
    /// The page's price: the Reforge's (`reforgePrice`), the Imbue's (`imbuePrice`), as shards and gold.
    pub price: Option<(f64, f64)>,
    /// The Salvage's shards (`salvageShards`).
    pub shards: f64,
    /// The row's own press's refusal word (`salvageRefusal`, `imbueRefusal`), `None` when it may be pressed.
    pub why: Option<&'static str>,
    /// The Imbue's target tier (`imbueTarget`).
    pub to: Option<&'static str>,
    /// The Reforge's card: identified, and each line (`affixLine`) with its Reforge's and Hone's refusal where the line
    /// takes one (`Some(None)`: it may be pressed).
    pub identified: bool,
    pub lines: Vec<(String, Press, Press)>,
    /// `honePrice(it)`.
    pub hone: Option<(f64, f64)>,
    /// The line under the name beside the tier: the Lift's `curseLine(it)`, the Sockets' `socketLine(it)`.
    pub note: String,
    /// renderSockets' card (GEM1): each set gem (`socketsOf`) with its line, Extract's price and refusal and Unset's
    /// refusal; the empty sockets; the pack's gems offered (`gemsHeld`) with `setGemRefusal`.
    pub gems: Vec<GemSet>,
    pub empty: usize,
    pub choices: Vec<(String, Option<&'static str>)>,
    /// Each choice's gem id (`gemsHeld`), as `gemSet`'s `g` names it.
    pub choice_ids: Vec<String>,
}

/// A set gem on renderSockets' card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GemSet {
    /// The socket's index (`at`), the gem's name (`GEM_NAMES`) and `${name}: ${affixLabel(gemLine(it, gem))}`.
    pub at: usize,
    pub gem: String,
    pub id: String,
    pub line: String,
    pub extract: f64,
    pub extract_why: Option<&'static str>,
    pub unset_why: Option<&'static str>,
}

/// renderCodex's row (lootCodex.js `codexRows`, `codexGilded`): withheld until found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CodexRow {
    pub id: String,
    pub kind: &'static str,
    pub name: Option<String>,
    pub group: String,
    pub day: Option<f64>,
    pub hint: String,
    /// The found record's lines (`affixLine`), `powerLine` and lore.
    pub lines: Vec<String>,
    /// An unfound Legendary's scrying family (`foundAmong(id)` in SCRY_FAMILIES), for SCRY_FOR_KIN.
    pub kin: Option<String>,
}

/// renderImprint's row: a Rare, its `imprintLine`, and its choices (`imprintChoices`) with `imprintRefusal`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImprintRow {
    pub uid: String,
    /// Each choice's Legendary id (`imprint`'s `x`).
    pub choice_ids: Vec<String>,
    pub name: String,
    pub tier: String,
    pub now: String,
    pub choices: Vec<(String, Option<&'static str>)>,
}

/// renderScry's row: `SCRY_FAMILY_WORDS[f]`, `familyPlaces(f)` and `scryRefusal`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScryRow {
    pub family: &'static str,
    pub words: String,
    pub places: String,
    pub why: Option<&'static str>,
}

/// A line's press: `None` none on the line, `Some(None)` it may be pressed, `Some(Some(why))` refused.
pub type Press = Option<Option<&'static str>>;

/// The Reforge pages' model (reforgeWindow.js `render`'s rows) over the record's pack and purse.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReforgeModel {
    /// `shardsHeld(items)` and `totalGoldAmount(player)`.
    pub shards: f64,
    pub gold: f64,
    pub reforge: Vec<ForgeRow>,
    pub salvage: Vec<ForgeRow>,
    pub imbue: Vec<ForgeRow>,
    /// renderLift: `cursedKnown(items)`, each with `liftPrice` (as gold) and `liftRefusal`.
    pub lift: Vec<ForgeRow>,
    /// renderSockets' list: the pieces with a socket line (`socketLine`).
    pub sockets: Vec<ForgeRow>,
    /// renderCodex's Legendary rows and its count (found, of).
    pub codex: Vec<CodexRow>,
    pub imprint: Vec<ImprintRow>,
    pub scry: Vec<ScryRow>,
    /// LOOT18 `everyMagic(rows)`: the Magic pieces Salvage may break now and their shards, two at the least.
    pub every_magic: Option<(usize, f64)>,
    /// Those Magic pieces' ids, for the salvage act.
    pub magic_uids: Vec<String>,
}

const BUILD_LOADED: &str = "Build loaded. Press Accept to keep it.";

/// firmamentWindow.js `BUILD_REFUSALS[why]`, else 'You can't learn that build.'.
fn build_refusal(why: &str) -> &'static str {
    match why {
        "build-code" | "firm-key" => "Not a valid build code.",
        "build-sky" => "That code is from a different version of the Firmament. Ask for a new code.",
        "build-start" | "firm-start" => "That build has no valid birthsign.",
        "firm-path" => "That build has a star that isn't connected to its birthsign.",
        _ => "You can't learn that build.",
    }
}

/// loadBuild's points line ('firm-points'): what the build needs against the purses.
fn points_line(keys: &[String], stars: f64, craft: f64) -> String {
    let c = dfo_powers::firmament::law::firm_cost_of(keys);
    let need = c.combat.max(c.combat + c.life - craft);
    let n = |v: f64, one: &str| format!("{v} {one}{}", if v == 1.0 { "" } else { "s" });
    let have = format!("You have {} and {}.", n(stars, "Star"), n(craft, "Craft point"));
    if c.life > 0.0 {
        format!("That build needs {} and up to {}. {have}", n(need, "Star"), n(c.life, "Craft point"))
    } else {
        format!("That build needs {}. {have}", n(need, "Star"))
    }
}

/// A Family window press (familyPages.js): Play as a person, Pass the mantle, move the seat, make a house the home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyAsk {
    Play(i64),
    Mantle,
    Seat,
    Home(usize),
}

/// A Reforge press sent as a realm act: its kind and act (`reforge_act`) and the model it was pressed over, so the
/// answer can be worded with the piece's name and what it took (craftPresses' `after`).
#[derive(Debug, Clone, PartialEq)]
pub struct ForgeAsk {
    pub kind: &'static str,
    pub act: Value,
    pub before: ReforgeModel,
}

/// `SERVICE_PIECES_MOST` (src/net/realm/actKinds.js): the most pieces one salvage act names.
const SERVICE_PIECES_MOST: usize = 16;

/// The Reforge's realm acts, each a gold act (actKinds.js `craft` is `money`): doAct gives each its own id `i`.
pub const CRAFT_GOLD_KINDS: [&str; 9] =
    ["reforge", "hone", "imbue", "curseLift", "salvage", "gemSet", "gemUnset", "gemExtract", "imprint"];

fn forge_gen() -> &'static dfo_loot::generate::Gen {
    static GEN: std::sync::OnceLock<dfo_loot::generate::Gen> = std::sync::OnceLock::new();
    GEN.get_or_init(|| dfo_loot::generate::Gen::new(dfo_items::ItemRules::new(dfo_items::Rri::default())))
}

/// reforgeWindow.js `mountReforgeWindow`'s offers over the record: the Reforge's rows (`reforgePrice` and
/// `reforgeableLines`) and the picked piece's card, the Salvage's (salvageable first, then the classic pieces that say
/// why) with SALVAGE EVERY MAGIC, and the Imbue's (`imbueTarget`). The law is dfo-rulesd's reforge.rs.
// shortcut: the realm's locked templates (Binds `realm_locked`) are read as none and the potion book as the default;
pub fn reforge_model(record: &Value) -> ReforgeModel {
    reforge_model_at(record, None)
}

/// [`reforge_model`] with the scryers' region (world.js `scryWhere`: the region's map rows, lootScry.js `scryRows`,
/// and the player's map pixel), so Scry names the nearest hidden place.
pub fn reforge_model_at(record: &Value, scry_at: Option<(&[dfo_loot::scry::ScryRow], (f64, f64))>) -> ReforgeModel {
    use dfo_rulesd::systems::reforge::{hone_price, reforge_price, salvage_shards, Forge, Payer};
    let gen = forge_gen();
    let rules = &gen.rules;
    let ladder = dfo_loot::rarity::Ladder::new(rules);
    let potions = Default::default();
    let mint = |n: f64| dfo_loot::spoils::gate::welkynd_shards(dfo_loot::spoils::Mint { gen, ladder: &ladder }, n);
    let forge = Forge {
        gen,
        potions: &potions,
        ladder: &ladder,
        binds: dfo_rulesc::systems::item::marks::Binds { book: &rules.book, realm_locked: &[] },
        shards: &mint,
    };
    let items: Vec<dfo_items::Item> = pack_items(record).filter_map(dfo_items::Item::from_value).collect();
    let payer = Payer {
        items: items.clone(),
        gold_pieces: record.get("goldPieces").and_then(Value::as_f64).unwrap_or(0.0),
        ..Payer::default()
    };
    let pair = |p: dfo_rulesd::systems::reforge::Price| (p.shards, p.gold);
    let row = |it: &dfo_items::Item| ForgeRow {
        uid: uid_of(it),
        name: rules.item_long_name(it, Default::default()),
        tier: ladder.tier_label(it),
        identified: dfo_items::inventory::item_is_identified(it),
        ..ForgeRow::default()
    };
    let reforge = items
        .iter()
        .filter(|it| reforge_price(it).is_some() && !ladder.reforgeable_lines(it).is_empty())
        .map(|it| {
            let may = ladder.reforgeable_lines(it);
            let hone = ladder.honeable_lines(it);
            let hp = hone_price(it);
            let n = it.get("affixes").and_then(Value::as_array).map_or(0, Vec::len);
            ForgeRow {
                price: reforge_price(it).map(pair),
                hone: hp.map(pair),
                lines: (0..n)
                    .map(|i| {
                        (
                            ladder.affix_line(it, i),
                            may.contains(&i).then(|| forge.reforge_refusal(it, i as f64, &payer)),
                            (hp.is_some() && hone.contains(&i)).then(|| forge.hone_refusal(it, i as f64, &payer)),
                        )
                    })
                    .collect(),
                ..row(it)
            }
        })
        .collect();
    let refusal = |it: &dfo_items::Item| forge.salvage_refusal(Some(it));
    let salvage: Vec<ForgeRow> = items
        .iter()
        .filter(|it| {
            salvage_shards(Some(it)) > 0.0
                && !matches!(refusal(it), Some("aetheric" | "gilded" | "artifact" | "quest" | "off"))
        })
        .chain(items.iter().filter(|it| refusal(it) == Some("classic")))
        .map(|it| ForgeRow { shards: salvage_shards(Some(it)), why: refusal(it), ..row(it) })
        .collect();
    let magics: Vec<&dfo_items::Item> = items
        .iter()
        .filter(|it| {
            salvage_shards(Some(it)) > 0.0
                && !matches!(refusal(it), Some("aetheric" | "gilded" | "artifact" | "quest" | "off"))
        })
        .filter(|it| it.get("rarity").and_then(Value::as_str) == Some("magic") && refusal(it).is_none())
        .collect();
    let imbue = items
        .iter()
        .filter_map(|it| {
            let to = forge.imbue_target(it)?;
            Some(ForgeRow {
                to: Some(to),
                price: forge.imbue_price(it).map(pair),
                why: forge.imbue_refusal(it, &payer),
                ..row(it)
            })
        })
        .collect();
    let gold = total_gold(record);
    let lift = dfo_loot::curse::cursed_known(&items)
        .into_iter()
        .map(|i| {
            let it = &items[i];
            ForgeRow {
                price: dfo_loot::curse::lift_price(&ladder, it).map(|g| (0.0, g)),
                why: dfo_loot::curse::lift_refusal(&ladder, it, gold),
                note: ladder.curse_line(it),
                ..row(it)
            }
        })
        .collect();
    let sockets = items
        .iter()
        .filter_map(|it| {
            Some(ForgeRow { note: dfo_loot::rarity::show::socket_line(it)?, ..socket_card(&forge, &payer, it) })
        })
        .collect();
    let codex_rec = record.pointer("/modData/LootCodex").cloned().unwrap_or(Value::Null);
    let found = |id: &str| dfo_loot::imprint::codex_found_in(&ladder, &codex_rec, id);
    let codex = codex_list(&ladder, &codex_rec);
    let shards = shards_held(&items);
    let imprint = items
        .iter()
        .filter(|it| it.get("rarity").and_then(Value::as_str) == Some("rare"))
        .map(|it| {
            let r = row(it);
            let now = ladder.imprint_line(it);
            let recs =
                if now.is_empty() { dfo_loot::imprint::imprint_choices_of(&ladder, it, &found) } else { Vec::new() };
            let choice_ids = recs.iter().map(|rec| rec.id.clone()).collect();
            let choices = if now.is_empty() {
                recs.into_iter()
                    .map(|rec| {
                        let p = ladder.power_of(&rec.id);
                        let pn = p.as_ref().and_then(|p| p.get("name")).and_then(Value::as_str).unwrap_or("");
                        let brief = p.as_ref().and_then(|p| p.get("brief")).and_then(Value::as_str).unwrap_or("");
                        let brief = if brief.is_empty() { String::new() } else { format!(" - {brief}") };
                        let why = dfo_loot::imprint::imprint_refusal_of(&ladder, it, &rec.id, shards, gold, &found);
                        (format!("{pn} (of {}){brief}", rec.name), why)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            ImprintRow { uid: r.uid, choice_ids, name: r.name, tier: r.tier, now, choices }
        })
        .collect();
    let scry = dfo_loot::scry::scry_families()
        .into_iter()
        .map(|f| {
            let places = dfo_loot::scry::family_places(f);
            let mut c = places.chars();
            let places = c.next().map_or(String::new(), |h| h.to_uppercase().chain(c).collect());
            ScryRow {
                family: f,
                words: dfo_loot::scry::scry_family_words(f).unwrap_or(f).to_string(),
                places,
                why: dfo_loot::scry::scry_refusal(
                    ladder.on,
                    f,
                    scry_at.map_or(&[][..], |s| s.0),
                    scry_at.map(|s| s.1),
                    &|id| known_place(record, id),
                    shards,
                    gold,
                ),
            }
        })
        .collect();
    ReforgeModel {
        codex,
        imprint,
        scry,
        lift,
        sockets,
        shards: shards_held(&items),
        gold: total_gold(record),
        reforge,
        salvage,
        imbue,
        magic_uids: magics.iter().map(|it| uid_of(it)).collect(),
        every_magic: (magics.len() >= 2)
            .then(|| (magics.len(), magics.iter().map(|it| salvage_shards(Some(it))).sum())),
    }
}

/// discovery.js `hasDiscoveredLocationId` over the save's store (`discovery.locations`, keyed by `discoveryKeyOf`).
fn known_place(record: &Value, map_id: f64) -> bool {
    use dfo_rulesc::systems::discovery::{discovery_key_of, is_hall_map_id};
    let key = discovery_key_of(map_id);
    !is_hall_map_id(map_id) && record["discovery"]["locations"].get(format!("{key}")).is_some()
}

fn uid_of(it: &dfo_items::Item) -> String {
    it.get("uid").and_then(Value::as_str).unwrap_or_default().to_string()
}

/// A Reforge window press (`reforge`/`lift` `Press { page, at }`, its args as the panel's request words them) as the
/// realm act craftAsk.js `craftPresses` asks through the home (actKinds.js: `reforge`/`hone` `{u, x}`, `imbue`,
/// `curseLift` `{u}`, `gemSet` `{u, g}`, `gemUnset`/`gemExtract` `{u, x}`, `imprint` `{u, x}`, `salvage` `{u: [..]}`).
/// `None` for a press refused here (the window says why) or one that is no realm act (Scry, a row with no press).
pub fn reforge_act(m: &ReforgeModel, args: &[String]) -> Option<(&'static str, Value)> {
    use serde_json::json;
    let word = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)).map(str::trim).unwrap_or("");
    let page = word("page:");
    let at = word("at:");
    let num = |k: &str| -> Option<usize> {
        let i = at.find(k)? + k.len();
        at[i..].trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    let ok = |u: &str| (!u.is_empty()).then(|| Value::String(u.to_string()));
    if at == "EveryMagic" {
        // salvageAsk over LOOT18 everyMagic: the Magic pieces Salvage may break now
        // shortcut: one part of SERVICE_PIECES_MOST (salvageAsk asks the rest one after another); press again for more
        let u: Vec<Value> = m.magic_uids.iter().filter_map(|u| ok(u)).take(SERVICE_PIECES_MOST).collect();
        return (!u.is_empty()).then(|| ("salvage", json!({ "u": u })));
    }
    if let Some(row) = at.strip_prefix("Row(").and_then(|r| r.trim_end_matches(')').trim().parse::<usize>().ok()) {
        let pick = |rows: &[ForgeRow]| rows.get(row).filter(|r| r.why.is_none()).and_then(|r| ok(&r.uid));
        return match page {
            "Salvage" => pick(&m.salvage).map(|u| ("salvage", json!({ "u": [u] }))),
            "Imbue" => pick(&m.imbue).map(|u| ("imbue", json!({ "u": u }))),
            "Lift" => pick(&m.lift).map(|u| ("curseLift", json!({ "u": u }))),
            _ => None,
        };
    }
    let (row, line) = (num("row:")?, num("line:")?);
    // the card's line 0 is the tier
    let l = line.checked_sub(1)?;
    match page {
        "Reforge" => {
            let r = m.reforge.get(row)?;
            let (_, re, ho) = r.lines.get(l)?;
            // the card holds one press a line: the Reforge's where the line takes one, else the Hone's
            let (k, why) = match (re, ho) {
                (Some(w), _) => ("reforge", *w),
                (None, Some(w)) => ("hone", *w),
                _ => return None,
            };
            why.is_none().then_some(())?;
            Some((k, json!({ "u": ok(&r.uid)?, "x": l })))
        }
        "Sockets" => {
            let r = m.sockets.get(row)?;
            let u = ok(&r.uid)?;
            if let Some(g) = r.gems.get(l / 2) {
                // Extract, then Unset (asked first), on each set gem
                return if l % 2 == 0 {
                    g.extract_why.is_none().then(|| ("gemExtract", json!({ "u": u, "x": g.at })))
                } else {
                    g.unset_why.is_none().then(|| ("gemUnset", json!({ "u": u, "x": g.at })))
                };
            }
            // the empty sockets' line, then each gem held
            let c = l.checked_sub(2 * r.gems.len() + 1)?;
            let (_, why) = r.choices.get(c)?;
            why.is_none().then_some(())?;
            Some(("gemSet", json!({ "u": u, "g": r.choice_ids.get(c)? })))
        }
        "Imprint" => {
            let r = m.imprint.get(row)?;
            let (_, why) = r.choices.get(l)?;
            why.is_none().then_some(())?;
            Some(("imprint", json!({ "u": ok(&r.uid)?, "x": r.choice_ids.get(l)? })))
        }
        _ => None,
    }
}

/// renderSockets' card over dfo-rulesd's socket law: setGemRefusal, unsetGemRefusal, extractGemRefusal, extractPrice.
fn socket_card(
    forge: &dfo_rulesd::systems::reforge::Forge,
    payer: &dfo_rulesd::systems::reforge::Payer,
    it: &dfo_items::Item,
) -> ForgeRow {
    use dfo_loot::gems::gem_name;
    let ladder = forge.ladder;
    let label =
        |gem: &str| ladder.gem_line(it, gem).map(|l| dfo_loot::rarity::affix::affix_label(&l)).unwrap_or_default();
    let gems = dfo_loot::rarity::mint::sockets_of(it)
        .iter()
        .enumerate()
        .filter_map(|(at, v)| {
            let gem = v.as_str().filter(|g| dfo_loot::gems::is_gem_id(g))?;
            let name = gem_name(gem).unwrap_or_else(|| gem.to_string());
            Some(GemSet {
                at,
                id: gem.to_string(),
                line: format!("{name}: {}", label(gem)),
                gem: name,
                extract: dfo_rulesd::systems::reforge::extract_price(it, Some(at)).unwrap_or(0.0),
                extract_why: forge.extract_gem_refusal(it, payer, Some(at)),
                unset_why: forge.unset_gem_refusal(it, Some(at)),
            })
        })
        .collect();
    let empty = dfo_loot::rarity::mint::empty_sockets(it);
    let held: Vec<(String, f64)> = if empty == 0 {
        Vec::new()
    } else {
        dfo_rulesd::systems::reforge::gems_held(&payer.items).into_iter().filter(|(_, n)| *n > 0.0).collect()
    };
    let choice_ids = held.iter().map(|(g, _)| g.clone()).collect();
    let choices = if empty == 0 {
        Vec::new()
    } else {
        held.into_iter()
            .map(|(g, n)| {
                let name = gem_name(&g).unwrap_or_else(|| g.clone());
                (format!("{name} ({n}) - {}", label(&g)), forge.set_gem_refusal(it, &g, &payer.items, None))
            })
            .collect()
    };
    ForgeRow {
        name: ladder.rules.item_long_name(it, Default::default()),
        tier: ladder.tier_label(it),
        identified: dfo_items::inventory::item_is_identified(it),
        uid: uid_of(it),
        gems,
        empty,
        choices,
        choice_ids,
        ..ForgeRow::default()
    }
}

/// reforgeWindow.js renderCodex's list: the count line, the Gilded head and rows (`codexGilded`), the Legendaries'
/// head and rows (`codexRows`), then each Aetheric set's head and its pieces (`codexSets`). Heads are rows of kind
/// `head` (no card); a set's pieces are one row of kind `set`.
fn codex_list(ladder: &dfo_loot::rarity::Ladder, rec: &Value) -> Vec<CodexRow> {
    let c = dfo_loot::codex::Codex::restore(ladder, rec);
    let n = c.count(ladder);
    let k = |w: &str| n.get(w).and_then(Value::as_u64).unwrap_or(0);
    let head = |t: String| CodexRow { kind: "head", group: t, ..CodexRow::default() };
    let mut out = vec![head(format!(
        "{} of {} Gilded · {} of {} Legendaries · {} of {} Aetheric",
        k("gilded"),
        k("gildeds"),
        k("legendary"),
        k("legendaries"),
        k("aetheric"),
        k("aetherics")
    ))];
    out.push(head(format!("Gilded - {} of {} found", k("gilded"), k("gildeds"))));
    for g in c.gilded_rows() {
        let st = |w: &str| g.get(w).and_then(Value::as_str).map(str::to_string);
        let mut lines = Vec::new();
        if let Some(p) = g.get("power").filter(|p| !p.is_null()) {
            lines.push(ladder.power_line(Some(p)));
        }
        lines.extend(st("lore"));
        out.push(CodexRow {
            id: st("id").unwrap_or_default(),
            kind: "gilded",
            name: st("name"),
            group: st("group").unwrap_or_default(),
            day: g.get("day").and_then(Value::as_f64),
            hint: st("hint").unwrap_or_default(),
            lines,
            kin: None,
        });
    }
    out.push(head(format!("Legendaries - {} of {} found", k("legendary"), k("legendaries"))));
    out.extend(codex_rows(ladder, rec));
    for set in c.sets() {
        let id = set.get("set").and_then(Value::as_str).unwrap_or("");
        let pieces: Vec<&Value> = set.get("pieces").and_then(Value::as_array).into_iter().flatten().collect();
        let got = pieces.iter().filter(|p| p.get("found") == Some(&Value::Bool(true))).count();
        let name = dfo_items::sigils::set_by_id(id).map_or(id.to_string(), |s| s.name.clone());
        out.push(head(format!("{name} - {got} of {}", pieces.len())));
        let words: Vec<String> =
            pieces.iter().map(|p| p.get("name").and_then(Value::as_str).unwrap_or("?").to_string()).collect();
        out.push(CodexRow { kind: "set", group: words.join(" · "), ..CodexRow::default() });
    }
    out
}

/// lootCodex.js `codexRows()` over the save's codex (`modData.LootCodex`, `{ legendary: { id: day } }`).
fn codex_rows(ladder: &dfo_loot::rarity::Ladder, rec: &Value) -> Vec<CodexRow> {
    ladder
        .all_legendaries()
        .map(|r| {
            let day = rec
                .pointer(&format!("/legendary/{}", r.id))
                .and_then(Value::as_f64)
                .filter(|_| dfo_loot::imprint::codex_found_in(ladder, rec, &r.id));
            let kin = ladder
                .found_among(&r.id)
                .filter(|f| day.is_none() && dfo_loot::scry::scry_families().contains(f))
                .map(str::to_string);
            let hint = ladder
                .found_among(&r.id)
                .and_then(dfo_loot::codex::family_hint)
                .map(str::to_string)
                .or_else(|| r.hint.clone())
                .unwrap_or_default();
            let mut lines = Vec::new();
            if day.is_some() {
                let piece = dfo_items::Item::from_value(&serde_json::json!({ "rarity": "legendary", "affixes": [] }));
                for a in &r.affixes {
                    if let Some(mut p) = piece.clone() {
                        p.set("affixes", Value::Array(vec![a.clone()]));
                        let l = ladder.affix_line(&p, 0);
                        if !l.is_empty() {
                            lines.push(l);
                        }
                    }
                }
                if let Some(p) = ladder.power_of(&r.id) {
                    lines.push(ladder.power_line(Some(&p)));
                }
                lines.extend(r.lore.clone());
            }
            CodexRow {
                id: r.id.clone(),
                kind: "legendary",
                name: day.map(|_| r.name.clone()),
                group: r.group.clone(),
                day,
                hint,
                lines,
                kin,
            }
        })
        .collect()
}

/// reforge.js `shardsHeld(items)` (dfo-sysb portal_stone's port): the Welkynd Shards the pack may spend (not locked,
/// not worn).
fn shards_held(items: &[dfo_items::Item]) -> f64 {
    items
        .iter()
        .filter(|it| {
            !it.is_true("locked")
                && !it.has("equipSlot")
                && it.get("group").and_then(Value::as_str) == Some("Gems")
                && it.get("templateIndex").and_then(Value::as_f64)
                    == Some(dfo_loot::spoils::gate::WELKYND_SHARD_TEMPLATE as f64)
        })
        .map(|it| it.get("stackCount").and_then(Value::as_f64).unwrap_or(1.0))
        .sum()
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

    #[test]
    fn reforge_models_the_codex_scry_and_a_sockets_card() {
        let rec = json!({
            "goldPieces": 0,
            "items": [{"group": "Weapons", "name": "Longsword", "templateIndex": 1, "identified": true,
                       "sockets": ["ruby", "empty"]}],
            "modData": {"LootCodex": {"legendary": {"wyrmbane": 3}}},
        });
        let m = reforge_model(&rec);
        let w = m.codex.iter().find(|r| r.id == "wyrmbane").expect("wyrmbane row");
        assert_eq!((w.day, w.name.is_some()), (Some(3.0), true));
        assert!(m.codex.iter().any(|r| r.name.is_none() && !r.hint.is_empty()));
        assert!(!m.scry.is_empty() && m.scry.iter().all(|r| r.why.is_some()));
        {
            let s = m.sockets.first().expect("the socketed sword");
            assert_eq!(s.gems.len(), 1);
            assert_eq!(s.gems[0].at, 0);
            assert!(s.gems[0].line.starts_with("Ruby: "));
            assert_eq!(s.empty, 1);
            assert_eq!(s.gems[0].extract_why, Some("gold"));
        }
    }

    #[test]
    fn the_respec_pays_through_the_realm_joined() {
        let mut b = AcctBook::default();
        b.shown(Some("firmament"), Some("c1"));
        let a = b.take_asks().remove(0);
        b.heard(&a, &json!({"ok": true, "data": {"tree": "", "stars": 4, "renown": 3}}), 0.0);
        let ask = |verb: &str| dfo_intent::UiAsk { screen: "firmament".into(), verb: verb.into(), args: vec![] };
        assert!(matches!(b.press(&ask("Respec")), Some(super::super::UiRoute::Refused)));
        assert!(matches!(b.press(&ask("Share")), Some(super::super::UiRoute::Window)));
        b.joined(&json!({"id": "c1", "lease": "L", "seq": 7}));
        assert!(matches!(b.press(&ask("Respec")), Some(super::super::UiRoute::Window)));
        let sent = b.take_asks().remove(0);
        assert_eq!(sent.route, "accountFirmament.respec");
        let body = format!("{:?}", sent.body);
        assert!(body.contains("\"lease\"") && body.contains('7'), "{body}");
        // a transient word is asked again after its wait (REALM_ACT_TRIES), the same ask
        assert!(b.heard(&sent, &json!({"ok": false, "error": "server"}), 0.0));
        b.firm_tick(100.0);
        assert!(b.take_asks().is_empty());
        b.firm_tick(1_100.0);
        let again = b.take_asks().remove(0);
        assert_eq!(again, sent);
        b.heard(&again, &json!({"ok": true, "data": {"tree": "", "realm": {"seq": 8}}}), 0.0);
        assert_eq!(b.realm.as_ref().map(|r| r.2), Some(8.0));
        let load =
            |c: &str| dfo_intent::UiAsk { screen: "firmament".into(), verb: "Load".into(), args: vec![c.into()] };
        assert!(matches!(b.press(&load("nonsense")), Some(super::super::UiRoute::Refused)));
        assert_eq!(b.firm_said, Some(("Not a valid build code.".into(), false)));
        assert!(
            points_line(&[], 4.0, 0.0).starts_with("That build needs 0 Stars. You have 4 Stars and 0 Craft points.")
        );
    }

    #[test]
    fn the_skies_accept_is_kept_for_the_book_and_the_ledger() {
        let mut b = AcctBook::default();
        let ask = |screen: &str, verb: &str, args: Vec<String>| dfo_intent::UiAsk {
            screen: screen.into(),
            verb: verb.into(),
            args,
        };
        assert!(b.press(&ask("sky", "Commit", vec![r#"["oath", "b_hp1"]"#.into()])).is_some());
        assert_eq!(b.sworn_stars, Some(vec!["oath".to_string(), "b_hp1".to_string()]));
        assert!(b.press(&ask("captain", "setTree", vec!["helm".into(), "x".into()])).is_some());
        assert_eq!(b.captain_tree.as_ref().map(Vec::len), Some(2));
        assert!(b.press(&ask("bank", "Close", vec![])).is_none());
    }

    #[test]
    fn the_journal_reads_a_begun_line_from_the_save() {
        let sheeted = |l: &&dfo_quest::questlines::lines::Line| {
            l.steps.len() > 1 && dfo_quest::questlines::sheets::sheet_for(l.steps[1].quest).is_some()
        };
        let line = dfo_quest::questlines::lines::QL_LINES.iter().find(sheeted).expect("a line with a sheet");
        let (id, q) = (line.id, line.steps[1].quest);
        let lines = json!({ id: { "step": 1, "taken": true } });
        let quest = json!({ "uid": 7, "questName": q, "questComplete": false, "ql": { "stamp": 1, "tier": 2 } });
        let rec =
            json!({ "level": 30, "quest": { "questlines": { "lines": lines }, "machine": { "quests": [quest] } } });
        let rows = ql_line_rows(&rec, &[]);
        let row = rows.iter().find(|r| r.id == id).expect("the begun line");
        assert_eq!(row.state, "running");
        assert_eq!(row.steps[0].state, "done");
        assert_eq!(row.steps[1].state, "current");
        // the step's quest, set aside, is no longer running
        let mut shelved = rec.clone();
        shelved["quest"]["machine"]["quests"][0]["shelvedAt"] = json!(5);
        assert_ne!(ql_line_rows(&shelved, &[]).iter().find(|r| r.id == id).unwrap().state, "running");
        // its journal row, if its sheet and stamp read
        let qs = ql_quest_rows(&rec);
        assert!(qs.len() == 1 && qs[0].tier == 2, "{qs:?}");
    }

    #[test]
    fn reforge_presses_are_realm_acts() {
        let m = ReforgeModel {
            salvage: vec![ForgeRow { uid: "00112233aabbccdd".into(), ..ForgeRow::default() }],
            sockets: vec![ForgeRow {
                uid: "00112233aabbccdd".into(),
                gems: vec![GemSet { at: 1, ..GemSet::default() }],
                empty: 1,
                choices: vec![("Ruby".into(), None)],
                choice_ids: vec!["ruby".into()],
                ..ForgeRow::default()
            }],
            ..ReforgeModel::default()
        };
        let a = |v: &[&str]| reforge_act(&m, &v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&["page: Salvage", "at: Row(0)"]).unwrap().0, "salvage");
        let (k, v) = a(&["page: Sockets", "at: Line { row: 0, line: 2 }"]).unwrap();
        assert_eq!((k, v["x"].as_u64()), ("gemUnset", Some(1)));
        let (k, v) = a(&["page: Sockets", "at: Line { row: 0, line: 4 }"]).unwrap();
        assert_eq!((k, v["g"].as_str()), ("gemSet", Some("ruby")));
        assert!(a(&["page: Scry", "at: Row(0)"]).is_none());
    }
}

/// A Growth window press as the realm act specGuide.js sends through realmActs.js `doAct`: Choose as the family's
/// act (`arcanePath`/`martialPath` `{id}`, FAMILY_LAW `act`), Reset as `specReset {family}` (resetAsk `go`) and
/// Swap as `skillSwap {out, inn}` (swapAsk `go`). The realm home judges each (pathRefusal, specResetRefusal,
/// skillSwapRefusal). `None` for any other press.
pub fn growth_act(verb: &str, args: &[String]) -> Option<(&'static str, Value)> {
    use serde_json::json;
    let word = |k: &str| args.iter().find_map(|a| a.trim().strip_prefix(k)).map(|v| v.trim().trim_matches('"'));
    let fam = |f: &str| match f {
        "Arcane" => Some("arcane"),
        "Martial" => Some("martial"),
        _ => None,
    };
    match verb {
        "Choose" => {
            let f = fam(word("family:")?)?;
            let id = word("path:").filter(|p| !p.is_empty())?;
            Some((if f == "arcane" { "arcanePath" } else { "martialPath" }, json!({ "id": id })))
        }
        "Reset" => Some(("specReset", json!({ "family": fam(args.first()?.trim())? }))),
        "Swap" => {
            let out: i64 = word("out:")?.parse().ok()?;
            let inn: i64 = word("inn:")?.parse().ok()?;
            Some(("skillSwap", json!({ "out": out, "inn": inn })))
        }
        _ => None,
    }
}

#[cfg(test)]
mod growth_act_tests {
    use super::growth_act;
    use serde_json::json;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn growth_presses_are_their_acts() {
        let c = growth_act("Choose", &s(&["family: Martial", "path: blademaster"]));
        assert_eq!(c, Some(("martialPath", json!({ "id": "blademaster" }))));
        assert_eq!(growth_act("Reset", &s(&["Arcane"])), Some(("specReset", json!({ "family": "arcane" }))));
        assert_eq!(
            growth_act("Swap", &s(&["out: 28", "inn: 33"])),
            Some(("skillSwap", json!({ "out": 28, "inn": 33 })))
        );
        assert_eq!(growth_act("Choose", &s(&["family: Arcane", "path: "])), None);
    }
}

/// qlLayer.js `take(id, index)` on the online save's quest envelope (questBridge.js `snapshot().questlines`): the
/// piece goes to the pack (`items`; ctx.offerReward's pile at the feet is the page's), the offer is gone, and a
/// named piece spends its line's name (`history["named:<questName>"]`). Whether the save changed.
// shortcut: the piece lands in the pack, not RW1's pile opened over it; upgrade when the client drops loot piles.
pub fn ql_take(args: &[String], save: &mut Value) -> bool {
    let word = |k: &str| args.iter().find_map(|a| a.trim().strip_prefix(k)).map(|v| v.trim().trim_matches('"'));
    let (Some(id), Some(index)) = (word("offer:"), word("index:").and_then(|i| i.parse::<usize>().ok())) else {
        return false;
    };
    let Some(offers) = save.pointer_mut("/quest/questlines/offers").and_then(Value::as_array_mut) else {
        return false;
    };
    let Some(i) = offers.iter().position(|o| {
        o.get("id").is_some_and(|v| v.as_str() == Some(id) || v.as_i64().is_some_and(|n| id.parse() == Ok(n)))
    }) else {
        return false;
    };
    let Some(piece) = offers[i].pointer(&format!("/pieces/{index}")).cloned() else { return false };
    let offer = offers.remove(i);
    if piece.get("named") == Some(&Value::Bool(true)) {
        let q = offer.get("questName").and_then(Value::as_str).unwrap_or_default();
        let name = piece.pointer("/item/name").and_then(Value::as_str).unwrap_or_default().to_string();
        if let Some(h) = save.pointer_mut("/quest/questlines").and_then(Value::as_object_mut) {
            let hist = h.entry("history").or_insert_with(|| serde_json::json!({}));
            if hist.is_object() {
                hist[format!("named:{q}")] = Value::String(name);
            }
        }
    }
    if !save["items"].is_array() {
        save["items"] = serde_json::json!([]);
    }
    if let Some(items) = save["items"].as_array_mut() {
        items.push(piece.get("item").cloned().unwrap_or(Value::Null));
    }
    true
}

#[cfg(test)]
mod ql_take_tests {
    use super::ql_take;
    use serde_json::json;

    #[test]
    fn a_take_moves_the_piece_and_drops_the_offer() {
        let mut save = json!({ "quest": { "questlines": { "offers": [
            { "id": 3, "questName": "Q1", "pieces": [{ "item": { "name": "a" } }, { "named": true, "item": { "name": "Blade" } }] }
        ] } } });
        let args = vec!["offer: \"3\"".to_string(), "index: 1".to_string()];
        assert!(ql_take(&args, &mut save));
        assert_eq!(save["items"], json!([{ "name": "Blade" }]));
        assert_eq!(save["quest"]["questlines"]["offers"], json!([]));
        assert_eq!(save["quest"]["questlines"]["history"]["named:Q1"], "Blade");
        assert!(!ql_take(&args, &mut save), "gone");
    }
}

#[cfg(test)]
mod transfer_tests {
    use super::*;

    #[test]
    fn the_owners_t_press_asks_the_window_and_sends_nothing() {
        let mut b = AcctBook::default();
        let ask = dfo_intent::UiAsk {
            screen: "homes".into(),
            verb: "transfer".into(),
            args: vec!["1500123".into(), "77".into()],
        };
        assert!(matches!(b.press(&ask), Some(super::super::UiRoute::Window)));
        assert_eq!(b.transfer_asked, Some((1_500_123, 77)));
        assert!(b.take_asks().is_empty());
    }
}

#[cfg(test)]
mod maker_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_maker_keeps_its_piece_and_asks_the_enchant_act() {
        let rec = json!({ "items": [{ "uid": "00000000000000a1", "group": "Weapons", "name": "Dagger" }] });
        let mut m = MakerSel::default();
        assert_eq!(m.enchant(&rec), Err(dfo_magic::enchant::ITEM_MUST_BE_SELECTED));
        m.press("SelectItem", &["0".into()]);
        assert_eq!(m.enchant(&rec), Err(dfo_magic::enchant::NO_ENCHANTMENTS_PREPARED));
        m.press("Pick", &["CastWhenUsed".into(), "3".into(), "0".into()]);
        m.press("Rename", &["Fang".into()]);
        m.discount = 10.0;
        let want = json!({ "u": "00000000000000a1", "e": [["CastWhenUsed", 3, 0]], "nm": "Fang", "d": 10.0 });
        assert_eq!(m.enchant(&rec), Ok(want));
        m.press("Remove", &["true".into(), "0".into()]);
        assert!(m.picks.is_empty());
        m.press("SelectItem", &["0".into()]);
        assert!(m.name.is_empty(), "a new piece clears the name");
    }

    #[test]
    fn a_stack_with_no_realm_uid_goes_by_its_key() {
        let rec = json!({ "items": [{ "group": "Gems", "templateIndex": 1, "stackCount": 3 }] });
        let mut m = MakerSel { tab: "Ingredients".into(), ..Default::default() };
        m.press("SelectItem", &["0".into()]);
        m.press("Pick", &["PotentVs".into(), "0".into(), "0".into()]);
        let a = m.enchant(&rec).expect("asked");
        assert!(a.get("k").and_then(Value::as_str).is_some_and(|k| !k.is_empty()), "{a}");
        assert!(a.get("u").is_none());
    }
}

#[cfg(test)]
mod decor_tests {
    use super::*;
    use serde_json::json;

    fn act(args: &[&str]) -> dfo_intent::UiAsk {
        dfo_intent::UiAsk {
            screen: "decor".into(),
            verb: "Act".into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }

    #[test]
    fn a_placed_piece_is_taken_down_and_the_placing_presses_say_so() {
        let mut b = AcctBook { house: Some((json!(1_500_123), json!(77))), ..Default::default() };
        b.decor = Some(json!({ "pieces": [{ "id": "p1" }] }));
        b.rooms = Some(json!({ "rooms": [{ "id": 2 }] }));
        b.press(&act(&["mode: Room", "row: 0", "act: Remove"]));
        b.press(&act(&["mode: Rent", "row: 0", "act: Withdraw"]));
        b.press(&act(&["mode: Rent", "row: 0", "act: Collect"]));
        let asks = b.take_asks();
        let routes: Vec<_> = asks.iter().map(|a| a.route).collect();
        assert_eq!(routes, ["accountDecor.remove", "accountHomes.withdrawRoom", "accountHomes.collectRent"]);
        assert_eq!(asks[0].body.as_ref().map(|b| b["id"].clone()), Some(json!("p1")));
        b.press(&act(&["mode: Room", "row: 0", "act: Move"]));
        assert_eq!(b.decor_tool.len(), 1, "the placement tool's press goes to the app");
        b.heard(&asks[0], &json!({ "ok": true }), 0.0);
        assert_eq!(b.take_asks().len(), 2);
    }
}

#[cfg(test)]
mod stable_tests {
    use super::*;

    #[test]
    fn the_pairs_acts_name_the_switch_online() {
        let mut b = AcctBook::default();
        let ask = dfo_intent::UiAsk { screen: "stable".into(), verb: "Summon".into(), args: vec![] };
        assert!(matches!(b.press(&ask), Some(super::super::UiRoute::Window)));
        assert_eq!(b.stable_asked.len(), 1, "the app runs it on the save");
        let s = stable_said("Summon");
        assert!(s.starts_with("Turn on Horse Cart and Cargo (") && s.contains("Settings"));
        assert_eq!(stable_said("HorseCare"), "Not here.");
    }
}
