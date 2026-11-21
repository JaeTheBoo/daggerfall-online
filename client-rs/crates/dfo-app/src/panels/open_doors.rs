//! The open package's doors that ride on requests: a press on one window (or a world act) that opens another. Each
//! frame [`Doors::step`] reads the frame's intents and answers the windows to open and the intents to send on.
//!
//! - wardrobe: the shop popup's Wardrobe row (scenes/wardrobeCounter.js, ui/wardrobe/wardrobeDoor.js createWardrobeOverlay)
//! - bank purchase: the bank window's Buy Ship / Buy House (ui/bankWindow.js, scenes/worldModes.js BankPurchaseWindow)
//! - icon picker: the spellbook's icon press (ui/spell/spellbookWindow.js _openIconPicker)
//! - PvP menu: the hot bar's PvP door (ui/pvpSpellMenu.js openMenu, ui/enhanced/enhancedHotbar.js openHotbarSecondSet)
//! - spell maker, item maker: the guild hall's service row (guildServiceFlow.js SERVICE_DESTINATION MakeSpells,
//!   MakeMagicItems; worldModes.js guildServiceSpellMaker, guildServiceItemMaker)
//! - reforge, lift: the hall's Reforge and Lift Curse rows (scenes/shopRows.js, ui/reforgeWindow.js)
//! - growth, holdings (stable, revenants, collections), family, questlines: the Enhanced pause tabs
//!   (enhancedMenu.js PAUSE_TABS, holdingsSections, qlJournal.js on the Quests tab)
//! - firmament: the Growth page's Firmament press (growthTab.js openFirmament)
//! - PvP menu: the spellbook's second-set press too (enhancedSpellbook.js openHotbarSecondSet)
//! - wait: the quest's `raise time by` online (scenes/foragingWait.js add, waitRealSeconds, waitLine)

use std::path::PathBuf;

use dfo_arena::pvp::kit::KitSlot;
use dfo_arena::pvp::set::{make_kit, pvp_store_of, unmake_kit};
use dfo_intent::{Intent, Player, ShopAsk, ShopKind, UiAsk};
use dfo_ui_desk::pvpmenu::PvpMenuView;
use dfo_ui_enhanced::menu::enhanced_menu::PauseTab;
use serde_json::{json, Value};

use super::{ask_named, Feed, PanelId};

/// scenes/foragingWait.js WAIT_PER_HOUR: real seconds a game hour.
const WAIT_PER_HOUR: f64 = 8.0;

/// scenes/foragingWait.js waitRealSeconds: a wait of `minutes` game minutes, in real seconds (to the hundredth).
pub fn wait_real_seconds(minutes: f64) -> f64 {
    (minutes / 60.0 * WAIT_PER_HOUR * 100.0).round() / 100.0
}

/// world.js noticeSdCard: sdOmen.js sdNoticeCard over sdMapMark, the Bay's Hollow (lane 0) as the hub last said it.
// shortcut: no world scan stands the Hollow's site or name here, so the card names "An Abyss Dungeon" with no town
// (sdMapMark itself answers null without a site); upgrade when the Hollows' scan feeds sdHost.hollow().
pub fn sd_card(rec: Option<&Value>) -> Option<(String, String)> {
    use dfo_events::super_dungeon::{law, omen};
    let rec: law::SdRecord = serde_json::from_value(rec?.clone()).ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as f64;
    if !law::sd_marked(law::sd_phase(Some(&rec), now)) {
        return None;
    }
    let words = omen::sd_state_words(Some(&rec), now);
    let label = if words.is_empty() { "An Abyss Dungeon".to_string() } else { format!("An Abyss Dungeon - {words}") };
    let mark = omen::SdMapMark {
        day: rec.s,
        cx: 0.0,
        cy: 0.0,
        r: 0.0,
        label,
        phase: String::new(),
        tip: omen::SdTip { title: String::new(), lines: Vec::new() },
    };
    omen::sd_notice_card(Some(&mark), "").map(|c| (c.subject.to_string(), c.body))
}

/// foragingWait.js saneWait: seconds in [0, FORAGING_WAIT_MAX_SECONDS], a label cut to 60; None with no time.
// shortcut: the held boxes are not read; upgrade when the quest's boxes ride the feed.
pub fn sane_wait(r: Option<&Value>) -> Option<(f64, Option<String>)> {
    let r = r.filter(|r| r.is_object())?;
    let secs = r.get("seconds").and_then(Value::as_f64).filter(|s| s.is_finite() && *s > 0.0)?;
    let label = r.get("label").and_then(Value::as_str).map(|l| l.chars().take(60).collect());
    Some((secs.min(wait_real_seconds(8.0 * 60.0)), label))
}

