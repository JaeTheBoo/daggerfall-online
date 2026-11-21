//! A save's own rules (`src/systems/save/save.js`) that read and mend a save as JSON: the effect copy, the Materials
//! Bag's stamps, the factions' columns, the held spells, the clocks' markers, the dungeon a load enters, every list of
//! items a save holds, and the orphaned-item sweep. The slots (`slots`), the zip transfer (`transfer`) and the base64
//! bytes (`base64`) are submodules.
//!
//! Not ported: `snapshotPlayer` and `restorePlayer` map the live JS entity field by field through some seventy systems'
//! own save halves, and the Rust client has no such entity yet. `composeSessionState` and `restoreSessionState` only
//! call those halves. `repairItemLists` runs the item crates' one-time repairs.

pub mod base64;
pub mod slots;
pub mod transfer;

use crate::js::{is_safe_integer, utf16_len};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// `src/systems/save/save.js SAVE_VERSION`.
pub const SAVE_VERSION: i64 = 1;
/// `src/systems/save/save.js QUICKSAVE_KEY`: the retired single-key quicksave.
pub const QUICKSAVE_KEY: &str = "dagger.quicksave";

/// `src/systems/save/save.js newSkillsRecentlyRaised`: two 32-bit masks over the 35 skills.
pub fn new_skills_recently_raised() -> [u32; 2] {
    [0, 0]
}

/// `src/systems/save/save.js copyEffectEntry`: an activeEffects entry detached from the live one, without its caster (a live scene
/// reference DFU does not save either). A non-object copies to `{}`.
pub fn copy_effect_entry(a: &Value) -> Value {
    let mut c = a.as_object().cloned().unwrap_or_default();
    c.shift_remove("caster");
    Value::Object(c)
}

/// `src/net/bagLaw.js DEPOSIT_MAX` (src/net/professionLaw.js WITHDRAW_MAX).
/// shortcut: private copy of src/net/bagLaw.js:DEPOSIT_MAX (dfo-trades' ground.rs holds it too), dedupe at merge.
pub const DEPOSIT_MAX: f64 = 200.0;

/// `src/net/bagLaw.js depositOrderOk`: one of DEPOSIT_ORDERS' keys.
pub fn deposit_order_ok(o: &Value) -> bool {
    matches!(o.as_str(), Some("all" | "spend" | "work"))
}

/// `src/systems/save/save.js bagTakesSaved`: a deposits' stamps table `{ id: { material, qty, order? } }`, each entry kept to a
/// deposit's bounds or dropped.
pub fn bag_takes_saved(raw: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(o) = raw.as_object() else { return out };
    for (id, t) in o {
        let qty = t.get("qty").and_then(Value::as_f64);
        let ok = utf16_len(id) <= 64
            && t.get("material").is_some_and(Value::is_string)
            && qty.is_some_and(|q| is_safe_integer(q) && (1.0..=DEPOSIT_MAX).contains(&q));
        if !ok {
            continue;
        }
        let mut e = Map::new();
        e.insert("material".into(), t["material"].clone());
        e.insert("qty".into(), t["qty"].clone());
        if let Some(order) = t.get("order").filter(|o| deposit_order_ok(o)) {
            e.insert("order".into(), order.clone());
        }
        out.insert(id.clone(), Value::Object(e));
    }
    out
}

/// `src/systems/save/save.js FACTION_RELATION_COLUMNS`: the relations play changes besides rep, flags and power.
pub const FACTION_RELATION_COLUMNS: [&str; 9] =
    ["ally1", "ally2", "ally3", "enemy1", "enemy2", "enemy3", "ruler", "rulerPowerBonus", "rulerNameSeed"];

/// The live factions as `snapshotFactionRep` reads them: each faction's record by its id.
pub type FactionDict = BTreeMap<i64, Map<String, Value>>;

/// `src/systems/save/save.js snapshotFactionRep`: the mutable columns, id-sorted so the arrays line up (a missing field is `null`).
pub fn snapshot_faction_rep(dict: &FactionDict) -> Map<String, Value> {
    let ids: Vec<i64> = dict.keys().copied().collect();
    let col = |k: &str| Value::Array(dict.values().map(|f| f.get(k).cloned().unwrap_or(Value::Null)).collect());
    let mut out = Map::new();
    out.insert("ids".into(), ids.iter().map(|i| Value::from(*i)).collect());
    for k in ["rep", "flags", "power"].into_iter().chain(FACTION_RELATION_COLUMNS) {
        out.insert(k.into(), col(k));
    }
    out
}

