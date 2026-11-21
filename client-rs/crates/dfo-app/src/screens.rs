//! The classic screens over the world, opened as the JS opens them: src/ui/input.js's action table over the
//! player's bindings (Escape the pause window, F5 the character sheet, F6 the inventory, Backspace the spellbook, L
//! the logbook, N the notebook, M the automap, V the travel map, F the social pane's guild window), the pause
//! window's Controls the controls window. The title and the start menu follow the intro. What the world opens opens
//! when the source says so: a talk, a book, a shop or guild hall popup, a trade, the notice board's traders page,
//! the level-up rollout and a question (a [`Prompt`]), and each closes when the world ends it.
//!
//! Departure: F12 opens the settings screen; the JS reaches it through its enhanced front menu, which this client
//! does not have.
//!
//! While a screen is up it takes every key and click (the game's own input stops, as in the JS), the same key closes
//! it again, and what the player asks of the world (wear, drop, use, travel, ready a spell, answer a talk) goes to the
//! [`WorldSource`] as an [`Intent`]. The windows are dfo-ui's; they decide nothing and neither does this.

// pkg-screens: the full-screen widgets mounted on the world's word (death, blood, prison, loading, loot).
pub mod mounted;

use dfo_ui_cards::history::{HistoryAct, PlayerHistory};
use dfo_ui_panes::listpicker::{ListPicker, PickerAnswer};
use std::sync::LazyLock;

use dfo_assets::book::BookFile;
use dfo_intent::{
    Guild, GuildAsk, Hud, Intent, Item, LevelAsk, LevelUp, Place, Player, ShopAsk, ShopKind, Talk, Trade, TradeAsk,
    TradeKind, UiAsk, Vendor, VendorAsk, WorldSource,
};
use dfo_render::{wgpu, Gpu, SceneData};
use dfo_ui::automap::{draw_window_marked, AutomapChrome, Chrome, Drag, Marked, Phase, Side, Table, ViewMode};
use dfo_ui::automapcam::{marker_rad, DungeonCam, ExteriorCam, MapAct};
use dfo_ui::book::{layout_book_lines, BookIntent, BookReader};
use dfo_ui::charsheet::{CharSheet, CharSheetState, Rollout, SheetIntent, SkillRow};
use dfo_ui::controls::{ControlsIntent, ControlsWindow};
use dfo_ui::guild::{GuildIntent, GuildState, GuildWindow, LogoView, RanksView, ShopView, Ware};
use dfo_ui::hud::Art;
use dfo_ui::inventory::{InvIntent, InventoryState, InventoryWindow, ItemCell, Mode, Tab, TABS};
use dfo_ui::journal::{JournalIntent, JournalMode, JournalState, JournalToken, QuestJournal, TokenKind};
use dfo_ui::levelup::{AttrRow, LevelUpIntent, LevelUpState, LevelUpWindow};
use dfo_ui::menu::{PauseIntent, PauseState, PauseWindow, StartAction, StartWindow, TitleScreen};
use dfo_ui::msgbox::BoxRow;
use dfo_ui::native::{draw_backdrop, native_metrics, point_to_native, BLACK};
use dfo_ui::paperdoll::slot_at;
use dfo_ui::servicebox::{Answered, BoxAnswer, BoxKind, ServiceBox, ServiceBoxes};
use dfo_ui::settings::{SettingsIntent, SettingsState, SettingsWindow, Widget};
use dfo_ui::shops::{
    GuildPopupState, GuildServiceWindow, MerchantRepairWindow, MerchantServiceWindow, ShopIntent, ShopRows,
};
use dfo_ui::spellbook::{SpellIcons, SpellIntent, SpellRow, Spellbook};
use dfo_ui::talk::{ChoiceIntent, ChoiceOption, ChoiceWindow, TalkWindow};
use dfo_ui::trade::{TradeIntent, TradeMode, TradeState, TradeWindow};
use dfo_ui::travelmap::{Filters, TravelIntent, TravelMap};
use dfo_ui::vendor::{ago_text, left_text, Trader, VendorIntent, VendorLine, VendorState, VendorWindow};
use dfo_ui::{Quads, TexId};
use dfo_ui_world::extautomap;
use winit::keyboard::KeyCode;

use crate::bindings::{button_text, Bindings, Staged};
use crate::input::Button;
use crate::places::TownMap;
use crate::screenart::{ScreenArt, PLAN_H};
use crate::store::{self, Store};

/// src/systems/soundClips.js ButtonClick: the rollout plays it when a raise or a lower moved the pool.
pub const BUTTON_CLICK: u32 = 360;

/// A screen, by the name `--screen` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Menu,
    Pause,
    Inventory,
    Sheet,
    Travel,
    Automap,
    Logbook,
    Notebook,
    Spellbook,
    Book,
    Talk,
    Controls,
    Settings,
    Merchant,
    Repair,
    Hall,
    Trade,
    Guild,
    Vendor,
    LevelUp,
    Prompt,
    History,
}

impl Screen {
    pub const NAMES: [(&'static str, Screen); 23] = [
        ("title", Screen::Title),
        ("menu", Screen::Menu),
        ("pause", Screen::Pause),
        ("inventory", Screen::Inventory),
        ("charsheet", Screen::Sheet),
        ("travelmap", Screen::Travel),
        ("automap", Screen::Automap),
        ("journal", Screen::Logbook),
        ("notebook", Screen::Notebook),
        ("spellbook", Screen::Spellbook),
        ("book", Screen::Book),
        ("talk", Screen::Talk),
        ("controls", Screen::Controls),
        ("settings", Screen::Settings),
        ("merchant", Screen::Merchant),
        ("repair", Screen::Repair),
        ("hall", Screen::Hall),
        ("trade", Screen::Trade),
        ("guild", Screen::Guild),
        ("vendor", Screen::Vendor),
        ("levelup", Screen::LevelUp),
        ("prompt", Screen::Prompt),
        ("history", Screen::History),
    ];

    pub fn from_name(name: &str) -> Option<Screen> {
        Screen::NAMES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
    }
}

/// The actions that open a screen while none is up; each closes its own screen again.
pub const OPENERS: &[(&str, Screen)] = &[
    ("Escape", Screen::Pause),
    ("CharacterSheet", Screen::Sheet),
    ("Inventory", Screen::Inventory),
    ("CastSpell", Screen::Spellbook),
    ("LogBook", Screen::Logbook),
    ("NoteBook", Screen::Notebook),
    ("AutoMap", Screen::Automap),
    ("TravelMap", Screen::Travel),
    // F with no player in front opens the social pane; its guild tab is this window.
    ("SocialInteract", Screen::Guild),
];

/// The screen `code` opens through the bindings (F12 the settings, the client's own key).
pub fn opener(binds: &Bindings, code: KeyCode) -> Option<Screen> {
    if code == KeyCode::F12 {
        return Some(Screen::Settings);
    }
    let actions = binds.actions(Button::Key(code));
    OPENERS.iter().find(|(a, _)| actions.contains(a)).map(|(_, s)| *s)
}

/// The pause window reads and writes the same store keys as the JS's (src/ui/pauseWindow.js setValue).
impl PauseState for Store {
    fn sound_volume(&self) -> f64 {
        self.get("Controls/SoundVolume", "0.5").parse::<f64>().unwrap_or(0.5).clamp(0.0, 1.0)
    }
    fn music_volume(&self) -> f64 {
        self.get("Controls/MusicVolume", "0.5").parse::<f64>().unwrap_or(0.5).clamp(0.0, 1.0)
    }
    fn quality_level(&self) -> i32 {
        self.get("Video/QualityLevel", "5").parse().unwrap_or(5)
    }
    fn large_hud(&self) -> bool {
        self.get("GUI/LargeHUD", "False") == "True"
    }
    fn head_bobbing(&self) -> bool {
        self.get("Controls/HeadBobbing", "True") == "True"
    }
    fn version(&self) -> String {
        concat!("DFO Online ", env!("CARGO_PKG_VERSION")).into()
    }
}

fn ini_bool(on: bool) -> String {
    (if on { "True" } else { "False" }).into()
}

/// What the screens read from the world: the player, the HUD's values and the place.
pub struct Ctx<'a> {
    pub player: &'a Player,
    pub hud: Hud,
    pub place: Option<&'a Place>,
    /// The player's eye (metres) and yaw (radians): the automap's camera and marker.
    pub eye: [f32; 3],
    pub yaw: f32,
}

static NO_PLAYER: LazyLock<Player> = LazyLock::new(Player::default);
static NO_TRADE: LazyLock<Trade> = LazyLock::new(Trade::default);
static NO_GUILD: LazyLock<Guild> = LazyLock::new(Guild::default);
static NO_VENDOR: LazyLock<Vendor> = LazyLock::new(Vendor::default);
static NO_LEVEL: LazyLock<LevelUp> = LazyLock::new(LevelUp::default);

impl<'a> Ctx<'a> {
    pub fn of(source: &'a dyn WorldSource) -> Ctx<'a> {
        let view = source.view();
        Ctx {
            player: source.player().unwrap_or(&NO_PLAYER),
            hud: view.hud,
            place: view.place.as_ref(),
            eye: view.pose.eye,
            yaw: view.pose.yaw,
        }
    }
}

/// The bag's items an inventory tab lists, worn ones left out, in the player's order.
pub fn tab_items(p: &Player, tab: Tab) -> Vec<&Item> {
    let t = TABS.iter().position(|x| *x == tab).unwrap_or(0) as u8;
    p.items.iter().filter(|i| i.worn.is_none() && i.tab == t).collect()
}

/// The item worn in accessory slot `slot`.
pub fn worn_at(p: &Player, slot: usize) -> Option<&Item> {
    p.items.iter().find(|i| i.worn == Some(slot as u8))
}

/// An inventory press on an item as the request it makes. Equip takes off what is worn; Remove drops a bag item and
/// takes off a worn one; Info asks nothing (the panel shows it).
pub fn item_intent(item: &Item, mode: Mode) -> Option<Intent> {
    let (id, worn) = (item.id, item.worn.is_some());
    match mode {
        Mode::Info => None,
        Mode::Equip | Mode::Remove if worn => Some(Intent::Unequip { item: id }),
        Mode::Equip => Some(Intent::Equip { item: id }),
        Mode::Remove => Some(Intent::DropItem { item: id }),
        Mode::Use => Some(Intent::UseItem { item: id }),
    }
}

/// The spellbook's rows: a spell the player's magicka cannot pay is dimmed.
pub fn spell_rows(ctx: &Ctx) -> Vec<SpellRow> {
    let magicka = ctx.hud.magicka.0;
    let effect = |s: &dfo_intent::Spell, i: usize| s.effects.get(i).cloned().unwrap_or_default();
    ctx.player
        .spells
        .iter()
        .map(|s| SpellRow {
            name: s.name.clone(),
            cost: s.cost,
            dim: s.cost as f32 > magicka,
            effects: [effect(s, 0), effect(s, 1), effect(s, 2)],
            undeletable: None,
        })
        .collect()
}

/// The keys a talk's answers take: 1 to 9.
fn answer_code(i: usize) -> String {
    format!("Digit{}", i + 1)
}

fn talk_window(t: &Talk) -> Window {
    if t.options.is_empty() && t.lines.len() == 1 {
        return Window::Talk(TalkWindow { text: t.lines[0].clone() });
    }
    let options = t
        .options
        .iter()
        .enumerate()
        .map(|(i, o)| ChoiceOption { code: answer_code(i), label: format!("{} - {o}", i + 1) })
        .collect();
    Window::Choice(ChoiceWindow::new(t.lines.clone(), options))
}

/// BAY-OWN: the classic travel map's pages are the Bay's; past it the player has no pixel on them.
fn bay_pixel(place: Option<&Place>) -> Option<(i32, i32)> {
    place.and_then(Place::pixel).filter(|&(x, y)| dfo_terrain::in_bay(x, y))
}

pub fn trade_mode(k: TradeKind) -> TradeMode {
    match k {
        TradeKind::Buy => TradeMode::Buy,
        TradeKind::Sell => TradeMode::Sell,
        TradeKind::SellMagic => TradeMode::SellMagic,
        TradeKind::Repair => TradeMode::Repair,
        TradeKind::Identify => TradeMode::Identify,
    }
}

/// A shop popup's press as the request it makes.
fn shop_ask(i: &ShopIntent) -> Option<ShopAsk> {
    Some(match i {
        ShopIntent::Talk => ShopAsk::Talk,
        ShopIntent::Service => ShopAsk::Service,
        ShopIntent::Repair => ShopAsk::Repair,
        ShopIntent::Sell => ShopAsk::Sell,
        ShopIntent::Portal => ShopAsk::Portal,
        ShopIntent::Wardrobe => ShopAsk::Wardrobe,
        ShopIntent::Join => ShopAsk::Join,
        ShopIntent::Reforge => ShopAsk::Reforge,
        ShopIntent::Lift => ShopAsk::Lift,
        ShopIntent::HealCurse => ShopAsk::HealCurse,
        ShopIntent::Exit => ShopAsk::Exit,
        ShopIntent::None | ShopIntent::Box(_) => return None,
    })
}

/// The door the world opens the travel map at for a teleport (world.js openTeleportMap, portalStoneHost.js).
pub const TELEPORT_MAP_DOOR: &str = "teleportmap";

/// The screen the world has open, the most pressing first: a question, a trade, a talk, the rollout, a shop popup,
/// the traders page.
fn world_screen(p: &Player) -> Option<Screen> {
    if p.prompt.is_some() {
        return Some(Screen::Prompt);
    }
    // the guild's teleport service and a portal stone open the travel map armed (world.js openTeleportMap)
    if p.door.as_deref() == Some(TELEPORT_MAP_DOOR) {
        return Some(Screen::Travel);
    }
    if p.trade.is_some() {
        return Some(Screen::Trade);
    }
    if p.talk.is_some() {
        return Some(Screen::Talk);
    }
    if p.level_up.is_some() {
        return Some(Screen::LevelUp);
    }
    if let Some(shop) = &p.shop {
        return Some(match shop.kind {
            ShopKind::Merchant { .. } => Screen::Merchant,
            ShopKind::Repair => Screen::Repair,
            ShopKind::Hall { .. } => Screen::Hall,
        });
    }
    p.vendor.is_some().then_some(Screen::Vendor)
}

fn worldly(s: Screen) -> bool {
    matches!(
        s,
        Screen::Prompt
            | Screen::Trade
            | Screen::Talk
            | Screen::LevelUp
            | Screen::Merchant
            | Screen::Repair
            | Screen::Hall
            | Screen::Vendor
    )
}

/// The character a key types into a box's field (`e.key` for the keys a name or a search takes).
pub fn typed(code: &str, shift: bool) -> Option<char> {
    let c = match code {
        "Space" => ' ',
        "Minus" => '-',
        "Period" => '.',
        "Comma" => ',',
        "Quote" => '\'',
        _ => {
            let c = code.strip_prefix("Key").or_else(|| code.strip_prefix("Digit"))?;
            let mut it = c.chars();
            let (Some(c), None) = (it.next(), it.next()) else { return None };
            c
        }
    };
    Some(if shift { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() })
}

/// The town map's or the dungeon map's camera.
enum Cam {
    Town(ExteriorCam),
    Dungeon(DungeonCam),
}

/// The automap's chrome and camera, and a town map's frame.
struct MapView {
    chrome: AutomapChrome,
    cam: Cam,
    frame: Option<MapFrame>,
}

/// Metres one town map pixel spans: an RMB block's side over its 64 automap pixels.
const MAP_PX_METRES: f64 = dfo_scene::build::RMB_SIDE / 64.0;

/// A town map's frame: block (0, 0)'s corner (x, z metres) and the layout's size in its pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MapFrame {
    origin: [f64; 2],
    size: (f64, f64),
}

