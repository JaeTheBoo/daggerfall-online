//! The inventory window's session rules (`src/systems/inventorySession.js`): which list the right pane shows (the
//! floor, a container, the wagon, the Materials Bag, a reward tray), what it refuses, the drop pile's icon, and the
//! close's drop. The window and its drawing are the host's; these are its decisions.

use dfo_economy::trade_modes::active_wagon_item;
use dfo_items::Item;
use dfo_loot::tables::{drop_icons, DROP_ICON_IDXS};
use serde_json::Value;

use crate::js::t;

/// DFU's small cart template.
pub const SMALL_CART_TEMPLATE: f64 = 93.0;
/// The horse's template.
pub const TRANSPORT_HORSE_TEMPLATE: f64 = 94.0;
/// How near the dungeon's exit the wagon is reached, in DFU's units.
pub const WAGON_ACCESS_DISTANCE: f64 = 5.0;
pub const NO_WAGON_TEXT: &str = "You don't own a wagon.";
pub const EXIT_TOO_FAR_TEXT: &str = "The exit is too far away for you to access your wagon.";
/// `RANDOM_TREASURE_ARCHIVE`.
pub const RANDOM_TREASURE_ARCHIVE: i64 = 216;
/// `DROP_ICON_ARCHIVES.combat`.
pub const COMBAT_DROP_ARCHIVE: i64 = 207;
/// The Materials Bag's capacity as the transfer ladder reads it (`BAG_CAPACITY`).
pub const BAG_CAPACITY_KG: f64 = 300.0;
pub const BAG_CAPACITY_NAME: &str = "Your Materials Bag";
/// `BAG_WORDS.none` and `.reward`.
pub const BAG_NONE_TEXT: &str = "You have no Materials Bag. Every General Store sells one.";
pub const BAG_REWARD_TEXT: &str = "Choose your reward first, then open your Materials Bag.";
/// The bag's template and group (`isBagItem`).
pub const BAG_TEMPLATE: f64 = 600.0;

/// `STORAGE_CONTEXT` (src/systems/horse/horseCartLaw.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageContext {
    NormalInventory = 0,
    Trade = 1,
    DungeonExitSelection = 2,
}

/// `REMOTE_TARGET_TYPES`: DFU's four, then the port's bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteTargetType {
    Dropped = 0,
    Wagon = 1,
    Loot = 2,
    Merchant = 3,
    Bag = 4,
}

/// A refusal: its reason and the words the window says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: &'static str,
    pub text: String,
}

/// `WAGON_REFUSAL.noWagon`.
pub fn no_wagon() -> Refusal {
    Refusal { reason: "noWagon", text: NO_WAGON_TEXT.into() }
}
/// `WAGON_REFUSAL.exitTooFar`.
pub fn exit_too_far() -> Refusal {
    Refusal { reason: "exitTooFar", text: EXIT_TOO_FAR_TEXT.into() }
}
/// `CHEST_ALONE_REFUSAL`.
pub fn chest_alone() -> Refusal {
    Refusal { reason: "chestAlone", text: t("Shut the chest before you open your wagon or your bag.", &[]) }
}
/// `CHEST_ACT_REFUSAL`.
pub fn chest_act() -> Refusal {
    Refusal { reason: "chestAct", text: t("Shut the chest before you do that.", &[]) }
}

/// The open container (`deps.loot`), as far as the rules read it.
#[derive(Clone, Debug, Default)]
pub struct Loot {
    /// `loot.commit` is a function: the container settles its own pieces.
    pub commits: bool,
    pub player_owned: bool,
    /// `loot.storage === true`.
    pub storage: bool,
    /// `loot.capacity()`'s answer: `{ kg, name }` with a finite kg, or None.
    pub capacity: Option<(f64, String)>,
    pub texture_archive: Option<f64>,
    pub texture_record: Option<f64>,
    /// `loot.stolenFrom` is a Set.
    pub stolen_from: bool,
}

/// The horse cart runtime's storage answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    pub allowed: bool,
    pub denial: String,
}

/// The horse cart runtime, where the host runs one.
pub struct HorseCart<'a> {
    /// `consumeWagonSelectionRequest()`'s answer.
    pub select_wagon: bool,
    /// `canAccessWagonStorage(context)`.
    pub access: &'a dyn Fn(StorageContext) -> Access,
}

/// The dungeon the player stands in, as the window reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dungeon {
    pub wagon_prompt: bool,
    pub inside: bool,
    /// `nearExit()`.
    pub near_exit: bool,
}

