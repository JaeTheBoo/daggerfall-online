//! Ports `src/ui/enhanced/enhancedMenu.js`: the front door and the pause menu.
//!
//! - The boot door's face (`renderHome`): the wordmark, the two questions (Online, Offline) and the offline doors
//!   (`drawDoors`, `HOME_OFFLINE`), the classic skin's one list, the foot's plaques (Tutorials, Settings, Overhauls,
//!   Screenshots, About) and the profile mark.
//! - The boot shell (`renderInto`): the rail of sections and the open section's pane.
//! - The pause face: the window with its tabs (`PAUSE_TABS`), each a journal of a rail and a page, the System tab's
//!   panes (`SYSTEM_PANES`), the marks top-right (profile, hourglass, envelope, laurel, gem), the world's clock, and
//!   the windows they open (account, post, season - their own modules).
//! - The Settings screen (`paneSettings`): the tabs, the toolbar (search, filters, All off, Restore, Reset), the rows
//!   by section - each a switch or choice bar (a Features tile, `featureTile`), a stepper or a value - and the help
//!   pane, or the bindings (`enhanced_controls`) on the Controls tab.
//! - The Overhauls pane (`paneOverhauls`): the Texture, Sound and UI cards. THE UI CARD SWITCHES THE SKIN AT RUN TIME:
//!   Classic, Enhanced and Enhanced Plus, and under Enhanced Plus its colours (Slate, Stone, Iron, Ember, Forest,
//!   Night), its cursor, the item hover card and the controller rows. Its press answers `SetSkin` / `SetPlusTheme`.
//!
//! Departures:
//! - Every pane's contents come in as data (`MenuData`): the saves' cards, the settings' rows with their words already
//!   said (`src/ui/settings/settingsCopy.js`, `src/ui/settings/settingsLaw.js`), the journal's rail and page as `Block`s. The panes other modules
//!   draw in the JS (Growth, Holdings, Family, Tutorials, Screenshots, the professions' pages, the credits) arrive the
//!   same way; their own drawing is theirs to port.
//! - The UI card offers the Rust client's three skins (`skin::Skin`), plain Enhanced among them (retired in the JS;
//!   its card reuses the Enhanced Plus card's words). GrimoireUI and DFO Grimoire are not offered: the Rust client
//!   has no Grimoire dress. The text font row and the controller legend's pad glyphs are not drawn.
//! - The wordmark is a picture in the JS; here it is the words "DFO Online". The animated pixel sky is the kit's
//!   backdrop; the gold diamonds beside a lit door are the kit's own marks. Long panes scroll by `scroll`.
//! - Under plain Enhanced the doors are words that light on hover; under Plus they are buttons (`MENU_CSS`).

use crate::kit::{Look, Rect, Role};
use crate::menu::enhanced_account::{self, AccountData, AccountRequest};
use crate::menu::enhanced_controls::{self, ControlsData, ControlsRequest};
use crate::menu::enhanced_post::{self, PostData, PostRequest};
use crate::menu::enhanced_season::{self, SeasonData, SeasonRequest};
use crate::menu::parts::{self, act_w, acts, clip, press, Act, Flow, Tone, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::skin::{Skin, PLUS_THEMES};
use crate::tones::{alpha, c, frame, tokens};

// ── the doors and the rails ─────────────────────────────────────────────

/// A section of the menu: a door on the rail, and the pane it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    Home,
    Online,
    Continue,
    New,
    Load,
    Test,
    Settings,
    Overhauls,
    Tutorials,
    Screenshots,
    About,
    Begin,
    Resume,
    Save,
    Exit,
}

impl Section {
    /// `idOf(label)`.
    pub fn id(self) -> &'static str {
        match self {
            Section::Home => "home",
            Section::Online => "online",
            Section::Continue => "continue",
            Section::New => "new",
            Section::Load => "load",
            Section::Test => "test",
            Section::Settings => "settings",
            Section::Overhauls => "overhauls",
            Section::Tutorials => "tutorials",
            Section::Screenshots => "screenshots",
            Section::About => "about",
            Section::Begin => "begin",
            Section::Resume => "resume",
            Section::Save => "save",
            Section::Exit => "exit",
        }
    }
    /// `RAIL_TEXT`: the rail's word.
    pub fn label(self) -> &'static str {
        match self {
            Section::Home => "Main menu",
            Section::Online => "Online",
            Section::Continue => "Continue",
            Section::New => "New Game",
            Section::Load => "Load Game",
            Section::Test => "Test Room",
            Section::Settings => "Settings",
            Section::Overhauls => "Overhauls",
            Section::Tutorials => "Tutorials",
            Section::Screenshots => "Screenshots",
            Section::About => "About",
            Section::Begin => "Begin",
            Section::Resume => "Resume",
            Section::Save => "Save Game",
            Section::Exit => "Exit",
        }
    }
    /// `RAIL_ACTS`: a rail entry that acts rather than navigates.
    pub fn acts(self) -> bool {
        self == Section::Resume
    }
}

/// `SECTIONS_BOOT`.
pub const SECTIONS_BOOT: [Section; 10] = [
    Section::Online,
    Section::Continue,
    Section::New,
    Section::Load,
    Section::Test,
    Section::Settings,
    Section::Overhauls,
    Section::Tutorials,
    Section::Screenshots,
    Section::About,
];
/// `SECTIONS_CLASSIC`: the classic skin's boot rail.
pub const SECTIONS_CLASSIC: [Section; 7] = [
    Section::Begin,
    Section::Online,
    Section::Settings,
    Section::Overhauls,
    Section::Tutorials,
    Section::Screenshots,
    Section::About,
];
/// `SECTIONS_PAUSE`.
pub const SECTIONS_PAUSE: [Section; 9] = [
    Section::Resume,
    Section::Save,
    Section::Load,
    Section::Settings,
    Section::Overhauls,
    Section::Tutorials,
    Section::Screenshots,
    Section::About,
    Section::Exit,
];
/// `HOME_OFFLINE`: the doors behind Offline.
pub const HOME_OFFLINE: [Section; 4] = [Section::Continue, Section::New, Section::Load, Section::Test];
/// `HOME_LINKS`: the two small doors under the two questions.
pub const HOME_LINKS: [Section; 2] = [Section::Settings, Section::Overhauls];

/// `offlineSection`: one of Offline's (its Escape lands back on the offline doors).
pub fn offline_section(s: Section) -> bool {
    HOME_OFFLINE.contains(&s)
}

/// Where the enhanced front door stands (`homeLevel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeLevel {
    Top,
    Offline,
    Where,
    Private,
}

/// The front door, or the pause menu over a running game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Boot,
    Pause,
}

/// `PAUSE_TABS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PauseTab {
    Quests,
    Stats,
    Growth,
    Holdings,
    Family,
    Tutorials,
    System,
}

impl PauseTab {
    pub const ALL: [PauseTab; 7] = [
        PauseTab::Quests,
        PauseTab::Stats,
        PauseTab::Growth,
        PauseTab::Holdings,
        PauseTab::Family,
        PauseTab::Tutorials,
        PauseTab::System,
    ];
    pub fn id(self) -> &'static str {
        match self {
            PauseTab::Quests => "quests",
            PauseTab::Stats => "stats",
            PauseTab::Growth => "growth",
            PauseTab::Holdings => "holdings",
            PauseTab::Family => "family",
            PauseTab::Tutorials => "tutorials",
            PauseTab::System => "system",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            PauseTab::Quests => "Quests",
            PauseTab::Stats => "Stats",
            PauseTab::Growth => "Growth",
            PauseTab::Holdings => "Holdings",
            PauseTab::Family => "Family",
            PauseTab::Tutorials => "Tutorials",
            PauseTab::System => "System",
        }
    }
    /// A landing's tab by id (`PAUSE_TAB_IDS`).
    pub fn parse(id: &str) -> Option<PauseTab> {
        PauseTab::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// `PAUSE_TAB_IDS`.
pub fn pause_tab_ids() -> [&'static str; 7] {
    PauseTab::ALL.map(PauseTab::id)
}

/// `SYSTEM_PANES`: the System tab's rail.
pub const SYSTEM_PANES: [Section; 8] = [
    Section::Resume,
    Section::Save,
    Section::Load,
    Section::Settings,
    Section::Overhauls,
    Section::Screenshots,
    Section::About,
    Section::Exit,
];

/// `STATS_SECTIONS`: the Stats tab's own pages (the professions' and the vendor's follow when shown).
pub const STATS_SECTIONS: [(&str, &str); 6] = [
    ("character", "Character"),
    ("attributes", "Attributes"),
    ("skills", "Skills"),
    ("specials", "Advantages"),
    ("standing", "Standing"),
    ("effects", "Effects"),
];

/// vendorPage.js `VENDOR_PAGE_SECTIONS`: the Vendor page, on the Stats tab's rail after the professions'.
pub const VENDOR_PAGE_SECTIONS: [(&str, &str); 1] = [("vendor", "Vendor")];
/// The door the Vendor page's rail entry opens: the client asks `door` / `vendor`, and vendorPage's host answers.
pub const VENDOR_DOOR: &str = "vendor";

/// `SOCIAL_GROUP_NAMES`.
pub const SOCIAL_GROUP_NAMES: [&str; 5] = ["Commoners", "Merchants", "Scholars", "Nobility", "Underworld"];

// ── text helpers the JS exports ─────────────────────────────────────────

/// `ONLINE_SYNC_TITLE`, `ONLINE_SYNC_NOTE`, `ONLINE_SYNC_SAME`.
pub const ONLINE_SYNC_TITLE: &str = "Sync from server";
pub const ONLINE_SYNC_NOTE: &str = "Play offline by the same rules as online. This sets the settings that are fixed online to match. Everything else stays your choice.";
pub const ONLINE_SYNC_SAME: &str = "Your offline game already plays by the online rules.";
/// `RESET_ALL_ASK`.
pub const RESET_ALL_ASK: &str =
    "Every setting and mod goes back to its default. Your interface, text size and key bindings are kept.";
/// `ALL_OFF_ASK`.
pub const ALL_OFF_ASK: &str = "Every mod and enhancement goes to Off. Restore puts back what you had.";
/// `FEATURE_KEYS_NOTE`.
pub const FEATURE_KEYS_NOTE: &str = "Keys are changed in Settings \u{203a} Controls.";
/// `OFF_LABEL`: the segment that turns a feature off.
pub const OFF_LABEL: &str = "Off";
/// `OPT_FILTERS`.
pub const OPT_FILTERS: [(&str, &str); 5] = [
    ("all", "All"),
    ("changed", "Changed"),
    ("enhanced", "Enhanced"),
    ("mod", "Mods"),
    ("classic", "Daggerfall Unity"),
];
/// `ONLINE_LOCK_NOTE`.
pub const ONLINE_LOCK_NOTE: &str =
    "Always on online: the shared world uses every enhancement. Offline, your own choice applies.";

/// `barReading`: what a bar says about its feature - a switch (it has an Off) is on unless Off is pressed; a choice
/// is never off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarReading {
    pub off: Option<usize>,
    pub switch: bool,
    pub on: bool,
}

pub fn bar_reading(labels: &[String], at: usize) -> BarReading {
    let off = labels.iter().position(|l| l == OFF_LABEL);
    BarReading { off, switch: off.is_some(), on: off.is_none_or(|o| at != o) }
}

/// A skill's progress toward its next point (`src/systems/advancement.js skillAdvanceProgress`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SkillTick {
    /// `"cap"`, `"master"`, `"lock"` or none.
    pub held: Option<&'static str>,
    pub ready: bool,
    /// Minutes until a rest or a trip can raise it.
    pub wait: f64,
    pub have: i64,
    pub need: i64,
}

/// `skillTickText`.
pub fn skill_tick_text(p: Option<SkillTick>) -> String {
    let Some(p) = p else { return String::new() };
    match p.held {
        Some("cap") => return "At its limit - uses are not kept".into(),
        Some("master") => return "At 100 - master it to climb further".into(),
        Some("lock") => return "Held while a primary skill is at 100 - uses are not kept".into(),
        _ => {}
    }
    if p.ready && p.wait > 0.0 {
        let h = (p.wait / 60.0).ceil() as i64;
        let more = if h == 1 { "1 more hour has".to_string() } else { format!("{h} more hours have") };
        return format!("Ready - a rest or a trip raises it once {more} passed");
    }
    if p.ready {
        return "Ready - rest or travel to raise it".into();
    }
    format!("{} / {} uses to the next point", p.have, p.need)
}

// ── the data a frame draws ──────────────────────────────────────────────