impl MapFrame {
    fn of(t: &TownMap) -> MapFrame {
        let size = (t.width as f64 * 64.0, t.height as f64 * 64.0);
        MapFrame { origin: [t.origin[0] as f64, t.origin[1] as f64], size }
    }

    /// The eye in the town map's frame: layout pixels about the layout's centre, as DFU's camera sees it.
    fn at(&self, e: [f64; 3]) -> (f64, f64) {
        let f = |v: f64, o: f64, side: f64| (v - o) / MAP_PX_METRES - side / 2.0;
        (f(e[0], self.origin[0], self.size.0), f(e[2], self.origin[1], self.size.1))
    }
}

enum Window {
    Title(TitleScreen),
    Menu(StartWindow),
    Pause(PauseWindow),
    Inventory(InventoryWindow),
    Sheet(CharSheet),
    Travel(TravelMap),
    Automap(Box<MapView>),
    Journal(QuestJournal),
    Spellbook(Spellbook),
    Book(BookReader),
    Talk(TalkWindow),
    Choice(ChoiceWindow),
    /// The Controls window, its staged bindings, and its mouse or joystick popup when one is up.
    Controls(Box<ControlsWindow>, Staged, Option<crate::panels::controls_pop::Pop>),
    Settings(SettingsWindow),
    Merchant(MerchantServiceWindow),
    Repair(MerchantRepairWindow),
    Hall(Box<GuildServiceWindow>),
    Trade(Box<TradeWindow>),
    Guild(GuildWindow),
    Vendor(VendorWindow),
    LevelUp(LevelUpWindow),
    /// The character's back story (src/ui/playerHistory.js), opened from the sheet's History button.
    History(PlayerHistory),
    /// The world's question: the screens' box over nothing else.
    Prompt,
}

/// What an answer in the screens' box is for.
#[derive(Clone, Debug, PartialEq)]
enum Ask {
    /// The world's [`Prompt`] by its id.
    World(u32),
    TradeConfirm,
    RenameRank(usize),
    VendorQuery,
    /// A settings row's text or colour.
    Edit(&'static str),
    /// A note: any press closes it.
    Note,
    /// The character sheet's name field (charsheet.js:_showName).
    SheetName,
    /// The travel map's find field (travelMapWindow.js:_openFindBox).
    TravelFind,
    /// The spellbook's rename field for spell `i` (spellbookWindow.js:_rename).
    SpellRename(usize),
    /// The journal's note field, added at entry `at` (questJournal.js:_enterNote).
    JournalNote(i32),
    /// The inventory's gold to drop (nativeInventory.js _dropGold).
    DropGold,
    /// charsheet.js _masterSkillsPrompt: master skill `id`? (Yes: the realm's `master` act).
    Master(u32),
}

/// A DFO window's request as a [`UiAsk`] intent: the client asks, the server decides.
fn ui_ask(screen: &str, verb: &str, args: Vec<String>) -> Intent {
    Intent::Ui(UiAsk { screen: screen.into(), verb: verb.into(), args })
}

/// One input as a window takes it: a key's down edge (`code` the JS's `e.code`), a press at native pixels (None off
/// the 320x200 frame), or the wheel.
#[derive(Clone, Copy)]
enum Ev<'a> {
    Key {
        code: &'a str,
        repeat: bool,
        toggle: bool,
    },
    Click {
        at: Option<(f64, f64)>,
        right: bool,
    },
    /// A press let go (the automap's holds and drags).
    Release {
        at: Option<(f64, f64)>,
        right: bool,
    },
    Wheel(f64),
}

/// What a window's answer asks of the screens.
enum Act {
    None,
    Close,
    Open(Screen),
    Send(Intent),
    SendClose(Intent),
    Info(Option<u64>),
    Settings,
    Quit,
    /// Ask in the screens' box.
    Ask(Ask, Vec<String>, BoxKind),
    /// The world's screen was closed here: it does not open again until the world ends it.
    Dismiss(Intent),
}

/// The screen states the player sees through, and the window up, if any.
pub struct Screens {
    open: Option<(Screen, Window)>,
    /// The chapter's roll is up as a book (chapterRoll.js): its close tells the door.
    roll_up: bool,
    /// travelMapWindow.js `teleportationTravel`: the map open now was armed for a teleport (activateTeleportationTravel),
    /// one visit only.
    teleport_arm: bool,
    /// The armed map's pick, for the client to open the teleport popup over it (teleportPopUp.js).
    pub teleport_open: Option<String>,
    pub art: Option<ScreenArt>,
    /// The player's settings and bindings, kept on this computer.
    pub store: Store,
    pub bindings: Bindings,
    /// A setting changed: the client applies them.
    pub settings_changed: bool,
    /// UI sounds to play (DAGGER.SND ids).
    pub sounds: Vec<u32>,
    /// The popups' sounds, for the client's cue bus.
    pub cues: crate::sound::CueBus,
    /// A settings row asked for the Overhauls pane (a DFO window the host opens).
    pub overhauls: bool,
    pub save_row: bool, // pkg-panels-open
    /// The mastery the sheet's M offered last (charsheet.js `_masteryPick`): a second M offers the next.
    mastery_pick: usize,
    /// The start menu's New Game asked for character creation (startWindow.js newGame: chargen follows).
    pub chargen_row: bool,
    /// The start menu's Exit: the window closes.
    pub quit: bool,
    /// What the screens asked of the world, for the next tick.
    pub intents: Vec<Intent>,
    /// The talk last opened (or closed), so one talk opens once.
    talk_seen: Option<Talk>,
    /// The item the inventory's info panel shows.
    info: Option<u64>,
    /// The window's size at the last draw, for clicks.
    size: (f64, f64),
    clock: f64,
    /// The guild's logo: its id, its file's bytes until drawn, and its picture once uploaded.
    logo: Option<(String, Vec<u8>, Option<Art>)>,
    /// The list picker over the travel map (listPicker.js ListPickerWindow), and the names it picks from.
    list: Option<ListPicker>,
    /// The automap's top view is made at its next draw.
    plan_due: bool,
    /// pkg-dungeon: the dungeon meshes the automap reveal has seen, for the classic window's plan (None outside).
    pub dungeon_seen: Option<std::collections::HashSet<usize>>,
    /// The town map's view mode: it outlives a close, as the JS window's module-scope mode does.
    map_mode: ViewMode,
    /// The town map's background a hotkey picked (`extautomap::BACKGROUND_NAMES`), kept across closes as the JS's
    /// module-scope `_background` is; `None` keeps the window's own fill.
    ext_background: Option<&'static str>,
    /// The town the player stands in, for the town map.
    town: Option<TownMap>,
    /// The questions and fields over the window up, and what each answer is for.
    boxes: ServiceBoxes,
    asks: Vec<(u32, Ask)>,
    next_box: u32,
    /// The world's screen the player closed, until the world ends it; and the world's question last asked.
    dismissed: Option<Screen>,
    asked: Option<u32>,
    /// Shift is held (a coarse settings step, a capital typed).
    shift: bool,
    /// Ctrl and Alt are down, and the keys held while the town map is up (its held hotkeys act every frame).
    ctrl: bool,
    alt: bool,
    held: Vec<String>,
    /// The rollout's pool when a raise or lower went: its sound plays when the pool moves.
    pool_was: Option<i32>,
    /// The window host whose keyed box is up ([`Screens::stand_box`]): a pick goes to it, not to the world's talk.
    host_box: Option<&'static str>,
}

/// The player's data as dfo-ui's windows read it.
struct Shows<'a> {
    ctx: &'a Ctx<'a>,
    art: &'a ScreenArt,
    info: Option<u64>,
    /// The guild's logo picture once uploaded.
    logo: Option<Art>,
}

impl Shows<'_> {
    fn icon(&self, item: &Item) -> Option<Art> {
        self.art
            .icons
            .get(&crate::itemart::key(crate::itemart::identity(self.ctx.player), item))
            .copied()
            .flatten()
            .map(|a| a.0)
    }
    fn cell(&self, item: &Item) -> ItemCell {
        ItemCell { icon: self.icon(item), background: None, stack: item.stack }
    }
    fn trade(&self) -> &Trade {
        self.ctx.player.trade.as_ref().unwrap_or(&NO_TRADE)
    }
    fn guild(&self) -> &Guild {
        self.ctx.player.guild.as_ref().unwrap_or(&NO_GUILD)
    }
    fn vendor(&self) -> &Vendor {
        self.ctx.player.vendor.as_ref().unwrap_or(&NO_VENDOR)
    }
    fn level(&self) -> &LevelUp {
        self.ctx.player.level_up.as_ref().unwrap_or(&NO_LEVEL)
    }
    /// The hall popup's fields: (member, service, its key, reforge, lift, heal curse).
    fn hall(&self) -> (bool, String, Option<char>, bool, bool, bool) {
        match self.ctx.player.shop.as_ref().map(|s| &s.kind) {
            Some(ShopKind::Hall { member, service, key, reforge, lift, heal_curse }) => {
                (*member, service.clone(), *key, *reforge, *lift, *heal_curse)
            }
            _ => (false, String::new(), None, false, false, false),
        }
    }
}

impl TradeState for Shows<'_> {
    fn mode(&self) -> TradeMode {
        trade_mode(self.trade().mode)
    }
    fn local_items(&self, tab: Tab) -> Vec<ItemCell> {
        tab_items(self.ctx.player, tab).into_iter().map(|i| self.cell(i)).collect()
    }
    fn remote_items(&self) -> Vec<ItemCell> {
        self.trade().remote.iter().map(|i| self.cell(i)).collect()
    }
    fn repair_label(&self, index: usize) -> Option<String> {
        self.trade().repair.get(index).cloned()
    }
    fn cost(&self) -> i64 {
        self.trade().cost
    }
    fn gold(&self) -> i64 {
        self.ctx.player.gold
    }
    fn local_target(&self) -> (Option<Art>, String) {
        InventoryState::local_target(self)
    }
    fn remote_target(&self) -> (Option<Art>, String) {
        (None, String::new())
    }
}

impl GuildPopupState for Shows<'_> {
    fn member(&self) -> bool {
        self.hall().0
    }
    fn service_label(&self) -> String {
        self.hall().1
    }
    fn service_key(&self) -> Option<char> {
        self.hall().2
    }
    fn reforge(&self) -> bool {
        self.hall().3
    }
    fn lift(&self) -> bool {
        self.hall().4
    }
    fn heal_curse(&self) -> bool {
        self.hall().5
    }
}

impl GuildState for Shows<'_> {
    fn guild_name(&self) -> String {
        self.guild().name.clone()
    }
    fn shop(&self) -> Result<ShopView, String> {
        let g = self.guild();
        if let Some(e) = &g.shop_error {
            return Err(e.clone());
        }
        let ware = |w: &dfo_intent::GuildWare| Ware {
            key: w.key.clone(),
            name: w.name.clone(),
            for_hall: w.for_hall,
            state: w.state.clone(),
            price: w.price.clone(),
            held: w.held,
            why: w.why.clone(),
        };
        Ok(ShopView {
            open: g.shop_open,
            marks: g.marks,
            guild_marks: g.guild_marks,
            wares: g.wares.iter().map(ware).collect(),
        })
    }
    fn ranks(&self) -> RanksView {
        let g = self.guild();
        RanksView {
            names: g.rank_names.clone(),
            counts: g.rank_counts.clone(),
            master: g.master,
            powers: g.powers.clone(),
            can_add: g.can_add_rank,
            can_remove: g.can_remove_rank,
        }
    }
    fn requests(&self) -> (Vec<String>, bool) {
        (self.guild().requests.clone(), self.guild().can_answer)
    }
    fn logo(&self) -> LogoView {
        let g = self.guild();
        LogoView {
            state: g.logo_state.clone(),
            can_send: g.logo_send,
            can_withdraw: g.logo_withdraw,
            can_take_down: g.logo_take_down,
            picture: self.logo,
        }
    }
    fn foot(&self) -> String {
        self.guild().foot.clone()
    }
}