/// The window's doors (`deps`), read once.
#[derive(Default)]
pub struct Deps<'a> {
    pub loot: Option<Loot>,
    /// A reward tray's items, where one is up.
    pub choose_one: bool,
    pub horse_cart: Option<HorseCart<'a>>,
    pub dungeon: Option<Dungeon>,
    /// The pack (`items()`).
    pub items: Vec<Item>,
    /// `dropRefusal()`.
    pub drop_refusal: Option<Value>,
    /// `storeRefusal` is given: its answer (None = null); absent, the wild store lock's.
    pub store_refusal: Option<Option<Value>>,
    /// `wildStoreRefusal()` now.
    pub wild_refusal: Option<Value>,
}

/// The window's session state as the rules read it.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub using_wagon: bool,
    pub using_bag: bool,
    pub choose_one: bool,
    pub allow_dungeon_wagon_access: bool,
    pub dungeon_exit_access_granted: bool,
}

/// `settlesOwnPieces(deps)`.
pub fn settles_own_pieces(d: &Deps) -> bool {
    d.loot.as_ref().is_some_and(|l| l.commits)
}

/// `chestActRefusal(deps, { wear, item })`: `in_pack` is whether `item` is one of the entity's pack's.
pub fn chest_act_refusal(d: &Deps, wear: bool, in_pack: bool) -> Option<Refusal> {
    if !settles_own_pieces(d) {
        return None;
    }
    if wear && in_pack {
        None
    } else {
        Some(chest_act())
    }
}

fn tmpl(it: &Item) -> Option<f64> {
    it.num("templateIndex")
}

/// `hasCart(items)`.
pub fn has_cart(items: &[Item]) -> bool {
    items.iter().any(|it| tmpl(it) == Some(SMALL_CART_TEMPLATE))
}

/// `hasHorse(items)`.
pub fn has_horse(items: &[Item]) -> bool {
    items.iter().any(|it| tmpl(it) == Some(TRANSPORT_HORSE_TEMPLATE))
}

/// `hasMaterialsBag(items)`: the bag is held.
pub fn has_materials_bag(items: &[Item]) -> bool {
    items.iter().any(|it| tmpl(it) == Some(BAG_TEMPLATE) && it.str("group") == Some("UselessItems2"))
}

/// `transportItem(items, kind)`: the horse for `mount`, else the wagon driven. Answers its index.
pub fn transport_item(items: &[Item], kind: &str) -> Option<usize> {
    if kind != "mount" {
        return active_wagon_item(items);
    }
    items.iter().position(|it| tmpl(it) == Some(TRANSPORT_HORSE_TEMPLATE))
}

/// `openState(deps)`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    /// `'remove'` or `'equip'`.
    pub mode: &'static str,
    pub using_wagon: bool,
    pub allow_dungeon_wagon_access: bool,
    /// `dungeonExitAccessGranted`, where the horse cart answered.
    pub dungeon_exit_access_granted: Option<bool>,
    pub refusal: Option<Refusal>,
}

/// `openState(deps)`.
pub fn open_state(d: &Deps) -> Open {
    let mode = if d.loot.is_some() || d.choose_one { "remove" } else { "equip" };
    let dg = d.dungeon.unwrap_or_default();
    if let Some(rt) = d.horse_cart.as_ref() {
        let exit_request = dg.wagon_prompt && dg.inside;
        let ctx = if exit_request { StorageContext::DungeonExitSelection } else { StorageContext::NormalInventory };
        let a = (rt.access)(ctx);
        if exit_request && !a.allowed {
            return Open {
                mode,
                using_wagon: false,
                allow_dungeon_wagon_access: false,
                dungeon_exit_access_granted: None,
                refusal: Some(Refusal { reason: "horseCart", text: a.denial }),
            };
        }
        let using = a.allowed && (dg.wagon_prompt || ((rt.select_wagon || exit_request) && d.loot.is_none()));
        return Open {
            mode: if using { "remove" } else { mode },
            using_wagon: using,
            allow_dungeon_wagon_access: false,
            dungeon_exit_access_granted: Some(exit_request && a.allowed),
            refusal: None,
        };
    }
    if dg.wagon_prompt {
        return Open {
            mode: "remove",
            using_wagon: true,
            allow_dungeon_wagon_access: true,
            dungeon_exit_access_granted: None,
            refusal: None,
        };
    }
    let allow = dg.inside && has_cart(&d.items) && dg.near_exit;
    Open {
        mode,
        using_wagon: allow && d.loot.is_none(),
        allow_dungeon_wagon_access: allow,
        dungeon_exit_access_granted: None,
        refusal: None,
    }
}

