//! A building's shared world (`src/world/interior/interiorShared.js`): what this client tells the room about its shelves
//! and containers (`interiorLootRecords`, `publishWhole`), how the room's word lands on them (`applyInteriorLoot`), the
//! building's memory composed and landed (`composeInteriorShared`, `applyInteriorShared`), a refused act's current
//! records (`interiorActionRecords`), and the action record's shared half and projection
//! (src/world/actionSystem.js `sharedRecord`, `validActionRecord`).
//!
//! dfo-worldrules' `interior` holds the keys (`interiorLocationKey`, `layoutRoomKey`, `interiorLootKeyOf`),
//! `withoutCarried` and the record's day law; this module uses them. A `container:` a live room holds speaks the
//! cupboards' law (src/world/interior/interiorRoomLoot.js over [`crate::room_claims`]): the host hands its state
//! machine in as a [`CupboardRoom`]. The item law (`validLootList`, `peerHanded`, `neverPeerHanded`) is the caller's:
//! it comes in as closures, so this half never registers it.

use serde_json::{json, Map, Value};

use dfo_worldrules::interior::{interior_loot_key_of, without_carried, Carried, LOOT_LIST_MAX};

/// A shelf or a container: its list (`None` while nobody opened it) and the day it was stocked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LootTarget {
    pub items: Option<Vec<Value>>,
    pub stocked_date: Option<f64>,
}

/// The building's containers as the interior context holds them (`ctx.shelves`, `ctx.containers`); `None` is a hole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Building {
    pub shelves: Vec<Option<LootTarget>>,
    pub containers: Vec<Option<LootTarget>>,
}

/// The cupboards' room law the host runs (interiorRoomLoot.js `createInteriorRoomLoot`'s `live`, `records`, `land`).
pub trait CupboardRoom {
    fn live(&self) -> bool;
    fn records(&mut self, b: &Building, canon: &str) -> Vec<Value>;
    fn land(&mut self, b: &mut Building, rec: &Value, from: Option<&str>, today: Option<f64>) -> bool;
}

/// The item law the caller hands in.
pub struct ItemLaw<'a> {
    /// `peerHanded(validLootList(r))`: a word's list projected, or `None` when this build cannot read it.
    pub project: &'a dyn Fn(&Value) -> Option<Vec<Value>>,
    /// `neverPeerHanded(it)`: a bound piece or a letter of credit.
    pub never_handed: &'a dyn Fn(&Value) -> bool,
}

/// `interiorLootTarget(ctx, key)`: the shelf or container a loot key names.
pub fn interior_loot_target<'b>(b: &'b mut Building, key: &str) -> Option<&'b mut LootTarget> {
    let canon = interior_loot_key_of(key)?;
    let (kind, i) = canon.split_once(':')?;
    let i: usize = i.parse().ok()?;
    let list = if kind == "shelf" { &mut b.shelves } else { &mut b.containers };
    list.get_mut(i)?.as_mut()
}

fn clear_stolen(mut it: Value) -> Value {
    dfo_sysb::sw::theft::clear_stolen(&mut it);
    it
}

/// `interiorLootRecords(ctx, keys, tooBig, bag)`: what this client would tell the room about these containers now -
/// the opened ones, each under the cap (a longer one is named once in `too_big` and stays the player's own). A
/// container a live room holds says the room's word instead.
pub fn interior_loot_records(
    b: &mut Building,
    keys: &[String],
    too_big: &mut Vec<String>,
    law: &ItemLaw<'_>,
    mut room: Option<&mut dyn CupboardRoom>,
) -> Vec<Value> {
    let mut out = vec![];
    for key in keys {
        let canon = interior_loot_key_of(key);
        if let (Some(c), Some(r)) = (&canon, room.as_deref_mut()) {
            if c.starts_with("container:") && r.live() {
                out.extend(r.records(b, c));
                continue;
            }
        }
        let Some(canon) = canon else { continue };
        let Some(t) = interior_loot_target(b, &canon) else { continue };
        let Some(items) = &t.items else { continue };
        if items.len() > LOOT_LIST_MAX {
            if !too_big.contains(&canon) {
                too_big.push(canon);
            }
            continue;
        }
        too_big.retain(|k| *k != canon);
        let r: Vec<Value> = items.iter().filter(|it| !(law.never_handed)(it)).cloned().map(clear_stolen).collect();
        let d = t.stocked_date.filter(|d| d.is_finite()).unwrap_or(0.0);
        out.push(json!({ "k": canon, "r": r, "d": d }));
    }
    out
}

/// What `applyInteriorLoot` reads besides the list.
#[derive(Default)]
pub struct LandOpts<'a> {
    pub seen: Vec<String>,
    pub open_key: Option<String>,
    pub today: Option<f64>,
    /// `None`: no said-once set for words this build cannot read.
    pub unreadable: Option<Vec<String>>,
    pub carried: Option<&'a Carried<'a, Value>>,
    /// The sender (`None`: the room's memory).
    pub from: Option<String>,
    /// `stockServed()`: the server stocks this building's shelves.
    pub stock_served: bool,
}

