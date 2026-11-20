//! The pack (`src/ui/enhanced/enhancedInventory.js`, `mountEnhancedInventory`): the pack window - its head (Pack and
//! whose, Sort, Codex, Batch salvage, Close), the character region (the worn map's ten families round the doll, the
//! accessory shelf), the dock (nine pages as a three-by-three tab strip over the tile grid), the footer (items, carry
//! weight, gold and its button); the loot window beside it (a body, a chest, the wagon, storage, the bag, the
//! ground, a reward tray), with its pile tabs, its presses and its rows; the item's card beside the pick; the batch
//! salvage foot; the gold field; the Yes/No card. The pure parts are ported as functions (`SLOT_MAP`,
//! `equipped_model`, `remote_kind`, the salvage and batch words, `item_stat_suffix`, `wear_pct`).
//!
//! The state is plain data (`InventoryData`) the app fills from the item law each frame: every line, every card's
//! acts and every refusal are its answers. The screen draws them and turns presses into `InventoryRequest`s.
//!
//! Departures: the doll's picture and the model figure come in as one `TexId` (`doll`), drawn in the centre column at
//! 110:184; drags are the app's (a press here answers a pick; the app starts a drag when the pointer moves with it
//! down, and drops on `drop_target`); the hover card, the right-click menu, the Info box, the store filter's
//! menus and the set strip are not drawn (the card beside the pick carries the same words and acts); the phone's
//! Body switch is not drawn (the map always stands). Stacked, the dock's nine pages stand five a row, not three, so a
//! short window keeps a row of tiles. The region (stacked) and the tile list scroll by `scroll`; the app keeps the
//! offsets, clamped by `scroll_max`. The loot window's rows are cut at its foot.

use dfo_ui::TexId;

use super::common::{ask, finish, fit, item_row, picture, plural, rim, tile, ItemLine, Key, ACT_H, QUEST_WORD};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

// ── the pure parts ───────────────────────────────────────────────────

/// The held light's row id: `EQUIP_SLOTS.None`, which no table indexes.
pub const LIGHT_SLOT: i32 = -1;

/// One slot on the body schematic: `(slot, x, y, label, off_body, hidden_when_empty)` (`SLOT_MAP`).
pub const SLOT_MAP: [(i32, i32, i32, &str, bool, bool); 27] = [
    (12, 110, 32, "Head", false, false),
    (0, 94, 60, "Amulet", false, false),
    (1, 126, 60, "Amulet", false, false),
    (14, 72, 76, "Cloak", false, false),
    (16, 148, 76, "Cloak", false, false),
    (17, 110, 92, "Chest, clothes", false, false),
    (18, 110, 116, "Chest, armor", false, false),
    (13, 64, 106, "Right arm", false, false),
    (15, 156, 106, "Left arm", false, false),
    (6, 56, 134, "Bracer", false, false),
    (7, 164, 134, "Bracer", false, false),
    (2, 50, 160, "Bracelet", false, false),
    (3, 170, 160, "Bracelet", false, false),
    (4, 62, 186, "Ring", false, false),
    (5, 158, 186, "Ring", false, false),
    (19, 42, 190, "Right hand", false, false),
    (21, 178, 190, "Left hand", false, false),
    (20, 110, 172, "Gloves", false, false),
    (23, 110, 200, "Legs, armor", false, false),
    (24, 110, 224, "Legs, clothes", false, false),
    (26, 110, 258, "Feet", false, false),
    (8, 44, 296, "Mark", true, false),
    (9, 72, 296, "Mark", true, false),
    (10, 148, 296, "Crystal", true, false),
    (11, 176, 296, "Crystal", true, false),
    (22, 104, 296, "Unnamed", true, true),
    (25, 116, 296, "Unnamed", true, true),
];

/// One worn row: its slot, its label and what is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct WornRow<T> {
    pub slot: i32,
    pub label: &'static str,
    pub item: Option<T>,
}

/// `equippedModel`: the slots in the body's order (head to feet, then left to right), the two unnamed ones only when
/// filled, and the held light as a row of its own. `table(slot)` answers what a slot holds.
pub fn equipped_model<T: Clone>(table: impl Fn(i32) -> Option<T>, light: Option<T>) -> (Vec<WornRow<T>>, usize, usize) {
    let mut rows: Vec<(i32, i32, WornRow<T>, bool)> = SLOT_MAP
        .iter()
        .map(|&(slot, x, y, label, _, hidden)| (y, x, WornRow { slot, label, item: table(slot) }, hidden))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let filled = rows.iter().filter(|r| r.2.item.is_some()).count();
    let total = rows.len();
    let mut out: Vec<WornRow<T>> = rows.into_iter().filter(|r| r.2.item.is_some() || !r.3).map(|r| r.2).collect();
    if let Some(l) = light {
        out.push(WornRow { slot: LIGHT_SLOT, label: "Light", item: Some(l) });
    }
    (out, filled, total)
}

/// What the side window shows (`remoteModel`'s kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteKind {
    Wagon,
    Reward,
    Container,
    Storage,
    Ground,
    Fate,
    Bag,
}

impl RemoteKind {
    pub fn id(self) -> &'static str {
        match self {
            RemoteKind::Wagon => "wagon",
            RemoteKind::Reward => "reward",
            RemoteKind::Container => "container",
            RemoteKind::Storage => "storage",
            RemoteKind::Ground => "ground",
            RemoteKind::Fate => "fate",
            RemoteKind::Bag => "bag",
        }
    }
    /// `REMOTE_TITLE`.
    pub fn title(self) -> &'static str {
        match self {
            RemoteKind::Wagon => "Wagon",
            RemoteKind::Reward => "Choose one",
            RemoteKind::Container => "Loot",
            RemoteKind::Storage => "Storage",
            RemoteKind::Ground => "Ground",
            RemoteKind::Fate => "Fate",
            RemoteKind::Bag => "Materials Bag",
        }
    }
    /// `STOW_LABEL`: what moving an item there is called (none for the fate side).
    pub fn stow(self) -> Option<&'static str> {
        Some(match self {
            RemoteKind::Wagon => "Stow in wagon",
            RemoteKind::Reward => "Stow",
            RemoteKind::Container => "Put back",
            RemoteKind::Storage => "Store",
            RemoteKind::Ground => "Drop",
            RemoteKind::Bag => "Put in bag",
            RemoteKind::Fate => return None,
        })
    }
    /// `GOLD_VERB`, with `'Drop'` where it has none.
    pub fn gold_verb(self) -> &'static str {
        match self {
            RemoteKind::Wagon => "Stow",
            RemoteKind::Storage => "Store",
            _ => "Drop",
        }
    }
    /// `SHIFT_STOW_HINT` (the wagon's line for any other store).
    pub fn shift_hint(self) -> &'static str {
        match self {
            RemoteKind::Storage => "Shift-click an item in your pack to store the whole stack.",
            RemoteKind::Bag => "Shift-click a material in your pack to put the whole stack in the bag.",
            _ => "Shift-click an item in your pack to stow the whole stack in the wagon.",
        }
    }
    /// `STORE_FILTER_KINDS`: the player's own stores, which filter, take all and stash all.
    pub fn is_store(self) -> bool {
        matches!(self, RemoteKind::Wagon | RemoteKind::Storage | RemoteKind::Bag | RemoteKind::Container)
    }
}

/// `remoteModel`'s kind, in `remoteTarget`'s order: the fate side, the bag, the wagon, a reward tray, a loot target
/// (storage when it says so), else the ground.
pub fn remote_kind(fate: bool, using_bag: bool, using_wagon: bool, choose_one: bool, loot: Option<bool>) -> RemoteKind {
    if fate {
        RemoteKind::Fate
    } else if using_bag {
        RemoteKind::Bag
    } else if using_wagon {
        RemoteKind::Wagon
    } else if choose_one {
        RemoteKind::Reward
    } else {
        match loot {
            Some(true) => RemoteKind::Storage,
            Some(false) => RemoteKind::Container,
            None => RemoteKind::Ground,
        }
    }
}

/// `remoteModel`'s title: a choice's own, a storage's own (a ship's hold), else `REMOTE_TITLE`.
pub fn remote_title(kind: RemoteKind, choose_title: Option<&str>, loot_title: Option<&str>) -> String {
    let own = match kind {
        RemoteKind::Reward => choose_title,
        RemoteKind::Storage => loot_title,
        _ => None,
    };
    own.filter(|t| !t.is_empty()).unwrap_or(kind.title()).to_string()
}

/// The side window's count line: `"3 items · 4.50 / 750 kg"`.
pub fn remote_meta(count: usize, weight: f64, capacity: Option<f64>) -> String {
    match capacity {
        Some(cap) => format!("{} · {:.2} / {} kg", plural(count, "item"), weight, cap),
        None => format!("{} · {:.2} kg", plural(count, "item"), weight),
    }
}

/// `LOOT_ONE_COLUMN`: past this many rows the loot window widens to two columns.
pub const LOOT_ONE_COLUMN: usize = 8;

/// `itemStatSuffix`: `" (0 - 5 · Two-handed)"`, or nothing.
pub fn item_stat_suffix(damage: Option<&str>, armour: Option<&str>, hands: Option<&str>) -> String {
    let stat: Vec<&str> = [damage.or(armour), hands].into_iter().flatten().filter(|s| !s.is_empty()).collect();
    if stat.is_empty() {
        String::new()
    } else {
        format!(" ({})", stat.join(" · "))
    }
}

/// What `wearPct` reads off an item.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WearFacts<'a> {
    pub max_condition: f64,
    pub condition_pct: f64,
    pub ammunition: bool,
    pub survival: bool,
    pub group: &'a str,
    pub light: bool,
    pub enchanted: bool,
}