/// Sets `f[k]` to `v`, or deletes it where JS would write `undefined`.
fn put(f: &mut Map<String, Value>, k: &str, v: Option<&Value>) {
    match v {
        Some(v) => {
            f.insert(k.into(), v.clone());
        }
        None => {
            f.shift_remove(k);
        }
    }
}

/// `src/systems/save/save.js restoreFactionRep`: writes a snapshot back into the live factions; an id the file no longer has is
/// skipped, and each relation column only where the snapshot carries it. Answers false for no snapshot.
pub fn restore_faction_rep(dict: &mut FactionDict, snap: &Value) -> bool {
    let Some(ids) = snap.get("ids").filter(|v| crate::js::truthy(Some(v))) else { return false };
    let at = |k: &str, i: usize| snap.get(k).and_then(|c| c.get(i));
    let n = ids.as_array().map_or(0, Vec::len);
    for i in 0..n {
        let Some(id) = ids[i].as_f64().filter(|x| crate::js::is_integer(*x)) else { continue };
        let Some(f) = dict.get_mut(&(id as i64)) else { continue };
        for k in ["rep", "flags", "power"] {
            put(f, k, at(k, i));
        }
        for k in FACTION_RELATION_COLUMNS {
            if crate::js::truthy(snap.get(k)) {
                put(f, k, at(k, i));
            }
        }
    }
    true
}

/// `src/systems/save/save.js resolvePendingSpells`: the held spell indices whose records `spells_by_index` now has go to
/// `entity.spells`; the rest stay held. Answers how many came back. (The made-spell counter's reseed,
/// src/systems/spell/spellMaker.js seedCustomSpellIndex, is the spell crate's.)
pub fn resolve_pending_spells(entity: &mut Value, spells_by_index: &dyn Fn(&Value) -> Option<Value>) -> usize {
    let Some(pending) = entity.get("spellsPending").and_then(Value::as_array).filter(|p| !p.is_empty()).cloned() else {
        return 0;
    };
    let Some(e) = entity.as_object_mut() else { return 0 };
    let mut still = Vec::new();
    let mut got = 0;
    for s in pending {
        match spells_by_index(&s) {
            Some(found) => {
                let spells = e.entry("spells").or_insert_with(|| Value::Array(vec![]));
                if spells.is_null() {
                    *spells = Value::Array(vec![]);
                }
                if let Some(list) = spells.as_array_mut() {
                    list.push(found);
                }
                got += 1;
            }
            None => still.push(s),
        }
    }
    e.insert("spellsPending".into(), Value::Array(still));
    got
}

/// `src/systems/save/save.js clampMarkersAheadOf`: the effects' "last" markers ahead of the restored clock `own` brought back to it.
/// Answers how many moved.
pub fn clamp_markers_ahead_of(entity: &mut Value, own: f64) -> usize {
    if entity.is_null() || !own.is_finite() {
        return 0;
    }
    let day = (own / 1440.0).floor();
    let mut n = 0;
    let Some(list) = entity.get_mut("activeEffects").and_then(Value::as_array_mut) else { return 0 };
    for a in list.iter_mut() {
        let Some(a) = a.as_object_mut() else { continue };
        let mut cap = |a: &mut Map<String, Value>, k: &str, max: f64| {
            if let Some(v) = a.get(k).and_then(Value::as_f64) {
                if v.is_finite() && v > max {
                    a.insert(k.into(), crate::js::num(max));
                    n += 1;
                }
            }
        };
        if a.get("kind").and_then(Value::as_str) == Some("disease") {
            cap(a, "lastDay", day);
            cap(a, "startingDay", day);
        }
        cap(a, "lastMinute", own);
        for k in ["lastKilledInnocent", "lastCastMorphSelf", "lastMorphHeal", "lastUrgeNotify", "lastTimeFed"] {
            cap(a, k, own);
        }
    }
    n
}

/// The digits of a `dungeon:<id>` location key.
fn dungeon_key_id(location_key: Option<&str>) -> Option<&str> {
    let rest = location_key?.strip_prefix("dungeon:")?;
    (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then_some(rest)
}

/// What a load enters (`dungeonStartDoorFor`'s answer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartDoor {
    /// The door at this index of the doors handed in.
    Door(usize),
    /// The doorless site itself.
    Site,
}