fn add(set: &mut Vec<String>, k: &str) {
    if !set.iter().any(|s| s == k) {
        set.push(k.to_string());
    }
}

/// `applyInteriorLoot(ctx, list, opts)`: the room's word about the building's containers landed in place - never on
/// the one this player has open, never a piece the reader carries, a record's day projected and only moving forward.
/// Answers how many landed; `opts.seen` gains every key the room spoke.
pub fn apply_interior_loot(
    b: &mut Building,
    list: &Value,
    opts: &mut LandOpts<'_>,
    law: &ItemLaw<'_>,
    mut room: Option<&mut dyn CupboardRoom>,
) -> f64 {
    let mut n = 0.0;
    for rec in list.as_array().map_or(&[][..], Vec::as_slice) {
        let Some(canon) = rec.get("k").and_then(Value::as_str).and_then(interior_loot_key_of) else { continue };
        if let Some(r) = room.as_deref_mut() {
            if r.live() && canon.starts_with("container:") {
                let mut landed = rec.clone();
                if let Some(o) = landed.as_object_mut() {
                    o.insert("k".into(), json!(canon));
                }
                if r.land(b, &landed, opts.from.as_deref(), opts.today) {
                    n += 1.0;
                }
                continue;
            }
        }
        if canon.starts_with("shelf:") && opts.stock_served {
            continue;
        }
        let Some(d) = rec.get("d").and_then(Value::as_f64) else { continue };
        if d < 0.0 || opts.today.is_some_and(|t| d > t + 1.0) {
            continue;
        }
        let Some(items) = (law.project)(rec.get("r").unwrap_or(&Value::Null)) else {
            if let Some(u) = opts.unreadable.as_mut() {
                if interior_loot_target(b, &canon).is_some() {
                    add(&mut opts.seen, &canon);
                    add(u, &canon);
                }
            }
            continue;
        };
        if interior_loot_target(b, &canon).is_none() {
            continue;
        }
        let items: Vec<Value> = items.into_iter().map(clear_stolen).collect();
        add(&mut opts.seen, &canon);
        if let Some(u) = opts.unreadable.as_mut() {
            u.retain(|k| *k != canon);
        }
        if opts.open_key.as_deref() == Some(canon.as_str()) {
            n += 1.0;
            continue;
        }
        let lands = without_carried(&items, opts.carried, canon.starts_with("shelf:"));
        let t = interior_loot_target(b, &canon).expect("checked above");
        t.items = Some(lands);
        let own = t.stocked_date.filter(|d| d.is_finite()).unwrap_or(0.0);
        t.stocked_date = Some(dfo_motor::jsmath::max(own, d.floor()));
        n += 1.0;
    }
    n
}

/// src/world/actionSystem.js `ACTION_STATES`.
pub const ACTION_STATES: [&str; 4] = ["start", "forward", "end", "reverse"];
/// src/world/actionSystem.js `ACTION_LOCK_MAX`.
pub const ACTION_LOCK_MAX: f64 = 255.0;

/// src/world/actionSystem.js `sharedRecord(r)`: an action record without the picker's own latch.
pub fn shared_record(r: &Value) -> Value {
    let mut r = r.clone();
    if let Some(o) = r.as_object_mut() {
        o.remove("failedSkillLevel");
    }
    r
}

/// src/world/actionSystem.js `validActionRecord(r)`: one action record off the wire, projected and clamped, or none.
pub fn valid_action_record(r: &Value) -> Option<Value> {
    let o = r.as_object()?;
    let key = o.get("key")?.as_str().filter(|k| !k.is_empty() && k.encode_utf16().count() <= 128)?;
    let state = |v: Option<&Value>| v.and_then(Value::as_str).filter(|s| ACTION_STATES.contains(s)).map(String::from);
    let unit = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|x| (0.0..=1.0).contains(x));
    let st = state(o.get("state"))?;
    let t = unit(o.get("t"))?;
    let mut out = Map::new();
    out.insert("key".into(), json!(key));
    out.insert("state".into(), json!(st));
    out.insert("t".into(), json!(t));
    if let Some(lock) = o.get("lock").filter(|v| !v.is_null()) {
        let l = lock.as_f64().filter(|l| l.fract() == 0.0 && (0.0..=ACTION_LOCK_MAX).contains(l))?;
        out.insert("lock".into(), json!(l));
    }
    if let Some(ms) = o.get("moveState").filter(|v| !v.is_null()) {
        let ms = state(Some(ms))?;
        let mt = match o.get("moveT") {
            None | Some(Value::Null) => Some(0.0),
            v => unit(v),
        }?;
        out.insert("moveState".into(), json!(ms));
        out.insert("moveT".into(), json!(mt));
    }
    Some(Value::Object(out))
}

