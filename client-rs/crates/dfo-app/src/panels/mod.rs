//! The DFO windows beyond the classic ones: dfo-ui-social's, dfo-ui-systems' and dfo-ui-world's, opened as the JS
//! opens them. A key opens its window (Enter the chat, F the social panel, the Professions key, the map keys while the
//! held map is worn), the world opens a door's window ([`dfo_intent::Player::door`]), and the pages of the Enhanced
//! pause menu open through [`Panels::open`] (the skin hook). While one is up it takes every key and press, as the
//! classic screens do; each press goes to the world as an [`Intent`] (mostly [`Intent::Ui`]) and decides nothing.
//!
//! The windows read their rows from the [`Feed`]: one state per window, None until the world has said. The HUD's
//! layers (the party cards, the names, the pickup feed, the loot banners, the professions' toasts and the boss bars)
//! draw over the world every frame no window covers it ([`hud`]). Gamepads and touch feed the same requests
//! ([`pads`]).

pub mod arena; // pkg-dungeon-windows
pub mod arena_gate; // pkg-dungeon-windows
pub mod arena_model; // pkg-screens
pub mod automap;
pub mod card_table; // pkg-screens
pub mod cards;
pub mod controls_pop;
pub mod decor_catalogue; // pkg-panels-open
pub mod desk;
pub mod dial;
pub mod enh;
pub mod enh_shop;
pub mod feed;
pub mod grimoire;
pub mod heldmap;
pub mod holdings;
pub mod hud;
pub mod hudedit;
pub mod imperial_open; // pkg-panels-open
pub mod netfeed;
pub mod netfeed_acct; // pkg-panels-acct
pub mod netfeed_open;
pub mod netfeed_open_decor; // pkg-panels-open
pub mod netfeed_trade; // pkg-panels-trade
pub mod open_doors; // pkg-panels-open
pub mod openers;
pub mod packpick_open; // pkg-panels-open
pub mod pads;
pub mod panes;
pub mod revenant_rows; // pkg-dungeon-windows
pub mod rumour_open; // pkg-panels-open
pub mod samples;
pub mod seat_open; // pkg-panels-open
pub mod social;
pub mod spellmaker_open; // pkg-panels-open
pub mod start_choice; // pkg-winrows-reach2
pub mod systems;
pub mod townsheet_open; // pkg-panels-open
pub mod trade_rules; // pkg-panels-trade
pub mod uicards;
pub mod vendor_tab; // pkg-panels-trade
pub mod widgets_open; // pkg-panels-open
pub mod work_tab; // pkg-panels-trade
pub mod worldui;

use dfo_intent::{Intent, Player, UiAsk};
use dfo_ui::image::UiImage;
use dfo_ui::msgbox::BoxRow;
use dfo_ui::native::{native_metrics, point_to_native};
use dfo_ui::servicebox::{BoxAnswer, BoxKind, ServiceBox, ServiceBoxes};
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};
use dfo_ui_frame::motion::unfold_at;
use dfo_ui_frame::stack::{StackEvent, WinFlags, WindowStack};

pub use feed::Feed;

use crate::screens::Screen;
use crate::store::Store;

pub use dfo_ui_enhanced::skin::Skin;

/// The skin in force (src/systems/uiSkin.js `uiSkin`): the command line's `--skin` for this run, else the stored choice
/// (store key `UI/Skin`, dfo-ui-enhanced's tokens), else the JS's default, Enhanced Plus. Read each frame, so a new
/// choice in the settings switches the windows at once.
pub fn skin_of(store: &Store, cli: Option<&str>) -> Skin {
    dfo_ui_enhanced::skin::resolve_skin(cli, Some(store.get("UI/Skin", "")))
}

/// The hotbar the quick slots style puts up (enhancedHotbar.js `hotbarMode`, `hotbarDiamond`, `hotbarGems`): the row
/// of ten (in diamond sockets under `hotbarShape` `diamond`), the diamond's four, or none (the diamond quick slots, or
/// off).
// shortcut: Plus's pad crossbar and the PvP set's forced bar are not read; upgrade when the app tracks the pad.
pub fn hotbar_shape(style: &str, shape: &str) -> Option<dfo_ui_enhanced::play::hotbar::Shape> {
    use dfo_ui_enhanced::play::hotbar::Shape;
    match style {
        "hotbar" if shape == "diamond" => Some(Shape::Gems),
        "hotbar" => Some(Shape::Row),
        "diamond" => Some(Shape::Diamond),
        _ => None,
    }
}

/// Where the Enhanced skins plug in: their own window for one of these (the Enhanced pause menu's pages, its dress
/// over a window), asked each time a window opens. None keeps this module's own. dfo-ui-enhanced's `Dress` is the
/// hook's to build from the skin and the stored Plus theme (`UI/PlusTheme`).
pub trait SkinHook {
    fn panel(&mut self, skin: Skin, id: PanelId) -> Option<Box<dyn Panel>>;
}

macro_rules! panel_ids {
    ($($id:ident = $name:literal,)*) => {
        /// A DFO window, by the name `--screen` takes.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum PanelId { $($id,)* }

        impl PanelId {
            pub const NAMES: &'static [(&'static str, PanelId)] = &[$(($name, PanelId::$id),)*];

            pub fn from_name(name: &str) -> Option<PanelId> {
                PanelId::NAMES.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
            }

            pub fn name(self) -> &'static str {
                match self { $(PanelId::$id => $name,)* }
            }
        }
    };
}

panel_ids! {
    Chat = "chat",
    Social = "social",
    Companions = "companions",
    Notice = "notice",
    Market = "market",
    Seat = "seat",
    Broker = "broker",
    Stable = "stable",
    Family = "family",
    Account = "account",
    Save = "save",
    Credits = "credits",
    Chargen = "chargen",
    Professions = "professions",
    Collections = "collections",
    Wardrobe = "wardrobe",
    Reforge = "reforge",
    Lift = "lift",
    Decor = "decor",
    Rest = "rest",
    Bounty = "bounty",
    Payday = "payday",
    Questlines = "questlines",
    Revenants = "revenants",
    Fate = "fate",
    Growth = "growth",
    Legacy = "legacy",
    Succession = "succession",
    HeldMap = "heldmap",
    HeldTown = "heldtown",
    HeldDungeon = "helddungeon",
    TravelPopup = "travelpopup",
    Journey = "journey",
    EtherChart = "etherchart",
    WildZone = "wildzone",
    Plunder = "plunder",
    Yard = "yard",
    Fleet = "fleet",
    EgBoard = "egboard",
    EgStart = "egstart",
    EgPanel = "egpanel",
    EgRecap = "egrecap",
    Firmament = "firmament",
    PoiEditor = "poieditor",
    PoiLibrary = "poilibrary",
    PoiReview = "poireview",
    PoiHistory = "poihistory",
    PoiUv = "poiuv",
    Bank = "bank",
    IconPicker = "iconpicker",
    ItemMaker = "itemmaker",
    PeerMenu = "peermenu",
    Spyglass = "spyglass",
    Lockpick = "lockpick",
    Wyrd = "wyrd",
    Shipyard = "shipyard",
    Profile = "profile",
    Stats = "stats",
    Sky = "sky",
    Captain = "captain",
    PvpMenu = "pvpmenu",
    Coven = "coven",
    BankLedger = "bankledger",
    Potion = "potion",
    Teleport = "teleport",
    GuildRanks = "guildranks",
    SkinCard = "skincard",
    Tutorials = "tutorials",
    HomeTransfer = "hometransfer",
    Transport = "transport",
    AskBox = "askbox",
    Wait = "wait",
    Overhauls = "overhauls",
    Enhanced = "enh",
    QuickDial = "dial",
    Vendors = "vendors", // pkg-panels-trade
    GuildWork = "guildwork", // pkg-panels-trade
    MagicItem = "magicitem", // pkg-panels-open
    SpellMaker = "spellmaker", // pkg-panels-open
    PackPick = "packpick", // pkg-panels-open
    // pkg-winrows-reach2
    StartChoice = "startchoice",
    // pkg-dungeon-windows
    Arena = "arena",
    CardTable = "cardtable", // pkg-screens
}

