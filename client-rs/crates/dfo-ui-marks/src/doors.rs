//! The doors: which window a key or a press opens, by skin. Ported from `src/ui/charSheetDoor.js`,
//! `src/ui/charSheetNav.js`, `src/ui/pauseDoor.js`, `src/ui/chronicleDoor.js`, `src/ui/inventoryDoor.js`, `src/ui/bookDoor.js`, `src/ui/spellbookDoor.js`,
//! `src/ui/lockpickDoor.js`, `src/ui/wyrdDoor.js`, `src/ui/noticeDoor.js` and `src/ui/restDoor.js`.
//!
//! In the JS each door also mounts its DOM overlay (a host div, the lazy chunk, the Tab registry) and owns its
//! close; here a door is the decision only, a pure map from what the host knows to the window it opens, plus the
//! few presses the doors themselves answer (the sheet key, the pause menu's acts, the lock's pad words, the book's
//! keys before it is up). The host builds the window the answer names. What a door also does to the save (the
//! level cap latch, the chest's save hold, the racial suppression, the first-use tutorial note) is the rules'.

use crate::draw::{fill, hex};
use dfo_ui::Quads;
use dfo_ui_enhanced::webfont::WebFace;

/// The skin the windows are drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    Classic,
    Enhanced,
}

/// What the sheet key (F5) opens (`createCharSheetWindow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetOpens {
    /// The level that opens PvP asks first (src/ui/levelUp/pvp30Ask.js).
    Pvp30Ask,
    /// The enhanced level-up window over the rollout (virtue or classic).
    EnhancedLevelUp {
        virtue: bool,
    },
    VirtueLevelUp,
    /// The enhanced menu on its Stats page.
    EnhancedSheetPage,
    ClassicSheet,
}

/// What the host knows of the character when F5 is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SheetAsk {
    pub ready_to_level_up: bool,
    pub pvp30_asks: bool,
    /// The character levels by virtue (src/systems/oblivionLeveling.js) and this is not the Oghma's level.
    pub virtue: bool,
}

/// `createCharSheetWindow`'s choice.
pub fn sheet_door(skin: Skin, a: SheetAsk) -> SheetOpens {
    if a.ready_to_level_up {
        if a.pvp30_asks {
            return SheetOpens::Pvp30Ask;
        }
        return match (skin, a.virtue) {
            (Skin::Enhanced, v) => SheetOpens::EnhancedLevelUp { virtue: v },
            (Skin::Classic, true) => SheetOpens::VirtueLevelUp,
            (Skin::Classic, false) => SheetOpens::ClassicSheet,
        };
    }
    match skin {
        Skin::Enhanced => SheetOpens::EnhancedSheetPage,
        Skin::Classic => SheetOpens::ClassicSheet,
    }
}

/// What a key does on the open sheet page (`onSheetKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetKey {
    /// Not the sheet's key: the page's own handling.
    Pass,
    /// Swallowed (a held key's repeat, or the page asks first).
    Swallow,
    Close,
    /// The pack's key crosses over: close the page, then open the pack.
    ToPack,
}

/// `onSheetKey`: `actions` the key's bound actions; `pack_door` whether the host has a pack to open; `asks_first`
/// the page holds unaccepted stars it asks about first.
pub fn sheet_key(actions: &[&str], repeat: bool, pack_door: bool, asks_first: bool) -> SheetKey {
    let sheet = actions.contains(&"CharacterSheet");
    let pack = pack_door && actions.contains(&"Inventory");
    if !sheet && !pack {
        return SheetKey::Pass;
    }
    if repeat || asks_first {
        return SheetKey::Swallow;
    }
    if sheet {
        SheetKey::Close
    } else {
        SheetKey::ToPack
    }
}

/// The wait card's words while the level-up window loads, and how long before it shows.
pub const RISEN_WAIT_TEXT: &str = "You have risen.";
pub const OGHMA_WAIT_TEXT: &str = "The Oghma Infinium.";
pub const LEVELUP_WAIT_MS: f64 = 120.0;

/// `paintLevelUpWait`: the whole window dark, the words centred in capitals.
pub fn draw_level_up_wait(out: &mut Quads, face: &WebFace, w: f64, h: f64, oghma: bool) {
    fill(out, 0.0, 0.0, w, h, hex("#0a0c11", 1.0));
    let t = (if oghma { OGHMA_WAIT_TEXT } else { RISEN_WAIT_TEXT }).to_uppercase();
    let tw = face.width(&t);
    face.draw(out, &t, ((w - tw) / 2.0).round(), ((h - face.line_h) / 2.0).round(), hex("#d8cfae", 1.0));
}