impl VendorState for Shows<'_> {
    fn traders(&self) -> Result<Vec<Trader>, String> {
        let v = self.vendor();
        if let Some(e) = &v.error {
            return Err(e.clone());
        }
        let line = |p: &dfo_intent::VendorPiece| VendorLine {
            name: p.name.clone(),
            meta: format!("{} gold - {}", p.price, left_text(p.at, v.now)),
        };
        Ok(v.traders
            .iter()
            .map(|t| Trader { town: t.town.clone(), pieces: t.pieces.iter().map(line).collect() })
            .collect())
    }
    fn sold(&self) -> Vec<VendorLine> {
        let v = self.vendor();
        let line = |p: &dfo_intent::VendorPiece| VendorLine {
            name: p.name.clone(),
            meta: format!("you got {} gold - {}", p.price, ago_text(p.at, v.now)),
        };
        v.sold.iter().map(line).collect()
    }
    fn takings(&self) -> (String, bool) {
        let n = self.vendor().takings;
        (format!("Takings waiting: {n} gold"), n > 0)
    }
    fn search(&self) -> (String, String, Vec<(VendorLine, bool)>) {
        let v = self.vendor();
        let hit = |(p, at, way): &(dfo_intent::VendorPiece, String, bool)| {
            (VendorLine { name: p.name.clone(), meta: format!("{at} - {} gold", p.price) }, *way)
        };
        (v.query.clone(), v.region.clone(), v.hits.iter().map(hit).collect())
    }
    fn waypoint(&self) -> Option<String> {
        self.vendor().waypoint.clone()
    }
}

impl LevelUpState for Shows<'_> {
    fn crown(&self) -> String {
        self.level().crown.clone()
    }
    fn rows(&self) -> Vec<AttrRow> {
        let row = |r: &dfo_intent::LevelRow| AttrRow {
            label: r.label.clone(),
            value: r.value,
            live: r.live,
            delta: r.delta,
            can_raise: r.can_raise,
            can_lower: r.can_lower,
            capped: r.capped,
        };
        self.level().rows.iter().map(row).collect()
    }
    fn pool(&self) -> i32 {
        self.level().pool
    }
    fn all_maxed(&self) -> bool {
        self.level().all_maxed
    }
    fn vitals(&self) -> Vec<(String, String)> {
        self.level().vitals.clone()
    }
    fn ribbon(&self) -> Vec<String> {
        self.level().ribbon.clone()
    }
}

impl CharSheetState for Shows<'_> {
    fn name(&self) -> String {
        self.ctx.player.name.clone()
    }
    fn race(&self) -> String {
        self.ctx.player.race.clone()
    }
    fn class_name(&self) -> String {
        self.ctx.player.class.clone()
    }
    fn level(&self) -> i32 {
        self.ctx.player.level
    }
    fn gold(&self) -> i64 {
        self.ctx.player.gold
    }
    fn fatigue(&self) -> (i32, i32) {
        (self.ctx.hud.fatigue.0 as i32, self.ctx.hud.fatigue.1 as i32)
    }
    fn health(&self) -> (i32, i32) {
        (self.ctx.hud.health.0 as i32, self.ctx.hud.health.1 as i32)
    }
    fn encumbrance(&self) -> (i32, i32) {
        self.ctx.player.encumbrance
    }
    fn stats(&self) -> [(i32, i32); 8] {
        self.ctx.player.stats
    }
    fn doll(&self) -> Option<TexId> {
        self.art.doll
    }
    fn skills(&self, page: usize) -> Vec<SkillRow> {
        let rows = self.ctx.player.skills.iter().filter(|s| s.page as usize == page);
        rows.map(|s| SkillRow { name: s.name.clone(), value: s.value, recently_increased: false, mastered: s.mastered })
            .collect()
    }
    // shortcut: no rollout on the sheet (the level-up window owns it); online Master Skills is always on, so its row
    // is the OK box, never the offline switch.
    /// charsheet.js skill dialog: a page listing Hand-to-Hand ends on its damage (`hthDamageFormatString`,
    /// CalculateHandToHandMin/MaxDamage of the live value).
    fn hand_to_hand(&self, page: usize) -> Option<String> {
        use dfo_combat::damage::stock::{hand_to_hand_max_damage, hand_to_hand_min_damage};
        let name = dfo_sheet::skills::SKILL_NAMES_EN
            [dfo_sheet::skills::SKILL_KEYS.iter().position(|k| *k == "HandToHand").unwrap_or(0)];
        let s = self.ctx.player.skills.iter().find(|s| s.page as usize == page && s.name == name)?;
        let v = f64::from(s.value);
        Some(format!("{name} dmg: {}-{}", hand_to_hand_min_damage(v), hand_to_hand_max_damage(v)))
    }
    fn skill_footer(&self, page: usize) -> Vec<(char, String)> {
        let row = page.checked_sub(1).and_then(|i| self.ctx.player.master_rows.get(i));
        row.map(|(w, _)| vec![('M', w.clone())]).unwrap_or_default()
    }
    fn rollout(&self) -> Option<Rollout> {
        None
    }
}

impl InventoryState for Shows<'_> {
    fn local_items(&self, tab: Tab) -> Vec<ItemCell> {
        let items = tab_items(self.ctx.player, tab);
        items.into_iter().map(|i| ItemCell { icon: self.icon(i), background: None, stack: i.stack }).collect()
    }
    fn remote_items(&self) -> Vec<ItemCell> {
        let wagon = self.ctx.player.wagon.as_deref().unwrap_or(&[]);
        wagon.iter().map(|i| ItemCell { icon: self.icon(i), background: None, stack: i.stack }).collect()
    }
    fn using_wagon(&self) -> bool {
        self.ctx.player.wagon.is_some()
    }
    fn doll(&self) -> Option<TexId> {
        self.art.doll
    }
    fn armor_labels(&self) -> Option<[i32; 7]> {
        self.ctx.player.armour
    }
    fn accessory(&self, slot: usize) -> Option<Art> {
        worn_at(self.ctx.player, slot).and_then(|i| self.icon(i))
    }
    fn local_target(&self) -> (Option<Art>, String) {
        (self.art.container, target_weight_text(carried_kg(self.ctx.player), self.ctx.player.encumbrance.1))
    }
    /// The ground pile's picture, unlabelled: what a pack with nothing else open drops on (`CONTAINER_IMAGES.Ground`).
    fn remote_target(&self) -> (Option<Art>, String) {
        (self.art.ground, String::new())
    }
    fn info_rows(&self) -> Option<Vec<String>> {
        let item = self.info.and_then(|id| self.ctx.player.items.iter().find(|i| i.id == id));
        Some(item.map_or_else(Vec::new, |i| vec![i.name.clone(), format!("Weight: {:.1} kg", i.weight)]))
    }
}

impl JournalState for Shows<'_> {
    fn entries(&self, mode: JournalMode) -> Vec<Vec<JournalToken>> {
        let entries = match mode {
            JournalMode::ActiveQuests => &self.ctx.player.quests,
            JournalMode::Notebook => &self.ctx.player.notes,
            JournalMode::FinishedQuests => &self.ctx.player.finished,
            // notebook.js: the messages are the unsaved ring (`messages`, never in the save), empty after a load;
            // shortcut: online the quest machine's messages do not reach the ring yet.
            JournalMode::Messages => return Vec::new(),
        };
        let token = |l: &String| JournalToken { kind: TokenKind::Text, text: l.clone() };
        entries.iter().map(|e| e.iter().map(token).collect()).collect()
    }
}

impl Screens {
    /// The town the player now stands in (None out of town or inside), for the town map.
    pub fn set_town(&mut self, town: Option<TownMap>) {
        self.town = town;
    }