/// A press on a card, answered by its id.
#[derive(Debug, Clone, PartialEq)]
pub struct CardAct {
    pub label: String,
    pub primary: bool,
    pub disabled: bool,
    pub id: String,
}

impl CardAct {
    pub fn new(label: impl Into<String>, id: impl Into<String>, primary: bool) -> CardAct {
        CardAct { label: label.into(), primary, disabled: false, id: id.into() }
    }
}

/// `.card` (or `.empty` - a section set up but not yet backed): a title, dim lines, `.stats` pairs and presses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub title: String,
    pub meta: Vec<String>,
    pub stats: Vec<(String, String)>,
    pub acts: Vec<CardAct>,
    pub empty: bool,
}

/// One piece of a journal page (the pause tabs' right-hand side).
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// `.px-qname`: the page's name between wing rules.
    Name(String),
    /// `.px-qmeta`: small words under the name.
    Meta(Vec<String>),
    /// `meterRow`: a label, `now / max`, and the meter.
    Meter {
        label: String,
        now: f64,
        max: f64,
        tone: Tone,
    },
    /// `skillMeter`: a skill's bar (and its gold climb past 100 once mastered) and its tick line.
    Skill {
        label: String,
        value: f64,
        mastered: bool,
        tick: String,
    },
    /// `.px-statgrid`: key and value pairs in columns.
    Stats(Vec<(String, String)>),
    Para(String),
    /// `.px-note`: centred, dim.
    Note(String),
    /// `pxDivider`: a titled rule.
    Divider(String),
    /// A diamond-marked entry (the trail).
    Entry(String),
    Acts(Vec<CardAct>),
}

/// One row of a journal rail, and the archive heading before it, if any.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JournalRow {
    pub id: String,
    pub label: String,
    pub heading: Option<String>,
    pub done: bool,
    pub timed: bool,
}

/// A pause tab's journal: its rail of pages, the page shown, and the doors under it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JournalData {
    pub rail: Vec<JournalRow>,
    pub on: String,
    pub detail: Vec<Block>,
    pub doors: Vec<CardAct>,
}

/// A feature's kind label (`KINDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Enhanced,
    Mod,
    Classic,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Enhanced => "Enhanced",
            Kind::Mod => "Mod Authored",
            Kind::Classic => "DFU Classic",
        }
    }
    fn tone(self) -> &'static str {
        match self {
            Kind::Enhanced => tokens::BRASS,
            Kind::Mod => tokens::VERDIGRIS,
            Kind::Classic => tokens::BONE,
        }
    }
}