/// `wearPct`: the share of condition left, 0..100, for a weapon, armour, a light or an enchanted piece.
pub fn wear_pct(f: WearFacts) -> Option<f64> {
    if f.max_condition <= 0.0 || f.ammunition || f.survival {
        return None;
    }
    if f.group != "Weapons" && f.group != "Armor" && !f.light && !f.enchanted {
        return None;
    }
    Some(f.condition_pct.clamp(0.0, 100.0))
}

/// `shardsText`.
pub fn shards_text(n: u32) -> String {
    format!("{n} Welkynd Shard{}", if n == 1 { "" } else { "s" })
}
/// `SALVAGE_ASK`.
pub fn salvage_ask(name: &str, n: u32) -> [String; 2] {
    [format!("Salvage {name}?"), format!("It is gone for good, and you get {}.", shards_text(n))]
}
/// `SALVAGED_LINE`.
pub fn salvaged_line(name: &str, n: u32) -> String {
    format!("Salvaged: {name}, for {}.", shards_text(n))
}
/// `SALVAGE_GEMS`.
pub fn salvage_gems(name: &str) -> String {
    format!("{name} holds a gem. Extract it at the Reforge or unset it first.")
}
/// `SALVAGE_CLASSIC`.
pub fn salvage_classic(name: &str) -> String {
    format!("{name} will not break: its magic is the classic kind the guilds sell and make. Welkynd Shards come only from loot with a rarity grade.")
}
pub const BATCH_LABEL: &str = "Batch salvage";
pub const BATCH_HINT: &str = "Choose the pieces to salvage.";
pub const BATCH_NAMES_SHOWN: usize = 6;
/// The foot's sweeps' words (`BATCH_SWEEPS`); which pieces each takes is the app's.
pub const BATCH_SWEEPS: [&str; 3] = ["All Magic", "All Rare", "All junk"];
/// `BATCH_COUNT`.
pub fn batch_count(n: usize, shards: u32) -> String {
    format!("{n} chosen, for {}", shards_text(shards))
}
fn pieces(n: usize) -> String {
    format!("{n} piece{}", if n == 1 { "" } else { "s" })
}
/// `BATCH_ASK`.
pub fn batch_ask(n: usize, shards: u32) -> [String; 2] {
    [format!("Salvage {}?", pieces(n)), format!("They are gone for good, and you get {}.", shards_text(shards))]
}
/// `BATCH_DONE`.
pub fn batch_done(n: usize, shards: u32, kept: usize) -> String {
    let mut s = format!("Salvaged {}, for {}.", pieces(n), shards_text(shards));
    if kept > 0 {
        s += &format!(" {kept} would not break and {} kept.", if kept == 1 { "was" } else { "were" });
    }
    s
}
/// `lockedText` (systems/item/itemLock.js).
pub fn locked_text(name: &str) -> String {
    format!("{} is locked. Unlock it first.", if name.is_empty() { "That" } else { name })
}
/// `batchRefusal`: why a pressed piece takes no tick. `broker` is the Aetheric arm's question (the Broker prices it
/// and the realm has not locked it).
pub fn batch_refusal(name: &str, why: &str, broker: bool) -> String {
    match why {
        "locked" => locked_text(name),
        "gems" => salvage_gems(name),
        "classic" => salvage_classic(name),
        "worn" => format!("{name} is worn - take it off to salvage it."),
        "bound" => format!("{name} is bound to you, and does not break."),
        "quest" => format!("{name} belongs to a quest."),
        "aetheric" if broker => format!("{name} is Aetheric - the Sigil Broker dismantles it, not the Reforge."),
        "aetheric" => format!("{name} is Aetheric, and the Reforge never breaks it."),
        "gilded" => format!("{name} is Gilded - its roll is never broken down."),
        "artifact" => format!("{name} is an artifact, and never breaks."),
        _ => format!("{name} has nothing to salvage."),
    }
}
pub const LINKED_TEXT: &str = "Linked in chat.";
pub const NOT_LINKED_TEXT: &str = "Could not link that in chat right now.";
pub const LOCKED_LINE: &str = "Locked. It will not be dropped, sold or traded.";
pub const JUNK_LINE: &str = "Junk. Sell junk at a shop puts it on the counter, and Take all leaves it behind.";

/// A worn family: its id, its word, its grid cell (row, column) and its slots' labels; a pair splits the cell.
pub struct Family {
    pub id: &'static str,
    pub label: &'static str,
    pub row: usize,
    pub col: usize,
    pub slots: &'static [&'static str],
    pub pair: Option<[(&'static str, &'static str, &'static [&'static str]); 2]>,
    pub transport: bool,
}

/// `WORN_FAMILIES`: five rows, the left column worn top to toe, the right what is held and travelled with.
pub const WORN_FAMILIES: [Family; 10] = [
    Family { id: "head", label: "Head", row: 0, col: 0, slots: &["Head"], pair: None, transport: false },
    Family { id: "cloaks", label: "Cloaks", row: 1, col: 0, slots: &["Cloak"], pair: None, transport: false },
    Family {
        id: "chest",
        label: "Chest",
        row: 2,
        col: 0,
        slots: &["Chest, armor", "Chest, clothes"],
        pair: Some([("chestarmor", "Chest armor", &["Chest, armor"]), ("shirt", "Shirt", &["Chest, clothes"])]),
        transport: false,
    },
    Family {
        id: "arms",
        label: "Arms",
        row: 3,
        col: 0,
        slots: &["Left arm", "Right arm"],
        pair: Some([("larm", "Left arm", &["Left arm"]), ("rarm", "Right arm", &["Right arm"])]),
        transport: false,
    },
    Family { id: "hands", label: "Hands", row: 4, col: 0, slots: &["Gloves"], pair: None, transport: false },
    Family {
        id: "rhand",
        label: "R\u{b7}Weapon",
        row: 0,
        col: 2,
        slots: &["Right hand"],
        pair: None,
        transport: false,
    },
    Family {
        id: "lhand",
        label: "L\u{b7}Hand",
        row: 1,
        col: 2,
        slots: &["Light", "Left hand"],
        pair: None,
        transport: false,
    },
    Family {
        id: "legs",
        label: "Legs",
        row: 2,
        col: 2,
        slots: &["Legs, armor", "Legs, clothes"],
        pair: Some([("legarmor", "Leg armor", &["Legs, armor"]), ("pants", "Pants / skirt", &["Legs, clothes"])]),
        transport: false,
    },
    Family { id: "feet", label: "Feet", row: 3, col: 2, slots: &["Feet"], pair: None, transport: false },
    Family { id: "transport", label: "Travel", row: 4, col: 2, slots: &[], pair: None, transport: true },
];

/// `SHELF_GROUPS`: the accessory shelf's pairs `(label, slot label)`; the lantern's socket and the hidden-when-empty
/// "Other" are the last two.
pub const SHELF_GROUPS: [(&str, &str); 8] = [
    ("Amulets", "Amulet"),
    ("Rings", "Ring"),
    ("Bracelets", "Bracelet"),
    ("Bracers", "Bracer"),
    ("Marks", "Mark"),
    ("Crystals", "Crystal"),
    ("Lantern", ""),
    ("Other", "Unnamed"),
];

/// `TRANSPORT`: the travel cell's two halves `(id, label, empty word)`.
pub const TRANSPORT: [(&str, &str, &str); 2] = [("mount", "Mount", "On foot"), ("cart", "Cart", "None")];

/// The pack's empty page and the loot window's empty lines.
pub const PACK_EMPTY: &str = "Nothing in your pack fits this page.";
pub const GROUND_EMPTY: &str = "Nothing dropped here yet.";
pub const REMOTE_EMPTY: &str = "Empty.";
pub const FILTER_EMPTY: &str = "Nothing here matches.";

// ── the state ────────────────────────────────────────────────────────

/// Which list a pick is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Local,
    Remote,
}

/// An act on the card (`itemActs`); the app decides which stand and what each says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemAct {
    Wear,
    TakeOff,
    Use,
    Stow,
    Take,
    Drop,
    Belt,
    Insure,
    Hood,
    Drape,
    Quickslot1,
    Quickslot2,
    Swap,
    Hotbar,
    SetGem,
    Lock,
    Junk,
    Dismantle,
    Destroy,
    Salvage,
    Info,
    Link,
    BackToWallet,
}

/// One press on the card.
#[derive(Debug, Clone, PartialEq)]
pub struct CardAct {
    pub label: String,
    pub act: ItemAct,
    pub primary: bool,
    pub on: bool,
    pub disabled: bool,
}

/// The picked item's card (`infoCard`): name, meta, power lines, the lock/junk/bound/quest notes, stat pairs, acts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemCard {
    pub line: ItemLine,
    pub big: Option<TexId>,
    pub meta: Option<String>,
    pub powers: Vec<String>,
    pub notes: Vec<String>,
    pub stats: Vec<(String, String)>,
    pub acts: Vec<CardAct>,
}

/// A worn family's panel as the map shows it: the top piece and how many the family holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WornPanel {
    pub top: Option<ItemLine>,
    pub held: usize,
    /// The part's armour badge (`armourBadge`), as the app words it.
    pub armour: Option<String>,
    pub hood: bool,
}

/// One body of a loot pile (`pileTabs`).
#[derive(Debug, Clone, PartialEq)]
pub struct PileBody {
    pub name: String,
    pub count: usize,
    pub open: bool,
}

/// The side window (`remoteCol`).
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteSide {
    pub kind: RemoteKind,
    pub title: String,
    pub items: Vec<ItemLine>,
    pub weight: f64,
    pub capacity: Option<f64>,
    pub pile: Vec<PileBody>,
    /// The Wagon / Leave wagon press: shown with a cart; `using` lights it.
    pub wagon: Option<bool>,
    /// The Materials Bag / Close bag press.
    pub bag: Option<bool>,
    pub sort: bool,
    pub vault: bool,
    /// The filter's query, when the store filters (its menus are the app's).
    pub filter: Option<String>,
    /// Items exist but none match the filter.
    pub none_match: bool,
}