    /// The screens over `art`, with the settings and bindings kept in `config` (None keeps nothing past this run).
    pub fn new(art: Option<ScreenArt>, config: Option<&std::path::Path>) -> Screens {
        Screens {
            open: None,
            teleport_arm: false,
            teleport_open: None,
            art,
            store: Store::open(config),
            bindings: Bindings::open(config),
            settings_changed: false,
            sounds: Vec::new(),
            cues: crate::sound::CueBus::default(),
            overhauls: false,
            save_row: false, // pkg-panels-open
            mastery_pick: usize::MAX,
            chargen_row: false,
            quit: false,
            intents: Vec::new(),
            talk_seen: None,
            info: None,
            size: (1.0, 1.0),
            clock: 0.0,
            logo: None,
            roll_up: false,
            list: None,
            plan_due: false,
            dungeon_seen: None,
            map_mode: ViewMode::Original,
            ext_background: None,
            town: None,
            boxes: ServiceBoxes::default(),
            asks: Vec::new(),
            next_box: 0,
            dismissed: None,
            asked: None,
            shift: false,
            ctrl: false,
            alt: false,
            held: Vec::new(),
            pool_was: None,
            host_box: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn shown(&self) -> Option<Screen> {
        self.open.as_ref().map(|(s, _)| *s)
    }

    /// The screen up goes to its Enhanced twin: it closes with no word to the world, and a world screen is held as
    /// dismissed, so the world does not open it again while the twin stands for it.
    pub fn hand_over(&mut self) -> Option<Screen> {
        let s = self.shown()?;
        if worldly(s) {
            self.dismissed = Some(s);
        }
        self.close();
        Some(s)
    }

    /// The Controls window's mouse (or, `joy`, joystick) popup put up, as its ADVANCED or JOYSTICK press does.
    pub fn controls_pop(&mut self, joy: bool) {
        use crate::panels::controls_pop::Pop;
        if let Some((_, Window::Controls(_, _, p))) = &mut self.open {
            *p = Some(if joy { Pop::joy(&self.store) } else { Pop::mouse(&self.store) });
        }
    }

    /// Open `screen` over whatever is up; false when it cannot show (no ARENA2, no state for it in the world, a book
    /// named by [`Screens::open_book`] only).
    pub fn open(&mut self, screen: Screen, ctx: &Ctx) -> bool {
        let Some(art) = self.art.as_mut() else { return false };
        let p = ctx.player;
        let w = match screen {
            Screen::Title => Window::Title(TitleScreen { art: Some(art.title) }),
            Screen::Menu => Window::Menu(StartWindow { art: Some(art.menu) }),
            Screen::Pause => Window::Pause(PauseWindow::new(art.pause)),
            Screen::Inventory => Window::Inventory(InventoryWindow::default()),
            Screen::Sheet => Window::Sheet(CharSheet::default()),
            Screen::Travel => match art.open_world(bay_pixel(ctx.place), crate::screenart::bay_marks(&p.map_marks)) {
                Ok(w) => {
                    // pkg-screens: travelMapWindow.js:checkLocationDiscovered, online the save's discovery set.
                    w.known = p.discovered.clone().map(|v| v.into_iter().collect());
                    self.teleport_arm = p.door.as_deref() == Some(TELEPORT_MAP_DOOR);
                    Window::Travel(TravelMap::new(Filters::default()))
                }
                Err(e) => {
                    eprintln!("dfo-app: no travel map ({e})");
                    return false;
                }
            },
            Screen::Automap => {
                self.plan_due = true;
                let inside = matches!(ctx.place, Some(Place::Dungeon { .. } | Place::Interior { .. }));
                let e = ctx.eye.map(f64::from);
                let frame = self.town.as_ref().filter(|_| !inside).map(MapFrame::of);
                let (table, cam) = if inside {
                    (Table::Dungeon, Cam::Dungeon(DungeonCam::new(e)))
                } else {
                    let zoom = self.store.get("Map/ExteriorMapDefaultZoomLevel", "8").parse().unwrap_or(8.0);
                    let at = frame.map_or((e[0], e[2]), |f| f.at(e));
                    (Table::Exterior, Cam::Town(ExteriorCam::new(f64::clamp(zoom, 4.0, 31.0), at)))
                };
                Window::Automap(Box::new(MapView { chrome: AutomapChrome::new(table), cam, frame }))
            }
            Screen::Logbook => Window::Journal(QuestJournal::new(JournalMode::ActiveQuests)),
            Screen::Notebook => Window::Journal(QuestJournal::new(JournalMode::Notebook)),
            // charSheetNav.js `history: () => new PlayerHistoryWindow(entity)`: the back story the save carries
            Screen::History => Window::History(PlayerHistory::new(p.history.clone())),
            Screen::Spellbook => Window::Spellbook(Spellbook::new(false, &spell_rows(ctx))),
            Screen::Book => return false,
            Screen::Talk => match &p.talk {
                Some(t) => {
                    self.talk_seen = Some(t.clone());
                    talk_window(t)
                }
                None => return false,
            },
            Screen::Controls => {
                let (base, mlook) = art.controls;
                Window::Controls(Box::new(ControlsWindow::new(base, mlook)), Staged::new(&self.bindings), None)
            }
            Screen::Settings => Window::Settings(SettingsWindow::default()),
            Screen::Merchant | Screen::Repair | Screen::Hall => {
                let Some(shop) = &p.shop else { return false };
                let rows = ShopRows { portal: shop.portal.clone(), wardrobe: shop.wardrobe.clone() };
                match (&shop.kind, screen) {
                    (ShopKind::Merchant { service }, Screen::Merchant) => Window::Merchant(MerchantServiceWindow {
                        art: Some(art.shop.merchant),
                        label: service.clone(),
                        rows,
                    }),
                    (ShopKind::Repair, Screen::Repair) => {
                        Window::Repair(MerchantRepairWindow { art: art.shop.repair, rows })
                    }
                    (ShopKind::Hall { .. }, Screen::Hall) => Window::Hall(Box::new(GuildServiceWindow {
                        art: art.shop.guild,
                        member_art: art.shop.guild_member,
                        boxes: ServiceBoxes::default(),
                    })),
                    _ => return false,
                }
            }
            Screen::Trade => match &p.trade {
                Some(t) => Window::Trade(Box::new(TradeWindow::new(trade_mode(t.mode)))),
                None => return false,
            },
            Screen::Guild if p.guild.is_some() => Window::Guild(GuildWindow::default()),
            Screen::Vendor if p.vendor.is_some() => Window::Vendor(VendorWindow::default()),
            Screen::LevelUp if p.level_up.is_some() => Window::LevelUp(LevelUpWindow::default()),
            Screen::Prompt if p.prompt.is_some() => Window::Prompt,
            Screen::Guild | Screen::Vendor | Screen::LevelUp | Screen::Prompt => return false,
        };
        self.open = Some((screen, w));
        self.info = None;
        self.host_box = None;
        true
    }

    /// Stand a window host's keyed box (the JS's `townTalk.showOverlay(new ChoiceWindow(...))`) while nothing is up;
    /// a pick is sent as the host's press ([`crate::hosts::windows::ask`] with the key code as the verb), Escape shuts
    /// it. False when a window is up or there is no art to draw it.
    pub fn stand_box(&mut self, b: &crate::hosts::windows::HostBox) -> bool {
        if self.is_open() || self.art.is_none() {
            return false;
        }
        let options = b.options.iter().map(|(code, label)| ChoiceOption { code: code.clone(), label: label.clone() });
        self.open = Some((Screen::Talk, Window::Choice(ChoiceWindow::new(b.lines.clone(), options.collect()))));
        self.host_box = Some(b.screen);
        true
    }

    /// Open the reader on a classic book from ARENA2's books folder.
    pub fn open_book(&mut self, name: &str) -> Result<(), String> {
        let art = self.art.as_ref().ok_or("no screen art")?;
        let bytes = art.read_book(name)?;
        let book = BookFile::load(&bytes).map_err(|e| e.to_string())?;
        let reader = BookReader::new(layout_book_lines(&book), &|n| art.book_font(n));
        self.open = Some((Screen::Book, Window::Book(reader)));
        Ok(())
    }

    /// chapterRoll.js: the `chapterroll` door's roll (title, then its lines) as a one-page book in the reader
    /// (chapterRollTokens: the title centred in the title face, each line left with a blank after), and its close told
    /// to the door as the shown-page panel's was.
    pub fn roll_door(&mut self, door: Option<&str>, rows: &[String]) -> Option<dfo_intent::Intent> {
        let at = door == Some(crate::screens::mounted::doors::CHAPTER_ROLL_DOOR);
        let book = matches!(self.open, Some((Screen::Book, _)));
        match (at, self.roll_up) {
            (true, false) if !self.is_open() => {
                let art = self.art.as_ref()?;
                let lines = roll_lines(rows);
                self.open = Some((Screen::Book, Window::Book(BookReader::new(lines, &|n| art.book_font(n)))));
                self.roll_up = true;
                None
            }
            (true, true) if !book => {
                self.roll_up = false;
                Some(crate::panels::ask_named(crate::screens::mounted::doors::CHAPTER_ROLL_DOOR, "Close", Vec::new()))
            }
            (false, true) => {
                self.roll_up = false;
                if book {
                    self.close();
                }
                None
            }
            _ => None,
        }
    }

    /// The list picker's names, taken for its Enhanced twin (listPicker.js: under Enhanced Plus the list is
    /// enhancedPicker.js's window).
    pub fn take_list(&mut self) -> Option<Vec<String>> {
        self.list.take().map(|l| l.items)
    }

    /// A name picked from the list, found on the travel map (travelMapWindow.js findLocation).
    pub fn find_place(&mut self, name: &str) {
        self.travel_find(name);
    }

    /// The guild logo's file, read from the service (guildArmsBook.js guildLogoSrc).
    pub fn set_logo(&mut self, id: String, bytes: Vec<u8>) {
        self.logo = Some((id, bytes, None));
    }

    /// The classic reader's lines while a book is up.
    pub fn book_lines(&self) -> Option<Vec<dfo_ui::book::BookLine>> {
        match &self.open {
            Some((_, Window::Book(r))) => Some(r.lines.clone()),
            _ => None,
        }
    }

    fn close(&mut self) {
        self.open = None;
        self.host_box = None;
        self.list = None;
    }

    /// A box over the window up, answered into `ask`.
    fn ask(&mut self, ask: Ask, rows: Vec<String>, kind: BoxKind) {
        self.next_box += 1;
        let id = self.next_box;
        let rows = rows.into_iter().map(BoxRow::centred).collect();
        self.boxes.push_behind(ServiceBox { id, rows, kind, own_escape: false });
        self.asks.push((id, ask));
    }

    /// The world dropped or replaced its question: its box goes unanswered, and the Prompt window with it.
    fn withdraw_questions(&mut self) {
        let gone: Vec<u32> = self.asks.iter().filter(|(_, a)| matches!(a, Ask::World(_))).map(|(id, _)| *id).collect();
        self.asks.retain(|(id, _)| !gone.contains(id));
        self.boxes.boxes.retain(|b| !gone.contains(&b.id));
        if self.boxes.done() && self.shown() == Some(Screen::Prompt) {
            self.close();
        }
    }

    /// The list picker answered: a pick finds the place on the map (travelMapWindow.js findLocation), a cancel closes it.
    fn picked(&mut self, a: PickerAnswer) {
        let Some(l) = self.list.take() else { return };
        if let PickerAnswer::Pick(i) = a {
            if let Some(name) = l.items.get(i) {
                self.travel_find(name);
            }
        }
    }

    /// A box was answered: its request goes to the world, or its value to the store.
    fn answered(&mut self, a: Answered) {
        self.boxes.advance(Vec::new());
        let Some(at) = self.asks.iter().position(|(id, _)| *id == a.id) else { return };
        let (_, ask) = self.asks.remove(at);
        let yes = matches!(a.answer, BoxAnswer::Yes | BoxAnswer::Click);
        match (ask, a.answer) {
            (Ask::World(id), _) => self.intents.push(Intent::Answer { id, yes }),
            (Ask::TradeConfirm, _) if yes => self.intents.push(Intent::Trade(TradeAsk::Confirm)),
            (Ask::DropGold, BoxAnswer::Input(n)) => self.intents.push(ui_ask("inventory", "dropGold", vec![n])),
            (Ask::Master(id), _) if yes => self.intents.push(ui_ask("sheet", "master", vec![id.to_string()])),
            (Ask::RenameRank(rank), BoxAnswer::Input(name)) => {
                self.intents.push(Intent::Guild(GuildAsk::RenameRank { rank, name }))
            }
            // charsheet.js:_showName: a non-empty name only.
            (Ask::SheetName, BoxAnswer::Input(name)) if !name.is_empty() => {
                self.intents.push(ui_ask("sheet", "rename", vec![name]))
            }
            (Ask::VendorQuery, BoxAnswer::Input(q)) => self.intents.push(Intent::Vendor(VendorAsk::Search(q))),
            // travelMapWindow.js:findLocation: the typed or picked name goes to the map, which may offer the trip.
            (Ask::TravelFind, BoxAnswer::Input(name)) => self.travel_find(&name),
            // spellbookWindow.js:_rename: a non-empty answer only.
            (Ask::SpellRename(i), BoxAnswer::Input(name)) if !name.trim().is_empty() => {
                self.intents.push(ui_ask("spellbook", "rename", vec![i.to_string(), name]))
            }
            // charsheet.js:_showName: a non-empty name only.
            (Ask::SheetName, BoxAnswer::Input(name)) if !name.is_empty() => {
                self.intents.push(ui_ask("sheet", "rename", vec![name]))
            }
            // questJournal.js:_enterNote: a non-empty note only.
            (Ask::JournalNote(at), BoxAnswer::Input(note)) if !note.trim().is_empty() => {
                self.intents.push(ui_ask("journal", "note", vec![at.to_string(), note]))
            }
            (Ask::Edit(item), BoxAnswer::Input(v)) => {
                if let Some(l) = store::law(item) {
                    self.store.set(&l.key, v);
                    self.store.save();
                    self.settings_changed = true;
                }
            }
            _ => {}
        }
        if self.boxes.done() && self.shown() == Some(Screen::Prompt) {
            self.close();
        }
    }

    /// travelMapWindow.js:findLocation on the open travel map; a found place offers its trip.
    fn travel_find(&mut self, name: &str) {
        let (Some((_, Window::Travel(t))), Some(art)) = (self.open.as_mut(), self.art.as_ref()) else { return };
        let Some(world) = art.world.as_ref() else { return };
        if let TravelIntent::Travel { region, map_index } = t.find(world, name) {
            if let Some((px, py)) = world.pixel_of(region, map_index) {
                self.intents.push(Intent::Travel { px, py });
                self.close();
            }
        }
    }

    /// A key went down or up. True when a screen took it (one is up, or the key opened one).
    pub fn key(&mut self, code: KeyCode, down: bool, repeat: bool, ctx: &Ctx) -> bool {
        match code {
            KeyCode::ShiftLeft | KeyCode::ShiftRight => self.shift = down,
            KeyCode::ControlLeft | KeyCode::ControlRight => self.ctrl = down,
            KeyCode::AltLeft | KeyCode::AltRight => self.alt = down,
            _ => {}
        }
        // winit names its keys by the W3C codes, the JS's `e.code`.
        let name = format!("{code:?}");
        self.held.retain(|h| *h != name);
        if down && matches!(self.open, Some((_, Window::Automap(_)))) {
            self.held.push(name.clone());
        }
        let opens = opener(&self.bindings, code);
        let Some((shown, w)) = self.open.as_mut() else {
            return down && !repeat && opens.is_some_and(|s| self.open(s, ctx));
        };
        if !down {
            if let Window::Pause(p) = w {
                if p.key_up(&name) == PauseIntent::Continue {
                    self.close();
                }
            }
            return true;
        }
        if !self.boxes.done() {
            if let Some(a) = self.boxes.key_down(&name, typed(&name, self.shift)) {
                self.answered(a);
            }
            return true;
        }
        if let Some(l) = self.list.as_mut() {
            if let Some(a) = l.key(&name) {
                self.picked(a);
            }
            return true;
        }
        let toggle = !repeat && opens == Some(*shown);
        // The pause window closes on Escape's release; the spellbook and the travel map are told of their key.
        if toggle && !matches!(shown, Screen::Pause | Screen::Spellbook | Screen::Travel) {
            self.dismiss_world();
            return true;
        }
        self.route(Ev::Key { code: &name, repeat, toggle }, ctx);
        true
    }

    /// A press at window pixels `(x, y)`. True when a screen took it.
    pub fn click(&mut self, x: f64, y: f64, right: bool, ctx: &Ctx) -> bool {
        let at = point_to_native(native_metrics(self.size.0, self.size.1), x, y);
        if self.is_open() && !self.boxes.done() {
            if let Some(a) = at.and_then(|(vx, vy)| self.boxes.click(vx, vy)) {
                self.answered(a);
            }
            return true;
        }
        if let Some(l) = self.list.as_mut().filter(|_| self.open.is_some()) {
            let now = self.clock * 1000.0;
            if let Some(a) = at.and_then(|(vx, vy)| l.click(vx, vy, now)) {
                self.picked(a);
            }
            return true;
        }
        self.is_open() && self.route(Ev::Click { at, right }, ctx)
    }

    /// A press let go at window pixels `(x, y)`.
    pub fn release(&mut self, x: f64, y: f64, right: bool, ctx: &Ctx) {
        let at = point_to_native(native_metrics(self.size.0, self.size.1), x, y);
        if self.boxes.done() {
            self.route(Ev::Release { at, right }, ctx);
        }
    }

    /// The pointer moved to window pixels `(x, y)`: the travel map's and the spellbook's hover, the automap's drag.
    pub fn pointer(&mut self, x: f64, y: f64, ctx: &Ctx) {
        let Some((vx, vy)) = point_to_native(native_metrics(self.size.0, self.size.1), x, y) else { return };
        if let Some(l) = self.list.as_mut() {
            l.hover(vx, vy, false);
            return;
        }
        match (self.open.as_mut(), self.art.as_ref()) {
            (Some((_, Window::Travel(t))), Some(art)) => {
                if let Some(world) = art.world.as_ref() {
                    t.hover(world, &art.travel, vx, vy, false);
                }
            }
            (Some((_, Window::Spellbook(b))), _) => b.hover(ctx.player.spells.len(), vx, vy),
            (Some((_, Window::Automap(v))), _) => {
                let out = v.chrome.pointer(Phase::Move, vx, vy, Side::Left);
                if let (Some(Drag::Pan(dx, dy)), Cam::Town(c)) = (out.drag, &mut v.cam) {
                    // the chrome's drag is in native pixels; the JS's pan takes window pixels
                    let s = native_metrics(self.size.0, self.size.1).s;
                    c.drag_pan(dx * s, dy * s);
                }
            }
            _ => {}
        }
    }

    /// The wheel turned (positive: down the page).
    pub fn wheel(&mut self, dy: f64, ctx: &Ctx) {
        if let Some(l) = self.list.as_mut() {
            l.wheel(dy.signum());
            return;
        }
        if self.boxes.done() {
            self.route(Ev::Wheel(dy), ctx);
        }
    }

    /// The world's screen closed here (by its own key, Escape or its Exit) tells the world, and does not open again
    /// until the world ends it.
    fn dismiss_world(&mut self) {
        let Some(s) = self.shown() else { return };
        let ask = match s {
            Screen::Merchant | Screen::Repair | Screen::Hall => Some(Intent::Shop(ShopAsk::Exit)),
            Screen::Trade => Some(Intent::Trade(TradeAsk::Close)),
            Screen::Vendor => Some(Intent::Vendor(VendorAsk::Close)),
            Screen::Talk => Some(Intent::Goodbye),
            _ => None,
        };
        if worldly(s) {
            self.dismissed = Some(s);
        }
        self.intents.extend(ask);
        self.close();
    }

    /// The world's screens open when the world opens them and nothing of the player's is up, and close when the
    /// world ends them; a talk opens again when it changes. The world's question goes into the screens' box.
    pub fn watch(&mut self, ctx: &Ctx) {
        let p = ctx.player;
        match &p.prompt {
            Some(q) if self.asked != Some(q.id) => {
                self.withdraw_questions();
                self.asked = Some(q.id);
                let kind = if q.yes_no { BoxKind::YesNo } else { BoxKind::Click };
                self.ask(Ask::World(q.id), q.rows.clone(), kind);
                if !self.is_open() {
                    self.open(Screen::Prompt, ctx);
                }
            }
            Some(_) => {}
            None if self.asked.is_some() => {
                self.withdraw_questions();
                self.asked = None;
            }
            None => {}
        }
        if let Some(lv) = &p.level_up {
            // Kept until the world's answer moves the pool: over the wire that takes frames, not one tick.
            if self.pool_was.is_some_and(|was| was != lv.pool) {
                self.sounds.push(BUTTON_CLICK);
                self.pool_was = None;
            }
        } else {
            self.pool_was = None;
        }
        let want = world_screen(p).filter(|s| *s != Screen::Prompt);
        if self.dismissed.is_some_and(|d| want != Some(d)) {
            self.dismissed = None;
        }
        // An ended talk is forgotten even under another screen, so the same greeting opens again next time.
        if p.talk.is_none() {
            self.talk_seen = None;
        }
        let shown = self.shown();
        let free = shown.is_none_or(worldly);
        match (want, shown) {
            (Some(Screen::Talk), Some(Screen::Talk)) if p.talk != self.talk_seen => {
                self.open(Screen::Talk, ctx);
            }
            (Some(w), s) if free && Some(w) != s && self.dismissed != Some(w) && s != Some(Screen::Prompt) => {
                if w == Screen::Talk && p.talk == self.talk_seen {
                    return;
                }
                self.open(w, ctx);
            }
            (None, Some(s)) if worldly(s) && s != Screen::Prompt && self.host_box.is_none() => self.close(),
            _ => {}
        }
    }

    /// Once a frame: the windows' clocks and the automap's held buttons.
    pub fn frame(&mut self, dt: f64, ctx: &Ctx) {
        self.clock += dt;
        match &mut self.open {
            Some((_, Window::Travel(t))) => t.tick(dt),
            Some((_, Window::Automap(v))) => {
                let (mut verbs, _) = v.chrome.tick(dt);
                if matches!(v.cam, Cam::Town(_)) {
                    let mods = (self.shift, self.ctrl, self.alt);
                    verbs.extend(
                        self.held
                            .iter()
                            .filter_map(|c| ext_held_hotkey(c, mods))
                            .filter_map(extautomap::ext_hotkey_verb),
                    );
                }
                let mut exit = false;
                for verb in verbs {
                    exit |= map_act(run_map_verb(v, verb, dt, ctx), &mut self.map_mode, &mut self.plan_due);
                }
                if exit {
                    self.close();
                }
            }
            _ => {}
        }
    }

    /// Hand one input to the window up and carry out its answer.
    fn route(&mut self, ev: Ev, ctx: &Ctx) -> bool {
        let (Some((_, w)), Some(art)) = (self.open.as_mut(), self.art.as_ref()) else { return false };
        let shows = Shows { ctx, art, info: self.info, logo: self.logo.as_ref().and_then(|l| l.2) };
        let p = ctx.player;
        let act = match w {
            Window::Title(_) => match ev {
                Ev::Key { .. } | Ev::Click { .. } => Act::Open(Screen::Menu),
                _ => Act::None,
            },
            Window::Menu(m) => match ev {
                Ev::Click { at: Some((x, y)), right: false } => match m.click(x, y) {
                    Some(StartAction::Exit) => Act::Quit,
                    // startWindow.js / menu.js: Load opens the slot window, New Game hands on to chargen; the client opens
                    // either panel where it is fed, and the menu stays up where it is not.
                    Some(StartAction::Load) => {
                        self.save_row = true;
                        Act::None
                    }
                    Some(StartAction::NewGame) => {
                        self.chargen_row = true;
                        Act::None
                    }
                    None => Act::None,
                },
                _ => Act::None,
            },
            Window::Pause(pw) => {
                let a = match ev {
                    Ev::Key { code, repeat, .. } => pw.key_down(code, repeat),
                    Ev::Click { at: Some((x, y)), right: false } => pw.click(&self.store, x, y, Vec::new),
                    _ => PauseIntent::None,
                };
                let s = &mut self.store;
                let set = |s: &mut Store, k: &str, v: String| {
                    s.set(k, v);
                    s.save();
                    Act::Settings
                };
                match a {
                    PauseIntent::Continue => Act::Close,
                    PauseIntent::ExitToMenu => Act::Open(Screen::Menu),
                    PauseIntent::Save | PauseIntent::Load => {
                        self.save_row = true; // pkg-panels-open: pauseWindow.js openSave, the save window where a slot store is
                        pw.note(vec!["The server keeps your game.".into()]);
                        Act::None
                    }
                    PauseIntent::Controls => Act::Open(Screen::Controls),
                    PauseIntent::SetSoundVolume(v) => set(s, "Controls/SoundVolume", v.to_string()),
                    PauseIntent::SetMusicVolume(v) => set(s, "Controls/MusicVolume", v.to_string()),
                    PauseIntent::SetQuality(v) => set(s, "Video/QualityLevel", v.to_string()),
                    PauseIntent::SetLargeHud(v) => set(s, "GUI/LargeHUD", ini_bool(v)),
                    PauseIntent::SetHeadBobbing(v) => set(s, "Controls/HeadBobbing", ini_bool(v)),
                    PauseIntent::Click | PauseIntent::None => Act::None,
                }
            }
            Window::Inventory(inv) => {
                let a = match ev {
                    Ev::Key { code, .. } => inv.key(&shows, code),
                    Ev::Click { at: Some((x, y)), right } => inv.click(&shows, x, y, right),
                    _ => InvIntent::None,
                };
                let item = |i: Option<&Item>, mode| match (i, mode) {
                    (Some(i), Mode::Info) => Act::Info(Some(i.id)),
                    (Some(i), _) => item_intent(i, mode).map_or(Act::None, Act::Send),
                    (None, _) => Act::None,
                };
                match a {
                    InvIntent::Close => Act::Close,
                    InvIntent::Tab(_) => Act::Info(None),
                    // nativeInventory.js _localItemClick in Remove mode with the wagon shown: the piece into the wagon
                    InvIntent::LocalItem(i, dfo_ui::inventory::Mode::Remove) if p.wagon.is_some() => {
                        match tab_items(p, inv.tab).get(i) {
                            Some(it) => Act::Send(ui_ask("inventory", "toWagon", vec![it.id.to_string()])),
                            None => Act::None,
                        }
                    }
                    InvIntent::LocalItem(i, mode) => item(tab_items(p, inv.tab).get(i).copied(), mode),
                    InvIntent::Accessory(slot, mode) => item(worn_at(p, slot), mode),
                    InvIntent::Doll(x, y, mode) => {
                        let slot = art.doll_layout.as_ref().and_then(|d| slot_at(d, x, y));
                        item(slot.and_then(|s| worn_on_doll(p, s)), mode)
                    }
                    // nativeInventory.js:_remoteItemClick, _wagonClick, _goldClick, _remoteIconClick: the server
                    // owns the pile, the wagon and the purse, so each press is asked.
                    InvIntent::RemoteItem(i, mode) => {
                        Act::Send(ui_ask("inventory", "remote", vec![i.to_string(), format!("{mode:?}")]))
                    }
                    InvIntent::RemoteIcon(d) => Act::Send(ui_ask("inventory", "remoteIcon", vec![d.to_string()])),
                    InvIntent::Wagon => Act::Send(ui_ask("inventory", "wagon", Vec::new())),
                    // GoldButton_OnMouseClick: how much, in a numeric field of 8 seeded 0 (DropGoldPopup_OnGotUserInput)
                    InvIntent::DropGold => {
                        let field = BoxKind::Field { label: String::new(), numeric: true, max: 8, value: "0".into() };
                        Act::Ask(Ask::DropGold, vec!["How much gold?".into()], field)
                    }
                    _ => Act::None,
                }
            }
            Window::Sheet(sheet) => {
                let a = match ev {
                    Ev::Key { code, .. } => sheet.key(&shows, code),
                    Ev::Click { at: Some((x, y)), right: false } => sheet.click(&shows, x, y),
                    _ => SheetIntent::None,
                };
                match a {
                    SheetIntent::Exit => Act::Close,
                    SheetIntent::Inventory => Act::Open(Screen::Inventory),
                    SheetIntent::Spellbook => Act::Open(Screen::Spellbook),
                    SheetIntent::Logbook => Act::Open(Screen::Logbook),
                    // charsheet.js:_showName: the name field; the server owns the name, so the answer is asked.
                    SheetIntent::Name => {
                        let field =
                            BoxKind::Field { label: "Name".into(), numeric: false, max: 32, value: p.name.clone() };
                        Act::Ask(Ask::SheetName, vec!["Enter new name".into()], field)
                    }
                    // charsheet.js:onClick (StatButton arm), _showLevel, _showHealth, _showAffiliations, the gold
                    // button and History: each box reads the entity's TEXT.RSC rows, level progress, bank accounts
                    // or affiliations, none of which ride the seam. The server answers the ask with a Click prompt.
                    SheetIntent::StatInfo(i) => Act::Send(ui_ask("sheet", "info", vec!["stat".into(), i.to_string()])),
                    SheetIntent::Gold => Act::Send(ui_ask("sheet", "info", vec!["gold".into()])),
                    SheetIntent::Level => Act::Send(ui_ask("sheet", "info", vec!["level".into()])),
                    SheetIntent::Health => Act::Send(ui_ask("sheet", "info", vec!["health".into()])),
                    SheetIntent::Affiliations => Act::Send(ui_ask("sheet", "info", vec!["affiliations".into()])),
                    SheetIntent::History => Act::Open(Screen::History),
                    // charsheet.js:_pathPrompt, _martialPrompt (the skill page's footer rows): server-owned choices.
                    // charsheet.js _masterSkillsPrompt online: the OK box with the group's count or the rule
                    // a career page with a skill ready: its Yes/No, the next one on each M (SOFTCAP6)
                    SheetIntent::SkillFooter('M')
                        if p.master_picks.get(sheet.page.wrapping_sub(1)).is_some_and(|v| !v.is_empty()) =>
                    {
                        let picks = &p.master_picks[sheet.page - 1];
                        self.mastery_pick = self.mastery_pick.wrapping_add(1);
                        let (id, rows) = &picks[self.mastery_pick % picks.len()];
                        let mut rows = rows.clone();
                        if picks.len() > 1 {
                            rows.push(String::new());
                            rows.push(format!(
                                "{} skills are ready. Choose No, then press M to see the next.",
                                picks.len()
                            ));
                        }
                        Act::Ask(Ask::Master(*id), rows, BoxKind::YesNo)
                    }
                    SheetIntent::SkillFooter('M') if sheet.page > 0 => match p.master_rows.get(sheet.page - 1) {
                        Some((_, rows)) => Act::Ask(Ask::Note, rows.clone(), BoxKind::Click),
                        None => Act::Send(ui_ask("sheet", "skillFooter", vec!["M".into()])),
                    },
                    SheetIntent::SkillFooter(c) => Act::Send(ui_ask("sheet", "skillFooter", vec![c.to_string()])),
                    // The rollout never mounts on this sheet (Shows::rollout is None): the level-up window owns it.
                    SheetIntent::RolloutSelect(_) | SheetIntent::RolloutPlus | SheetIntent::RolloutMinus => Act::None,
                    SheetIntent::Click | SheetIntent::None => Act::None,
                }
            }
            Window::Travel(t) => {
                let Some(world) = art.world.as_ref() else { return false };
                let a = match ev {
                    Ev::Key { code, toggle, .. } => t.key(world, code, toggle),
                    Ev::Click { at: Some((x, y)), right } => t.click(world, &art.travel, x, y, right),
                    _ => TravelIntent::None,
                };
                match a {
                    TravelIntent::Close => Act::Close,
                    // travelMapWindow.js:_pick under `teleportationTravel`: the teleport popup, no journey
                    // on TELE00I0's art: the panes' TeleportPopUp, which the client opens once the map is down (the
                    // DFO windows draw only with no classic screen up, so the map closes under the popup here)
                    TravelIntent::Travel { region, map_index } if self.teleport_arm => {
                        match world.name_of(region, map_index) {
                            Some(name) => {
                                self.teleport_open = Some(name);
                                Act::Close
                            }
                            None => Act::None,
                        }
                    }
                    TravelIntent::Travel { region, map_index } => match world.pixel_of(region, map_index) {
                        Some((px, py)) => Act::SendClose(Intent::Travel { px, py }),
                        None => Act::Close,
                    },
                    // travelMapWindow.js:_openFindBox: "Enter name of place : ", 32 characters.
                    TravelIntent::FindPrompt => {
                        let field =
                            BoxKind::Field { label: "Find".into(), numeric: false, max: 32, value: String::new() };
                        Act::Ask(Ask::TravelFind, vec!["Enter name of place : ".into()], field)
                    }
                    // travelMapWindow.js:_showLocationList: listPicker.js ListPickerWindow over the region's names
                    TravelIntent::List(names) => {
                        self.list = Some(ListPicker::new(names, 0));
                        Act::None
                    }
                    TravelIntent::None => Act::None,
                }
            }
            Window::Automap(v) => {
                let side = |right| if right { Side::Right } else { Side::Left };
                let mut exit = false;
                let out = match ev {
                    Ev::Key { code: "Escape", .. } => {
                        exit = true;
                        Default::default()
                    }
                    Ev::Key { code, repeat: false, .. } if matches!(v.cam, Cam::Town(_)) => {
                        let hot = ext_hotkey(code);
                        if let Some(bg) = hot.and_then(extautomap::ext_background_hotkey) {
                            self.ext_background = Some(bg);
                        }
                        let verbs = hot.and_then(extautomap::ext_hotkey_verb).into_iter().collect();
                        dfo_ui::automap::PointerOut { verbs, ..Default::default() }
                    }
                    Ev::Click { at: Some((x, y)), right } => v.chrome.pointer(Phase::Down, x, y, side(right)),
                    Ev::Release { at, right } => {
                        let (x, y) = at.unwrap_or((-1.0, -1.0));
                        v.chrome.pointer(Phase::Up, x, y, side(right))
                    }
                    Ev::Wheel(dy) => {
                        match &mut v.cam {
                            Cam::Town(c) => c.wheel(dy),
                            Cam::Dungeon(c) => c.wheel(dy, ctx.eye.map(f64::from)),
                        }
                        Default::default()
                    }
                    _ => Default::default(),
                };
                // Every verb runs, so no short-circuiting `any`.
                for verb in out.verbs {
                    exit |= map_act(run_map_verb(v, verb, 0.0, ctx), &mut self.map_mode, &mut self.plan_due);
                }
                if exit {
                    Act::Close
                } else {
                    Act::None
                }
            }
            Window::History(h) => {
                let a = match ev {
                    Ev::Key { code, .. } => h.key(code),
                    Ev::Click { at: Some((x, y)), .. } => h.click(x, y),
                    Ev::Wheel(dy) => {
                        h.wheel(dy);
                        None
                    }
                    _ => None,
                };
                match a {
                    Some(HistoryAct::Close) => Act::Close,
                    _ => Act::None,
                }
            }
            Window::Journal(j) => {
                let a = match ev {
                    Ev::Key { code, .. } => j.key(&shows, code),
                    Ev::Click { at: Some((x, y)), right } => j.click(&shows, x, y, right),
                    Ev::Wheel(dy) => {
                        j.wheel(&shows, dy);
                        JournalIntent::None
                    }
                    _ => JournalIntent::None,
                };
                match a {
                    JournalIntent::Close => Act::Close,
                    JournalIntent::GotoPlace => Act::Open(Screen::Travel),
                    // questJournal.js:_moveEntry, _removeEntry: the server keeps the journal.
                    JournalIntent::Move { src, dst } => {
                        Act::Send(ui_ask("journal", "move", vec![src.to_string(), dst.to_string()]))
                    }
                    JournalIntent::Remove(i) => Act::Send(ui_ask("journal", "remove", vec![i.to_string()])),
                    // questJournal.js:_enterNote: "Enter your note:", 70 characters.
                    JournalIntent::EnterNote { at } => {
                        let field =
                            BoxKind::Field { label: "Note".into(), numeric: false, max: 70, value: String::new() };
                        Act::Ask(Ask::JournalNote(at), vec!["Enter your note:".into()], field)
                    }
                    _ => Act::None,
                }
            }
            Window::Spellbook(b) => {
                let rows = spell_rows(ctx);
                let a = match ev {
                    Ev::Key { code, toggle, .. } => b.key(&rows, code, toggle),
                    Ev::Click { at: Some((x, y)), right: false } => b.click(&rows, x, y, self.clock),
                    Ev::Wheel(dy) => {
                        b.wheel(rows.len(), dy);
                        SpellIntent::None
                    }
                    _ => SpellIntent::None,
                };
                match a {
                    SpellIntent::Close => Act::Close,
                    SpellIntent::Use(i) => Act::SendClose(Intent::ReadySpell { spell: i as u32 }),
                    // spellbookWindow.js:deleteSpell, _swap, sortSpells: the server keeps the book.
                    SpellIntent::Delete(i) => Act::Send(ui_ask("spellbook", "delete", vec![i.to_string()])),
                    SpellIntent::Swap { i, dir } => {
                        Act::Send(ui_ask("spellbook", "swap", vec![i.to_string(), dir.to_string()]))
                    }
                    SpellIntent::Sort => Act::SendClose(ui_ask("spellbook", "sort", Vec::new())),
                    // spellbookWindow.js:_rename: a pushed input box with the shown name.
                    SpellIntent::Rename(i) => {
                        let value = rows.get(i).map(|r| r.name.clone()).unwrap_or_default();
                        let field = BoxKind::Field { label: "Name".into(), numeric: false, max: 32, value };
                        Act::Ask(Ask::SpellRename(i), vec!["Enter a new name:".into()], field)
                    }
                    // spellbookWindow.js:_buy: CLIENT-DECIDES only the box's price text (casting cost x4, floor 1);
                    // the server checks the gold and the book on the confirm.
                    // shortcut: no guild discount or TEXT.RSC trade record; upgrade when the offer carries its price.
                    SpellIntent::Buy(i) => {
                        if let Some(r) = rows.get(i) {
                            let price = (r.cost * 4).max(1);
                            b.ask_trade(i, vec![format!("{} will cost {price} gold.", r.name), "Buy it?".into()]);
                        }
                        Act::None
                    }
                    SpellIntent::BuyConfirmed(i) => Act::SendClose(ui_ask("spellbook", "buy", vec![i.to_string()])),
                    // spellbookWindow.js _openIconPicker: the picker opens for the spell // pkg-panels-open
                    // shortcut: the book closes under the picker (the JS keeps it); upgrade when a panel stacks on a screen.
                    SpellIntent::PickIcon(i) => {
                        Act::SendClose(crate::panels::ask_named("spellbook", "Icon", vec![i.to_string()]))
                        // pkg-panels-open
                    }
                    _ => Act::None,
                }
            }
            Window::Book(r) => {
                let a = match ev {
                    Ev::Key { code, .. } => r.key(code),
                    Ev::Click { at: Some((x, y)), right: false } => r.click(x, y),
                    Ev::Wheel(dy) => r.wheel(dy),
                    _ => BookIntent::None,
                };
                if a == BookIntent::Close {
                    Act::Close
                } else {
                    Act::None
                }
            }
            Window::Talk(t) => {
                let closes = match ev {
                    Ev::Key { code: "Escape", .. } => t.key("back"),
                    Ev::Key { code: "Enter", .. } => t.key("confirm"),
                    Ev::Key { code, .. } => t.key(code),
                    Ev::Click { .. } => t.click(),
                    _ => false,
                };
                if closes {
                    Act::Dismiss(Intent::Goodbye)
                } else {
                    Act::None
                }
            }
            Window::Choice(c) => {
                let a = match ev {
                    // Escape says goodbye as the talk window's "Esc - goodbye" line does.
                    Ev::Key { code: "Escape", .. } => ChoiceIntent::Close,
                    Ev::Key { code, .. } => c.key(code),
                    Ev::Click { at, .. } => {
                        let (x, y) = at.unwrap_or((-1.0, -1.0));
                        c.click(x, y)
                    }
                    _ => ChoiceIntent::None,
                };
                match (a, self.host_box) {
                    (ChoiceIntent::Pick(code), Some(host)) => {
                        Act::SendClose(crate::hosts::windows::ask(host, &code, &[]))
                    }
                    (ChoiceIntent::Close, Some(_)) => Act::Close,
                    (ChoiceIntent::Pick(code), None) => match (0..9).find(|&i| answer_code(i) == code) {
                        Some(i) => Act::SendClose(Intent::TalkPick(i as u8)),
                        None => Act::None,
                    },
                    (ChoiceIntent::Close, None) => Act::Dismiss(Intent::Goodbye),
                    (ChoiceIntent::None, _) => Act::None,
                }
            }
            Window::Controls(_, staged, slot @ Some(_)) => {
                let pop = slot.as_mut().expect("a popup is up");
                let mods = dfo_ui_panes::shortcuts::keyboard_modifiers(self.ctrl, self.shift, self.alt);
                let out = match ev {
                    Ev::Key { code, .. } => pop.key(staged, &mut self.store, code, typed(code, self.shift), mods),
                    Ev::Click { at: Some((x, y)), right } => pop.click(staged, &mut self.store, x, y, right),
                    Ev::Release { .. } => {
                        pop.release();
                        Default::default()
                    }
                    Ev::Wheel(dy) => {
                        pop.wheel(dy.signum() as i32);
                        Default::default()
                    }
                    _ => Default::default(),
                };
                self.cues.post_all(out.sounds);
                if out.done {
                    *slot = None;
                }
                Act::None
            }
            Window::Controls(cw, staged, slot) => {
                let mouse = |right: bool| if right { "Mouse1" } else { "Mouse0" };
                let a = match ev {
                    Ev::Key { code, repeat, .. } => cw.key_down(staged, code, repeat),
                    Ev::Click { at: Some((x, y)), right } => cw.click(staged, x, y, right, mouse(right)),
                    _ => ControlsIntent::None,
                };
                match a {
                    ControlsIntent::Bind { action, code } => {
                        let others = staged.others(action, &code);
                        if others.is_empty() {
                            staged.bind(action, &code);
                        } else {
                            let rows = vec![
                                format!("{} is on {}.", button_text(&code, true), others.join(", ")),
                                "Replace it?".into(),
                            ];
                            cw.ask_replace(action, code, rows, true);
                        }
                        Act::None
                    }
                    ControlsIntent::Remove(action) => {
                        staged.remove(action);
                        Act::None
                    }
                    ControlsIntent::Replace { action, code } => {
                        staged.replace(action, &code);
                        Act::None
                    }
                    ControlsIntent::Share { action, code } => {
                        staged.share(action, &code);
                        Act::None
                    }
                    ControlsIntent::Defaults => {
                        self.bindings = self.bindings.reset_defaults();
                        self.bindings.save();
                        *staged = Staged { b: self.bindings.clone(), primary: staged.primary };
                        Act::None
                    }
                    ControlsIntent::ToggleDict => {
                        staged.primary = !staged.primary;
                        Act::None
                    }
                    ControlsIntent::Close => {
                        self.bindings = staged.b.clone();
                        self.bindings.save();
                        Act::Open(Screen::Pause)
                    }
                    ControlsIntent::Joystick | ControlsIntent::Advanced => {
                        let pop = if a == ControlsIntent::Joystick {
                            crate::panels::controls_pop::Pop::joy(&self.store)
                        } else {
                            crate::panels::controls_pop::Pop::mouse(&self.store)
                        };
                        *slot = Some(pop);
                        Act::None
                    }
                    ControlsIntent::Click | ControlsIntent::None => Act::None,
                }
            }
            Window::Settings(sw) => {
                let a = match ev {
                    Ev::Key { code, .. } => sw.key_down(&self.store, code, self.shift),
                    Ev::Click { at: Some((x, y)), right: false } => sw.click(&self.store, x, y, self.shift),
                    Ev::Wheel(dy) => {
                        sw.wheel(&self.store, dy.signum() as i32);
                        SettingsIntent::None
                    }
                    _ => SettingsIntent::None,
                };
                match a {
                    SettingsIntent::Close => Act::Close,
                    SettingsIntent::Toggle(item) => {
                        self.store.step(item, 1, false);
                        Act::Settings
                    }
                    SettingsIntent::Step { item, dir, coarse } => {
                        self.store.step(item, dir, coarse);
                        Act::Settings
                    }
                    SettingsIntent::Edit(item) => match self.store.widget(item) {
                        Widget::Edit(_) => {
                            let value = store::law(item).map(|l| self.store.raw(l).to_string()).unwrap_or_default();
                            let field =
                                BoxKind::Field { label: self.store.label(item), numeric: false, max: 64, value };
                            Act::Ask(Ask::Edit(item), vec![self.store.label(item)], field)
                        }
                        _ => Act::None,
                    },
                    // The Overhauls row opens the Overhauls pane (the skin and its colours), a DFO window.
                    SettingsIntent::Open("link:overhauls") => {
                        self.overhauls = true;
                        Act::Close
                    }
                    // shortcut: the presets, cards, links and the port's own pages are not in this client yet.
                    SettingsIntent::Open(item) => {
                        let rows = vec![format!("{} is not in this client yet.", self.store.label(item))];
                        Act::Ask(Ask::Note, rows, BoxKind::Click)
                    }
                    SettingsIntent::Tab(_) | SettingsIntent::Select(_) | SettingsIntent::None => Act::None,
                }
            }
            Window::Merchant(m) => shop_act(match ev {
                Ev::Key { code, repeat, .. } => m.key_down(code, repeat),
                Ev::Click { at: Some((x, y)), right: false } => m.click(x, y),
                _ => ShopIntent::None,
            }),
            Window::Repair(m) => shop_act(match ev {
                Ev::Key { code, repeat, .. } => m.key_down(code, repeat),
                Ev::Click { at: Some((x, y)), right: false } => m.click(x, y),
                _ => ShopIntent::None,
            }),
            Window::Hall(h) => shop_act(match ev {
                Ev::Key { code, .. } => h.key_down(&shows, code, typed(code, self.shift)),
                Ev::Click { at: Some((x, y)), right: false } => h.click(&shows, x, y),
                _ => ShopIntent::None,
            }),
            Window::Trade(t) => {
                let a = match ev {
                    Ev::Key { code, .. } => t.key_down(&shows, code, typed(code, self.shift)),
                    Ev::Click { at: Some((x, y)), right: false } => t.click(&shows, x, y),
                    _ => TradeIntent::None,
                };
                let trade = shows.trade();
                let pick = |item: Option<&Item>, remote| {
                    item.map_or(Act::None, |i| Act::Send(Intent::Trade(TradeAsk::Pick { item: i.id, remote })))
                };
                match a {
                    TradeIntent::Close => Act::Dismiss(Intent::Trade(TradeAsk::Close)),
                    TradeIntent::ModeAction => {
                        let rows = if trade.offer.is_empty() {
                            vec![format!("{} gold?", trade.cost)]
                        } else {
                            trade.offer.clone()
                        };
                        Act::Ask(Ask::TradeConfirm, rows, BoxKind::YesNo)
                    }
                    TradeIntent::Clear => Act::Send(Intent::Trade(TradeAsk::Clear)),
                    TradeIntent::Steal => Act::Send(Intent::Trade(TradeAsk::Steal)),
                    TradeIntent::PickLocal(i) => pick(tab_items(p, t.tab).get(i).copied(), false),
                    TradeIntent::PickRemote(i) => pick(trade.remote.get(i), true),
                    TradeIntent::Tab(_) | TradeIntent::Scrolled | TradeIntent::Box(_) | TradeIntent::None => Act::None,
                }
            }
            Window::Guild(g) => {
                let a = match ev {
                    Ev::Key { code, .. } => g.key_down(&shows, code),
                    Ev::Click { at: Some((x, y)), right: false } => g.click(&shows, x, y),
                    Ev::Wheel(dy) => {
                        g.wheel(&shows, dy.signum() as i32);
                        GuildIntent::None
                    }
                    _ => GuildIntent::None,
                };
                let send = |a: GuildAsk| Act::Send(Intent::Guild(a));
                match a {
                    GuildIntent::Close => Act::Close,
                    GuildIntent::Buy(k) => send(GuildAsk::Buy(k)),
                    GuildIntent::ReadShop => send(GuildAsk::ReadShop),
                    GuildIntent::RenameRank(r) => {
                        let value = shows.guild().rank_names.get(r).cloned().unwrap_or_default();
                        let field = BoxKind::Field { label: "Rank name".into(), numeric: false, max: 24, value };
                        Act::Ask(Ask::RenameRank(r), vec!["A new name for the rank:".into()], field)
                    }
                    GuildIntent::AddRank => send(GuildAsk::AddRank),
                    GuildIntent::RemoveRank => send(GuildAsk::RemoveRank),
                    GuildIntent::TogglePower { power, rank } => send(GuildAsk::TogglePower { power, rank }),
                    GuildIntent::Answer { index, accept } => send(GuildAsk::Answer { index, accept }),
                    GuildIntent::PickLogo => send(GuildAsk::PickLogo),
                    GuildIntent::WithdrawLogo => send(GuildAsk::WithdrawLogo),
                    GuildIntent::TakeDownLogo => send(GuildAsk::TakeDownLogo),
                    GuildIntent::Page(_) | GuildIntent::None => Act::None,
                }
            }
            Window::Vendor(v) => {
                let a = match ev {
                    Ev::Key { code, .. } => v.key_down(&shows, code),
                    Ev::Click { at: Some((x, y)), right: false } => v.click(&shows, x, y),
                    Ev::Wheel(dy) => {
                        v.wheel(&shows, dy.signum() as i32);
                        VendorIntent::None
                    }
                    _ => VendorIntent::None,
                };
                let send = |a: VendorAsk| Act::Send(Intent::Vendor(a));
                match a {
                    VendorIntent::Close => Act::Dismiss(Intent::Vendor(VendorAsk::Close)),
                    VendorIntent::TakeBack { trader, piece } => send(VendorAsk::TakeBack { trader, piece }),
                    VendorIntent::Collect => send(VendorAsk::Collect),
                    VendorIntent::EditQuery => {
                        let value = shows.vendor().query.clone();
                        let field = BoxKind::Field { label: "Find".into(), numeric: false, max: 40, value };
                        Act::Ask(Ask::VendorQuery, vec!["What are you looking for?".into()], field)
                    }
                    VendorIntent::Region(d) => send(VendorAsk::Region(d)),
                    VendorIntent::Waypoint(i) => send(VendorAsk::Waypoint(i)),
                    VendorIntent::ClearWaypoint => send(VendorAsk::ClearWaypoint),
                    VendorIntent::Tab(_) | VendorIntent::None => Act::None,
                }
            }
            Window::LevelUp(l) => {
                let a = match ev {
                    Ev::Key { code, .. } => l.key_down(&shows, code),
                    Ev::Click { at: Some((x, y)), right: false } => l.click(&shows, x, y),
                    _ => LevelUpIntent::None,
                };
                match a {
                    LevelUpIntent::Raise(i) | LevelUpIntent::Lower(i) => {
                        self.pool_was = Some(shows.level().pool);
                        let ask =
                            if matches!(a, LevelUpIntent::Raise(_)) { LevelAsk::Raise(i) } else { LevelAsk::Lower(i) };
                        Act::Send(Intent::LevelUp(ask))
                    }
                    LevelUpIntent::Ascend => Act::Send(Intent::LevelUp(LevelAsk::Ascend)),
                    LevelUpIntent::Close => Act::Dismiss(Intent::LevelUp(LevelAsk::Ascend)),
                    LevelUpIntent::Focus(_) | LevelUpIntent::Refused | LevelUpIntent::None => Act::None,
                }
            }
            Window::Prompt => Act::None,
        };
        match act {
            Act::None => {}
            Act::Close => self.close(),
            Act::Open(s) => {
                if !self.open(s, ctx) {
                    self.close();
                }
            }
            Act::Send(i) => self.intents.push(i),
            Act::SendClose(i) => {
                self.intents.push(i);
                self.close();
            }
            Act::Info(id) => self.info = id,
            Act::Settings => self.settings_changed = true,
            Act::Quit => self.quit = true,
            Act::Ask(ask, rows, kind) => self.ask(ask, rows, kind),
            Act::Dismiss(i) => {
                if let Some(s) = self.shown() {
                    self.dismissed = Some(s);
                }
                self.intents.push(i);
                self.close();
            }
        }
        true
    }

    /// Draw the window up over `target` (`width` x `height`). The automap's view is the place's `scene` from above.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        (width, height): (u32, u32),
        ctx: &Ctx,
        scene: &SceneData,
    ) {
        let (Some((_, w)), Some(art)) = (self.open.as_mut(), self.art.as_mut()) else { return };
        self.size = (width as f64, height as f64);
        let (fw, fh) = self.size;
        let m = native_metrics(fw, fh);
        let eye = ctx.eye;
        match w {
            Window::Inventory(_) | Window::Sheet(_) | Window::Trade(_) => {
                art.load_icons(gpu, crate::itemart::keys(ctx.player));
                art.update_doll(gpu, ctx.player);
            }
            Window::Automap(v) if self.plan_due => {
                let seen = self.dungeon_seen.as_ref().filter(|_| v.frame.is_none());
                art.make_plan(scene, eye[1], self.town.as_ref().filter(|_| v.frame.is_some()), self.map_mode, seen);
                self.plan_due = false;
            }
            _ => {}
        }
        let page = match w {
            Window::Travel(t) => t.page_name().and_then(|n| art.page(gpu, &n)),
            _ => None,
        };
        let mut q = Quads::new();
        if let Window::Travel(t) = w {
            if let Some(world) = art.world.as_ref() {
                let ui = &mut art.ui;
                let mut up = |p: &dfo_ui::image::UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
                draw_backdrop(&mut q, fw, fh, BLACK);
                t.draw(&mut q, world, &art.travel, page, true, &art.fonts[3], Some(&art.boxes), m, &mut up);
            }
        }
        // The automap's camera views: the plan's picture and the marker on the panel's window pixels.
        let map = match w {
            Window::Automap(v) => {
                let player = eye.map(f64::from);
                let views = |h: f64| match &v.cam {
                    Cam::Town(c) => c.plan_view(h),
                    Cam::Dungeon(c) => c.plan_view(h, player),
                };
                let panel_h = Chrome::Panel.rect().h * m.s;
                let mv = views(panel_h);
                let yaw = ctx.yaw as f64;
                let plan = art.plan_at(gpu, views(PLAN_H as f64));
                let marker = art.marker_at(gpu, marker_rad(yaw, &mv));
                let table = v.chrome.table;
                let at = v.frame.map_or((player[0], player[2]), |f| f.at(player));
                Some((plan, Marked { view: mv, at, yaw, art: marker }, table, mv.yaw_deg))
            }
            _ => None,
        };
        if let Window::Trade(_) = w {
            art.set_trade_mode(trade_mode(ctx.player.trade.as_ref().map_or(TradeKind::Buy, |t| t.mode)));
        }
        // guildLogoPage.js: the logo's picture, read as its file is (a PNG or a WebP), up once
        if let Some(l) = self.logo.as_mut().filter(|l| l.2.is_none() && !l.1.is_empty()) {
            let bytes = std::mem::take(&mut l.1);
            let img = crate::panels::decode_png_bytes(&bytes).or_else(|_| crate::panels::decode_webp_bytes(&bytes));
            match img {
                Ok(i) => {
                    let tex = art.ui.upload(gpu, i.width, i.height, &i.rgba);
                    l.2 = Some(Art { tex, w: f64::from(i.width), h: f64::from(i.height) });
                }
                Err(e) => eprintln!("dfo-app: the guild's logo was not read ({e})"),
            }
        }
        let art = &*art;
        let shows = Shows { ctx, art, info: self.info, logo: self.logo.as_ref().and_then(|l| l.2) };
        let font = art.font();
        match w {
            Window::Title(t) => {
                t.draw(&mut q, fw, fh);
            }
            Window::Menu(s) => {
                s.draw(&mut q, fw, fh);
            }
            Window::Pause(p) => p.draw(&mut q, &self.store, fw, fh, font, Some(&art.boxes)),
            Window::Inventory(inv) => inv.draw(&mut q, &art.inventory, &shows, fw, fh, font),
            Window::Sheet(s) => s.draw(&mut q, &art.sheet, &shows, fw, fh, font),
            Window::Travel(_) => {}
            Window::Automap(_) => {
                let (plan, marked, table, yaw) = map.expect("the automap's views");
                draw_backdrop(&mut q, fw, fh, BLACK);
                let fill = match self.ext_background.filter(|_| table == Table::Exterior) {
                    Some(name) => extautomap::background(name),
                    None => dfo_ui::automap::background_fill(table, 1),
                };
                draw_window_marked(&mut q, &art.automap, m, fill, plan, None, yaw, "", font, Some(marked));
            }
            Window::History(h) => {
                draw_backdrop(&mut q, fw, fh, BLACK);
                h.draw(&mut q, Some(art.logbook), m, font);
            }
            Window::Journal(j) => {
                draw_backdrop(&mut q, fw, fh, BLACK);
                j.draw(&mut q, &shows, Some(art.logbook), font, &art.fonts[0], Some(&art.boxes), m);
            }
            Window::Spellbook(b) => {
                let rows = spell_rows(ctx);
                let points = (ctx.hud.magicka.0 as i64, ctx.hud.magicka.1 as i64);
                let (sheet, mask) = art.spell_sheets;
                let icons = b
                    .selected
                    .and_then(|i| ctx.player.spells.get(i))
                    .map(|s| SpellIcons::from_sheets(sheet, mask, s.icon as i32, s.target as i32, s.element as i32))
                    .unwrap_or_default();
                b.draw(&mut q, &rows, Some(art.spellbook), icons, points, font, Some(&art.boxes), m);
            }
            Window::Book(r) => r.draw(&mut q, art.book, &|n| art.book_font(n), fw, fh, m),
            Window::Talk(t) => t.draw(&mut q, font, fw, fh, m.s),
            Window::Choice(c) => c.draw(&mut q, font, fw, fh, m.s, Some(&art.boxes)),
            Window::Controls(c, staged, pop) => {
                c.draw(&mut q, staged, fw, fh, font, Some(&art.boxes));
                if let Some(pop) = pop {
                    pop.draw(&mut q, staged, fw, fh, font, &art.boxes);
                }
            }
            Window::Settings(s) => s.draw(&mut q, &self.store, fw, fh, font),
            Window::Merchant(s) => {
                s.draw(&mut q, fw, fh, font);
            }
            Window::Repair(s) => {
                s.draw(&mut q, fw, fh, font);
            }
            Window::Hall(h) => {
                h.draw(&mut q, &shows, fw, fh, font, Some(&art.boxes));
            }
            Window::Trade(t) => {
                // TradeWindow draws no doll: its pane is the base picture's stone
                t.draw(&mut q, &art.trade, &shows, fw, fh, font, Some(&art.boxes));
            }
            Window::Guild(g) => g.draw(&mut q, &shows, fw, fh, font),
            Window::Vendor(v) => v.draw(&mut q, &shows, fw, fh, font),
            Window::LevelUp(l) => l.draw(&mut q, &shows, fw, fh, font),
            Window::Prompt => {}
        }
        if let Some(l) = self.list.as_mut() {
            l.draw(&mut q, fw, fh, art.list_picker, font);
        }
        self.boxes.draw(&mut q, m, font, Some(&art.boxes));
        art.ui.draw(gpu, target, width, height, &q, None);
    }
}

/// What the player carries, kg: every item and the gold (a piece weighs 0.0025 kg, `carriedWeight`).
pub fn carried_kg(p: &Player) -> f64 {
    p.items.iter().map(|i| i.weight as f64).sum::<f64>() + p.gold.max(0) as f64 * 0.0025
}

/// `targetIconWeightText`: the weight to two places (whole when whole) over the most.
fn target_weight_text(kg: f64, most: i32) -> String {
    let kg = (kg * 100.0).round() / 100.0;
    if kg.fract() == 0.0 {
        format!("{kg:.0} / {most}")
    } else {
        format!("{kg:.2} / {most}")
    }
}

/// The worn piece the doll's slot `slot` shows.
fn worn_on_doll(p: &Player, slot: u32) -> Option<&Item> {
    p.items.iter().find(|i| i.worn.is_some() && i.look.as_ref().is_some_and(|l| l.slot == slot as i32))
}

/// A shop popup's answer: its request, and Exit closes it.
fn shop_act(i: ShopIntent) -> Act {
    match (shop_ask(&i), i) {
        (Some(ShopAsk::Exit), _) => Act::Dismiss(Intent::Shop(ShopAsk::Exit)),
        (Some(a), _) => Act::Send(Intent::Shop(a)),
        (None, _) => Act::None,
    }
}

/// DFU's default key (DialogShortcuts.txt) of the twenty exterior map hotkeys that act every frame they are held, by
/// W3C code and the (Shift, Ctrl, Alt) held with it: a key asks for exactly its own modifiers (CheckSetModifiers).
// shortcut: DialogShortcuts rebinding is not read; upgrade when the bindings carry the dialog shortcuts.
fn ext_held_hotkey(code: &str, mods: (bool, bool, bool)) -> Option<&'static str> {
    const KEYS: [(&str, (bool, bool, bool)); 20] = [
        ("ArrowUp", (false, false, false)),
        ("ArrowDown", (false, false, false)),
        ("ArrowLeft", (false, false, false)),
        ("ArrowRight", (false, false, false)),
        ("ArrowUp", (true, false, false)),
        ("ArrowDown", (true, false, false)),
        ("ArrowLeft", (true, false, false)),
        ("ArrowRight", (true, false, false)),
        ("ArrowLeft", (false, true, false)),
        ("ArrowRight", (false, true, false)),
        ("ArrowLeft", (false, false, true)),
        ("ArrowRight", (false, false, true)),
        ("PageUp", (false, false, false)),
        ("PageDown", (false, false, false)),
        ("NumpadAdd", (false, false, false)),
        ("NumpadSubtract", (false, false, false)),
        ("PageUp", (false, true, false)),
        ("PageDown", (false, true, false)),
        ("NumpadAdd", (false, true, false)),
        ("NumpadSubtract", (false, true, false)),
    ];
    let i = KEYS.iter().position(|k| *k == (code, mods))?;
    Some(extautomap::EXT_HOTKEYS_HELD[i])
}