/// What a setting row's control is.
#[derive(Debug, Clone, PartialEq)]
pub enum RowValue {
    /// A segment bar (a switch's Off/On, a choice's tiers, a DFU enum): the Features tile's bar.
    Bar { labels: Vec<String>, at: usize },
    /// A stepper with its value's words.
    Step(String),
    /// A value read out (a field, a colour).
    Value(String),
    /// A press (a card's door, a repair).
    Action(String),
    /// Nothing to press: the help pane carries it.
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettingRow {
    pub key: String,
    pub name: String,
    pub note: Option<String>,
    pub kinds: Vec<Kind>,
    pub value: RowValue,
    /// Fixed online (`lockOnline`): the bar is drawn and pressed by nobody.
    pub locked: bool,
    pub picked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsSection {
    pub title: String,
    pub rows: Vec<SettingRow>,
}

/// The help pane: the tab's card, a row's help, or a confirm.
#[derive(Debug, Clone, PartialEq)]
pub enum Detail {
    Category { title: String, options: u32, changed: u32 },
    Help { title: String, lines: Vec<String> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsData {
    /// `CATEGORIES`: id, title, how many options work here.
    pub categories: Vec<(String, String, u32)>,
    pub category: usize,
    pub query: String,
    pub searching: bool,
    pub filter: usize,
    pub changed: u32,
    pub restore_kept: bool,
    pub sections: Vec<SettingsSection>,
    pub detail: Detail,
    /// The Controls tab draws the bindings in the list's place.
    pub controls: Option<ControlsData>,
    pub sheet_open: bool,
    pub scroll: f64,
}

/// One look on an overhaul card.
#[derive(Debug, Clone, PartialEq)]
pub struct LookOption {
    pub id: String,
    pub name: String,
    pub by: String,
    pub blurb: String,
}

/// An overhaul card the app reads (Texture, Sound).
#[derive(Debug, Clone, PartialEq)]
pub struct OverhaulPanel {
    pub id: String,
    pub title: String,
    pub effect: String,
    pub empty: Option<String>,
    pub options: Vec<LookOption>,
    pub current: Option<usize>,
    pub at: Option<usize>,
    pub blocked: Option<String>,
}

/// `plusCrossbar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crossbar {
    Auto,
    On,
    Off,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverhaulsData {
    pub texture: OverhaulPanel,
    pub sound: OverhaulPanel,
    /// The UI card's browsed look (`ovhAt.ui`), else the skin in use.
    pub ui_at: Option<usize>,
    pub cursor_gauntlet: bool,
    pub item_hover: bool,
    pub crossbar: Crossbar,
    pub stick_toggle: bool,
    /// The page is the online one: the UI card's online note is said.
    pub online: bool,
}

/// A window standing over the pause face (or the door).
#[derive(Debug, Clone, PartialEq)]
pub enum Window {
    Account(AccountData),
    Post(PostData),
    Season(SeasonData),
    /// The hourglass's and the shop's windows are other modules' (src/ui/enhanced/enhancedTimers.js, src/ui/enhanced/enhancedShop.js): the app
    /// draws them; the face under them is held.
    Other,
}

/// The marks top-right of the pause face, where the host hands each.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Marks {
    pub timers: bool,
    pub post: Option<i64>,
    pub season: bool,
    pub shop: bool,
}

/// The confirm card (`confirming`).
#[derive(Debug, Clone, PartialEq)]
pub struct Confirm {
    pub title: String,
    pub body: String,
    pub yes: String,
}

/// About's facts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AboutData {
    pub update: Option<String>,
    pub build: String,
    pub keys: u32,
    /// The credits, a card a work.
    pub credits: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuData {
    pub mode: Mode,
    /// The classic skin's boot rail (`SECTIONS_CLASSIC`).
    pub classic_rail: bool,
    pub section: Section,
    pub home_level: HomeLevel,
    /// The desktop app: Online goes straight to the pane (`globalThis.daggerShell`).
    pub desktop: bool,
    pub build: String,
    pub pause_tab: PauseTab,
    pub family_shown: bool,
    pub sys: Section,
    /// The world's date and its time (`dateString`, `{0:00}:{1:00}:{2:00}`).
    pub clock: (String, String),
    pub marks: Marks,
    /// The profile mark's word: the account's name, or none signed in.
    pub profile: Option<String>,
    pub window: Option<Window>,
    pub confirm: Option<Confirm>,
    /// The open section's cards (Continue, New, Load, Online, Test, Save, Exit, Begin, Screenshots, Tutorials).
    pub cards: Vec<Card>,
    pub settings: SettingsData,
    pub overhauls: OverhaulsData,
    pub journal: JournalData,
    pub about: AboutData,
    pub scroll: f64,
}

/// Every press, key and drag the menu answers.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuRequest {
    /// `go(id)`: a rail door or a plaque.
    Go(Section),
    /// `level(to)`: the door's two questions and the offline doors.
    Level(HomeLevel),
    Resume,
    /// The desktop app's page (Private server's door).
    GetApp,
    CardAct(String),
    ConfirmYes,
    ConfirmNo,
    PauseTab(PauseTab),
    Sys(Section),
    JournalPage(String),
    JournalAct(String),
    OpenAccount,
    OpenTimers,
    OpenShop,
    Account(AccountRequest),
    Post(PostRequest),
    Season(SeasonRequest),
    Controls(ControlsRequest),
    /// A press on the scrim outside the pause window: resume.
    Outside,
    /// A press on a window's own ground: nothing, but it is not the scrim's.
    Inside,
    // the Settings screen
    Category(usize),
    /// A second tap on the chosen tab: its card rises.
    CategoryCard,
    Filter(&'static str),
    Search,
    Pick(String),
    SetSegment {
        key: String,
        at: usize,
    },
    Step {
        key: String,
        delta: i32,
    },
    RowAct(String),
    AllOff,
    Restore,
    ResetAll,
    RestoreTab,
    CloseSheet,
    // the Overhauls pane
    Browse {
        panel: String,
        delta: i32,
    },
    UseLook {
        panel: String,
        option: String,
    },
    SetSkin(Skin),
    SetPlusTheme(&'static str),
    PlusCursor(bool),
    ItemHover(bool),
    Crossbar(Crossbar),
    StickToggle(bool),
    PadBindings,
    PadReset,
}

/// The keys the menu binds (`onKey`: the back press; the Overhauls card's arrows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    Back,
}

/// `onKey`: what the back press does, innermost first.
pub fn key(d: &MenuData, k: MenuKey) -> Option<MenuRequest> {
    let MenuKey::Back = k;
    match &d.window {
        Some(Window::Account(a)) => return enhanced_account::key(a, true).map(MenuRequest::Account),
        Some(Window::Post(p)) => return enhanced_post::key(p, true).map(MenuRequest::Post),
        Some(Window::Season(_)) => return enhanced_season::key(true).map(MenuRequest::Season),
        Some(Window::Other) => return None,
        None => {}
    }
    if d.confirm.is_some() {
        return Some(MenuRequest::ConfirmNo);
    }
    if d.settings.sheet_open && settings_shown(d) {
        return Some(MenuRequest::CloseSheet);
    }
    if let Some(c) = d.settings.controls.as_ref().filter(|_| settings_shown(d)) {
        if let Some(q) = enhanced_controls::key(c, true) {
            return Some(MenuRequest::Controls(q));
        }
    }
    if d.section != Section::Home {
        return Some(MenuRequest::Go(Section::Home));
    }
    if d.mode == Mode::Pause {
        return Some(MenuRequest::Resume);
    }
    if d.home_level != HomeLevel::Top && two_question_door(d) {
        return Some(MenuRequest::Level(HomeLevel::Top));
    }
    None
}

fn settings_shown(d: &MenuData) -> bool {
    d.section == Section::Settings
        || (d.mode == Mode::Pause && d.pause_tab == PauseTab::System && d.sys == Section::Settings)
}

/// The rail this door wears.
pub fn sections(d: &MenuData) -> &'static [Section] {
    match (d.mode, d.classic_rail) {
        (Mode::Pause, _) => &SECTIONS_PAUSE,
        (Mode::Boot, true) => &SECTIONS_CLASSIC,
        (Mode::Boot, false) => &SECTIONS_BOOT,
    }
}

/// `twoQuestionDoor`: the enhanced front door alone asks which world first.
pub fn two_question_door(d: &MenuData) -> bool {
    d.mode == Mode::Boot && !d.classic_rail
}

// ── the frame ───────────────────────────────────────────────────────────

/// The whole menu for this frame.
pub fn sheet(v: &View, d: &MenuData) -> Sheet<MenuRequest> {
    BODY.with(|b| b.set(None));
    let mut s = Sheet::new();
    if d.section == Section::Home || d.mode == Mode::Pause {
        if d.mode == Mode::Pause {
            pause_face(&mut s, v, d);
        } else {
            home(&mut s, v, d);
        }
    } else {
        shell(&mut s, v, d);
    }
    match &d.window {
        Some(Window::Account(a)) => s.extend(enhanced_account::sheet(v, a).map(MenuRequest::Account)),
        Some(Window::Post(p)) => s.extend(enhanced_post::sheet(v, p).map(MenuRequest::Post)),
        Some(Window::Season(x)) => s.extend(enhanced_season::sheet(v, x).map(MenuRequest::Season)),
        _ => {}
    }
    s
}

/// The door's face.
fn home(s: &mut Sheet<MenuRequest>, v: &View, d: &MenuData) {
    let k = v.kit();
    s.backdrop(v.screen());
    let plus = v.dress.skin == Skin::EnhancedPlus;
    let foot_h = 70.0;
    let stage = Rect::new(24.0, 24.0, v.w - 48.0, v.h - 48.0 - foot_h);
    // what the column holds, measured first so it centres
    let mark_h = v.measure.line_h(Face::Title) * 2.0;
    let door_h = if v.w <= 480.0 { 44.0 } else { 48.0 };
    let doors = door_list(d);
    let heads = doors.iter().filter(|x| x.head.is_some()).count() as f64;
    let subs = doors.iter().filter(|x| x.sub.is_some()).count() as f64;
    let col_h = mark_h
        + 58.0
        + doors.len() as f64 * (door_h + 8.0)
        + heads * (v.measure.line_h(Face::Small) + 12.0)
        + subs * v.measure.line_h(Face::Small);
    let mut y = (stage.y + (stage.h - col_h) / 2.0).max(stage.y);
    let cx = v.w / 2.0;
    s.text(cx, y, "DFO Online", Face::Title, k.brass(), Align::Centre);
    y += mark_h;
    // the rule: two bars from a gem
    let rule_w = (v.w * 0.7).min(420.0);
    let ry = (y + 28.0).floor();
    let bar = if plus { c(frame::BRASS_LO) } else { alpha(c(tokens::FRAME_EDGE), 0.55) };
    s.fill(Rect::new(cx - rule_w / 2.0, ry, rule_w / 2.0 - 12.0, 2.0), bar);
    s.fill(Rect::new(cx + 12.0, ry, rule_w / 2.0 - 12.0, 2.0), bar);
    gem(s, cx, ry + 1.0);
    y = ry + 30.0;
    let col_w = (stage.w).min(384.0);
    for door in &doors {
        if let Some(h) = &door.head {
            s.text(cx, y, h.to_uppercase(), Face::Small, k.brass(), Align::Centre);
            y += v.measure.line_h(Face::Small) + 4.0;
            if let Some(note) = &door.note {
                s.text(cx, y, note.clone(), Face::Small, k.dim(), Align::Centre);
                y += v.measure.line_h(Face::Small);
            }
            y += 8.0;
        }
        let h = door_h + if door.sub.is_some() { v.measure.line_h(Face::Small) } else { 0.0 };
        let r = Rect::new(cx - col_w / 2.0, y, col_w, h);
        door_button(s, v, r, &door.name, door.sub.as_deref(), door.req.clone());
        y += h + 8.0;
    }
    // the foot: the tutorials' plaque and the build on the left, the links, Screenshots and About on the right
    let fy = v.h - 12.0 - 44.0;
    let mut left = Vec::new();
    if sections(d).contains(&Section::Tutorials) {
        left.push(Act::new(Section::Tutorials.label().to_uppercase(), MenuRequest::Go(Section::Tutorials)));
    }
    let lh = parts::acts(s, v, 16.0, fy - if left.is_empty() { 0.0 } else { 18.0 }, v.w / 2.0, &left);
    let _ = lh;
    s.text(
        16.0,
        v.h - 12.0 - v.measure.line_h(Face::Small),
        format!("BUILD {}", d.build),
        Face::Small,
        k.dim(),
        Align::Left,
    );
    let mut right = Vec::new();
    if two_question_door(d) {
        for l in HOME_LINKS {
            right.push(Act::new(l.label().to_uppercase(), MenuRequest::Go(l)));
        }
    }
    if sections(d).contains(&Section::Screenshots) {
        right.push(Act::new(Section::Screenshots.label().to_uppercase(), MenuRequest::Go(Section::Screenshots)));
    }
    right.push(Act::new(Section::About.label().to_uppercase(), MenuRequest::Go(Section::About)));
    let rw = parts::acts_w(v, &right);
    let room = v.w - 32.0 - (if left.is_empty() { 0.0 } else { v.w / 2.0 });
    if rw <= room {
        parts::acts(s, v, v.w - 16.0 - rw, fy, rw, &right);
    } else {
        // a narrow foot wraps its plaques upward, right-aligned
        let w = room.max(160.0);
        let rows = (rw / w).ceil();
        parts::acts(s, v, v.w - 16.0 - w, fy - (rows - 1.0) * (ACT_H + 8.0), w, &right);
    }
    profile_mark(s, v, d, Rect::new(v.w - 16.0 - 44.0, 12.0, 44.0, 44.0));
}

/// A door on the face.
struct Door {
    head: Option<String>,
    note: Option<String>,
    name: String,
    sub: Option<String>,
    req: MenuRequest,
}

fn door(name: &str, sub: Option<&str>, req: MenuRequest) -> Door {
    Door { head: None, note: None, name: name.into(), sub: sub.map(String::from), req }
}

/// `drawDoors` (the two questions and the levels behind them), or the classic skin's one list.
fn door_list(d: &MenuData) -> Vec<Door> {
    let online_sub = "Play with others in the shared world";
    let offline_sub = "Your own game, kept on this device";
    if !two_question_door(d) {
        return sections(d)
            .iter()
            .filter(|s| !matches!(s, Section::About | Section::Screenshots | Section::Tutorials))
            .map(|s| door(s.label(), None, if s.acts() { MenuRequest::Resume } else { MenuRequest::Go(*s) }))
            .collect();
    }
    let back = |to| door("Back", None, MenuRequest::Level(to));
    match d.home_level {
        HomeLevel::Offline => {
            let mut v: Vec<Door> =
                HOME_OFFLINE[..3].iter().map(|s| door(s.label(), None, MenuRequest::Go(*s))).collect();
            v[0].head = Some("Offline".into());
            v[0].note = Some(offline_sub.into());
            let mut more = door(HOME_OFFLINE[3].label(), None, MenuRequest::Go(HOME_OFFLINE[3]));
            more.head = Some("Elsewhere".into());
            v.push(more);
            v.push(back(HomeLevel::Top));
            v
        }
        HomeLevel::Where => {
            let mut a = door("Main servers", Some(online_sub), MenuRequest::Go(Section::Online));
            a.head = Some("Where to play".into());
            vec![
                a,
                door("Private server", Some("Host a game or join a friend's"), MenuRequest::Level(HomeLevel::Private)),
                back(HomeLevel::Top),
            ]
        }
        HomeLevel::Private => {
            let mut a = door("Get the desktop app", None, MenuRequest::GetApp);
            a.head = Some("Private server".into());
            a.note = Some("Private servers run in the desktop app: host a game on your PC, or join a friend's by their address. A browser cannot do either.".into());
            vec![a, back(HomeLevel::Where)]
        }
        HomeLevel::Top => {
            let online =
                if d.desktop { MenuRequest::Go(Section::Online) } else { MenuRequest::Level(HomeLevel::Where) };
            let mut a = door("Online", Some(online_sub), online);
            a.head = Some("The Realm".into());
            let mut b = door("Offline", Some(offline_sub), MenuRequest::Level(HomeLevel::Offline));
            b.head = Some("Thine Own Tale".into());
            vec![a, b]
        }
    }
}

/// `doorBtn`: a word that lights on hover (plain), a framed press (Plus).
fn door_button(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, name: &str, sub: Option<&str>, req: MenuRequest) {
    let k = v.kit();
    let look = v.look_at(r);
    let plus = v.dress.skin == Skin::EnhancedPlus;
    if plus {
        s.boxed(r, Role::Button, look);
    }
    let ink = if look.hover {
        k.gold()
    } else if plus {
        k.ink(Role::Button, look)
    } else {
        k.tinted(c(tokens::ACT_WORD))
    };
    let lt = v.measure.line_h(Face::Title);
    let ls = v.measure.line_h(Face::Small);
    let block = lt + if sub.is_some() { ls } else { 0.0 };
    let y = r.y + (r.h - block) / 2.0 + 2.0;
    let word = clip(v, Face::Title, &name.to_uppercase(), r.w - 60.0);
    s.text(r.x + r.w / 2.0, y, word, Face::Title, ink, Align::Centre);
    if let Some(sub) = sub {
        s.text(r.x + r.w / 2.0, y + lt, clip(v, Face::Small, sub, r.w - 24.0), Face::Small, k.dim(), Align::Centre);
    }
    // the diamonds: at rest under Plus, lit on hover
    if plus || look.hover {
        let dia = if look.hover { c(frame::GOLD) } else { c(frame::STONE_LO) };
        let my = r.y + r.h / 2.0;
        diamond(s, r.x + 14.0, my, dia);
        diamond(s, r.right() - 14.0, my, dia);
    }
    s.hit(r, req);
}

/// A small pixel diamond centred on `(x, y)`.
fn diamond(s: &mut Sheet<MenuRequest>, x: f64, y: f64, color: crate::tones::Rgba) {
    let (x, y) = (x.floor(), y.floor());
    s.fill(Rect::new(x - 1.0, y - 4.0, 2.0, 8.0), color);
    s.fill(Rect::new(x - 3.0, y - 2.0, 6.0, 4.0), color);
    s.fill(Rect::new(x - 4.0, y - 1.0, 8.0, 2.0), color);
}

/// `.px-gem`: the brass diamond of 2px cells.
fn gem(s: &mut Sheet<MenuRequest>, x: f64, y: f64) {
    diamond(s, x, y, c(tokens::BRASS));
}

/// `profileMark`: the account's portrait, top-right; a press opens the account window.
fn profile_mark(s: &mut Sheet<MenuRequest>, v: &View, d: &MenuData, r: Rect) {
    let k = v.kit();
    let look = Look { on: matches!(d.window, Some(Window::Account(_))), ..v.look_at(r) };
    s.boxed(r, Role::Well, look);
    let initial = d.profile.as_deref().and_then(|n| n.chars().next()).map(|ch| ch.to_uppercase().to_string());
    match initial {
        Some(i) => s.label(v, r, &i, Face::Title, if look.hover { k.gold() } else { k.brass() }),
        None => {
            // nobody signed in: a head and shoulders in dim stone
            let dim = c(frame::STONE_LO);
            s.fill(r.centre(12.0, 12.0).shift(0.0, -6.0), dim);
            s.fill(Rect::new(r.x + 12.0, r.y + 28.0, r.w - 24.0, 8.0), dim);
        }
    }
    s.hit(r, MenuRequest::OpenAccount);
}

// ── the boot shell ──────────────────────────────────────────────────────

fn shell(s: &mut Sheet<MenuRequest>, v: &View, d: &MenuData) {
    let k = v.kit();
    s.backdrop(v.screen());
    let narrow = v.w < 760.0;
    let rail_list: Vec<(Option<&str>, Section)> = std::iter::once((None, Section::Home))
        .chain(sections(d).iter().map(|x| {
            let group = (two_question_door(d) && *x == HOME_OFFLINE[0]).then_some("Offline");
            (group, *x)
        }))
        .collect();
    let rail_word = |x: Section| if x == Section::Home && d.mode == Mode::Pause { "Back" } else { x.label() };
    let (pane, head_word) = if narrow {
        // the rail across the top, wrapping (the phone layout)
        let mut list = Vec::new();
        for (_, x) in &rail_list {
            let req = if x.acts() { MenuRequest::Resume } else { MenuRequest::Go(*x) };
            list.push(Act::new(rail_word(*x), req).on(*x == d.section));
        }
        s.fill(Rect::new(0.0, 0.0, v.w, v.h), alpha(c(tokens::INK), 0.6));
        let h = parts::acts(s, v, 12.0, 12.0, v.w - 24.0, &list);
        (Rect::new(0.0, h + 24.0, v.w, v.h - h - 24.0), d.section.label())
    } else {
        let side = Rect::new(0.0, 0.0, 264.0, v.h);
        s.fill(side, alpha(c(tokens::INK), 0.94));
        s.fill(Rect::new(side.right(), 0.0, 1.0, v.h), c(tokens::IRON));
        let brand = Rect::new(22.0, 30.0, side.w - 44.0, v.measure.line_h(Face::Title));
        s.text(brand.x, brand.y, "DFO Online", Face::Title, k.body(), Align::Left);
        s.hit(brand, MenuRequest::Go(Section::Home));
        let mut y = brand.bottom() + 24.0 + 6.0;
        // the rail scrolls in the JS; here its rows close up to fit above the foot
        let groups = rail_list.iter().filter(|(g, _)| g.is_some()).count() as f64;
        let room = v.h - 40.0 - v.measure.line_h(Face::Small) - y - groups * (v.measure.line_h(Face::Small) + 10.0);
        let step = (room / rail_list.len() as f64).floor().clamp(30.0, 46.0);
        let row_h = step - 2.0;
        for (group, x) in &rail_list {
            if let Some(g) = group {
                s.text(22.0, y + 6.0, g.to_uppercase(), Face::Small, k.brass(), Align::Left);
                y += v.measure.line_h(Face::Small) + 10.0;
            }
            let r = Rect::new(0.0, y, side.w, row_h);
            let req = if x.acts() { MenuRequest::Resume } else { MenuRequest::Go(*x) };
            s.boxed(r, Role::ListRow, Look { on: *x == d.section, ..v.look_at(r) });
            let ink = if *x == d.section {
                k.brass()
            } else if v.look_at(r).hover {
                k.body()
            } else {
                k.dim()
            };
            s.text(22.0, y + (row_h - v.measure.line_h(Face::Body)) / 2.0, rail_word(*x), Face::Body, ink, Align::Left);
            s.hit(r, req);
            y += step;
        }
        let ls = v.measure.line_h(Face::Small);
        s.fill(Rect::new(0.0, v.h - 32.0 - ls, side.w, 1.0), c(tokens::IRON));
        s.text(22.0, v.h - 18.0 - ls, format!("build {}", d.build), Face::Small, k.dim(), Align::Left);
        (Rect::new(side.right() + 1.0, 0.0, v.w - side.right() - 1.0, v.h), d.section.label())
    };
    s.fill(pane, alpha(c(tokens::SLATE), 0.96));
    if d.section == Section::Settings {
        settings(s, v, pane, &d.settings, false, d.confirm.as_ref());
        return;
    }
    let head_h = 28.0 + v.measure.line_h(Face::Title) + 18.0;
    let (head, body) = pane.cut_top(head_h);
    s.text(head.x + 30.0, head.y + 28.0, head_word, Face::Title, k.body(), Align::Left);
    s.fill(Rect::new(head.x, head.bottom() - 1.0, head.w, 1.0), c(tokens::IRON));
    let wide = d.section == Section::Overhauls;
    let max_w = if wide { 1180.0 } else { 720.0 };
    let pad = if narrow { 16.0 } else { 30.0 };
    let inner = Rect::new(body.x + pad, body.y + 24.0, (body.w - 2.0 * pad).min(max_w), body.h - 24.0 - 16.0);
    section_body(s, v, inner, d, d.section);
}

thread_local! {
    static BODY: std::cell::Cell<Option<(Section, Rect)>> = const { std::cell::Cell::new(None) };
}

/// The section body the last [`sheet`] on this thread laid out: its section and rect. A host that draws a section's
/// own pane (the Screenshots gallery, shotsPane.js into the menu's body) draws it there.
pub fn section_body_area() -> Option<(Section, Rect)> {
    BODY.with(|b| b.get())
}

/// A section's pane body: the confirm, or the section's own.
fn section_body(s: &mut Sheet<MenuRequest>, v: &View, area: Rect, d: &MenuData, sec: Section) {
    BODY.with(|b| b.set(Some((sec, area))));
    let mut f = Flow::new(area, d.scroll);
    if let Some(cf) = &d.confirm {
        confirm_card(s, v, &mut f, cf);
        return;
    }
    match sec {
        Section::Overhauls => overhauls(s, v, area, d),
        Section::About => about(s, v, &mut f, d),
        Section::Settings => settings(s, v, area, &d.settings, true, None),
        _ => {
            for card in &d.cards {
                draw_card(s, v, &mut f, card);
            }
        }
    }
}

fn confirm_card(s: &mut Sheet<MenuRequest>, v: &View, f: &mut Flow, cf: &Confirm) {
    let card = Card {
        title: cf.title.clone(),
        meta: vec![cf.body.clone()],
        stats: vec![],
        acts: vec![CardAct::new(cf.yes.clone(), "\u{0}yes", true), CardAct::new("Cancel", "\u{0}no", false)],
        empty: false,
    };
    draw_card(s, v, f, &card);
}

/// `.card` / `.empty`: its panel sized to what it holds.
fn draw_card(s: &mut Sheet<MenuRequest>, v: &View, f: &mut Flow, card: &Card) {
    let k = v.kit();
    let pad = if card.empty { 22.0 } else { 20.0 };
    let w = f.area.w - 2.0 * pad;
    let ls = v.measure.line_h(Face::Small);
    let lb = v.measure.line_h(Face::Body);
    let meta_h: f64 = dfo_js::sum(card.meta.iter().map(|m| v.measure.wrap(Face::Small, m, w).len() as f64 * ls));
    let reqs: Vec<Act<MenuRequest>> = card
        .acts
        .iter()
        .map(|a| {
            let req = match a.id.as_str() {
                "\u{0}yes" => MenuRequest::ConfirmYes,
                "\u{0}no" => MenuRequest::ConfirmNo,
                id => MenuRequest::CardAct(id.to_string()),
            };
            Act {
                label: a.label.clone(),
                role: if a.primary { Role::Primary } else { Role::Button },
                disabled: a.disabled,
                on: false,
                req,
            }
        })
        .collect();
    let acts_h = if reqs.is_empty() { 0.0 } else { wrapped_acts_h(v, &reqs, w) };
    let h = 2.0 * pad
        + v.measure.line_h(Face::Title)
        + 4.0
        + meta_h
        + if card.meta.is_empty() { 0.0 } else { 16.0 }
        + card.stats.len() as f64 * (lb + 7.0)
        + if card.stats.is_empty() { 0.0 } else { 11.0 }
        + acts_h;
    let Some(r) = f.take(h, 16.0) else { return };
    if card.empty {
        // the dashed frame of a section not yet backed: the rule role, quiet
        s.boxed(r, Role::Rule, Look::REST);
    } else {
        s.boxed(r, Role::Panel, Look::REST);
    }
    let mut cf = Flow::new(r.inset(pad), 0.0);
    let title_ink = if card.empty { k.dim() } else { k.body() };
    if let Some(t) = cf.take(v.measure.line_h(Face::Title), 4.0) {
        s.text(t.x, t.y, card.title.clone(), Face::Title, title_ink, Align::Left);
    }
    for m in &card.meta {
        cf.para(s, v, m, Face::Small, k.dim());
    }
    if !card.meta.is_empty() {
        cf.gap(16.0);
    }
    if !card.stats.is_empty() {
        parts::stats(s, v, &mut cf, &card.stats);
        cf.gap(11.0);
    }
    if !reqs.is_empty() {
        acts(s, v, cf.area.x, cf.y, cf.area.w, &reqs);
    }
}

fn wrapped_acts_h<R>(v: &View, list: &[Act<R>], w: f64) -> f64 {
    let mut rows = 1.0;
    let mut x = 0.0;
    for a in list {
        let aw = act_w(v, &a.label).min(w);
        if x > 0.0 && x + aw > w {
            rows += 1.0;
            x = 0.0;
        }
        x += aw + parts::ACTS_GAP;
    }
    rows * ACT_H + (rows - 1.0) * parts::ACTS_GAP
}

/// `paneAbout`.
fn about(s: &mut Sheet<MenuRequest>, v: &View, f: &mut Flow, d: &MenuData) {
    let a = &d.about;
    let card = Card {
        title: "DFO Online".into(),
        meta: vec!["An open-source reimplementation of a classic 1996 RPG.".into()],
        stats: vec![
            ("Update".into(), a.update.clone().unwrap_or_else(|| "a development build".into())),
            ("Build".into(), a.build.clone()),
            ("Interface".into(), v.dress.skin.name().into()),
            ("Settings".into(), format!("{} keys", a.keys)),
        ],
        acts: vec![],
        empty: false,
    };
    draw_card(s, v, f, &card);
    for credit in &a.credits {
        draw_card(s, v, f, credit);
    }
    let exit = Card {
        title: "Exit".into(),
        meta: vec!["A browser tab can\u{2019}t close itself. Close the tab yourself. Your quicksave is kept.".into()],
        empty: true,
        ..Card::default()
    };
    draw_card(s, v, f, &exit);
}

// ── the pause face ──────────────────────────────────────────────────────

fn pause_face(s: &mut Sheet<MenuRequest>, v: &View, d: &MenuData) {
    let k = v.kit();
    s.fill(v.screen(), c("rgba(10,12,17,0.55)"));
    // a press outside the window resumes: laid first, so everything drawn over it stands above
    if d.window.is_none() {
        s.hit(v.screen(), MenuRequest::Outside);
    }
    let narrow = v.w <= 660.0;
    let win = if narrow {
        Rect::new(0.0, 48.0, v.w, v.h - 48.0)
    } else {
        parts::px_window(Rect::new(0.0, 0.0, v.w, v.h), 920.0_f64.min(v.w * 0.94), 620.0_f64.min(v.h * 0.74))
    };
    s.boxed(win, Role::Window, Look::REST);
    s.hit(win, MenuRequest::Inside);
    // the tab strip
    let tabs: Vec<PauseTab> = PauseTab::ALL.into_iter().filter(|t| *t != PauseTab::Family || d.family_shown).collect();
    let chosen = if tabs.contains(&d.pause_tab) { d.pause_tab } else { PauseTab::System };
    let tab_h = 44.0;
    let word_of = |t: &PauseTab| crate::i18n::t(&format!("pause.tab.{}", t.id()), t.label()).to_uppercase();
    let widths: Vec<f64> = tabs.iter().map(|t| v.measure.width(Face::Body, &word_of(t)) + 18.0).collect();
    let total: f64 = dfo_js::sum(widths.iter().copied()) + 4.0 * (tabs.len() - 1) as f64;
    let strip_w = win.w - 16.0;
    let scale = if total > strip_w { strip_w / total } else { 1.0 };
    let mut x = win.x + (win.w - total * scale) / 2.0;
    for (t, w) in tabs.iter().zip(&widths) {
        let r = Rect::new(x, win.y + 6.0, w * scale, tab_h);
        let word = clip(v, Face::Body, &word_of(t), r.w - 4.0);
        s.button(v, r, &word, Role::Tab, Look::on(*t == chosen), MenuRequest::PauseTab(*t));
        x += (w + 4.0) * scale;
    }
    let strip_bottom = win.y + 6.0 + tab_h + 2.0;
    s.fill(Rect::new(win.x, strip_bottom, win.w, 2.0), c(tokens::ACT_EDGE));
    let pad = if narrow { 10.0 } else { 26.0 };
    let body = Rect::new(win.x + pad, strip_bottom + 18.0, win.w - 2.0 * pad, win.bottom() - strip_bottom - 36.0);
    match chosen {
        PauseTab::System => system(s, v, body, d),
        _ => journal(s, v, body, d, &d.journal, chosen),
    }
    // the marks, right to left from the profile
    let mut mx = v.w - 16.0 - 44.0;
    profile_mark(s, v, d, Rect::new(mx, 12.0, 44.0, 44.0));
    let held = d.window.is_some();
    let mut next = |w: f64| {
        mx -= 10.0 + w;
        Rect::new(mx, 12.0, w, 44.0)
    };
    if d.marks.timers {
        let r = next(44.0);
        hourglass(s, v, r, held);
    }
    if let Some(n) = d.marks.post {
        let r = next(44.0);
        let open = matches!(d.window, Some(Window::Post(_)));
        let mut m = enhanced_post::mark(v, r, n, open).map(MenuRequest::Post);
        if held {
            m.items.retain(|i| !matches!(i, crate::sheet::Item::Hit { .. }));
        }
        s.extend(m);
    }
    if d.marks.season {
        let r = next(44.0);
        let open = matches!(d.window, Some(Window::Season(_)));
        let mut m = enhanced_season::mark(v, r, open).map(MenuRequest::Season);
        if held {
            m.items.retain(|i| !matches!(i, crate::sheet::Item::Hit { .. }));
        }
        s.extend(m);
    }
    if d.marks.shop {
        let r = next(44.0);
        let look = v.look_at(r);
        let g = r.centre(20.0, 20.0);
        s.fill(g.shift(2.0, 2.0), c("rgba(0,0,0,0.8)"));
        s.fill(g, c(if look.hover { "#8fd1ff" } else { "#4a9ae8" }));
        s.fill(g.inset(6.0), c("#dff2ff"));
        if !held {
            s.hit(r, MenuRequest::OpenShop);
        }
    }
    // the world's date and time, bottom-right on the scrim
    let (date, time) = &d.clock;
    let ls = v.measure.line_h(Face::Small);
    if !narrow {
        s.text(
            v.w - 18.0,
            v.h - 12.0 - 2.0 * ls - 2.0,
            date.clone(),
            Face::Small,
            k.tinted(c("#c5bda2")),
            Align::Right,
        );
        s.text(v.w - 18.0, v.h - 12.0 - ls, time.clone(), Face::Small, k.dim(), Align::Right);
    }
}

/// `timersMark`: the hourglass (`.px-hourglass`, 27x36).
fn hourglass(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, held: bool) {
    let look = v.look_at(r);
    let g = r.centre(18.0, 24.0);
    let brass = c(tokens::BRASS);
    let sand = c(if look.hover { frame::BRASS_HI } else { tokens::ACT_WORD });
    s.fill(Rect::new(g.x, g.y, g.w, 2.0), brass);
    s.fill(Rect::new(g.x, g.bottom() - 2.0, g.w, 2.0), brass);
    for i in 0..5 {
        let fi = i as f64;
        let w = g.w - 4.0 - fi * 3.0;
        s.fill(Rect::new(g.x + 2.0 + fi * 1.5, g.y + 2.0 + fi * 2.0, w, 2.0), sand);
        s.fill(Rect::new(g.x + 2.0 + fi * 1.5, g.bottom() - 4.0 - fi * 2.0, w, 2.0), sand);
    }
    if !held {
        s.hit(r, MenuRequest::OpenTimers);
    }
}

/// `pauseSystem`: the rail of system panes and the pane chosen.
fn system(s: &mut Sheet<MenuRequest>, v: &View, body: Rect, d: &MenuData) {
    let rail: Vec<JournalRow> = SYSTEM_PANES
        .iter()
        .map(|x| JournalRow { id: x.id().into(), label: x.label().into(), heading: None, done: false, timed: false })
        .collect();
    let (rail_r, detail) = journal_split(v, body);
    for (row, r) in rail_rows(v, rail_r, &rail) {
        let sec = SYSTEM_PANES.iter().find(|x| x.id() == row.id).copied().unwrap_or(Section::About);
        let on = sec == d.sys && !sec.acts();
        let req = if sec.acts() { MenuRequest::Resume } else { MenuRequest::Sys(sec) };
        rail_row(s, v, r, &row.label, on, false, req);
    }
    if d.sys == Section::Settings {
        settings(s, v, detail, &d.settings, true, d.confirm.as_ref());
    } else {
        section_body(s, v, detail, d, d.sys);
    }
}

/// The rail (240px, its rule on the right) and the page (22px in from it); a column on a narrow window.
fn journal_split(v: &View, body: Rect) -> (Rect, Rect) {
    if body.w < 600.0 {
        let rail_h = (body.h * 0.32).floor();
        let (rail, rest) = body.cut_top(rail_h);
        let _ = v;
        (rail, Rect::new(rest.x + 2.0, rest.y + 10.0, rest.w - 4.0, rest.h - 10.0))
    } else {
        let (rail, rest) = body.cut_left(240.0);
        (
            Rect::new(rail.x, rail.y, rail.w - 14.0, rail.h),
            Rect::new(rest.x + 22.0, rest.y + 4.0, rest.w - 28.0, rest.h - 8.0),
        )
    }
}

/// The rail's rows laid down `r` (44px each, an archive heading before a row that has one).
fn rail_rows<'a>(v: &View, r: Rect, rows: &'a [JournalRow]) -> Vec<(&'a JournalRow, Rect)> {
    let mut out = Vec::new();
    let mut y = r.y + 4.0;
    for row in rows {
        if row.heading.is_some() {
            y += 14.0 + v.measure.line_h(Face::Small) + 4.0;
        }
        if y + 44.0 > r.bottom() {
            break;
        }
        out.push((row, Rect::new(r.x, y, r.w, 44.0)));
        y += 44.0;
    }
    out
}

/// `.px-qrow`.
fn rail_row(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, label: &str, on: bool, done: bool, req: MenuRequest) {
    let k = v.kit();
    let look = Look { on, ..v.look_at(r) };
    s.boxed(r, Role::ListRow, look);
    let lit = on || look.hover;
    if lit {
        diamond(s, r.x + 12.0, r.y + r.h / 2.0, c(frame::GOLD));
    }
    let ink = if lit {
        k.gold()
    } else if done {
        k.dim()
    } else {
        k.ink(Role::ListRow, look)
    };
    let word = clip(v, Face::Body, &label.to_uppercase(), r.w - 34.0);
    s.text(r.x + 26.0, r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0, word, Face::Body, ink, Align::Left);
    s.hit(r, req);
}

/// A pause tab's journal: the rail, the page's blocks, the doors under it.
fn journal(s: &mut Sheet<MenuRequest>, v: &View, body: Rect, d: &MenuData, j: &JournalData, tab: PauseTab) {
    let k = v.kit();
    let (rail_r, detail) = journal_split(v, body);
    if body.w >= 600.0 {
        s.fill(Rect::new(rail_r.right() + 12.0, body.y, 2.0, body.h), c("rgba(125,116,96,0.45)"));
    }
    let ls = v.measure.line_h(Face::Small);
    for (row, r) in rail_rows(v, rail_r, &j.rail) {
        if let Some(h) = &row.heading {
            let hy = r.y - ls - 4.0;
            s.text(r.x + r.w / 2.0, hy, h.to_uppercase(), Face::Small, k.dim(), Align::Centre);
        }
        rail_row(s, v, r, &row.label, row.id == j.on, row.done, MenuRequest::JournalPage(row.id.clone()));
        if row.timed {
            diamond(s, r.right() - 10.0, r.y + r.h / 2.0, c(frame::GOLD));
        }
    }
    if j.rail.is_empty() && j.detail.is_empty() {
        let mut f = Flow::new(detail, 0.0);
        f.gap(24.0);
        let word = match tab {
            PauseTab::Quests => "No quests yet.",
            _ => "Nothing here",
        };
        if let Some(r) = f.take(v.measure.line_h(Face::Body), 0.0) {
            s.text(r.x + r.w / 2.0, r.y, word, Face::Body, k.dim(), Align::Centre);
        }
        return;
    }
    let mut f = Flow::new(detail, d.scroll);
    blocks(s, v, &mut f, &j.detail);
    if !j.doors.is_empty() {
        f.gap(10.0);
        let list: Vec<Act<MenuRequest>> = j
            .doors
            .iter()
            .map(|a| {
                let base = if a.primary {
                    Act::primary(a.label.clone(), MenuRequest::JournalAct(a.id.clone()))
                } else {
                    Act::new(a.label.clone(), MenuRequest::JournalAct(a.id.clone()))
                };
                base.disabled(a.disabled)
            })
            .collect();
        let h = wrapped_acts_h(v, &list, f.area.w);
        if let Some(r) = f.take(h, 0.0) {
            acts(s, v, r.x, r.y, r.w, &list);
        }
    }
}

/// The page's blocks, down the flow.
fn blocks(s: &mut Sheet<MenuRequest>, v: &View, f: &mut Flow, list: &[Block]) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    for b in list {
        match b {
            Block::Name(n) => parts::qname(s, v, f, n),
            Block::Meta(words) => {
                if let Some(r) = f.take(ls, 12.0) {
                    let line = words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join("   ");
                    s.text(r.x + r.w / 2.0, r.y, line, Face::Small, k.dim(), Align::Centre);
                }
            }
            Block::Meter { label, now, max, tone } => {
                if let Some(r) = f.take(lb + 5.0 + 10.0, 14.0) {
                    s.text(r.x, r.y + (lb - ls), label.to_uppercase(), Face::Small, k.dim(), Align::Left);
                    s.text(
                        r.right(),
                        r.y,
                        format!("{} / {}", now.round(), max.round()),
                        Face::Body,
                        k.body(),
                        Align::Right,
                    );
                    parts::meter(s, Rect::new(r.x, r.y + lb + 5.0, r.w, 10.0), *now, *max, tone.rgba());
                }
            }
            Block::Skill { label, value, mastered, tick } => {
                let h =
                    lb + 5.0 + 10.0 + if *mastered { 6.0 } else { 0.0 } + if tick.is_empty() { 0.0 } else { ls + 2.0 };
                if let Some(r) = f.take(h, 12.0) {
                    s.text(r.x, r.y + (lb - ls), label.to_uppercase(), Face::Small, k.dim(), Align::Left);
                    s.text(r.right(), r.y, format!("{}", value.round()), Face::Body, k.body(), Align::Right);
                    let bar = Rect::new(r.x, r.y + lb + 5.0, r.w, 10.0);
                    parts::meter(s, bar, value.min(100.0), 100.0, Tone::Thin.rgba());
                    let mut y = bar.bottom() + 2.0;
                    if *mastered {
                        let over = Rect::new(r.x, y, r.w, 4.0);
                        s.fill(over, c("rgba(201,162,39,0.6)"));
                        s.meter(over.inset(1.0), ((value - 100.0) / 100.0).clamp(0.0, 1.0), Tone::Gold.rgba());
                        for at in [0.25, 0.5, 0.75] {
                            s.fill(Rect::new((over.x + over.w * at).floor(), over.y, 1.0, 4.0), c("rgba(0,0,0,0.55)"));
                        }
                        y += 6.0;
                    }
                    if !tick.is_empty() {
                        s.text(r.x, y, tick.clone(), Face::Small, k.dim(), Align::Left);
                    }
                }
            }
            Block::Stats(pairs) => {
                let cols = ((f.area.w + 18.0) / 168.0).floor().max(1.0) as usize;
                for chunk in pairs.chunks(cols) {
                    if let Some(r) = f.take(lb + 12.0, 6.0) {
                        for ((key, val), cell) in chunk.iter().zip(r.columns(cols, 18.0)) {
                            s.text(
                                cell.x + 2.0,
                                cell.y + 6.0 + (lb - ls) / 2.0,
                                key.to_uppercase(),
                                Face::Small,
                                k.dim(),
                                Align::Left,
                            );
                            s.text(cell.right() - 2.0, cell.y + 6.0, val.clone(), Face::Body, k.body(), Align::Right);
                            s.fill(Rect::new(cell.x, cell.bottom() - 2.0, cell.w, 2.0), c("rgba(125,116,96,0.3)"));
                        }
                    }
                }
                f.gap(8.0);
            }
            Block::Para(p) => {
                f.para(s, v, p, Face::Body, k.body());
                f.gap(5.0);
            }
            Block::Note(n) => {
                f.gap(18.0);
                for line in v.measure.wrap(Face::Body, n, f.area.w) {
                    if let Some(r) = f.take(lb, 0.0) {
                        s.text(r.x + r.w / 2.0, r.y, line, Face::Body, k.dim(), Align::Centre);
                    }
                }
            }
            Block::Divider(word) => {
                f.gap(8.0);
                if let Some(r) = f.take(ls, 10.0) {
                    let up = word.to_uppercase();
                    let w = v.measure.width(Face::Small, &up);
                    let cx = r.x + r.w / 2.0;
                    s.text(cx, r.y, up, Face::Small, k.dim(), Align::Centre);
                    let wy = (r.y + ls / 2.0).floor();
                    let edge = c("rgba(125,116,96,0.45)");
                    s.fill(Rect::new(r.x, wy, (r.w - w) / 2.0 - 12.0, 2.0), edge);
                    s.fill(Rect::new(cx + w / 2.0 + 12.0, wy, (r.w - w) / 2.0 - 12.0, 2.0), edge);
                }
            }
            Block::Entry(e) => {
                let lines = v.measure.wrap(Face::Body, e, f.area.w - 22.0);
                if let Some(r) = f.take(lines.len() as f64 * lb, 6.0) {
                    diamond(s, r.x + 6.0, r.y + lb / 2.0, c(tokens::BRASS));
                    for (i, l) in lines.into_iter().enumerate() {
                        s.text(r.x + 22.0, r.y + i as f64 * lb, l, Face::Body, k.body(), Align::Left);
                    }
                }
            }
            Block::Acts(list) => {
                let list: Vec<Act<MenuRequest>> = list
                    .iter()
                    .map(|a| {
                        let q = MenuRequest::JournalAct(a.id.clone());
                        let b = if a.primary { Act::primary(a.label.clone(), q) } else { Act::new(a.label.clone(), q) };
                        b.disabled(a.disabled)
                    })
                    .collect();
                let h = wrapped_acts_h(v, &list, f.area.w);
                if let Some(r) = f.take(h, 10.0) {
                    acts(s, v, r.x, r.y, r.w, &list);
                }
            }
        }
    }
}