/// What a window reads while it answers or draws.
pub struct PCtx<'a> {
    pub feed: &'a Feed,
    pub player: &'a Player,
    pub font: &'a Font,
    /// FONT0002, the classic pickers' small face.
    pub small: &'a Font,
    pub boxes: &'a dfo_ui::msgbox::MsgBoxArt,
    /// The window's size, pixels.
    pub w: f64,
    pub h: f64,
    /// Seconds since the client started.
    pub now: f64,
    pub shift: bool,
    /// A Control key is down (a shortcut bound with Ctrl).
    pub ctrl: bool,
    pub skin: Skin,
    /// The skin and Plus colour drawn now.
    pub dress: dfo_ui_enhanced::skin::Dress,
    /// The enhanced screens' faces and kit, once the first draw has loaded them.
    pub enh: Option<&'a enh::EnhArt>,
    /// Item pictures by TEXTURE key, loaded for the player's pieces before each draw.
    pub icons: &'a enh::Icons,
    /// The world's vitals (the character sheet's bars).
    pub vitals: dfo_intent::Hud,
    /// The player's composed paper doll (the pack's figure).
    pub doll: Option<TexId>,
    /// The player's own settings (the Enhanced settings rows read them).
    pub store: &'a Store,
    /// The DFO Grimoire dress is worn.
    pub grimoire: bool,
    /// The key bindings in force (the Enhanced Controls pane stages over them).
    pub bindings: &'a crate::bindings::Bindings,
}

impl<'a> PCtx<'a> {
    /// The held modifiers as the classic shortcuts read them (`keyboardModifiers`, virtual bits).
    pub fn mods(&self) -> u32 {
        dfo_ui_panes::shortcuts::keyboard_modifiers(self.ctrl, self.shift, false)
    }

    /// A context with no art, for tests.
    #[cfg(test)]
    pub fn bare(
        feed: &'a Feed,
        player: &'a Player,
        icons: &'a enh::Icons,
        dress: dfo_ui_enhanced::skin::Dress,
    ) -> Self {
        static FONT: std::sync::LazyLock<Font> = std::sync::LazyLock::new(|| Font {
            fnt: dfo_assets::fnt::FntFile { fixed_width: 8, fixed_height: 8, glyphs: Vec::new() },
            tex: TexId(0),
        });
        static BOXES: std::sync::LazyLock<dfo_ui::msgbox::MsgBoxArt> =
            std::sync::LazyLock::new(|| dfo_ui::msgbox::MsgBoxArt { slices: Vec::new(), buttons: Vec::new() });
        static STORE: std::sync::LazyLock<Store> = std::sync::LazyLock::new(Store::default);
        static BINDINGS: std::sync::LazyLock<crate::bindings::Bindings> =
            std::sync::LazyLock::new(crate::bindings::Bindings::defaults);
        PCtx {
            feed,
            player,
            font: &FONT,
            small: &FONT,
            boxes: &BOXES,
            w: 960.0,
            h: 600.0,
            now: 0.0,
            shift: false,
            ctrl: false,
            skin: dress.skin,
            dress,
            enh: None,
            icons,
            vitals: dfo_intent::Hud::default(),
            doll: None,
            store: &STORE,
            grimoire: false,
            bindings: &BINDINGS,
        }
    }
}

/// One input as a window takes it: `v` the native 320x200 point (None off the frame), `x`, `y` the window's pixels.
#[derive(Clone, Copy, Debug)]
pub enum PEv<'a> {
    /// A key's down edge (`code` the JS's `e.code`); `ch` the character it types; `own` the key that opened it.
    Key {
        code: &'a str,
        ch: Option<char>,
        own: bool,
    },
    KeyUp(&'a str),
    Down {
        v: Option<(f64, f64)>,
        x: f64,
        y: f64,
        right: bool,
    },
    Move {
        v: Option<(f64, f64)>,
        x: f64,
        y: f64,
    },
    Up {
        v: Option<(f64, f64)>,
        x: f64,
        y: f64,
        right: bool,
    },
    /// The wheel, pixels (positive: down the page), at the pointer.
    Wheel {
        dy: f64,
        x: f64,
        y: f64,
    },
    /// The pointer left the window (a drag ends).
    Lost,
}

impl PEv<'_> {
    /// The wheel's notch, as the page kits take it.
    fn dir(dy: f64) -> i32 {
        dy.signum() as i32
    }
}