/// `composeInteriorShared(ctx, bag)`: the building's shared world for the room's memory - the opened containers the
/// room knows of and every action record's shared half (`actions` the context's `collectSaveData()`).
#[allow(clippy::too_many_arguments)]
pub fn compose_interior_shared(
    b: &mut Building,
    actions: &[Value],
    location_key: Option<&str>,
    stamp: &str,
    seen: &[String],
    too_big: &mut Vec<String>,
    home: bool,
    law: &ItemLaw<'_>,
    room: Option<&mut dyn CupboardRoom>,
) -> Option<Value> {
    let location_key = location_key.filter(|k| !k.is_empty())?;
    let loot = if home { vec![] } else { interior_loot_records(b, seen, too_big, law, room) };
    Some(json!({
        "locationKey": location_key,
        "stamp": stamp,
        "world": { "loot": loot, "actions": actions.iter().map(shared_record).collect::<Vec<_>>() },
    }))
}

/// `applyInteriorShared(ctx, shared, bag)`: the room's memory landed once, never its own. Answers `None` when it does
/// not land, else the projected action records the host restores (as a restore, not a swing heard).
#[allow(clippy::too_many_arguments)]
pub fn apply_interior_shared(
    b: &mut Building,
    shared: &Value,
    location_key: Option<&str>,
    stamp: &str,
    home: bool,
    opts: &mut LandOpts<'_>,
    law: &ItemLaw<'_>,
    room: Option<&mut dyn CupboardRoom>,
) -> Option<Vec<Value>> {
    let location_key = location_key.filter(|k| !k.is_empty())?;
    if shared.get("locationKey").and_then(Value::as_str) != Some(location_key) {
        return None;
    }
    let world = shared.get("world").filter(|w| w.is_object() || w.is_array())?;
    if shared.get("stamp").and_then(Value::as_str) == Some(stamp) {
        return None;
    }
    let acts: Vec<Value> = world
        .get("actions")
        .and_then(Value::as_array)
        .map_or(vec![], |a| a.iter().filter_map(valid_action_record).collect());
    if !home {
        opts.from = None;
        apply_interior_loot(b, world.get("loot").unwrap_or(&Value::Null), opts, law, room);
    }
    Some(acts)
}

/// `interiorActionRecords(ctx, keys, bag)`: the current shared record of each named door or container, for an act the
/// wire refused.
#[allow(clippy::too_many_arguments)]
pub fn interior_action_records(
    b: &mut Building,
    actions: &[Value],
    keys: &[String],
    location_key: Option<&str>,
    too_big: &mut Vec<String>,
    home: bool,
    law: &ItemLaw<'_>,
    room: Option<&mut dyn CupboardRoom>,
) -> Option<Value> {
    let location_key = location_key.filter(|k| !k.is_empty())?;
    if keys.is_empty() {
        return None;
    }
    let a: Vec<Value> = actions
        .iter()
        .filter(|r| r.get("key").and_then(Value::as_str).is_some_and(|k| keys.iter().any(|w| w == k)))
        .map(shared_record)
        .collect();
    let l = if home { vec![] } else { interior_loot_records(b, keys, too_big, law, room) };
    if a.is_empty() && l.is_empty() {
        return None;
    }
    let mut o = Map::new();
    o.insert("k".into(), json!(location_key));
    if !a.is_empty() {
        o.insert("a".into(), json!(a));
    }
    if !l.is_empty() {
        o.insert("l".into(), json!(l));
    }
    Some(Value::Object(o))
}

/// WORLD6a's bag, the said-once sets `publishWhole` reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfBag {
    pub location_key: Option<String>,
    pub home: bool,
    pub seen: Vec<String>,
    pub too_big: Vec<String>,
    pub unreadable: Vec<String>,
}

/// `publishWhole(ctx, canon, bag, { claim })`: a shelf's (or a room-less container's) whole list said to the room - on
/// the open (a `claim`, only for a container the room has not spoken about), a restock, and the close. Answers the act
/// frame `{ k, l }` to send and whether it is the first word about it (the memory goes out now), or `None`.
pub fn publish_whole(
    b: &mut Building,
    canon: &str,
    bag: &mut ShelfBag,
    claim: bool,
    stock_served: bool,
    law: &ItemLaw<'_>,
) -> Option<(Value, bool)> {
    let key = bag.location_key.clone().filter(|k| !k.is_empty())?;
    if canon.is_empty() || bag.home || bag.unreadable.iter().any(|k| k == canon) {
        return None;
    }
    if claim && bag.seen.iter().any(|k| k == canon) {
        return None;
    }
    if canon.starts_with("shelf:") && stock_served {
        return None;
    }
    let l = interior_loot_records(b, &[canon.to_string()], &mut bag.too_big, law, None);
    if l.is_empty() {
        return None;
    }
    let first = !bag.seen.iter().any(|k| k == canon);
    add(&mut bag.seen, canon);
    Some((json!({ "k": key, "l": l }), first))
}