// ── the Settings screen ─────────────────────────────────────────────────

/// `paneSettings`. `compact`: the pause window's shape (or a narrow screen) - the tabs a chip strip across the top,
/// the rows beneath, the help pane a sheet that rises when opened.
fn settings(
    s: &mut Sheet<MenuRequest>,
    v: &View,
    area: Rect,
    d: &SettingsData,
    compact: bool,
    confirm: Option<&Confirm>,
) {
    let k = v.kit();
    let compact = compact || area.w < 760.0;
    let controls_shown = d.controls.is_some() && d.query.trim().is_empty();
    // narrow, the chips, the toolbar and the rows scroll as one column: a short pane has room for little else
    let one_column = compact && !controls_shown;
    let col = if one_column {
        s.clip(area);
        Rect::new(area.x, area.y - d.scroll.max(0.0), area.w, 1.0e6)
    } else {
        area
    };
    let (rail, rest) = if compact {
        // the tabs as chips, wrapping
        let list: Vec<Act<MenuRequest>> = d
            .categories
            .iter()
            .enumerate()
            .map(|(i, (_, title, _))| {
                let on = i == d.category && d.query.trim().is_empty();
                Act::new(title.clone(), if on { MenuRequest::CategoryCard } else { MenuRequest::Category(i) }).on(on)
            })
            .collect();
        let h = wrapped_acts_h(v, &list, col.w - 32.0);
        let (top, rest) = col.cut_top(h + 26.0);
        let top = Rect::new(top.x + 16.0, top.y + 16.0, top.w - 32.0, h);
        let mut x = top.x;
        let mut y = top.y;
        for a in &list {
            let w = act_w(v, &a.label).min(top.w);
            if x > top.x && x + w > top.right() {
                x = top.x;
                y += ACT_H + parts::ACTS_GAP;
            }
            s.button(v, Rect::new(x, y, w, ACT_H), &a.label, Role::Chip, Look::on(a.on), a.req.clone());
            x += w + parts::ACTS_GAP;
        }
        (None, rest)
    } else {
        let (rail, rest) = area.cut_left(178.0);
        s.fill(rail, alpha(c(tokens::INK), 0.9));
        let mut y = rail.y + 8.0;
        for (i, (_, title, count)) in d.categories.iter().enumerate() {
            let on = i == d.category && d.query.trim().is_empty();
            let r = Rect::new(rail.x, y, rail.w, 46.0);
            let req = if on { MenuRequest::CategoryCard } else { MenuRequest::Category(i) };
            s.boxed(r, Role::ListRow, Look { on, ..v.look_at(r) });
            let ink = if on {
                k.brass()
            } else if v.look_at(r).hover {
                k.body()
            } else {
                k.dim()
            };
            let ty = y + (46.0 - v.measure.line_h(Face::Body)) / 2.0;
            s.text(r.x + 16.0, ty, clip(v, Face::Body, title, r.w - 50.0), Face::Body, ink, Align::Left);
            s.text(r.right() - 12.0, ty + 3.0, count.to_string(), Face::Small, k.dim(), Align::Right);
            s.hit(r, req);
            y += 46.0;
        }
        (Some(rail), Rect::new(rest.x + 1.0, rest.y, rest.w - 1.0, rest.h))
    };
    let _ = rail;
    let detail_w = if compact { 0.0 } else { (rest.w * 0.32).clamp(280.0, 340.0) };
    let (list_r, detail_r) = if compact {
        (rest, None)
    } else {
        let (detail, list) = rest.cut_right(detail_w);
        (Rect::new(list.x, list.y, list.w - 1.0, list.h), Some(detail))
    };
    match &d.controls {
        Some(cd) if d.query.trim().is_empty() => {
            s.extend(enhanced_controls::sheet(v, list_r, cd).map(MenuRequest::Controls));
        }
        _ => settings_list(s, v, list_r, d, if one_column { 0.0 } else { d.scroll }),
    }
    if one_column {
        s.unclip();
    }
    let help = |s: &mut Sheet<MenuRequest>, r: Rect| {
        s.boxed(r, Role::Panel, Look::REST);
        let mut f = Flow::new(r.inset(20.0), 0.0);
        if let Some(cf) = confirm {
            confirm_card(s, v, &mut f, cf);
            return;
        }
        match &d.detail {
            Detail::Category { title, options, changed } => {
                f.para(s, v, title, Face::Title, k.body());
                f.gap(10.0);
                f.para(s, v, &format!("{options} options \u{b7} {changed} changed"), Face::Small, k.body());
                f.gap(14.0);
                if let Some(b) = f.take(ACT_H, 0.0) {
                    acts(s, v, b.x, b.y, b.w, &[Act::new("Restore defaults", MenuRequest::RestoreTab)]);
                }
            }
            Detail::Help { title, lines } => {
                f.para(s, v, title, Face::Title, k.body());
                f.gap(10.0);
                for l in lines {
                    f.para(s, v, l, Face::Small, k.dim());
                    f.gap(10.0);
                }
            }
        }
    };
    match detail_r {
        Some(r) => help(s, r),
        None if d.sheet_open || confirm.is_some() => {
            // the sheet: up from the foot, over the rows, with its Close
            let h = (area.h * 0.6).max(200.0).min(area.h);
            let r = Rect::new(area.x, area.bottom() - h, area.w, h);
            s.fill(area, c("rgba(8,10,15,0.5)"));
            s.hit(area, MenuRequest::CloseSheet);
            s.hit(r, MenuRequest::Inside);
            help(s, r);
            let cw = act_w(v, "Close");
            let close = Act::new("Close", MenuRequest::CloseSheet);
            press(s, v, Rect::new(r.right() - 12.0 - cw, r.y + 12.0, cw, ACT_H), &close);
        }
        None => {}
    }
}

