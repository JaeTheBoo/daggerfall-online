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

use super::common::{
    ask, finish, fit, picture, plural, rim, tile, tile_face, wear_track, ItemLine, Key, ACT_H, QUEST_WORD,
};
use super::store_filter::FilterMenu;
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
/// `lockedText` (src/systems/item/itemLock.js).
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
    /// The filter's query, when the store filters (src/ui/storeFilter.js: a container and the player's own stores).
    pub filter: Option<String>,
    /// The filter's menus (pages, rarity, material: `store_filter::store_menus`) and the one open.
    pub menus: Vec<FilterMenu>,
    pub menu_open: Option<usize>,
    /// The search has the caret.
    pub typing: bool,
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
    /// The armour figure the plate under the doll shows (`ARMOUR 4.3`), as the server gives it.
    pub armour: Option<String>,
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
    /// The filter's search pressed: it takes the typing (the app's field).
    FilterFocus,
    /// A filter menu pressed: opens it, or closes it when open.
    FilterMenu(usize),
    /// An entry of an open filter menu chosen: (menu, entry).
    FilterPick(usize, usize),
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
    /// The dock beside the region (a wide screen), not under it.
    pub side: bool,
}

fn loot_w(v: &View, rows: usize, paired: bool) -> f64 {
    if paired || rows <= LOOT_ONE_COLUMN {
        340.0_f64.min(v.w * 0.9)
    } else {
        680.0_f64.min(v.w * 0.94)
    }
}

/// A loot row's height (`.itemrow`), rows touching.
const LOOT_ROW_H: f64 = 56.0;

/// Whether the side window's head stands any press.
fn loot_presses(rs: &RemoteSide) -> bool {
    rs.wagon.is_some() || rs.bag.is_some() || rs.kind.is_store() || (rs.sort && rs.items.len() > 1) || rs.vault
}

/// The side window's head, its rule included: 14px, the title and the count, 10px, the presses' row, 10px, 2px.
fn loot_head_h(rs: &RemoteSide) -> f64 {
    14.0 + 25.0 + 25.0 + if loot_presses(rs) { PRESS_H + 10.0 } else { 0.0 } + 2.0
}

/// The loot window as tall as what it holds (`max-height` only caps it): its frame, pile tabs, head, filter and rows.
fn loot_content_h(v: &View, rs: &RemoteSide, w: f64) -> f64 {
    let tabs = if rs.pile.len() > 1 { 40.0 } else { 0.0 };
    let filter = if rs.filter.is_some() { filter_h(v, rs, w) - 6.0 } else { 0.0 };
    let rows = (rs.items.len().max(1) as f64) * LOOT_ROW_H;
    2.0 + tabs + loot_head_h(rs) + 6.0 + filter + rows + 10.0 + 2.0
}

/// The pack's head (`.pack-id`, 62px under the window's 2px edge) and foot (`.packbar`, 38px over it).
const HEAD_H: f64 = 64.0;
const FOOT_H: f64 = 40.0;
/// The head's presses (Sort, Codex, Close): at least this wide, this tall and this far apart.
const PRESS_W: f64 = 104.0;
const PRESS_H: f64 = 44.0;
const PRESS_GAP: f64 = 64.0;
/// The region's padding (`.charcol`: 12px 22px 16px), the map's gaps and the shelf's distance under the map.
const PAD: (f64, f64, f64) = (12.0, 22.0, 16.0);
const MAP_GAP: f64 = 8.0;
const SHELF_GAP: f64 = 26.0;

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
        let fill = d.remote.as_ref().map_or(0.0, |rs| loot_content_h(v, rs, lw));
        let lh = fill.min(700.0_f64.min(v.h * 0.86));
        out.loot = Some(v.screen().centre(lw.floor(), lh.floor()));
    }
    if let Some(win) = out.win {
        let body = Rect::new(win.x + 2.0, win.y + HEAD_H, win.w - 4.0, win.h - HEAD_H - FOOT_H);
        let side = side_dock(v);
        out.side = side;
        let (main, dock) = if side {
            // `minmax(0, 1fr) minmax(300px, 380px)`
            let (d, m) = body.cut_right(380.0_f64.min((body.w * 0.4).max(300.0)));
            (m, d)
        } else {
            // stacked: the region keeps its content's height and scrolls inside what is left; the dock never takes
            // less than 45% of the pack
            let dh = (body.h * 0.45).max(body.h - region_h(v, d, body.w)).floor();
            let (d, m) = body.cut_bottom(dh);
            (m, d)
        };
        out.dock = dock;
        out.region = main;
        let inner = Rect::new(main.x + PAD.1, main.y + PAD.0, main.w - 2.0 * PAD.1, main.h - PAD.0 - PAD.2);
        if side {
            let shelf_h = shelf_h(inner.w).min(inner.h * 0.22).floor();
            let (shelf, map) = inner.cut_bottom(shelf_h + SHELF_GAP);
            out.map = map;
            out.shelf = Rect::new(shelf.x + 2.0, shelf.y + SHELF_GAP, shelf.w - 4.0, shelf_h);
        } else {
            let top = inner.y - d.scroll[0].max(0.0);
            out.map = Rect::new(inner.x, top, inner.w, stacked_map_h(d));
            out.shelf = Rect::new(inner.x + 2.0, out.map.bottom() + SHELF_GAP, inner.w - 4.0, shelf_h(inner.w));
        }
    }
    out
}