/// `src/systems/save/save.js dungeonStartDoorFor`: the saved dungeon's own door (by `dungeon:<locationId>`), then a door of the
/// site's group, then the site itself; never a neighbour's door. `None` when there is nothing to enter.
pub fn dungeon_start_door_for(doors: &[Value], site: Option<&Value>, location_key: Option<&str>) -> Option<StartDoor> {
    if let Some(id) = dungeon_key_id(location_key) {
        let own = doors.iter().position(|e| {
            let v = e.pointer("/dfLocation/dungeon/recordElement/header/locationId");
            let s = match v {
                None | Some(Value::Null) => String::new(),
                v => crate::js::to_js_string(v),
            };
            s == id
        });
        if let Some(i) = own {
            return Some(StartDoor::Door(i));
        }
    }
    let site = site.filter(|s| !s.is_null());
    if let Some(group) = site.and_then(|s| s.get("group")).filter(|g| !g.is_null()) {
        if let Some(i) = doors.iter().position(|e| e.get("group").is_some_and(|g| crate::js::strict_eq(g, group))) {
            return Some(StartDoor::Door(i));
        }
    }
    site.map(|_| StartDoor::Site)
}

/// `src/systems/save/save.js dungeonPixelFor`: the pixel of the dungeon a pre-pixel save was taken in, found by its id among
/// `locations`; `to_pixel` is the host's map-table-to-pixel.
pub fn dungeon_pixel_for(
    location_key: Option<&str>,
    locations: &[Value],
    to_pixel: &dyn Fn(&Value) -> Option<(f64, f64)>,
) -> Option<(f64, f64)> {
    let id: f64 = dungeon_key_id(location_key)?.parse().ok()?;
    for loc in locations {
        let has = crate::js::truthy(loc.get("hasDungeon"));
        let lid = loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64);
        let table = loc.get("mapTableData").filter(|t| crate::js::truthy(Some(t)));
        if !has || lid != Some(id) || table.is_none() {
            continue;
        }
        return table.and_then(to_pixel);
    }
    None
}

/// How a `ListAt`'s pointer holds its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// The array at the pointer.
    Array,
    /// Every value of the object at the pointer (none when there is no object): `listsOf(Object.values(o))`.
    Values,
    /// The values of the object at the pointer that are objects (a companion's worn gear).
    Objects,
    /// The one item at the pointer, as a list of one.
    One,
}

/// One list of items in a save, as a JSON pointer into the save or into the restored entity (`own`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListAt {
    /// The list is the entity's own (`savedItemLists`' `own`), not the save's.
    pub in_own: bool,
    /// RFC 6901 pointer to the list's holder.
    pub pointer: String,
    /// The JS record's `kind`.
    pub kind: ListKind,
}