/// `charSheetHooks`: the windows the classic sheet's buttons can open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetNav {
    pub inventory: bool,
    pub spellbook: bool,
    /// The logbook (the quest journal) is there when there are quest messages or a notebook to show.
    pub logbook: bool,
    pub history: bool,
}

pub fn sheet_nav(inventory: bool, spellbook: bool, quest_messages: bool, notebook: bool) -> SheetNav {
    SheetNav { inventory, spellbook, logbook: quest_messages || notebook, history: true }
}

/// What the pause door opens (`openPauseFlow`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PauseOpens {
    /// The enhanced menu, on page `at` (none: its first).
    Enhanced { at: Option<String> },
    /// The classic pause window (with the enhanced Settings a detour away).
    Classic,
    /// Nothing opens: the line goes to the HUD.
    Refused(String),
}

/// What decides the pause door, past the skin and the page asked for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PauseAsk {
    pub at: Option<String>,
    /// The page is one of the professions' (src/ui/professions/profPages.js) and whether they show (online).
    pub prof_page: bool,
    pub prof_shown: bool,
    /// The professions' key page to land on for "professions".
    pub professions_key_at: Option<String>,
    /// The page is the family's and whether the family tab shows, and its closed line.
    pub family_page: bool,
    pub family_shown: bool,
    pub no_family_line: String,
    /// The page is one of the Growth tab's.
    pub growth_page: bool,
}

pub const PROF_PAGES_CLOSED_LINE: &str =
    "Professions are online only. Your Professions, Crafting and Stores pages open while you play online.";

/// `openPauseFlowNow`: the pages only the enhanced menu has open it on either skin.
pub fn pause_door(skin: Skin, a: &PauseAsk) -> PauseOpens {
    let at = a.at.clone();
    if a.prof_page {
        if !a.prof_shown {
            return PauseOpens::Refused(PROF_PAGES_CLOSED_LINE.into());
        }
        let at = if at.as_deref() == Some("professions") { a.professions_key_at.clone().or(at) } else { at };
        return PauseOpens::Enhanced { at };
    }
    if a.family_page {
        if !a.family_shown {
            return PauseOpens::Refused(a.no_family_line.clone());
        }
        return PauseOpens::Enhanced { at };
    }
    let own = matches!(at.as_deref(), Some("mailbox" | "report" | "season" | "quests"));
    if own || a.growth_page || skin == Skin::Enhanced {
        return PauseOpens::Enhanced { at };
    }
    PauseOpens::Classic
}

/// What the host does after a pause menu action (`pauseMenuAct`): the window always closes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseAct {
    /// Nothing more (another window took over).
    Handoff,
    Resume,
    /// Relock the pointer, then save (the picked slot's name if one was picked).
    Save,
    Load,
    Exit,
    /// Relock only.
    Relock,
}

pub fn pause_act(action: &str, has_resume: bool) -> PauseAct {
    match action {
        "handoff" => PauseAct::Handoff,
        "resume" if has_resume => PauseAct::Resume,
        "save" => PauseAct::Save,
        "load" => PauseAct::Load,
        "exit" => PauseAct::Exit,
        _ => PauseAct::Relock,
    }
}

/// What the chronicle door opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChronicleOpens {
    Enhanced {
        section: String,
    },
    PlayerHistory,
    QuestJournal,
    /// The art is not loaded yet.
    Nothing,
}

/// `createChronicleWindow` (section "notes", "quests" or "history").
pub fn chronicle_door(skin: Skin, section: &str, journal_art: bool, history_art: bool) -> ChronicleOpens {
    match skin {
        Skin::Enhanced => ChronicleOpens::Enhanced { section: section.into() },
        Skin::Classic if section == "history" => {
            if history_art {
                ChronicleOpens::PlayerHistory
            } else {
                ChronicleOpens::Nothing
            }
        }
        Skin::Classic if journal_art => ChronicleOpens::QuestJournal,
        Skin::Classic => ChronicleOpens::Nothing,
    }
}

/// What the inventory door opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryOpens {
    Enhanced,
    Classic,
    /// A beaten revenant's judgement on the classic skin: a choice box.
    ClassicFate,
    /// The pack is closed to this character: the message box says why.
    Refused(String),
}

