//! The classic screens over the world, opened as the JS opens them: src/ui/input.js's action table over
//! src/systems/inputActions.js DEFAULT_BINDINGS (Escape the pause window, F5 the character sheet, F6 the inventory,
//! Backspace the spellbook, L the logbook, N the notebook, M the automap, V the travel map). The title and the start
//! menu follow the intro; a talk opens when the source says one is open, a book when the source says one was read.
//!
//! While a screen is up it takes every key and click (the game's own input stops, as in the JS), the same key closes
//! it again, and what the player asks of the world (wear, drop, use, travel, ready a spell, answer a talk) goes to the
//! [`WorldSource`] as an [`Intent`]. The windows are dfo-ui's; they decide nothing and neither does this.

use std::sync::LazyLock;

use dfo_assets::book::BookFile;
use dfo_intent::{Hud, Intent, Item, Place, Player, Talk, WorldSource};
use dfo_render::{wgpu, Gpu, SceneData};
use dfo_ui::automap::{draw_window, Chrome};
use dfo_ui::book::{layout_book_lines, BookIntent, BookReader};
use dfo_ui::charsheet::{CharSheet, CharSheetState, Rollout, SheetIntent, SkillRow};
use dfo_ui::hud::Art;
use dfo_ui::inventory::{InvIntent, InventoryState, InventoryWindow, ItemCell, Mode, Tab, TABS};
use dfo_ui::journal::{JournalIntent, JournalMode, JournalState, JournalToken, QuestJournal, TokenKind};
use dfo_ui::menu::{PauseIntent, PauseState, PauseWindow, StartAction, StartWindow, TitleScreen};
use dfo_ui::native::{draw_backdrop, draw_rect, native_metrics, point_to_native, BLACK};
use dfo_ui::spellbook::{SpellIcons, SpellIntent, SpellRow, Spellbook};
use dfo_ui::talk::{ChoiceIntent, ChoiceOption, ChoiceWindow, TalkWindow};
use dfo_ui::travelmap::{Filters, TravelIntent, TravelMap};
use dfo_ui::{Quads, TexId};
use winit::keyboard::KeyCode;

use crate::screenart::ScreenArt;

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
}

impl Screen {
    pub const NAMES: [(&'static str, Screen); 12] = [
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
    ];

    pub fn from_name(name: &str) -> Option<Screen> {
        Screen::NAMES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
    }
}

/// DEFAULT_BINDINGS' rows that open a screen while none is up; each closes its own screen again.
pub const OPENERS: &[(KeyCode, Screen)] = &[
    (KeyCode::Escape, Screen::Pause),
    (KeyCode::F5, Screen::Sheet),
    (KeyCode::F6, Screen::Inventory),
    (KeyCode::Backspace, Screen::Spellbook),
    (KeyCode::KeyL, Screen::Logbook),
    (KeyCode::KeyN, Screen::Notebook),
    (KeyCode::KeyM, Screen::Automap),
    (KeyCode::KeyV, Screen::Travel),
];

pub fn opener(code: KeyCode) -> Option<Screen> {
    OPENERS.iter().find(|(k, _)| *k == code).map(|(_, s)| *s)
}

/// The pause window's settings. They are the client's own: the volumes go to its sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub sound: f64,
    pub music: f64,
    pub quality: i32,
    pub large_hud: bool,
    pub head_bobbing: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { sound: 0.5, music: 0.5, quality: 3, large_hud: false, head_bobbing: true }
    }
}

impl PauseState for Settings {
    fn sound_volume(&self) -> f64 {
        self.sound
    }
    fn music_volume(&self) -> f64 {
        self.music
    }
    fn quality_level(&self) -> i32 {
        self.quality
    }
    fn large_hud(&self) -> bool {
        self.large_hud
    }
    fn head_bobbing(&self) -> bool {
        self.head_bobbing
    }
    fn version(&self) -> String {
        concat!("DFO Online ", env!("CARGO_PKG_VERSION")).into()
    }
}

/// What the screens read from the world: the player, the HUD's values and the place.
pub struct Ctx<'a> {
    pub player: &'a Player,
    pub hud: Hud,
    pub place: Option<&'a Place>,
}

static NO_PLAYER: LazyLock<Player> = LazyLock::new(Player::default);