/// DFU's default key (DialogShortcuts.txt) of the ten exterior map hotkeys that act once per press, by W3C code.
// shortcut: DialogShortcuts rebinding is not read; the chrome's buttons do the same.
fn ext_hotkey(code: &str) -> Option<&'static str> {
    let i = ["Tab", "Backspace", "Enter", "F2", "F3", "F4", "F5", "F6", "F7", "F8"].iter().position(|&c| c == code)?;
    Some(extautomap::EXT_HOTKEYS_DOWN[i])
}

/// One automap verb on its camera.
fn run_map_verb(v: &mut MapView, verb: &str, dt: f64, ctx: &Ctx) -> MapAct {
    let e = ctx.eye.map(f64::from);
    let frame = v.frame;
    match &mut v.cam {
        Cam::Town(c) => match frame {
            Some(f) => c.run_verb(verb, dt, f.at(e), f.size, 8.0),
            // shortcut: a place with no town shows its own floors, so its border jumps use a block's span.
            None => c.run_verb(verb, dt, (e[0], e[2]), (RDB_SPAN, RDB_SPAN), 8.0),
        },
        Cam::Dungeon(c) => c.run_verb(verb, dt, e),
    }
}

/// A map verb's ask beyond the camera: the next view mode remakes the plan; answers whether the map closes.
fn map_act(act: MapAct, mode: &mut ViewMode, plan_due: &mut bool) -> bool {
    if act == MapAct::NextViewMode {
        *mode = mode.next();
        *plan_due = true;
    }
    act == MapAct::Exit
}