/// The batch salvage foot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Salvage {
    pub chosen: Vec<u64>,
    pub refused: Vec<u64>,
    pub shards: u32,
    /// Each sweep that would take something: its index in `BATCH_SWEEPS` and how many.
    pub sweeps: Vec<(usize, usize)>,
}

/// A question the window is asking (salvage, destroy, dismantle).
#[derive(Debug, Clone, PartialEq)]
pub struct Asking {
    pub lines: Vec<String>,
    pub yes: String,
}

/// The pack as the app hands it in, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryData {
    pub owner: Option<String>,
    /// The pack's own window (false: a loot window alone).
    pub open: bool,
    /// `PACK_PAGES` as `(label, count)`, and the one shown.
    pub tabs: Vec<(String, usize)>,
    pub tab: usize,
    pub page: Vec<ItemLine>,
    /// A row's quickslot or hotbar chip, by item.
    pub marks: Vec<(u64, String)>,
    /// The worn map's panels, by family id (`WORN_FAMILIES`, the pairs by their halves' ids).
    pub panels: Vec<(&'static str, WornPanel)>,
    /// The shelf's sockets by slot label: two each, the item or nothing.
    pub shelf: Vec<(&'static str, [Option<ItemLine>; 2])>,
    pub lantern: Option<(ItemLine, bool)>,
    pub mount: Option<ItemLine>,
    pub cart: Option<ItemLine>,
    pub using_wagon: bool,
    pub cape_shown: bool,
    pub doll: Option<TexId>,
    pub carry: (i64, i64),
    pub gold: u64,
    pub count: usize,
    pub picked: Option<(u64, Side, ItemCard)>,
    pub remote: Option<RemoteSide>,
    pub notice: Option<String>,
    pub salvage: Option<Salvage>,
    /// The Codex and Batch salvage presses stand (loot rarity on; something would break).
    pub codex: bool,
    pub batch: bool,
    /// The gold press stands (`goldMayGo`), and its field's text while it is open.
    pub gold_button: bool,
    pub gold_entry: Option<String>,
    /// The bag's door on the footer (a plain pack with no side window).
    pub bag_door: bool,
    pub asking: Option<Asking>,
    /// How far the character region (stacked only) and the dock's tile list are scrolled.
    pub scroll: [f64; 2],
}

/// Every press, as a request.
#[derive(Debug, Clone, PartialEq)]
pub enum InventoryRequest {
    Close,
    Sort,
    SortStore,
    Codex,
    BatchToggle,
    Tab(usize),
    /// A row or socket pressed: a pick (or, on a loot row, a take - the app's choice, as the JS's).
    Pick {
        id: u64,
        side: Side,
    },
    /// A worn panel pressed: cycle its family (`wornPanel`'s click).
    Worn(&'static str),
    Act {
        id: u64,
        act: ItemAct,
    },
    CardClose,
    Cape,
    Wagon,
    Bag,
    TakeAll,
    StashAll,
    FromVault,
    PileTab(usize),
    GoldButton,
    GoldGo,
    GoldAll,
    Sweep(usize),
    SalvageClear,
    SalvageGo,
    SalvageCancel,
    Yes,
    No,
    /// A press on the window's own ground: the card and the gold field go away.
    Away,
    /// A press outside both windows: closes the pack (`closeOnOutsideTap`).
    Outside,
}

/// Where a drag dropped (`dropIntent`): the app maps a pointer to one with `drop_target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropTarget {
    Body,
    Family(&'static str),
    Shelf,
    Dock,
    Remote,
}

// ── the layout ───────────────────────────────────────────────────────

/// The boxes the pack lays out: kept so `drop_target` reads the same geometry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PackLayout {
    pub win: Option<Rect>,
    /// The character region's view: the map and the shelf are cut to it.
    pub region: Rect,
    pub loot: Option<Rect>,
    pub map: Rect,
    pub shelf: Rect,
    pub dock: Rect,
}

fn loot_w(v: &View, rows: usize, paired: bool) -> f64 {
    if paired || rows <= LOOT_ONE_COLUMN {
        340.0_f64.min(v.w * 0.9)
    } else {
        680.0_f64.min(v.w * 0.94)
    }
}

/// The pack's frames: its window, and the loot window beside it (`.paired`).
pub fn layout(v: &View, d: &InventoryData) -> PackLayout {
    let loot_shown = d.remote.as_ref().is_some_and(|r| r.kind != RemoteKind::Ground || !r.items.is_empty());
    let paired = d.open && loot_shown && v.w > 640.0;
    let h = 660.0_f64.min(v.h * 0.94);
    let mut out = PackLayout::default();
    let lw = loot_w(v, d.remote.as_ref().map_or(0, |r| r.items.len()), paired);
    let pw = if paired { 1040.0_f64.min(v.w - 32.0 - 18.0 - 340.0) } else { 1040.0_f64.min(v.w * 0.95) };
    if d.open && paired {
        let total = pw + 18.0 + lw;
        let x = ((v.w - total) / 2.0).floor();
        let y = ((v.h - h) / 2.0).floor();
        out.win = Some(Rect::new(x, y, pw, h));
        let lh = h.min(700.0_f64.min(v.h * 0.86));
        out.loot = Some(Rect::new(x + pw + 18.0, ((v.h - lh) / 2.0).floor(), lw, lh));
    } else if d.open {
        out.win = Some(v.screen().centre(pw.floor(), h.floor()));
        if loot_shown {
            // a phone's stack: the loot window over the pack's foot
            let lh = (h * 0.5).floor();
            out.loot = Some(Rect::new(((v.w - lw) / 2.0).floor(), v.h - lh - 8.0, lw, lh));
        }
    } else if loot_shown {
        let lh = 700.0_f64.min(v.h * 0.86);
        out.loot = Some(v.screen().centre(lw.floor(), lh.floor()));
    }
    if let Some(win) = out.win {
        let body = Rect::new(win.x + 2.0, win.y + 54.0, win.w - 4.0, win.h - 54.0 - 42.0);
        let side = side_dock(v, win);
        let (main, dock) = if side {
            let dw = 380.0_f64.min((body.w * 0.4).max(300.0));
            let (d, m) = body.cut_right(dw);
            (m, d)
        } else {
            // stacked: the region keeps its content's height and scrolls inside what is left; the dock never takes
            // less than 45% of the pack
            let dh = (body.h * 0.45).max(body.h - REGION_H).floor();
            let (d, m) = body.cut_bottom(dh);
            (m, d)
        };
        out.dock = dock;
        out.region = main;
        let inner = Rect::new(main.x + 22.0, main.y + 12.0, main.w - 44.0, main.h - 28.0);
        let inner =
            if side { inner } else { Rect::new(inner.x, inner.y - d.scroll[0].max(0.0), inner.w, REGION_H - 28.0) };
        let shelf_h = 58.0_f64.min(inner.h * 0.22);
        let (shelf, map) = inner.cut_bottom(shelf_h + 10.0);
        out.map = map;
        out.shelf = Rect::new(shelf.x, shelf.y + 10.0, shelf.w, shelf_h);
    }
    out
}

/// The stacked region's own height: five 44px rows 8px apart, the shelf under them, the column's padding.
const REGION_H: f64 = 5.0 * 44.0 + 4.0 * 8.0 + 10.0 + 58.0 + 28.0;

/// Whether the dock stands beside the character region (`min-width: 1000px`). Departure: from an 840px window, not
/// a 1000px screen - stacked, the worn map's five rows had no room at 960 x 600 and the JS scrolls them instead.
fn side_dock(v: &View, win: Rect) -> bool {
    win.w >= 840.0 && v.h >= 440.0
}

/// What a drag released at `(x, y)` lands on.
pub fn drop_target(v: &View, d: &InventoryData, x: f64, y: f64) -> Option<DropTarget> {
    let l = layout(v, d);
    if l.loot.is_some_and(|r| r.contains(x, y)) {
        return Some(DropTarget::Remote);
    }
    if l.region.contains(x, y) && l.shelf.contains(x, y) {
        return Some(DropTarget::Shelf);
    }
    if l.region.contains(x, y) && l.map.contains(x, y) {
        for (fam, r) in family_boxes(l.map) {
            if r.contains(x, y) {
                return Some(DropTarget::Family(fam));
            }
        }
        return Some(DropTarget::Body);
    }
    if l.dock.contains(x, y) {
        return Some(DropTarget::Dock);
    }
    None
}

/// The map's grid: two flanks of five rows and the doll's column at 110:184 between them.
fn map_grid(map: Rect) -> (Rect, Rect, Rect) {
    let doll_w = (map.h * 110.0 / 184.0).min(map.w * 0.26).floor();
    let side = ((map.w - doll_w - 24.0) / 2.0).floor();
    let left = Rect::new(map.x, map.y, side, map.h);
    let doll = Rect::new(map.x + side + 12.0, map.y, doll_w, map.h);
    let right = Rect::new(map.right() - side, map.y, side, map.h);
    (left, doll, right)
}

fn family_boxes(map: Rect) -> Vec<(&'static str, Rect)> {
    let (left, _, right) = map_grid(map);
    let rows_l = left.rows(5, 8.0);
    let rows_r = right.rows(5, 8.0);
    WORN_FAMILIES.iter().map(|f| (f.id, if f.col == 0 { rows_l[f.row] } else { rows_r[f.row] })).collect()
}

fn panel<'a>(d: &'a InventoryData, id: &str) -> Option<&'a WornPanel> {
    d.panels.iter().find(|(f, _)| *f == id).map(|(_, p)| p)
}

/// A worn piece's picture in its tile `t`: no edge of its own (the panel is the frame), fitted to the tile less three
/// pixels a side (`SLOT_BOX.worn`: 28 in a 34px tile); its initials in a plain tile where it has no picture.
fn worn_picture(s: &mut Sheet<InventoryRequest>, v: &View, t: Rect, line: &ItemLine) {
    match line.icon {
        Some(tex) => picture(s, t.inset(3.0), tex, line.icon_cut, t.w.min(t.h) - 6.0),
        None => tile(s, v, t, &ItemLine { rarity: None, ..line.clone() }, Look::REST),
    }
}