/// `createInventoryWindow`: `fate` a revenant's judgement is up; `suppressed` the racial suppression's words.
pub fn inventory_door(skin: Skin, fate: bool, suppressed: Option<&str>) -> InventoryOpens {
    if fate {
        return if skin == Skin::Enhanced { InventoryOpens::Enhanced } else { InventoryOpens::ClassicFate };
    }
    if let Some(s) = suppressed {
        return InventoryOpens::Refused(s.into());
    }
    match skin {
        Skin::Enhanced => InventoryOpens::Enhanced,
        Skin::Classic => InventoryOpens::Classic,
    }
}

/// One of a judgement's options.
#[derive(Debug, Clone, PartialEq)]
pub struct FateOption {
    pub id: String,
    pub key: String,
    pub label: String,
    pub detail: String,
    pub disabled: bool,
}

/// A fate box option as drawn: its key code, label and option id.
pub type FateKey = (String, String, Option<String>);

/// `classicFateWindow`: the box's lines and its options (`(key code, label, option id)`; Escape leaves it).
pub fn classic_fate_box(
    name: &str,
    sub: &str,
    plea: &str,
    speech: bool,
    options: &[FateOption],
) -> (Vec<String>, Vec<FateKey>) {
    let plea = if speech { format!("\"{plea}\"") } else { plea.to_string() };
    let raw: Vec<String> = [name.to_string(), sub.to_string(), String::new(), plea, String::new()]
        .into_iter()
        .chain(options.iter().map(|o| format!("{}: {}", o.label, o.detail)))
        .collect();
    let lines = raw
        .iter()
        .enumerate()
        .filter(|(i, l)| !l.is_empty() || (*i > 0 && !raw[i - 1].is_empty()))
        .map(|(_, l)| l.clone())
        .collect();
    let mut opts: Vec<(String, String, Option<String>)> = options
        .iter()
        .filter(|o| !o.disabled)
        .map(|o| (format!("Key{}", o.key), format!("{} - {}", o.key, o.label), Some(o.id.clone())))
        .collect();
    opts.push(("Escape".into(), "Esc - Leave it kneeling".into(), None));
    (lines, opts)
}

/// The enhanced book before its view is up: Escape, Enter and E leave it.
pub fn book_key_leaves(code: &str) -> bool {
    matches!(code, "Escape" | "Enter" | "KeyE")
}

/// Which book reader opens: the enhanced canvas or the classic one.
pub fn book_door(skin: Skin) -> Skin {
    skin
}

/// The spellbook door: nothing until the classic art is loaded (the enhanced needs none).
pub fn spellbook_door(skin: Skin, art_loaded: bool) -> Option<Skin> {
    (skin == Skin::Enhanced || art_loaded).then_some(skin)
}

/// The rest door: the enhanced rest on the enhanced skin, or for a party's rest on either.
pub fn rest_door(skin: Skin, party_rest: bool) -> Skin {
    if skin == Skin::Enhanced || party_rest {
        Skin::Enhanced
    } else {
        Skin::Classic
    }
}

/// A pad or menu word on the lock's overlay (`createLockpickOverlay`'s `input`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockPad {
    Close,
    Press,
    Left,
    Right,
    /// Any other key: the lock window's own key map (src/ui/lockpickWindow.js `lockKeyAct`).
    Key(String),
}

pub fn lock_pad(word: &str) -> LockPad {
    match word {
        "back" | "Escape" => LockPad::Close,
        "up" | "confirm" | "select" => LockPad::Press,
        "left" => LockPad::Left,
        "right" => LockPad::Right,
        k => LockPad::Key(k.into()),
    }
}

/// The single-window doors (lockpick, wyrd, notice board): one open at a time. Opening a second disposes the first;
/// the door says whether one was open when it is closed from outside.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OneDoor {
    open: Option<u64>,
    next: u64,
}

