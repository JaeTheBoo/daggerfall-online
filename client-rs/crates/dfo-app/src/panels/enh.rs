//! dfo-ui-enhanced's own screens, mounted as the JS swaps them: under Enhanced and Enhanced Plus the pause menu, the
//! pack, the character sheet, the spellbook, the talk, the trade and the shopkeeper's panel are that crate's sheets
//! (each classic screen's twin, [`twin_of`]); the rest window, the account and the character maker open through the
//! skin hook ([`EnhHook`]); the HUD's bars and compass are the enhanced HUD. The classic skin keeps every classic
//! screen. `--screen enh:<name>` opens any of the 104 sample screens.
//!
//! Each frame a screen's sheet is built from the world's [`Player`] (or the sample state), drawn, and kept for the
//! next press's hit test. Presses the window answers itself (a tab, a pick, a scroll, the menu's own pages) stay here;
//! the rest go to the world as intents, mostly the classic screens' own (Equip, ReadySpell, TalkPick ...), else an
//! [`Intent::Ui`] with the crate's request. Nothing here decides an outcome or a price.

use dfo_ui_enhanced::talk::book as reader;
use dfo_ui_enhanced::talk::picker;
use dfo_ui_enhanced::talk::{port, ports};

/// The list picker's name in its asks: a pick names the row's text.
pub const LIST_PICKER: &str = "listpicker";
use std::collections::HashMap;

use dfo_intent::{Intent, Item, Player, ShopAsk, ShopKind, TradeAsk, TradeKind, UiAsk};
use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::settings::SettingsState;
use dfo_ui::settingsmap::CATEGORIES;
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::goods::char_sheet::{self, SheetModel, SheetRequest, SheetView, SkillGroup, SkillRow};
use dfo_ui_enhanced::goods::common::ItemLine;
use dfo_ui_enhanced::goods::inventory::{
    self, CardAct, InventoryData, InventoryRequest, ItemAct, ItemCard, RemoteKind, RemoteSide, Side, WornPanel,
    SLOT_MAP, WORN_FAMILIES,
};
use dfo_ui_enhanced::goods::merchant_panel::{self, MerchantButton, MerchantData, MerchantRequest};
use dfo_ui_enhanced::goods::spellbook::{self, BookData, BookRequest, EffectRow, SpellRow};
use dfo_ui_enhanced::goods::store_filter::{
    filter_store, store_menus, FilterRow, StoreFilter, MATERIAL_ORDER, RARITY_ORDER, STORE_FILTERS,
};
use dfo_ui_enhanced::goods::trade::{self, TradeData, TradeRequest, TradeRow};
use dfo_ui_enhanced::kit::{frame_rgba, Kit, KitArt, FRAME_N};
use dfo_ui_enhanced::menu::enhanced_menu::{
    self, Block, Confirm, Detail, JournalData, JournalRow, Kind as RowKind, MenuData, MenuKey, MenuRequest, Mode,
    PauseTab, RowValue, Section, SettingRow, SettingsData, SettingsSection, OPT_FILTERS,
};
use dfo_ui_enhanced::play::hotbar::{hotbar_size, sheet as hotbar_sheet, HotbarData, Shape, Slot};
use dfo_ui_enhanced::play::hud::{self as ehud, HudData, Vital};
use dfo_ui_enhanced::sheet::{Fonts, Pointer, Sheet, View};
use dfo_ui_enhanced::skin::{Dress, Skin};
use dfo_ui_enhanced::talk::cursor::{self, Gauntlet};
use dfo_ui_enhanced::talk::level_up;
use dfo_ui_enhanced::talk::talk_panel::{self, TalkLine, TalkRequest, TalkState, TalkUi};
use dfo_ui_enhanced::webfont::WebFaces;

use super::samples::enh::{self as samples, ShotArt};
use super::{hudedit, req, Out, PCtx, PEv, Panel, PanelId, SkinHook};
use crate::screens::Screen;
use crate::store::{format_value, law, step_value, LawItem, Store};
use dfo_ui_desk::bank::PurchaseRequest;
use dfo_ui_enhanced::menu::overhauls::{
    preset_writes, sound_panel, texture_panel, End, RowEnds, TextureState, SOUND_ROWS,
};
use dfo_ui_panes::classic::bank::Txn as BankTxn;

/// What the enhanced screens draw with, loaded once from the classic screens' art.
pub struct EnhArt {
    /// The FNT faces (plain Enhanced) and the same with the Plus skin's own faces (`plus_fonts`).
    fonts: Fonts,
    plus_fonts: Fonts,
    frame: TexId,
    pub shots: ShotArt,
    gauntlet: Option<Gauntlet>,
}

impl EnhArt {
    /// FONT0000 for titles and FONT0003 for the body (the crate's faces), the kit's frame, the samples' item and
    /// spell pictures, the Plus gauntlet.
    pub fn load(
        fonts: &[Font],
        up: &mut dyn FnMut(&UiImage) -> TexId,
        items: Vec<(TexId, dfo_ui::itemicon::Cut)>,
        spells: Vec<Option<TexId>>,
    ) -> EnhArt {
        let face = |i: usize, s: f64| (Font { fnt: fonts[i].fnt.clone(), tex: fonts[i].tex }, s);
        let n = FRAME_N as u32;
        let pixel = |rgba: [u8; 4]| UiImage { width: 1, height: 1, rgba: rgba.to_vec() };
        let png = |s: &str| super::decode_png_bytes(&base64(s.split_once(',')?.1)?).ok();
        let gauntlet = match (png(cursor::GAUNTLET_POINT), png(cursor::GAUNTLET_PRESS)) {
            (Some(p), Some(q)) => Some(Gauntlet { point: up(&p), press: up(&q) }),
            _ => None,
        };
        EnhArt {
            fonts: Fonts { title: face(0, 2.0), body: face(3, 2.0), small: face(3, 1.0), web: None },
            plus_fonts: Fonts {
                title: face(0, 2.0),
                body: face(3, 2.0),
                small: face(3, 1.0),
                web: Some(WebFaces::load(&mut *up)),
            },
            frame: up(&UiImage { width: n, height: n, rgba: frame_rgba() }),
            shots: ShotArt { world: up(&pixel([0; 4])), swatch: up(&pixel([200, 160, 90, 255])), items, spells },
            gauntlet,
        }
    }

    /// The faces `dress` draws with: Plus's own under Enhanced Plus, the FNT ones under plain Enhanced.
    pub fn fonts(&self, dress: Dress) -> &Fonts {
        if dress.skin == Skin::EnhancedPlus {
            &self.plus_fonts
        } else {
            &self.fonts
        }
    }

    fn kit(&self, dress: Dress) -> Kit {
        Kit::new(dress, Some(KitArt { frame: self.frame }))
    }

    /// Draw a sheet built by another window crate in the skin's kit and faces.
    pub fn paint<R: Clone>(&self, q: &mut Quads, dress: Dress, s: &Sheet<R>) {
        s.draw(&self.kit(dress), self.fonts(dress), q);
    }

    /// The pad's cursor: the Plus gauntlet (any skin: the pad has no other pointer to show).
    pub fn draw_cursor(&self, q: &mut Quads, dress: Dress, (x, y): (f64, f64), pressed: bool) {
        if let Some(g) = self.gauntlet {
            let mut s: Sheet<()> = Sheet::new();
            cursor::draw(&mut s, g, x, y, pressed);
            s.draw(&self.kit(dress), self.fonts(dress), q);
        }
    }

    /// The enhanced HUD's bars, compass and readouts from the world's vitals and the heading (0..1), and the hotbar
    /// in `shape` where the quick slots style puts one up (each its own HUD piece).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_hud(
        &self,
        q: &mut Quads,
        dress: Dress,
        (w, h): (f64, f64),
        vitals: &dfo_intent::Hud,
        heading: f64,
        hotbar: Option<Shape>,
        arrange: &mut super::hudedit::HudArrange,
        scale: f64,
    ) {
        let v = View::new(w, h, dress, self.fonts(dress));
        let vital = |(now, max): (f32, f32)| Vital { now: now as f64, max: max as f64, ghost: None };
        let d = HudData {
            scale,
            heading,
            vitals: [vital(vitals.magicka), vital(vitals.health), vital(vitals.fatigue)],
            cross: true,
            // the hotbar up puts the diamond away (`.hud-quick.hotbarmode`); the diamond hotbar keeps its place
            gem_dock: hotbar == Some(Shape::Diamond),
            ..HudData::default()
        };
        let (sheet, pieces) = ehud::sheet_pieces(&v, &d);
        let from = q.len();
        let spans = sheet.draw_spans(&self.kit(dress), self.fonts(dress), q);
        let spans: Vec<_> = spans.into_iter().map(|r| r.start - from..r.end - from).collect();
        arrange.apply(&mut q[from..], &spans, &pieces);
        let Some(shape) = hotbar else { return };
        let (foot, diamond) = ehud::docks(&v, &d);
        // shortcut: the sockets stand empty (their keys only); upgrade when the feed carries the hotbar's slots.
        let slots = (0..hotbar_size(shape)).map(|i| Slot { key: ((i + 1) % 10).to_string(), ..Slot::default() });
        let bar = HotbarData { shape, slots: slots.collect(), foot, diamond: Some(diamond), ..HotbarData::default() };
        let from = q.len();
        hotbar_sheet(&v, &bar).draw(&self.kit(dress), self.fonts(dress), q);
        let n = q.len() - from;
        arrange.apply(&mut q[from..], std::slice::from_ref(&(0..n)), &[("hotbar", 0..1)]);
    }

    /// The Enhanced HUD's quest card (src/ui/quest/questTracker.js, `.qtrack`).
    /// deathScreen.js under Enhanced (enhancedDeath.js drawEnhancedDeath): the death's own sheet over the fade.
    pub fn draw_death(
        &self,
        q: &mut Quads,
        dress: Dress,
        (w, h): (f64, f64),
        d: &dfo_ui_enhanced::talk::death::DeathData,
    ) {
        let v = View::new(w, h, dress, self.fonts(dress));
        dfo_ui_enhanced::talk::death::sheet(&v, d).draw(&self.kit(dress), self.fonts(dress), q);
    }

    pub fn draw_tracker(&self, q: &mut Quads, dress: Dress, (w, h): (f64, f64), t: &dfo_intent::Tracker) {
        let v = View::new(w, h, dress, self.fonts(dress));
        tracker_sheet(&v, t).draw(&self.kit(dress), self.fonts(dress), q);
    }
}

/// `.qtrack`: a 260 px card 8 px off the right edge and 92 px down, its words right-aligned on a plate that fades in
/// from the left, a brass rule on its right: the title (gold for a main quest, a diamond when tracked), the opening,
/// where it points, its note and the time left.
fn tracker_sheet(v: &View, t: &dfo_intent::Tracker) -> Sheet<()> {
    use dfo_ui_enhanced::sheet::{Align, Face};
    use dfo_ui_enhanced::tones::c;
    let k = v.kit();
    let (card_w, right, top) = (260.0f64.min(v.w - 16.0), v.w - 8.0, 92.0);
    let text_w = card_w - 18.0 - 10.0 - 3.0;
    let x = right - 3.0 - 10.0;
    let title_ink = k.tinted(c(if t.main { "#e8c170" } else { "#e9e4d9" }));
    let mut lines: Vec<(String, Face, dfo_ui_enhanced::kit::Ink)> = Vec::new();
    let title = if t.pinned { format!("\u{25c6} {}", t.title) } else { t.title.clone() };
    lines.extend(v.measure.wrap(Face::Body, &title, text_w).into_iter().map(|l| (l, Face::Body, title_ink)));
    let rows = [
        (t.opening.clone(), "#cdc3a7"),
        (if t.place.is_empty() { String::new() } else { format!("\u{25c8} {}", t.place) }, "#d6b36b"),
        (t.note.clone(), "#b0a993"),
        (t.time.clone(), if t.urgent { "rgb(243,239,44)" } else { "#c5bda2" }),
    ];
    for (text, ink) in rows.iter().filter(|(text, _)| !text.is_empty()) {
        let ink = k.tinted(c(ink));
        lines.extend(v.measure.wrap(Face::Small, text, text_w).into_iter().map(|l| (l, Face::Small, ink)));
    }
    let mut s = Sheet::new();
    if t.title.is_empty() {
        return s;
    }
    let card_h = 5.0 + lines.iter().map(|(_, f, _)| v.measure.line_h(*f) + 2.0).sum::<f64>() + 6.0;
    let left = right - card_w;
    // The plate's gradient: clear at the left edge, 0.82 from a third in.
    let fade = card_w * 0.32;
    // a column a pixel wide, so the ramp shows no steps
    let n = fade.ceil().max(1.0) as usize;
    for i in 0..n {
        let a = 0.82 * (i as f64 + 0.5) / n as f64;
        s.fill(
            dfo_ui_enhanced::kit::Rect::new(left + fade * i as f64 / n as f64, top, fade / n as f64, card_h),
            [0.04, 0.05, 0.07, a],
        );
    }
    s.fill(dfo_ui_enhanced::kit::Rect::new(left + fade, top, card_w - fade - 3.0, card_h), [0.04, 0.05, 0.07, 0.82]);
    s.fill(dfo_ui_enhanced::kit::Rect::new(right - 3.0, top, 3.0, card_h), c("rgba(192,138,62,0.75)"));
    let mut y = top + 5.0;
    for (text, face, ink) in lines {
        s.text(x, y, text, face, ink, Align::Right);
        y += v.measure.line_h(face) + 2.0;
    }
    s
}

/// The item pictures the samples hand out (the offline character's, by the picture law), and ICON00I0's spell
/// squares.
pub fn sample_art(
    art: &mut crate::screenart::ScreenArt,
    gpu: &dfo_render::Gpu,
) -> (Vec<(TexId, dfo_ui::itemicon::Cut)>, Vec<Option<TexId>>) {
    let p = crate::offline::sample_player();
    let keys: Vec<_> = crate::itemart::keys(&p).collect();
    art.load_icons(gpu, keys.iter().copied());
    let items = keys.iter().filter_map(|k| art.icons.get(k).copied().flatten()).map(|(a, cut)| (a.tex, cut)).collect();
    (items, art.spell_icons(gpu))
}