fn esc(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

/// The pointers among `base/<k>` that are arrays (`lists(...)`: a list that is not one holds none).
fn lists_at(root: &Value, out: &mut Vec<ListAt>, in_own: bool, ptrs: impl IntoIterator<Item = String>) {
    for p in ptrs {
        if root.pointer(&p).is_some_and(Value::is_array) {
            out.push(ListAt { in_own, pointer: p, kind: ListKind::Array });
        }
    }
}

/// Each element of the array at `p` (none when it is not one), with its pointer.
fn each(root: &Value, p: &str) -> Vec<(String, Value)> {
    root.pointer(p)
        .and_then(Value::as_array)
        .map(|a| a.iter().enumerate().map(|(i, v)| (format!("{p}/{i}"), v.clone())).collect())
        .unwrap_or_default()
}

/// Each value of the object at `p` (none when it is not one), with its pointer.
fn values(root: &Value, p: &str) -> Vec<(String, Value)> {
    root.pointer(p)
        .and_then(Value::as_object)
        .map(|o| o.iter().map(|(k, v)| (format!("{p}/{}", esc(k)), v.clone())).collect())
        .unwrap_or_default()
}

const CSA_VENDOR: &str = "come-sail-away";
const NAVAL_VENDOR: &str = "NavalCombat";
const REVENANT_VENDOR: &str = "Revenant";
const LEGACY_VENDOR: &str = "ProjectLegacy";

/// `src/net/realm/realmGoldLaw.js stashedItemLists`: every list of the character's own things where liquid wealth can lie
/// besides the pack, the wagon and the bag.
/// shortcut: private port of src/net/realm/realmGoldLaw.js:stashedItemLists (no crate owns realmGoldLaw yet), dedupe
/// at merge.
pub fn stashed_item_lists(snap: &Value) -> Vec<ListAt> {
    let mut out = Vec::new();
    let s = snap;
    let mut l = |ps: Vec<String>| lists_at(s, &mut out, false, ps);
    for (sp, _) in each(s, "/sceneCache/scenes") {
        for (c, _) in each(s, &format!("{sp}/lootContainers")) {
            l(vec![format!("{c}/items")]);
        }
        for (c, _) in each(s, &format!("{sp}/droppedPiles")) {
            l(vec![format!("{c}/items")]);
        }
        for (c, _) in values(s, &format!("{sp}/decorItems")) {
            l(vec![c]);
        }
    }
    for base in ["/world/piles", "/world/droppedLoot"] {
        for (c, _) in each(s, base) {
            l(vec![format!("{c}/items")]);
        }
    }
    for (c, foe) in each(s, "/world/foes") {
        if crate::js::truthy(foe.get("dead")) {
            l(vec![format!("{c}/items")]);
        }
    }
    let csa = format!("/modData/{CSA_VENDOR}");
    for (c, _) in each(s, &format!("{csa}/placedBoats")) {
        l(vec![format!("{c}/Items")]);
    }
    l(values(s, &format!("{csa}/packedCargoes")).into_iter().map(|(p, _)| p).collect());
    for (c, _) in each(s, &format!("/modData/{NAVAL_VENDOR}/party/party")) {
        l(vec![format!("{c}/items")]);
    }
    let feud = format!("/modData/{REVENANT_VENDOR}/list");
    let sworn = |r: &Value| crate::js::truthy(r.get("sworn")) && !crate::js::truthy(r.get("defeated"));
    for (c, r) in each(s, &feud) {
        if sworn(&r) {
            l(vec![format!("{c}/companion/items")]);
        }
    }
    // a sworn companion's worn kit is one list of its gear's pieces: no pointer names it, so it is `gear` itself
    for (c, r) in each(s, &feud) {
        if sworn(&r) && r.pointer("/companion/gear").is_some_and(Value::is_object) {
            out.push(ListAt { in_own: false, pointer: format!("{c}/companion/gear"), kind: ListKind::Objects });
        }
    }
    lists_at(s, &mut out, false, [String::from("/dragonKeep/bags")]);
    out
}

/// `src/systems/save/save.js heldItemLists`: every other list of items a save holds (customs never reads them).
pub fn held_item_lists(snap: &Value) -> Vec<ListAt> {
    let s = snap;
    let mut out = Vec::new();
    for (sp, _) in each(s, "/sceneCache/scenes") {
        // listsOf(Object.values(decorOwn)) is ONE list, the room's pieces each its own entry
        out.push(ListAt { in_own: false, pointer: format!("{sp}/decorOwn"), kind: ListKind::Values });
        for (sh, _) in values(s, &format!("{sp}/guildShelves")) {
            lists_at(s, &mut out, false, [format!("{sh}/items")]);
        }
    }
    for (c, foe) in each(s, "/world/foes") {
        if !crate::js::truthy(foe.get("dead")) {
            lists_at(s, &mut out, false, [format!("{c}/items")]);
        }
    }
    for base in ["/world/guards", "/interior/foes", "/interior/guards"] {
        for (c, _) in each(s, base) {
            lists_at(s, &mut out, false, [format!("{c}/items")]);
        }
    }
    for (c, _) in each(s, &format!("/modData/{REVENANT_VENDOR}/list")) {
        lists_at(s, &mut out, false, [format!("{c}/took")]);
    }
    for (q, _) in each(s, "/quest/machine/quests") {
        for (r, res) in each(s, &format!("{q}/resources")) {
            if crate::js::truthy(res.pointer("/resourceSpecific/item")) {
                // one item kept as its own list of one
                out.push(ListAt { in_own: false, pointer: format!("{r}/resourceSpecific/item"), kind: ListKind::One });
            }
            lists_at(s, &mut out, false, [format!("{r}/resourceSpecific/itemQueue")]);
        }
    }
    let line = format!("/modData/{LEGACY_VENDOR}");
    for (p, _) in each(s, &format!("{line}/people")) {
        lists_at(s, &mut out, false, [format!("{p}/bequest")]);
    }
    lists_at(s, &mut out, false, [format!("{line}/pending/bequest")]);
    for (r, _) in each(s, &format!("{line}/remains")) {
        lists_at(s, &mut out, false, [format!("{r}/items"), format!("{r}/first")]);
    }
    out
}

/// `src/systems/save/save.js savedItemLists`: the character's own five lists (`own`'s when a load passes the entity it restores),
/// then every list customs reads, then every other.
pub fn saved_item_lists(snap: &Value, own: Option<&Value>) -> Vec<ListAt> {
    let (root, in_own) = match own {
        Some(o) => (o, true),
        None => (snap, false),
    };
    let mut out = Vec::new();
    lists_at(
        root,
        &mut out,
        in_own,
        ["items", "wagonItems", "bagItems", "furnishings", "otherItems"].map(|k| format!("/{k}")),
    );
    out.extend(stashed_item_lists(snap));
    out.extend(held_item_lists(snap));
    out
}

/// The items a `ListAt` names.
pub fn items_at<'a>(snap: &'a Value, own: Option<&'a Value>, at: &ListAt) -> Vec<&'a Value> {
    let root = if at.in_own { own.unwrap_or(snap) } else { snap };
    let held = root.pointer(&at.pointer);
    match (at.kind, held) {
        (ListKind::Array, Some(Value::Array(a))) => a.iter().collect(),
        (ListKind::Values, Some(Value::Object(o))) => o.values().collect(),
        (ListKind::Objects, Some(Value::Object(o))) => o.values().filter(|v| v.is_object()).collect(),
        (ListKind::One, Some(v)) => vec![v],
        _ => vec![],
    }
}

/// `src/systems/save/save.js removeOrphanedItems` (DFU's ItemCollection.RemoveOrphanedItems): a quest item goes when its quest is gone
/// or tombstoned, anything else when no name resolves (its own, its short name, its template's). An equipped piece is
/// taken off the doll first (`unequip` gets its `equipSlot`). Answers how many went.
pub fn remove_orphaned_items(
    collection: &mut Vec<Value>,
    get_quest: &dyn Fn(&Value) -> Option<Value>,
    template_name: &dyn Fn(&Value) -> Option<String>,
    unequip: &mut dyn FnMut(&Value),
) -> usize {
    let mut n = 0;
    let mut i = collection.len();
    while i > 0 {
        i -= 1;
        let it = &collection[i];
        if !crate::js::truthy(Some(it)) {
            continue;
        }
        let orphaned = if crate::js::truthy(it.get("questItem")) {
            let uid = it.get("questUID").cloned().unwrap_or(Value::Null);
            match get_quest(&uid) {
                None => true,
                Some(q) => q.is_null() || crate::js::truthy(q.get("questTombstoned")),
            }
        } else {
            let tpl = it.get("templateIndex").cloned().unwrap_or(Value::Null);
            !crate::js::truthy(it.get("name"))
                && !crate::js::truthy(it.get("shortName"))
                && template_name(&tpl).is_none_or(|s| s.is_empty())
        };
        if !orphaned {
            continue;
        }
        if let Some(slot) = it.get("equipSlot").filter(|s| !s.is_null()) {
            unequip(slot);
        }
        collection.remove(i);
        n += 1;
    }
    n
}

/// `src/systems/save/save.js removeAllOrphanedItems`: the pack, the wagon, the bag, the dragon's saddlebags and the repairer's shelf,
/// in that order.
pub fn remove_all_orphaned_items(
    entity: &mut Value,
    get_quest: &dyn Fn(&Value) -> Option<Value>,
    template_name: &dyn Fn(&Value) -> Option<String>,
    unequip: &mut dyn FnMut(&Value),
) -> usize {
    let mut count = 0;
    for p in ["/items", "/wagonItems", "/bagItems", "/dragonKeep/bags", "/otherItems"] {
        if let Some(list) = entity.pointer_mut(p).and_then(Value::as_array_mut) {
            count += remove_orphaned_items(list, get_quest, template_name, unequip);
        }
    }
    count
}