/// What a window's answer asks of the host.
#[derive(Debug, PartialEq)]
pub enum Out {
    None,
    Close,
    Send(Intent),
    SendClose(Intent),
    /// Another of these windows in its place.
    Open(PanelId),
    /// A classic screen in its place (the social panel's Guild tab: the guild window).
    Classic(Screen),
    /// Ask for a line of text; the answer comes back to [`Panel::answered`] with `tag`.
    Field {
        tag: &'static str,
        label: String,
        value: String,
    },
    /// Ask Yes or No; Yes comes back to [`Panel::answered`] with `tag`.
    Confirm {
        tag: &'static str,
        rows: Vec<String>,
    },
    /// Store a player's choice (`UI/Skin`, `UI/PlusTheme`, a settings row): it is in force from the next frame.
    Pref(&'static str, String),
    /// Store several choices at once (a tab's or every row's defaults).
    Prefs(Vec<(&'static str, String)>),
    /// Keep these key bindings (the Enhanced Controls pane's Confirm): saved, and in force from the next frame.
    Bindings(Box<crate::bindings::Bindings>),
}

/// One DFO window up.
pub trait Panel {
    fn id(&self) -> PanelId;
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out;
    fn frame(&mut self, _dt: f64, _c: &PCtx) -> Out {
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId);
    // pkg-worldhosts-passes
    /// The Season book's window is this panel's up (seasonBookHost.js reads while it is open).
    fn season_book_open(&self) -> bool {
        false
    }
    // pkg-worldhosts-passes end
    fn answered(&mut self, _tag: &'static str, _text: String, _c: &PCtx) -> Out {
        Out::None
    }
    /// The classic world screen this window stands for (an Enhanced twin), which closes it when the world ends it.
    fn world_screen(&self) -> Option<Screen> {
        None
    }
    /// The classic screen this window is the Enhanced twin of (its key closes it, another twin's key swaps it).
    fn twin(&self) -> Option<Screen> {
        None
    }
    /// The pad's quick act at window pixels `(x, y)` (X over a row: its primary act without the card); None leaves
    /// it a plain press.
    fn quick_act(&mut self, _x: f64, _y: f64, _c: &PCtx) -> Option<Out> {
        None
    }
    /// The pad's shoulder turn: the window's visible tab strip one tab on (`dir` -1 or +1). None when it has none.
    fn cycle_tab(&mut self, _dir: i32, _c: &PCtx) -> Option<Out> {
        None
    }
    /// The controls' rects, window pixels: the pad's focus steps and its cursor's pull.
    fn targets(&self) -> Vec<[f64; 4]> {
        Vec::new()
    }
    /// The sounds the window's last input or frame asked for (a press's ButtonClick), taken by the host.
    fn sounds(&mut self) -> Vec<dfo_audio::cues::Cue> {
        Vec::new()
    }
}

/// An ARENA2 file by name, any case.
pub fn arena2_read(name: &str) -> Option<Vec<u8>> {
    dfo_assets::arena2_path().and_then(|a| crate::screenart::read_arena2(&a, name).ok())
}

/// ART_PAL.COL, the windows' palette.
pub fn arena2_palette() -> Option<dfo_assets::palette::DfPalette> {
    dfo_assets::palette::DfPalette::from_file(&arena2_read("ART_PAL.COL")?, "ART_PAL.COL").ok()
}

/// A PNG as RGBA.
pub fn decode_png(path: &std::path::Path) -> Result<UiImage, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    decode_png_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// PNG bytes as RGBA.
pub fn decode_png_bytes(bytes: &[u8]) -> Result<UiImage, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; r.output_buffer_size().ok_or("png size")?];
    let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => {
            buf[..info.buffer_size()].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        }
        t => return Err(format!("colour type {t:?}")),
    };
    Ok(UiImage { width: info.width, height: info.height, rgba })
}

/// WebP bytes as RGBA.
pub fn decode_webp_bytes(bytes: &[u8]) -> Result<UiImage, String> {
    let mut dec = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let (width, height) = dec.dimensions();
    let mut px = vec![0; dec.output_buffer_size().ok_or("webp size")?];
    dec.read_image(&mut px).map_err(|e| e.to_string())?;
    let rgba = if dec.has_alpha() { px } else { px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect() };
    Ok(UiImage { width, height, rgba })
}

/// JPEG bytes as RGBA.
pub fn decode_jpeg_bytes(bytes: &[u8]) -> Result<UiImage, String> {
    let mut dec = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    let px = dec.decode().map_err(|e| e.to_string())?;
    let info = dec.info().ok_or("jpeg info")?;
    let rgba = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        f => return Err(format!("pixel format {f:?}")),
    };
    Ok(UiImage { width: info.width as u32, height: info.height as u32, rgba })
}

/// `screen`'s request `verb` with its arguments.
pub fn ask(screen: PanelId, verb: &str, args: Vec<String>) -> Intent {
    Intent::Ui(UiAsk { screen: screen.name().into(), verb: verb.into(), args })
}

/// Window `screen`'s request `verb`, by the name the world knows it (a window with no [`PanelId`], as the hotbar).
pub fn ask_named(screen: &str, verb: &str, args: Vec<String>) -> Intent {
    Intent::Ui(UiAsk { screen: screen.into(), verb: verb.into(), args })
}

/// A window crate's request as an [`Intent::Ui`]: its variant is the verb, its fields (as the crate prints them,
/// named ones as `name=value`, strings unquoted) the arguments.
pub fn req<R: std::fmt::Debug>(screen: PanelId, r: &R) -> Intent {
    req_named(screen.name(), r)
}

/// [`req`] for a screen with no [`PanelId`] (the Spire's HUD).
pub fn req_named<R: std::fmt::Debug>(screen: &str, r: &R) -> Intent {
    let text = format!("{r:?}");
    let (verb, rest) = text.split_at(text.find([' ', '(', '{']).unwrap_or(text.len()));
    // One outer pair only: a last field such as `Some(3)` keeps its own parenthesis.
    let rest = rest.trim();
    let inner = rest
        .strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .or_else(|| rest.strip_prefix('{').and_then(|r| r.strip_suffix('}')))
        .unwrap_or(rest)
        .trim();
    ask_named(screen, verb, split_top(inner).into_iter().map(|a| unquote(&a)).collect())
}