/// Standard base64, as the cursor's data URLs carry it.
fn base64(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        acc = (acc << 6) | val(c)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// The classic screen whose twin dfo-ui-enhanced draws under the Enhanced skins (the JS's `isEnhanced()` doors).
pub fn twin_of(s: Screen) -> bool {
    matches!(
        s,
        Screen::Pause
            | Screen::Inventory
            | Screen::Sheet
            | Screen::Spellbook
            | Screen::Talk
            | Screen::Trade
            | Screen::Merchant
            | Screen::Repair
            | Screen::Hall
            | Screen::LevelUp
    )
}

/// The skin hook: the DFO windows the Enhanced skins draw as their own sheets (`openEnhancedRest`, the account
/// window, `mountEnhancedChargen`), over the samples until the world feeds them.
pub struct EnhHook;

impl SkinHook for EnhHook {
    fn panel(&mut self, skin: Skin, id: PanelId) -> Option<Box<dyn Panel>> {
        let shot = match id {
            PanelId::Rest => "talk-rest-select",
            PanelId::Account => "menu-account-in",
            PanelId::Chargen => "talk-chargen-gender",
            // The Overhauls pane answers under every skin: it is where the classic skin is left.
            PanelId::Overhauls => return Some(Box::new(EnhPanel::menu(id, Mode::Pause, Section::Overhauls))),
            _ => return None,
        };
        skin.is_enhanced().then(|| Box::new(EnhPanel::new(id, Kind::Shot(shot.into()))) as Box<dyn Panel>)
    }
}

/// What a press on a sheet is.
#[derive(Clone, Debug)]
enum Hit {
    Ask(Intent),
    Pack(InventoryRequest),
    Sheet(SheetRequest),
    Book(BookRequest),
    Talk(TalkRequest),
    Trade(TradeRequest),
    Menu(MenuRequest),
    Shop(MerchantRequest),
    Timers(dfo_ui_enhanced::play::timers::TimersRequest),
    Level(level_up::LevelUpRequest),
    Store(dfo_ui_enhanced::goods::shop::ShopRequest),
    Read(reader::BookRequest),
    Pick(picker::PickerRequest),
    Port(port::PortRequest),
    Shots(dfo_ui_panes::shots::ShotsHit),
}

/// A window the pause face's doors open over it (src/ui/enhanced/enhancedMenu.js openTimers, openShop).
enum Over {
    Timers(dfo_ui_enhanced::play::timers::TimersData),
    Shop(Box<dfo_ui_enhanced::goods::shop::ShopData>),
}

impl Over {
    fn timers() -> Over {
        // the rows are read fresh each draw from the shared clock (timers_at)
        Over::Timers(dfo_ui_enhanced::play::timers::TimersData { showing: "all".into(), ..Default::default() })
    }

    /// src/ui/enhanced/enhancedShop.js over the account read ([`super::enh_shop`]).
    fn shop(read: Option<&serde_json::Value>) -> Over {
        Over::Shop(Box::new(super::enh_shop::shop_data(read, wall_ms())))
    }
}

/// The page's wall clock, ms.
// shortcut: the wall clock stands for the relay's (`relayNow`); upgrade when the online feed hands its offset here.
fn wall_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

/// The page's zone at wall `ms`: minutes east of UTC (the JS's Date reads the page's own zone).
#[cfg(unix)]
fn local_offset_min(ms: f64) -> f64 {
    let t = (ms / 1000.0) as libc::time_t;
    // SAFETY: localtime_r writes only the `tm` handed to it; a zeroed tm is a valid value to overwrite.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
    if ok {
        tm.tm_gmtoff as f64 / 60.0
    } else {
        0.0
    }
}

/// shortcut: off unix the local times are said in UTC; upgrade with the platform's zone call.
#[cfg(not(unix))]
fn local_offset_min(_ms: f64) -> f64 {
    0.0
}

/// The schedule's doors the Timers window reads with no world source. shortcut: the kills' days, the boards' door and
/// the ketch stations answer none and the provinces their fallback (as the event board's host); upgrade with
/// src/scenes/world.js `timersSource` on the online feed.
struct ClockOnly;

impl dfo_events::board::timers::TimerHost for ClockOnly {
    fn gate_fell_at(&self, _day: f64) -> Option<f64> {
        None
    }
    fn serpent_fell_at(&self, _day: f64) -> Option<f64> {
        None
    }
    fn board_door(&self) -> bool {
        false
    }
    fn ketch_station_here(&self, _x: f64, _y: f64) -> Option<f64> {
        None
    }
    fn province_name(&self, _lane: f64, fallback: Option<&str>) -> String {
        fallback.unwrap_or_default().to_string()
    }
}

/// The Timers window at `now` (src/ui/enhanced/enhancedTimers.js over src/systems/eventTimers.js `eventTimerRows`,
/// `timerGroups`, `timerText`, `localWhenText`): the schedule's rows by group, the chip and the scroll kept.
/// `fronts`: the provinces' turns stand (world.js timersSource: `!!gateOmen?.lanesOk()`).
fn timers_at(
    t: &dfo_ui_enhanced::play::timers::TimersData,
    now: f64,
    fronts: bool,
) -> dfo_ui_enhanced::play::timers::TimersData {
    use dfo_events::board::timers::{event_timer_rows, local_when_text, timer_groups, timer_text};
    use dfo_ui_enhanced::play::timers::{TimerGroup, TimerRow, TimersData};
    let rows = event_timer_rows(&serde_json::json!({ "now": now, "fronts": fronts }), &ClockOnly);
    let groups = timer_groups(&rows)
        .into_iter()
        .map(|g| TimerGroup {
            id: g.id.to_string(),
            live: g.live,
            rows: g
                .rows
                .into_iter()
                .map(|r| TimerRow {
                    count: timer_text(r.at - now),
                    when: local_when_text(r.at, now, local_offset_min(r.at)),
                    id: r.id,
                    kind: r.kind,
                    title: r.title,
                    place: r.where_,
                    detail: r.detail,
                    live: r.live,
                    door: r.door.map(str::to_string),
                })
                .collect(),
        })
        .collect();
    TimersData { groups, showing: t.showing.clone(), scroll: t.scroll }
}

/// Which screen, and what of it this window keeps between frames.
enum Kind {
    Shot(String),
    Menu(Box<MenuData>),
    Pack {
        tab: usize,
        picked: Option<u64>,
        scroll: [f64; 2],
        sift: Sift,
    },
    Sheet(SheetView),
    Book {
        picked: usize,
    },
    Talk(TalkUi),
    Trade {
        tab: usize,
        picked: Option<(u64, bool)>,
        scroll: [f64; 2],
    },
    Shop,
    /// A guild hall's service window as a ported window (src/ui/enhanced/enhancedPort.js over enhancedPorts.js's
    /// `guild` spec), its body scrolled.
    Port(f64),
    /// The witches' coven popup as a ported window (enhancedPorts.js's `coven` spec).
    Coven(f64),
    /// The bank's house or ship list (`bankPurchase`), its scroll and picked row.
    Purchase {
        at: f64,
        sel: i32,
    },
    /// The travel-mode popup (`transport`).
    Transport(f64),
    /// The potion maker (`potionMaker`), with its recipe list when Recipes is up.
    Potion {
        at: f64,
        recipes: Option<picker::PickerData>,
    },
    /// The item maker (`itemMaker`) and its tab, which the window keeps as the classic one does.
    Maker {
        at: f64,
        tab: usize,
    },
    /// The summoned daedra's words (`daedra`), as daedraSummonedWindow.js pages and answers them.
    Daedra(dfo_ui_cards::daedra::DaedraSummoned),
    /// The bank's ledger (`bank`), with its open amount field: what it runs and what is typed.
    Bank(Option<(BankTxn, String)>),
    /// The spell maker (`spellMaker`), its law and faces in the port module.
    Spell(Box<super::enh_spell::SpellPort>),
    /// The list picker under Enhanced Plus (src/ui/enhanced/enhancedPicker.js).
    Pick(picker::PickerData),
    /// A book read under the Enhanced skins (src/ui/enhanced/enhancedBook.js), the classic reader's lines.
    Read(reader::BookData),
    /// The level-up rollout (levelUpView.js under Enhanced): the focused attribute, the ribbon's skill, the blurb's scroll.
    LevelUp {
        focus: usize,
        ribbon_at: usize,
        scroll: f64,
    },
}

/// The loot window's filter (src/ui/storeFilter.js): its choices, the menu open and whether the search has the caret.
#[derive(Default)]
struct Sift {
    f: StoreFilter,
    open: Option<usize>,
    typing: bool,
}

/// One enhanced screen up.
pub struct EnhPanel {
    id: PanelId,
    kind: Kind,
    last: Sheet<Hit>,
    pointer: Pointer,
    over: Option<Over>,
    /// The Screenshots section's pane state (shotsPane.js: the shot opened large, the armed Delete, the scroll).
    shots: dfo_ui_panes::shots::ShotsPane,
    /// The shots' pictures uploaded: (id, full) to its texture and size; made again when the gallery's list changes.
    shot_tex: std::cell::RefCell<std::collections::HashMap<(u64, bool), dfo_ui_panes::shots::Picture>>,
    /// The shop's ware pictures by ware id (none for a ware wareArt.js draws nothing for).
    ware_tex: std::collections::HashMap<String, Option<TexId>>,
    shot_seen: Option<crate::host::shots::ShotPictures>,
    /// The merchant panel's press pictures (menuGlyphs.js), up once each.
    glyphs: HashMap<&'static str, TexId>,
    /// The Controls pane, while the Bindings row has it open.
    ctl: Option<Ctl>,
}

impl EnhPanel {
    fn new(id: PanelId, kind: Kind) -> EnhPanel {
        EnhPanel {
            id,
            kind,
            last: Sheet::new(),
            pointer: Pointer::default(),
            over: None,
            ctl: None,
            shots: Default::default(),
            shot_tex: Default::default(),
            ware_tex: Default::default(),
            shot_seen: None,
            glyphs: HashMap::new(),
        }
    }

    fn menu(id: PanelId, mode: Mode, section: Section) -> EnhPanel {
        let mut d = samples::menu::data(mode, section);
        if mode == Mode::Pause && section == Section::Overhauls {
            (d.section, d.pause_tab, d.sys) = (Section::Home, PauseTab::System, Section::Overhauls);
        }
        EnhPanel::new(id, Kind::Menu(Box::new(d)))
    }

    /// Sample screen `name` (`--screen enh:<name>`).
    pub fn shot(name: &str) -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Shot(name.into()))
    }

    /// The Enhanced book over the classic reader's lines (bookDoor.js: `isEnhanced()` opens enhancedBook.js's
    /// window in the classic reader's place, from its model's lines).
    pub fn read(lines: &[dfo_ui::book::BookLine]) -> EnhPanel {
        let title = lines.iter().find(|l| !l.text.trim().is_empty()).map_or(String::new(), |l| l.text.clone());
        let line = |l: &dfo_ui::book::BookLine| reader::BookLine {
            text: l.text.clone(),
            center: l.center,
            face: l.font.clamp(0, 255) as u8,
            color: None,
        };
        let d = reader::BookData { title, author: String::new(), lines: lines.iter().map(line).collect(), spread: 0 };
        EnhPanel::new(PanelId::Enhanced, Kind::Read(d))
    }

    /// enhancedPort.js over enhancedPorts.js `coven`: the coven's popup under the Enhanced skins.
    pub fn coven() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Coven(0.0))
    }

    /// enhancedPort.js over enhancedPorts.js `bankPurchase`: the bank's house or ship list under the Enhanced skins.
    pub fn purchase() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Purchase { at: 0.0, sel: -1 })
    }

    /// enhancedPort.js over enhancedPorts.js `transport`: the travel-mode popup under the Enhanced skins.
    pub fn transport() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Transport(0.0))
    }

    /// enhancedPort.js over enhancedPorts.js `potionMaker`: the potion maker under the Enhanced skins.
    pub fn potion() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Potion { at: 0.0, recipes: None })
    }

    /// enhancedPort.js over enhancedPorts.js `daedra`: the summoned daedra's words under the Enhanced skins.
    pub fn daedra(d: dfo_ui_cards::daedra::DaedraSummoned) -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Daedra(d))
    }

    /// enhancedPort.js over enhancedPorts.js `spellMaker`: the spell maker under the Enhanced skins.
    pub fn spell_maker(p: super::enh_spell::SpellPort) -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Spell(Box::new(p)))
    }

    /// enhancedPort.js over enhancedPorts.js `bank`: the bank's ledger under the Enhanced skins.
    pub fn bank() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Bank(None))
    }

    /// enhancedPort.js over enhancedPorts.js `itemMaker`: the item maker under the Enhanced skins.
    pub fn maker() -> EnhPanel {
        EnhPanel::new(PanelId::Enhanced, Kind::Maker { at: 0.0, tab: 0 })
    }

    /// enhancedPicker.js over the list picker's names: a pick goes back to the list's owner as a `listpicker` ask.
    pub fn pick(items: Vec<String>) -> EnhPanel {
        let d = picker::PickerData { items, selected: 0, allow_cancel: true, first: 0 };
        EnhPanel::new(PanelId::Enhanced, Kind::Pick(d))
    }

    /// The twin of classic screen `s`.
    pub fn twin(s: Screen) -> Option<EnhPanel> {
        let kind = match s {
            Screen::Pause => return Some(EnhPanel::menu(PanelId::Enhanced, Mode::Pause, Section::Home)),
            Screen::Inventory => Kind::Pack { tab: 0, picked: None, scroll: [0.0; 2], sift: Sift::default() },
            Screen::Sheet => Kind::Sheet(SheetView::default()),
            Screen::Spellbook => Kind::Book { picked: 0 },
            Screen::Talk => Kind::Talk(TalkUi::default()),
            Screen::Trade => Kind::Trade { tab: 0, picked: None, scroll: [0.0; 2] },
            Screen::Merchant | Screen::Repair => Kind::Shop,
            Screen::Hall => Kind::Port(0.0),
            Screen::LevelUp => Kind::LevelUp { focus: 0, ribbon_at: 0, scroll: 0.0 },
            _ => return None,
        };
        Some(EnhPanel::new(PanelId::Enhanced, kind))
    }

    fn twin_screen(&self) -> Option<Screen> {
        match self.kind {
            Kind::Talk(_) => Some(Screen::Talk),
            Kind::Trade { .. } => Some(Screen::Trade),
            Kind::Shop => Some(Screen::Merchant),
            Kind::Port(_) => Some(Screen::Hall),
            Kind::LevelUp { .. } => Some(Screen::LevelUp),
            _ => None,
        }
    }

    /// The window's name in its requests: a door's window its door, a sample its own name, a twin its screen.
    fn screen_name(&self) -> String {
        match (&self.kind, self.id) {
            (_, id) if id != PanelId::Enhanced => id.name().into(),
            (Kind::Shot(n), _) => n.clone(),
            (Kind::Menu(_), _) => "pause".into(),
            (Kind::Pack { .. }, _) => "inventory".into(),
            (Kind::Sheet(_), _) => "charsheet".into(),
            (Kind::Book { .. }, _) => "spellbook".into(),
            (Kind::Talk(_), _) => "talk".into(),
            (Kind::Trade { .. }, _) => "trade".into(),
            (Kind::Shop, _) => "merchant".into(),
            (Kind::Read(_), _) => "book".into(),
            (Kind::Pick(_), _) => LIST_PICKER.into(),
            (Kind::Port(_), _) => "hall".into(),
            (Kind::Coven(_), _) => PanelId::Coven.name().into(),
            (Kind::Purchase { .. }, _) => PanelId::Bank.name().into(),
            (Kind::Transport(_), _) => PanelId::Transport.name().into(),
            (Kind::Potion { .. }, _) => PanelId::Potion.name().into(),
            (Kind::Maker { .. }, _) => PanelId::ItemMaker.name().into(),
            (Kind::Spell(_), _) => crate::screens::mounted::widgets::SPELLMAKER_DOOR.into(),
            (Kind::Bank(_), _) => PanelId::BankLedger.name().into(),
            (Kind::Daedra(_), _) => crate::screens::mounted::DAEDRA_DOOR.into(),
            (Kind::LevelUp { .. }, _) => "levelup".into(),
        }
    }

    fn ask<R: std::fmt::Debug>(&self, r: &R) -> Intent {
        match req(self.id, r) {
            Intent::Ui(mut a) => {
                a.screen = self.screen_name();
                Intent::Ui(a)
            }
            i => i,
        }
    }

    fn build(&self, v: &View, c: &PCtx, art: &EnhArt) -> Sheet<Hit> {
        let p = c.player;
        let who = crate::itemart::identity(p);
        let icon = |i: &Item| c.icons.get(&crate::itemart::key(who, i)).copied().flatten();
        match &self.kind {
            Kind::Shot(name) => samples::shot(name, v, &art.shots).unwrap_or_default().map(Hit::Ask),
            Kind::Menu(d) => {
                let mut d = live_menu(d, p);
                live_post(&mut d, c.feed);
                if let (Some(enhanced_menu::Window::Season(w)), Some(src)) = (&mut d.window, &c.feed.season) {
                    *w = dfo_ui_enhanced::menu::enhanced_season::SeasonData {
                        scroll: w.scroll,
                        ..season_from(wall_ms(), src)
                    };
                }
                let shots_here = c.feed.shots.is_some() && shots_section(&d);
                if shots_here {
                    d.cards.clear(); // the gallery pane stands in the section's body instead
                }
                let d = &d;
                let mut s = enhanced_menu::sheet(v, d).map(Hit::Menu);
                // shotsPane.js: the gallery into the menu's Screenshots body
                if let (true, Some(data), Some((_, area))) =
                    (shots_here, c.feed.shots.as_ref(), enhanced_menu::section_body_area())
                {
                    let tex = self.shot_tex.borrow();
                    let thumb = |id: u64| tex.get(&(id, false)).copied();
                    let full = |id: u64| tex.get(&(id, true)).copied();
                    s.extend(self.shots.clone().sheet(v, area, data, &thumb, &full).map(Hit::Shots));
                }
                match &self.over {
                    Some(Over::Timers(t)) => {
                        let t = timers_at(t, wall_ms(), c.feed.gate_lanes_ok);
                        s.extend(dfo_ui_enhanced::play::timers::sheet(v, &t).map(Hit::Timers))
                    }
                    Some(Over::Shop(x)) => s.extend(dfo_ui_enhanced::goods::shop::sheet(v, x).map(Hit::Store)),
                    None => {}
                }
                s
            }
            Kind::Pack { tab, picked, scroll, sift } => {
                inventory::sheet(v, &InventoryData { doll: c.doll, ..pack(p, *tab, *picked, *scroll, sift, &icon) })
                    .map(Hit::Pack)
            }
            Kind::Sheet(at) => char_sheet::sheet(v, &sheet_model(p, &c.vitals), *at).map(Hit::Sheet),
            Kind::Book { picked } => spellbook::sheet(v, &book(p, *picked, &art.shots)).map(Hit::Book),
            Kind::Talk(ui) => match &p.talk {
                Some(t) => talk_panel::sheet(v, &talk_panel::talk_panel_model(&Talking(t)), ui).map(Hit::Talk),
                None => Sheet::new(),
            },
            Kind::Trade { tab, picked, scroll } => {
                trade::sheet(v, &counter(p, *tab, *picked, *scroll, &icon)).map(Hit::Trade)
            }
            Kind::Shop => merchant_panel::sheet(v, &shop(p, &self.glyphs).0).map(Hit::Shop),
            Kind::Read(d) => reader::sheet(v, d).map(Hit::Read),
            Kind::Pick(d) => picker::sheet(v, d).map(Hit::Pick),
            Kind::Coven(at) => port::sheet_at(v, &ports::coven(), *at).map(Hit::Port),
            Kind::Spell(sp) => match sp.face() {
                super::enh_spell::Face::Port(view) => port::sheet(v, &view).map(Hit::Port),
                super::enh_spell::Face::Pick(d) => picker::sheet(v, &d).map(Hit::Pick),
            },
            Kind::Bank(entry) => match c.feed.bank_ledger.as_ref() {
                Some(b) => port::sheet(v, &ports::bank(&bank_state(b, entry.as_ref()))).map(Hit::Port),
                None => Sheet::new(),
            },
            Kind::Daedra(d) => {
                port::sheet(v, &ports::daedra(None, None, &d.chunk, d.last_chunk, d.answered)).map(Hit::Port)
            }
            Kind::Maker { at, tab } => match c.feed.item_maker.as_deref() {
                Some(m) => port::sheet_at(v, &ports::item_maker(&maker_state(m, *tab)), *at).map(Hit::Port),
                None => Sheet::new(),
            },
            Kind::Potion { recipes: Some(d), .. } => picker::sheet(v, d).map(Hit::Pick),
            Kind::Potion { at, .. } => match c.feed.potion.as_ref() {
                Some((w, _)) => port::sheet_at(v, &ports::potion_maker(&potion_state(w)), *at).map(Hit::Port),
                None => Sheet::new(),
            },
            Kind::Transport(at) => match c.feed.transport {
                Some(o) => {
                    let w = ports::TransportState {
                        horse: o.horse,
                        cart: o.cart,
                        ship: o.ship,
                        dragon: o.dragon.then(|| "Dragon".to_string()),
                    };
                    port::sheet_at(v, &ports::transport(&w), *at).map(Hit::Port)
                }
                None => Sheet::new(),
            },
            Kind::Purchase { at, sel } => match c.feed.bank.as_ref() {
                Some((ships, rows)) => {
                    let text: Vec<String> = rows.iter().map(|r| r.text.clone()).collect();
                    port::sheet_at(v, &ports::bank_purchase(*ships, &text, *sel, 0), *at).map(Hit::Port)
                }
                None => Sheet::new(),
            },
            Kind::Port(at) => match hall_port(p) {
                Some(view) => port::sheet_at(v, &view, *at).map(Hit::Port),
                None => Sheet::new(),
            },
            Kind::LevelUp { focus, ribbon_at, scroll } => match &p.level_up {
                Some(l) => level_up::sheet(v, &level_frame(p, l, *focus, *ribbon_at, *scroll)).map(Hit::Level),
                None => Sheet::new(),
            },
        }
    }

    /// A press carried out: the window's own, or the world's.
    fn act(&mut self, hit: Hit, c: &PCtx) -> Out {
        let p = c.player;
        if let (Kind::Pack { sift, .. }, Hit::Pack(r)) = (&mut self.kind, &hit) {
            let filter = matches!(
                r,
                InventoryRequest::FilterFocus | InventoryRequest::FilterMenu(_) | InventoryRequest::FilterPick(..)
            );
            if !filter && (sift.typing || sift.open.is_some()) {
                // a press anywhere else takes the caret and shuts a menu; on the window's ground it does nothing more
                (sift.typing, sift.open) = (false, None);
                if *r == InventoryRequest::Away {
                    return Out::None;
                }
            }
        }
        match (&mut self.kind, hit) {
            (_, Hit::Ask(Intent::Ui(a))) if matches!(a.verb.as_str(), "Close" | "Outside" | "Exit") => Out::Close,
            (_, Hit::Ask(Intent::Ui(mut a))) => {
                a.screen = self.screen_name();
                Out::Send(Intent::Ui(a))
            }
            (_, Hit::Ask(i)) => Out::Send(i),
            (Kind::Menu(d), Hit::Timers(r)) => {
                use dfo_ui_enhanced::play::timers::TimersRequest as T;
                match (r, &mut self.over) {
                    (T::Close, _) | (T::Open, _) => (self.over, d.window) = (None, None),
                    (T::Group(g), Some(Over::Timers(t))) => (t.showing, t.scroll) = (g, 0.0),
                    (T::Scroll, _) => {}
                    (r @ T::Door(_), _) => return Out::Send(self.ask(&r)),
                    _ => {}
                }
                Out::None
            }
            (Kind::Menu(d), Hit::Store(r)) => {
                use dfo_ui_enhanced::goods::shop::ShopRequest as S;
                match (r, &mut self.over) {
                    (S::Close | S::Outside, _) => (self.over, d.window) = (None, None),
                    (S::Inside, _) => {}
                    (S::Section(i), Some(Over::Shop(x))) => (x.section, x.scroll) = (i, 0.0),
                    (S::Slide(i), Some(Over::Shop(x))) => x.slide = i,
                    (S::Pause, Some(Over::Shop(x))) => x.paused = !x.paused,
                    (S::Folio(f), Some(Over::Shop(x))) => {
                        let read = c.feed.account_read.as_ref();
                        if let Some(a) = super::enh_shop::folio_press(x, read, wall_ms(), f) {
                            return Out::Send(Intent::Ui(a));
                        }
                    }
                    (r, _) => return Out::Send(self.ask(&r)),
                }
                Out::None
            }
            (Kind::Menu(_), Hit::Shots(h)) => match self.shots.press(&h) {
                Some(r) => Out::Send(Intent::Ui(r.ask())),
                None => Out::None,
            },
            // the Bindings row opens the Controls pane over the staged bindings; its presses are the pane's
            (Kind::Menu(_), Hit::Menu(MenuRequest::RowAct(ref k))) if k == "bindings" => {
                self.ctl = Some(Ctl::new(c.bindings));
                Out::None
            }
            (Kind::Menu(_), Hit::Menu(MenuRequest::Controls(q))) => {
                let ctl = self.ctl.get_or_insert_with(|| Ctl::new(c.bindings));
                match ctl.act(q, c.bindings) {
                    Some(b) => Out::Bindings(Box::new(b)),
                    None => Out::None,
                }
            }
            (Kind::Menu(d), Hit::Menu(r)) => {
                if matches!(r, MenuRequest::Category(_) | MenuRequest::Go(_) | MenuRequest::Resume) {
                    self.ctl = None;
                    d.settings.controls = None;
                }
                match r {
                    MenuRequest::OpenTimers => self.over = Some(Over::timers()),
                    MenuRequest::OpenShop => self.over = Some(Over::shop(c.feed.account_read.as_ref())),
                    _ => {}
                }
                menu_act(d, r, c.dress.skin, c.store).unwrap_or_else(|r| Out::Send(self.ask(&r)))
            }
            (Kind::Pack { sift, .. }, Hit::Pack(InventoryRequest::FilterFocus)) => {
                (sift.typing, sift.open) = (true, None);
                Out::None
            }
            (Kind::Pack { sift, .. }, Hit::Pack(InventoryRequest::FilterMenu(m))) => {
                (sift.typing, sift.open) = (false, Some(m).filter(|m| sift.open != Some(*m)));
                Out::None
            }
            (Kind::Pack { sift, .. }, Hit::Pack(InventoryRequest::FilterPick(m, j))) => {
                let rows = loot_rows(p);
                let menus = store_menus(&rows, &sift.f, true);
                if let Some(o) = menus.get(m).and_then(|menu| menu.options.get(j)) {
                    let id = o.id.clone();
                    match m {
                        0 => sift.f.cat = id,
                        1 => sift.f.rarity = id,
                        _ => sift.f.material = id,
                    }
                }
                sift.open = None;
                Out::None
            }
            (Kind::Pack { tab, picked, .. }, Hit::Pack(r)) => match r {
                InventoryRequest::Close | InventoryRequest::Outside => Out::Close,
                InventoryRequest::Tab(t) => {
                    (*tab, *picked) = (t, None);
                    Out::None
                }
                InventoryRequest::Pick { id, .. } => {
                    *picked = Some(id).filter(|i| *picked != Some(*i));
                    Out::None
                }
                InventoryRequest::CardClose | InventoryRequest::Away => {
                    *picked = None;
                    Out::None
                }
                InventoryRequest::Act { id, act } => {
                    *picked = None;
                    Out::Send(match act {
                        ItemAct::Wear => Intent::Equip { item: id },
                        ItemAct::TakeOff => Intent::Unequip { item: id },
                        ItemAct::Use => Intent::UseItem { item: id },
                        ItemAct::Drop => Intent::DropItem { item: id },
                        a => self.ask(&InventoryRequest::Act { id, act: a }),
                    })
                }
                r => Out::Send(self.ask(&r)),
            },
            (Kind::Sheet(at), Hit::Sheet(r)) => match r {
                SheetRequest::Close => Out::Close,
                SheetRequest::Section(s) => {
                    at.section = s;
                    Out::None
                }
                SheetRequest::ToggleMisc => {
                    at.all_skills = !at.all_skills;
                    Out::None
                }
                r => Out::Send(self.ask(&r)),
            },
            (Kind::Book { picked }, Hit::Book(r)) => match r {
                BookRequest::Close | BookRequest::Outside => Out::Close,
                BookRequest::Inside => Out::None,
                BookRequest::Pick(i) => {
                    *picked = i;
                    Out::None
                }
                BookRequest::Ready => Out::SendClose(Intent::ReadySpell { spell: *picked as u32 }),
                r => Out::Send(self.ask(&r)),
            },
            (Kind::Talk(ui), Hit::Talk(r)) => match r {
                TalkRequest::SelectTopic(i) | TalkRequest::UseTopic(i)
                    if i < p.talk.as_ref().map_or(0, |t| t.options.len()) =>
                {
                    Out::Send(Intent::TalkPick(i as u8))
                }
                TalkRequest::Press("goodbye") | TalkRequest::OutsideTap => Out::SendClose(Intent::Goodbye),
                TalkRequest::ToggleRegard => {
                    ui.regard_open = !ui.regard_open;
                    Out::None
                }
                TalkRequest::ScrollTopics(max) => {
                    ui.topics_scroll = ui.topics_scroll.clamp(0.0, max);
                    Out::None
                }
                TalkRequest::Inside | TalkRequest::SelectTopic(_) | TalkRequest::UseTopic(_) => Out::None,
                r => Out::Send(self.ask(&r)),
            },
            (Kind::Trade { tab, picked, .. }, Hit::Trade(r)) => match r {
                TradeRequest::Close | TradeRequest::Outside => Out::SendClose(Intent::Trade(TradeAsk::Close)),
                TradeRequest::Tab(t) => {
                    *tab = t;
                    Out::None
                }
                TradeRequest::Row { id, side } => {
                    let remote = side == trade::Side::Remote;
                    *picked = Some((id, remote));
                    Out::Send(Intent::Trade(TradeAsk::Pick { item: id, remote }))
                }
                TradeRequest::DetailClose => {
                    *picked = None;
                    Out::None
                }
                TradeRequest::Action | TradeRequest::Yes => Out::Send(Intent::Trade(TradeAsk::Confirm)),
                TradeRequest::Clear => Out::Send(Intent::Trade(TradeAsk::Clear)),
                TradeRequest::Steal => Out::Send(Intent::Trade(TradeAsk::Steal)),
                TradeRequest::Inside | TradeRequest::No => Out::None,
                r => Out::Send(self.ask(&r)),
            },
            // enhancedBook.js: a leaf turns within the book's spreads; Exit is the model's own close
            (Kind::Read(_), Hit::Read(reader::BookRequest::Exit)) => Out::Close,
            // enhancedPort.js: each act is the classic window's own press
            (Kind::Port(at), Hit::Port(r)) => match r {
                port::PortRequest::Scroll(max) => {
                    *at = at.clamp(0.0, max);
                    Out::None
                }
                port::PortRequest::Act(a) => match hall_act(&a) {
                    Some(ShopAsk::Exit) => Out::SendClose(Intent::Shop(ShopAsk::Exit)),
                    Some(ask) => Out::Send(Intent::Shop(ask)),
                    None => Out::None,
                },
            },
            // the coven's acts are its classic popup's (CovenWindow's asks); Exit shuts it as the classic one does
            (Kind::Coven(at), Hit::Port(r)) => match r {
                port::PortRequest::Scroll(max) => {
                    *at = at.clamp(0.0, max);
                    Out::None
                }
                port::PortRequest::Act(a) => match a.as_str() {
                    "exit" => Out::SendClose(super::ask(PanelId::Coven, "Close", Vec::new())),
                    "talk" | "summon" | "quest" => Out::Send(super::ask(PanelId::Coven, &a, Vec::new())),
                    _ => Out::None,
                },
            },
            (Kind::Spell(sp), Hit::Port(port::PortRequest::Act(a))) => sp.act(&a, c.player),
            (Kind::Spell(sp), Hit::Pick(r)) => sp.pick(r, c.player),
            // the ledger's acts are BankWindow's: the four amount presses open the field, the rest ask as buttons
            (Kind::Bank(entry), Hit::Port(port::PortRequest::Act(a))) => bank_act(entry, &a),
            // the daedra's acts are DaedraSummoned's key and click, asked at its door as mounted.rs asks them
            (Kind::Daedra(d), Hit::Port(port::PortRequest::Act(a))) => {
                daedra_out(if a == "continue" { d.click() } else { d.key(&a) })
            }
            // the item maker's acts are ItemMakerWindow's MakerRequests, asked as the classic window asks them
            (Kind::Maker { at, tab }, Hit::Port(r)) => {
                use dfo_ui_desk::itemmaker::{MakerRequest as M, TAB_PAGES};
                let ask = |m: M| Out::Send(req(PanelId::ItemMaker, &m));
                match r {
                    port::PortRequest::Scroll(max) => {
                        *at = at.clamp(0.0, max);
                        Out::None
                    }
                    port::PortRequest::Act(a) => match (a.as_str(), a.split_once(':')) {
                        (_, Some(("tab", rect))) => match ports::ITEM_TABS.iter().position(|(_, r)| *r == rect) {
                            Some(i) => {
                                *tab = i;
                                ask(M::Tab(TAB_PAGES[i]))
                            }
                            None => Out::None,
                        },
                        (_, Some(("select", i))) => i.parse().map_or(Out::None, |i| ask(M::SelectItem(i))),
                        (_, Some(("power", i))) => i.parse().map_or(Out::None, |i| ask(M::Remove(true, i))),
                        (_, Some(("side", i))) => i.parse().map_or(Out::None, |i| ask(M::Remove(false, i))),
                        ("deselect", _) => ask(M::Deselect),
                        ("nameItem", _) => ask(M::Rename),
                        ("powersButton", _) => ask(M::Picker(true)),
                        ("sideEffectsButton", _) => ask(M::Picker(false)),
                        ("enchant", _) => ask(M::Enchant),
                        ("exit", _) => Out::Close,
                        _ => Out::None,
                    },
                }
            }
            // the potion maker's acts are PotionMakerWindow's asks; Recipes lists the known ones as its picker does
            (Kind::Potion { recipes: Some(d), .. }, Hit::Pick(r)) => match r {
                picker::PickerRequest::Select(i) => {
                    d.selected = i as i32;
                    Out::None
                }
                picker::PickerRequest::Pick(i) => {
                    let name = d.items.get(i).cloned();
                    self.kind = Kind::Potion { at: 0.0, recipes: None };
                    name.map_or(Out::None, |n| Out::Send(super::ask(PanelId::Potion, "Pick", vec![n])))
                }
                picker::PickerRequest::Cancel => {
                    self.kind = Kind::Potion { at: 0.0, recipes: None };
                    Out::None
                }
            },
            (Kind::Potion { at, recipes }, Hit::Port(r)) => match r {
                port::PortRequest::Scroll(max) => {
                    *at = at.clamp(0.0, max);
                    Out::None
                }
                port::PortRequest::Act(a) => match (a.as_str(), a.split_once(':')) {
                    (_, Some(("add", i))) => Out::Send(super::ask(PanelId::Potion, "Add", vec![i.into()])),
                    (_, Some(("take", i))) => Out::Send(super::ask(PanelId::Potion, "Remove", vec![i.into()])),
                    ("mix", _) => Out::Send(super::ask(PanelId::Potion, "Mix", Vec::new())),
                    ("recipes", _) => {
                        let items = c.feed.potion.as_ref().map(|(_, r)| r.clone()).unwrap_or_default();
                        if !items.is_empty() {
                            *recipes = Some(picker::PickerData { items, selected: 0, allow_cancel: true, first: 0 });
                        }
                        Out::None
                    }
                    ("exit", _) => Out::Close,
                    _ => Out::None,
                },
            },
            // a mode's act is TransportWindow's Mode ask (the mode's own name); Escape shuts it with no ask
            (Kind::Transport(at), Hit::Port(r)) => match r {
                port::PortRequest::Scroll(max) => {
                    *at = at.clamp(0.0, max);
                    Out::None
                }
                port::PortRequest::Act(a) => match a.as_str() {
                    "Escape" => Out::Close,
                    "Foot" | "Horse" | "Cart" | "Ship" | "Dragon" => {
                        Out::SendClose(super::ask(PanelId::Transport, "Mode", vec![a.clone()]))
                    }
                    _ => Out::None,
                },
            },
            // the list's acts are BankPurchaseWindow's: a pick then Buy asks the bank; Exit shuts it with no ask
            (Kind::Purchase { at, sel }, Hit::Port(r)) => match r {
                port::PortRequest::Scroll(max) => {
                    *at = at.clamp(0.0, max);
                    Out::None
                }
                port::PortRequest::Act(a) => match (a.as_str(), a.strip_prefix("select:")) {
                    (_, Some(i)) => {
                        *sel = i.parse().unwrap_or(-1);
                        Out::None
                    }
                    ("buy", _) => match c.feed.bank.as_ref() {
                        Some((ships, rows)) if *sel >= 0 && (*sel as usize) < rows.len() => Out::SendClose(req(
                            PanelId::Bank,
                            &PurchaseRequest::Buy { index: *sel as usize, ships: *ships },
                        )),
                        _ => Out::None,
                    },
                    ("exit", _) => Out::Close,
                    _ => Out::None,
                },
            },
            (Kind::Pick(d), Hit::Pick(r)) => match r {
                picker::PickerRequest::Select(i) => {
                    d.selected = i as i32;
                    Out::None
                }
                picker::PickerRequest::Pick(i) => match d.items.get(i) {
                    Some(name) => Out::SendClose(crate::panels::ask_named(LIST_PICKER, "pick", vec![name.clone()])),
                    None => Out::None,
                },
                picker::PickerRequest::Cancel => Out::Close,
            },
            (Kind::Read(d), Hit::Read(reader::BookRequest::Turn(n))) => {
                let last = c.enh.map_or(0, |art| {
                    let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
                    reader::spreads(&v, d).saturating_sub(1)
                });
                let at = (d.spread / 2) as i64 + i64::from(n);
                d.spread = (at.clamp(0, last as i64) as usize) * 2;
                Out::None
            }
            (Kind::LevelUp { focus, ribbon_at, scroll }, Hit::Level(r)) => {
                use dfo_intent::LevelAsk;
                use level_up::LevelUpRequest as L;
                let n = p.level_up.as_ref().map_or(0, |l| l.rows.len());
                match r {
                    L::Focus(i) => *focus = i,
                    L::Raise(i) if i < n => return Out::Send(Intent::LevelUp(LevelAsk::Raise(i))),
                    L::Lower(i) if i < n => return Out::Send(Intent::LevelUp(LevelAsk::Lower(i))),
                    L::Step(d) if n > 0 => *focus = (*focus as i32 + d).rem_euclid(n as i32) as usize,
                    L::Ribbon(i) => *ribbon_at = i,
                    L::Ascend => return Out::Send(Intent::LevelUp(LevelAsk::Ascend)),
                    // the level stays owed: the window leaves, and offers it again (levelUpView.js back)
                    L::Back => return Out::Close,
                    L::ScrollBlurb(max) => *scroll = scroll.clamp(0.0, max),
                    _ => {}
                }
                Out::None
            }
            (Kind::Shop, Hit::Shop(r)) => match r {
                MerchantRequest::Exit => Out::SendClose(Intent::Shop(ShopAsk::Exit)),
                MerchantRequest::Press(i) => match shop(p, &self.glyphs).1.get(i) {
                    Some(ShopAsk::Exit) => Out::SendClose(Intent::Shop(ShopAsk::Exit)),
                    Some(a) => Out::Send(Intent::Shop(*a)),
                    None => Out::None,
                },
                MerchantRequest::Inside => Out::None,
            },
            _ => Out::None,
        }
    }

    /// The window's way out: a talk says goodbye, a trade or a shop tells the world, the menu goes back a page.
    fn back(&mut self, c: &PCtx) -> Out {
        match &mut self.kind {
            // Escape shuts the timers' or the shop's window back to the pause face (their own `key`).
            Kind::Menu(d) if self.over.is_some() || d.window == Some(enhanced_menu::Window::Other) => {
                (self.over, d.window) = (None, None);
                Out::None
            }
            Kind::Menu(d) => match enhanced_menu::key(d, MenuKey::Back) {
                Some(r) => self.act(Hit::Menu(r), c),
                None => Out::Close,
            },
            Kind::Talk(_) => Out::SendClose(Intent::Goodbye),
            Kind::Trade { .. } => Out::SendClose(Intent::Trade(TradeAsk::Close)),
            Kind::Shop | Kind::Port(_) => Out::SendClose(Intent::Shop(ShopAsk::Exit)),
            Kind::Coven(_) => Out::SendClose(super::ask(PanelId::Coven, "Close", Vec::new())),
            Kind::Daedra(d) => daedra_out(d.key("Escape")),
            Kind::Spell(sp) => sp.escape(c.player),
            Kind::Bank(entry) if entry.is_some() => bank_act(entry, "cancel"),
            _ => Out::Close,
        }
    }

    fn wheel(&mut self, dy: f64, v: &View, c: &PCtx) {
        // The talk's topic list publishes its own end with its scroll hit.
        let topics_max = self.last.hits().into_iter().find_map(|(_, h)| match h {
            Hit::Talk(TalkRequest::ScrollTopics(m)) => Some(m),
            _ => None,
        });
        match &mut self.kind {
            Kind::Menu(d) => {
                // The menu's panes keep no length: a turn down stands only while it brings a new line into view.
                let old = d.scroll;
                let before = enhanced_menu::sheet(v, &live_menu(d, c.player));
                d.scroll = (old + dy).max(0.0);
                if dy > 0.0 && !shows_more(&before.words(), &enhanced_menu::sheet(v, &live_menu(d, c.player)).words()) {
                    d.scroll = old;
                }
            }
            Kind::Pack { tab, picked, scroll, sift } => {
                let icon = |_: &Item| None;
                let max = inventory::scroll_max(v, &pack(c.player, *tab, *picked, *scroll, sift, &icon));
                scroll[1] = (scroll[1] + dy).clamp(0.0, max[1]);
            }
            Kind::Trade { tab, picked, scroll } => {
                let icon = |_: &Item| None;
                let max = trade::scroll_max(v, &counter(c.player, *tab, *picked, *scroll, &icon));
                scroll[0] = (scroll[0] + dy).clamp(0.0, max[0]);
                scroll[1] = (scroll[1] + dy).clamp(0.0, max[1]);
            }
            Kind::Talk(ui) => ui.topics_scroll = (ui.topics_scroll + dy).clamp(0.0, topics_max.unwrap_or(0.0)),
            Kind::Port(at)
            | Kind::Coven(at)
            | Kind::Transport(at)
            | Kind::Purchase { at, .. }
            | Kind::Potion { at, recipes: None }
            | Kind::Maker { at, .. } => {
                let max = self.last.hits().into_iter().find_map(|(_, h)| match h {
                    Hit::Port(port::PortRequest::Scroll(m)) => Some(m),
                    _ => None,
                });
                *at = (*at + dy).clamp(0.0, max.unwrap_or(0.0));
            }
            Kind::Read(_) if dy != 0.0 => {
                self.act(Hit::Read(reader::BookRequest::Turn(dy.signum() as i32)), c);
            }
            Kind::LevelUp { scroll, .. } => *scroll = (*scroll + dy).max(0.0),
            _ => {}
        }
    }
}