/// `groundRefusalOf(deps, state)`.
pub fn ground_refusal_of(d: &Deps, s: &State) -> Option<Value> {
    if s.using_wagon || s.using_bag || s.choose_one {
        return None;
    }
    if d.loot.as_ref().is_some_and(|l| !l.player_owned) {
        return None;
    }
    d.drop_refusal.clone()
}

/// `storeRefusalOf(deps, state)`.
pub fn store_refusal_of(d: &Deps, s: &State) -> Option<Value> {
    if s.choose_one || (!s.using_wagon && !d.loot.as_ref().is_some_and(|l| l.storage)) {
        return None;
    }
    match &d.store_refusal {
        Some(r) => r.clone(),
        None => d.wild_refusal.clone(),
    }
}

/// `storeCapacityOf(deps, state)`: `{ kg, name }`, or None for no limit here.
pub fn store_capacity_of(d: &Deps, s: &State) -> Option<(f64, String)> {
    if s.using_bag {
        return Some((BAG_CAPACITY_KG, BAG_CAPACITY_NAME.into()));
    }
    if s.using_wagon || s.choose_one {
        return None;
    }
    d.loot.as_ref()?.capacity.clone().filter(|(kg, _)| kg.is_finite())
}

/// `remoteTargetType(deps, state)`.
pub fn remote_target_type(d: &Deps, s: &State) -> RemoteTargetType {
    if s.using_bag {
        RemoteTargetType::Bag
    } else if s.using_wagon {
        RemoteTargetType::Wagon
    } else if s.choose_one {
        RemoteTargetType::Merchant
    } else if d.loot.is_some() {
        RemoteTargetType::Loot
    } else {
        RemoteTargetType::Dropped
    }
}

/// `theftTarget(deps, state)`: whether the container's stolen-from set is the one a take marks.
pub fn theft_target(d: &Deps, s: &State) -> bool {
    remote_target_type(d, s) == RemoteTargetType::Loot && d.loot.as_ref().is_some_and(|l| l.stolen_from)
}

/// `dropIconRecord(archive, texture)`.
pub fn drop_icon_record(archive: i64, texture: f64) -> Option<i64> {
    let idxs = drop_icons(archive)?;
    if texture < 0.0 || texture >= idxs.len() as f64 || texture.fract() != 0.0 {
        return None;
    }
    Some(idxs[texture as usize])
}

/// `nextDropArchive(archive)`: the table's next archive, wrapping to the first.
pub fn next_drop_archive(archive: i64) -> i64 {
    let mut next = false;
    for (ai, _) in DROP_ICON_IDXS {
        if next {
            return ai;
        }
        next = ai == archive;
    }
    DROP_ICON_IDXS[0].0
}

/// A drop pile's icon: its archive and the texture's place in the archive's list (-1 for a random one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropIcon {
    pub archive: i64,
    pub texture: f64,
}

/// `openDropIcon(deps, chooseOne)`.
pub fn open_drop_icon(d: &Deps, choose_one: bool) -> DropIcon {
    let mut icon = if choose_one {
        DropIcon { archive: COMBAT_DROP_ARCHIVE, texture: 11.0 }
    } else {
        DropIcon { archive: RANDOM_TREASURE_ARCHIVE, texture: -1.0 }
    };
    if let Some(l) = d.loot.as_ref().filter(|l| l.player_owned && l.texture_archive.unwrap_or(0.0) > 0.0) {
        let archive = l.texture_archive.unwrap_or(0.0);
        icon.archive = archive as i64;
        if archive.fract() == 0.0 {
            if let Some(idxs) = drop_icons(archive as i64) {
                if let Some(i) = idxs.iter().position(|&r| Some(r as f64) == l.texture_record) {
                    icon.texture = i as f64;
                }
            }
        }
    }
    icon
}

/// `canChangeDropIcon(deps, state)`.
pub fn can_change_drop_icon(d: &Deps, s: &State) -> bool {
    match remote_target_type(d, s) {
        RemoteTargetType::Dropped => true,
        RemoteTargetType::Loot => d.loot.as_ref().is_some_and(|l| l.player_owned),
        _ => false,
    }
}