/// `a, b(c, d), "e, f"` at its top level: `a`, `b(c, d)`, `"e, f"`.
fn split_top(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut quoted, mut esc) = (Vec::new(), String::new(), 0i32, false, false);
    for c in s.chars() {
        match c {
            _ if esc => esc = false,
            '\\' if quoted => esc = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(std::mem::take(&mut cur).trim().to_string());
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// `name: "x"` as `name=x`; `"x"` as `x`.
fn unquote(a: &str) -> String {
    let (name, v) = match a.split_once(": ") {
        Some((n, v)) if n.chars().all(|c| c.is_alphanumeric() || c == '_') => (Some(n), v),
        _ => (None, a),
    };
    let v = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).map_or(v.to_string(), |v| v.replace("\\\"", "\""));
    name.map_or(v.clone(), |n| format!("{n}={v}"))
}

/// A [`PCtx`] over the host's own fields (a macro, so the host's other fields stay free to borrow).
macro_rules! ctx {
    ($s:ident, $player:expr, $fonts:expr, $boxes:expr, $skin:expr, $icons:expr, $doll:expr, $store:expr) => {
        PCtx {
            feed: &$s.feed,
            player: $player,
            font: &$fonts[3],
            small: &$fonts[2],
            boxes: $boxes,
            w: $s.size.0,
            h: $s.size.1,
            now: $s.clock,
            shift: $s.shift,
            ctrl: $s.ctrl,
            skin: $skin,
            dress: dfo_ui_enhanced::skin::Dress::new($skin, Some(&$s.theme)),
            enh: $s.enh.as_ref(),
            icons: $icons,
            vitals: $s.vitals,
            doll: $doll,
            store: $store,
            grimoire: $s.grimoire,
            bindings: &$s.bindings,
        }
    };
}

/// The DFO windows: the one up, the feed they read, the HUD's layers and the pads.
pub struct Panels {
    /// The window up (the stack's top) and the ones it covers, bottom first (src/ui/windowStack.js order).
    open: Option<Box<dyn Panel>>,
    under: Vec<Box<dyn Panel>>,
    stack: WindowStack<PanelId>,
    /// The clock when the window up was pushed (its unfold), and a push took the top (the host lets go of keys).
    top_since: f64,
    pub clear_actions: bool,
    pub feed: Feed,
    pub hook: Option<Box<dyn SkinHook>>,
    /// What the windows asked of the world, for the next tick.
    pub intents: Vec<Intent>,
    /// A classic screen a window asked for.
    pub classic: Option<Screen>,
    pub layers: hud::Layers,
    pub pads: pads::Pads,
    /// The world's door last opened, and the one the player closed until the world ends it.
    door_seen: Option<String>,
    dismissed: Option<String>,
    boxes: ServiceBoxes,
    asks: Vec<(u32, &'static str)>,
    next_box: u32,
    /// The window's size at the last draw, pixels.
    pub size: (f64, f64),
    clock: f64,
    /// A Shift key is down (the typed character's case), and a Control key.
    pub shift: bool,
    pub ctrl: bool,
    /// The windows' sounds, for the client's cue bus.
    pub cues: crate::sound::CueBus,
    /// The enhanced screens' art, loaded at the first draw.
    /// pkg-screens: the death screen's data while the player lies dead, for the enhanced face.
    pub death: Option<dfo_ui_enhanced::talk::death::DeathData>,
    enh: Option<enh::EnhArt>,
    /// The stored Plus colour (`UI/PlusTheme`), the world's vitals and the heading (0..1), set by the host each frame.
    pub theme: String,
    pub vitals: dfo_intent::Hud,
    pub heading: f64,
    /// The choices a window stored ([`Out::Pref`]), for the host's store.
    pub prefs: Vec<(&'static str, String)>,
    /// The key bindings in force, set by the host; and the ones a window confirmed ([`Out::Bindings`]), for the host.
    pub bindings: crate::bindings::Bindings,
    pub bindings_out: Option<crate::bindings::Bindings>,
    /// The pad's cursor, window pixels, while the pad shows it.
    pub pad_cursor: Option<(f64, f64)>,
    /// The Grimoire dress is worn (set by the host each frame), and its desk once cut (None: not yet; Some(None):
    /// the pack would not load).
    pub grimoire: bool,
    grim_desk: Option<Option<(TexId, f64, f64)>>,
    /// The movable HUD's layout and its editor (Alt+U).
    pub arrange: hudedit::HudArrange,
    /// pkg-panels-open: the hotbar's PvP door's word while the PvP set is up (enhancedHotbar.js secondOn), set by the
    /// host each frame, and the hotbar's last drawn sheet for its presses.
    pub hotbar_pvp: Option<String>, // pkg-panels-open
    /// pkg-panels-open: decorTool.js createDecorButton stands (the room is mine), and where it was drawn.
    pub decor_button: bool, // pkg-panels-open
    decor_rect: Option<(f64, f64, f64, f64)>, // pkg-panels-open
    hotbar_sheet: Option<dfo_ui_enhanced::sheet::Sheet<dfo_ui_enhanced::play::hotbar::HotbarRequest>>, // pkg-panels-open
    /// pkg-screens: the card table's strip at the screen's foot (cardTableHud.js), over the world while seated.
    pub card: card_table::CardStrip,
}

impl Default for Panels {
    fn default() -> Self {
        Panels::new(Feed::default())
    }
}

impl Panels {
    pub fn new(feed: Feed) -> Panels {
        Panels {
            open: None,
            under: Vec::new(),
            stack: WindowStack::new(None),
            top_since: 0.0,
            clear_actions: false,
            feed,
            hook: Some(Box::new(enh::EnhHook)),
            intents: Vec::new(),
            classic: None,
            layers: hud::Layers::default(),
            pads: pads::Pads::default(),
            door_seen: None,
            dismissed: None,
            boxes: ServiceBoxes::default(),
            asks: Vec::new(),
            next_box: 0,
            size: (1.0, 1.0),
            clock: 0.0,
            shift: false,
            ctrl: false,
            cues: crate::sound::CueBus::default(),
            enh: None,
            death: None,
            theme: String::new(),
            vitals: dfo_intent::Hud::default(),
            heading: 0.0,
            prefs: Vec::new(),
            bindings: crate::bindings::Bindings::defaults(),
            bindings_out: None,
            pad_cursor: None,
            grimoire: false,
            grim_desk: None,
            arrange: hudedit::HudArrange::default(),
            hotbar_pvp: None,    // pkg-panels-open
            decor_button: false, // pkg-panels-open
            decor_rect: None,    // pkg-panels-open
            hotbar_sheet: None,  // pkg-panels-open
            card: Default::default(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    // pkg-worldhosts-passes
    /// The Season book's window is up (the window on top holds it).
    pub fn season_book_open(&self) -> bool {
        self.open.as_ref().is_some_and(|p| p.season_book_open())
    }
    // pkg-worldhosts-passes end

    pub fn shown(&self) -> Option<PanelId> {
        self.open.as_ref().map(|p| p.id())
    }

    /// The classic world screen the window up stands for, if it is an Enhanced twin.
    pub fn twin_world(&self) -> Option<Screen> {
        self.open.as_ref().and_then(|p| p.world_screen())
    }

    /// The classic screen the window up is the Enhanced twin of.
    pub fn twin(&self) -> Option<Screen> {
        self.open.as_ref().and_then(|p| p.twin())
    }

    /// The controls of the window up (the pad's focus and pull).
    pub fn targets(&self) -> Vec<[f64; 4]> {
        self.open.as_ref().map(|p| p.targets()).unwrap_or_default()
    }

    /// Put `p` up over nothing else (an Enhanced twin, a sample screen).
    pub fn mount(&mut self, p: Box<dyn Panel>) {
        self.drop_all();
        self.push(p);
    }

    /// `pushWindow`: `p` over the window up, which stays painted under it (the JS windows are DOM) and gets no input.
    fn push(&mut self, p: Box<dyn Panel>) {
        self.boxes = ServiceBoxes::default();
        self.asks.clear();
        if let Some(o) = self.open.take() {
            self.under.push(o);
        }
        self.stack.push(p.id(), WinFlags { previous_window: true, ..WinFlags::default() });
        self.open = Some(p);
        self.stack_events();
    }

    /// The stack's hooks: a pushed top unfolds from now; a push that took the top lets go of the held keys.
    fn stack_events(&mut self) {
        for e in self.stack.take_events() {
            match e {
                StackEvent::Push(w) if self.stack.top_window() == Some(w) => self.top_since = self.clock,
                StackEvent::ClearActions => self.clear_actions = true,
                _ => {}
            }
        }
    }

    /// Every window goes (a classic screen or a twin takes over).
    fn drop_all(&mut self) {
        while self.drop_open().is_some() {}
    }

    /// Take the window up away with no word to the world (its world screen ended).
    pub fn drop_quiet(&mut self) {
        self.drop_open();
    }

    /// Open `id` over nothing else; false when the feed has no state for it. The skin hook's own window wins.
    pub fn open(&mut self, id: PanelId, skin: Skin, player: &Player) -> bool {
        let made = self.hook.as_mut().and_then(|h| h.panel(skin, id)).or_else(|| self.make(id, player));
        // world.js socialPick: F with no player in front is the social panel
        if made.is_none() && id == PanelId::PeerMenu {
            return self.open(PanelId::Social, skin, player);
        }
        let Some(p) = made else { return false };
        if id == PanelId::Chat {
            self.layers.chat.open = true;
        }
        self.push(p);
        true
    }

    fn make(&self, id: PanelId, player: &Player) -> Option<Box<dyn Panel>> {
        social::make(id, &self.feed, player)
            .or_else(|| systems::make(id, &self.feed, player))
            .or_else(|| worldui::make(id, &self.feed, player))
            .or_else(|| desk::make(id, &self.feed, player))
            .or_else(|| panes::make(id, &self.feed, player))
            .or_else(|| cards::make(id, &self.feed, player))
            .or_else(|| uicards::make(id, &self.feed, player))
            .or_else(|| dial::make(id, &self.feed, player))
            .or_else(|| vendor_tab::make(id, &self.feed, player)) // pkg-panels-trade
            .or_else(|| work_tab::make(id, &self.feed, player)) // pkg-panels-trade
            .or_else(|| widgets_open::make(id, &self.feed, player)) // pkg-panels-open
            // pkg-winrows-reach2
            .or_else(|| start_choice::make(id, &self.feed, player))
            // pkg-dungeon-windows
            .or_else(|| arena::make(id, &self.feed, player))
    }

    pub fn close(&mut self) {
        if let Some(id) = self.drop_open() {
            // A door's window closed here tells the world (unless its own last request just did), and stays shut
            // until the world opens another.
            if self.door_seen.as_deref() == Some(id.name()) {
                self.dismissed = self.door_seen.clone();
                let told = matches!(self.intents.last(), Some(Intent::Ui(a)) if a.screen == id.name());
                if !told {
                    self.intents.push(ask(id, "Close", Vec::new()));
                }
            }
        }
    }

    /// The window up goes, with its boxes and the chat's open flag, so nothing of it answers the next one; the
    /// window it covered is the top again.
    fn drop_open(&mut self) -> Option<PanelId> {
        let id = self.open.take().map(|p| p.id());
        if id == Some(PanelId::Chat) {
            self.layers.chat.open = false;
        }
        self.boxes = ServiceBoxes::default();
        self.asks.clear();
        if id.is_some() {
            self.open = self.under.pop();
            self.stack.pop();
            self.stack_events();
        }
        id
    }

    /// The window a key opens while nothing is up: the chat on ActivateCursor, the social panel on SocialInteract
    /// (F with no player in sight), the professions on their key, the held map on the map keys while it is worn (and
    /// the ether chart on them at sea past the Veil).
    pub fn opener(actions: &[&str], skin: Skin, store: &Store, past_veil: bool, inside: bool) -> Option<PanelId> {
        let has = |a: &str| actions.contains(&a);
        // src/ui/map/mapSkin.js heldMapChosen: the Enhanced skin and the Features row's `heldMap` switch, on by default.
        let held = skin.is_enhanced() && store.get("UI/HeldMap", "True") == "True";
        if (has("TravelMap") || has("AutoMap")) && past_veil {
            return Some(PanelId::EtherChart);
        }
        if has("TravelMap") && held {
            return Some(PanelId::HeldMap);
        }
        if has("AutoMap") && held {
            return Some(if inside { PanelId::HeldDungeon } else { PanelId::HeldTown });
        }
        // src/ui/pixelDial.js `openPixelDial`: the quick dial is the Enhanced skins' only.
        if has("QuickDial") && skin.is_enhanced() {
            return Some(PanelId::QuickDial);
        }
        openers::key_opener(actions).filter(|p| *p != PanelId::QuickDial)
    }

    /// The world's door opens its window when nothing is up and the player did not just close it; a door the world
    /// shuts closes its window.
    pub fn watch(&mut self, player: &Player, skin: Skin, free: bool) {
        let door = player.door.clone();
        if self.dismissed.is_some() && self.dismissed != door {
            self.dismissed = None;
        }
        let shown = self.shown().map(PanelId::name);
        match door.as_deref().and_then(PanelId::from_name) {
            Some(id) if free && shown.is_none() && self.dismissed != door => {
                if self.open(id, skin, player) {
                    self.door_seen = door;
                }
            }
            None if self.door_seen.is_some() => {
                if shown == self.door_seen.as_deref() {
                    self.drop_open();
                }
                self.door_seen = None;
            }
            _ => {}
        }
    }

    /// One input for the window up; true when it took it.
    pub fn input(
        &mut self,
        ev: PEv,
        player: &Player,
        art: &crate::screenart::ScreenArt,
        skin: Skin,
        store: &Store,
    ) -> bool {
        if let PEv::Key { code, .. } | PEv::KeyUp(code) = ev {
            if code.starts_with("Shift") {
                self.shift = matches!(ev, PEv::Key { .. });
            }
            if code.starts_with("Control") {
                self.ctrl = matches!(ev, PEv::Key { .. });
            }
        }
        if self.open.is_none() {
            return false;
        }
        if !self.boxes.done() {
            let a = match ev {
                PEv::Key { code, ch, .. } => self.boxes.key_down(code, ch),
                PEv::Down { v: Some((x, y)), .. } => self.boxes.click(x, y),
                _ => None,
            };
            if let Some(a) = a {
                self.boxes.advance(Vec::new());
                let at = self.asks.iter().position(|(id, _)| *id == a.id);
                let text = match a.answer {
                    BoxAnswer::Input(t) => Some(t),
                    BoxAnswer::Yes => Some(String::new()),
                    _ => None,
                };
                if let (Some(at), Some(text)) = (at, text) {
                    let (_, tag) = self.asks.remove(at);
                    let out = {
                        let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
                        let mut p = self.open.take().expect("a window is up");
                        let out = p.answered(tag, text, &c);
                        self.open = Some(p);
                        out
                    };
                    self.carry(out, player, skin);
                }
            }
            return true;
        }
        let out = if self.shown() == Some(PanelId::Chat) {
            let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
            social::chat_input(&mut self.layers.chat, ev, &c)
        } else {
            let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
            let mut p = self.open.take().expect("a window is up");
            let out = p.input(ev, &c);
            self.cues.post_all(p.sounds());
            self.open = Some(p);
            out
        };
        self.carry(out, player, skin);
        true
    }

    /// The pad's quick act on the window up; false when the window has none there (the press is a plain click).
    pub fn quick_act(
        &mut self,
        (x, y): (f64, f64),
        player: &Player,
        art: &crate::screenart::ScreenArt,
        skin: Skin,
        store: &Store,
    ) -> bool {
        let Some(mut p) = self.open.take() else { return false };
        let out = {
            let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
            p.quick_act(x, y, &c)
        };
        self.open = Some(p);
        out.map(|o| self.carry(o, player, skin)).is_some()
    }

    /// The pad's tab turn on the window up; false when it has no tab strip.
    pub fn cycle_tab(
        &mut self,
        dir: i32,
        player: &Player,
        art: &crate::screenart::ScreenArt,
        skin: Skin,
        store: &Store,
    ) -> bool {
        let Some(mut p) = self.open.take() else { return false };
        let out = {
            let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
            p.cycle_tab(dir, &c)
        };
        self.open = Some(p);
        out.map(|o| self.carry(o, player, skin)).is_some()
    }

    /// A window's answer carried out.
    fn carry(&mut self, out: Out, player: &Player, skin: Skin) {
        match out {
            Out::None => {}
            Out::Close => self.close(),
            Out::Send(i) => self.intents.push(i),
            Out::SendClose(i) => {
                self.intents.push(i);
                self.close();
            }
            // A window under the top is gone back to (its page's back link); another is pushed over the top.
            Out::Open(id) if self.under.iter().any(|p| p.id() == id) => {
                while self.shown() != Some(id) {
                    self.drop_open();
                }
            }
            Out::Open(id) => {
                let door = self.door_seen.take();
                if !self.open(id, skin, player) {
                    self.close();
                }
                self.door_seen = door;
            }
            Out::Classic(s) => {
                self.drop_all();
                self.classic = Some(s);
            }
            Out::Field { tag, label, value } => self.ask(tag, label, value),
            Out::Pref(key, value) => self.prefs.push((key, value)),
            Out::Prefs(list) => self.prefs.extend(list),
            Out::Bindings(b) => {
                self.bindings = (*b).clone();
                self.bindings_out = Some(*b);
            }
            Out::Confirm { tag, rows } => {
                self.next_box += 1;
                let rows = rows.into_iter().map(BoxRow::centred).collect();
                self.boxes.push_behind(ServiceBox { id: self.next_box, rows, kind: BoxKind::YesNo, own_escape: false });
                self.asks.push((self.next_box, tag));
            }
        }
    }

    fn ask(&mut self, tag: &'static str, label: String, value: String) {
        self.next_box += 1;
        // The field's own row carries the label (DFU's input box: prompt and text on one line).
        let kind = BoxKind::Field { label, numeric: false, max: 200, value };
        self.boxes.push_behind(ServiceBox { id: self.next_box, rows: Vec::new(), kind, own_escape: false });
        self.asks.push((self.next_box, tag));
    }

    /// Once a frame: the windows' clocks.
    pub fn frame(
        &mut self,
        dt: f64,
        player: &Player,
        art: Option<&crate::screenart::ScreenArt>,
        skin: Skin,
        store: &Store,
    ) {
        self.clock += dt;
        let Some(art) = art else { return };
        if self.open.is_some() {
            let out = {
                let c = ctx!(self, player, &art.fonts, &art.boxes, skin, &art.icons, art.doll, store);
                let mut p = self.open.take().expect("a window is up");
                let out = p.frame(dt, &c);
                self.cues.post_all(p.sounds());
                self.open = Some(p);
                out
            };
            self.carry(out, player, skin);
        }
    }

    /// A press over the world on the HUD's own buttons (the Spire's touch row, its decrees); true when one took it.
    pub fn hud_click(&mut self, x: f64, y: f64) -> bool {
        // pkg-screens: the card table's strip
        if let Some(i) = self.card.press(x, y, self.feed.card_hud.as_ref()) {
            self.intents.extend(i);
            return true;
        }
        // pkg-panels-open: enhancedHotbar.js pvpBtn click -> openHotbarSecondSet (pvpSpellMenu.js openMenu)
        // shortcut: the bar's slots stand empty, so a slot press does nothing; the HUD editor's moves of the bar are
        // not applied to its hits. Upgrade when the feed carries the hotbar's slots.
        use dfo_ui_enhanced::play::hotbar::HotbarRequest; // pkg-panels-open
                                                          // pkg-panels-open: decorTool.js createDecorButton onPress -> beginBrowse
        if let Some((bx, by, bw, bh)) = self.decor_rect.filter(|_| self.decor_button) {
            if x >= bx && x < bx + bw && y >= by && y < by + bh {
                self.intents.push(ask_named("decor", "Open", vec![])); // pkg-panels-open
                return true; // pkg-panels-open
            }
        }
        if let Some(HotbarRequest::SecondSet) = self.hotbar_sheet.as_ref().and_then(|s| s.hit_at(x, y)) {
            self.intents.push(ask_named("hotbar", "PvpSet", vec![])); // pkg-panels-open
            return true; // pkg-panels-open
        }
        if self.feed.town_panel.is_some() {
            if let Some(p) = self.layers.town.press(x, y, false) {
                self.layers.town_presses.push(p);
                return true;
            }
        }
        // The spire's buttons are kept from its last draw, so they answer only while the world still shows it.
        if self.feed.spire.is_none() {
            return false;
        }
        let Some(r) = self.layers.spire_hit(x, y) else { return false };
        self.intents.push(req_named("spire", &r));
        true
    }

    /// A key while no window is up, for the HUD editor (Alt+U); true when it took it.
    pub fn hud_key(&mut self, code: &str, down: bool, repeat: bool) -> bool {
        if self.open.is_some() {
            return false;
        }
        let took = self.arrange.key(code, down, repeat, self.ctrl || self.shift);
        if took {
            self.prefs.extend(self.arrange.stored());
        }
        took
    }

    /// A pointer event over the world while no window is up: the HUD editor's while it is up, else the HUD's own
    /// buttons ([`Panels::hud_click`]). True when one took it.
    pub fn hud_pointer(&mut self, ev: PEv, art: Option<&crate::screenart::ScreenArt>) -> bool {
        if let Some(art) = art.filter(|_| self.arrange.prefs.arranging()) {
            let took = self.arrange.pointer(ev, &art.fonts[3], self.size);
            if took && !matches!(ev, PEv::Move { .. }) {
                self.prefs.extend(self.arrange.stored());
            }
            return took;
        }
        match ev {
            PEv::Down { x, y, right: false, .. } => self.hud_click(x, y),
            _ => false,
        }
    }

    /// The native point of window pixels `(x, y)` at the last draw's size.
    pub fn native(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        point_to_native(native_metrics(self.size.0, self.size.1), x, y)
    }

    /// Draw over `target` (`w` x `h`): the HUD's layers when `hud` (no window covers the HUD), then the window up and
    /// its boxes.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &dfo_render::Gpu,
        target: &dfo_render::wgpu::TextureView,
        (w, h): (u32, u32),
        player: &Player,
        art: &mut crate::screenart::ScreenArt,
        skin: Skin,
        hud: bool,
        store: &Store,
    ) {
        self.size = (w as f64, h as f64);
        let mut q = Quads::new();
        art.load_icons(gpu, crate::itemart::keys(player));
        if self.open.is_some() {
            // Composed once per look (the pack's figure).
            art.update_doll(gpu, player);
        }
        if self.enh.is_none() {
            let (items, spells) = enh::sample_art(art, gpu);
            let ui = &mut art.ui;
            self.enh =
                Some(enh::EnhArt::load(&art.fonts, &mut |i| ui.upload(gpu, i.width, i.height, &i.rgba), items, spells));
        }
        let dressed = self.grimoire && self.open.as_ref().is_some_and(|p| p.id() == PanelId::Enhanced);
        if dressed && self.grim_desk.is_none() {
            let desk = grimoire::pieces().map_err(|e| eprintln!("dfo-app: no grimoire dress ({e})")).ok();
            let desk = desk.and_then(|mut p| p.remove("desk"));
            self.grim_desk =
                Some(desk.map(|d| (art.ui.upload(gpu, d.width, d.height, &d.rgba), d.width as f64, d.height as f64)));
        }
        if let Some((tex, dw, dh)) = self.grim_desk.flatten().filter(|_| dressed) {
            // The desk covers the window, cut to its shape.
            let k = (self.size.0 / dw).max(self.size.1 / dh);
            let (cw, ch) = (dw * k, dh * k);
            let (x, y) = ((self.size.0 - cw) / 2.0, (self.size.1 - ch) / 2.0);
            q.push(dfo_ui::Quad { tex: Some(tex), x, y, w: cw, h: ch, uv: dfo_ui::FULL_UV, color: dfo_ui::WHITE });
        }
        let crate::screenart::ScreenArt { ui, fonts, boxes, icons, doll, .. } = art;
        let font = &fonts[3];
        let mut up = |img: &UiImage| ui.upload(gpu, img.width, img.height, &img.rgba);
        let mut open = self.open.take();
        {
            let c = ctx!(self, player, fonts, boxes, skin, icons, *doll, store);
            // The open chat is the layers' own panel: the HUD stays under it, as the JS chat leaves the world up.
            if hud && open.as_ref().is_none_or(|p| p.id() == PanelId::Chat) {
                if let Some(e) = c.enh.filter(|_| skin.is_enhanced()) {
                    self.arrange.sync(store, skin == Skin::EnhancedPlus, self.grimoire);
                    self.arrange.seen.clear();
                    let bar =
                        hotbar_shape(store.get("pref:quickbarStyle", "hotbar"), store.get("pref:hotbarShape", "row"));
                    let scale = enh::hud_scale_of(store);
                    let hud_from = q.len();
                    // pkg-panels-open: the drawn hotbar's sheet kept for its presses (hud_click)
                    let pvp = self.hotbar_pvp.clone(); // pkg-panels-open
                    self.hotbar_sheet = // pkg-panels-open
                        e.draw_hud(&mut q, c.dress, self.size, &self.vitals, self.heading, bar, &mut self.arrange, scale, pvp);
                    // hosts3-gaps4: the saddle panel in the saddle, Enhanced Plus only (the host's gate)
                    if let Some(d) = self.feed.saddle.as_ref() {
                        let hud = hud_from..q.len();
                        e.draw_saddle(&mut q, c.dress, self.size, d, hud);
                    }
                    // The quest card steps aside while the junction map shows (`.qtrack` hidden under it).
                    if let Some(t) = player.tracker.as_ref().filter(|_| self.feed.junction.is_none()) {
                        let from = q.len();
                        e.draw_tracker(&mut q, c.dress, self.size, t);
                        let n = q.len() - from;
                        self.arrange.apply(&mut q[from..], std::slice::from_ref(&(0..n)), &[("tracker", 0..1)]);
                    }
                }
                // pkg-panels-open: decorTool.js createDecorButton ("Decorate", lower right; CLIENT-DECIDES its place)
                self.decor_rect = None; // pkg-panels-open
                if self.decor_button {
                    let (bw, bh) = (96.0, 26.0);
                    let (bx, by) = (self.size.0 - bw - 16.0, self.size.1 - bh - 120.0);
                    let tint = [0.06, 0.06, 0.08, 0.85];
                    q.push(dfo_ui::Quad { tex: None, x: bx, y: by, w: bw, h: bh, uv: dfo_ui::FULL_UV, color: tint });
                    dfo_ui::text::draw_text(
                        &mut q,
                        font,
                        "Decorate",
                        bx + 12.0,
                        by + 8.0,
                        1.0,
                        [0.91, 0.85, 0.69, 1.0],
                    );
                    self.decor_rect = Some((bx, by, bw, bh)); // pkg-panels-open
                }
                // notrows: the event board at the left edge in every skin, its rows cut to its room.
                // shortcut: the room is the screen's (no chat or bar boxes measured); upgrade when the layers answer
                // their rects.
                if let Some(b) = self.feed.events.as_ref() {
                    use dfo_ui_hud::event_board as eb;
                    let (vw, vh) = self.size;
                    let span = (eb::EVENT_LEFT, eb::EVENT_LEFT + eb::plate_width(vw));
                    let (top, room) = eb::event_board_place(vh, span, &[], &[], !skin.is_enhanced());
                    if let Some(v) = b.fitted(vh, &|v| eb::plate_height(font, v, vw) <= room) {
                        let from = q.len();
                        eb::draw(&mut q, font, &v, vw, top);
                        if skin.is_enhanced() {
                            let n = q.len() - from;
                            self.arrange.apply(&mut q[from..], std::slice::from_ref(&(0..n)), &[("events", 0..1)]);
                        }
                    }
                }
                self.layers.draw(&mut q, &c, &mut up);
                self.card.draw(&mut q, &c); // pkg-screens
                                            // shortcut: the chat's and the party's quads move with their pieces, their hit boxes stay where
                                            // their sheets put them; upgrade when those panels take an offset.
                for (id, run) in [("chat", self.layers.chat_run.clone()), ("party", self.layers.party_run.clone())] {
                    if skin.is_enhanced() && !run.is_empty() {
                        self.arrange.apply(&mut q[run.clone()], std::slice::from_ref(&(0..run.len())), &[(id, 0..1)]);
                    }
                }
                if skin.is_enhanced() && open.is_none() {
                    self.arrange.ghosts(self.size);
                    self.arrange.draw(&mut q, c.font, self.size);
                }
            }
            let mut under = std::mem::take(&mut self.under);
            for p in under.iter_mut() {
                p.draw(&mut q, &c, &mut up);
            }
            self.under = under;
            if let Some(p) = open.as_mut() {
                let from = q.len();
                p.draw(&mut q, &c, &mut up);
                // shortcut: the unfold only; the fold's afterimage of a closed window is not drawn. Upgrade when a
                // closed window keeps drawing for MOTION_OUT_MS.
                if let Some(m) = unfold_at((self.clock - self.top_since) * 1000.0, false) {
                    unfold(&mut q, from, m);
                }
            }
            // pkg-screens: the enhanced death screen over everything but the cursor (the mounted death's data)
            if let (Some(e), Some(d)) = (c.enh.filter(|_| skin.is_enhanced()), self.death.as_ref()) {
                e.draw_death(&mut q, c.dress, self.size, d);
            }
            if let (Some(e), Some(at)) = (c.enh, self.pad_cursor) {
                e.draw_cursor(&mut q, c.dress, at, false);
            }
        }
        self.open = open;
        if self.open.is_some() {
            self.boxes.draw(&mut q, native_metrics(self.size.0, self.size.1), font, Some(boxes));
        }
        if !q.is_empty() {
            ui.draw(gpu, target, w, h, &q, None);
        }
    }
}

/// The window drawn from `from` on, cut to its unfold's band and brightened (src/ui/windowMotion.js `wm-unfold`).
fn unfold(q: &mut Quads, from: usize, m: dfo_ui_frame::motion::MotionFrame) {
    let drawn = q.split_off(from);
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for d in &drawn {
        (x0, y0, x1, y1) = (x0.min(d.x), y0.min(d.y), x1.max(d.x + d.w), y1.max(d.y + d.h));
    }
    let clip = m.clip([x0, y0, x1 - x0, y1 - y0]);
    q.extend(drawn.into_iter().filter_map(|d| dfo_ui::clip_quad(d, clip)).map(|mut d| {
        for c in &mut d.color[..3] {
            *c *= m.brightness;
        }
        d.color[3] *= m.opacity;
        d
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quick_slots_style_picks_the_hotbar() {
        use dfo_ui_enhanced::play::hotbar::Shape;
        assert_eq!(hotbar_shape("hotbar", "row"), Some(Shape::Row));
        assert_eq!(hotbar_shape("hotbar", "diamond"), Some(Shape::Gems));
        assert_eq!(hotbar_shape("diamond", "diamond"), Some(Shape::Diamond));
        assert_eq!(hotbar_shape("off", "row"), None);
    }

    #[test]
    fn a_request_is_its_verb_and_fields() {
        #[derive(Debug)]
        #[allow(dead_code)]
        enum R {
            Close,
            Take(String),
            Sell(String, Option<u32>),
            Buy { row: usize, units: u32 },
            Send { tab: String, text: String },
        }
        let a = |r: R| match req(PanelId::Market, &r) {
            Intent::Ui(a) => (a.verb, a.args),
            _ => unreachable!(),
        };
        assert_eq!(a(R::Close), ("Close".into(), vec![]));
        assert_eq!(a(R::Take("w-1".into())), ("Take".into(), vec!["w-1".to_string()]));
        assert_eq!(a(R::Sell("fish".into(), Some(3))).1, ["fish", "Some(3)"]);
        assert_eq!(a(R::Buy { row: 2, units: 5 }), ("Buy".into(), vec!["row=2".to_string(), "units=5".to_string()]));
        let said = a(R::Send { tab: "say".into(), text: "hi, \"you\"".into() });
        assert_eq!(said.1, ["tab=say", "text=hi, \"you\""]);
    }

    #[test]
    fn every_window_has_its_own_name() {
        for (n, id) in PanelId::NAMES {
            assert_eq!(PanelId::from_name(n), Some(*id));
            assert_eq!(id.name(), *n);
            assert!(Screen::from_name(n).is_none(), "{n} is a classic screen's name too");
        }
    }

    #[test]
    fn the_keys_open_the_windows_the_js_opens() {
        let mut store = Store::open(None);
        let o = |a: &str, skin, store: &Store, veil, inside| Panels::opener(&[a], skin, store, veil, inside);
        assert_eq!(o("ActivateCursor", Skin::Classic, &store, false, false), Some(PanelId::Chat));
        assert_eq!(o("SocialInteract", Skin::Classic, &store, false, false), Some(PanelId::PeerMenu));
        assert_eq!(o("Rest", Skin::Classic, &store, false, false), Some(PanelId::Rest));
        assert_eq!(o("Professions", Skin::Classic, &store, false, false), Some(PanelId::Professions));
        // The held map is worn only under the Enhanced skins, while its switch is on.
        assert_eq!(o("TravelMap", Skin::Classic, &store, false, false), None);
        assert_eq!(o("TravelMap", Skin::Enhanced, &store, false, false), Some(PanelId::HeldMap));
        assert_eq!(o("AutoMap", Skin::EnhancedPlus, &store, false, true), Some(PanelId::HeldDungeon));
        assert_eq!(o("AutoMap", Skin::Enhanced, &store, false, false), Some(PanelId::HeldTown));
        store.set("UI/HeldMap", "False".into());
        assert_eq!(o("TravelMap", Skin::Enhanced, &store, false, false), None);
        // Past the Veil the map keys open the ether chart, whatever the skin.
        assert_eq!(o("AutoMap", Skin::Classic, &store, true, false), Some(PanelId::EtherChart));
    }

    #[test]
    fn windows_stack_and_the_top_closes_first() {
        struct Bare(PanelId);
        impl Panel for Bare {
            fn id(&self) -> PanelId {
                self.0
            }
            fn input(&mut self, _: PEv, _: &PCtx) -> Out {
                Out::Close
            }
            fn draw(&mut self, _: &mut Quads, _: &PCtx, _: &mut dyn FnMut(&UiImage) -> TexId) {}
        }
        struct Any;
        impl SkinHook for Any {
            fn panel(&mut self, _: Skin, id: PanelId) -> Option<Box<dyn Panel>> {
                Some(Box::new(Bare(id)))
            }
        }
        let mut p = Panels { hook: Some(Box::new(Any)), ..Panels::default() };
        let player = Player::default();
        assert!(p.open(PanelId::Notice, Skin::Classic, &player));
        p.clear_actions = false;
        p.clock = 2.0;
        // A window a window opens goes over it; the push takes the top and unfolds from now.
        p.carry(Out::Open(PanelId::Market), &player, Skin::Classic);
        assert_eq!((p.shown(), p.under.len(), p.clear_actions, p.top_since), (Some(PanelId::Market), 1, true, 2.0));
        p.carry(Out::Open(PanelId::Seat), &player, Skin::Classic);
        // A back link to a window under it pops back to that window.
        p.carry(Out::Open(PanelId::Notice), &player, Skin::Classic);
        assert_eq!((p.shown(), p.under.len()), (Some(PanelId::Notice), 0));
        // Escape (the window's Close) closes the top only; the window under it is up again.
        p.carry(Out::Open(PanelId::Market), &player, Skin::Classic);
        p.carry(Out::Close, &player, Skin::Classic);
        assert_eq!((p.shown(), p.stack.top_window()), (Some(PanelId::Notice), Some(PanelId::Notice)));
        p.carry(Out::Close, &player, Skin::Classic);
        assert!(!p.is_open() && p.stack.window_count() == 0);
    }

    #[test]
    fn a_door_opens_its_window_until_the_player_closes_it() {
        let feed = Feed { social: Some(Box::new(samples::social_a::Hub)), ..Feed::default() };
        let mut p = Panels::new(feed);
        let mut player = Player { door: Some("social".into()), ..Player::default() };
        // A classic screen up: the door waits.
        p.watch(&player, Skin::Classic, false);
        assert_eq!(p.shown(), None);
        p.watch(&player, Skin::Classic, true);
        assert_eq!(p.shown(), Some(PanelId::Social));
        // Closed by the player: the world is told, and the same door does not open it again.
        p.close();
        assert!(matches!(p.intents.as_slice(), [Intent::Ui(a)] if a.screen == "social" && a.verb == "Close"));
        p.watch(&player, Skin::Classic, true);
        assert_eq!(p.shown(), None);
        // The world ends the door, then opens it again: the window opens again.
        player.door = None;
        p.watch(&player, Skin::Classic, true);
        player.door = Some("social".into());
        p.watch(&player, Skin::Classic, true);
        assert_eq!(p.shown(), Some(PanelId::Social));
        // A window with no state does not open.
        player.door = Some("market".into());
        let mut q = Panels::default();
        q.watch(&player, Skin::Classic, true);
        assert_eq!(q.shown(), None);
    }
}