/// The toolbar and the rows.
fn settings_list(s: &mut Sheet<MenuRequest>, v: &View, area: Rect, d: &SettingsData, scroll: f64) {
    let k = v.kit();
    s.fill(area, alpha(c(tokens::SLATE), 0.6));
    let inner = area.inset(12.0);
    // the toolbar: the search, the filters, the actions on every tab
    let search = Rect::new(inner.x, inner.y, inner.w, 40.0);
    s.boxed(search, Role::Input, Look { focus: d.searching, ..Look::REST });
    let (word, ink) =
        if d.query.is_empty() { ("Search settings".to_string(), k.dim()) } else { (d.query.clone(), k.body()) };
    s.text(search.x + 12.0, search.y + (40.0 - v.measure.line_h(Face::Body)) / 2.0, word, Face::Body, ink, Align::Left);
    s.hit(search, MenuRequest::Search);
    let mut tools: Vec<Act<MenuRequest>> = OPT_FILTERS
        .iter()
        .enumerate()
        .map(|(i, (id, label))| {
            let word = if *id == "changed" { format!("{label} {}", d.changed) } else { (*label).to_string() };
            Act::new(word, MenuRequest::Filter(id)).on(i == d.filter)
        })
        .collect();
    let mut acts_list = vec![Act::new("All off", MenuRequest::AllOff)];
    if d.restore_kept {
        acts_list.push(Act::new("Restore", MenuRequest::Restore));
    }
    acts_list.push(Act::new("Reset everything to defaults", MenuRequest::ResetAll));
    tools.extend(acts_list);
    let th = wrapped_acts_h(v, &tools, inner.w);
    let mut x = inner.x;
    let mut y = search.bottom() + 8.0;
    for (i, a) in tools.iter().enumerate() {
        let w = act_w(v, &a.label).min(inner.w);
        if x > inner.x && x + w > inner.right() {
            x = inner.x;
            y += ACT_H + parts::ACTS_GAP;
        }
        let role = if i < OPT_FILTERS.len() { Role::Chip } else { Role::Button };
        s.button(v, Rect::new(x, y, w, ACT_H), &a.label, role, Look::on(a.on), a.req.clone());
        x += w + parts::ACTS_GAP;
    }
    let rows_r = Rect::new(
        area.x,
        search.bottom() + 8.0 + th + 10.0,
        area.w,
        area.bottom() - (search.bottom() + 8.0 + th + 10.0),
    );
    s.fill(Rect::new(area.x, rows_r.y - 1.0, area.w, 1.0), c(tokens::IRON));
    let mut f = Flow::new(rows_r, scroll);
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let many = d.sections.len() > 1 || !d.query.trim().is_empty();
    let mut drew = false;
    for sec in &d.sections {
        if many {
            if let Some(r) = f.take(lb + 18.0, 0.0) {
                s.boxed(r, Role::Header, Look::REST);
                s.text(r.x + 18.0, r.y + 9.0, sec.title.clone(), Face::Body, k.brass(), Align::Left);
                let n = sec.rows.len();
                if n > 0 {
                    s.text(r.right() - 18.0, r.y + 12.0, n.to_string(), Face::Small, k.dim(), Align::Right);
                }
            }
        }
        for row in &sec.rows {
            drew = true;
            setting_row(s, v, &mut f, row, lb, ls);
        }
    }
    if !drew {
        let word = if d.query.trim().is_empty() {
            if OPT_FILTERS.get(d.filter).map(|f| f.0) == Some("changed") {
                "Nothing changed"
            } else {
                "Nothing here"
            }
        } else {
            "No matches"
        };
        f.gap(20.0);
        f.para(s, v, word, Face::Body, k.dim());
    }
}