/// A tutorials press written to the prefs file. A failed write keeps it for nothing (the JS's shelf may fail too).
fn tutorial_pref(verb: &str, arg: &str) {
    use super::netfeed_open::{tutorial_prefs, tutorial_prefs_path};
    let mut p = tutorial_prefs();
    if !p.is_object() {
        p = json!({});
    }
    match verb {
        "MarkSeen" => {
            let new: Vec<Value> = serde_json::from_str(arg).unwrap_or_default();
            let mut seen = p["tutorialsSeen"].as_array().cloned().unwrap_or_default();
            new.into_iter().filter(|v| !seen.contains(v)).collect::<Vec<_>>().into_iter().for_each(|v| seen.push(v));
            p["tutorialsSeen"] = Value::Array(seen);
        }
        "SetPopups" => p["tutorialPopups"] = Value::Bool(arg == "true"),
        "ShowAllAgain" => p = json!({ "tutorialsSeen": [], "tutorialPopups": true }),
        _ => return,
    }
    if let Some(path) = tutorial_prefs_path() {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(path, p.to_string());
    }
}

/// The PvP set's store (ui/pvpSpellMenu.js PVP_SET_STORE `dfo.pvpBar.v2`), kept as a file in the app's config folder.
/// CLIENT-DECIDES: a client-local pref, as the JS keeps it in the page's storage.
#[derive(Default)]
pub struct PvpPrefs {
    raw: Value,
    made: Vec<KitSlot>,
    path: Option<PathBuf>,
}

impl PvpPrefs {
    /// ui/pvpSpellMenu.js loadPvpStore: the v2 record, else an empty one.
    // shortcut: the v1 bar (dfo.pvpKitBar.v1) and the normal set's carry-over are not read; upgrade when the hot bar's
    // sets are ported.
    pub fn load(path: Option<PathBuf>) -> PvpPrefs {
        let raw = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .unwrap_or(Value::Null);
        let made = pvp_store_of(&raw).map(|s| s.made).unwrap_or_default();
        PvpPrefs { raw, made, path }
    }

    /// ui/pvpSpellMenu.js savePvpStore: `{ v: 2, set, made }`; a failed write keeps it for the session.
    fn save(&mut self) {
        let set = self.raw.get("set").cloned().unwrap_or_else(|| json!([]));
        self.raw = json!({ "v": 2, "set": set, "made": self.made });
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, self.raw.to_string());
        }
    }

    pub fn view(&self) -> PvpMenuView {
        // shortcut: the combat lock (pvpSpellMenu.js lockLeft) is 0; upgrade when the flag host's lock reaches the feed.
        PvpMenuView { made: self.made.clone(), lock_ms: 0.0, armed: None }
    }

    /// The menu's Make and Remove (pvpSpellMenu.js makeKit / unmakeKit on the store, then savePvpStore).
    fn answer(&mut self, a: &UiAsk) {
        match a.verb.as_str() {
            "Make" => {
                let Some(s) = a.args.first().and_then(|t| kit_slot_debug(t)) else { return };
                if let Some(next) = make_kit(&self.made, &json!(s)) {
                    self.made = next;
                    self.save();
                }
            }
            "Remove" => {
                let Some(i) = a.args.first().and_then(|t| t.parse::<f64>().ok()) else { return };
                self.made = unmake_kit(&self.made, i);
                self.save();
            }
            _ => {}
        }
    }
}

/// A KitSlot as the panels' request text writes it (`KitSlot { id: "damage", pick: Some(0), icon: 2 }`).
// shortcut: the panel's request reaches the host as its Debug text; upgrade when panel requests carry values.
fn kit_slot_debug(t: &str) -> Option<KitSlot> {
    let field = |k: &str| t.split(&format!("{k}: ")).nth(1).map(|r| r.split([',', '}']).next().unwrap_or("").trim());
    let id = field("id")?.trim_matches('"').to_string();
    let pick = field("pick")?.strip_prefix("Some(").and_then(|p| p.trim_end_matches(')').parse().ok());
    let icon = field("icon")?.parse().ok()?;
    Some(KitSlot { id, pick, icon })
}