/// The shelf's height for a map `w` wide: a socket (half a group less the 4px between) and its label under it.
fn shelf_h(w: f64) -> f64 {
    let group = ((w - 4.0 - 6.0 * 10.0) / 7.0).max(0.0);
    ((group - 4.0) / 2.0).min(56.0) + 4.0 + 14.0
}

/// The stacked map's five rows: a row with a piece in it stands 50.4px, an empty one 48.4 (the name's line is the
/// taller face), as the CSS's auto rows measure them.
fn stacked_rows(d: &InventoryData) -> [f64; 5] {
    let mut rows = [48.4; 5];
    for f in &WORN_FAMILIES {
        let filled = if f.transport {
            d.mount.is_some() || d.cart.is_some()
        } else {
            let ids: Vec<&str> = f.pair.map_or(vec![f.id], |p| p.iter().map(|h| h.0).collect());
            ids.iter().any(|id| panel(d, id).is_some_and(|p| p.top.is_some()))
        };
        if filled {
            rows[f.row] = 50.4;
        }
    }
    rows
}

fn stacked_map_h(d: &InventoryData) -> f64 {
    dfo_js::sum(stacked_rows(d).iter().copied()) + 4.0 * MAP_GAP
}

/// The stacked region's own height: its padding, the map and the shelf under it.
fn region_h(_v: &View, d: &InventoryData, w: f64) -> f64 {
    PAD.0 + stacked_map_h(d) + SHELF_GAP + shelf_h(w - 2.0 * PAD.1 - 4.0) + PAD.2
}

/// Whether the dock stands beside the character region: the CSS's `min-width: 1000px` screen.
fn side_dock(v: &View) -> bool {
    v.w >= 1000.0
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
        for (fam, r) in family_boxes(v, d, &l) {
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

/// The map's grid: two flanks of five rows and the doll's column between them, 8px apart. Stacked, the doll stands
/// `min(34% of the screen, 240px)` tall at 110:184, centred on the map; beside the dock it fills its column.
fn map_grid(v: &View, l: &PackLayout) -> (Rect, Rect, Rect) {
    let map = l.map;
    let (doll_w, doll_h) = if l.side {
        let w = (map.h * 110.0 / 184.0).min(map.w * 0.26).floor();
        (w, map.h)
    } else {
        let h = (v.h * 0.34).min(240.0);
        (h * 110.0 / 184.0, h)
    };
    let side = (map.w - doll_w - 2.0 * MAP_GAP) / 2.0;
    let left = Rect::new(map.x, map.y, side, map.h);
    let doll = Rect::new(map.x + side + MAP_GAP, map.y + (map.h - doll_h) / 2.0, doll_w, doll_h);
    let right = Rect::new(map.right() - side, map.y, side, map.h);
    (left, doll, right)
}

fn family_boxes(v: &View, d: &InventoryData, l: &PackLayout) -> Vec<(&'static str, Rect)> {
    let (left, _, right) = map_grid(v, l);
    let rows: Vec<(f64, f64)> = if l.side {
        left.rows(5, MAP_GAP).iter().map(|r| (r.y, r.h)).collect()
    } else {
        let mut y = l.map.y;
        stacked_rows(d)
            .iter()
            .map(|h| {
                let at = (y, *h);
                y += h + MAP_GAP;
                at
            })
            .collect()
    };
    WORN_FAMILIES
        .iter()
        .map(|f| {
            let col = if f.col == 0 { left } else { right };
            (f.id, Rect::new(col.x, rows[f.row].0, col.w, rows[f.row].1))
        })
        .collect()
}

fn panel<'a>(d: &'a InventoryData, id: &str) -> Option<&'a WornPanel> {
    d.panels.iter().find(|(f, _)| *f == id).map(|(_, p)| p)
}

/// A 1px or 2px frame round `r` on its ground (the map's own CSS boxes: `.wornrow`, `.wornac`, `.wornsock`).
fn framed<R: Clone>(s: &mut Sheet<R>, r: Rect, ground: &str, edge: &str, w: f64) {
    s.fill(r, c(ground));
    rim_w(s, r, c(edge), w);
}

/// The cape switch's eye (src/ui/enhanced/enhancedInventory.js capeSwitch): the 16-unit almond `M1 8 Q8 0 15 8 Q8 16 1 8 Z` stroked
/// 1.5, a 2.2 pupil, and while hidden the 1.8 strike `M2 14 L14 2`, drawn at 14px. Each covered pixel and its cover
/// (4x4 samples a pixel), so the strokes keep the SVG's soft edge.
fn cape_eye(shown: bool) -> Vec<(u32, u32, f64)> {
    let scale = 16.0 / 14.0;
    // the two quadratic lids as points: x runs 1..15, y = 8 -/+ 16t(1-t)
    let lids: Vec<(f64, f64, f64)> = (0..=64)
        .flat_map(|i| {
            let t = i as f64 / 64.0;
            let x = 1.0 + 14.0 * t;
            let bow = 16.0 * t * (1.0 - t);
            [(x, 8.0 - bow, 0.75), (x, 8.0 + bow, 0.75)]
        })
        .collect();
    let inked = |u: f64, w: f64| {
        if (u - 8.0).hypot(w - 8.0) <= 2.2 {
            return true;
        }
        if lids.iter().any(|&(x, y, half)| (u - x).hypot(w - y) <= half) {
            return true;
        }
        // the strike, (2,14) to (14,2): distance to the line x + y = 16 within its span
        !shown && (u + w - 16.0).abs() / 2f64.sqrt() <= 0.9 && (2.0..=14.0).contains(&u)
    };
    let mut out = Vec::new();
    for py in 0..14u32 {
        for px in 0..14u32 {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let u = (px as f64 + (sx as f64 + 0.5) / 4.0) * scale;
                    let w = (py as f64 + (sy as f64 + 0.5) / 4.0) * scale;
                    hits += inked(u, w) as u32;
                }
            }
            if hits > 0 {
                out.push((px, py, hits as f64 / 16.0));
            }
        }
    }
    out
}