/// `cycleDropIcon(icon, by)`: 0 the next archive, else a step through its icons, wrapping.
pub fn cycle_drop_icon(icon: DropIcon, by: f64) -> DropIcon {
    if by == 0.0 {
        return DropIcon { archive: next_drop_archive(icon.archive), texture: 0.0 };
    }
    let len = drop_icons(icon.archive).map_or(0, <[i64]>::len) as f64;
    let mut tx = icon.texture + by;
    if by > 0.0 && tx >= len {
        tx = 0.0;
    }
    if by < 0.0 && tx < 0.0 {
        tx = len - 1.0;
    }
    DropIcon { archive: icon.archive, texture: tx }
}

/// A toggle's plan: refused, or the new using flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Toggle {
    Refused(Refusal),
    Wagon(bool),
    /// `{ usingBag, usingWagon }`.
    Bag(bool, bool),
}

/// `planWagonToggle(deps, state)`.
pub fn plan_wagon_toggle(d: &Deps, s: &State) -> Toggle {
    if !s.using_wagon && settles_own_pieces(d) {
        return Toggle::Refused(chest_alone());
    }
    let dg = d.dungeon.unwrap_or_default();
    if let Some(rt) = d.horse_cart.as_ref() {
        if s.using_wagon {
            return Toggle::Wagon(false);
        }
        let ctx = if s.dungeon_exit_access_granted && dg.inside {
            StorageContext::DungeonExitSelection
        } else {
            StorageContext::NormalInventory
        };
        let a = (rt.access)(ctx);
        if !a.allowed {
            return Toggle::Refused(Refusal { reason: "horseCart", text: a.denial });
        }
        return Toggle::Wagon(true);
    }
    if !has_cart(&d.items) {
        return Toggle::Refused(no_wagon());
    }
    if dg.inside && !s.allow_dungeon_wagon_access {
        return Toggle::Refused(exit_too_far());
    }
    Toggle::Wagon(!s.using_wagon)
}

/// `planBagToggle(deps, state)`.
pub fn plan_bag_toggle(d: &Deps, s: &State) -> Toggle {
    if !has_materials_bag(&d.items) {
        return Toggle::Refused(Refusal { reason: "noBag", text: BAG_NONE_TEXT.into() });
    }
    if !s.using_bag && settles_own_pieces(d) {
        return Toggle::Refused(chest_alone());
    }
    if s.choose_one && !s.using_bag {
        return Toggle::Refused(Refusal { reason: "reward", text: BAG_REWARD_TEXT.into() });
    }
    let using_bag = !s.using_bag;
    Toggle::Bag(using_bag, if using_bag { false } else { s.using_wagon })
}

/// `holdChestSave(gate, loot, again)`'s gate: whether the close waits on the container's save. `pending` is whether
/// `loot.finish()` answered a promise. Answers whether the close is held now; a held one marks the gate saving.
pub fn hold_chest_save(gate: &mut ChestGate, pending: bool) -> bool {
    if gate.saving {
        return true;
    }
    if gate.saved || !pending {
        return false;
    }
    gate.saving = true;
    true
}

/// The close's gate on a container's save.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChestGate {
    pub saving: bool,
    pub saved: bool,
}

impl ChestGate {
    /// The save settled: the close may go.
    pub fn settled(&mut self) {
        self.saving = false;
        self.saved = true;
    }
}

/// `closeSession(deps, state)`'s drop: whether the container's own pieces join the dropped pile (its icon changed),
/// and the icon the pile is dropped with (None for none).
#[derive(Clone, Debug, PartialEq)]
pub struct Close {
    pub moves_container: bool,
    /// `onDrop` is called: the pile holds something.
    pub drops: bool,
    /// `{ archive, record }` of the pile, where `dropped` is not empty and the icon names a record.
    pub drop_icon: Option<(i64, i64)>,
}

/// `closeSession(deps, state)`: `dropped` counts the pile's pieces before the move, `container` the container's.
pub fn close_session(d: &Deps, icon: Option<DropIcon>, dropped: usize, container: usize) -> Close {
    let moves = match (d.loot.as_ref(), icon) {
        (Some(l), Some(i)) if l.player_owned && l.texture_archive.unwrap_or(0.0) > 0.0 => {
            l.texture_archive != Some(i.archive as f64)
                || l.texture_record.is_none()
                || l.texture_record != drop_icon_record(i.archive, i.texture).map(|r| r as f64)
        }
        _ => false,
    };
    let n = dropped + if moves { container } else { 0 };
    let drop_icon =
        if n > 0 { icon.and_then(|i| drop_icon_record(i.archive, i.texture).map(|r| (i.archive, r))) } else { None };
    Close { moves_container: moves, drops: n > 0, drop_icon }
}