impl OneDoor {
    /// Opens a new window; returns its id and the one it put away.
    pub fn open(&mut self) -> (u64, Option<u64>) {
        self.next += 1;
        (self.next, self.open.replace(self.next))
    }
    /// The window `id` closed itself.
    pub fn closed(&mut self, id: u64) {
        if self.open == Some(id) {
            self.open = None;
        }
    }
    /// `close*Door`: put away whatever is open; whether one was.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some()
    }
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_door_by_skin_and_level() {
        let lv = SheetAsk { ready_to_level_up: true, ..Default::default() };
        assert_eq!(sheet_door(Skin::Classic, SheetAsk::default()), SheetOpens::ClassicSheet);
        assert_eq!(sheet_door(Skin::Enhanced, SheetAsk::default()), SheetOpens::EnhancedSheetPage);
        assert_eq!(sheet_door(Skin::Enhanced, lv), SheetOpens::EnhancedLevelUp { virtue: false });
        assert_eq!(sheet_door(Skin::Classic, SheetAsk { virtue: true, ..lv }), SheetOpens::VirtueLevelUp);
        assert_eq!(sheet_door(Skin::Classic, SheetAsk { pvp30_asks: true, ..lv }), SheetOpens::Pvp30Ask);
    }

    #[test]
    fn the_sheet_key_closes_or_crosses_to_the_pack() {
        assert_eq!(sheet_key(&["CharacterSheet"], false, true, false), SheetKey::Close);
        assert_eq!(sheet_key(&["Inventory"], false, true, false), SheetKey::ToPack);
        assert_eq!(sheet_key(&["Inventory"], false, false, false), SheetKey::Pass);
        assert_eq!(sheet_key(&["CharacterSheet", "Inventory"], false, true, false), SheetKey::Close);
        assert_eq!(sheet_key(&["CharacterSheet"], true, true, false), SheetKey::Swallow);
        assert_eq!(sheet_key(&["CharacterSheet"], false, true, true), SheetKey::Swallow);
    }

    #[test]
    fn the_pause_door_opens_the_enhanced_only_pages_anywhere() {
        let ask = |at: &str| PauseAsk { at: Some(at.into()), ..Default::default() };
        assert_eq!(pause_door(Skin::Classic, &PauseAsk::default()), PauseOpens::Classic);
        assert_eq!(pause_door(Skin::Classic, &ask("quests")), PauseOpens::Enhanced { at: Some("quests".into()) });
        let prof = PauseAsk { prof_page: true, ..ask("professions") };
        assert_eq!(pause_door(Skin::Enhanced, &prof), PauseOpens::Refused(PROF_PAGES_CLOSED_LINE.into()));
        let prof = PauseAsk { prof_shown: true, professions_key_at: Some("crafting".into()), ..prof };
        assert_eq!(pause_door(Skin::Classic, &prof), PauseOpens::Enhanced { at: Some("crafting".into()) });
        assert_eq!(pause_act("resume", true), PauseAct::Resume);
        assert_eq!(pause_act("resume", false), PauseAct::Relock);
        assert_eq!(pause_act("exit", true), PauseAct::Exit);
    }

    #[test]
    fn the_small_doors() {
        assert_eq!(chronicle_door(Skin::Classic, "history", true, false), ChronicleOpens::Nothing);
        assert_eq!(chronicle_door(Skin::Classic, "notes", true, false), ChronicleOpens::QuestJournal);
        assert_eq!(inventory_door(Skin::Classic, true, None), InventoryOpens::ClassicFate);
        assert_eq!(inventory_door(Skin::Classic, false, Some("no")), InventoryOpens::Refused("no".into()));
        assert_eq!(rest_door(Skin::Classic, true), Skin::Enhanced);
        assert_eq!(spellbook_door(Skin::Classic, false), None);
        assert_eq!(lock_pad("confirm"), LockPad::Press);
        assert_eq!(lock_pad("KeyQ"), LockPad::Key("KeyQ".into()));
        assert!(book_key_leaves("KeyE"));
        assert!(sheet_nav(true, false, false, true).logbook);
        let mut d = OneDoor::default();
        let (a, none) = d.open();
        let (b, put) = d.open();
        assert_eq!((none, put), (None, Some(a)));
        d.closed(a);
        assert!(d.is_open());
        d.closed(b);
        assert!(!d.close());
    }

    #[test]
    fn a_fate_box_lists_its_open_options() {
        let o = |id: &str, k: &str, dis| FateOption {
            id: id.into(),
            key: k.into(),
            label: id.into(),
            detail: "d".into(),
            disabled: dis,
        };
        let (lines, opts) =
            classic_fate_box("Vex", "", "spare me", true, &[o("spare", "S", false), o("slay", "K", true)]);
        assert_eq!(lines, ["Vex", "", "\"spare me\"", "", "spare: d", "slay: d"]);
        assert_eq!(opts.len(), 2);
        assert_eq!(opts[0], ("KeyS".into(), "S - spare".into(), Some("spare".into())));
    }
}