/// One row: its kinds and name (a press picks it for the help pane), its note, and its control on the right.
fn setting_row(s: &mut Sheet<MenuRequest>, v: &View, f: &mut Flow, row: &SettingRow, lb: f64, ls: f64) {
    let k = v.kit();
    // the control's width first: the name wraps beside it
    let ctl_w = match &row.value {
        RowValue::Bar { labels, .. } => dfo_js::sum(labels.iter().map(|l| v.measure.width(Face::Small, l) + 20.0)),
        RowValue::Step(t) => 34.0 * 2.0 + v.measure.width(Face::Body, t).max(76.0) + 8.0,
        RowValue::Value(t) => v.measure.width(Face::Body, t).max(76.0),
        RowValue::Action(t) => act_w(v, t),
        RowValue::None => 0.0,
    };
    let narrow_ctl = ctl_w > f.area.w * 0.55;
    let text_w = if narrow_ctl { f.area.w - 36.0 } else { f.area.w - 36.0 - ctl_w - 14.0 };
    let note_lines = row.note.as_deref().map(|n| v.measure.wrap(Face::Small, n, text_w)).unwrap_or_default();
    let kinds_h = if row.kinds.is_empty() { 0.0 } else { ls + 4.0 };
    let text_h = kinds_h + lb + note_lines.len() as f64 * ls;
    let ctl_h = 38.0;
    let h = if narrow_ctl { 22.0 + text_h + 8.0 + ctl_h } else { (22.0 + text_h).max(52.0) };
    let Some(r) = f.take(h, 0.0) else { return };
    s.boxed(r, Role::ListRow, Look { on: row.picked, ..Look::REST });
    let main = Rect::new(
        r.x,
        r.y,
        if narrow_ctl { r.w } else { r.w - ctl_w - 14.0 - 18.0 },
        if narrow_ctl { 22.0 + text_h } else { h },
    );
    s.hit(main, MenuRequest::Pick(row.key.clone()));
    let mut y = r.y + 11.0 + if narrow_ctl { 0.0 } else { (h - 22.0 - text_h) / 2.0 };
    let mut x = r.x + 18.0;
    for kind in &row.kinds {
        let w = v.measure.width(Face::Small, kind.label()) + 10.0;
        let tag = Rect::new(x, y, w, ls + 2.0);
        s.fill(tag, alpha(c(kind.tone()), 0.18));
        s.text(tag.x + 5.0, tag.y + 1.0, kind.label(), Face::Small, k.tinted(c(kind.tone())), Align::Left);
        x += w + 6.0;
    }
    if row.locked {
        s.text(x, y, "online", Face::Small, k.dim(), Align::Left);
    }
    y += kinds_h;
    let name_ink = if row.locked { k.dim() } else { k.body() };
    s.text(r.x + 18.0, y, clip(v, Face::Body, &row.name, text_w), Face::Body, name_ink, Align::Left);
    y += lb;
    for line in note_lines {
        s.text(r.x + 18.0, y, line, Face::Small, k.dim(), Align::Left);
        y += ls;
    }
    let ctl = if narrow_ctl {
        Rect::new(r.x + 18.0, r.bottom() - 11.0 - ctl_h, ctl_w.min(r.w - 36.0), ctl_h)
    } else {
        Rect::new(r.right() - 18.0 - ctl_w, r.y + (h - ctl_h) / 2.0, ctl_w, ctl_h)
    };
    match &row.value {
        RowValue::Bar { labels, at } => seg_bar(s, v, ctl, row, labels, *at),
        RowValue::Step(t) => {
            let dis = Look::disabled(row.locked);
            s.button(
                v,
                Rect::new(ctl.x, ctl.y + 2.0, 34.0, 34.0),
                "<",
                Role::Button,
                dis,
                MenuRequest::Step { key: row.key.clone(), delta: -1 },
            );
            s.text(ctl.x + ctl.w / 2.0, ctl.y + (ctl_h - lb) / 2.0, t.clone(), Face::Body, k.brass(), Align::Centre);
            s.button(
                v,
                Rect::new(ctl.right() - 34.0, ctl.y + 2.0, 34.0, 34.0),
                ">",
                Role::Button,
                dis,
                MenuRequest::Step { key: row.key.clone(), delta: 1 },
            );
        }
        RowValue::Value(t) => {
            s.text(ctl.right(), ctl.y + (ctl_h - lb) / 2.0, t.clone(), Face::Body, k.brass(), Align::Right)
        }
        RowValue::Action(t) => {
            s.button(v, ctl, t, Role::Button, Look::disabled(row.locked), MenuRequest::RowAct(row.key.clone()));
        }
        RowValue::None => {}
    }
}