/// A worn panel: its tile (or the open diamond), the family word over the piece's name, the count, the badge.
#[allow(clippy::too_many_arguments)]
fn worn_cell(
    s: &mut Sheet<InventoryRequest>,
    v: &View,
    r: Rect,
    id: &'static str,
    label: &str,
    p: Option<&WornPanel>,
    picked: Option<u64>,
    half: bool,
) {
    let k = v.kit();
    let filled = p.and_then(|p| p.top.as_ref());
    let on = filled.is_some_and(|l| Some(l.id) == picked);
    let look = if filled.is_some() { Look { on, ..v.look_at(r) } } else { Look::disabled(true) };
    s.boxed(r, Role::Tile, look);
    if let Some(t) = filled.and_then(|l| l.rarity) {
        rim(s, r, t.color());
    }
    let sl = v.measure.line_h(Face::Small);
    // a half too narrow for a row (the pair under 346px) is a little stack: the picture over its name on up to two
    // lines, the slot word only while empty
    let stacked = half && r.w * 2.0 + 6.0 < 346.0;
    if stacked {
        let words = match filled {
            Some(line) => line.name.as_str(),
            None => label,
        };
        let mut lines = v.measure.wrap(Face::Small, words, r.w - 8.0);
        if lines.len() > 2 {
            let rest = lines[1..].join(" ");
            lines = vec![lines[0].clone(), fit(v, Face::Small, &rest, r.w - 8.0)];
        }
        let text_h = lines.len() as f64 * sl;
        let ts = 28.0_f64.min(r.h - 11.0 - text_h).max(0.0);
        let top = r.y + (r.h - ts - 3.0 - text_h) / 2.0;
        let t = Rect::new(r.x + (r.w - ts) / 2.0, top, ts, ts);
        let ink = match filled {
            Some(line) => {
                worn_picture(s, v, t, line);
                line.rarity.map_or(k.ink(Role::Tile, look), |t| k.tinted(t.color()))
            }
            None => {
                s.label(v, t, "\u{25c7}", Face::Body, k.dim());
                k.dim()
            }
        };
        for (i, l) in lines.into_iter().enumerate() {
            let text = if filled.is_some() { l } else { l.to_uppercase() };
            s.text(r.x + r.w / 2.0, t.bottom() + 3.0 + i as f64 * sl, text, Face::Small, ink, Align::Centre);
        }
    } else {
        let ts = if half { 34.0_f64.min(r.h - 8.0) } else { 40.0_f64.min(r.h - 8.0) };
        let t = Rect::new(r.x + 8.0, r.y + (r.h - ts) / 2.0, ts, ts);
        match filled {
            Some(line) => worn_picture(s, v, t, line),
            None => s.label(v, t, "\u{25c7}", Face::Body, k.dim()),
        }
        let tx = t.right() + 8.0;
        let room = (r.right() - tx - 6.0).max(0.0);
        match filled {
            Some(line) => {
                let y = r.y + (r.h - 2.0 * sl) / 2.0;
                s.text(tx, y, fit(v, Face::Small, &label.to_uppercase(), room), Face::Small, k.dim(), Align::Left);
                let ink = line.rarity.map_or(k.ink(Role::Tile, look), |t| k.tinted(t.color()));
                s.text(tx, y + sl, fit(v, Face::Small, &line.name, room), Face::Small, ink, Align::Left);
            }
            None => {
                let word = fit(v, Face::Small, &label.to_uppercase(), room);
                s.text(tx, r.y + (r.h - sl) / 2.0, word, Face::Small, k.dim(), Align::Left);
            }
        }
    }
    if let Some(p) = p {
        if p.held > 1 {
            s.text(r.right() - 5.0, r.y + 4.0, p.held.to_string(), Face::Small, k.brass(), Align::Right);
        }
        if let Some(a) = &p.armour {
            // a stacked half's name runs along its foot, so its armour stands in the top corner
            if stacked {
                s.text(r.x + 5.0, r.y + 4.0, a.clone(), Face::Small, k.dim(), Align::Left);
            } else {
                s.text(r.right() - 5.0, r.bottom() - sl - 3.0, a.clone(), Face::Small, k.dim(), Align::Right);
            }
        }
        if p.hood {
            s.text(r.x + 4.0, r.bottom() - sl - 2.0, "Hood", Face::Small, k.brass(), Align::Left);
        }
    }
    if filled.is_some() {
        s.hit(r, InventoryRequest::Worn(id));
    }
}

fn character(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, l: &PackLayout) {
    s.clip(l.region);
    region(s, v, d, l);
    s.unclip();
}

fn region(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, l: &PackLayout) {
    let k = v.kit();
    let picked = d.picked.as_ref().map(|p| p.0);
    let (_, doll, _) = map_grid(l.map);
    match d.doll {
        Some(tex) => {
            // the figure keeps its 110:184 shape: a column narrower than that shape draws it shorter, centred
            let (w, h) = (doll.w.min(doll.h * 110.0 / 184.0), doll.h.min(doll.w * 184.0 / 110.0));
            s.image(Rect::new(doll.x + (doll.w - w) / 2.0, doll.y + (doll.h - h) / 2.0, w, h), tex)
        }
        None => {
            s.boxed(doll, Role::Well, Look::REST);
            s.label(v, doll, "Avatar", Face::Small, k.dim());
        }
    }
    for (fam, r) in family_boxes(l.map) {
        let f = WORN_FAMILIES.iter().find(|f| f.id == fam).expect("family");
        if f.transport {
            let halves = r.columns(2, 6.0);
            for (i, (id, label, empty)) in TRANSPORT.iter().enumerate() {
                let item = if i == 0 { d.mount.as_ref() } else { d.cart.as_ref() };
                let hr = halves[i];
                let on = i == 1 && d.using_wagon && item.is_some();
                let look = if item.is_some() { Look { on, ..v.look_at(hr) } } else { Look::disabled(true) };
                s.boxed(hr, Role::Tile, look);
                let sl = v.measure.line_h(Face::Small);
                let room = hr.w - 12.0;
                s.text(
                    hr.x + 6.0,
                    hr.y + (hr.h - 2.0 * sl) / 2.0,
                    label.to_uppercase(),
                    Face::Small,
                    k.dim(),
                    Align::Left,
                );
                let name = item.map_or(*empty, |l| l.name.as_str());
                s.text(
                    hr.x + 6.0,
                    hr.y + (hr.h - 2.0 * sl) / 2.0 + sl,
                    fit(v, Face::Small, name, room),
                    Face::Small,
                    k.body(),
                    Align::Left,
                );
                if *id == "cart" && item.is_some() {
                    s.hit(hr, InventoryRequest::Wagon);
                }
            }
            continue;
        }
        if let Some(pair) = f.pair {
            let halves = r.columns(2, 6.0);
            for (i, (hid, hlabel, _)) in pair.iter().enumerate() {
                worn_cell(s, v, halves[i], hid, hlabel, panel(d, hid), picked, true);
            }
        } else {
            worn_cell(s, v, r, f.id, f.label, panel(d, f.id), picked, false);
        }
        if f.id == "cloaks" {
            // the cape switch: an eye in the panel's bottom-right corner, struck through while hidden
            let e = Rect::new(r.right() - 24.0, r.bottom() - 22.0, 20.0, 18.0);
            let ink = if d.cape_shown { k.brass() } else { k.dim() };
            s.label(v, e, if d.cape_shown { "o" } else { "ø" }, Face::Small, ink);
            s.hit(e, InventoryRequest::Cape);
        }
    }
    // the accessory shelf: labelled pairs of sockets
    let groups: Vec<(&str, Vec<Option<ItemLine>>, bool)> = SHELF_GROUPS
        .iter()
        .filter_map(|(label, slot)| {
            if slot.is_empty() {
                return Some((
                    *label,
                    vec![d.lantern.as_ref().map(|l| l.0.clone())],
                    d.lantern.as_ref().is_some_and(|l| !l.1),
                ));
            }
            let socks = d.shelf.iter().find(|(s, _)| s == slot).map(|(_, p)| p.to_vec()).unwrap_or(vec![None, None]);
            if *slot == "Unnamed" && socks.iter().all(|x| x.is_none()) {
                return None;
            }
            Some((*label, socks, false))
        })
        .collect();
    let cells = l.shelf.columns(groups.len(), 10.0);
    let sl = v.measure.line_h(Face::Small);
    for ((label, socks, unlit), cell) in groups.iter().zip(cells) {
        let size = ((cell.h - sl - 4.0).min((cell.w - 4.0) / 2.0)).clamp(0.0, 56.0).floor();
        let n = socks.len() as f64;
        let x0 = cell.x + (cell.w - n * size - (n - 1.0) * 4.0) / 2.0;
        for (i, sock) in socks.iter().enumerate() {
            let r = Rect::new(x0 + i as f64 * (size + 4.0), cell.y, size, size);
            match sock {
                Some(line) => {
                    let look = Look { on: Some(line.id) == picked, ..v.look_at(r) };
                    tile(s, v, r, line, look);
                    if *unlit {
                        s.fill(r.inset(2.0), c("rgba(0,0,0,0.4)"));
                    }
                    s.hit(r, InventoryRequest::Pick { id: line.id, side: Side::Local });
                }
                None => {
                    s.boxed(r, Role::Tile, Look::disabled(true));
                    s.label(v, r, "\u{25c7}", Face::Small, k.dim());
                }
            }
        }
        s.text(
            cell.x + cell.w / 2.0,
            cell.y + size + 3.0,
            fit(v, Face::Small, &label.to_uppercase(), cell.w),
            Face::Small,
            k.dim(),
            Align::Centre,
        );
    }
}

/// The dock's tab columns: three by three beside the region (`.packtabs`); stacked, five a row, so a short window
/// keeps a row of tiles under them.
fn tab_cols(side: bool) -> usize {
    if side {
        3
    } else {
        5
    }
}