impl<'a> Ctx<'a> {
    pub fn of(source: &'a dyn WorldSource) -> Ctx<'a> {
        let view = source.view();
        Ctx { player: source.player().unwrap_or(&NO_PLAYER), hud: view.hud, place: view.place.as_ref() }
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

enum Window {
    Title(TitleScreen),
    Menu(StartWindow),
    Pause(PauseWindow),
    Inventory(InventoryWindow),
    Sheet(CharSheet),
    Travel(TravelMap),
    Automap,
    Journal(QuestJournal),
    Spellbook(Spellbook),
    Book(BookReader),
    Talk(TalkWindow),
    Choice(ChoiceWindow),
}

/// One input as a window takes it: a key's down edge (`code` the JS's `e.code`), a press at native pixels (None off
/// the 320x200 frame), or the wheel.
#[derive(Clone, Copy)]
enum Ev<'a> {
    Key { code: &'a str, repeat: bool, toggle: bool },
    Click { at: Option<(f64, f64)>, right: bool },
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
}

/// The screen states the player sees through, and the window up, if any.
pub struct Screens {
    open: Option<(Screen, Window)>,
    pub art: Option<ScreenArt>,
    pub settings: Settings,
    /// A setting changed: the client applies them.
    pub settings_changed: bool,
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
    /// The automap's top view is made at its next draw.
    plan_due: bool,
}

/// The player's data as dfo-ui's windows read it.
struct Shows<'a> {
    ctx: &'a Ctx<'a>,
    art: &'a ScreenArt,
    info: Option<u64>,
}

impl Shows<'_> {
    fn icon(&self, item: &Item) -> Option<Art> {
        self.art.icons.get(&item.icon).copied().flatten()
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
        rows.map(|s| SkillRow { name: s.name.clone(), value: s.value, recently_increased: false, mastered: false })
            .collect()
    }
    // shortcut: no hand-to-hand damage line, master skills or rollout; the seam carries none yet.
    fn hand_to_hand(&self, _page: usize) -> Option<String> {
        None
    }
    fn skill_footer(&self, _page: usize) -> Vec<(char, String)> {
        Vec::new()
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
        Vec::new()
    }
    fn using_wagon(&self) -> bool {
        false
    }
    fn doll(&self) -> Option<TexId> {
        self.art.doll
    }
    fn armor_labels(&self) -> Option<[i32; 7]> {
        None
    }
    fn accessory(&self, slot: usize) -> Option<Art> {
        worn_at(self.ctx.player, slot).and_then(|i| self.icon(i))
    }
    fn local_target(&self) -> (Option<Art>, String) {
        let (carried, most) = self.ctx.player.encumbrance;
        (self.art.container, format!("{carried}/{most}"))
    }
    fn remote_target(&self) -> (Option<Art>, String) {
        (None, String::new())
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
            JournalMode::FinishedQuests | JournalMode::Messages => return Vec::new(),
        };
        let token = |l: &String| JournalToken { kind: TokenKind::Text, text: l.clone() };
        entries.iter().map(|e| e.iter().map(token).collect()).collect()
    }
}