fn rim_w<R: Clone>(s: &mut Sheet<R>, r: Rect, color: crate::tones::Rgba, w: f64) {
    s.fill(Rect::new(r.x, r.y, r.w, w), color);
    s.fill(Rect::new(r.x, r.bottom() - w, r.w, w), color);
    s.fill(Rect::new(r.x, r.y + w, w, r.h - 2.0 * w), color);
    s.fill(Rect::new(r.right() - w, r.y + w, w, r.h - 2.0 * w), color);
}

/// The worn map's colours (`.wornrow`, `.wornempty`, `.wornac`, `.worncape`).
const ROW_EDGE: &str = "rgb(122,114,96)";
const ROW_GROUND: &str = "rgba(10,12,17,0.72)";
const EMPTY_GROUND: &str = "rgba(0,0,0,0.18)";
const SLOT_INK: &str = "rgb(156,147,125)";
const EMPTY_INK: &str = "rgb(122,119,109)";
const DIAMOND_INK: &str = "rgba(125,116,96,0.6)";
const NAME_INK: &str = "rgb(216,207,174)";
const BADGE_GROUND: &str = "rgba(5,6,8,0.8)";

/// A worn piece's picture in its tile `t`: no edge of its own (the panel is the frame), fitted to the tile less three
/// pixels a side (`SLOT_BOX.worn`: 28 in a 34px tile); its initials in a plain tile where it has no picture; the wear
/// bar along the tile's foot.
fn worn_picture(s: &mut Sheet<InventoryRequest>, v: &View, t: Rect, line: &ItemLine) {
    match line.icon {
        Some(tex) => picture(s, t.inset(3.0), tex, line.icon_cut, t.w.min(t.h) - 6.0),
        None => tile(s, v, t, &ItemLine { rarity: None, wear: None, ..line.clone() }, Look::REST),
    }
    if let Some(p) = line.wear {
        wear_track(s, Rect::new(t.x + 2.0, t.bottom() - 3.0, t.w - 4.0, 3.0), p);
    }
}

/// `armourBadge`: the part's number in a dark chip at the panel's top-right, brass-edged unless it is nought.
fn armour_badge(s: &mut Sheet<InventoryRequest>, v: &View, r: Rect, a: &str) {
    let k = v.kit();
    let nil = a.trim() == "0";
    let w = (v.measure.width(Face::Small, a) + 8.0).max(16.0).round();
    let b = Rect::new(r.right() - 5.0 - w, r.y + 5.0, w, 15.0);
    framed(s, b, BADGE_GROUND, if nil { "rgba(125,116,96,0.5)" } else { "rgba(192,138,62,0.8)" }, 1.0);
    let ink = k.tinted(c(if nil { SLOT_INK } else { "rgb(239,232,214)" }));
    s.label(v, b.shift(0.0, -1.0), a, Face::Small, ink);
}