/// The dock's parts: the tab strip, the foot under the list, and the tile grid's view.
fn dock_parts(d: &InventoryData, r: Rect, side: bool) -> (Rect, Rect, Rect) {
    let rows = d.tabs.len().div_ceil(tab_cols(side)).max(1);
    let (strip, rest) = r.cut_top(rows as f64 * 36.0 + 2.0);
    let store = d.remote.as_ref().is_some_and(|r| r.kind.is_store());
    let foot_h = if d.salvage.is_some() {
        2.0 * (ACT_H - 8.0) + 18.0
    } else if store {
        ACT_H + 10.0
    } else {
        0.0
    };
    let (foot, list) = rest.cut_bottom(foot_h);
    (strip, foot, Rect::new(list.x + 10.0, list.y + 8.0, list.w - 20.0, list.h - 16.0))
}

/// The tile grid's slot and how many stand a row.
fn grid_shape(v: &View, grid: Rect) -> (f64, usize) {
    let slot = if v.w <= 640.0 { 56.0 } else { 64.0 };
    (slot, (((grid.w + 6.0) / (slot + 6.0)).floor() as usize).max(1))
}

/// How far the character region (stacked) and the dock's tile list run past their views, for the app's scroll clamp.
pub fn scroll_max(v: &View, d: &InventoryData) -> [f64; 2] {
    let l = layout(v, d);
    let Some(win) = l.win else { return [0.0; 2] };
    let side = side_dock(v, win);
    let region = if side { 0.0 } else { (REGION_H - l.region.h).max(0.0) };
    let (_, _, grid) = dock_parts(d, l.dock, side);
    let (slot, per) = grid_shape(v, grid);
    let list = (d.page.len().div_ceil(per) as f64 * (slot + 6.0) - 6.0 - grid.h).max(0.0);
    [region, list]
}

fn dock(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, r: Rect, side: bool) {
    let k = v.kit();
    s.fill(r, c("rgba(0,0,0,0.25)"));
    let per_row = tab_cols(side);
    let (strip, foot, grid) = dock_parts(d, r, side);
    let tab_h = 36.0;
    s.fill(Rect::new(strip.x, strip.bottom() - 2.0, strip.w, 2.0), c("rgba(125,116,96,0.3)"));
    let inner = strip.inset(0.0);
    let cols = Rect::new(inner.x + 8.0, inner.y, inner.w - 16.0, inner.h - 2.0).columns(per_row, 6.0);
    for (i, (label, n)) in d.tabs.iter().enumerate() {
        let col = cols[i % per_row];
        let tr = Rect::new(col.x, col.y + (i / per_row) as f64 * tab_h, col.w, tab_h);
        let on = i == d.tab;
        let look = Look { on, ..v.look_at(tr) };
        s.boxed(tr, Role::Tab, look);
        let ink = if *n == 0 && !on { k.dim() } else { k.ink(Role::Tab, look) };
        let count = n.to_string();
        let cw = v.measure.width(Face::Small, &count);
        let y = tr.y + (tr.h - v.measure.line_h(Face::Small)) / 2.0;
        s.text(
            tr.x + 6.0,
            y,
            fit(v, Face::Small, &label.to_uppercase(), tr.w - cw - 16.0),
            Face::Small,
            ink,
            Align::Left,
        );
        s.text(tr.right() - 6.0, y, count, Face::Small, k.dim(), Align::Right);
        s.hit(tr, InventoryRequest::Tab(i));
    }
    // the foot under the list: Stash all, or the batch salvage foot
    let store = d.remote.as_ref().is_some_and(|r| r.kind.is_store());
    if let Some(sv) = &d.salvage {
        salvage_foot(s, v, sv, foot);
    } else if store {
        let w = (v.measure.width(Face::Small, "Stash all") + 28.0).ceil();
        let r = Rect::new(foot.x + (foot.w - w) / 2.0, foot.y + 6.0, w, ACT_H - 8.0);
        small_button(s, v, r, "Stash all", Role::Button, Look::REST, InventoryRequest::StashAll);
    }
    // the tile grid: 64px slots, 6px gaps, 8px 10px padding, scrolled inside its view
    if d.page.is_empty() {
        s.para(v, Rect::new(grid.x + 6.0, grid.y + 4.0, grid.w - 12.0, 40.0), PACK_EMPTY, Face::Small, k.dim());
        return;
    }
    let (slot, per) = grid_shape(v, grid);
    let picked = d.picked.as_ref().filter(|p| p.1 == Side::Local).map(|p| p.0);
    let top = grid.y - d.scroll[1].max(0.0);
    s.clip(Rect::new(grid.x - 4.0, grid.y - 4.0, grid.w + 8.0, grid.h + 8.0));
    for (i, line) in d.page.iter().enumerate() {
        let r = Rect::new(grid.x + (i % per) as f64 * (slot + 6.0), top + (i / per) as f64 * (slot + 6.0), slot, slot);
        if r.bottom() < grid.y - 4.0 || r.y > grid.bottom() + 4.0 {
            continue;
        }
        let chosen = d.salvage.as_ref().is_some_and(|sv| sv.chosen.contains(&line.id));
        let refused = d.salvage.as_ref().is_some_and(|sv| sv.refused.contains(&line.id));
        let look = Look { on: Some(line.id) == picked || chosen, ..v.look_at(r) };
        tile(s, v, r, line, look);
        if let Some((_, m)) = d.marks.iter().find(|(id, _)| *id == line.id) {
            s.text(r.x + 3.0, r.y + 2.0, m.clone(), Face::Small, k.brass(), Align::Left);
        }
        if chosen {
            s.text(r.right() - 3.0, r.y + 2.0, "\u{2713}", Face::Small, k.gold(), Align::Right);
        }
        if refused {
            s.fill(r, c("rgba(10,12,17,0.55)"));
        }
        s.hit(r, InventoryRequest::Pick { id: line.id, side: Side::Local });
    }
    s.unclip();
}

fn salvage_foot(s: &mut Sheet<InventoryRequest>, v: &View, sv: &Salvage, foot: Rect) {
    let k = v.kit();
    let word = if sv.chosen.is_empty() { BATCH_HINT.to_string() } else { batch_count(sv.chosen.len(), sv.shards) };
    let h = ACT_H - 8.0;
    s.text(
        foot.x + foot.w / 2.0,
        foot.y + 4.0,
        fit(v, Face::Small, &word, foot.w - 8.0),
        Face::Small,
        k.body(),
        Align::Centre,
    );
    let mut presses: Vec<(String, Role, Look, InventoryRequest)> = sv
        .sweeps
        .iter()
        .filter(|(i, n)| *i < BATCH_SWEEPS.len() && *n > 0)
        .map(|(i, n)| (format!("{} ({n})", BATCH_SWEEPS[*i]), Role::Button, Look::REST, InventoryRequest::Sweep(*i)))
        .collect();
    if !sv.chosen.is_empty() {
        presses.push(("Clear".into(), Role::Button, Look::REST, InventoryRequest::SalvageClear));
    }
    presses.push((
        format!("Salvage {}", sv.chosen.len()),
        Role::Primary,
        Look::disabled(sv.chosen.is_empty()),
        InventoryRequest::SalvageGo,
    ));
    presses.push(("Cancel".into(), Role::Button, Look::REST, InventoryRequest::SalvageCancel));
    // two rows when one will not hold them
    let widths: Vec<f64> = presses.iter().map(|p| (v.measure.width(Face::Small, &p.0) + 20.0).ceil()).collect();
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, w) in widths.iter().enumerate() {
        if used + w > foot.w - 12.0 && !rows.last().expect("row").is_empty() {
            rows.push(Vec::new());
            used = 0.0;
        }
        rows.last_mut().expect("row").push(i);
        used += w + 6.0;
    }
    let ys = foot.y + 4.0 + v.measure.line_h(Face::Small) + 2.0;
    for (ri, row) in rows.iter().take(2).enumerate() {
        let total: f64 = row.iter().map(|i| widths[*i] + 6.0).sum::<f64>() - 6.0;
        let mut x = foot.x + (foot.w - total) / 2.0;
        for i in row {
            let (word, role, look, req) = presses[*i].clone();
            let r = Rect::new(x, ys + ri as f64 * (h + 4.0), widths[*i], h);
            small_button(s, v, r, &word, role, look, req);
            x += widths[*i] + 6.0;
        }
    }
}

/// A short `.act` whose word is the small face (the foot's, the footer's).
fn small_button(
    s: &mut Sheet<InventoryRequest>,
    v: &View,
    r: Rect,
    word: &str,
    role: Role,
    base: Look,
    req: InventoryRequest,
) {
    let look = Look { on: base.on, disabled: base.disabled, ..if base.disabled { Look::REST } else { v.look_at(r) } };
    s.boxed(r, role, look);
    s.label(v, r, word, Face::Small, v.kit().ink(role, look));
    if !base.disabled {
        s.hit(r, req);
    }
}