impl Screens {
    pub fn new(art: Option<ScreenArt>) -> Screens {
        Screens {
            open: None,
            art,
            settings: Settings::default(),
            settings_changed: false,
            quit: false,
            intents: Vec::new(),
            talk_seen: None,
            info: None,
            size: (1.0, 1.0),
            clock: 0.0,
            plan_due: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn shown(&self) -> Option<Screen> {
        self.open.as_ref().map(|(s, _)| *s)
    }

    /// Open `screen` over whatever is up; false when it cannot show (no ARENA2, no talk, a book named by
    /// [`Screens::open_book`] only).
    pub fn open(&mut self, screen: Screen, ctx: &Ctx) -> bool {
        let Some(art) = self.art.as_mut() else { return false };
        let w = match screen {
            Screen::Title => Window::Title(TitleScreen { art: Some(art.title) }),
            Screen::Menu => Window::Menu(StartWindow { art: Some(art.menu) }),
            Screen::Pause => Window::Pause(PauseWindow::new(art.pause)),
            Screen::Inventory => Window::Inventory(InventoryWindow::default()),
            Screen::Sheet => Window::Sheet(CharSheet::default()),
            Screen::Travel => match art.open_world(bay_pixel(ctx.place)) {
                Ok(_) => Window::Travel(TravelMap::new(Filters::default())),
                Err(e) => {
                    eprintln!("dfo-app: no travel map ({e})");
                    return false;
                }
            },
            Screen::Automap => {
                self.plan_due = true;
                Window::Automap
            }
            Screen::Logbook => Window::Journal(QuestJournal::new(JournalMode::ActiveQuests)),
            Screen::Notebook => Window::Journal(QuestJournal::new(JournalMode::Notebook)),
            Screen::Spellbook => Window::Spellbook(Spellbook::new(false, &spell_rows(ctx))),
            Screen::Book => return false,
            Screen::Talk => match &ctx.player.talk {
                Some(t) => {
                    self.talk_seen = Some(t.clone());
                    talk_window(t)
                }
                None => return false,
            },
        };
        self.open = Some((screen, w));
        self.info = None;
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

    fn close(&mut self) {
        self.open = None;
    }

    /// A key went down or up. True when a screen took it (one is up, or the key opened one).
    pub fn key(&mut self, code: KeyCode, down: bool, repeat: bool, ctx: &Ctx) -> bool {
        // winit names its keys by the W3C codes, the JS's `e.code`.
        let name = format!("{code:?}");
        let Some((shown, w)) = self.open.as_mut() else {
            return down && !repeat && opener(code).is_some_and(|s| self.open(s, ctx));
        };
        if !down {
            if let Window::Pause(p) = w {
                if p.key_up(&name) == PauseIntent::Continue {
                    self.close();
                }
            }
            return true;
        }
        let toggle = !repeat && opener(code) == Some(*shown);
        // The pause window closes on Escape's release; the spellbook and the travel map are told of their key.
        if toggle && !matches!(shown, Screen::Pause | Screen::Spellbook | Screen::Travel) {
            self.close();
            return true;
        }
        self.route(Ev::Key { code: &name, repeat, toggle }, ctx);
        true
    }

    /// A press at window pixels `(x, y)`. True when a screen took it.
    pub fn click(&mut self, x: f64, y: f64, right: bool, ctx: &Ctx) -> bool {
        let at = point_to_native(native_metrics(self.size.0, self.size.1), x, y);
        self.is_open() && self.route(Ev::Click { at, right }, ctx)
    }

    /// The pointer moved to window pixels `(x, y)`: the travel map's and the spellbook's hover.
    pub fn pointer(&mut self, x: f64, y: f64, ctx: &Ctx) {
        let Some((vx, vy)) = point_to_native(native_metrics(self.size.0, self.size.1), x, y) else { return };
        match (self.open.as_mut(), self.art.as_ref()) {
            (Some((_, Window::Travel(t))), Some(art)) => {
                if let Some(world) = art.world.as_ref() {
                    t.hover(world, &art.travel, vx, vy, false);
                }
            }
            (Some((_, Window::Spellbook(b))), _) => b.hover(ctx.player.spells.len(), vx, vy),
            _ => {}
        }
    }

    /// The wheel turned (positive: down the page).
    pub fn wheel(&mut self, dy: f64, ctx: &Ctx) {
        self.route(Ev::Wheel(dy), ctx);
    }

    /// The world's talk opens when it changes and no other screen is up; it closes when the world ends it.
    pub fn watch(&mut self, ctx: &Ctx) {
        let talk = ctx.player.talk.as_ref();
        let talking = self.shown() == Some(Screen::Talk);
        // An ended talk is forgotten even under another screen, so the same greeting opens again next time.
        if talk.is_none() {
            self.talk_seen = None;
            if talking {
                self.close();
            }
            return;
        }
        if talk != self.talk_seen.as_ref() && (talking || !self.is_open()) {
            self.open(Screen::Talk, ctx);
        }
    }

    /// Once a frame: the windows' clocks.
    pub fn frame(&mut self, dt: f64) {
        self.clock += dt;
        if let Some((_, Window::Travel(t))) = &mut self.open {
            t.tick(dt);
        }
    }

    /// Hand one input to the window up and carry out its answer.
    fn route(&mut self, ev: Ev, ctx: &Ctx) -> bool {
        let (Some((_, w)), Some(art)) = (self.open.as_mut(), self.art.as_ref()) else { return false };
        let shows = Shows { ctx, art, info: self.info };
        let p = ctx.player;
        let act = match w {
            Window::Title(_) => match ev {
                Ev::Wheel(_) => Act::None,
                _ => Act::Open(Screen::Menu),
            },
            Window::Menu(m) => match ev {
                Ev::Click { at: Some((x, y)), right: false } => match m.click(x, y) {
                    Some(StartAction::Exit) => Act::Quit,
                    Some(StartAction::Load | StartAction::NewGame) => Act::Close,
                    None => Act::None,
                },
                _ => Act::None,
            },
            Window::Pause(pw) => {
                let a = match ev {
                    Ev::Key { code, repeat, .. } => pw.key_down(code, repeat),
                    Ev::Click { at: Some((x, y)), right: false } => pw.click(&self.settings, x, y, Vec::new),
                    _ => PauseIntent::None,
                };
                let s = &mut self.settings;
                match a {
                    PauseIntent::Continue => Act::Close,
                    PauseIntent::ExitToMenu => Act::Open(Screen::Menu),
                    PauseIntent::Save | PauseIntent::Load => {
                        pw.note(vec!["The server keeps your game.".into()]);
                        Act::None
                    }
                    // shortcut: no controls (key binding) window yet; port controlsWindow.js to rebind keys.
                    PauseIntent::Controls => {
                        pw.note(vec!["This client has no controls window yet.".into()]);
                        Act::None
                    }
                    PauseIntent::SetSoundVolume(v) => {
                        s.sound = v;
                        Act::Settings
                    }
                    PauseIntent::SetMusicVolume(v) => {
                        s.music = v;
                        Act::Settings
                    }
                    PauseIntent::SetQuality(v) => {
                        s.quality = v;
                        Act::Settings
                    }
                    PauseIntent::SetLargeHud(v) => {
                        s.large_hud = v;
                        Act::Settings
                    }
                    PauseIntent::SetHeadBobbing(v) => {
                        s.head_bobbing = v;
                        Act::Settings
                    }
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
                    InvIntent::LocalItem(i, mode) => item(tab_items(p, inv.tab).get(i).copied(), mode),
                    InvIntent::Accessory(slot, mode) => item(worn_at(p, slot), mode),
                    // shortcut: the remote pile, the wagon, gold and the doll's slots are not on the seam yet.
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
                    _ => Act::None,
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
                    TravelIntent::Travel { region, map_index } => match world.pixel_of(region, map_index) {
                        Some((px, py)) => Act::SendClose(Intent::Travel { px, py }),
                        None => Act::Close,
                    },
                    // shortcut: no find field or list picker yet; Find and the list do nothing.
                    _ => Act::None,
                }
            }
            // shortcut: the automap's buttons (zoom, rotate, levels) do nothing yet; wire AutomapChrome to a camera.
            Window::Automap => match ev {
                Ev::Key { code: "Escape", .. } => Act::Close,
                _ => Act::None,
            },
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
                    // shortcut: moving, removing and writing notes are not on the seam yet.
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
                    // shortcut: deleting, sorting, renaming and buying spells are not on the seam yet.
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
                    Ev::Wheel(_) => false,
                };
                if closes {
                    Act::SendClose(Intent::Goodbye)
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
                    Ev::Wheel(_) => ChoiceIntent::None,
                };
                match a {
                    ChoiceIntent::Pick(code) => match (0..9).find(|&i| answer_code(i) == code) {
                        Some(i) => Act::SendClose(Intent::TalkPick(i as u8)),
                        None => Act::None,
                    },
                    ChoiceIntent::Close => Act::SendClose(Intent::Goodbye),
                    ChoiceIntent::None => Act::None,
                }
            }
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
        }
        true
    }

    /// Draw the window up over `target` (`width` x `height`). The automap's view is the place's `scene` from above
    /// about `eye`, cut at the eye when `inside`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        (width, height): (u32, u32),
        ctx: &Ctx,
        scene: &SceneData,
        eye: [f32; 3],
        inside: bool,
    ) {
        let (Some((_, w)), Some(art)) = (self.open.as_mut(), self.art.as_mut()) else { return };
        self.size = (width as f64, height as f64);
        let (fw, fh) = self.size;
        let m = native_metrics(fw, fh);
        match w {
            Window::Inventory(_) => art.load_icons(gpu, ctx.player.items.iter().map(|i| i.icon)),
            Window::Automap if self.plan_due => {
                art.make_plan(gpu, scene, eye, inside);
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
        let art = &*art;
        let shows = Shows { ctx, art, info: self.info };
        let font = art.font();
        match w {
            Window::Title(t) => {
                t.draw(&mut q, fw, fh);
            }
            Window::Menu(s) => {
                s.draw(&mut q, fw, fh);
            }
            Window::Pause(p) => p.draw(&mut q, &self.settings, fw, fh, font, Some(&art.boxes)),
            Window::Inventory(inv) => inv.draw(&mut q, &art.inventory, &shows, fw, fh, font),
            Window::Sheet(s) => s.draw(&mut q, &art.sheet, &shows, fw, fh, font),
            Window::Travel(_) => {}
            Window::Automap => {
                draw_backdrop(&mut q, fw, fh, BLACK);
                draw_window(&mut q, &art.automap, m, None, art.plan, None, 0.0, "", font);
                // The player stands at the panel's centre: the view is centred on the eye.
                let p = Chrome::Panel.rect();
                draw_rect(&mut q, m, p.x + p.w / 2.0 - 1.5, p.y + p.h / 2.0 - 1.5, 3.0, 3.0, [1.0, 0.1, 0.1, 1.0]);
            }
            Window::Journal(j) => {
                draw_backdrop(&mut q, fw, fh, BLACK);
                j.draw(&mut q, &shows, Some(art.logbook), font, &art.fonts[0], Some(&art.boxes), m);
            }
            Window::Spellbook(b) => {
                let rows = spell_rows(ctx);
                let points = (ctx.hud.magicka.0 as i64, ctx.hud.magicka.1 as i64);
                b.draw(&mut q, &rows, Some(art.spellbook), SpellIcons::default(), points, font, Some(&art.boxes), m);
            }
            Window::Book(r) => r.draw(&mut q, art.book, &|n| art.book_font(n), fw, fh, m),
            Window::Talk(t) => t.draw(&mut q, font, fw, fh, m.s),
            Window::Choice(c) => c.draw(&mut q, font, fw, fh, m.s, Some(&art.boxes)),
        }
        art.ui.draw(gpu, target, width, height, &q, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Skill;

    fn player() -> Player {
        let item = |id, tab, worn| Item { id, name: format!("item {id}"), tab, stack: 1, worn, ..Item::default() };
        Player {
            items: vec![item(1, 0, None), item(2, 1, None), item(3, 0, None), item(4, 1, Some(4))],
            skills: vec![Skill { name: "Axe".into(), value: 30, page: 4 }],
            ..Player::default()
        }
    }

    #[test]
    fn the_js_default_keys_open_the_screens() {
        assert_eq!(opener(KeyCode::Escape), Some(Screen::Pause));
        assert_eq!(opener(KeyCode::F5), Some(Screen::Sheet));
        assert_eq!(opener(KeyCode::F6), Some(Screen::Inventory));
        assert_eq!(opener(KeyCode::KeyM), Some(Screen::Automap));
        assert_eq!(opener(KeyCode::KeyV), Some(Screen::Travel));
        assert_eq!(opener(KeyCode::KeyL), Some(Screen::Logbook));
        assert_eq!(opener(KeyCode::KeyN), Some(Screen::Notebook));
        assert_eq!(opener(KeyCode::Backspace), Some(Screen::Spellbook));
        assert_eq!(opener(KeyCode::KeyW), None);
        // No opener is also a game binding: a key does one thing.
        assert!(OPENERS
            .iter()
            .all(|(k, _)| crate::input::BINDINGS.iter().all(|(b, _)| *b != crate::input::Button::Key(*k))));
        assert_eq!(format!("{:?}", KeyCode::KeyY), "KeyY", "winit's names are the JS's e.code");
        for (n, s) in Screen::NAMES {
            assert_eq!(Screen::from_name(n), Some(s));
        }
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
                dfo_intent::Spell { name: "Heal".into(), cost: 9, effects: vec![] },
                dfo_intent::Spell { name: "Fireball".into(), cost: 40, effects: vec![] },
            ],
            ..Player::default()
        };
        let ctx = Ctx { player: &p, hud: Hud { magicka: (20.0, 60.0), ..Hud::default() }, place: None };
        let rows = spell_rows(&ctx);
        assert_eq!((rows[0].dim, rows[1].dim), (false, true));
    }

    #[test]
    fn without_art_no_screen_opens_and_keys_go_to_the_game() {
        let p = player();
        let ctx = Ctx { player: &p, hud: Hud::default(), place: None };
        let mut s = Screens::new(None);
        assert!(!s.key(KeyCode::F6, true, false, &ctx) && !s.is_open());
        assert!(!s.key(KeyCode::KeyW, true, false, &ctx));
        assert!(!s.click(10.0, 10.0, false, &ctx));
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
    fn the_bay_pixel_is_the_bays_own() {
        let at = |px, py| Place::Exterior { px, py, region: String::new(), location: String::new() };
        assert_eq!(bay_pixel(Some(&at(200, 150))), Some((200, 150)));
        assert_eq!(bay_pixel(Some(&at(-300, 150))), None, "past the Bay");
        assert_eq!(bay_pixel(None), None);
    }
}