const RDB_SPAN: f64 = dfo_ui::automap::RDB_SIDE * 8.0;

/// chapterRollTokens through layoutBookLines: the title centred in font 5, a blank, then each line left with a blank.
pub fn roll_lines(rows: &[String]) -> Vec<dfo_ui::book::BookLine> {
    use dfo_ui::book::BookLine;
    let blank = || BookLine { text: String::new(), center: false, font: 0 };
    let Some((title, lines)) = rows.split_first() else { return Vec::new() };
    let mut out = vec![BookLine { text: title.clone(), center: true, font: 5 }, blank()];
    for l in lines {
        out.extend([BookLine { text: l.clone(), center: false, font: 0 }, blank()]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Skill;

    fn player() -> Player {
        let item = |id, tab, worn| Item { id, name: format!("item {id}"), tab, stack: 1, worn, ..Item::default() };
        Player {
            items: vec![item(1, 0, None), item(2, 1, None), item(3, 0, None), item(4, 1, Some(4))],
            skills: vec![Skill { name: "Axe".into(), value: 30, page: 4, mastered: false }],
            ..Player::default()
        }
    }

    fn ctx(p: &Player) -> Ctx<'_> {
        Ctx { player: p, hud: Hud::default(), place: None, eye: [0.0; 3], yaw: 0.0 }
    }

    #[test]
    fn the_view_mode_verb_cycles_and_remakes_the_plan() {
        let (mut mode, mut due) = (ViewMode::Original, false);
        let mut seen = Vec::new();
        for _ in 0..3 {
            assert!(!map_act(MapAct::NextViewMode, &mut mode, &mut due));
            seen.push(mode);
        }
        assert_eq!(seen, [ViewMode::Extra, ViewMode::All, ViewMode::Original]);
        assert!(due);
        assert!(map_act(MapAct::Exit, &mut mode, &mut due));
    }

    #[test]
    fn the_town_maps_hotkeys_are_dfus_keys() {
        let verb = |c| ext_hotkey(c).and_then(extautomap::ext_hotkey_verb);
        let bg = |c| ext_hotkey(c).and_then(extautomap::ext_background_hotkey);
        assert_eq!(verb("Tab"), Some("ActionFocusPlayerPosition"));
        assert_eq!(verb("Enter"), Some("ActionSwitchToNextExteriorAutomapViewMode"));
        assert_eq!((bg("F5"), bg("F8")), (Some("original"), Some("alt3")));
        assert_eq!((verb("F6"), bg("Tab"), ext_hotkey("KeyW")), (None, None, None));
        // The held ones ask for exactly their own modifiers.
        let none = (false, false, false);
        assert_eq!(ext_held_hotkey("ArrowUp", none), Some("ExtAutomapMoveForward"));
        assert_eq!(ext_held_hotkey("ArrowUp", (true, false, false)), Some("ExtAutomapMoveToNorthLocationBorder"));
        assert_eq!(ext_held_hotkey("ArrowLeft", (false, true, false)), Some("ExtAutomapRotateLeft"));
        assert_eq!(ext_held_hotkey("ArrowRight", (false, false, true)), Some("ExtAutomapRotateAroundPlayerPosRight"));
        assert_eq!(ext_held_hotkey("NumpadSubtract", (false, true, false)), Some("ExtAutomapMaxZoom2"));
        assert_eq!(ext_held_hotkey("ArrowLeft", (true, true, false)), None, "two modifiers name no hotkey");
    }

    #[test]
    fn the_js_default_keys_open_the_screens() {
        let b = Bindings::defaults();
        let o = |k| opener(&b, k);
        assert_eq!(o(KeyCode::Escape), Some(Screen::Pause));
        assert_eq!(o(KeyCode::F5), Some(Screen::Sheet));
        assert_eq!(o(KeyCode::F6), Some(Screen::Inventory));
        assert_eq!(o(KeyCode::KeyM), Some(Screen::Automap));
        assert_eq!(o(KeyCode::KeyV), Some(Screen::Travel));
        assert_eq!(o(KeyCode::KeyL), Some(Screen::Logbook));
        assert_eq!(o(KeyCode::KeyN), Some(Screen::Notebook));
        assert_eq!(o(KeyCode::Backspace), Some(Screen::Spellbook));
        assert_eq!(o(KeyCode::KeyF), Some(Screen::Guild));
        assert_eq!(o(KeyCode::F12), Some(Screen::Settings));
        assert_eq!(o(KeyCode::KeyW), None);
        // No opener is also a game action: a key does one thing.
        assert!(OPENERS.iter().all(|(a, _)| crate::input::action_of(a).is_none()));
        assert_eq!(format!("{:?}", KeyCode::KeyY), "KeyY", "winit's names are the JS's e.code");
        for (n, s) in Screen::NAMES {
            assert_eq!(Screen::from_name(n), Some(s));
        }
        // A rebound key opens its screen.
        let mut st = Staged::new(&b);
        st.replace("Inventory", "KeyK");
        assert_eq!(opener(&st.b, KeyCode::KeyK), Some(Screen::Inventory));
        assert_eq!(opener(&st.b, KeyCode::F6), None);
    }

    #[test]
    fn inventory_presses_become_item_intents() {
        let p = player();
        let bag = tab_items(&p, Tab::Weapons);
        assert_eq!(bag.iter().map(|i| i.id).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(tab_items(&p, Tab::Magic).len(), 1, "the worn ring is not in the bag");
        assert_eq!(item_intent(bag[1], Mode::Equip), Some(Intent::Equip { item: 3 }));
        assert_eq!(item_intent(bag[1], Mode::Remove), Some(Intent::DropItem { item: 3 }));
        assert_eq!(item_intent(bag[1], Mode::Use), Some(Intent::UseItem { item: 3 }));
        assert_eq!(item_intent(bag[1], Mode::Info), None);
        let ring = worn_at(&p, 4).unwrap();
        assert_eq!(item_intent(ring, Mode::Equip), Some(Intent::Unequip { item: 4 }));
        assert_eq!(item_intent(ring, Mode::Remove), Some(Intent::Unequip { item: 4 }));
    }

    #[test]
    fn a_spell_the_magicka_cannot_pay_is_dimmed() {
        let p = Player {
            spells: vec![
                dfo_intent::Spell { name: "Heal".into(), cost: 9, ..Default::default() },
                dfo_intent::Spell { name: "Fireball".into(), cost: 40, ..Default::default() },
            ],
            ..Player::default()
        };
        let ctx = Ctx { hud: Hud { magicka: (20.0, 60.0), ..Hud::default() }, ..ctx(&p) };
        let rows = spell_rows(&ctx);
        assert_eq!((rows[0].dim, rows[1].dim), (false, true));
    }

    #[test]
    fn without_art_no_screen_opens_and_keys_go_to_the_game() {
        let p = player();
        let ctx = ctx(&p);
        let mut s = Screens::new(None, None);
        assert!(!s.key(KeyCode::F6, true, false, &ctx) && !s.is_open());
        assert!(!s.key(KeyCode::KeyW, true, false, &ctx));
        assert!(!s.click(10.0, 10.0, false, &ctx));
    }

    #[test]
    fn a_raise_clicks_when_the_worlds_answer_moves_the_pool() {
        let mut s = Screens::new(None, None);
        let mut p = Player { level_up: Some(dfo_intent::LevelUp { pool: 3, ..Default::default() }), ..player() };
        s.pool_was = Some(3);
        s.watch(&ctx(&p));
        assert!(s.sounds.is_empty(), "no answer yet: no click, and the raise is still awaited");
        p.level_up.as_mut().unwrap().pool = 2;
        s.watch(&ctx(&p));
        s.watch(&ctx(&p));
        assert_eq!(s.sounds, [BUTTON_CLICK]);
    }

    #[test]
    fn a_question_the_world_drops_leaves_no_box() {
        let mut s = Screens::new(None, None);
        let mut p = player();
        p.prompt = Some(dfo_intent::Prompt { id: 7, rows: vec!["Take part in PvP?".into()], yes_no: true });
        s.watch(&ctx(&p));
        assert!(!s.boxes.done());
        p.prompt = None;
        s.watch(&ctx(&p));
        assert!(s.boxes.done() && s.asks.is_empty());
    }

    #[test]
    fn a_talk_has_its_window_and_answers_by_number() {
        let one = Talk { lines: vec!["Well met.".into()], options: vec![] };
        assert!(matches!(talk_window(&one), Window::Talk(_)));
        let asked = Talk { lines: vec!["Well?".into()], options: vec!["Yes".into(), "No".into()] };
        let Window::Choice(c) = talk_window(&asked) else { panic!("options take the choice window") };
        assert_eq!(c.options[1].label, "2 - No");
        assert_eq!(c.key("Digit2"), ChoiceIntent::Pick("Digit2".into()));
    }

    #[test]
    fn a_host_box_answers_its_host_and_outlives_the_worlds_watch() {
        let p = player();
        let mut s = Screens::new(None, None);
        let b = crate::hosts::windows::HostBox {
            screen: "portalBook",
            lines: vec!["Forget which spot?".into()],
            options: vec![("Digit1".into(), "1 - Home".into())],
        };
        assert!(!s.stand_box(&b), "no art: nothing stands");
        let options = vec![ChoiceOption { code: "Digit1".into(), label: "1 - Home".into() }];
        s.open = Some((Screen::Talk, Window::Choice(ChoiceWindow::new(b.lines.clone(), options))));
        s.host_box = Some(b.screen);
        s.watch(&ctx(&p));
        assert!(s.is_open(), "the world has no talk, but the host's box stays");
        // A pick's routing needs the art (route reads it); the box's own key mapping is the Choice window's.
        s.close();
        assert!(!s.is_open() && s.host_box.is_none(), "a shut box answers no host");
    }

    #[test]
    fn the_bay_pixel_is_the_bays_own() {
        let at = |px, py| Place::Exterior { px, py, region: String::new(), location: String::new() };
        assert_eq!(bay_pixel(Some(&at(200, 150))), Some((200, 150)));
        assert_eq!(bay_pixel(Some(&at(-300, 150))), None, "past the Bay");
        assert_eq!(bay_pixel(None), None);
    }

    #[test]
    fn the_teleport_door_opens_the_travel_map_armed() {
        let p = Player { door: Some(TELEPORT_MAP_DOOR.into()), ..Player::default() };
        assert_eq!(world_screen(&p), Some(Screen::Travel));
        assert_eq!(world_screen(&Player::default()), None);
    }
}
