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

pub mod cards;
pub mod controls_pop;
pub mod desk;
pub mod enh;
pub mod feed;
pub mod grimoire;
pub mod heldmap;
pub mod hud;
pub mod pads;
pub mod panes;
pub mod samples;
pub mod social;
pub mod systems;
pub mod uicards;
pub mod worldui;

use dfo_intent::{Intent, Player, UiAsk};
use dfo_ui::image::UiImage;
use dfo_ui::msgbox::BoxRow;
use dfo_ui::native::{native_metrics, point_to_native};
use dfo_ui::servicebox::{BoxAnswer, BoxKind, ServiceBox, ServiceBoxes};
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};

pub use feed::Feed;

use crate::screens::Screen;
use crate::store::Store;

pub use dfo_ui_enhanced::skin::Skin;

/// The skin in force (systems/uiSkin.js `uiSkin`): the command line's `--skin` for this run, else the stored choice
/// (store key `UI/Skin`, dfo-ui-enhanced's tokens), else the JS's default, Enhanced Plus. Read each frame, so a new
/// choice in the settings switches the windows at once.
pub fn skin_of(store: &Store, cli: Option<&str>) -> Skin {
    dfo_ui_enhanced::skin::resolve_skin(cli, Some(store.get("UI/Skin", "")))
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
}

/// What a window reads while it answers or draws.
pub struct PCtx<'a> {
    pub feed: &'a Feed,
    pub player: &'a Player,
    pub font: &'a Font,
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
        PCtx {
            feed,
            player,
            font: &FONT,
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
}

/// One DFO window up.
pub trait Panel {
    fn id(&self) -> PanelId;
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out;
    fn frame(&mut self, _dt: f64, _c: &PCtx) -> Out {
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId);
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
    ($s:ident, $player:expr, $font:expr, $boxes:expr, $skin:expr, $icons:expr, $doll:expr, $store:expr) => {
        PCtx {
            feed: &$s.feed,
            player: $player,
            font: $font,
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
        }
    };
}

/// The DFO windows: the one up, the feed they read, the HUD's layers and the pads.
pub struct Panels {
    open: Option<Box<dyn Panel>>,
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
    enh: Option<enh::EnhArt>,
    /// The stored Plus colour (`UI/PlusTheme`), the world's vitals and the heading (0..1), set by the host each frame.
    pub theme: String,
    pub vitals: dfo_intent::Hud,
    pub heading: f64,
    /// The choices a window stored ([`Out::Pref`]), for the host's store.
    pub prefs: Vec<(&'static str, String)>,
    /// The pad's cursor, window pixels, while the pad shows it.
    pub pad_cursor: Option<(f64, f64)>,
    /// The Grimoire dress is worn (set by the host each frame), and its desk once cut (None: not yet; Some(None):
    /// the pack would not load).
    pub grimoire: bool,
    grim_desk: Option<Option<(TexId, f64, f64)>>,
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
            theme: String::new(),
            vitals: dfo_intent::Hud::default(),
            heading: 0.0,
            prefs: Vec::new(),
            pad_cursor: None,
            grimoire: false,
            grim_desk: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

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
        self.drop_open();
        self.open = Some(p);
    }

    /// Take the window up away with no word to the world (its world screen ended).
    pub fn drop_quiet(&mut self) {
        self.drop_open();
    }

    /// Open `id` over nothing else; false when the feed has no state for it. The skin hook's own window wins.
    pub fn open(&mut self, id: PanelId, skin: Skin, player: &Player) -> bool {
        let made = self.hook.as_mut().and_then(|h| h.panel(skin, id)).or_else(|| self.make(id, player));
        let Some(p) = made else { return false };
        if id == PanelId::Chat {
            self.layers.chat.open = true;
        }
        self.open = Some(p);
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

    /// The window up goes, with its boxes and the chat's open flag, so nothing of it answers the next one.
    fn drop_open(&mut self) -> Option<PanelId> {
        let id = self.open.take().map(|p| p.id());
        if id == Some(PanelId::Chat) {
            self.layers.chat.open = false;
        }
        self.boxes = ServiceBoxes::default();
        self.asks.clear();
        id
    }

    /// The window a key opens while nothing is up: the chat on ActivateCursor, the social panel on SocialInteract
    /// (F with no player in sight), the professions on their key, the held map on the map keys while it is worn (and
    /// the ether chart on them at sea past the Veil).
    pub fn opener(actions: &[&str], skin: Skin, store: &Store, past_veil: bool, inside: bool) -> Option<PanelId> {
        let has = |a: &str| actions.contains(&a);
        // mapSkin.js heldMapChosen: the Enhanced skin and the Features row's `heldMap` switch, on by default.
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
        [("ActivateCursor", PanelId::Chat), ("SocialInteract", PanelId::Social), ("Professions", PanelId::Professions)]
            .into_iter()
            .find(|(a, _)| has(a))
            .map(|(_, p)| p)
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
                        let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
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
            let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
            social::chat_input(&mut self.layers.chat, ev, &c)
        } else {
            let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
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
            let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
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
            let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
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
            Out::Open(id) => {
                let door = self.door_seen.take();
                self.drop_open();
                if !self.open(id, skin, player) {
                    self.close();
                }
                self.door_seen = door;
            }
            Out::Classic(s) => {
                self.drop_open();
                self.classic = Some(s);
            }
            Out::Field { tag, label, value } => self.ask(tag, label, value),
            Out::Pref(key, value) => self.prefs.push((key, value)),
            Out::Prefs(list) => self.prefs.extend(list),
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
        let kind = BoxKind::Field { label: label.clone(), numeric: false, max: 200, value };
        let rows = vec![BoxRow::centred(label)];
        self.boxes.push_behind(ServiceBox { id: self.next_box, rows, kind, own_escape: false });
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
                let c = ctx!(self, player, art.font(), &art.boxes, skin, &art.icons, art.doll, store);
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
        // The spire's buttons are kept from its last draw, so they answer only while the world still shows it.
        if self.feed.spire.is_none() {
            return false;
        }
        let Some(r) = self.layers.spire_hit(x, y) else { return false };
        self.intents.push(req_named("spire", &r));
        true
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
            let c = ctx!(self, player, font, boxes, skin, icons, *doll, store);
            // The open chat is the layers' own panel: the HUD stays under it, as the JS chat leaves the world up.
            if hud && open.as_ref().is_none_or(|p| p.id() == PanelId::Chat) {
                if let Some(e) = c.enh.filter(|_| skin.is_enhanced()) {
                    e.draw_hud(&mut q, c.dress, self.size, &self.vitals, self.heading);
                    // The quest card steps aside while the junction map shows (`.qtrack` hidden under it).
                    if let Some(t) = player.tracker.as_ref().filter(|_| self.feed.junction.is_none()) {
                        e.draw_tracker(&mut q, c.dress, self.size, t);
                    }
                }
                self.layers.draw(&mut q, &c, &mut up);
            }
            if let Some(p) = open.as_mut() {
                p.draw(&mut q, &c, &mut up);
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(o("SocialInteract", Skin::Classic, &store, false, false), Some(PanelId::Social));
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