/// A worn panel (`.wornrow`): the piece's tile, the family word over its name; empty, the open diamond and the word
/// alone; the part's armour badge and the count of the family's pieces.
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
    let hover = filled.is_some() && v.look_at(r).hover;
    framed(s, r, if filled.is_some() { ROW_GROUND } else { EMPTY_GROUND }, ROW_EDGE, 2.0);
    if on || hover {
        rim_w(s, r, c("rgb(192,138,62)"), 2.0);
    }
    if let Some(t) = filled.and_then(|l| l.rarity) {
        rim(s, r, t.color());
    }
    let sl = v.measure.line_h(Face::Small);
    // the tile 12px in (14 on a whole row), the words 10px past it (12 on a whole row)
    let (pad, gap) = if half { (12.0, 10.0) } else { (14.0, 12.0) };
    match filled {
        Some(line) => {
            let t = Rect::new(r.x + pad, r.y + ((r.h - 34.0) / 2.0).floor(), 34.0, 34.0);
            worn_picture(s, v, t, line);
            let tx = t.right() + gap;
            let room = (r.right() - tx - 22.0).max(0.0);
            // a half's name is the small face (12px), a whole row's the larger (14px)
            let name_face = if half { Face::Small } else { Face::Body };
            let block = sl + v.measure.line_h(name_face);
            let y = (r.y + (r.h - block) / 2.0).floor();
            let word = fit(v, Face::Small, &label.to_uppercase(), room);
            s.text(tx, y, word, Face::Small, k.tinted(c(SLOT_INK)), Align::Left);
            let ink = line.rarity.map_or(k.tinted(c(NAME_INK)), |t| k.tinted(t.color()));
            s.text(tx, y + sl, fit(v, name_face, &line.name, room), name_face, ink, Align::Left);
        }
        None => {
            // the open diamond: the larger face on a whole row, the small one on a half
            let face = if half { Face::Small } else { Face::Body };
            let dw = v.measure.width(face, "\u{25c7}").max(8.0);
            let dy = r.y + (r.h - v.measure.line_h(face)) / 2.0;
            s.text(r.x + pad, dy, "\u{25c7}", face, k.tinted(c(DIAMOND_INK)), Align::Left);
            let tx = r.x + pad + dw + if half { 10.0 } else { 12.0 };
            let word = fit(v, Face::Small, &label.to_uppercase(), (r.right() - tx - 22.0).max(0.0));
            s.text(tx, r.y + (r.h - sl) / 2.0, word, Face::Small, k.tinted(c(EMPTY_INK)), Align::Left);
        }
    }
    if let Some(p) = p {
        if let Some(a) = &p.armour {
            armour_badge(s, v, r, a);
        } else if p.held > 1 {
            s.text(r.right() - 5.0, r.y + 4.0, p.held.to_string(), Face::Small, k.brass(), Align::Right);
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
    s.fill(l.region, c("rgb(14,16,19)"));
    s.clip(l.region);
    region(s, v, d, l);
    s.unclip();
}

/// `armourPlaque`: the overall figure in a brass-edged plate at the head of the doll's column.
fn plaque(s: &mut Sheet<InventoryRequest>, v: &View, at: (f64, f64), figure: &str) {
    let k = v.kit();
    let word = "ARMOUR";
    let w = (v.measure.width(Face::Small, word).max(v.measure.width(Face::Body, figure)) + 14.0).round();
    let r = Rect::new(at.0, at.1, w, 39.0);
    framed(s, r, BADGE_GROUND, "rgba(192,138,62,0.8)", 2.0);
    s.text(r.x + w / 2.0, r.y + 4.0, word, Face::Small, k.tinted(c("rgb(168,159,136)")), Align::Centre);
    s.text(r.x + w / 2.0, r.y + 17.0, figure, Face::Body, k.tinted(c("rgb(243,207,134)")), Align::Centre);
}

fn region(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, l: &PackLayout) {
    let k = v.kit();
    let picked = d.picked.as_ref().map(|p| p.0);
    let (_, doll, _) = map_grid(v, l);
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
    if let Some(fig) = &d.armour {
        plaque(s, v, (doll.x + 4.0, l.map.y + 4.0), fig);
    }
    for (fam, r) in family_boxes(v, d, l) {
        let f = WORN_FAMILIES.iter().find(|f| f.id == fam).expect("family");
        let halves = r.columns(2, 6.0);
        if f.transport {
            // the mount and the cart: empty, a half's open diamond and its word; held, the word over its name
            for (i, (id, label, _)) in TRANSPORT.iter().enumerate() {
                let item = if i == 0 { d.mount.as_ref() } else { d.cart.as_ref() };
                let hr = halves[i];
                let p = item.map(|l| WornPanel { top: Some(l.clone()), held: 1, ..WornPanel::default() });
                worn_cell(s, v, hr, id, label, p.as_ref(), picked, true);
                if *id == "cart" && item.is_some() {
                    if d.using_wagon {
                        rim_w(s, hr, c("rgb(192,138,62)"), 2.0);
                    }
                    s.hit(hr, InventoryRequest::Wagon);
                }
            }
            continue;
        }
        if let Some(pair) = f.pair {
            for (i, (hid, hlabel, _)) in pair.iter().enumerate() {
                worn_cell(s, v, halves[i], hid, hlabel, panel(d, hid), picked, true);
            }
        } else {
            worn_cell(s, v, r, f.id, f.label, panel(d, f.id), picked, false);
        }
        if f.id == "cloaks" {
            // the cape switch (`.worncape`): an eye in the panel's bottom-right corner, lit while the cape shows
            let e = Rect::new(r.right() - 21.0, r.bottom() - 19.0, 18.0, 16.0);
            let hover = v.look_at(e).hover;
            let (ink, edge) = match (d.cape_shown, hover) {
                (_, true) => {
                    ("rgb(239,232,214)", if d.cape_shown { "rgba(192,138,62,0.8)" } else { "rgba(163,152,128,0.5)" })
                }
                (true, false) => ("rgb(243,207,134)", "rgba(192,138,62,0.8)"),
                (false, false) => ("rgb(168,159,136)", "rgba(163,152,128,0.5)"),
            };
            framed(s, e, "rgba(5,6,8,0.8)", edge, 1.0);
            let ink = c(ink);
            for (x, y, cover) in cape_eye(d.cape_shown) {
                s.fill(
                    Rect::new(e.x + 2.0 + x as f64, e.y + 1.0 + y as f64, 1.0, 1.0),
                    [ink[0], ink[1], ink[2], ink[3] * cover],
                );
            }
            s.hit(e, InventoryRequest::Cape);
        }
    }
    shelf(s, v, d, l.shelf, picked);
}

/// The accessory shelf (`.wornshelf`): seven labelled pairs of sockets (the lantern's one, centred), 10px apart, the
/// sockets 4px apart, each label under its pair.
fn shelf(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, r: Rect, picked: Option<u64>) {
    let k = v.kit();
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
    let cells = r.columns(groups.len(), 10.0);
    let sl = v.measure.line_h(Face::Small);
    for ((label, socks, unlit), cell) in groups.iter().zip(cells) {
        let size = (((cell.w - 4.0) / 2.0).min(r.h - sl - 4.0)).clamp(0.0, 56.0);
        let n = socks.len() as f64;
        let x0 = cell.x + (cell.w - n * size - (n - 1.0) * 4.0) / 2.0;
        for (i, sock) in socks.iter().enumerate() {
            let sr = Rect::new(x0 + i as f64 * (size + 4.0), cell.y, size, size);
            match sock {
                Some(line) => {
                    framed(s, sr, ROW_GROUND, ROW_EDGE, 2.0);
                    if Some(line.id) == picked || v.look_at(sr).hover {
                        rim_w(s, sr, c("rgb(192,138,62)"), 2.0);
                    }
                    if let Some(t) = line.rarity {
                        rim(s, sr, t.color());
                    }
                    let room = sr.inset(4.0);
                    match line.icon {
                        Some(tex) => picture(s, room, tex, line.icon_cut, room.w - 4.0),
                        None => s.label(v, room, &line.name.chars().take(2).collect::<String>(), Face::Small, k.body()),
                    }
                    if *unlit {
                        s.fill(sr.inset(2.0), c("rgba(0,0,0,0.4)"));
                    }
                    s.hit(sr, InventoryRequest::Pick { id: line.id, side: Side::Local });
                }
                None => {
                    framed(s, sr, EMPTY_GROUND, "rgba(125,116,96,0.22)", 2.0);
                    s.label(v, sr, "\u{25c7}", Face::Small, k.tinted(c("rgba(125,116,96,0.55)")));
                }
            }
        }
        s.text(
            cell.x + cell.w / 2.0,
            cell.y + size + 4.0,
            fit(v, Face::Small, &label.to_uppercase(), cell.w),
            Face::Small,
            k.tinted(c("rgb(168,159,136)")),
            Align::Centre,
        );
    }
}

/// The dock's tab strip (`.packtabs`): three columns, 6px apart (8 beside the region), each as wide as the widest page
/// word with its count needs (the CSS's `1fr` in a strip sized to its content).
const TAB_W: f64 = 122.4;
const TAB_H: f64 = 36.0;

/// The dock's parts: the tab strip, the foot under the list, and the tile grid's view.
fn dock_parts(d: &InventoryData, r: Rect) -> (Rect, Rect, Rect) {
    let rows = d.tabs.len().div_ceil(3).max(1);
    let (strip, rest) = r.cut_top(rows as f64 * TAB_H + 2.0);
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
    if l.win.is_none() {
        return [0.0; 2];
    }
    let region = if l.side { 0.0 } else { (region_h(v, d, l.region.w) - l.region.h).max(0.0) };
    let (_, _, grid) = dock_parts(d, l.dock);
    let (slot, per) = grid_shape(v, grid);
    let list = (d.page.len().div_ceil(per) as f64 * (slot + 6.0) - 6.0 - grid.h).max(0.0);
    [region, list]
}

fn dock(s: &mut Sheet<InventoryRequest>, v: &View, d: &InventoryData, r: Rect, side: bool) {
    let k = v.kit();
    s.fill(r, c("rgba(0,0,0,0.25)"));
    let (strip, foot, grid) = dock_parts(d, r);
    s.fill(Rect::new(strip.x, strip.bottom() - 2.0, strip.w, 2.0), c("rgba(125,116,96,0.3)"));
    // the list's own ground under the strip (`.packcol`)
    s.fill(Rect::new(r.x, strip.bottom(), r.w, r.bottom() - strip.bottom()), c("rgb(23,27,33)"));
    let gap = if side { 8.0 } else { 6.0 };
    let tw = TAB_W.min((strip.w - 16.0 - 2.0 * gap) / 3.0);
    let sl = v.measure.line_h(Face::Small);
    for (i, (label, n)) in d.tabs.iter().enumerate() {
        let tr = Rect::new(strip.x + 8.0 + (i % 3) as f64 * (tw + gap), strip.y + (i / 3) as f64 * TAB_H, tw, TAB_H);
        let on = i == d.tab;
        let hover = v.look_at(tr).hover;
        // `.packtab`: no box, the word and its count; the page shown is yellow over a brass underline and a diamond
        let ink = if on {
            k.gold()
        } else if hover {
            k.tinted(c(NAME_INK))
        } else if *n == 0 {
            k.tinted(c("rgba(168,159,136,0.6)"))
        } else {
            k.tinted(c("rgb(168,159,136)"))
        };
        if on {
            s.fill(Rect::new(tr.x, tr.bottom() - 2.0, tr.w, 2.0), c("rgb(192,138,62)"));
        }
        let count = n.to_string();
        let y = tr.y + (tr.h - sl) / 2.0;
        let mut right = tr.right() - 14.0;
        if on {
            s.text(right, y, "\u{25c6}", Face::Small, ink, Align::Right);
            right -= v.measure.width(Face::Small, "\u{25c6}") + 8.0;
        }
        // the count inherits the tab's 0.06em spacing; the JS sets it at 11px, so the label's room counts it at 11/12
        // shortcut: drawn at the 12px face (no 11px face yet), add one if counts must match the JS to the pixel
        let cw = v.measure.width(Face::Tight, &count) * 11.0 / 12.0;
        s.text(
            tr.x + 14.0,
            y,
            fit(v, Face::Tight, &label.to_uppercase(), right - cw - 6.0 - (tr.x + 14.0)),
            Face::Tight,
            ink,
            Align::Left,
        );
        s.text(right, y, count, Face::Tight, ink, Align::Right);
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
        let total: f64 = dfo_js::sum(row.iter().map(|i| widths[*i] + 6.0)) - 6.0;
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
        let verb = format!("{} gold", d.remote.as_ref().map_or("Drop", |r| r.kind.gold_verb())).to_uppercase();
        let w = (v.measure.width(Face::Small, &verb) + 24.0).ceil().max(PRESS_W);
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
    // the stylesheet's flex row leaves the meter its 4px border box, the JS's look kept
    let mw = 4.0;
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
    x -= v.measure.width(Face::Body, &cw) + 18.0;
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
    // the head (`.remotehead`, 14px 16px 10px): the title, the count, the presses, centred over a rule
    let top = y;
    y += 14.0;
    s.label(
        v,
        Rect::new(r.x, y, r.w, v.measure.line_h(Face::Body)),
        &fit(v, Face::Body, &rs.title.to_uppercase(), r.w - 24.0),
        Face::Body,
        k.body(),
    );
    y += 25.0;
    let meta = remote_meta(rs.items.len(), rs.weight, rs.capacity).to_uppercase();
    s.text(r.x + r.w / 2.0, y, fit(v, Face::Small, &meta, r.w - 24.0), Face::Small, k.dim(), Align::Centre);
    y += 25.0;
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
        let presses: Vec<(String, Role, InventoryRequest)> =
            presses.into_iter().map(|(w, r, q)| (w.to_uppercase(), r, q)).collect();
        let widths: Vec<f64> =
            presses.iter().map(|p| (v.measure.width(Face::Small, &p.0) + 20.0).ceil().max(PRESS_W)).collect();
        let total: f64 = dfo_js::sum(widths.iter().copied()) + 6.0 * (widths.len() as f64 - 1.0);
        let mut x = r.x + ((r.w - total) / 2.0).max(8.0);
        for ((word, role, req), w) in presses.into_iter().zip(widths) {
            if x + w > r.right() - 6.0 {
                break;
            }
            small_button(s, v, Rect::new(x, y, w, PRESS_H), &word, role, Look::REST, req);
            x += w + 6.0;
        }
        y += PRESS_H + 10.0;
    }
    debug_assert_eq!(y - top, loot_head_h(rs) - 2.0);
    s.fill(Rect::new(r.x + 2.0, y, r.w - 4.0, 2.0), c("rgba(125,116,96,0.3)"));
    y += 8.0;
    let mut menu_list = None;
    if let Some(q) = &rs.filter {
        let fh = filter_h(v, rs, r.w);
        menu_list = filter_bar(s, v, rs, q, Rect::new(r.x, y - 6.0, r.w, fh));
        y += fh - 6.0;
    }
    if d.open && rs.kind.is_store() && rs.kind != RemoteKind::Container {
        y += s.para(v, Rect::new(r.x + 14.0, y, r.w - 28.0, 0.0), rs.kind.shift_hint(), Face::Small, k.dim()) + 6.0;
    }
    // `.remotelist` has no padding: its rows run from the window's border to border.
    let list = Rect::new(r.x + 2.0, y, r.w - 4.0, r.bottom() - 10.0 - y);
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
    let row_h = LOOT_ROW_H;
    let picked = d.picked.as_ref().filter(|p| p.1 == Side::Remote).map(|p| p.0);
    for (i, line) in rs.items.iter().enumerate() {
        let col = cols[i / per_col.max(1)];
        let rr = Rect::new(col.x, col.y + (i % per_col.max(1)) as f64 * row_h, col.w, row_h);
        if rr.bottom() > list.bottom() {
            continue;
        }
        loot_row(s, v, rr, line, Some(line.id) == picked);
    }
    if let Some((i, at)) = menu_list {
        filter_list(s, v, &rs.menus[i], i, at);
    }
}

/// The filter bar's menus' widths: each its chosen words, its padding and its arrow (`flex: 1 1 0`, never under).
fn menu_ws(v: &View, rs: &RemoteSide) -> Vec<f64> {
    rs.menus.iter().map(|m| (v.measure.width(Face::Small, &m.text(m.chosen)) + 8.0 + 22.0 + 2.0).ceil()).collect()
}

/// Whether the menus stand beside the search (FILTER-FIT: the search keeps 140px, else they move under it).
fn menus_beside(v: &View, rs: &RemoteSide, w: f64) -> bool {
    let ws = menu_ws(v, rs);
    140.0 + 6.0 + dfo_js::sum(ws.iter().copied()) + 6.0 * (ws.len() as f64 - 1.0).max(0.0) <= w - 20.0
}

/// The filter bar's height (`.storefilter`: 6px 10px padding, 32px fields 6px apart, its 2px rule).
fn filter_h(v: &View, rs: &RemoteSide, w: f64) -> f64 {
    let rows = if rs.menus.is_empty() || menus_beside(v, rs, w) { 1.0 } else { 2.0 };
    6.0 + rows * 32.0 + (rows - 1.0) * 6.0 + 6.0 + 2.0
}

/// The store filter bar (`storeFilterBar`): the search, then the menus, over a rule. Returns the open menu and the
/// box its list hangs under, drawn last so it covers the rows.
fn filter_bar(s: &mut Sheet<InventoryRequest>, v: &View, rs: &RemoteSide, q: &str, r: Rect) -> Option<(usize, Rect)> {
    let k = v.kit();
    let field = |s: &mut Sheet<InventoryRequest>, f: Rect, on: bool| {
        s.fill(f, c("rgba(0,0,0,0.35)"));
        rim_w(s, f, c(if on { "rgb(192,138,62)" } else { "rgba(125,116,96,0.45)" }), 1.0);
    };
    let inner = Rect::new(r.x + 10.0, r.y + 6.0, r.w - 20.0, 32.0);
    let beside = !rs.menus.is_empty() && menus_beside(v, rs, r.w);
    let ws = menu_ws(v, rs);
    let menus_w = dfo_js::sum(ws.iter().copied()) + 6.0 * (ws.len() as f64 - 1.0).max(0.0);
    let search = if beside { Rect::new(inner.x, inner.y, inner.w - menus_w - 6.0, 32.0) } else { inner };
    field(s, search, rs.typing);
    let sl = v.measure.line_h(Face::Small);
    let (word, ink) = if q.is_empty() && !rs.typing {
        ("Filter by name".to_string(), k.tinted(c("rgb(156,147,125)")))
    } else {
        (q.to_string(), k.tinted(c("rgb(216,207,174)")))
    };
    let word = fit(v, Face::Small, &word, search.w - 16.0);
    let ty = search.y + (search.h - sl) / 2.0;
    if rs.typing {
        let x = search.x + 9.0 + v.measure.width(Face::Small, &word);
        s.fill(Rect::new(x + 1.0, ty + 1.0, 1.0, sl - 2.0), c("rgb(216,207,174)"));
    }
    // `.storesearch`: 8px padding inside its 1px border
    s.text(search.x + 9.0, ty, word, Face::Small, ink, Align::Left);
    s.hit(search, InventoryRequest::FilterFocus);
    // the menus: beside the search, or sharing the row under it (`flex: 1 1 0`)
    let row = if beside {
        Rect::new(search.right() + 6.0, inner.y, menus_w, 32.0)
    } else {
        Rect::new(inner.x, inner.y + 38.0, inner.w, 32.0)
    };
    let mut open = None;
    let cells = if beside {
        let mut x = row.x;
        ws.iter()
            .map(|w| {
                let cell = Rect::new(x, row.y, *w, 32.0);
                x += w + 6.0;
                cell
            })
            .collect()
    } else {
        row.columns(rs.menus.len().max(1), 6.0)
    };
    for (i, (m, cell)) in rs.menus.iter().zip(cells).enumerate() {
        let on = rs.menu_open == Some(i);
        field(s, cell, on);
        let ink = k.tinted(c("rgb(216,207,174)"));
        let chevron = c("rgb(216,207,174)");
        s.text(
            cell.x + 5.0,
            ty.max(cell.y + (32.0 - sl) / 2.0),
            fit(v, Face::Small, &m.text(m.chosen), cell.w - 28.0),
            Face::Small,
            ink,
            Align::Left,
        );
        // the select's chevron
        let (cx, cy) = (cell.right() - 13.0, cell.y + 14.0);
        for d in 0..4 {
            let d = d as f64;
            s.fill(Rect::new(cx - 4.0 + d, cy + d, 2.0, 1.5), chevron);
            s.fill(Rect::new(cx + 2.0 - d, cy + d, 2.0, 1.5), chevron);
        }
        s.hit(cell, InventoryRequest::FilterMenu(i));
        if on {
            open = Some((i, cell));
        }
    }
    s.fill(Rect::new(r.x + 2.0, r.bottom() - 2.0, r.w - 4.0, 2.0), c("rgba(125,116,96,0.3)"));
    open
}

/// An open filter menu's entries under its box (the select's option list: `#10141a` ground, the chosen one lit).
fn filter_list(s: &mut Sheet<InventoryRequest>, v: &View, m: &FilterMenu, menu: usize, at: Rect) {
    let k = v.kit();
    let row_h = 24.0;
    let w = (0..m.options.len()).map(|j| v.measure.width(Face::Small, &m.text(j)) + 14.0).fold(at.w, f64::max);
    let list = Rect::new(at.x, at.bottom(), w, row_h * m.options.len() as f64 + 2.0);
    s.fill(list, c("rgb(16,20,26)"));
    rim_w(s, list, c("rgb(192,138,62)"), 1.0);
    let sl = v.measure.line_h(Face::Small);
    for j in 0..m.options.len() {
        let rr = Rect::new(list.x + 1.0, list.y + 1.0 + j as f64 * row_h, list.w - 2.0, row_h);
        if j == m.chosen || v.look_at(rr).hover {
            s.fill(rr, c("rgba(192,138,62,0.3)"));
        }
        s.text(
            rr.x + 6.0,
            rr.y + (row_h - sl) / 2.0,
            m.text(j),
            Face::Small,
            k.tinted(c("rgb(216,207,174)")),
            Align::Left,
        );
        s.hit(rr, InventoryRequest::FilterPick(menu, j));
    }
}

/// A loot window's row (`.loot-win .itemrow`): 8px 14px padding, the 38px picture on no box of its own (a tier's
/// frame only, as the list rows keep), the name over its sub-line in spaced capitals, the weight at the right, and a
/// faint rule under it.
fn loot_row(s: &mut Sheet<InventoryRequest>, v: &View, r: Rect, line: &ItemLine, on: bool) {
    let k = v.kit();
    let look = Look { on, ..v.look_at(r) };
    if on {
        s.fill(r, c("rgba(192,138,62,0.14)"));
    } else if look.hover {
        s.fill(r, c("rgba(125,116,96,0.12)"));
    }
    s.fill(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), c("rgba(125,116,96,0.16)"));
    let t = Rect::new(r.x + 14.0, r.y + (r.h - 38.0) / 2.0, 38.0, 38.0);
    // A list's bar sits inside its picture's foot (`.loot-win .itemrow .wear`), not the grid's.
    let bare = ItemLine { wear: None, ..line.clone() };
    match line.rarity {
        Some(_) => tile(s, v, t, &bare, Look::REST),
        None => tile_face(s, v, t, &bare, Look::REST),
    }
    if let Some(p) = line.wear {
        wear_track(s, Rect::new(t.x + 2.0, t.bottom() - 3.0, t.w - 4.0, 3.0), p);
    }
    let dim = k.tinted(c("rgb(156,147,125)"));
    let wt = format!("{:.2} kg", line.weight);
    let rx = r.right() - 14.0;
    s.text(rx, r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0, wt.clone(), Face::Small, dim, Align::Right);
    let nx = t.right() + 12.0;
    let room = (rx - v.measure.width(Face::Small, &wt) - 12.0 - nx).max(0.0);
    let ink = match line.rarity {
        Some(t) => k.tinted(t.color()),
        None => k.tinted(c("rgb(216,207,174)")),
    };
    let sub = line.sub().to_uppercase();
    let lh = v.measure.line_h(Face::Body);
    let sh = if sub.is_empty() { 0.0 } else { v.measure.line_h(Face::Small) + 2.0 };
    let y = r.y + (r.h - lh - sh) / 2.0;
    s.text(nx, y, fit(v, Face::Body, &line.name_stack(), room), Face::Body, ink, Align::Left);
    if !sub.is_empty() {
        s.text(nx, y + lh + 2.0, fit(v, Face::Small, &sub, room), Face::Small, dim, Align::Left);
    }
    s.hit(r, InventoryRequest::Pick { id: line.id, side: Side::Remote });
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
        let total: f64 = dfo_js::sum(row.iter().map(|(_, w)| *w)) + 6.0 * (row.len() as f64 - 1.0);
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
        // the head: PACK and whose, then the presses at the right, as the stylesheet sizes them
        let head = Rect::new(win.x + 2.0, win.y + 2.0, win.w - 4.0, HEAD_H - 2.0);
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
        let presses: Vec<(String, Role, InventoryRequest)> =
            presses.into_iter().map(|(w, r, q)| (w.to_uppercase(), r, q)).collect();
        let widths: Vec<f64> =
            presses.iter().map(|p| (v.measure.width(Face::Body, &p.0) + 24.0).ceil().max(PRESS_W)).collect();
        // a narrow window closes the presses' gaps before it crowds the title (at least 200px of head stays theirs)
        let sum = dfo_js::sum(widths.iter().copied());
        let gaps = (widths.len() as f64 - 1.0).max(1.0);
        let gap = ((head.w - 16.0 - 200.0 - sum) / gaps).clamp(8.0, PRESS_GAP);
        let mut x = head.right() - 16.0 - sum - gap * (widths.len() as f64 - 1.0);
        let title_room = (x - head.x - 16.0 - 82.0).max(0.0);
        for ((word, role, req), w) in presses.into_iter().zip(widths) {
            let r = Rect::new(x, head.y + 8.0, w, PRESS_H);
            let look = v.look_at(r);
            s.boxed(r, role, look);
            s.label(v, r, &word, Face::Body, k.ink(role, look));
            s.hit(r, req);
            x += w + gap;
        }
        let ty = head.y + (head.h - v.measure.line_h(Face::Title)) / 2.0;
        s.fill(Rect::new(head.x + 20.0, head.y + head.h / 2.0 - 1.0, 46.0, 2.0), c("rgba(125,116,96,0.7)"));
        // the h2's 0.18em text-indent
        let tx = head.x + 82.0;
        s.text(tx, ty, "PACK", Face::Title, k.body(), Align::Left);
        if let Some(n) = &d.owner {
            // `.pack-who`: the h2's 14px gap, its 4px margin and PACK's trailing 0.18em; then the dot's own
            // trailing 0.18em and its 14px margin before the name
            let dot = tx + v.measure.width(Face::Title, "PACK") + 21.0;
            let px = dot + v.measure.width(Face::Title, "\u{b7}") + 17.0;
            let room = (title_room - (px - tx)).max(0.0);
            s.text(dot, ty, "\u{b7}", Face::Title, k.dim(), Align::Left);
            s.text(px, ty, fit(v, Face::Title, &n.to_uppercase(), room), Face::Title, k.dim(), Align::Left);
        }
        character(&mut s, v, d, &l);
        if l.side {
            s.fill(Rect::new(l.dock.x - 2.0, l.dock.y, 2.0, l.dock.h), c("rgba(125,116,96,0.35)"));
        } else {
            s.fill(Rect::new(l.dock.x, l.dock.y - 2.0, l.dock.w, 2.0), c("rgba(125,116,96,0.35)"));
        }
        dock(&mut s, v, d, l.dock, l.side);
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
            armour: None,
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
            menus: Vec::new(),
            menu_open: None,
            typing: false,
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