/// The doors' memory between frames.
#[derive(Default)]
pub struct Doors {
    /// The spell whose icon the picker is choosing (spellbookWindow.js _openIconPicker's spell).
    icon_for: Option<String>,
    pub pvp: PvpPrefs,
    /// The window up last frame: a Notice or Seat newly up asks its reads.
    pub shown: Option<PanelId>,
    /// decorTool.js frame's decorHere: the room stood in is the player's own house (set by the host each frame).
    pub decor_here: bool,
    /// noticeWindow.js: a questline card's Take (the client begins the line; questlineOffers.js take).
    pub take_line: Option<String>,
    /// The town rumours (rumour_open.rs), loaded at the first board read (None: not yet asked; Some(None): no data).
    pub rumours: Option<Option<crate::panels::rumour_open::TownRumours>>,
    /// world.js inspectPeer: Inspect was pressed, and the card opens when its answer is on the feed.
    inspect: bool,
    /// yesNoBox.js: the question up last, so a new one opens its box once.
    asked: Option<Vec<String>>,
    /// foragingWait.js record: the entity's `foragingWait` (`{ seconds, label }`, made safe), set by the host each
    /// frame; and the record whose page already opened, so it opens once.
    pub forage: Option<(f64, Option<String>)>,
    forage_shown: Option<(f64, Option<String>)>,
    /// tradeSession.js open(session): the session whose window already opened, so it opens once.
    trade_shown: Option<String>,
}

impl Doors {
    pub fn new() -> Doors {
        let path = crate::store::config_dir().map(|d| d.join("pvpbar.json"));
        Doors {
            icon_for: None,
            pvp: PvpPrefs::load(path),
            shown: None,
            decor_here: false,
            take_line: None,
            rumours: None,
            inspect: false,
            asked: None,
            forage: None,
            forage_shown: None,
            trade_shown: None,
        }
    }