fn menu_act(d: &mut MenuData, r: MenuRequest, skin: Skin, store: &Store) -> Result<Out, MenuRequest> {
    overhaul_cards(d, store);
    let s = &mut d.settings;
    match r {
        MenuRequest::UseLook { panel, option } if panel == "sound" => {
            let end = if option == "classic" { End::Classic } else { End::Enhanced };
            let writes = preset_writes(&sound_rows(store), end);
            let keys = sound_row_laws().map(|l| l.key.as_str());
            return Ok(Out::Prefs(keys.zip(writes).collect()));
        }
        MenuRequest::Go(s) => d.section = s,
        MenuRequest::Level(l) => d.home_level = l,
        MenuRequest::PauseTab(t) => d.pause_tab = t,
        MenuRequest::Sys(s) => d.sys = s,
        MenuRequest::Category(i) => {
            (s.category, s.scroll, d.scroll) = (i, 0.0, 0.0);
            pick_row(s, None);
        }
        // the Vendor page is its own window, through its door (vendorPage.js drawVendorPage)
        MenuRequest::JournalPage(id) if id == dfo_ui_enhanced::menu::enhanced_menu::VENDOR_PAGE_SECTIONS[0].0 => {
            let door = dfo_ui_enhanced::menu::enhanced_menu::VENDOR_DOOR;
            return Ok(Out::Send(Intent::Ui(UiAsk { screen: "door".into(), verb: door.into(), args: Vec::new() })));
        }
        MenuRequest::JournalPage(id) => d.journal.on = id,
        MenuRequest::ConfirmNo => d.confirm = None,
        MenuRequest::CloseSheet => s.sheet_open = false,
        MenuRequest::Inside => {}
        MenuRequest::Resume | MenuRequest::Outside => return Ok(Out::Close),
        MenuRequest::Browse { panel, delta } if panel == "ui" => {
            let n = Skin::ALL.len() as i32;
            let at = d.overhauls.ui_at.unwrap_or_else(|| Skin::ALL.iter().position(|s| *s == skin).unwrap_or(0));
            d.overhauls.ui_at = Some((at as i32 + delta).rem_euclid(n) as usize);
        }
        MenuRequest::SetSkin(s) => {
            d.overhauls.ui_at = None;
            return Ok(Out::Pref("UI/Skin", s.token().into()));
        }
        MenuRequest::SetPlusTheme(id) => return Ok(Out::Pref("UI/PlusTheme", id.into())),
        // The settings rows are the player's own store, never the world's.
        MenuRequest::Pick(key) => pick_row(s, Some(&key)),
        MenuRequest::Filter(id) => {
            s.filter = OPT_FILTERS.iter().position(|f| f.0 == id).unwrap_or(0);
            pick_row(s, None);
        }
        MenuRequest::SetSegment { key, at } if port_switch(&key).is_some() => {
            let k = port_switch(&key).expect("matched");
            return Ok(Out::Pref(k, (at == 1).to_string()));
        }
        MenuRequest::SetSegment { key, at } if key == "preset:graphics" => {
            let prefs = preset_prefs(at);
            return Ok(if prefs.is_empty() { Out::None } else { Out::Prefs(prefs) });
        }
        MenuRequest::SetSegment { key, at } if port_row(&key).is_some() => {
            let row = port_row(&key).expect("matched");
            return Ok(port_row_press(&row, Some(at), 0, store).unwrap_or(Out::None));
        }
        MenuRequest::Step { key, delta } if port_row(&key).is_some() => {
            let row = port_row(&key).expect("matched");
            return Ok(port_row_press(&row, None, delta, store).unwrap_or(Out::None));
        }
        MenuRequest::RowAct(ref k) if port_row(k).is_some() => {
            let row = port_row(k).expect("matched");
            return Ok(port_row_press(&row, None, 0, store).unwrap_or(Out::None));
        }
        MenuRequest::SetSegment { key, at } => return Ok(segment_pref(&key, at, store).map_or(Out::None, pref)),
        MenuRequest::Step { key, delta } => {
            let next = law(&key).and_then(|l| Some((l.key.as_str(), step_value(l, store.raw(l), delta, false)?)));
            return Ok(next.map_or(Out::None, pref));
        }
        MenuRequest::ResetAll | MenuRequest::RestoreTab => {
            let tab = (r == MenuRequest::RestoreTab).then_some(s.category);
            let (title, body, yes) = match tab {
                Some(_) => (RESTORE_TAB, "Every option on this tab goes back to its default.", "Restore"),
                None => (RESET_ALL, "Every option goes back to its default.", "Reset"),
            };
            d.confirm = Some(Confirm { title: title.into(), body: body.into(), yes: yes.into() });
        }
        MenuRequest::ConfirmYes
            if d.confirm.as_ref().is_some_and(|c| [RESET_ALL, RESTORE_TAB].contains(&&*c.title)) =>
        {
            let tab = (d.confirm.take().is_some_and(|c| c.title == RESTORE_TAB)).then_some(s.category);
            return Ok(Out::Prefs(defaults(tab)));
        }
        // shortcut: the other open rows (a row's own door) are the classic settings
        // screen's; upgrade as each row's own window comes.
        MenuRequest::Search => s.searching = true,
        // a row's own door: the Overhauls link is the menu's own page (settingsPane.js openRow 'link:overhauls')
        MenuRequest::RowAct(ref k) if k == "link:overhauls" => d.section = Section::Overhauls,
        // enhancedMenu.js featuresAllOff, featuresRestore: asked first, then every switch Off with what it was kept for
        // Restore, which brings each back and spends the keep
        MenuRequest::AllOff => {
            d.confirm = Some(Confirm {
                title: ALL_OFF.into(),
                body: "Every feature switch goes Off. Restore brings back what you had.".into(),
                yes: "All off".into(),
            })
        }
        MenuRequest::ConfirmYes if d.confirm.as_ref().is_some_and(|c| c.title == ALL_OFF) => {
            d.confirm = None;
            return Ok(Out::Prefs(all_off(store)));
        }
        MenuRequest::Restore => return Ok(Out::Prefs(restore(store))),
        MenuRequest::CategoryCard
        | MenuRequest::RowAct(_)
        | MenuRequest::UseLook { .. }
        | MenuRequest::PlusCursor(_)
        | MenuRequest::ItemHover(_)
        | MenuRequest::Crossbar(_) => return Ok(Out::Classic(Screen::Settings)),
        // The pause face's doors put their window up at once (src/ui/enhanced/enhancedMenu.js openTimers, openShop,
        // the post's envelope and the season's laurel) and still ask the world for its rows.
        // The timers' and shop's windows stand as Window::Other, drawn over it from their own rows.
        MenuRequest::OpenTimers | MenuRequest::OpenShop => {
            d.window = Some(enhanced_menu::Window::Other);
            return Err(r);
        }
        // the envelope's window up at once, looking in the mailbox until the world's rows come (enhancedPost.js)
        MenuRequest::Post(dfo_ui_enhanced::menu::enhanced_post::PostRequest::OpenWindow) => {
            use dfo_ui_enhanced::menu::enhanced_post::{PostBoxState, PostData};
            d.window = Some(enhanced_menu::Window::Post(PostData {
                state: PostBoxState::Unknown,
                post: Vec::new(),
                busy: false,
                claiming_all: false,
                opened: None,
                said: None,
                reports: Some(None),
                report: None,
                scroll: 0.0,
            }));
            return Err(r);
        }
        // enhancedReport.js: the post's report doors swap its pane for the form or the inbox, and Back steps out again;
        // the looks and the send still go to the world.
        MenuRequest::Post(ref q) if matches!(d.window, Some(enhanced_menu::Window::Post(_))) && report_pane(d, q) => {
            return Err(r);
        }
        MenuRequest::Season(dfo_ui_enhanced::menu::enhanced_season::SeasonRequest::Open) => {
            d.window = Some(enhanced_menu::Window::Season(season_now()));
            return Err(r);
        }
        MenuRequest::Season(dfo_ui_enhanced::menu::enhanced_season::SeasonRequest::Close)
        | MenuRequest::Post(dfo_ui_enhanced::menu::enhanced_post::PostRequest::Close) => {
            d.window = None;
            return Err(r);
        }
        r => return Err(r),
    }
    Ok(Out::None)
}

/// The season book as the clock alone says it (seasonBook.js seasonBookModel with no boards read): the realm's season,
/// and the Witches' Festival coming or on. The boards' standings and the seats' season are the world's.
fn season_now() -> dfo_ui_enhanced::menu::enhanced_season::SeasonData {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    season_at(now)
}

fn season_at(now: f64) -> dfo_ui_enhanced::menu::enhanced_season::SeasonData {
    season_from(now, &serde_json::json!({}))
}