/// `segBar`: one segment a label; the pressed one green on a switch that is on, the Off red when pressed.
fn seg_bar(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, row: &SettingRow, labels: &[String], at: usize) {
    let reading = bar_reading(labels, at);
    let total: f64 = dfo_js::sum(labels.iter().map(|l| v.measure.width(Face::Small, l) + 20.0));
    let scale = if total > r.w { r.w / total } else { 1.0 };
    let mut x = r.x;
    let k = v.kit();
    for (i, l) in labels.iter().enumerate() {
        let w = (v.measure.width(Face::Small, l) + 20.0) * scale;
        let cell = Rect::new(x, r.y, w, r.h);
        let pressed = i == at;
        let look = Look { on: pressed, disabled: row.locked, ..if row.locked { Look::REST } else { v.look_at(cell) } };
        s.boxed(cell, Role::Tile, look);
        if pressed && reading.switch {
            let tone = if Some(i) == reading.off { tokens::BLOOD } else { tokens::EMERALD };
            s.fill(Rect::new(cell.x + 2.0, cell.bottom() - 5.0, cell.w - 4.0, 3.0), c(tone));
        }
        let ink = if pressed { k.gold() } else { k.ink(Role::Tile, look) };
        s.label(v, cell, &clip(v, Face::Small, l, cell.w - 4.0), Face::Small, ink);
        if !row.locked {
            s.hit(cell, MenuRequest::SetSegment { key: row.key.clone(), at: i });
        }
        x += w;
    }
}

// ── the Overhauls pane ──────────────────────────────────────────────────

/// The UI card's looks: the Rust client's three skins, with the JS card's words.
pub fn ui_options() -> [(Skin, &'static str, &'static str); 3] {
    let modern = "A modern interface built for mouse and keyboard, controller or phone. You can adjust some settings and the controller bindings.";
    [
        (Skin::Classic, "The original game", "The original game\u{2019}s own interface, for the classic feel."),
        (Skin::Enhanced, "DFO Online", modern),
        (Skin::EnhancedPlus, "DFO Online", modern),
    ]
}

/// `OVERHAUL_PANELS`' UI card's title, effect and online note.
pub const UI_PANEL: (&str, &str, &str) = (
    "UI Overhaul",
    "Switching reloads the game.",
    "Online, chat, friends, party and trading keep their own panels with any of these.",
);

fn overhauls(s: &mut Sheet<MenuRequest>, v: &View, area: Rect, d: &MenuData) {
    let o = &d.overhauls;
    let cols = if area.w >= 900.0 {
        3
    } else if area.w >= 560.0 {
        2
    } else {
        1
    };
    // the cards scroll as one column taller than the pane, cut at its edges
    let mut y = area.y - d.scroll.max(0.0);
    s.clip(area);
    type DrawCard<'a> = &'a dyn Fn(&mut Sheet<MenuRequest>, Rect) -> f64;
    let cards: [DrawCard; 3] =
        [&|s, r| look_panel(s, v, r, &o.texture), &|s, r| look_panel(s, v, r, &o.sound), &|s, r| ui_panel(s, v, r, d)];
    // the cards' heights depend on their width: a dry run on a scratch sheet measures each row
    let col_w = (area.w - 16.0 * (cols - 1) as f64) / cols as f64;
    for chunk in cards.chunks(cols) {
        let h = chunk.iter().map(|draw| draw(&mut Sheet::new(), Rect::new(0.0, 0.0, col_w, 0.0))).fold(0.0, f64::max);
        for (draw, cell) in chunk.iter().zip(Rect::new(area.x, y, area.w, h).columns(cols, 16.0)) {
            draw(s, cell);
        }
        y += h + 16.0;
    }
    s.unclip();
}

/// The frame of a look card, its title and picture, its arrows, name, author and dots. Answers the y under them.
#[allow(clippy::too_many_arguments)]
fn look_head(
    s: &mut Sheet<MenuRequest>,
    v: &View,
    r: Rect,
    panel: &str,
    title: &str,
    name: &str,
    by: &str,
    n: usize,
    at: usize,
    cur: Option<usize>,
) -> f64 {
    let k = v.kit();
    let state_on = cur == Some(at);
    s.boxed(r, Role::Panel, Look::REST);
    let stripe = if cur.is_none() {
        tokens::BRASS
    } else if state_on {
        tokens::VERDIGRIS
    } else {
        tokens::IRON
    };
    s.fill(Rect::new(r.x, r.y, 3.0, r.h), c(stripe));
    let inner = Rect::new(r.x + 17.0, r.y + 14.0, r.w - 31.0, r.h);
    let ls = v.measure.line_h(Face::Small);
    let lt = v.measure.line_h(Face::Title);
    let mut y = inner.y;
    s.text(inner.x, y, title.to_uppercase(), Face::Small, k.dim(), Align::Left);
    y += ls + 8.0;
    let pic = Rect::new(inner.x, y, inner.w, (inner.w * 10.0 / 16.0).floor());
    s.boxed(pic, Role::Well, Look::REST);
    let emblem = if name.contains("Enhanced") { k.tinted(c(tokens::VERDIGRIS)) } else { k.body() };
    s.text(pic.x + pic.w / 2.0, pic.y + pic.h / 2.0 - lt / 2.0 - ls / 2.0, name, Face::Title, emblem, Align::Centre);
    s.text(
        pic.x + pic.w / 2.0,
        pic.y + pic.h / 2.0 + lt / 2.0 - ls / 2.0,
        title.trim_end_matches(" Overhaul").to_uppercase(),
        Face::Small,
        k.dim(),
        Align::Centre,
    );
    if state_on {
        let w = v.measure.width(Face::Small, "IN USE") + 12.0;
        let b = Rect::new(pic.x + 8.0, pic.y + 8.0, w, ls + 4.0);
        s.fill(b, c(tokens::VERDIGRIS));
        s.text(b.x + 6.0, b.y + 2.0, "IN USE", Face::Small, k.tinted(c(tokens::BONE)), Align::Left);
    }
    y = pic.bottom() + 10.0;
    let nav_h = lt + ls + 14.0;
    let left = Rect::new(inner.x, y + (nav_h - 40.0) / 2.0, 40.0, 40.0);
    let right = Rect::new(inner.right() - 40.0, left.y, 40.0, 40.0);
    let dis = Look::disabled(n < 2);
    s.button(v, left, "<", Role::Button, dis, MenuRequest::Browse { panel: panel.into(), delta: -1 });
    s.button(v, right, ">", Role::Button, dis, MenuRequest::Browse { panel: panel.into(), delta: 1 });
    let cx = inner.x + inner.w / 2.0;
    // a long name steps down a size before it is cut
    let face = if v.measure.width(Face::Title, name) > inner.w - 96.0 { Face::Body } else { Face::Title };
    s.text(cx, y, clip(v, face, name, inner.w - 96.0), face, k.body(), Align::Centre);
    s.text(cx, y + lt + 3.0, clip(v, Face::Small, by, inner.w - 96.0), Face::Small, k.dim(), Align::Centre);
    let dots_w = n as f64 * 11.0 - 5.0;
    for i in 0..n {
        let dot = Rect::new((cx - dots_w / 2.0 + i as f64 * 11.0).floor(), y + lt + ls + 8.0, 6.0, 6.0);
        if Some(i) == cur {
            s.fill(dot.grow(2.0), c(tokens::VERDIGRIS));
            s.fill(dot.grow(1.0), c(tokens::INK));
        }
        s.fill(dot, c(if i == at { tokens::BONE } else { tokens::IRON }));
    }
    y + nav_h + 8.0
}

/// A note with its brass rule on the left (`.look-note`). Answers its height.
fn look_note(s: &mut Sheet<MenuRequest>, v: &View, x: f64, y: f64, w: f64, text: &str) -> f64 {
    let k = v.kit();
    let h = s.para(v, Rect::new(x + 10.0, y, w - 10.0, 0.0), text, Face::Small, k.dim());
    s.fill(Rect::new(x, y, 2.0, h), c(tokens::BRASS));
    h + 8.0
}

/// `overhaulPanel` for a card the app reads. Answers its height.
fn look_panel(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, p: &OverhaulPanel) -> f64 {
    let k = v.kit();
    let inner_w = r.w - 31.0;
    if p.options.is_empty() {
        let pic_h = (inner_w * 10.0 / 16.0).floor();
        let h = 14.0 + v.measure.line_h(Face::Small) + 8.0 + pic_h + 14.0;
        let r = Rect::new(r.x, r.y, r.w, h);
        s.boxed(r, Role::Panel, Look::REST);
        s.text(r.x + 17.0, r.y + 14.0, p.title.to_uppercase(), Face::Small, k.dim(), Align::Left);
        let pic = Rect::new(r.x + 17.0, r.y + 22.0 + v.measure.line_h(Face::Small), inner_w, pic_h);
        s.boxed(pic, Role::Well, Look::REST);
        s.label(v, pic, p.empty.as_deref().unwrap_or(""), Face::Small, k.dim());
        return h;
    }
    let n = p.options.len();
    let at = p.at.or(p.current).unwrap_or(0) % n;
    let o = &p.options[at];
    // a dry layout of everything under the head gives the frame its height before it is drawn
    let mut scratch = Sheet::new();
    let head_y =
        look_head(&mut scratch, v, Rect::new(r.x, r.y, r.w, 1.0), &p.id, &p.title, &o.name, &o.by, n, at, p.current);
    let x = r.x + 17.0;
    let mut tail = Sheet::new();
    let mut y = head_y;
    y += tail.para(v, Rect::new(x, y, inner_w, 0.0), &o.blurb, Face::Small, k.body()) + 10.0;
    let in_use = p.current == Some(at);
    let label = if in_use { "In use".to_string() } else { format!("Use {}", o.name) };
    let disabled = in_use || p.blocked.is_some();
    tail.button(
        v,
        Rect::new(x, y, inner_w, ACT_H),
        &label,
        Role::Primary,
        Look::disabled(disabled),
        MenuRequest::UseLook { panel: p.id.clone(), option: o.id.clone() },
    );
    y += ACT_H + 10.0;
    if let Some(b) = p.blocked.as_deref().filter(|_| !in_use) {
        y += look_note(&mut tail, v, x, y, inner_w, b);
    }
    if p.current.is_none() {
        y += look_note(
            &mut tail,
            v,
            x,
            y,
            inner_w,
            "Custom: your own mix from Settings. Using a look sets every switch it covers.",
        );
    }
    y += look_note(&mut tail, v, x, y, inner_w, &p.effect);
    let h = y - r.y + 6.0;
    look_head(s, v, Rect::new(r.x, r.y, r.w, h), &p.id, &p.title, &o.name, &o.by, n, at, p.current);
    s.extend(tail);
    h
}

/// `.look-colours`: a labelled row of pressable choices. Answers the height used.
fn choice_row(
    s: &mut Sheet<MenuRequest>,
    v: &View,
    x: f64,
    y: f64,
    w: f64,
    label: &str,
    list: &[Act<MenuRequest>],
) -> f64 {
    let k = v.kit();
    s.text(x, y, label.to_uppercase(), Face::Small, k.dim(), Align::Left);
    let ly = y + v.measure.line_h(Face::Small) + 4.0;
    let h = acts(s, v, x, ly, w, list);
    ly - y + h + 12.0
}