fn footer(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, win: Rect) -> Rect {
    let k = v.kit();
    let bar = Rect::new(win.x + 2.0, win.bottom() - 42.0, win.w - 4.0, 40.0);
    s.fill(bar, c("rgba(0,0,0,0.3)"));
    s.fill(Rect::new(bar.x, bar.y, bar.w, 2.0), c("rgba(125,116,96,0.35)"));
    let sl = v.measure.line_h(Face::Small);
    let y = bar.y + (bar.h - sl) / 2.0 + 1.0;
    s.text(bar.x + 16.0, y, plural(d.count, "item").to_uppercase(), Face::Small, k.dim(), Align::Left);
    let mut x = bar.right() - 16.0;
    if d.bag_door {
        let w = (v.measure.width(Face::Small, "Materials Bag") + 24.0).ceil();
        small_button(
            s,
            v,
            Rect::new(x - w, bar.y + 4.0, w, 32.0),
            "Materials Bag",
            Role::Button,
            Look::REST,
            InventoryRequest::Bag,
        );
        x -= w + 12.0;
    }
    if d.gold_button {
        let verb = format!("{} gold", d.remote.as_ref().map_or("Drop", |r| r.kind.gold_verb()));
        let w = (v.measure.width(Face::Small, &verb) + 24.0).ceil();
        let role = if d.gold_entry.is_some() { Role::Primary } else { Role::Button };
        small_button(
            s,
            v,
            Rect::new(x - w, bar.y + 4.0, w, 32.0),
            &verb,
            role,
            Look::REST,
            InventoryRequest::GoldButton,
        );
        x -= w + 12.0;
    }
    let gold = group_thousands(d.gold);
    s.text(
        x,
        bar.y + (bar.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0,
        gold.clone(),
        Face::Body,
        k.body(),
        Align::Right,
    );
    x -= v.measure.width(Face::Body, &gold) + 8.0;
    s.text(x, y, "GOLD", Face::Small, k.dim(), Align::Right);
    x -= v.measure.width(Face::Small, "GOLD") + 22.0;
    // the carry meter: blood past four fifths
    let (now, max) = d.carry;
    let mw = 140.0_f64.min((x - bar.x - 300.0).max(40.0));
    let meter = Rect::new(x - mw, bar.y + (bar.h - 8.0) / 2.0, mw, 8.0);
    s.boxed(meter, Role::Well, Look::REST);
    let frac = if max > 0 { now as f64 / max as f64 } else { 0.0 };
    let heavy = max > 0 && frac >= 0.8;
    s.meter(meter.inset(2.0), frac, c(if heavy { "#8c3a32" } else { "#d8cfae" }));
    x = meter.x - 10.0;
    let cw = format!("{now} / {max}");
    s.text(
        x,
        bar.y + (bar.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0,
        cw.clone(),
        Face::Body,
        k.body(),
        Align::Right,
    );
    x -= v.measure.width(Face::Body, &cw) + 8.0;
    s.text(x, y, "CARRY WEIGHT", Face::Small, k.dim(), Align::Right);
    bar
}

/// `toLocaleString()` for a whole number, in English.
pub fn group_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn gold_field(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, bar: Rect, text: &str) {
    let k = v.kit();
    let verb = d.remote.as_ref().map_or("Drop", |r| r.kind.gold_verb());
    let w = 300.0_f64.min(bar.w - 32.0);
    let h = 22.0 + ACT_H + 12.0 + ACT_H + v.measure.line_h(Face::Small) + 10.0;
    let r = Rect::new(bar.right() - 16.0 - w, bar.y - 8.0 - h, w, h);
    s.boxed(r, Role::Panel, Look::REST);
    let input = Rect::new(r.x + 14.0, r.y + 12.0, r.w - 28.0, ACT_H);
    s.boxed(input, Role::Input, Look { focus: true, ..Look::REST });
    s.text(
        input.x + 10.0,
        input.y + (ACT_H - v.measure.line_h(Face::Body)) / 2.0 + 2.0,
        text.to_string(),
        Face::Body,
        k.body(),
        Align::Left,
    );
    let halves = Rect::new(r.x + 14.0, input.bottom() + 12.0, r.w - 28.0, ACT_H).columns(2, 8.0);
    s.button(v, halves[0], verb, Role::Primary, Look::REST, InventoryRequest::GoldGo);
    s.button(v, halves[1], &format!("{verb} all"), Role::Button, Look::disabled(d.gold < 1), InventoryRequest::GoldAll);
    let note = format!("{} gold in the purse", group_thousands(d.gold));
    s.text(r.x + r.w / 2.0, halves[0].bottom() + 6.0, note, Face::Small, k.dim(), Align::Centre);
}

fn loot_window(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, r: Rect, rs: &RemoteSide) {
    let k = v.kit();
    s.boxed(r, Role::Window, Look::REST);
    s.hit(r, InventoryRequest::Away);
    let mut y = r.y + 2.0;
    if rs.pile.len() > 1 {
        let tabs = Rect::new(r.x + 8.0, y + 6.0, r.w - 16.0, 30.0).columns(rs.pile.len(), 4.0);
        for (i, (b, tr)) in rs.pile.iter().zip(tabs).enumerate() {
            let look = Look { on: b.open, ..v.look_at(tr) };
            s.boxed(tr, Role::Tab, look);
            let word = if b.open { b.name.clone() } else { format!("{} {}", b.name, b.count) };
            s.label(v, tr, &fit(v, Face::Small, &word, tr.w - 6.0), Face::Small, k.ink(Role::Tab, look));
            if !b.open {
                s.hit(tr, InventoryRequest::PileTab(i));
            }
        }
        y += 40.0;
    }
    // the head: a centred stack - the title, the count, the presses
    y += 14.0;
    s.label(
        v,
        Rect::new(r.x, y, r.w, v.measure.line_h(Face::Body)),
        &fit(v, Face::Body, &rs.title.to_uppercase(), r.w - 24.0),
        Face::Body,
        k.body(),
    );
    y += v.measure.line_h(Face::Body);
    let meta = remote_meta(rs.items.len(), rs.weight, rs.capacity);
    s.text(r.x + r.w / 2.0, y, fit(v, Face::Small, &meta, r.w - 24.0), Face::Small, k.dim(), Align::Centre);
    y += v.measure.line_h(Face::Small) + 10.0;
    let mut presses: Vec<(String, Role, InventoryRequest)> = Vec::new();
    if let Some(using) = rs.wagon {
        presses.push((
            if using { "Leave wagon" } else { "Wagon" }.into(),
            if using { Role::Primary } else { Role::Button },
            InventoryRequest::Wagon,
        ));
    }
    if let Some(using) = rs.bag {
        presses.push((
            if using { "Close bag" } else { "Materials Bag" }.into(),
            if using { Role::Primary } else { Role::Button },
            InventoryRequest::Bag,
        ));
    }
    if rs.kind.is_store() {
        presses.push(("Take all".into(), Role::Button, InventoryRequest::TakeAll));
    }
    if rs.sort && rs.items.len() > 1 {
        presses.push(("Sort".into(), Role::Button, InventoryRequest::SortStore));
    }
    if rs.vault {
        presses.push(("From the vault".into(), Role::Button, InventoryRequest::FromVault));
    }
    if !presses.is_empty() {
        let widths: Vec<f64> = presses.iter().map(|p| (v.measure.width(Face::Small, &p.0) + 20.0).ceil()).collect();
        let total: f64 = widths.iter().sum::<f64>() + 6.0 * (widths.len() as f64 - 1.0);
        let mut x = r.x + ((r.w - total) / 2.0).max(8.0);
        for ((word, role, req), w) in presses.into_iter().zip(widths) {
            if x + w > r.right() - 6.0 {
                break;
            }
            small_button(s, v, Rect::new(x, y, w, 32.0), &word, role, Look::REST, req);
            x += w + 6.0;
        }
        y += 32.0 + 10.0;
    }
    s.fill(Rect::new(r.x + 2.0, y, r.w - 4.0, 2.0), c("rgba(125,116,96,0.3)"));
    y += 8.0;
    if let Some(q) = &rs.filter {
        let f = Rect::new(r.x + 12.0, y, r.w - 24.0, 32.0);
        s.boxed(f, Role::Input, Look::REST);
        let (word, ink) = if q.is_empty() { ("Filter by name", k.dim()) } else { (q.as_str(), k.body()) };
        s.text(
            f.x + 8.0,
            f.y + (f.h - v.measure.line_h(Face::Small)) / 2.0,
            word.to_string(),
            Face::Small,
            ink,
            Align::Left,
        );
        y += 38.0;
    }
    if d.open && rs.kind.is_store() && rs.kind != RemoteKind::Container {
        y += s.para(v, Rect::new(r.x + 14.0, y, r.w - 28.0, 0.0), rs.kind.shift_hint(), Face::Small, k.dim()) + 6.0;
    }
    let list = Rect::new(r.x + 6.0, y, r.w - 12.0, r.bottom() - 10.0 - y);
    if rs.items.is_empty() {
        let word = if rs.kind == RemoteKind::Ground { GROUND_EMPTY } else { REMOTE_EMPTY };
        s.para(v, list.inset(8.0), word, Face::Small, k.dim());
        return;
    }
    if rs.none_match {
        s.para(v, list.inset(8.0), FILTER_EMPTY, Face::Small, k.dim());
        return;
    }
    let two = r.w >= 600.0 && rs.items.len() > LOOT_ONE_COLUMN;
    let cols = if two { list.columns(2, 6.0) } else { vec![list] };
    let per_col = if two { rs.items.len().div_ceil(2) } else { rs.items.len() };
    let row_h = 48.0;
    let picked = d.picked.as_ref().filter(|p| p.1 == Side::Remote).map(|p| p.0);
    for (i, line) in rs.items.iter().enumerate() {
        let col = cols[i / per_col.max(1)];
        let rr = Rect::new(col.x, col.y + (i % per_col.max(1)) as f64 * (row_h + 2.0), col.w, row_h);
        if rr.bottom() > list.bottom() {
            continue;
        }
        item_row(
            s,
            v,
            rr,
            line,
            Some(line.id) == picked,
            None,
            true,
            InventoryRequest::Pick { id: line.id, side: Side::Remote },
        );
    }
}

fn card(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, frame: Rect, anchor: Rect) {
    let Some((id, _, cd)) = &d.picked else { return };
    let k = v.kit();
    let w = 320.0_f64.min(frame.w - 20.0);
    let inner = w - 36.0;
    let lh = v.measure.line_h(Face::Small);
    let bl = v.measure.line_h(Face::Body);
    // measure first: the card is as tall as its words, never taller than its band
    let mut lines: Vec<(String, Face, crate::kit::Ink)> = Vec::new();
    if let Some(m) = &cd.meta {
        for l in v.measure.wrap(Face::Small, m, inner) {
            lines.push((l, Face::Small, k.dim()));
        }
    }
    for p in &cd.powers {
        for l in v.measure.wrap(Face::Small, p, inner) {
            lines.push((l, Face::Small, k.tinted(c("#d8cfae"))));
        }
    }
    for n in &cd.notes {
        for l in v.measure.wrap(Face::Small, n, inner) {
            lines.push((l, Face::Small, k.tinted(c("#c5bda2"))));
        }
    }
    let act_rows = acts_rows(v, &cd.acts, inner);
    let big = if cd.big.is_some() { 64.0 } else { 0.0 };
    let stats_h = cd.stats.len().div_ceil(2) as f64 * (lh + 4.0);
    let h =
        (14.0 + big + bl + 10.0 + lines.len() as f64 * lh + 8.0 + stats_h + 10.0 + act_rows.len() as f64 * 40.0 + 14.0)
            .min(frame.h - 20.0);
    let mut x = anchor.right() + 12.0;
    if x + w > frame.right() - 10.0 {
        x = anchor.x - w - 12.0;
    }
    x = x.max(frame.x + 10.0);
    let y = (anchor.y + anchor.h / 2.0 - h / 2.0).clamp(frame.y + 10.0, frame.bottom() - 10.0 - h);
    let r = Rect::new(x.floor(), y.floor(), w, h);
    s.boxed(r, Role::Panel, Look::REST);
    s.hit(r, InventoryRequest::Pick { id: *id, side: d.picked.as_ref().expect("picked").1 });
    let mut cy = r.y + 14.0;
    if let Some(tex) = cd.big {
        picture(s, Rect::new(r.x + (w - 56.0) / 2.0, cy, 56.0, 56.0), tex, cd.line.icon_cut, 56.0);
        cy += big;
    }
    let ink = cd.line.rarity.map_or(k.body(), |t| k.tinted(t.color()));
    s.text(r.x + w / 2.0, cy, fit(v, Face::Body, &cd.line.name.to_uppercase(), inner), Face::Body, ink, Align::Centre);
    cy += bl + 2.0;
    s.fill(Rect::new(r.x + 18.0, cy, inner, 2.0), c("rgba(125,116,96,0.5)"));
    cy += 8.0;
    let foot = r.bottom() - 14.0 - act_rows.len() as f64 * 40.0;
    for (l, face, ink) in &lines {
        if cy + lh > foot - stats_h {
            break;
        }
        s.text(r.x + w / 2.0, cy, l.clone(), *face, *ink, Align::Centre);
        cy += lh;
    }
    cy += 6.0;
    for (i, (key, val)) in cd.stats.iter().enumerate() {
        let col = i % 2;
        let cx = r.x + 18.0 + col as f64 * inner / 2.0;
        let ry = cy + (i / 2) as f64 * (lh + 4.0);
        if ry + lh > foot {
            break;
        }
        s.text(cx, ry, key.to_uppercase(), Face::Small, k.dim(), Align::Left);
        s.text(cx + inner / 2.0 - 8.0, ry, fit(v, Face::Small, val, inner / 4.0), Face::Small, k.body(), Align::Right);
    }
    let mut ay = foot;
    for row in act_rows {
        let total: f64 = row.iter().map(|(_, w)| *w).sum::<f64>() + 6.0 * (row.len() as f64 - 1.0);
        let mut ax = r.x + (w - total) / 2.0;
        for (i, aw) in row {
            let a = &cd.acts[i];
            let role = if a.primary { Role::Primary } else { Role::Button };
            let look = Look { on: a.on, disabled: a.disabled, ..Look::REST };
            small_button(
                s,
                v,
                Rect::new(ax, ay + 2.0, aw, 34.0),
                &a.label,
                role,
                look,
                InventoryRequest::Act { id: *id, act: a.act },
            );
            ax += aw + 6.0;
        }
        ay += 40.0;
    }
}

fn acts_rows(v: &View, acts: &[CardAct], room: f64) -> Vec<Vec<(usize, f64)>> {
    let mut rows: Vec<Vec<(usize, f64)>> = Vec::new();
    let mut used = room;
    for (i, a) in acts.iter().enumerate() {
        let w = (v.measure.width(Face::Small, &a.label) + 20.0).max(64.0).ceil();
        if used + w > room {
            rows.push(Vec::new());
            used = 0.0;
        }
        rows.last_mut().expect("row").push((i, w));
        used += w + 6.0;
    }
    rows
}

/// The pack, built.
pub fn sheet(v: &View, d: &InventoryData) -> Sheet<InventoryRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let l = layout(v, d);
    s.hit(v.screen(), InventoryRequest::Outside);
    if let Some(win) = l.win {
        s.boxed(win, Role::Window, Look::REST);
        s.hit(win, InventoryRequest::Away);
        // the head: PACK and whose, then the presses at the right
        let head = Rect::new(win.x + 2.0, win.y + 2.0, win.w - 4.0, 52.0);
        s.fill(Rect::new(head.x, head.bottom() - 2.0, head.w, 2.0), c("rgba(125,116,96,0.35)"));
        let mut presses: Vec<(String, Role, InventoryRequest)> = Vec::new();
        if d.salvage.is_none() {
            presses.push(("Sort".into(), Role::Button, InventoryRequest::Sort));
        }
        if d.codex {
            presses.push(("Codex".into(), Role::Button, InventoryRequest::Codex));
            if d.batch || d.salvage.is_some() {
                let role = if d.salvage.is_some() { Role::Primary } else { Role::Button };
                presses.push((BATCH_LABEL.into(), role, InventoryRequest::BatchToggle));
            }
        }
        presses.push(("Close".into(), Role::Button, InventoryRequest::Close));
        let widths: Vec<f64> = presses.iter().map(|p| (v.measure.width(Face::Small, &p.0) + 24.0).ceil()).collect();
        let mut x = head.right() - 16.0 - widths.iter().sum::<f64>() - 8.0 * (widths.len() as f64 - 1.0);
        let title_room = (x - head.x - 16.0 - 62.0).max(0.0);
        for ((word, role, req), w) in presses.into_iter().zip(widths) {
            small_button(&mut s, v, Rect::new(x, head.y + 8.0, w, 34.0), &word, role, Look::REST, req);
            x += w + 8.0;
        }
        let ty = head.y + (head.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0;
        s.fill(Rect::new(head.x + 16.0, head.y + head.h / 2.0 - 1.0, 48.0, 2.0), c("rgba(125,116,96,0.7)"));
        let mut title = "PACK".to_string();
        if let Some(n) = &d.owner {
            title += &format!("  {n}");
        }
        s.text(head.x + 78.0, ty, fit(v, Face::Body, &title, title_room), Face::Body, k.body(), Align::Left);
        character(&mut s, v, d, &l);
        if side_dock(v, win) {
            s.fill(Rect::new(l.dock.x - 2.0, l.dock.y, 2.0, l.dock.h), c("rgba(125,116,96,0.35)"));
        } else {
            s.fill(Rect::new(l.dock.x, l.dock.y - 2.0, l.dock.w, 2.0), c("rgba(125,116,96,0.35)"));
        }
        dock(&mut s, v, d, l.dock, side_dock(v, win));
        let bar = footer(&mut s, v, d, win);
        if let Some(text) = &d.gold_entry {
            if d.gold_button {
                gold_field(&mut s, v, d, bar, text);
            }
        }
        if let Some(n) = &d.notice {
            notice(&mut s, v, win, n);
        }
    }
    if let (Some(lr), Some(rs)) = (l.loot, d.remote.as_ref()) {
        loot_window(&mut s, v, d, lr, rs);
        if l.win.is_none() {
            if let Some(n) = &d.notice {
                notice(&mut s, v, lr, n);
            }
        }
    }
    if let Some((id, side, _)) = &d.picked {
        let frame = if *side == Side::Remote && l.win.is_none() { l.loot } else { l.win.or(l.loot) };
        if let Some(frame) = frame {
            let anchor = s
                .hits()
                .into_iter()
                .rev()
                .find(|(_, r)| matches!(r, InventoryRequest::Pick { id: i, .. } if i == id))
                .map(|(r, _)| r)
                .unwrap_or(Rect::new(frame.right(), frame.y + frame.h / 2.0, 0.0, 0.0));
            card(&mut s, v, d, frame, anchor);
        }
    }
    if let Some(a) = &d.asking {
        let over = l.win.or(l.loot).unwrap_or(v.screen());
        s.hit(over, InventoryRequest::No);
        ask(&mut s, v, over, &a.lines, (&a.yes, InventoryRequest::Yes), Some(InventoryRequest::No));
    }
    finish(v, s)
}

/// A refusal the pack says (`notice`), as the enhanced panel holds it: a card across the window's foot.
fn notice(s: &mut Sheet<InventoryRequest>, v: &View, win: Rect, text: &str) {
    let k = v.kit();
    let w = (win.w - 80.0).min(520.0);
    let lines = v.measure.wrap(Face::Small, text, w - 28.0);
    let h = lines.len() as f64 * v.measure.line_h(Face::Small) + 20.0;
    let r = Rect::new(win.x + (win.w - w) / 2.0, win.bottom() - 54.0 - h, w, h);
    s.boxed(r, Role::Panel, Look::REST);
    for (i, l) in lines.iter().enumerate() {
        s.text(
            r.x + w / 2.0,
            r.y + 10.0 + i as f64 * v.measure.line_h(Face::Small),
            l.clone(),
            Face::Small,
            k.tinted(c("#d98074")),
            Align::Centre,
        );
    }
}

/// The pack's keys (`onKey`): Back puts away, in order, the question, the gold field, the batch choosing and the
/// card, else closes; the Inventory key closes; the sheet's key hands over to the character sheet.
pub fn key(d: &InventoryData, k: Key) -> Option<InventoryRequest> {
    match k {
        Key::Yes if d.asking.is_some() => Some(InventoryRequest::Yes),
        Key::No | Key::Back if d.asking.is_some() => Some(InventoryRequest::No),
        Key::Back if d.gold_entry.is_some() => Some(InventoryRequest::GoldButton),
        Key::Back if d.salvage.is_some() => Some(InventoryRequest::SalvageCancel),
        Key::Back if d.picked.is_some() => Some(InventoryRequest::CardClose),
        Key::Back | Key::Inventory => Some(InventoryRequest::Close),
        Key::CharacterSheet => Some(InventoryRequest::Close),
        _ => None,
    }
}

/// The quest line on a card (`questLine`).
pub fn quest_line(name: &str) -> String {
    if name.is_empty() {
        "Quest item".into()
    } else {
        format!("Quest item: {name}")
    }
}

/// `QUEST_WORD`, the row's word for a quest's item.
pub const fn quest_word() -> &'static str {
    QUEST_WORD
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside, Rarity};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    pub fn line(id: u64, name: &str) -> ItemLine {
        ItemLine { id, name: name.into(), weight: 1.5, ..Default::default() }
    }

    pub fn sample() -> InventoryData {
        let page: Vec<ItemLine> = (0..14)
            .map(|i| ItemLine {
                rarity: if i % 4 == 0 { Some(Rarity::Rare) } else { None },
                wear: if i % 3 == 0 { Some(30.0) } else { None },
                stack: if i == 5 { Some(12) } else { None },
                ..line(100 + i, &format!("Item {i}"))
            })
            .collect();
        InventoryData {
            owner: Some("Aldric".into()),
            open: true,
            tabs: ["Weapons", "Armor", "Clothing", "Magic", "Potions", "Ingredients", "Books", "Valuables", "Misc"]
                .iter()
                .enumerate()
                .map(|(i, l)| (l.to_string(), if i == 0 { 14 } else { i }))
                .collect(),
            tab: 0,
            page,
            marks: vec![(101, "1".into())],
            panels: vec![
                (
                    "head",
                    WornPanel { top: Some(line(1, "Steel Helm")), held: 1, armour: Some("+5".into()), hood: false },
                ),
                ("chestarmor", WornPanel { top: Some(line(2, "Chain Cuirass")), held: 1, armour: None, hood: false }),
                ("rhand", WornPanel { top: Some(line(3, "Dwarven Longsword")), held: 1, armour: None, hood: false }),
            ],
            shelf: vec![("Ring", [Some(line(4, "Ruby Ring")), None])],
            lantern: None,
            mount: Some(line(5, "Horse")),
            cart: None,
            using_wagon: false,
            cape_shown: true,
            doll: None,
            carry: (82, 120),
            gold: 1840,
            count: 31,
            picked: None,
            remote: None,
            notice: None,
            salvage: None,
            codex: true,
            batch: true,
            gold_button: true,
            gold_entry: None,
            bag_door: false,
            asking: None,
            scroll: [0.0; 2],
        }
    }

    pub fn loot(n: usize) -> RemoteSide {
        RemoteSide {
            kind: RemoteKind::Container,
            title: "Loot".into(),
            items: (0..n as u64).map(|i| line(500 + i, &format!("Loot {i}"))).collect(),
            weight: 4.5,
            capacity: None,
            pile: vec![],
            wagon: None,
            bag: None,
            sort: true,
            vault: false,
            filter: None,
            none_match: false,
        }
    }

    #[test]
    fn the_stacked_pack_scrolls_its_region_and_its_list() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut d = sample();
        d.remote = Some(loot(3));
        d.page = (0..40).map(|i| line(100 + i, &format!("Item {i}"))).collect();
        let far = scroll_max(&v, &d);
        assert!(far[0] > 0.0 && far[1] > 0.0, "{far:?}");
        let last = InventoryRequest::Pick { id: 139, side: Side::Local };
        assert!(!sheet(&v, &d).hits().iter().any(|(_, q)| *q == last));
        d.scroll = far;
        let s = sheet(&v, &d);
        assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
        let (r, _) = s.hits().into_iter().find(|(_, q)| *q == last).expect("the last tile shows");
        assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(last));
        // the region scrolled to its foot: the head's panel is cut away, the shelf stands
        assert!(!s.hits().iter().any(|(_, q)| *q == InventoryRequest::Worn("head")));
        assert!(s.hits().iter().any(|(_, q)| *q == InventoryRequest::Pick { id: 4, side: Side::Local }));
    }

    #[test]
    fn equipped_order_is_the_bodys() {
        let (rows, filled, total) = equipped_model(|s| if s == 26 || s == 22 { Some(s) } else { None }, None);
        assert_eq!(total, 27);
        assert_eq!(filled, 2);
        assert_eq!(rows[0].label, "Head");
        // the unnamed slot shows only filled: 25 is hidden, 22 is in
        assert!(rows.iter().any(|r| r.slot == 22));
        assert!(!rows.iter().any(|r| r.slot == 25));
        let (rows, _, _) = equipped_model(|_| None::<u8>, Some(9));
        assert_eq!(rows.last().map(|r| (r.slot, r.label)), Some((LIGHT_SLOT, "Light")));
    }

    #[test]
    fn remote_kind_follows_the_sessions_order() {
        assert_eq!(remote_kind(false, true, true, true, Some(true)), RemoteKind::Bag);
        assert_eq!(remote_kind(false, false, true, true, None), RemoteKind::Wagon);
        assert_eq!(remote_kind(false, false, false, false, Some(true)), RemoteKind::Storage);
        assert_eq!(remote_kind(false, false, false, false, None), RemoteKind::Ground);
        assert_eq!(remote_title(RemoteKind::Storage, None, Some("The Sea Wolf's hold")), "The Sea Wolf's hold");
        assert_eq!(remote_title(RemoteKind::Reward, Some(""), None), "Choose one");
    }

    #[test]
    fn presses_land_and_layout_keeps_inside() {
        let m = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0), (1280.0, 720.0)] {
            for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
                let v = View::new(w, h, Dress::new(skin, None), &m);
                let mut d = sample();
                d.remote = Some(loot(5));
                d.picked = Some((
                    101,
                    Side::Local,
                    ItemCard {
                        line: line(101, "Item 1"),
                        acts: vec![CardAct {
                            label: "Wear".into(),
                            act: ItemAct::Wear,
                            primary: true,
                            on: false,
                            disabled: false,
                        }],
                        ..Default::default()
                    },
                ));
                let s = sheet(&v, &d);
                assert!(hits_inside(&s, v.screen()), "{w}x{h}");
                assert!(boxes_inside(&s, v.screen()), "{w}x{h}");
                let (r, _) = s
                    .hits()
                    .into_iter()
                    .find(|(_, q)| *q == InventoryRequest::Act { id: 101, act: ItemAct::Wear })
                    .expect("wear");
                assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(InventoryRequest::Act { id: 101, act: ItemAct::Wear }));
                d.picked = None;
                d.remote = None;
                let s = sheet(&v, &d);
                let (r, _) = s.hits().into_iter().find(|(_, q)| *q == InventoryRequest::Tab(4)).expect("tab");
                assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(InventoryRequest::Tab(4)));
            }
        }
    }

    #[test]
    fn a_disabled_press_has_no_hit() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut d = sample();
        d.salvage = Some(Salvage { chosen: vec![], refused: vec![102], shards: 0, sweeps: vec![(0, 3)] });
        let s = sheet(&v, &d);
        assert!(!s.hits().iter().any(|(_, q)| *q == InventoryRequest::SalvageGo));
        assert!(s.hits().iter().any(|(_, q)| *q == InventoryRequest::Sweep(0)));
        assert!(s.words().contains(&BATCH_HINT));
        // Sort leaves the head while the pack chooses
        assert!(!s.hits().iter().any(|(_, q)| *q == InventoryRequest::Sort));
    }

    #[test]
    fn keys_put_things_away_in_order() {
        let mut d = sample();
        assert_eq!(key(&d, Key::Back), Some(InventoryRequest::Close));
        d.picked = Some((1, Side::Local, ItemCard::default()));
        assert_eq!(key(&d, Key::Back), Some(InventoryRequest::CardClose));
        d.gold_entry = Some("0".into());
        assert_eq!(key(&d, Key::Back), Some(InventoryRequest::GoldButton));
        assert_eq!(key(&d, Key::Inventory), Some(InventoryRequest::Close));
    }

    #[test]
    fn words_match_the_js() {
        assert_eq!(salvage_ask("Iron Mace", 1)[1], "It is gone for good, and you get 1 Welkynd Shard.");
        assert_eq!(batch_done(2, 5, 1), "Salvaged 2 pieces, for 5 Welkynd Shards. 1 would not break and was kept.");
        assert_eq!(item_stat_suffix(Some("1 - 8"), None, Some("Two-handed")), " (1 - 8 · Two-handed)");
        assert_eq!(group_thousands(1234567), "1,234,567");
        assert_eq!(remote_meta(1, 2.0, Some(750.0)), "1 item · 2.00 / 750 kg");
        assert_eq!(
            wear_pct(WearFacts { max_condition: 10.0, condition_pct: 120.0, group: "Weapons", ..Default::default() }),
            Some(100.0)
        );
        assert_eq!(
            wear_pct(WearFacts { max_condition: 10.0, condition_pct: 50.0, group: "Books", ..Default::default() }),
            None
        );
    }

    #[test]
    fn drop_targets_read_the_layout() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(1280.0, 720.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut d = sample();
        d.remote = Some(loot(3));
        let l = layout(&v, &d);
        let lr = l.loot.expect("loot");
        assert_eq!(drop_target(&v, &d, lr.x + 5.0, lr.y + 5.0), Some(DropTarget::Remote));
        assert_eq!(drop_target(&v, &d, l.dock.x + 5.0, l.dock.bottom() - 5.0), Some(DropTarget::Dock));
        assert_eq!(drop_target(&v, &d, l.map.x + 3.0, l.map.y + 3.0), Some(DropTarget::Family("head")));
    }
}