/// The book from what the window reads (`src`: the boards and whether anyone is signed in), at `now`.
fn season_from(now: f64, src: &serde_json::Value) -> dfo_ui_enhanced::menu::enhanced_season::SeasonData {
    use dfo_ui_enhanced::menu::enhanced_season::{SeasonData, SeasonDoor, SeasonRow, SeasonSection};
    use serde_json::Value;
    let fest = dfo_trades::festival::festival_next(now).map(|f| (f.from_ms, f.to_ms));
    let open = dfo_trades::festival::festival_at(now).is_some();
    let mut src = src.clone();
    if let Some(o) = src.as_object_mut() {
        o.insert("now".into(), serde_json::json!(now));
    }
    let book = dfo_rulesc::systems::season_book::season_book_model(&src, fest, open);
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let sections = book.get("sections").and_then(Value::as_array).map(|all| {
        all.iter()
            .map(|x| {
                let at = x.get("at").and_then(Value::as_f64).unwrap_or(now);
                let rows = x.get("rows").and_then(Value::as_array).map(|r| r.as_slice()).unwrap_or(&[]);
                SeasonSection {
                    id: text(x, "id").unwrap_or_default(),
                    title: text(x, "title").unwrap_or_default(),
                    sub: text(x, "sub").unwrap_or_default(),
                    lead: text(x, "lead"),
                    foot: text(x, "foot"),
                    left_ms: at - now,
                    when: utc_words(at + local_offset_min(at) * 60_000.0),
                    opens: text(x, "atLabel").as_deref() == Some("opens"),
                    rows: rows
                        .iter()
                        .map(|r| SeasonRow {
                            id: text(r, "id").unwrap_or_default(),
                            name: text(r, "name").unwrap_or_default(),
                            standing: text(r, "standing"),
                            about: text(r, "about").unwrap_or_default(),
                            door: match text(r, "door").as_deref() {
                                Some("arena") => Some(SeasonDoor::Arena),
                                Some("spire") => Some(SeasonDoor::Spire),
                                _ => None,
                            },
                        })
                        .collect(),
                }
            })
            .collect()
    });
    SeasonData { sections, scroll: 0.0 }
}

/// A moment as "Sat 21 Nov 18:00", as UTC reads it; callers shift it into the player's zone first.
fn utc_words(ms: f64) -> String {
    let secs = (ms / 1000.0).floor() as i64;
    let (days, rest) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // days from 1970-01-01 to a civil date (Howard Hinnant's days_from_civil, inverted)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    const WEEK: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let wd = WEEK[days.rem_euclid(7) as usize];
    format!("{wd} {day} {} {:02}:{:02}", MONTHS[(month - 1) as usize], rest / 3600, (rest % 3600) / 60)
}

/// The post window from the service's answers (serverPost.js look, enhancedPost.js draw): the box's state and its
/// pieces, a piece read showing its body. Before the first answer the window keeps looking.
fn live_post(d: &mut MenuData, feed: &super::Feed) {
    use dfo_ui_enhanced::menu::enhanced_post::{PostBoxState, PostItem, PostPiece};
    use serde_json::Value;
    let (Some(enhanced_menu::Window::Post(p)), Some(ans)) = (&mut d.window, &feed.post_box) else { return };
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if ans.get("ok") != Some(&Value::Bool(true)) {
        p.state = match ans.get("error").and_then(Value::as_str) {
            Some("post-needs-account") => PostBoxState::Guest,
            Some("signed-out" | "no-session" | "unauthorized") => PostBoxState::SignedOut,
            _ => PostBoxState::Error,
        };
        return;
    }
    let data = ans.get("data").unwrap_or(ans);
    p.state = PostBoxState::Ready;
    let heads = data.get("post").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    p.post = heads
        .iter()
        .filter(|h| h.get("id").and_then(Value::as_str).is_some())
        .map(|h| PostPiece {
            id: text(h, "id"),
            subject: text(h, "subject"),
            from: text(h, "from"),
            day: h.get("sentAt").and_then(Value::as_f64).map(|s| day_words(s * 1000.0)).unwrap_or_default(),
            read: h.get("read") == Some(&Value::Bool(true))
                || feed.post_read.iter().any(|r| r.get("id") == h.get("id")),
            claimed: h.get("claimed") == Some(&Value::Bool(true)),
            item: h.get("item").filter(|i| i.is_object()).map(|i| PostItem {
                name: text(i, "name"),
                rarity: i.get("rarity").and_then(Value::as_str).map(str::to_string),
            }),
            ware: h.get("ware").and_then(Value::as_str).map(str::to_string),
            gift: h.get("gift").and_then(Value::as_str).map(|g| vec![g.to_string()]).unwrap_or_default(),
        })
        .collect();
    if let Some(r) = data.get("reports").filter(|r| r.is_object()) {
        p.reports = Some(Some(r.get("unread").and_then(Value::as_u64).unwrap_or(0) as u32));
    }
    if let Some(o) = &mut p.opened {
        if let Some(whole) = feed.post_read.iter().find(|r| r.get("id").and_then(Value::as_str) == Some(&o.id)) {
            o.body = whole.get("body").and_then(Value::as_str).map(str::to_string);
        }
    }
}

/// A day as "21 Nov" in the player's own zone (postDayText).
fn day_words(ms: f64) -> String {
    let w = utc_words(ms + local_offset_min(ms) * 60_000.0);
    w.split(' ').skip(1).take(2).collect::<Vec<_>>().join(" ")
}

/// A report door or a report pane's own press, carried out on the post window; false for any other press.
fn report_pane(d: &mut MenuData, q: &dfo_ui_enhanced::menu::enhanced_post::PostRequest) -> bool {
    use dfo_ui_enhanced::menu::enhanced_post::PostRequest as P;
    use dfo_ui_enhanced::menu::enhanced_report::{
        ComposeData, InboxData, ReportContext, ReportRequest as R, ReportView, Session, Which,
    };
    let Some(enhanced_menu::Window::Post(p)) = &mut d.window else { return false };
    match q {
        P::ReportDoor => {
            let build = option_env!("DFO_BUILD").unwrap_or(env!("CARGO_PKG_VERSION")).to_string();
            p.report = Some(ReportView::Compose(ComposeData {
                session: Session::In,
                kind: None,
                subject: String::new(),
                body: String::new(),
                focus: None,
                context: ReportContext { update: None, build: Some(build), app: Some("desktop".into()) },
                sending: false,
                mine: None,
                mine_error: false,
            }));
        }
        // a piece opened shows its body once read (the read itself goes to the service)
        P::Open(id) => {
            use dfo_ui_enhanced::menu::enhanced_post::Opened;
            p.opened = Some(Opened { id: id.clone(), body: None, failed: false });
        }
        P::Back if p.report.is_none() && p.opened.is_some() => p.opened = None,
        P::InboxDoor => {
            let inbox = InboxData { which: Which::Open, open_count: 0, rows: None, error: None, more: false };
            p.report = Some(ReportView::Inbox(inbox));
        }
        P::Report(R::Back) => {
            p.report = match p.report.take() {
                Some(ReportView::Reading(_)) => Some(ReportView::Inbox(InboxData {
                    which: Which::Open,
                    open_count: 0,
                    rows: None,
                    error: None,
                    more: false,
                })),
                _ => None,
            }
        }
        P::Report(R::Kind(k)) => match &mut p.report {
            Some(ReportView::Compose(c)) => c.kind = Some(*k),
            _ => return false,
        },
        P::Report(R::Tab(w)) => match &mut p.report {
            Some(ReportView::Inbox(i)) => (i.which, i.rows) = (*w, None),
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// The Sound card's rows this client keeps (src/systems/overhauls.js SOUND_ROWS): Enhanced sounds. Immersive Footsteps is a
/// mod's row, not in this client, so the presets leave it out.
fn sound_row_laws() -> impl Iterator<Item = &'static LawItem> {
    SOUND_ROWS.iter().filter_map(|r| law(&format!("feat:{r}"))).filter(|l| l.kind == "switch")
}

/// Each sound row's two ends (Off, its shipped default) and where the store has it.
fn sound_rows(store: &Store) -> Vec<RowEnds> {
    sound_row_laws()
        .map(|l| RowEnds {
            classic: "false".into(),
            enhanced: l.default.clone(),
            now: store.raw(l).to_owned(),
            forced: false,
        })
        .collect()
}

/// The Overhauls cards from the store: the Sound card's look in effect off its rows, and the Texture card's (no
/// texture pack loads in this client, so Classic is worn).
fn overhaul_cards(d: &mut MenuData, store: &Store) {
    d.overhauls.sound = sound_panel(&sound_rows(store));
    let worn = TextureState { classic_worn: true, ..TextureState::default() };
    d.overhauls.texture = texture_panel(&worn, d.overhauls.texture.at);
}

/// `after` shows a line `before` did not (counting repeats).
fn shows_more(before: &[&str], after: &[&str]) -> bool {
    let mut left = before.to_vec();
    after.iter().any(|w| match left.iter().position(|b| b == w) {
        Some(i) => {
            left.swap_remove(i);
            false
        }
        None => true,
    })
}

/// The menu's character marks from the live player (enhancedMenu.js profile mark and the Continue card): its name and
/// level, the build this client was made from, no unread post count until the post rows are on the wire.
// shortcut: the world clock, the save's place and play time are not on the seam; the sample's clock stands.
impl EnhPanel {
    /// shotsPane.js's `<img>`s: each kept thumbnail uploaded once a list, and the shot opened large.
    // shortcut: a list's textures are left to the UI atlas when the list changes (no free call on it); upgrade with one.
    fn upload_shots(&mut self, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let pics = &c.feed.shot_pictures;
        if self.shot_seen.as_ref().is_none_or(|s| !std::sync::Arc::ptr_eq(s, pics)) {
            self.shot_seen = Some(pics.clone());
            self.shot_tex.borrow_mut().clear();
        }
        let mut tex = self.shot_tex.borrow_mut();
        let mut put = |key: (u64, bool), png: &[u8]| {
            if tex.contains_key(&key) || png.is_empty() {
                return;
            }
            if let Ok(img) = super::decode_png_bytes(png) {
                let (w, h) = (img.width as f64, img.height as f64);
                tex.insert(key, (up(&img), w, h));
            }
        };
        for (id, thumb, full) in pics.iter() {
            put((*id, false), thumb);
            if self.shots.viewing == Some(*id) {
                put((*id, true), full);
            }
        }
    }
}

/// The menu shows its Screenshots section: the boot shell's, or the pause System page's.
fn shots_section(d: &MenuData) -> bool {
    d.section == Section::Screenshots
        || (d.mode == Mode::Pause && d.pause_tab == PauseTab::System && d.sys == Section::Screenshots)
}

fn live_menu(d: &MenuData, p: &Player) -> MenuData {
    let mut d = d.clone();
    let build = option_env!("DFO_BUILD").unwrap_or(env!("CARGO_PKG_VERSION")).to_string();
    (d.build, d.about.build, d.marks.post) = (build.clone(), build, None);
    if p.name.is_empty() {
        return d;
    }
    if d.pause_tab == PauseTab::Quests {
        d.journal = quest_journal(p, &d.journal.on);
    }
    // statsSections: the Vendor page follows the Stats tab's own (vendorPage.js VENDOR_PAGE_SECTIONS)
    if d.pause_tab == PauseTab::Stats {
        for (id, label) in dfo_ui_enhanced::menu::enhanced_menu::VENDOR_PAGE_SECTIONS {
            if !d.journal.rail.iter().any(|r| r.id == id) {
                let label = dfo_ui_enhanced::i18n::t(&format!("pause.stats.{id}"), label);
                d.journal.rail.push(JournalRow { id: id.into(), label, ..JournalRow::default() });
            }
        }
    }
    d.profile = Some(p.name.clone());
    if let Some(c) = d.cards.iter_mut().find(|c| !c.empty) {
        c.title = p.name.clone();
        c.meta = vec![format!("{} {}", p.race, p.class).trim().to_string()];
        c.stats = vec![("Level".into(), p.level.to_string())];
    }
    d
}

/// The Quests tab from the player's own log (enhancedMenu.js questRail): the active quests, then the archive, each page
/// its entries as the trail. A quest is named by its first entry, as the log carries no title.
fn quest_journal(p: &Player, on: &str) -> JournalData {
    let title = |q: &[String]| {
        let t = q.first().map(|l| l.trim()).unwrap_or("");
        let cut: String = t.chars().take(32).collect();
        if cut.len() < t.len() {
            format!("{}...", cut.trim_end())
        } else {
            cut
        }
    };
    let rows = p.quests.iter().map(|q| (q, false)).chain(p.finished.iter().map(|q| (q, true)));
    let rail: Vec<(JournalRow, &Vec<String>)> = rows
        .enumerate()
        .map(|(n, (q, done))| {
            let first_done = done && n == p.quests.len();
            let heading = if n == 0 && !done { Some("Active".into()) } else { first_done.then(|| "Archive".into()) };
            (JournalRow { id: format!("q{n}"), label: title(q), heading, done, timed: false }, q)
        })
        .collect();
    let Some((row, q)) = rail.iter().find(|(r, _)| r.id == on).or(rail.first()) else {
        return JournalData { detail: vec![Block::Note("No active quests.".into())], ..JournalData::default() };
    };
    let mut detail = vec![Block::Name(row.label.clone()), Block::Divider("The trail".into())];
    detail.extend(q.iter().map(|l| Block::Entry(l.clone())));
    let on = row.id.clone();
    JournalData { rail: rail.into_iter().map(|(r, _)| r).collect(), on, detail, doors: Vec::new() }
}

// ---- the enhanced Controls pane (src/ui/enhanced/enhancedControls.js) over the staged bindings ----

/// systems/inputActions.js ACTION_GROUPS, each action this client binds, with its row's words.
const ACTION_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "Movement",
        &[
            ("MoveForwards", "Move forwards"),
            ("MoveBackwards", "Move backwards"),
            ("MoveLeft", "Move left"),
            ("MoveRight", "Move right"),
            ("TurnLeft", "Turn left"),
            ("TurnRight", "Turn right"),
            ("LookUp", "Look up"),
            ("LookDown", "Look down"),
            ("CenterView", "Center the view"),
            ("Jump", "Jump"),
            ("Crouch", "Crouch and sneak"),
            ("Run", "Run"),
            ("Sneak", "Sneak (held, no crouch)"),
            ("FloatUp", "Float up (levitate, swim)"),
            ("FloatDown", "Float down (levitate, swim)"),
        ],
    ),
    (
        "Combat",
        &[("ReadyWeapon", "Ready or sheathe weapon"), ("SwingWeapon", "Swing weapon"), ("SwitchHand", "Switch hand")],
    ),
    (
        "Magic",
        &[
            ("CastSpell", "Spellbook"),
            ("RecastSpell", "Ready the last spell"),
            ("AbortSpell", "Drop the readied spell"),
            ("UseMagicItem", "Use magic item"),
        ],
    ),
    (
        "Interaction",
        &[
            ("ActivateCenterObject", "Activate (mouse)"),
            ("StealMode", "Steal mode"),
            ("GrabMode", "Grab mode"),
            ("InfoMode", "Info mode"),
            ("TalkMode", "Talk mode"),
            ("Transport", "Transport"),
            ("Rest", "Rest"),
        ],
    ),
    (
        "Windows",
        &[
            ("Escape", "Pause menu"),
            ("CharacterSheet", "Character sheet"),
            ("Inventory", "Inventory"),
            ("Status", "Status"),
            ("LogBook", "Quests"),
            ("NoteBook", "Notes"),
            ("AutoMap", "Map"),
            ("TravelMap", "Travel map"),
        ],
    ),
    ("Mouse", &[("ActivateCursor", "Free the mouse (offline) / open chat (online)")]),
];

/// The pane's rows from the staged bindings: each action's key in the dict shown, its clash, and whether it differs
/// from what is saved.
fn controls_data(
    st: &Staged,
    saved: &Bindings,
    armed: Option<&str>,
    prompt: Option<CtlPrompt>,
    notice: Option<String>,
) -> ControlsData {
    use dfo_ui::controls::{ControlsState, KeyTint};
    let shown = usize::from(!st.primary);
    let groups = ACTION_GROUPS
        .iter()
        .map(|(title, rows)| KeyGroup {
            title: title.to_string(),
            rows: rows
                .iter()
                .map(|(action, label)| {
                    let code = st.b.dicts[shown].keys.get(*action);
                    let was = saved.dicts[shown].keys.get(*action);
                    let clash = match st.tint(action) {
                        KeyTint::Internal => Clash::Dupe,
                        KeyTint::Cross => Clash::Cross,
                        KeyTint::Shared => Clash::Shared,
                        _ => Clash::None,
                    };
                    KeyRow {
                        action: action.to_string(),
                        label: label.to_string(),
                        key: code.map_or(String::new(), |c| button_text(c, true)),
                        unsaved: code != was,
                        clash,
                        subs: Vec::new(),
                    }
                })
                .collect(),
        })
        .collect();
    let owed = (0..2)
        .map(|d| {
            let (a, b) = (&st.b.dicts[d].keys, &saved.dicts[d].keys);
            a.iter().filter(|(k, v)| b.get(*k) != Some(*v)).count() + b.keys().filter(|k| !a.contains_key(*k)).count()
        })
        .sum::<usize>() as u32;
    ControlsData {
        using_primary: st.primary,
        armed: armed.map(str::to_string),
        prompt,
        owed,
        notice,
        dupes_ok: st.dupes_ok(),
        groups,
        fixed: Vec::new(),
        scroll: 0.0,
    }
}

use crate::bindings::{button_text, Bindings, Staged};
use dfo_ui_enhanced::menu::enhanced_controls::{
    Answer as CtlAnswer, Clash, ControlsData, ControlsRequest, Holder, KeyGroup, KeyRow, Prompt as CtlPrompt,
};

/// The Controls pane's state while it is open: the staged bindings, the row waiting for a key, the question asked and
/// the key it is about, and the saved note.
struct Ctl {
    st: Staged,
    armed: Option<String>,
    prompt: Option<CtlPrompt>,
    asked: Option<(String, String)>,
    notice: Option<String>,
}

impl Ctl {
    fn new(b: &Bindings) -> Ctl {
        Ctl { st: Staged::new(b), armed: None, prompt: None, asked: None, notice: None }
    }

    /// A key pressed while a row waits (enhancedControls.js onKey): bound, or asked about when another row holds it.
    fn key(&mut self, code: &str) {
        let Some(action) = self.armed.take() else { return };
        let others = self.st.others(&action, code);
        if others.is_empty() {
            self.st.bind(&action, code);
            return;
        }
        let holders: Vec<Holder> =
            others.iter().map(|a| Holder { action: a.clone(), primary: self.st.primary }).collect();
        let rows = vec![
            format!("{} is already bound to {}.", button_text(code, true), others.join(", ")),
            format!("Move it to {action}?"),
        ];
        self.prompt = Some(CtlPrompt::Replace {
            action: action.clone(),
            holders,
            using_primary: self.st.primary,
            rows,
            can_share: true,
        });
        self.asked = Some((action, code.to_string()));
    }

    /// A press on the pane; the bindings to keep on Confirm.
    fn act(&mut self, r: ControlsRequest, saved: &Bindings) -> Option<Bindings> {
        self.notice = None;
        match r {
            ControlsRequest::Arm(a) => self.armed = Some(a),
            ControlsRequest::Clear(a) => self.st.remove(&a),
            ControlsRequest::SwitchDict => self.st.primary = !self.st.primary,
            ControlsRequest::Defaults => self.prompt = Some(CtlPrompt::Defaults),
            ControlsRequest::Confirm => {
                if !dfo_ui::controls::ControlsState::dupes_ok(&self.st) {
                    self.notice = Some(dfo_ui_enhanced::menu::enhanced_controls::MULTIPLE_ASSIGNMENTS.into());
                    return None;
                }
                self.notice = Some("Your controls are saved.".into());
                return Some(self.st.b.clone());
            }
            ControlsRequest::Answer(a) => {
                let asked = self.asked.take();
                match (self.prompt.take(), a, asked) {
                    (Some(CtlPrompt::Defaults), CtlAnswer::Yes, _) => {
                        let primary = self.st.primary;
                        self.st = Staged::new(&saved.reset_defaults());
                        self.st.primary = primary;
                    }
                    (Some(CtlPrompt::Replace { .. }), CtlAnswer::Yes, Some((act, code))) => {
                        self.st.replace(&act, &code)
                    }
                    (Some(CtlPrompt::Replace { .. }), CtlAnswer::Share, Some((act, code))) => {
                        self.st.share(&act, &code)
                    }
                    _ => {}
                }
            }
        }
        None
    }
}

/// enhancedMenu.js prefRow's switches (`!!getPref(key)`, off unless set), by their settings row, and the store key
/// each is kept under.
const PORT_SWITCHES: [(&str, &str); 11] = [
    ("port:padCursorAssist", "Prefs/padCursorAssist"),
    ("port:touchAnalogStick", "Prefs/touchAnalogStick"),
    ("port:touchGyroLook", "Prefs/touchGyroLook"),
    ("port:touchHaptics", "Prefs/touchHaptics"),
    ("port:touchFullscreen", "Prefs/touchFullscreen"),
    ("port:shopHidden", "Prefs/shopHidden"),
    ("port:standingAll", "Prefs/standingAll"),
    ("port:showFps", "Prefs/showFps"),
    ("port:skipStartVideo", "Prefs/skipStartVideo"),
    ("port:autoUpdates", "Prefs/autoUpdates"),
    ("port:reducedMotion", "Prefs/reducedMotion"),
];

/// The store key of a port switch's row, None for any other row.
fn port_switch(item: &str) -> Option<&'static str> {
    PORT_SWITCHES.iter().find(|(i, _)| *i == item).map(|(_, k)| *k)
}

/// enhancedMenu.js's other port rows: a choice among values (a bar up to four, else stepped through), a number
/// stepped in its range, or a press. Each is kept in the player's own store.
enum PortRow {
    Choice {
        key: &'static str,
        default: &'static str,
        choices: &'static [(&'static str, &'static str)],
    },
    Number {
        key: &'static str,
        default: f64,
        min: f64,
        max: f64,
        step: f64,
        pct: bool,
    },
    /// A press that sets `key` to `value` (Reset UI clears the layout).
    Act {
        label: &'static str,
        key: &'static str,
        value: &'static str,
    },
}

const TOUCH_ACTIONS: [(&str, &str); 20] = [
    ("none", "None"),
    ("Jump", "Jump"),
    ("ReadyWeapon", "Ready or sheathe weapon"),
    ("Attack", "Attack"),
    ("Interact", "Interact (the use key)"),
    ("CastSpell", "Spellbook"),
    ("RecastSpell", "Ready the last spell"),
    ("UseMagicItem", "Use magic item"),
    ("Crouch", "Crouch and sneak"),
    ("Run", "Run"),
    ("AutoRun", "Auto run"),
    ("SwitchHand", "Switch hand"),
    ("Rest", "Rest"),
    ("Inventory", "Inventory"),
    ("CharacterSheet", "Character sheet"),
    ("AutoMap", "Map"),
    ("TravelMap", "Travel map"),
    ("LogBook", "Journal"),
    ("Transport", "Transport"),
    ("WeaponTechnique", "Weapon technique (hold to aim)"),
];