/// The UI card: the skins, and under Enhanced Plus its colours and its rows. Answers its height.
fn ui_panel(s: &mut Sheet<MenuRequest>, v: &View, r: Rect, d: &MenuData) -> f64 {
    let o = &d.overhauls;
    let k = v.kit();
    let opts = ui_options();
    let cur = opts.iter().position(|(sk, _, _)| *sk == v.dress.skin);
    let at = o.ui_at.or(cur).unwrap_or(0) % opts.len();
    let (skin, by, blurb) = opts[at];
    let inner_w = r.w - 31.0;
    let x = r.x + 17.0;
    let mut scratch = Sheet::new();
    let head_y = look_head(
        &mut scratch,
        v,
        Rect::new(r.x, r.y, r.w, 1.0),
        "ui",
        UI_PANEL.0,
        skin.name(),
        by,
        opts.len(),
        at,
        cur,
    );
    let mut tail: Sheet<MenuRequest> = Sheet::new();
    let mut y = head_y;
    y += tail.para(v, Rect::new(x, y, inner_w, 0.0), blurb, Face::Small, k.body()) + 10.0;
    let worn = Some(at) == cur;
    if skin == Skin::EnhancedPlus && worn {
        // the stones: a swatch each, the chosen one pressed; worn at once
        let now = v.dress.theme.id;
        let mut list = Vec::new();
        for th in PLUS_THEMES.iter() {
            list.push(Act::new(th.name, MenuRequest::SetPlusTheme(th.id)).on(th.id == now));
        }
        let ly = y + v.measure.line_h(Face::Small) + 4.0;
        let h = choice_row(&mut tail, v, x, y, inner_w, "UI color", &list);
        // each press carries its stone's swatch at its left edge
        let mut cx = x;
        let mut cy = ly;
        for th in PLUS_THEMES.iter() {
            let w = act_w(v, th.name).min(inner_w);
            if cx > x && cx + w > x + inner_w {
                cx = x;
                cy += ACT_H + parts::ACTS_GAP;
            }
            let chip = Rect::new(cx + 5.0, cy + (ACT_H - 12.0) / 2.0, 6.0, 12.0);
            tail.fill(chip.grow(1.0), c(frame::OUTLINE));
            tail.fill(chip, c(th.swatch));
            cx += w + parts::ACTS_GAP;
        }
        y += h;
        let cursor = [
            Act::new("Gauntlet", MenuRequest::PlusCursor(true)).on(o.cursor_gauntlet),
            Act::new("System", MenuRequest::PlusCursor(false)).on(!o.cursor_gauntlet),
        ];
        y += choice_row(&mut tail, v, x, y, inner_w, "Cursor", &cursor);
        let hover = [
            Act::new("On", MenuRequest::ItemHover(true)).on(o.item_hover),
            Act::new("Off", MenuRequest::ItemHover(false)).on(!o.item_hover),
        ];
        y += choice_row(&mut tail, v, x, y, inner_w, "Item info on hover", &hover);
        let xb = [
            Act::new("Auto", MenuRequest::Crossbar(Crossbar::Auto)).on(o.crossbar == Crossbar::Auto),
            Act::new("On", MenuRequest::Crossbar(Crossbar::On)).on(o.crossbar == Crossbar::On),
            Act::new("Off", MenuRequest::Crossbar(Crossbar::Off)).on(o.crossbar == Crossbar::Off),
        ];
        y += choice_row(&mut tail, v, x, y, inner_w, "Controller crossbar", &xb);
        let run = [
            Act::new("Toggle", MenuRequest::StickToggle(true)).on(o.stick_toggle),
            Act::new("Hold", MenuRequest::StickToggle(false)).on(!o.stick_toggle),
        ];
        y += choice_row(&mut tail, v, x, y, inner_w, "Left stick run", &run);
        let pad = [
            Act::primary("Controller bindings\u{2026}", MenuRequest::PadBindings),
            Act::new("Reset controller layout", MenuRequest::PadReset),
        ];
        y += acts(&mut tail, v, x, y, inner_w, &pad) + 12.0;
    }
    let label = if worn { "In use".to_string() } else { format!("Use {}", skin.name()) };
    tail.button(
        v,
        Rect::new(x, y, inner_w, ACT_H),
        &label,
        Role::Primary,
        Look::disabled(worn),
        MenuRequest::SetSkin(skin),
    );
    y += ACT_H + 10.0;
    let effect = if o.online { format!("{} {}", UI_PANEL.1, UI_PANEL.2) } else { UI_PANEL.1.to_string() };
    y += look_note(&mut tail, v, x, y, inner_w, &effect);
    let h = y - r.y + 6.0;
    look_head(s, v, Rect::new(r.x, r.y, r.w, h), "ui", UI_PANEL.0, skin.name(), by, opts.len(), at, cur);
    s.extend(tail);
    h
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::Dress;

    pub fn sample(mode: Mode, section: Section) -> MenuData {
        let panel = |id: &str, title: &str| OverhaulPanel {
            id: id.into(),
            title: title.into(),
            effect: "Takes effect at once.".into(),
            empty: None,
            options: vec![
                LookOption {
                    id: "classic".into(),
                    name: "Classic".into(),
                    by: "The original game".into(),
                    blurb: "The original game\u{2019}s own sounds, for a retro feel.".into(),
                },
                LookOption {
                    id: "enhanced".into(),
                    name: "Enhanced".into(),
                    by: "DFO Online and Immersive Footsteps".into(),
                    blurb: "New and improved sounds and ambience.".into(),
                },
            ],
            current: Some(1),
            at: None,
            blocked: None,
        };
        MenuData {
            mode,
            classic_rail: false,
            section,
            home_level: HomeLevel::Top,
            desktop: false,
            build: "abc123".into(),
            pause_tab: PauseTab::System,
            family_shown: false,
            sys: Section::Overhauls,
            clock: ("Morndas, 4th of Sun's Height, 3E 405".into(), "14:05:00".into()),
            marks: Marks { timers: true, post: Some(3), season: true, shop: true },
            profile: Some("Ann".into()),
            window: None,
            confirm: None,
            cards: vec![Card {
                title: "A new character".into(),
                meta: vec!["Race, class, biography, face, skills.".into()],
                stats: vec![],
                acts: vec![CardAct::new("Begin", "new", true)],
                empty: false,
            }],
            settings: SettingsData {
                categories: vec![
                    ("graphics".into(), "Graphics".into(), 31),
                    ("controls".into(), "Controls".into(), 60),
                ],
                category: 0,
                query: String::new(),
                searching: false,
                filter: 0,
                changed: 2,
                restore_kept: false,
                sections: vec![SettingsSection {
                    title: "Display".into(),
                    rows: vec![SettingRow {
                        key: "Video/VSync".into(),
                        name: "VSync".into(),
                        note: Some("Match the screen's refresh.".into()),
                        kinds: vec![Kind::Classic],
                        value: RowValue::Bar { labels: vec!["Off".into(), "On".into()], at: 1 },
                        locked: false,
                        picked: false,
                    }],
                }],
                detail: Detail::Category { title: "Graphics".into(), options: 31, changed: 2 },
                controls: None,
                sheet_open: false,
                scroll: 0.0,
            },
            overhauls: OverhaulsData {
                texture: OverhaulPanel {
                    id: "texture".into(),
                    title: "Texture Overhaul".into(),
                    ..panel("texture", "Texture Overhaul")
                },
                sound: panel("sound", "Sound Overhaul"),
                ui_at: None,
                cursor_gauntlet: true,
                item_hover: true,
                crossbar: Crossbar::Auto,
                stick_toggle: true,
                online: false,
            },
            journal: JournalData::default(),
            about: AboutData { update: Some("412".into()), build: "abc123".into(), keys: 240, credits: vec![] },
            scroll: 0.0,
        }
    }

    fn reqs(s: &Sheet<MenuRequest>) -> Vec<MenuRequest> {
        s.hits().into_iter().map(|(_, q)| q).collect()
    }

    fn inside(s: &Sheet<MenuRequest>, w: f64, h: f64) {
        for (r, q) in s.hits() {
            assert!(r.x >= -0.5 && r.y >= -0.5 && r.right() <= w + 0.5 && r.bottom() <= h + 0.5, "{q:?} {r:?}");
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(pause_tab_ids(), ["quests", "stats", "growth", "holdings", "family", "tutorials", "system"]);
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(bar_reading(&l(&["Off", "On"]), 0), BarReading { off: Some(0), switch: true, on: false });
        assert!(bar_reading(&l(&["Full", "Half", "Quarter", "Off"]), 0).on);
        assert!(bar_reading(&l(&["Pixel", "Smooth"]), 0).on);
        assert_eq!(skill_tick_text(None), "");
        assert_eq!(
            skill_tick_text(Some(SkillTick { have: 3, need: 9, ..Default::default() })),
            "3 / 9 uses to the next point"
        );
        assert_eq!(
            skill_tick_text(Some(SkillTick { ready: true, wait: 61.0, ..Default::default() })),
            "Ready - a rest or a trip raises it once 2 more hours have passed"
        );
        assert!(offline_section(Section::Test) && !offline_section(Section::Online));
    }

    #[test]
    fn the_ui_card_switches_skin_and_colour() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, Some("ember")), &m);
            let mut d = sample(Mode::Boot, Section::Overhauls);
            d.scroll = 0.0;
            let s = sheet(&v, &d);
            inside(&s, w, h);
            let q = reqs(&sheet(&View { h: 4000.0, ..v }, &d));
            assert!(q.contains(&MenuRequest::SetPlusTheme("stone")), "{w}");
            // the worn skin's Use is dead; browsing to another look offers it
            assert!(!q.contains(&MenuRequest::SetSkin(Skin::EnhancedPlus)));
            d.overhauls.ui_at = Some(1);
            let q = reqs(&sheet(&View { h: 4000.0, ..v }, &d));
            assert!(q.contains(&MenuRequest::SetSkin(Skin::Enhanced)));
            assert!(!q.contains(&MenuRequest::SetPlusTheme("stone")));
        }
        // under plain Enhanced the colours are not offered, and Enhanced Plus is a press away
        let v = View::new(960.0, 4000.0, Dress::new(Skin::Enhanced, None), &m);
        let mut d = sample(Mode::Boot, Section::Overhauls);
        d.overhauls.ui_at = Some(2);
        let q = reqs(&sheet(&v, &d));
        assert!(q.contains(&MenuRequest::SetSkin(Skin::EnhancedPlus)));
        assert!(!q.iter().any(|r| matches!(r, MenuRequest::SetPlusTheme(_))));
    }

    #[test]
    fn the_door_asks_two_questions_and_backs_out() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let mut d = sample(Mode::Boot, Section::Home);
            let s = sheet(&v, &d);
            inside(&s, w, h);
            let q = reqs(&s);
            assert!(q.contains(&MenuRequest::Level(HomeLevel::Where)));
            assert!(q.contains(&MenuRequest::Level(HomeLevel::Offline)));
            assert!(q.contains(&MenuRequest::Go(Section::Overhauls)));
            d.home_level = HomeLevel::Offline;
            let s = sheet(&v, &d);
            inside(&s, w, h);
            assert!(reqs(&s).contains(&MenuRequest::Go(Section::Test)));
            assert_eq!(key(&d, MenuKey::Back), Some(MenuRequest::Level(HomeLevel::Top)));
        }
    }

    #[test]
    fn the_pause_face_tabs_and_marks() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let mut d = sample(Mode::Pause, Section::Home);
            d.sys = Section::Settings;
            let s = sheet(&v, &d);
            inside(&s, w, h);
            let q = reqs(&s);
            assert!(q.contains(&MenuRequest::PauseTab(PauseTab::Stats)));
            assert!(!q.contains(&MenuRequest::PauseTab(PauseTab::Family)));
            assert!(q.contains(&MenuRequest::OpenTimers));
            assert!(q.contains(&MenuRequest::Post(PostRequest::OpenWindow)));
            assert!(q.contains(&MenuRequest::Sys(Section::About)));
            assert!(q.contains(&MenuRequest::SetSegment { key: "Video/VSync".into(), at: 0 }));
            // a press on the scrim resumes; on the window it does not
            assert_eq!(s.hit_at(2.0, 2.0), Some(MenuRequest::Outside));
            assert_eq!(key(&d, MenuKey::Back), Some(MenuRequest::Resume));
        }
    }

    #[test]
    fn a_locked_bar_has_no_hit_and_escape_closes_inner_first() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &m);
        let mut d = sample(Mode::Boot, Section::Settings);
        d.settings.sections[0].rows[0].locked = true;
        let q = reqs(&sheet(&v, &d));
        assert!(!q.iter().any(|r| matches!(r, MenuRequest::SetSegment { .. })));
        assert_eq!(key(&d, MenuKey::Back), Some(MenuRequest::Go(Section::Home)));
        d.settings.sheet_open = true;
        assert_eq!(key(&d, MenuKey::Back), Some(MenuRequest::CloseSheet));
        d.confirm = Some(Confirm { title: "Reset Everything".into(), body: RESET_ALL_ASK.into(), yes: "Reset".into() });
        assert_eq!(key(&d, MenuKey::Back), Some(MenuRequest::ConfirmNo));
    }
}