    /// The frame's intents: the windows they open, and the intents to send on.
    pub fn step(&mut self, intents: &[Intent], feed: &mut Feed, player: &Player) -> (Vec<PanelId>, Vec<Intent>) {
        let (mut open, mut send) = (Vec::new(), Vec::new());
        feed.pvp_kit = Some(self.pvp.view());
        // yesNoBox.js: the world's question opens its box when it is new (feed.ask_box, filled online)
        let rows = feed.ask_box.as_ref().map(|b| b.rows.clone());
        if rows.is_some() && rows != self.asked {
            open.push(PanelId::AskBox);
        }
        self.asked = rows;
        // world.js createTradeManager open: a new session puts the trade window up (townTalk.pushOverlay)
        let sid = feed.player_trade.as_ref().map(|t| t.0.clone());
        if sid.is_some() && sid != self.trade_shown {
            open.push(PanelId::PlayerTrade);
        }
        self.trade_shown = sid;
        // foragingWait.js tick -> open: a pending wait (the foraging tool's, or one a save brought) opens its page
        // shortcut: the client cannot write the record back (intents only), so a record opens its page once; upgrade
        // when the wait's end reaches the entity.
        if self.forage.as_ref().is_some_and(|r| r.0 > 0.0) && self.forage != self.forage_shown {
            let (secs, label) = self.forage.clone().unwrap_or_default();
            feed.wait = Some((dfo_ui_social::scene_words::wait_line(label.as_deref().unwrap_or("")), secs));
            open.push(PanelId::Wait);
            self.forage_shown = self.forage.clone();
        }
        for i in intents {
            match i {
                // guildServiceFlow.js SERVICE_DESTINATION: the hall's service opens its maker
                Intent::Shop(ShopAsk::Service) => open.extend(hall_maker(player)),
                // shopRows.js: the hall's Reforge row, the temple's Lift Curse row
                Intent::Shop(ShopAsk::Reforge) => open.push(PanelId::Reforge),
                Intent::Shop(ShopAsk::Lift) => open.push(PanelId::Lift),
                // wardrobeCounter.js: the shop popup's Wardrobe row opens the wardrobe overlay
                Intent::Shop(ShopAsk::Wardrobe) => open.push(PanelId::Wardrobe),
                Intent::Ui(a) => match (a.screen.as_str(), a.verb.as_str()) {
                    // bankWindow.js: BUY SHIP / BUY HOUSE push BankPurchasePopup, its ships flag the row's
                    ("bankledger", "Button")
                        if matches!(a.args.first().map(String::as_str), Some("BuyShip" | "BuyHouse")) =>
                    {
                        let ships = a.args[0] == "BuyShip";
                        if let Some(b) = feed.bank.as_mut() {
                            b.0 = ships;
                        }
                        open.push(PanelId::Bank);
                    }
                    ("spellbook", "Icon") => {
                        self.icon_for = a.args.first().cloned();
                        open.push(PanelId::IconPicker);
                    }
                    // the picker's pick names the spell it was opened for
                    ("iconpicker", "Pick") => {
                        match (self.icon_for.take(), a.args.first()) {
                            (Some(spell), Some(icon)) => {
                                send.push(ask_named("spellbook", "SetIcon", vec![spell, icon.clone()]))
                            }
                            // spellMakerWindow.js SelectIcon: no spell named, the pick is the maker's
                            (None, Some(icon)) => {
                                if let Ok(i) = icon.parse() {
                                    let n = feed.maker_icon.map_or(0, |(n, _)| n.wrapping_add(1));
                                    feed.maker_icon = Some((n, i));
                                }
                            }
                            _ => {}
                        }
                    }
                    // decorTool.js createDecorButton onPress / onDecorateKey -> beginBrowse: only where decorHere
                    ("decor", "Open") if self.decor_here => open.push(PanelId::Decor),
                    ("notice", "TakeLine") => {
                        self.take_line = a.args.first().map(|k| k.strip_prefix("ql:").unwrap_or(k).to_string())
                    }
                    // witchesHost.js shop: a Wyrd Sister pressed opens her window (wyrdDoor.js)
                    ("wyrd", "Open") => {
                        if feed.wyrd.is_none() {
                            feed.wyrd = Some(Box::new(NetWyrd));
                        }
                        open.push(PanelId::Wyrd);
                    }
                    // world.js inspectPeer: the peer menu's Inspect asks the card; it opens once answered
                    ("peermenu", "profile.inspect") => self.inspect = true,
                    ("hotbar", "PvpSet") | ("spellbook", "SecondSet") => open.push(PanelId::PvpMenu),
                    ("growth", "OpenFirmament") => open.push(PanelId::Firmament),
                    // marketTab.js listForm: List opens packPicker.js packPickerNode over the market
                    ("market", "List") => open.push(PanelId::PackPick),
                    // enhancedMenu.js PAUSE_TABS: the tab's own window, over the menu; the first that opens is up
                    // CLIENT-DECIDES: Holdings opens its first section the feed has (stable, revenants, collections)
                    ("pause", "PauseTab") => match a.args.first().map(String::as_str) {
                        Some("growth") => open.push(PanelId::Growth),
                        Some("family") => open.push(PanelId::Family),
                        // enhancedMenu.js drawTutorialsPane: the Tutorials tab's pane
                        Some("tutorials") => open.push(PanelId::Tutorials),
                        // shortcut: the Quests tab's questline cards stand as their own window over the journal
                        Some("quests") => open.push(PanelId::Questlines),
                        Some("holdings") => {
                            open.extend([PanelId::Stable, PanelId::Revenants, PanelId::Collections]);
                        }
                        _ => {}
                    },
                    ("pvpmenu", _) => self.pvp.answer(a),
                    // tutorials.js markTutorialsSeen / setTutorialPopups / the pane's Show all again, on the prefs
                    ("tutorials", verb) => {
                        tutorial_pref(verb, a.args.first().map(String::as_str).unwrap_or(""));
                        feed.tutorials = None;
                    }
                    // foragingWait.js add: the quest's raised time online, a wait of real seconds
                    ("quest", "RaiseTime") => {
                        let Some(secs) = a.args.first().and_then(|s| s.parse::<f64>().ok()) else { continue };
                        if secs > 0.0 {
                            let label = dfo_ui_social::scene_words::wait_line("");
                            feed.wait = Some((label, wait_real_seconds(secs / 60.0)));
                            open.push(PanelId::Wait);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if self.inspect && feed.profile_card.is_some() {
            self.inspect = false;
            open.push(PanelId::Profile);
        }
        (open, send)
    }
}

/// The windows a door here opens over another window (the pause menu, the Growth page): the rest open only while
/// nothing is up. Of several in one step, the first that opens stands.
pub fn opens_over(id: PanelId) -> bool {
    matches!(
        id,
        PanelId::Growth
            | PanelId::Family
            | PanelId::Tutorials
            | PanelId::Questlines
            | PanelId::Stable
            | PanelId::Revenants
            | PanelId::Collections
            | PanelId::Firmament
            | PanelId::PvpMenu
            | PanelId::IconPicker
            | PanelId::PackPick
            | PanelId::PlayerTrade
    )
}

/// enhancedMenu.js pause tab press: the tab is shown, and its window asked for (open_doors' `pause PauseTab`).
pub fn pause_tab(shown: &mut PauseTab, t: PauseTab) -> Intent {
    *shown = t;
    ask_named("pause", "PauseTab", vec![t.id().into()])
}

/// guildServiceFlow.js SERVICE_DESTINATION: MakeSpells -> guildServiceSpellMaker, MakeMagicItems ->
/// guildServiceItemMaker, by the hall's service label.
fn hall_maker(p: &Player) -> Option<PanelId> {
    use dfo_society::guild_service_flow::service_label;
    let Some(ShopKind::Hall { service, .. }) = p.shop.as_ref().map(|s| &s.kind) else { return None };
    struct English;
    impl dfo_society::guild_words::Words for English {}
    let w = English;
    [("MakeSpells", PanelId::SpellMaker), ("MakeMagicItems", PanelId::ItemMaker)]
        .into_iter()
        .find(|(k, _)| *service == service_label(k, &w))
        .map(|(_, id)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ui(screen: &str, verb: &str, args: &[&str]) -> Intent {
        ask_named(screen, verb, args.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn the_presses_open_their_windows() {
        let mut d = Doors::default();
        let mut f = Feed::default();
        let (o, _) = d.step(
            &[Intent::Shop(ShopAsk::Wardrobe), ui("bankledger", "Button", &["BuyShip"])],
            &mut f,
            &Player::default(),
        );
        assert_eq!(o, [PanelId::Wardrobe, PanelId::Bank]);
        let (o, _) = d.step(&[ui("spellbook", "Icon", &["3"])], &mut f, &Player::default());
        assert_eq!(o, [PanelId::IconPicker]);
        let (_, s) = d.step(&[ui("iconpicker", "Pick", &["12"])], &mut f, &Player::default());
        assert_eq!(s, [ui("spellbook", "SetIcon", &["3", "12"])]);
        let (o, _) = d.step(
            &[ui("pause", "PauseTab", &["holdings"]), ui("growth", "OpenFirmament", &[])],
            &mut f,
            &Player::default(),
        );
        assert_eq!(o, [PanelId::Stable, PanelId::Revenants, PanelId::Collections, PanelId::Firmament]);
        let (o, _) = d.step(&[ui("quest", "RaiseTime", &["10800"])], &mut f, &Player::default());
        assert_eq!(o, [PanelId::Wait]);
        assert_eq!(f.wait, Some(("Time passes...".to_string(), 24.0)));
        // foraging's own wait (the entity's record) opens the page once
        d.forage = sane_wait(Some(&json!({"seconds": 999, "label": "Chop and Gather Wood"})));
        let (o, _) = d.step(&[], &mut f, &Player::default());
        assert_eq!((o, f.wait.clone()), (vec![PanelId::Wait], Some(("Chop and Gather Wood...".to_string(), 64.0))));
        assert!(d.step(&[], &mut f, &Player::default()).0.is_empty());
        let (o, _) = d.step(&[ui("pause", "PauseTab", &["tutorials"])], &mut f, &Player::default());
        assert_eq!(o, [PanelId::Tutorials]);
    }

    #[test]
    fn answers_open_the_profile_card_and_the_ask_box() {
        let mut d = Doors::default();
        let mut f = Feed::default();
        let (o, _) = d.step(&[ui("peermenu", "profile.inspect", &["p1"])], &mut f, &Player::default());
        assert!(o.is_empty());
        f.profile_card = Some(Default::default());
        let (o, _) = d.step(&[], &mut f, &Player::default());
        assert_eq!(o, [PanelId::Profile]);
        f.ask_box = Some(crate::panels::uicards::AskBox { rows: vec!["Leave?".into()], ok_only: false });
        let (o, _) = d.step(&[], &mut f, &Player::default());
        assert_eq!(o, [PanelId::AskBox]);
        let (o, _) = d.step(&[], &mut f, &Player::default());
        assert!(o.is_empty());
    }

    #[test]
    fn the_pvp_store_makes_and_removes() {
        let mut d = Doors::default();
        let mut f = Feed::default();
        let slot = format!("{:?}", KitSlot { id: "heal".into(), pick: None, icon: 3 });
        d.step(&[ui("pvpmenu", "Make", &[&slot])], &mut f, &Player::default());
        assert_eq!(d.pvp.made.len(), 1);
        assert_eq!(d.pvp.raw["v"], 2);
        d.step(&[ui("pvpmenu", "Remove", &["0"])], &mut f, &Player::default());
        assert!(d.pvp.made.is_empty());
    }
}

/// worldModes.js houseOwnedAt (`isHouseOwned(playerEntity.houses, b.regionIndex, key, homeTownOf(b))`): the save's
/// deeds hold building `key` of town `map_id` in `region` (REGION_NAMES' index).
// shortcut: every deed stands (layoutPins recordStands is not asked), and the online home's own row (interiorHome.own,
// onlineHomes.js) is not read; upgrade when the homes' town answer reaches the world.
pub fn house_owned_at(entity: &Value, region: i64, map_id: u32, key: i64) -> bool {
    use dfo_economy::bank::{blank_house, is_house_owned, House};
    fn house(i: usize, v: &Value) -> House {
        if !v.is_object() {
            return blank_house(i);
        }
        let f = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        House {
            region_index: f("regionIndex"),
            location: v.get("location").and_then(Value::as_str).unwrap_or("").to_string(),
            map_id: f("mapId"),
            building_key: f("buildingKey"),
            layout: v.get("layout").and_then(Value::as_str).map(String::from),
            crossed: v.get("crossed") == Some(&Value::Bool(true)),
            more: v.get("more").and_then(Value::as_array).map_or(vec![], |m| m.iter().map(|d| house(i, d)).collect()),
        }
    }
    let houses: Vec<House> = entity
        .get("houses")
        .and_then(Value::as_array)
        .map_or(vec![], |a| a.iter().enumerate().map(|(i, h)| house(i, h)).collect());
    is_house_owned(&houses, region, key as f64, Some(f64::from(map_id)), &|_| true)
}

/// The decorator's rows online while the owner stands in their house: the room's tabs, nothing listed yet.
// shortcut: decorTool.js's catalogue, room list and pack rows are not read (decorRoom.js askDecorList, the
// catalogue scan); upgrade when the room's list reaches the world.
pub struct NetDecor;

impl dfo_ui_systems::decor::DecorState for NetDecor {
    fn tabs(&self) -> dfo_ui_systems::decor::DecorTabs {
        dfo_ui_systems::decor::DecorTabs::default()
    }
    fn rows(&self, _: dfo_ui_systems::decor::DecorMode) -> Vec<dfo_ui_systems::decor::DecorRow> {
        Vec::new()
    }
    fn side(&self, _: dfo_ui_systems::decor::DecorMode, _: usize) -> Option<dfo_ui_systems::decor::DecorSide> {
        None
    }
}

#[cfg(test)]
mod decor_tests {
    use super::*;

    #[test]
    fn a_deed_to_the_building_is_my_house() {
        let e = json!({"houses": [{"regionIndex": 0, "mapId": 7, "buildingKey": 42}]});
        assert!(house_owned_at(&e, 0, 7, 42));
        assert!(!house_owned_at(&e, 0, 7, 43));
        assert!(!house_owned_at(&json!({}), 0, 7, 42));
    }
}

/// The Wyrd Sister's window online (witchesHost.js shop -> wyrdDoor.js): the wares by the festival's law, its last day
/// by the wall clock.
// shortcut: festivalClient.js festivalState (the cakes, the wares held, given and taken), the worn badges and the
// day's finds are not read; upgrade when the account's festival read reaches the world.
pub struct NetWyrd;

impl dfo_ui_desk::wyrd::WyrdState for NetWyrd {
    fn held(&self) -> dfo_ui_desk::wyrd::Held {
        dfo_ui_desk::wyrd::Held::default()
    }
    fn worn(&self) -> dfo_ui_desk::wyrd::Worn {
        dfo_ui_desk::wyrd::Worn::default()
    }
    fn shut(&self) -> Option<String> {
        None
    }
    fn last_day(&self) -> String {
        let now =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        dfo_trades::festival::words::last_day_text(dfo_trades::festival::festival_at(now))
    }
    fn night(&self) -> bool {
        false
    }
    fn today(&self) -> Option<dfo_ui_desk::wyrd::Today> {
        None
    }
    fn name(&self, kind: &str, key: &str) -> String {
        let named = match kind {
            "title" => dfo_ui_social::badge::TITLES.iter().find(|t| t.key == key).map(|t| t.text),
            "aura" => dfo_ui_social::badge::aura(key).map(|a| a.0),
            _ => dfo_ui_social::profile_icons::icon_text(key),
        };
        named.unwrap_or(key).into()
    }
    fn card_lines(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}