/// localeCatalog.js's languages (each with its locales/ folder), by their English names.
const LANGUAGES: [(&str, &str); 27] = [
    ("en", "English"),
    ("bg", "Bulgarian"),
    ("zh-Hans", "Chinese (Simplified)"),
    ("zh-Hant", "Chinese (Traditional)"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("nl", "Dutch"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("de", "German"),
    ("el", "Greek"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("nb", "Norwegian"),
    ("pl", "Polish"),
    ("pt-BR", "Portuguese (Brazil)"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("es", "Spanish"),
    ("sv", "Swedish"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("vi", "Vietnamese"),
    ("qps-ploc", "Pseudo-locale (testing)"),
];

const OFF_ON: [(&str, &str); 2] = [("false", "Off"), ("true", "On")];
const CHAT_LANGS: [(&str, &str); 16] = [
    ("", "Off"),
    ("en", "English"),
    ("de", "Deutsch"),
    ("fr", "Fran\u{e7}ais"),
    ("es", "Espa\u{f1}ol"),
    ("pt", "Portugu\u{ea}s"),
    ("it", "Italiano"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("ru", "Russian"),
    ("fi", "Suomi"),
    ("sv", "Svenska"),
    ("tr", "T\u{fc}rk\u{e7}e"),
    ("ja", "Japanese"),
    ("zh", "Chinese"),
    ("ko", "Korean"),
];

/// A card's rows (enhancedMenu.js peerSpritesCard, nightSoundsCard): the card, the row's key, its name, its control.
fn card_rows(card: &str) -> Vec<(&'static str, &'static str, &'static str, PortRow)> {
    use PortRow::Choice;
    let on = |key, name, default| ("", key, name, Choice { key, default, choices: &OFF_ON });
    let rows = match card {
        "card:peerSprites" => vec![
            on("Prefs/peerClassSprites", "Animated sprite", "true"),
            on("Prefs/peerAttackSounds", "Attack sounds", "true"),
            on("Prefs/peerFootsteps", "Footstep sounds", "true"),
            (
                "",
                "Prefs/peerRange",
                "Draw distance",
                Choice {
                    key: "Prefs/peerRange",
                    default: "300",
                    choices: &[("150", "150 m"), ("300", "300 m"), ("600", "600 m"), ("0", "Everyone")],
                },
            ),
            (
                "",
                "Prefs/yardRange",
                "Yard decorations",
                Choice {
                    key: "Prefs/yardRange",
                    default: "300",
                    choices: &[("0", "Off"), ("75", "75 m"), ("150", "150 m"), ("300", "300 m")],
                },
            ),
            (
                "",
                "Prefs/gateCrowd",
                "Players shown at once",
                Choice {
                    key: "Prefs/gateCrowd",
                    default: "0",
                    choices: &[("0", "Everyone"), ("12", "Nearest 12"), ("24", "Nearest 24")],
                },
            ),
            on("Prefs/acceptStrangerSpells", "Spells from strangers", "true"),
            on("Prefs/restWithParty", "Rest with my party", "true"),
            on("Prefs/showToTravellers", "Show me to travelers in my region", "true"),
            (
                "",
                "Prefs/chatLang",
                "Language channel",
                Choice { key: "Prefs/chatLang", default: "", choices: &CHAT_LANGS },
            ),
            on("Prefs/chatTrade", "Trade channel", "false"),
            on("Prefs/chatLfg", "LFG channel", "false"),
        ],
        "card:nightSounds" => {
            vec![on("Prefs/nightCrickets", "Crickets", "true"), on("Prefs/distantHowl", "Distant howl", "true")]
        }
        _ => Vec::new(),
    };
    rows.into_iter().map(|(_, k, n, r)| (card_of(k), k, n, r)).collect()
}

fn card_of(key: &str) -> &'static str {
    if key.ends_with("nightCrickets") || key.ends_with("distantHowl") {
        "card:nightSounds"
    } else {
        "card:peerSprites"
    }
}

/// A card's row by its key.
fn card_row(key: &str) -> Option<(&'static str, &'static str, &'static str, PortRow)> {
    card_rows(card_of(key)).into_iter().find(|r| r.1 == key)
}

/// systems/graphicsPresets.js: each preset's rows and its Steady shadows.
const PRESETS: [(&str, [&str; 7], &str); 4] = [
    ("Low", ["3", "0.25", "lo", "off", "simple", "off", "off"], "false"),
    ("Medium", ["4", "0.5", "lo", "default", "simple", "wet", "rooms"], "true"),
    ("High", ["5", "1", "default", "default", "full", "full", "full"], "true"),
    ("Ultra", ["6", "1", "hi", "max", "full", "full", "full"], "true"),
];
/// PRESET_ROWS, by their settings rows, and PRESET_PARTS's one.
const PRESET_ROWS: [&str; 7] = [
    "feat:land-view-distance",
    "feat:grass",
    "feat:cloud-quality",
    "feat:ground-sharpness",
    "feat:water-quality",
    "feat:wet-world",
    "feat:real-windows",
];
const STEADY_SHADOWS: &str = "pref:steadyShadows";

fn same_value(a: &str, b: &str) -> bool {
    a == b || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if x == y)
}

/// presetNow: the preset every row stands at, or None (Custom).
fn preset_now(store: &Store) -> Option<usize> {
    PRESETS.iter().position(|(_, vals, steady)| {
        PRESET_ROWS.iter().zip(vals).all(|(i, v)| law(i).is_some_and(|l| same_value(store.raw(l), v)))
            && store.get(STEADY_SHADOWS, "true") == *steady
    })
}

/// applyGraphicsPreset: each of the preset's rows and its part written.
fn preset_prefs(at: usize) -> Vec<(&'static str, String)> {
    let Some((_, vals, steady)) = PRESETS.get(at) else { return Vec::new() };
    let mut out: Vec<(&'static str, String)> =
        PRESET_ROWS.iter().zip(vals).filter_map(|(i, v)| Some((law(i)?.key.as_str(), (*v).to_string()))).collect();
    out.push((STEADY_SHADOWS, (*steady).to_string()));
    out
}

/// enhancedMenu.js's own word keys for its port rows' names (`t('menu.hud.scale', ...)`).
fn port_word(item: &str) -> Option<&'static str> {
    Some(match item {
        "port:language" => "settings.language.name",
        "port:hudScale" => "menu.hud.scale",
        "port:monsterVolume" => "menu.audio.monsterVolume",
        "port:companionVolume" => "menu.audio.companionVolume",
        "port:horseVolume" => "menu.audio.horseVolume",
        "port:animalVolume" => "menu.audio.animalVolume",
        "port:foeBarStyle" => "menu.hud.foeBar",
        "port:hudLock" => "menu.hud.lock",
        "port:hudBars" => "menu.hud.splitBars",
        "port:hudReset" => "menu.hud.reset",
        "port:showFps" => "menu.hud.fps",
        "port:shopHidden" => "menu.shop.hide",
        "port:reducedMotion" => "menu.spire.motion.name",
        "port:dangerPalette" => "menu.spire.palette.name",
        "port:telegraphFill" => "menu.spire.fill.name",
        "port:peerSpellShake" => "menu.motion.peerShake.name",
        "port:graphicsBackend" => "menu.video.backend",
        "port:touchLookSensitivity" => "menu.touch.look",
        "port:touchAnalogStick" => "menu.touch.analog",
        "port:touchStickAnchor" => "menu.touch.stick",
        "port:touchGyroLook" => "menu.touch.gyro",
        "port:touchGyroSensitivity" => "menu.touch.gyroSensitivity",
        "port:touchHaptics" => "menu.touch.haptics",
        "port:touchFullscreen" => "menu.touch.fullscreen",
        _ => return None,
    })
}

/// The rows an item stands for: a card's or the mods index's several, the preset's bar, else its own.
fn setting_rows(item: &str, store: &Store) -> Vec<SettingRow> {
    let row = |key: &str, name: &str, value: RowValue, locked: bool| SettingRow {
        key: key.into(),
        name: name.into(),
        note: None,
        kinds: vec![RowKind::Enhanced],
        value,
        locked,
        picked: false,
    };
    match item {
        "preset:graphics" => {
            let mut labels: Vec<String> = PRESETS.iter().map(|p| p.0.to_string()).collect();
            let at = preset_now(store).unwrap_or_else(|| {
                labels.push("Custom".into());
                PRESETS.len()
            });
            vec![row(item, "Graphics preset", RowValue::Bar { labels, at }, false)]
        }
        "card:peerSprites" | "card:nightSounds" => {
            card_rows(item).into_iter().map(|(_, k, n, r)| row(k, n, port_row_value(&r, store), false)).collect()
        }
        // the player's own Morrowind data and texture packs are read from their files, which this client does not
        "card:morrowind" | "card:packs" => {
            let name = if item == "card:morrowind" { "Morrowind data" } else { "Texture packs" };
            vec![row(item, name, RowValue::Value("not here".into()), true)]
        }
        // modsIndexRows: every mod's row
        "mods-index" => {
            let all = CATEGORIES.iter().flat_map(|t| t.sections.iter().flat_map(|s| s.items.iter()));
            all.filter(|i| i.starts_with("feat:mod-")).filter_map(|i| setting_row(i, store)).collect()
        }
        _ => setting_row(item, store).into_iter().collect(),
    }
}

fn port_row(item: &str) -> Option<PortRow> {
    use PortRow::*;
    let vol = |key| Number { key, default: 1.0, min: 0.0, max: 1.0, step: 0.05, pct: true };
    let sens = |key| Number { key, default: 1.0, min: 0.25, max: 4.0, step: 0.25, pct: false };
    Some(match item {
        "port:hudScale" => Number { key: "Prefs/hudScale", default: 1.0, min: 0.5, max: 2.0, step: 0.05, pct: false },
        "port:mapScale" => Choice {
            key: "Prefs/mapScale",
            default: "auto",
            choices: &[
                ("auto", "Auto"),
                ("0.75", "0.75\u{d7}"),
                ("1", "1.00\u{d7}"),
                ("1.25", "1.25\u{d7}"),
                ("1.5", "1.50\u{d7}"),
                ("1.75", "1.75\u{d7}"),
                ("2", "2.00\u{d7}"),
            ],
        },
        "port:monsterVolume" => vol("Prefs/monsterVolume"),
        "port:companionVolume" => vol("Prefs/companionVolume"),
        "port:horseVolume" => vol("Prefs/horseVolume"),
        "port:animalVolume" => vol("Prefs/animalVolume"),
        "port:touchLookSensitivity" => sens("Prefs/touchLookSensitivity"),
        "port:touchGyroSensitivity" => sens("Prefs/touchGyroSensitivity"),
        "port:touchStickAnchor" => Choice {
            key: "Prefs/touchStickAnchor",
            default: "float",
            choices: &[("float", "Floating"), ("fixed", "Fixed")],
        },
        "port:foeBarStyle" => {
            Choice { key: "Prefs/foeBarStyle", default: "bar", choices: &[("bar", "Bar"), ("blade", "Blade")] }
        }
        // the HUD editor's own keys (hudedit.rs), so the rows move what it reads
        "port:hudLock" => {
            Choice { key: hudedit::LOCKED, default: "True", choices: &[("False", "Off"), ("True", "On")] }
        }
        "port:hudBars" => {
            Choice { key: hudedit::SPLIT, default: "False", choices: &[("False", "Off"), ("True", "On")] }
        }
        "port:hudReset" => Act { label: "Reset", key: hudedit::LAYOUT, value: "{}" },
        "port:graphicsBackend" => Choice {
            key: "Prefs/graphicsBackend",
            default: "default",
            choices: &[("default", "Direct3D 11"), ("vulkan", "Vulkan")],
        },
        "port:dangerPalette" => Choice {
            key: "Prefs/dangerPalette",
            default: "standard",
            choices: &[
                ("standard", "Standard"),
                ("contrast", "High contrast"),
                ("deutan", "Deutan-Protan"),
                ("tritan", "Tritan"),
            ],
        },
        "port:telegraphFill" => Choice {
            key: "Prefs/telegraphFill",
            default: "1",
            choices: &[("1", "100%"), ("0.85", "85%"), ("0.7", "70%"), ("0.5", "50%")],
        },
        "port:peerSpellShake" => Choice {
            key: "Prefs/peerSpellShake",
            default: "1",
            choices: &[("1", "Full"), ("0.5", "Half"), ("0", "Off")],
        },
        "port:techniqueMotion" => Choice {
            key: "Prefs/techniqueMotion",
            default: "1",
            choices: &[("1", "Full"), ("0.75", "75%"), ("0.5", "Half"), ("0.25", "Low"), ("0", "Off")],
        },
        "port:touchButton1" => Choice { key: "Prefs/touchButton1", default: "Jump", choices: &TOUCH_ACTIONS },
        "port:touchButton2" => Choice { key: "Prefs/touchButton2", default: "ReadyWeapon", choices: &TOUCH_ACTIONS },
        "port:touchButton3" => Choice { key: "Prefs/touchButton3", default: "Interact", choices: &TOUCH_ACTIONS },
        "port:language" => Choice { key: "Prefs/language", default: "en", choices: &LANGUAGES },
        _ => return card_row(item).map(|c| c.3),
    })
}

/// enhancedHud.js enhancedHudScale: the HUD's scale off the store, 0.5 to 2, 1 for anything else.
pub fn hud_scale_of(store: &Store) -> f64 {
    number_now(1.0, 0.5, 2.0, "Prefs/hudScale", store)
}

/// A 0..1 volume row off the store (monsterVolume.js and kin): 1 when unset.
pub fn volume_of(store: &Store, key: &str) -> f64 {
    dfo_audio::ears::shelf_volume(store.get(key, "").parse::<f64>().ok())
}

/// Where a choice row stands: the stored value's place, the default's for anything else.
fn choice_at(key: &str, default: &str, choices: &[(&str, &str)], store: &Store) -> usize {
    let now = store.get(key, default);
    // a number kept as `0.50` is the `0.5` choice
    let same = |a: &str, b: &str| a == b || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if x == y);
    let place = |v: &str| choices.iter().position(|c| same(c.0, v));
    place(now).or_else(|| place(default)).unwrap_or(0)
}

fn number_now(default: f64, min: f64, max: f64, key: &str, store: &Store) -> f64 {
    store.get(key, "").parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(default).clamp(min, max)
}

/// A port row's control as it stands.
fn port_row_value(r: &PortRow, store: &Store) -> RowValue {
    match r {
        PortRow::Choice { key, default, choices } => {
            let at = choice_at(key, default, choices, store);
            if choices.len() <= 4 {
                RowValue::Bar { labels: choices.iter().map(|c| c.1.to_string()).collect(), at }
            } else {
                RowValue::Step(choices[at].1.to_string())
            }
        }
        PortRow::Number { key, default, min, max, pct, .. } => {
            let n = number_now(*default, *min, *max, key, store);
            RowValue::Step(if *pct { format!("{}%", (n * 100.0).round()) } else { format!("{n:.2}\u{d7}") })
        }
        PortRow::Act { label, .. } => RowValue::Action((*label).into()),
    }
}

/// A press on a port row: a bar's segment, a step either way, or its act. The store write, if it moves.
fn port_row_press(r: &PortRow, segment: Option<usize>, delta: i32, store: &Store) -> Option<Out> {
    match r {
        PortRow::Choice { key, default, choices } => {
            let now = choice_at(key, default, choices, store);
            let to = match segment {
                Some(at) => at,
                None => (now as i64 + i64::from(delta.signum())).clamp(0, choices.len() as i64 - 1) as usize,
            };
            (to != now && to < choices.len()).then(|| Out::Pref(key, choices[to].0.into()))
        }
        PortRow::Number { key, default, min, max, step, .. } => {
            let now = number_now(*default, *min, *max, key, store);
            let next = ((now + f64::from(delta) * step).clamp(*min, *max) * 100.0).round() / 100.0;
            (next != now).then(|| Out::Pref(key, next.to_string()))
        }
        PortRow::Act { key, value, .. } => Some(Out::Pref(key, (*value).into())),
    }
}

const ALL_OFF: &str = "Turn Everything Off";
/// FEATURES_RESTORE_PREF: what All off turned off, by row, for Restore.
const RESTORE_KEEP: &str = "UI/FeaturesRestore";

/// Every row's switch to Off (allOffPlan: a two-state row standing On), and the keep that remembers each one's value.
fn all_off(store: &Store) -> Vec<(&'static str, String)> {
    let mut keep: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(store.get(RESTORE_KEEP, "{}")).unwrap_or_default();
    let mut out = Vec::new();
    let items = CATEGORIES.iter().flat_map(|t| t.sections.iter().flat_map(|s| s.items.iter()));
    for i in items {
        let Some(l) = law(i).filter(|l| l.kind == "switch") else { continue };
        let raw = store.raw(l);
        let Some((labels, at)) = segments(l, raw) else { continue };
        let Some(off) = labels.iter().position(|w| w == "Off").filter(|o| *o != at) else { continue };
        if let Some(w) = segment_pref(i, off, store) {
            keep.entry(l.key.clone()).or_insert_with(|| serde_json::json!(raw));
            out.push(w);
        }
    }
    if !keep.is_empty() {
        out.push((RESTORE_KEEP, serde_json::Value::Object(keep).to_string()));
    }
    out
}

/// Restore: each kept row back to the value it had, and the keep spent.
fn restore(store: &Store) -> Vec<(&'static str, String)> {
    let keep: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(store.get(RESTORE_KEEP, "{}")).unwrap_or_default();
    let items = CATEGORIES.iter().flat_map(|t| t.sections.iter().flat_map(|s| s.items.iter()));
    let mut out: Vec<(&'static str, String)> = items
        .filter_map(|i| law(i))
        .filter_map(|l| Some((l.key.as_str(), keep.get(&l.key)?.as_str()?.to_string())))
        .collect();
    out.push((RESTORE_KEEP, "{}".into()));
    out
}

const RESET_ALL: &str = "Reset Everything";
const RESTORE_TAB: &str = "Restore Tab Defaults";

fn pref((key, value): (&'static str, String)) -> Out {
    Out::Pref(key, value)
}

/// Mark the picked row (its help fills the side pane), or none.
fn pick_row(s: &mut SettingsData, key: Option<&str>) {
    for r in s.sections.iter_mut().flat_map(|s| s.rows.iter_mut()) {
        r.picked = Some(r.key.as_str()) == key;
    }
}

/// Every row of one tab (or of all) back to its default.
fn defaults(tab: Option<usize>) -> Vec<(&'static str, String)> {
    let tabs = CATEGORIES.iter().enumerate().filter(|(n, _)| tab.is_none_or(|t| t == *n));
    let items = tabs.flat_map(|(_, t)| t.sections.iter().flat_map(|s| s.items.iter()));
    items.filter_map(|i| law(i)).filter(|l| l.kind != "open").map(|l| (l.key.as_str(), l.default.clone())).collect()
}

/// The words a row's bar reads, and which it stands at; None for a row with no bar.
fn segments(l: &LawItem, raw: &str) -> Option<(Vec<String>, usize)> {
    let labels: Vec<String> = match l.kind.as_str() {
        "switch" => vec!["Off".into(), "On".into()],
        "enum" if l.words.is_empty() => l.values.clone(),
        "enum" => l.words.clone(),
        _ => return None,
    };
    let now = format_value(l, raw);
    let at = labels.iter().position(|w| *w == now).unwrap_or(0);
    Some((labels, at))
}

/// The stored value a press on segment `at` of row `item` sets (src/ui/settings/settingsLaw.js's encode), when it moves.
fn segment_pref(item: &str, at: usize, store: &Store) -> Option<(&'static str, String)> {
    let l = law(item)?;
    let raw = store.raw(l);
    let (labels, now) = segments(l, raw)?;
    if at == now || at >= labels.len() {
        return None;
    }
    let value = match l.kind.as_str() {
        "switch" => step_value(l, raw, 1, false)?,
        _ if l.encode == "index" => at.to_string(),
        _ => l.values.get(at)?.clone(),
    };
    Some((l.key.as_str(), value))
}

/// One settings row from the law and the store: its kind tags by its source, its control by the law's kind.
fn setting_row(item: &str, store: &Store) -> Option<SettingRow> {
    let l = law(item)?;
    let raw = store.raw(l);
    let kinds = match item.split_once(':').map(|p| p.0) {
        Some("feat" | "port") => vec![RowKind::Enhanced],
        Some("mod") => vec![RowKind::Mod],
        None if item.contains('/') => vec![RowKind::Classic],
        _ => Vec::new(),
    };
    let port = port_switch(item);
    let (value, locked) = match (segments(l, raw), l.kind.as_str()) {
        (Some((labels, at)), _) => (RowValue::Bar { labels, at }, false),
        // enhancedMenu.js prefRow: a port switch, Off or On, in the player's own store
        (None, "open") if port.is_some() => {
            let on = port.is_some_and(|k| store.get(k, "false") == "true");
            (RowValue::Bar { labels: vec!["Off".into(), "On".into()], at: usize::from(on) }, false)
        }
        (None, "open") if port_row(item).is_some() => (port_row_value(&port_row(item).expect("matched"), store), false),
        (None, "number") => (RowValue::Step(format_value(l, raw)), false),
        (None, "colour" | "text") => (RowValue::Value(format_value(l, raw)), false),
        (None, "open") => (RowValue::Action("Open".into()), false),
        _ => (RowValue::Value(if l.readout.is_empty() { "not here".into() } else { l.readout.clone() }), true),
    };
    let name = match port_word(item) {
        Some(k) => dfo_ui_enhanced::i18n::t(k, &store.label(item)),
        None => store.label(item),
    };
    Some(SettingRow { key: item.into(), name, note: None, kinds, value, locked, picked: false })
}

/// The Settings screen from the player's store (src/ui/settings/settingsMap.js's tabs, src/ui/settings/settingsLaw.js's words), keeping the tab, the
/// filter and the picked row.
fn bind_settings(s: &mut SettingsData, store: &Store) {
    let picked = s.sections.iter().flat_map(|s| &s.rows).find(|r| r.picked).map(|r| r.key.clone());
    let changed = |i: &str| law(i).is_some_and(|l| l.kind != "open" && store.raw(l) != l.default);
    let filter = OPT_FILTERS.get(s.filter).map_or("all", |f| f.0);
    let shown = |r: &SettingRow| match filter {
        "all" => true,
        "changed" => changed(&r.key),
        "enhanced" => r.kinds.contains(&RowKind::Enhanced),
        "mod" => r.kinds.contains(&RowKind::Mod),
        _ => r.kinds.contains(&RowKind::Classic),
    };
    s.categories = CATEGORIES
        .iter()
        .map(|t| (t.id.into(), t.title.into(), t.sections.iter().map(|s| s.items.len() as u32).sum()))
        .collect();
    s.category = s.category.min(CATEGORIES.len() - 1);
    let tab = &CATEGORIES[s.category];
    // a search reads every tab: a row is shown when its name holds the words typed (settingsPane.js search)
    let q = s.query.trim().to_lowercase();
    let found = |r: &SettingRow| q.is_empty() || r.name.to_lowercase().contains(&q);
    let tabs: Vec<_> = if q.is_empty() { vec![tab] } else { CATEGORIES.iter().collect() };
    s.sections = tabs
        .into_iter()
        .flat_map(|t| t.sections.iter().map(move |sec| (t, sec)))
        .map(|(t, sec)| SettingsSection {
            title: if q.is_empty() { sec.title.into() } else { format!("{} - {}", t.title, sec.title) },
            rows: sec.items.iter().flat_map(|i| setting_rows(i, store)).filter(|r| shown(r) && found(r)).collect(),
        })
        .filter(|sec| !sec.rows.is_empty())
        .collect();
    let all = CATEGORIES.iter().flat_map(|t| t.sections.iter().flat_map(|s| s.items.iter()));
    s.changed = all.filter(|i| changed(i)).count() as u32;
    pick_row(s, picked.as_deref());
    s.detail = match picked.as_deref().filter(|k| law(k).is_some()) {
        Some(k) => Detail::Help { title: store.label(k), lines: vec![store.help(k)] },
        None => {
            let items = || tab.sections.iter().flat_map(|s| s.items.iter());
            let options = items().count() as u32;
            Detail::Category {
                title: tab.title.into(),
                options,
                changed: items().filter(|i| changed(i)).count() as u32,
            }
        }
    };
}

impl Panel for EnhPanel {
    fn id(&self) -> PanelId {
        self.id
    }

    fn world_screen(&self) -> Option<Screen> {
        self.twin_screen()
    }

    fn quick_act(&mut self, x: f64, y: f64, c: &PCtx) -> Option<Out> {
        let Kind::Pack { picked, .. } = &mut self.kind else { return None };
        let Some(Hit::Pack(InventoryRequest::Pick { id, .. })) = self.last.hit_at(x, y) else { return None };
        let item = c.player.items.iter().find(|i| i.id == id)?;
        *picked = None;
        Some(Out::Send(primary_act(item)))
    }

    // plusPad's cycleTab: the first visible strip with two or more tabs turns from its lit tab, wrapping.
    fn cycle_tab(&mut self, dir: i32, c: &PCtx) -> Option<Out> {
        let hits: Vec<Hit> = self.last.hits().into_iter().map(|(_, h)| h).collect();
        let strips: [Vec<(&Hit, bool)>; 2] =
            [0, 1].map(|s| hits.iter().filter_map(|h| tab_of(&self.kind, s, h).map(|on| (h, on))).collect());
        let tabs = strips.iter().find(|t| t.len() > 1)?;
        let at = tabs.iter().position(|(_, on)| *on).unwrap_or(0) as i32;
        let next = tabs[(at + dir).rem_euclid(tabs.len() as i32) as usize].0.clone();
        Some(self.act(next, c))
    }

    fn twin(&self) -> Option<Screen> {
        match self.kind {
            _ if self.id != PanelId::Enhanced => None,
            Kind::Menu(_) => Some(Screen::Pause),
            Kind::Pack { .. } => Some(Screen::Inventory),
            Kind::Sheet(_) => Some(Screen::Sheet),
            Kind::Book { .. } => Some(Screen::Spellbook),
            Kind::Shot(_) => None,
            _ => self.twin_screen(),
        }
    }

    fn targets(&self) -> Vec<[f64; 4]> {
        self.last.hits().into_iter().map(|(r, _)| [r.x, r.y, r.w, r.h]).collect()
    }

    fn frame(&mut self, _dt: f64, c: &PCtx) -> Out {
        match &mut self.kind {
            Kind::Spell(sp) => {
                if sp.tick(c.player, c.vitals.magicka.1) {
                    Out::None
                } else {
                    Out::Close
                }
            }
            _ => Out::None,
        }
    }

    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        if let (Kind::Pack { sift, .. }, PEv::Key { code, ch, .. }) = (&mut self.kind, ev) {
            if sift.typing {
                type_filter(sift, code, ch);
                return Out::None;
            }
            if sift.open.is_some() && code == "Escape" {
                sift.open = None;
                return Out::None;
            }
        }
        if let (Some(ctl), PEv::Key { code, .. }) = (self.ctl.as_mut(), ev) {
            if ctl.armed.is_some() {
                ctl.key(code);
                return Out::None;
            }
        }
        if let (Kind::Spell(sp), PEv::Key { code, ch, .. }) = (&mut self.kind, ev) {
            if let Some(out) = sp.key(code, ch, c.player) {
                return out;
            }
            if let super::enh_spell::Face::Pick(d) = sp.face() {
                return match picker::key(code, &d) {
                    Some(r) => sp.pick(r, c.player),
                    None => Out::None,
                };
            }
        }
        // the ledger's amount field takes whole numbers; Enter runs it (BankWindow's key_down)
        if let (Kind::Bank(entry @ Some(_)), PEv::Key { code, ch, .. }) = (&mut self.kind, ev) {
            match (code, ch) {
                ("Enter" | "NumpadEnter", _) => return bank_act(entry, "confirm"),
                ("Escape", _) => return bank_act(entry, "cancel"),
                ("Backspace", _) => {
                    if let Some((_, t)) = entry.as_mut() {
                        t.pop();
                    }
                    return Out::None;
                }
                (_, Some(d)) if d.is_ascii_digit() => {
                    if let Some((_, t)) = entry.as_mut().filter(|(_, t)| t.len() < 9) {
                        t.push(d);
                    }
                    return Out::None;
                }
                _ => return Out::None,
            }
        }
        if let (Kind::Pick(d), PEv::Key { code, .. }) = (&self.kind, ev) {
            return match picker::key(code, d) {
                Some(r) => self.act(Hit::Pick(r), c),
                None => Out::None,
            };
        }
        if let (Kind::Read(_), PEv::Key { code, .. }) = (&self.kind, ev) {
            return match reader::book_key(code) {
                Some(r) => self.act(Hit::Read(r), c),
                None => Out::None,
            };
        }
        if let (Kind::LevelUp { focus, ribbon_at, scroll }, PEv::Key { code, .. }, Some(l)) =
            (&self.kind, &ev, c.player.level_up.as_ref())
        {
            if let Some(r) = level_up::key(code, &level_frame(c.player, l, *focus, *ribbon_at, *scroll)) {
                return self.act(Hit::Level(r), c);
            }
        }
        // a right press on a star takes a point back (levelUpView.js)
        if let (Kind::LevelUp { .. }, PEv::Down { x, y, right: true, .. }) = (&self.kind, &ev) {
            if let Some(r) = self.last.hit_at(*x, *y).and_then(|h| match h {
                Hit::Level(r) => level_up::right_press(&r),
                _ => None,
            }) {
                return self.act(Hit::Level(r), c);
            }
        }
        if let (Kind::Menu(d), PEv::Key { code, ch, .. }) = (&mut self.kind, ev) {
            if d.settings.searching {
                type_search(&mut d.settings, code, ch);
                return Out::None;
            }
        }
        match ev {
            PEv::Key { code: "Escape", .. } => self.back(c),
            PEv::Key { own: true, .. } => self.back(c),
            PEv::Move { x, y, .. } => {
                (self.pointer.x, self.pointer.y) = (x, y);
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => {
                (self.pointer.x, self.pointer.y, self.pointer.down) = (x, y, true);
                match self.last.hit_at(x, y) {
                    Some(h) => self.act(h, c),
                    None => Out::None,
                }
            }
            PEv::Up { .. } | PEv::Lost => {
                self.pointer.down = false;
                Out::None
            }
            PEv::Wheel { dy, .. } => {
                if let Some(art) = c.enh {
                    let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
                    self.wheel(dy, &v, c);
                }
                Out::None
            }
            _ => Out::None,
        }
    }

    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(art) = c.enh else { return };
        if matches!(&self.kind, Kind::Menu(d) if shots_section(d)) {
            self.upload_shots(c, up);
        }
        // wareArt.js: each ware's picture, drawn once and kept by its id
        if let Some(Over::Shop(x)) = self.over.as_mut() {
            for w in x.carousel.iter_mut().chain(x.panels.iter_mut()).filter(|w| w.art.is_none()) {
                w.art = match self.ware_tex.get(&w.id) {
                    Some(t) => *t,
                    None => {
                        let t = super::enh_shop::ware_art(&w.id, 96).map(|img| up(&img));
                        self.ware_tex.insert(w.id.clone(), t);
                        t
                    }
                };
            }
        }
        if let Kind::Menu(d) = &mut self.kind {
            bind_settings(&mut d.settings, c.store);
            if let Some(ctl) = &self.ctl {
                let scroll = d.settings.controls.as_ref().map_or(0.0, |x| x.scroll);
                let data =
                    controls_data(&ctl.st, c.bindings, ctl.armed.as_deref(), ctl.prompt.clone(), ctl.notice.clone());
                d.settings.controls = Some(ControlsData { scroll, ..data });
            }
        }
        if matches!(self.kind, Kind::Shop) {
            for name in ["talk", "treasure", "anvil", "back"] {
                if !self.glyphs.contains_key(name) {
                    // the button's ink, as the JS's mask takes the text's colour
                    if let Some(img) = merchant_panel::glyph_image(name, [0xc9, 0xbb, 0xa1]) {
                        self.glyphs.insert(name, up(&img));
                    }
                }
            }
        }
        let v = View { pointer: self.pointer, ..View::new(c.w, c.h, c.dress, art.fonts(c.dress)) };
        self.last = self.build(&v, c, art);
        self.last.draw(&art.kit(c.dress), art.fonts(c.dress), q);
    }
}

/// enhancedPorts.js `guild`: the hall's popup as the world holds it (guildServiceWindow.js's rows).
// shortcut: no rank's needs or way back (`rankNeeds`, `wayBack`) and no hall title: the world sends neither yet.
fn hall_port(p: &Player) -> Option<port::PortView> {
    let Some(ShopKind::Hall { member, service, reforge, lift, heal_curse, .. }) = p.shop.as_ref().map(|s| &s.kind)
    else {
        return None;
    };
    let w = ports::GuildState {
        member: *member,
        service: service.clone(),
        reforge: *reforge,
        lift: *lift,
        heal_curse: *heal_curse,
        ..ports::GuildState::default()
    };
    Some(ports::guild(&w))
}

/// The guild spec's acts as the popup's presses.
fn hall_act(a: &str) -> Option<ShopAsk> {
    Some(match a {
        "join" => ShopAsk::Join,
        "talk" => ShopAsk::Talk,
        "service" => ShopAsk::Service,
        "healCurse" => ShopAsk::HealCurse,
        "reforge" => ShopAsk::Reforge,
        "lift" => ShopAsk::Lift,
        "exit" => ShopAsk::Exit,
        _ => return None,
    })
}

/// levelUpView.js's model under Enhanced (`levelUpModel`) from the world's rollout: the crown, the rows as the rules
/// placed them, the pool, the health line and the ribbon.
fn level_frame(
    p: &Player,
    l: &dfo_intent::LevelUp,
    focus: usize,
    ribbon_at: usize,
    scroll: f64,
) -> level_up::LevelUpFrame {
    let lv = |k: &str| l.vitals.iter().find(|v| v.0 == k).map(|v| v.1.clone());
    let health = lv("Health").and_then(|h| h.split("(+").nth(1)?.trim_end_matches(')').parse().ok());
    let rows = l
        .rows
        .iter()
        .map(|r| level_up::StatRow {
            label: r.label.clone(),
            base: r.value - r.delta,
            value: r.value,
            live: r.live,
            delta: r.delta,
            cost: 1,
            can_raise: r.can_raise,
            can_lower: r.can_lower,
            ..level_up::StatRow::default()
        })
        .collect();
    level_up::LevelUpFrame {
        lane: "classic".into(),
        crown: level_up::Crown {
            name: p.name.clone(),
            race: p.race.clone(),
            career: p.class.clone(),
            lane: "classic".into(),
            from: p.level.max(0) as u32,
            to: p.level.max(0) as u32 + 1,
            health,
            view_only: false,
        },
        pool: l.pool,
        pool_label: "Points to spend".into(),
        rows,
        focus,
        can_ascend: l.pool == 0 || l.all_maxed,
        ribbon: l
            .ribbon
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let f = l.ribbon_facts.get(i);
                level_up::RibbonSkill {
                    name: n.clone(),
                    value: f.map_or(0, |f| f.0),
                    risen: f.is_some_and(|f| f.1),
                    group: f.map_or_else(String::new, |f| f.2.clone()),
                    ..Default::default()
                }
            })
            .collect(),
        progress: l.progress.as_ref().map_or_else(level_up::Progress::default, |(label, now, max, cap)| {
            level_up::Progress { label: label.clone(), now: *now, max: *max, cap: *cap, carried: 0 }
        }),
        ribbon_at,
        blurb_scroll: scroll,
        ..level_up::LevelUpFrame::default()
    }
}

/// One piece as a row: its name, picture, stack, weight and the condition facts the row shows.
fn line(i: &Item, icon: &dyn Fn(&Item) -> Option<(Art, dfo_ui::itemicon::Cut)>) -> ItemLine {
    // the body's gender moves no word here (only an artifact's picture archive)
    let (material, word, wear) = crate::itemart::facts(i, false);
    ItemLine {
        id: i.id,
        name: i.name.clone(),
        icon: icon(i).map(|a| a.0.tex),
        icon_cut: icon(i).map(|a| a.1),
        stack: (i.stack > 1).then_some(i.stack),
        weight: i.weight as f64,
        material,
        word,
        wear,
        ..ItemLine::default()
    }
}

/// The enhanced pack's nine pages (src/ui/packPages.js `PACK_PAGES`).
const PACK_PAGES: [&str; 9] =
    ["Weapons", "Armor", "Clothing", "Magic", "Potions", "Ingredients", "Books", "Valuables", "Misc"];

/// A piece's page: the world's own when it sends one, else from the classic tab and the look (`pageOf`'s main split).
// shortcut: no potion, book or valuable split without the world's page; upgrade when every live item carries `page`.
fn page_of(i: &Item) -> usize {
    let group = i.look.as_ref().map(|l| l.group);
    let derived = match i.tab {
        0 if group == Some(2) => 1,
        0 => 0,
        1 => 3,
        2 if matches!(group, Some(0) | Some(1)) => 2,
        3 => 5,
        _ => 8,
    };
    i.page.map_or(derived, |p| (p as usize).min(PACK_PAGES.len() - 1))
}

/// The worn map's panels that wear a body part's armour badge, in `Player::armour`'s order (BODY_PARTS: head, right
/// arm, left arm, chest, hands, legs, feet).
const PART_PANELS: [&str; 7] = ["head", "rarm", "larm", "chestarmor", "hands", "legarmor", "feet"];

/// A piece the body can wear: one the paper doll draws, or one on the Weapons & Armor or Magic Items page.
// shortcut: Item carries no equip slot for a carried piece; upgrade when the world sends one (localPrimaryAct reads it).
fn wearable(i: &Item) -> bool {
    i.look.is_some() || i.tab <= 1
}

/// `localPrimaryAct` as the pad's X takes it: a worn piece comes off, a wearable one goes on, anything else is used.
/// Whether a hit is a tab of strip `strip` (0: the window's own tabs, 1: the settings rail), and whether it is lit.
fn tab_of(kind: &Kind, strip: u8, h: &Hit) -> Option<bool> {
    match (kind, strip, h) {
        (Kind::Pack { tab, .. }, 0, Hit::Pack(InventoryRequest::Tab(t))) => Some(t == tab),
        (Kind::Trade { tab, .. }, 0, Hit::Trade(TradeRequest::Tab(t))) => Some(t == tab),
        (Kind::Sheet(at), 0, Hit::Sheet(SheetRequest::Section(s))) => Some(*s == at.section),
        (Kind::Menu(d), 0, Hit::Menu(MenuRequest::PauseTab(t))) => Some(*t == d.pause_tab),
        (Kind::Menu(_), 1, Hit::Menu(MenuRequest::CategoryCard)) => Some(true),
        (Kind::Menu(_), 1, Hit::Menu(MenuRequest::Category(_))) => Some(false),
        _ => None,
    }
}

fn primary_act(i: &Item) -> Intent {
    match (i.worn.is_some(), wearable(i)) {
        (true, _) => Intent::Unequip { item: i.id },
        (false, true) => Intent::Equip { item: i.id },
        _ => Intent::UseItem { item: i.id },
    }
}

/// A key while the loot filter's search has the caret (`search.oninput`/`onkeydown`): a letter is typed (at most 40),
/// Backspace takes one back, Back clears the field and then leaves it, Enter leaves it.
/// The settings search's typing: a key types into it, Backspace takes one back, Escape clears it (then leaves),
/// Enter or Tab leaves it.
fn type_search(s: &mut SettingsData, code: &str, ch: Option<char>) {
    match code {
        "Backspace" => {
            s.query.pop();
        }
        "Escape" if !s.query.is_empty() => s.query.clear(),
        "Escape" | "Enter" | "NumpadEnter" | "Tab" => s.searching = false,
        _ => {
            if let Some(ch) = ch.filter(|c| !c.is_control()) {
                if s.query.chars().count() < 40 {
                    s.query.push(ch);
                }
            }
        }
    }
    s.scroll = 0.0;
}

fn type_filter(sift: &mut Sift, code: &str, ch: Option<char>) {
    match code {
        "Backspace" => {
            sift.f.query.pop();
        }
        "Escape" if !sift.f.query.is_empty() => sift.f.query.clear(),
        "Escape" | "Enter" | "NumpadEnter" | "Tab" => sift.typing = false,
        _ => {
            if let Some(ch) = ch.filter(|c| !c.is_control()) {
                if sift.f.query.chars().count() < 40 {
                    sift.f.query.push(ch);
                }
            }
        }
    }
}

/// What the loot filter reads of the world's pile: each piece's page, tier (Common until the world says) and metal.
fn loot_rows(p: &Player) -> Vec<FilterRow> {
    let items = p.loot.as_ref().map_or(&[][..], |l| &l.items[..]);
    items
        .iter()
        .map(|i| {
            let (material, _, _) = crate::itemart::facts(i, false);
            let armed = i.look.as_ref().is_some_and(|l| l.group == 2 || l.group == 3);
            FilterRow {
                page: STORE_FILTERS[2 + page_of(i)].0,
                material_item: i.material_item,
                rarity: RARITY_ORDER.iter().find(|(id, _)| *id == i.rarity).map_or("common", |(id, _)| id),
                metal: material.filter(|m| armed && MATERIAL_ORDER.contains(&m.as_str())).unwrap_or_default(),
                name: i.name.clone(),
            }
        })
        .collect()
}

/// The pack from the world's items: the page's pieces, the worn map's panels and the shelf by each piece's slot, the
/// picked piece's card with the acts the classic pack offers.
fn pack(
    p: &Player,
    tab: usize,
    picked: Option<u64>,
    scroll: [f64; 2],
    sift: &Sift,
    icon: &dyn Fn(&Item) -> Option<(Art, dfo_ui::itemicon::Cut)>,
) -> InventoryData {
    let label = |slot: u8| SLOT_MAP.iter().find(|m| m.0 == slot as i32).map(|m| m.3);
    let mut panels: Vec<(&'static str, WornPanel)> = Vec::new();
    let mut shelf: Vec<(&'static str, [Option<ItemLine>; 2])> = Vec::new();
    for i in p.items.iter().filter(|i| i.worn.is_some()) {
        let slot = i.look.as_ref().map_or(i.worn.unwrap_or(0) as i32, |l| l.slot);
        let Some(l) = SLOT_MAP.iter().find(|m| m.0 == slot).map(|m| m.3).or_else(|| label(i.worn.unwrap_or(0))) else {
            continue;
        };
        let family = WORN_FAMILIES.iter().find(|f| f.slots.contains(&l));
        let key =
            family.map(|f| f.pair.and_then(|ps| ps.iter().find(|h| h.2.contains(&l)).map(|h| h.0)).unwrap_or(f.id));
        match key {
            Some(k) => panels.push((k, WornPanel { top: Some(line(i, icon)), held: 1, ..WornPanel::default() })),
            None => match shelf.iter_mut().find(|(s, _)| *s == l) {
                Some((_, pair)) => pair[1] = Some(line(i, icon)),
                None => shelf.push((l, [Some(line(i, icon)), None])),
            },
        }
    }
    let carried: Vec<&Item> = p.items.iter().filter(|i| i.worn.is_none()).collect();
    let page: Vec<ItemLine> = carried.iter().filter(|i| page_of(i) == tab).map(|i| line(i, icon)).collect();
    // every part's number, on its panel whether it is worn or bare
    if let Some(parts) = p.armour {
        for (key, v) in PART_PANELS.iter().zip(parts) {
            match panels.iter_mut().find(|(k, _)| k == key) {
                Some((_, panel)) => panel.armour = Some(v.to_string()),
                None => panels.push((key, WornPanel { armour: Some(v.to_string()), ..WornPanel::default() })),
            }
        }
    }
    // a loot window the world opened: its pile beside the pack, taken from with the pack's own requests
    let rows = loot_rows(p);
    let shown = filter_store(&rows, &sift.f);
    let remote = p.loot.as_ref().map(|l| RemoteSide {
        kind: RemoteKind::Container,
        title: l.title.clone(),
        items: shown.iter().map(|&n| line(&l.items[n], icon)).collect(),
        weight: l.items.iter().map(|i| i.weight as f64).sum(),
        capacity: None,
        pile: Vec::new(),
        wagon: None,
        bag: None,
        sort: false,
        vault: false,
        filter: Some(sift.f.query.clone()),
        none_match: shown.is_empty() && !l.items.is_empty(),
        menus: store_menus(&rows, &sift.f, true),
        menu_open: sift.open,
        typing: sift.typing,
    });
    let card = picked.and_then(|id| p.items.iter().find(|i| i.id == id)).map(|i| {
        let acts: &[(&str, ItemAct)] = if i.worn.is_some() {
            &[("Take off", ItemAct::TakeOff), ("Use", ItemAct::Use)]
        } else if wearable(i) {
            &[("Wear", ItemAct::Wear), ("Use", ItemAct::Use), ("Drop", ItemAct::Drop)]
        } else {
            &[("Use", ItemAct::Use), ("Drop", ItemAct::Drop)]
        };
        let acts = acts
            .iter()
            .enumerate()
            .map(|(n, (l, a))| CardAct { label: l.to_string(), act: *a, primary: n == 0, on: false, disabled: false })
            .collect();
        let stats = vec![("Weight".into(), format!("{:.2} kg", i.weight))];
        (
            i.id,
            Side::Local,
            ItemCard { line: line(i, icon), big: icon(i).map(|a| a.0.tex), stats, acts, ..ItemCard::default() },
        )
    });
    InventoryData {
        owner: Some(p.name.clone()),
        open: p.loot.is_none(),
        tabs: PACK_PAGES
            .iter()
            .enumerate()
            .map(|(n, l)| (l.to_string(), carried.iter().filter(|i| page_of(i) == n).count()))
            .collect(),
        tab,
        page,
        marks: Vec::new(),
        panels,
        shelf,
        lantern: None,
        mount: None,
        cart: None,
        using_wagon: false,
        cape_shown: true,
        doll: None,
        carry: (crate::screens::carried_kg(p).floor() as i64, p.encumbrance.1 as i64),
        gold: p.gold.max(0) as u64,
        count: p.items.len(),
        picked: card,
        remote,
        notice: None,
        salvage: None,
        codex: true,
        batch: false,
        gold_button: p.gold > 0,
        gold_entry: None,
        armour: p.armour_figure.map(|f| format!("{f:.1}")),
        bag_door: false,
        asking: None,
        scroll,
    }
}

const ATTRIBUTES: [&str; 8] =
    ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];
const SKILL_PAGES: [(&str, bool); 4] = [("Primary", true), ("Major", true), ("Minor", true), ("Miscellaneous", false)];

/// The character sheet from the world's player and vitals.
fn sheet_model(p: &Player, hud: &dfo_intent::Hud) -> SheetModel {
    let pair = |(a, b): (f32, f32)| (a.round() as i64, b.round() as i64);
    SheetModel {
        name: p.name.clone(),
        race: p.race.clone(),
        career: p.class.clone(),
        level: p.level.max(0) as u32,
        gold: p.gold.max(0) as u64,
        health: pair(hud.health),
        fatigue: pair(hud.fatigue),
        magicka: pair(hud.magicka),
        encumbrance: (p.encumbrance.0 as i64, p.encumbrance.1 as i64),
        attributes: ATTRIBUTES.iter().zip(p.stats).map(|(n, (live, _))| (n.to_string(), live as i64)).collect(),
        specials: Vec::new(),
        groups: SKILL_PAGES
            .iter()
            .enumerate()
            .map(|(n, (name, career))| SkillGroup {
                name: name.to_string(),
                career: *career,
                skills: p
                    .skills
                    .iter()
                    .filter(|s| s.page as usize == n + 1)
                    .map(|s| SkillRow {
                        name: s.name.clone(),
                        text: s.value.to_string(),
                        base: s.value as f64,
                        mastered: false,
                        tick: String::new(),
                    })
                    .collect(),
            })
            .collect(),
        mentor: None,
        arena: None,
        hand_to_hand: None,
        master: None,
        growth: 0,
    }
}

const TARGETS: [&str; 5] = ["Caster only", "By touch", "Single target at range", "Area around caster", "Area at range"];
const ELEMENTS: [&str; 5] = ["Fire", "Cold", "Poison", "Shock", "Magic"];

/// The spellbook from the world's spells, with their ICON00I0 pictures.
fn book(p: &Player, picked: usize, art: &ShotArt) -> BookData {
    let rows = p
        .spells
        .iter()
        .map(|s| SpellRow {
            name: s.name.clone(),
            cost: s.cost as i64,
            effects: s
                .effects
                .iter()
                .map(|(g, sub)| EffectRow { group: g.clone(), subgroup: sub.clone(), parts: Vec::new() })
                .collect(),
            target: TARGETS.get(s.target as usize).map(|t| t.to_string()),
            element: ELEMENTS.get(s.element as usize).map(|e| e.to_string()),
            icon: s.icon as usize,
            initials: dfo_ui_enhanced::play::hotbar::spell_initials(&s.name),
            ..SpellRow::default()
        })
        .collect();
    BookData { rows, picked, icons: art.spells.clone(), ..BookData::default() }
}

/// The open talk as the panel's model: the lines said, the answers as topics.
struct Talking<'a>(&'a dfo_intent::Talk);

impl TalkState for Talking<'_> {
    fn conversation(&self) -> Vec<TalkLine> {
        self.0.lines.iter().map(|l| TalkLine { text: l.clone(), question: false }).collect()
    }
    fn conversation_selected(&self) -> i32 {
        -1
    }
    fn copied(&self, _: usize) -> bool {
        false
    }
    fn talk_option(&self) -> String {
        String::new()
    }
    fn last_category(&self) -> String {
        String::new()
    }
    /// The answers stand as one list of their own (`work`), else the hint to choose.
    fn topic_mode(&self) -> String {
        (if self.0.options.is_empty() { "none" } else { "work" }).into()
    }
    fn npc_name(&self) -> String {
        String::new()
    }
    fn regard(&self) -> Option<talk_panel::Regard> {
        None
    }
    fn tone(&self) -> usize {
        1
    }
    fn question(&self) -> String {
        String::new()
    }
    fn topics(&self) -> Vec<String> {
        self.0.options.clone()
    }
    fn selected(&self) -> i32 {
        -1
    }
}

/// The trade counter from the world's trade: the pack's page on the left, the wares or the basket on the right.
fn counter(
    p: &Player,
    tab: usize,
    picked: Option<(u64, bool)>,
    scroll: [f64; 2],
    icon: &dyn Fn(&Item) -> Option<(Art, dfo_ui::itemicon::Cut)>,
) -> TradeData {
    let t = p.trade.clone().unwrap_or_default();
    let row = |i: &Item| TradeRow { line: line(i, icon), price: i.price.map(|p| p as f64), repair: None };
    let mode = match t.mode {
        TradeKind::Buy => trade::Mode::Buy,
        TradeKind::Sell => trade::Mode::Sell,
        TradeKind::SellMagic => trade::Mode::SellMagic,
        TradeKind::Repair => trade::Mode::Repair,
        TradeKind::Identify => trade::Mode::Identify,
    };
    let mut remote: Vec<TradeRow> = t.remote.iter().map(row).collect();
    for (r, label) in remote.iter_mut().zip(&t.repair) {
        r.repair = Some((label.clone(), false));
    }
    let detail = picked.and_then(|(id, rem)| {
        let list = if rem { &t.remote } else { &p.items };
        let i = list.iter().find(|i| i.id == id)?;
        let side = if rem { trade::Side::Remote } else { trade::Side::Local };
        Some((
            id,
            side,
            trade::Detail { line: line(i, icon), bits: format!("{:.2} kg", i.weight), ..Default::default() },
        ))
    });
    TradeData {
        shop: t.title.clone(),
        mode,
        grid: false,
        tab,
        local: p.items.iter().filter(|i| i.worn.is_none() && i.tab as usize == tab).map(row).collect(),
        remote,
        selected: detail,
        lot: t.cost as f64,
        gold: p.gold as f64,
        steal: None,
        junk: 0,
        action: (mode.label().into(), !t.remote.is_empty()),
        boxed: (!t.offer.is_empty()).then(|| (t.offer.clone(), false)),
        scroll,
    }
}

/// The shopkeeper's panel and each press's ask, from the world's shop (the classic popups' rows).
fn shop(p: &Player, glyphs: &HashMap<&'static str, TexId>) -> (MerchantData, Vec<ShopAsk>) {
    let Some(s) = &p.shop else { return (MerchantData { title: String::new(), buttons: Vec::new() }, Vec::new()) };
    let mut rows: Vec<(String, ShopAsk)> = match &s.kind {
        ShopKind::Merchant { service } => {
            vec![("Talk".into(), ShopAsk::Talk), (service.clone(), ShopAsk::Service)]
        }
        ShopKind::Repair => {
            vec![
                ("Repair item".into(), ShopAsk::Repair),
                ("Talk".into(), ShopAsk::Talk),
                ("Sell".into(), ShopAsk::Sell),
            ]
        }
        ShopKind::Hall { .. } => vec![("Talk".into(), ShopAsk::Talk)],
    };
    rows.extend(s.portal.iter().map(|l| (l.clone(), ShopAsk::Portal)));
    rows.extend(s.wardrobe.iter().map(|l| (l.clone(), ShopAsk::Wardrobe)));
    rows.push(("Exit".into(), ShopAsk::Exit));
    // merchantRepairDoor.js / merchantServiceDoor.js: the panel's own titles, and the repair press's words ("Repair item")
    // that MERCHANT_ICONS keys its anvil on.
    let title = match s.kind {
        ShopKind::Repair => "Repair Shop",
        _ => "Merchant",
    };
    // MERCHANT_ICONS: each press its picture
    let icon = |l: &str| merchant_panel::icon_of(l, None).and_then(|n| glyphs.get(n).copied());
    let buttons = rows.iter().map(|(l, _)| MerchantButton { label: l.clone(), icon: icon(l) }).collect();
    (MerchantData { title: title.into(), buttons }, rows.into_iter().map(|(_, a)| a).collect())
}

/// Item pictures by TEXTURE key, as the classic screens hold them.
pub type Icons = HashMap<crate::itemart::IconKey, Option<(Art, dfo_ui::itemicon::Cut)>>;

/// enhancedPorts.js `potionMaker`'s state from the classic window's view: the cells carry their pictures and counts.
// shortcut: the tiles go unlabelled as the classic cells carry no names, name them once the potion feed does
fn potion_state(w: &dfo_ui_panes::classic::potion::PotionView) -> ports::PotionState {
    let ware = |c: &dfo_ui::inventory::ItemCell| ports::Ware {
        name: String::new(),
        icon: c.icon.map(|a| a.tex),
        count: c.stack,
    };
    ports::PotionState {
        gold: w.gold.to_string(),
        recipe: (!w.name.is_empty()).then(|| w.name.clone()),
        ingredients: w.ingredients.iter().map(ware).collect(),
        cauldron: w.cauldron.iter().map(ware).collect(),
    }
}

/// enhancedPorts.js `itemMaker`'s state from the classic window's: its labels, the tab's pieces and the two lists.
// shortcut: the pieces go unlabelled and unmarked as the classic cells carry no names or ids, fill both once they do
fn maker_state(m: &dyn dfo_ui_desk::itemmaker::ItemMakerState, tab: usize) -> ports::ItemMakerState {
    use dfo_ui_desk::itemmaker::TAB_PAGES;
    let ware = |c: &dfo_ui::inventory::ItemCell| ports::Ware {
        name: String::new(),
        icon: c.icon.map(|a| a.tex),
        count: c.stack,
    };
    let rows = |rs: Vec<dfo_ui_desk::itemmaker::EnchantRow>| {
        rs.into_iter()
            .map(|e| ports::EnchantRow {
                name: e.name,
                secondary: e.secondary.unwrap_or_default(),
                forced: e.forced,
                kept: false,
            })
            .collect()
    };
    let l = m.labels();
    ports::ItemMakerState {
        gold: l.available_gold,
        gold_cost: l.gold_cost,
        points: l.enchantment_cost,
        tab,
        items: m.items(TAB_PAGES[tab.min(TAB_PAGES.len() - 1)]).iter().map(ware).collect(),
        on: None,
        selected: m.selected().as_ref().map(ware),
        item_name: l.item_name,
        keeps_name: false,
        powers: rows(m.powers()),
        side_effects: rows(m.side_effects()),
    }
}

/// A daedra's act as its door's ask: an answer stays up for the reply, a close shuts the window.
fn daedra_out(a: Option<dfo_ui_cards::daedra::DaedraAct>) -> Out {
    use dfo_ui_cards::daedra::DaedraAct;
    let door = crate::screens::mounted::DAEDRA_DOOR;
    match a {
        Some(DaedraAct::Answer(yes)) => Out::Send(crate::panels::ask_named(door, "Answer", vec![yes.to_string()])),
        Some(DaedraAct::Close) => Out::SendClose(crate::panels::ask_named(door, "Close", Vec::new())),
        None => Out::None,
    }
}

/// enhancedPorts.js `bank`'s state from the classic ledger's faces and its open field.
// shortcut: no city, region, other banks or Silver (offline faces), add them when the ledger feed carries them
fn bank_state(b: &dfo_ui_panes::classic::bank::BankView, entry: Option<&(BankTxn, String)>) -> ports::BankState {
    let field = |t: BankTxn| match t {
        BankTxn::DepositGold => ports::BankEntry::Deposit,
        BankTxn::WithdrawGold => ports::BankEntry::Withdraw,
        BankTxn::WithdrawLetter => ports::BankEntry::Letter,
        BankTxn::RepayLoan => ports::BankEntry::Repay,
        BankTxn::BorrowLoan => ports::BankEntry::Borrow,
        BankTxn::None => ports::BankEntry::Other,
    };
    ports::BankState {
        account_label: "Account balance".into(),
        account: b.account.clone(),
        inventory: b.inventory.clone(),
        loan_due: b.loan_due.clone(),
        loan_by: b.loan_by.clone(),
        refused: if b.has_loan { Vec::new() } else { vec!["loanRepay".into()] },
        entry: entry.map(|(t, typed)| (field(*t), typed.clone())),
        ..ports::BankState::default()
    }
}

/// bank.js's presses as BankWindow asks them: an amount press opens the field, Confirm commits a whole amount of at
/// least one, the other presses go out as the window's buttons.
fn bank_act(entry: &mut Option<(BankTxn, String)>, a: &str) -> Out {
    use dfo_ui_panes::classic::bank::BankButton as B;
    let id = PanelId::BankLedger;
    let opens = match a {
        "depositGold" => Some(BankTxn::DepositGold),
        "withdrawGold" => Some(BankTxn::WithdrawGold),
        "withdrawLetter" => Some(BankTxn::WithdrawLetter),
        "loanRepay" => Some(BankTxn::RepayLoan),
        _ => None,
    };
    if let Some(t) = opens.filter(|_| entry.is_none()) {
        *entry = Some((t, String::new()));
        return Out::None;
    }
    let button = match a {
        "depositLetters" => Some(B::DepositLetters),
        "loanBorrow" => Some(B::LoanBorrow),
        "buyHouse" => Some(B::BuyHouse),
        "sellHouse" => Some(B::SellHouse),
        "buyShip" => Some(B::BuyShip),
        "sellShip" => Some(B::SellShip),
        _ => None,
    };
    match (a, button) {
        (_, Some(b)) if entry.is_none() => Out::Send(super::ask(id, "Button", vec![format!("{b:?}")])),
        ("confirm", _) => match entry.as_ref().map(|(t, typed)| (*t, typed.parse::<u32>().unwrap_or(0))) {
            Some((t, n)) if n >= 1 => {
                *entry = None;
                Out::Send(super::ask(id, "Commit", vec![format!("{t:?}"), n.to_string()]))
            }
            _ => Out::None,
        },
        ("cancel", _) => {
            *entry = None;
            Out::None
        }
        ("exit", _) if entry.is_none() => Out::Close,
        _ => Out::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loot_filter_reads_the_worlds_tier_and_material() {
        let item = |rarity: &str, material_item| Item { rarity: rarity.into(), material_item, ..Item::default() };
        let loot = dfo_intent::Loot { title: "Body".into(), items: vec![item("rare", true), item("", false)] };
        let p = Player { loot: Some(loot), ..Player::default() };
        let rows = loot_rows(&p);
        assert_eq!((rows[0].rarity, rows[0].material_item), ("rare", true));
        assert_eq!((rows[1].rarity, rows[1].material_item), ("common", false), "unsaid: Common");
    }
    use dfo_ui_enhanced::sheet::MonoMeasure;

    fn ctx<'a>(feed: &'a super::super::Feed, p: &'a Player, icons: &'a Icons) -> PCtx<'a> {
        PCtx::bare(feed, p, icons, Dress::new(Skin::EnhancedPlus, None))
    }

    #[test]
    fn the_pack_is_the_players_and_its_acts_are_the_classic_intents() {
        let p = crate::offline::sample_player();
        let d = pack(&p, 0, Some(2), [0.0; 2], &Sift::default(), &|_| None);
        assert!(d.page.iter().any(|l| l.name == "Dagger"), "the carried dagger is on the first page");
        assert!(d.page.iter().all(|l| l.name != "Longsword"), "a worn piece is on the body, not the page");
        assert!(d.panels.iter().any(|(k, w)| *k == "rhand" && w.top.as_ref().unwrap().name == "Longsword"));
        assert_eq!(d.tabs.len(), 9);
        // the nine pages: the bare head wears its 0, the worn cuirass its 7, the plate the figure
        let badge = |k: &str| d.panels.iter().find(|(p, _)| *p == k).and_then(|(_, w)| w.armour.clone());
        assert_eq!((badge("head"), badge("chestarmor")), (Some("0".into()), Some("7".into())));
        assert_eq!(d.armour.as_deref(), Some("4.3"));
        assert!(d.remote.is_none() && d.open);
        let mut p = p;
        p.loot = Some(crate::offline::sample_loot());
        let d = pack(&p, 0, None, [0.0; 2], &Sift::default(), &|_| None);
        assert!(!d.open, "a loot window stands alone, as the JS opens it");
        assert_eq!(d.remote.as_ref().map(|r| r.items.len()), p.loot.as_ref().map(|l| l.items.len()));
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let mut e = EnhPanel::twin(Screen::Inventory).unwrap();
        assert_eq!(
            e.act(Hit::Pack(InventoryRequest::Act { id: 2, act: ItemAct::Wear }), &c),
            Out::Send(Intent::Equip { item: 2 })
        );
        assert_eq!(e.act(Hit::Pack(InventoryRequest::Tab(2)), &c), Out::None, "a tab is the window's own");
        assert!(matches!(e.kind, Kind::Pack { tab: 2, .. }));
        assert_eq!(e.act(Hit::Pack(InventoryRequest::Close), &c), Out::Close);
    }

    #[test]
    fn the_screenshots_pane_asks_the_gallery() {
        use dfo_ui_panes::shots::{ShotsHit, ShotsRequest};
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let mut e = EnhPanel::twin(Screen::Pause).unwrap();
        let out = e.act(Hit::Shots(ShotsHit::Ask(ShotsRequest::Loading(3, false))), &c);
        assert!(matches!(out, Out::Send(Intent::Ui(ref u)) if u.screen == "shots" && u.verb == "loading"), "{out:?}");
        assert_eq!(e.act(Hit::Shots(ShotsHit::Open(3)), &c), Out::None, "opening a shot is the pane's own");
        let mut d = samples::menu::data(Mode::Boot, Section::Screenshots);
        assert!(shots_section(&d));
        d.section = Section::Home;
        assert!(!shots_section(&d));
    }

    fn pause_with(c: &PCtx, r: MenuRequest) -> (EnhPanel, Out) {
        let mut e = EnhPanel::twin(Screen::Pause).unwrap();
        let out = e.act(Hit::Menu(r), c);
        (e, out)
    }

    #[test]
    fn the_hourglass_opens_the_timers_and_escape_shuts_them() {
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (mut e, out) = pause_with(&c, MenuRequest::OpenTimers);
        assert!(matches!(out, Out::Send(_)), "the world is still asked for its rows");
        assert!(matches!(e.over, Some(Over::Timers(_))));
        assert_eq!(e.back(&c), Out::None, "escape shuts the window, not the menu");
        assert!(e.over.is_none());
        assert!(matches!(&e.kind, Kind::Menu(d) if d.window.is_none()));
        assert_eq!(e.back(&c), Out::Close, "a second escape leaves the menu");
    }

    #[test]
    fn the_shop_door_opens_the_shop_and_its_close_shuts_it() {
        use dfo_ui_enhanced::goods::shop::ShopRequest;
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (mut e, _) = pause_with(&c, MenuRequest::OpenShop);
        assert!(matches!(e.over, Some(Over::Shop(_))));
        assert_eq!(e.act(Hit::Store(ShopRequest::Section(1)), &c), Out::None);
        assert_eq!(e.act(Hit::Store(ShopRequest::Close), &c), Out::None);
        assert!(e.over.is_none());
    }

    #[test]
    fn the_laurel_opens_the_season_and_its_close_shuts_it() {
        use dfo_ui_enhanced::menu::enhanced_season::SeasonRequest;
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (mut e, out) = pause_with(&c, MenuRequest::Season(SeasonRequest::Open));
        assert!(matches!(out, Out::Send(_)));
        assert!(matches!(&e.kind, Kind::Menu(d) if matches!(d.window, Some(enhanced_menu::Window::Season(_)))));
        e.act(Hit::Menu(MenuRequest::Season(SeasonRequest::Close)), &c);
        assert!(matches!(&e.kind, Kind::Menu(d) if d.window.is_none()));
    }

    #[test]
    fn the_envelope_opens_the_post_looking() {
        use dfo_ui_enhanced::menu::enhanced_post::{PostBoxState, PostRequest};
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (e, out) = pause_with(&c, MenuRequest::Post(PostRequest::OpenWindow));
        assert!(matches!(out, Out::Send(_)));
        let open = |d: &MenuData| matches!(&d.window, Some(enhanced_menu::Window::Post(p)) if p.state == PostBoxState::Unknown);
        assert!(matches!(&e.kind, Kind::Menu(d) if open(d)));
    }

    #[test]
    fn the_report_door_opens_the_form_and_back_shuts_it() {
        use dfo_ui_enhanced::menu::enhanced_post::PostRequest;
        use dfo_ui_enhanced::menu::enhanced_report::{ReportRequest, ReportView};
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (mut e, _) = pause_with(&c, MenuRequest::Post(PostRequest::OpenWindow));
        let pane = |e: &EnhPanel| match &e.kind {
            Kind::Menu(d) => match &d.window {
                Some(enhanced_menu::Window::Post(p)) => p.report.clone(),
                _ => None,
            },
            _ => None,
        };
        e.act(Hit::Menu(MenuRequest::Post(PostRequest::ReportDoor)), &c);
        assert!(matches!(pane(&e), Some(ReportView::Compose(_))));
        e.act(Hit::Menu(MenuRequest::Post(PostRequest::Report(ReportRequest::Back))), &c);
        assert!(pane(&e).is_none());
        e.act(Hit::Menu(MenuRequest::Post(PostRequest::InboxDoor)), &c);
        assert!(matches!(pane(&e), Some(ReportView::Inbox(_))));
    }

    #[test]
    fn the_season_reads_the_clock() {
        assert_eq!(super::utc_words(0.0), "Thu 1 Jan 00:00");
        assert_eq!(super::utc_words(1_795_284_000_000.0), "Sat 21 Nov 18:00");
        let d = super::season_at(1_795_284_000_000.0);
        let all = d.sections.expect("the realm's season is the clock's");
        assert_eq!(all[0].id, "realm");
        assert!(all[0].rows.iter().any(|r| r.id == "arena"));
        assert!(all[0].left_ms > 0.0);
    }

    #[test]
    fn the_post_reads_the_box_answer() {
        use dfo_ui_enhanced::menu::enhanced_post::{PostBoxState, PostRequest};
        let p = crate::offline::sample_player();
        let mut feed = super::super::Feed {
            post_box: Some(serde_json::json!({"ok": true, "data": {"post": [
            {"id": "p1", "from": "The Realm", "subject": "A gift", "sentAt": 1_795_284_000, "read": false,
             "item": {"name": "Ebony Dagger", "rarity": "rare"}, "claimed": false}
        ], "reports": {"unread": 2, "open": 3}}})),
            post_read: vec![serde_json::json!({"id": "p1", "body": "For you."})],
            ..Default::default()
        };
        let icons = Icons::new();
        let c = ctx(&feed, &p, &icons);
        let (mut e, _) = pause_with(&c, MenuRequest::Post(PostRequest::OpenWindow));
        e.act(Hit::Menu(MenuRequest::Post(PostRequest::Open("p1".into()))), &c);
        let Kind::Menu(d) = &e.kind else { panic!() };
        let mut d = d.clone();
        super::live_post(&mut d, &feed);
        let Some(enhanced_menu::Window::Post(w)) = &d.window else { panic!() };
        assert_eq!(w.state, PostBoxState::Ready);
        assert_eq!(w.post[0].item.as_ref().unwrap().name, "Ebony Dagger");
        assert!(w.post[0].read);
        assert_eq!(w.reports, Some(Some(2)));
        assert_eq!(w.opened.as_ref().unwrap().body.as_deref(), Some("For you."));
        let mut refused = d.clone();
        feed.post_box = Some(serde_json::json!({"ok": false, "error": "post-needs-account"}));
        super::live_post(&mut refused, &feed);
        assert!(matches!(&refused.window, Some(enhanced_menu::Window::Post(w)) if w.state == PostBoxState::Guest));
    }

    #[test]
    fn the_season_reads_the_boards() {
        let src = serde_json::json!({"signedIn": true, "boards": {
            "spire": {"state": "ok", "data": {"best": {"h": 7}}},
            "iliac": {"state": "asking"}
        }});
        let d = super::season_from(1_795_284_000_000.0, &src);
        let rows = &d.sections.unwrap()[0].rows;
        let at = |id: &str| rows.iter().find(|r| r.id == id).unwrap().standing.clone();
        assert_eq!(at("spire").as_deref(), Some("Your best Descent: Hall 7"));
        assert_eq!(at("iliac").as_deref(), Some("Reading the board..."));
        let zero = dfo_seats::seat_law::seat_week_of(1_795_284_000_000.0);
        let seats = serde_json::json!({"signedIn": true, "seatsOpen": true, "zero": zero});
        let d = super::season_from(1_795_284_000_000.0, &seats);
        assert!(d.sections.unwrap().iter().any(|s| s.id == "seats"), "the seats' season from the list's zero");
    }

    #[test]
    fn the_settings_search_types_and_reads_every_tab() {
        let mut s = super::samples::menu::data(Mode::Pause, Section::Home).settings;
        s.query.clear();
        super::type_search(&mut s, "KeyX", Some('x'));
        super::type_search(&mut s, "Backspace", None);
        assert!(s.query.is_empty());
        s.searching = true;
        for ch in "volume".chars() {
            super::type_search(&mut s, "Key", Some(ch));
        }
        assert_eq!(s.query, "volume");
        super::type_search(&mut s, "Enter", None);
        assert!(!s.searching);
    }

    #[test]
    fn all_off_keeps_what_it_turned_off_and_restore_brings_it_back() {
        let mut store = Store::default();
        let off = super::all_off(&store);
        let (keep_key, keep) = off.last().cloned().expect("something stood on");
        assert_eq!(keep_key, super::RESTORE_KEEP);
        assert!(off.len() > 1, "some switches go Off");
        for (k, v) in &off {
            store.set(k, v.clone());
        }
        assert_eq!(super::all_off(&store).len(), 1, "nothing left on: only the keep is written again");
        let back = super::restore(&store);
        assert_eq!(back.len(), off.len(), "each switch back, and the keep spent");
        assert_eq!(back.last().unwrap(), &(super::RESTORE_KEEP, "{}".to_string()));
        let _ = keep;
    }

    #[test]
    fn the_controls_pane_binds_asks_on_a_held_key_and_confirms() {
        use dfo_ui_enhanced::menu::enhanced_controls::{Answer, ControlsRequest as Q};
        let saved = crate::bindings::Bindings::defaults();
        let mut ctl = super::Ctl::new(&saved);
        ctl.act(Q::Arm("Jump".into()), &saved);
        ctl.key("KeyJ");
        assert_eq!(ctl.st.b.dicts[0].keys.get("Jump").map(String::as_str), Some("KeyJ"));
        // W moves forwards: binding it to Jump asks first
        ctl.act(Q::Arm("Jump".into()), &saved);
        ctl.key("KeyW");
        assert!(ctl.prompt.is_some());
        ctl.act(Q::Answer(Answer::Yes), &saved);
        assert_eq!(ctl.st.b.dicts[0].keys.get("Jump").map(String::as_str), Some("KeyW"));
        assert!(!ctl.st.b.dicts[0].keys.contains_key("MoveForwards"), "the key moved");
        let data = super::controls_data(&ctl.st, &saved, None, None, None);
        assert!(data.owed >= 2);
        let kept = ctl.act(Q::Confirm, &saved).expect("confirmed");
        assert_eq!(kept.dicts[0].keys.get("Jump").map(String::as_str), Some("KeyW"));
        ctl.act(Q::Defaults, &saved);
        ctl.act(Q::Answer(Answer::Yes), &saved);
        assert_eq!(ctl.st.b, saved.reset_defaults());
    }

    #[test]
    fn the_other_port_rows_are_choices_numbers_and_presses_kept_in_the_store() {
        let mut store = Store::default();
        use super::{port_row, port_row_press, port_row_value, setting_row};
        let v = |item: &str, store: &Store| port_row_value(&port_row(item).unwrap(), store);
        assert_eq!(v("port:hudScale", &store), RowValue::Step("1.00\u{d7}".into()));
        let up = port_row_press(&port_row("port:monsterVolume").unwrap(), None, -1, &store);
        assert!(matches!(up, Some(Out::Pref("Prefs/monsterVolume", ref n)) if n == "0.95"));
        assert!(port_row_press(&port_row("port:animalVolume").unwrap(), None, 1, &store).is_none(), "held at the top");
        assert_eq!(v("port:foeBarStyle", &store), RowValue::Bar { labels: vec!["Bar".into(), "Blade".into()], at: 0 });
        let blade = port_row_press(&port_row("port:foeBarStyle").unwrap(), Some(1), 0, &store);
        assert!(matches!(blade, Some(Out::Pref("Prefs/foeBarStyle", ref b)) if b == "blade"));
        assert_eq!(v("port:touchButton1", &store), RowValue::Step("Jump".into()));
        store.set("Prefs/telegraphFill", "0.50".into());
        assert_eq!(
            v("port:telegraphFill", &store),
            RowValue::Bar { labels: vec!["100%".into(), "85%".into(), "70%".into(), "50%".into()], at: 3 }
        );
        assert!(matches!(setting_row("port:hudReset", &store).unwrap().value, RowValue::Action(_)));
        // what the systems read: the HUD's scale, a volume, and the HUD editor's lock under its own key
        store.set("Prefs/hudScale", "9".into());
        store.set("Prefs/monsterVolume", "0.4".into());
        assert_eq!((super::hud_scale_of(&store), super::volume_of(&store, "Prefs/monsterVolume")), (2.0, 0.4));
        let unlock = port_row_press(&port_row("port:hudLock").unwrap(), Some(0), 0, &store);
        assert!(matches!(unlock, Some(Out::Pref(super::hudedit::LOCKED, ref v)) if v == "False"));
    }

    #[test]
    fn the_stats_rail_ends_in_the_vendor_page_whose_press_opens_its_door() {
        let mut d = super::samples::menu::data(Mode::Pause, Section::Home);
        d.pause_tab = PauseTab::Stats;
        let p = Player { name: "Ann".into(), ..Player::default() };
        let live = super::live_menu(&d, &p);
        assert_eq!(live.journal.rail.last().map(|r| r.id.as_str()), Some("vendor"));
        let out = menu_act(&mut d, MenuRequest::JournalPage("vendor".into()), Skin::Enhanced, &Store::default());
        let door = dfo_intent::UiAsk { screen: "door".into(), verb: "vendor".into(), args: Vec::new() };
        assert_eq!(out, Ok(Out::Send(Intent::Ui(door))));
    }

    #[test]
    fn the_preset_cards_language_and_mods_index_are_rows_here() {
        use super::{preset_prefs, setting_rows};
        let mut store = Store::default();
        let preset = &setting_rows("preset:graphics", &store)[0];
        assert!(matches!(&preset.value, RowValue::Bar { labels, .. } if labels[0] == "Low"));
        for (k, v) in preset_prefs(0) {
            store.set(k, v);
        }
        assert_eq!(
            setting_rows("preset:graphics", &store)[0].value,
            RowValue::Bar { labels: vec!["Low".into(), "Medium".into(), "High".into(), "Ultra".into()], at: 0 }
        );
        let peers = setting_rows("card:peerSprites", &store);
        assert_eq!(peers.len(), 12);
        let mut d = super::samples::menu::data(Mode::Pause, Section::Home);
        let out = menu_act(
            &mut d,
            MenuRequest::SetSegment { key: "Prefs/peerFootsteps".into(), at: 0 },
            Skin::Enhanced,
            &store,
        );
        assert_eq!(out, Ok(Out::Pref("Prefs/peerFootsteps", "false".into())));
        let lang =
            menu_act(&mut d, MenuRequest::Step { key: "port:language".into(), delta: 1 }, Skin::Enhanced, &store);
        assert_eq!(lang, Ok(Out::Pref("Prefs/language", "bg".into())));
        assert!(setting_rows("mods-index", &store).len() > 10);
        assert!(setting_rows("card:morrowind", &store)[0].locked);
    }

    #[test]
    fn a_port_switch_row_is_a_bar_kept_in_the_store() {
        let mut store = Store::default();
        let row = super::setting_row("port:showFps", &store).unwrap();
        assert!(matches!(row.value, RowValue::Bar { at: 0, .. }));
        store.set("Prefs/showFps", "true".into());
        let row = super::setting_row("port:showFps", &store).unwrap();
        assert!(matches!(row.value, RowValue::Bar { at: 1, .. }));
        let mut d = super::samples::menu::data(Mode::Pause, Section::Home);
        let out =
            menu_act(&mut d, MenuRequest::SetSegment { key: "port:showFps".into(), at: 0 }, Skin::Enhanced, &store);
        assert_eq!(out, Ok(Out::Pref("Prefs/showFps", "false".into())));
    }

    #[test]
    fn the_post_close_shuts_the_post() {
        use dfo_ui_enhanced::menu::enhanced_post::PostRequest;
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let (mut e, _) = pause_with(&c, MenuRequest::Inside);
        if let Kind::Menu(d) = &mut e.kind {
            d.window = Some(enhanced_menu::Window::Other);
        }
        e.act(Hit::Menu(MenuRequest::Post(PostRequest::Close)), &c);
        assert!(matches!(&e.kind, Kind::Menu(d) if d.window.is_none()));
    }

    #[test]
    fn the_shoulders_turn_the_lit_tab_and_wrap() {
        let p = crate::offline::sample_player();
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let mut e = EnhPanel::twin(Screen::Inventory).unwrap();
        assert_eq!(e.cycle_tab(1, &c), None, "no strip drawn, no turn");
        for t in 0..4 {
            e.last.hit(
                dfo_ui_enhanced::kit::Rect::new(t as f64 * 10.0, 0.0, 10.0, 10.0),
                Hit::Pack(InventoryRequest::Tab(t)),
            );
        }
        e.cycle_tab(-1, &c);
        assert!(matches!(e.kind, Kind::Pack { tab: 3, .. }), "left of the first tab is the last");
        e.cycle_tab(1, &c);
        assert!(matches!(e.kind, Kind::Pack { tab: 0, .. }));
    }

    #[test]
    fn the_menu_names_the_live_character_and_drops_the_samples_post_count() {
        let d = samples::menu::data(Mode::Pause, Section::Home);
        let p = Player {
            name: "Brynja".into(),
            race: "Nord".into(),
            class: "Warrior".into(),
            level: 3,
            ..Player::default()
        };
        let l = live_menu(&d, &p);
        assert_eq!(l.profile.as_deref(), Some("Brynja"));
        let card = l.cards.iter().find(|c| !c.empty).unwrap();
        assert_eq!((card.title.as_str(), card.meta[0].as_str()), ("Brynja", "Nord Warrior"));
        assert_eq!(card.stats, vec![("Level".to_string(), "3".to_string())]);
        assert_eq!(l.marks.post, None);
        assert_eq!(live_menu(&d, &Player::default()).profile, d.profile, "no character: the profile stands");
    }

    #[test]
    fn the_overhauls_pane_stores_the_skin_and_the_colour() {
        let mut d = samples::menu::data(Mode::Pause, Section::Home);
        assert_eq!(
            menu_act(&mut d, MenuRequest::SetSkin(Skin::Classic), Skin::EnhancedPlus, &Store::default()),
            Ok(Out::Pref("UI/Skin", "classic".into()))
        );
        assert_eq!(
            menu_act(&mut d, MenuRequest::SetPlusTheme("ember"), Skin::EnhancedPlus, &Store::default()),
            Ok(Out::Pref("UI/PlusTheme", "ember".into()))
        );
        menu_act(&mut d, MenuRequest::Browse { panel: "ui".into(), delta: 1 }, Skin::EnhancedPlus, &Store::default())
            .unwrap();
        assert_eq!(d.overhauls.ui_at, Some(0), "browsing past the last look wraps");
        assert_eq!(menu_act(&mut d, MenuRequest::Resume, Skin::Enhanced, &Store::default()), Ok(Out::Close));
        assert!(
            menu_act(&mut d, MenuRequest::OpenShop, Skin::Enhanced, &Store::default()).is_err(),
            "the world's press goes on"
        );
    }

    #[test]
    fn the_twins_answer_the_world_as_the_classic_screens_do() {
        let mut p = crate::offline::sample_player();
        p.talk = Some(dfo_intent::Talk { lines: vec!["Hail.".into()], options: vec!["Rumors".into(), "Work".into()] });
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        let mut t = EnhPanel::twin(Screen::Talk).unwrap();
        assert_eq!(t.act(Hit::Talk(TalkRequest::UseTopic(1)), &c), Out::Send(Intent::TalkPick(1)));
        assert_eq!(t.back(&c), Out::SendClose(Intent::Goodbye));
        let mut b = EnhPanel::twin(Screen::Spellbook).unwrap();
        b.act(Hit::Book(BookRequest::Pick(2)), &c);
        let line = |t: &str| dfo_ui::book::BookLine { text: t.into(), center: false, font: 5 };
        let mut r = EnhPanel::read(&[line(""), line("The Real Barenziah"), line("Volume I")]);
        let Kind::Read(d) = &r.kind else { panic!() };
        assert_eq!((d.title.as_str(), d.lines.len(), d.lines[1].face), ("The Real Barenziah", 3, 5));
        assert_eq!(r.act(Hit::Read(reader::BookRequest::Turn(-1)), &c), Out::None);
        assert_eq!(r.act(Hit::Read(reader::BookRequest::Exit), &c), Out::Close);
        let mut k = EnhPanel::pick(vec!["Daggerfall".into(), "Wayrest".into()]);
        assert_eq!(k.act(Hit::Pick(picker::PickerRequest::Select(1)), &c), Out::None);
        let Out::SendClose(dfo_intent::Intent::Ui(a)) = k.act(Hit::Pick(picker::PickerRequest::Pick(1)), &c) else {
            panic!()
        };
        assert_eq!((a.screen.as_str(), a.args), (LIST_PICKER, vec!["Wayrest".to_string()]));
        assert!(twin_of(Screen::Hall));
        let mut h = EnhPanel::twin(Screen::Hall).unwrap();
        assert_eq!(h.act(Hit::Port(port::PortRequest::Act("join".into())), &c), Out::Send(Intent::Shop(ShopAsk::Join)));
        assert_eq!(
            h.act(Hit::Port(port::PortRequest::Act("exit".into())), &c),
            Out::SendClose(Intent::Shop(ShopAsk::Exit))
        );
        let hall = ShopKind::Hall {
            member: false,
            service: "Training".into(),
            key: None,
            reforge: true,
            lift: false,
            heal_curse: false,
        };
        let hp =
            Player { shop: Some(dfo_intent::Shop { kind: hall, portal: None, wardrobe: None }), ..Player::default() };
        let view = hall_port(&hp).unwrap();
        assert_eq!(view.sub, "Not a member");
        assert_eq!(b.act(Hit::Book(BookRequest::Ready), &c), Out::SendClose(Intent::ReadySpell { spell: 2 }));
        let m = sheet_model(&p, &dfo_intent::Hud::default());
        assert_eq!(m.attributes[0], ("Strength".into(), 55));
        assert_eq!(m.groups[0].skills[0].name, "Long Blade");
        // A sample's press names its screen, and its close is the window's.
        let s = EnhPanel::shot("goods-shop");
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &MonoMeasure { glyph: 7.0 });
        let art = ShotArt {
            world: TexId(0),
            swatch: TexId(0),
            items: vec![(TexId(1), dfo_ui::itemicon::Cut { full: (1.0, 1.0), part: [0.0, 0.0, 1.0, 1.0] })],
            spells: Vec::new(),
        };
        assert!(!samples::shot("goods-shop", &v, &art).unwrap().hits().is_empty());
        match s.ask(&MerchantRequest::Press(1)) {
            Intent::Ui(a) => {
                assert_eq!((a.screen.as_str(), a.verb.as_str(), a.args), ("goods-shop", "Press", vec!["1".into()]))
            }
            i => panic!("{i:?}"),
        }
    }

    #[test]
    fn the_level_up_twin_places_points_and_ascends_through_the_world() {
        use dfo_intent::LevelAsk;
        use level_up::LevelUpRequest as L;
        let mut p = crate::offline::sample_player();
        let row = dfo_intent::LevelRow {
            label: "Strength".into(),
            value: 51,
            live: 51,
            delta: 1,
            can_raise: true,
            can_lower: true,
            ..Default::default()
        };
        p.level_up = Some(dfo_intent::LevelUp {
            rows: vec![row; 8],
            pool: 3,
            vitals: vec![("Health".into(), "70 (+9)".into())],
            ..Default::default()
        });
        let (feed, icons) = (super::super::Feed::default(), Icons::new());
        let c = ctx(&feed, &p, &icons);
        assert!(twin_of(Screen::LevelUp));
        let mut t = EnhPanel::twin(Screen::LevelUp).unwrap();
        assert_eq!(t.act(Hit::Level(L::Raise(2)), &c), Out::Send(Intent::LevelUp(LevelAsk::Raise(2))));
        assert_eq!(t.act(Hit::Level(L::Lower(0)), &c), Out::Send(Intent::LevelUp(LevelAsk::Lower(0))));
        assert_eq!(t.act(Hit::Level(L::Step(-1)), &c), Out::None);
        assert!(matches!(t.kind, Kind::LevelUp { focus: 7, .. }));
        assert_eq!(t.act(Hit::Level(L::Ascend), &c), Out::Send(Intent::LevelUp(LevelAsk::Ascend)));
        let f = level_frame(&p, p.level_up.as_ref().unwrap(), 0, 0, 0.0);
        assert_eq!((f.crown.health, f.rows[0].base, f.pool), (Some(9), 50, 3));
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &MonoMeasure { glyph: 7.0 });
        assert!(!level_up::sheet(&v, &f).hits().is_empty());
    }

    #[test]
    fn base64_reads_the_cursor() {
        let png = base64(cursor::GAUNTLET_POINT.split_once(',').unwrap().1).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        assert_eq!(super::super::decode_png_bytes(&png).unwrap().width, 31);
    }

    #[test]
    fn quests_tab_reads_the_players_log() {
        let p = Player {
            name: "A".into(),
            quests: vec![vec!["Deliver the letter.".into(), "Go east.".into()]],
            finished: vec![vec!["Old job.".into()]],
            ..Player::default()
        };
        let j = super::quest_journal(&p, "q1");
        assert_eq!(j.rail.len(), 2);
        assert_eq!(j.rail[0].heading.as_deref(), Some("Active"));
        assert_eq!(j.rail[1].heading.as_deref(), Some("Archive"));
        assert_eq!(j.on, "q1");
        assert!(j.detail.contains(&super::Block::Entry("Old job.".into())));
        let none = super::quest_journal(&Player { name: "A".into(), ..Player::default() }, "");
        assert!(none.rail.is_empty());
    }
}
