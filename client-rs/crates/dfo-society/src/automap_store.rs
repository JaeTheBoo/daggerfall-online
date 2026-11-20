//! The dungeon automap's discovery (`src/systems/automap/automap.js`, DFU's Automap.cs): the per-dungeon records and
//! their save, the reveal law's three-ray scans, the entrance beacon, the user notes, the teleporter connections, the
//! walked trail and its drops, and the console commands' answers. No drawing.
//!
//! CLIENT-DECIDES: a mate's revealed rows are taken on the client's word (automap.js:1176 `mergePartyAutomap`);
//! the relay forwards them unchecked.
//!
//! The JS keeps one module-wide store; [`AutomapStore`] is that store. The map-keep setting
//! (`Map/AutomapNumberOfDungeons`, clamped 0..100) is the caller's to set.

use crate::automap::{AutomapModel, AABB_TOLERANCE};
use crate::party_js::{cos, hypot, hypot3, sin};
use crate::party_ping::RayCollider;
use dfo_sheet::js::{number_to_string, round, string_to_number};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::rc::Rc;

pub const SCAN_INTERVAL_S: f64 = 1.0 / 5.0;
pub const RAYCAST_DISTANCE_DOWN: f64 = 3.0;
pub const RAYCAST_DISTANCE_VIEW: f64 = 30.0;
pub const RAYCAST_DISTANCE_ENTRANCE: f64 = 100.0;
pub const FLOOR_MARCH_STEP: f64 = 1.0;
pub const PROTECTION_RAYCAST_OFFSET: f64 = 0.1;
/// DFU's per-ray true-vs-copy tolerance: recorded, not applied (the door-bucket test is its whole content here).
pub const HIT_DISTANCE_AGREEMENT: f64 = 0.01;
/// motor.js's standing capsule and eye.
pub const CAPSULE_RADIUS: f64 = 0.35;
pub const CAPSULE_HEIGHT: f64 = 1.8;
pub const EYE_HEIGHT: f64 = 1.7;
pub const DEFAULT_SLICING_BIAS_Y: f64 = 0.2;
pub const AUTOMAP_LAYOUTS_KEPT: usize = 2;
pub const NOTE_SPAWN_NORMAL_OFFSET: f64 = 0.7;
pub const NOTE_MIN_DISTANCE: f64 = 1.0;
pub const NOTE_MAX_CHARACTERS: usize = 50;
pub const NOTE_WIDTH_OVERRIDE: f64 = 306.0;
pub const USER_NOTE_MARKER_PREFIX: &str = "UserNoteMarker_";
pub const TELEPORTER_ENTRANCE_OFFSET: [f64; 3] = [0.0, 1.0, 0.0];
pub const TELEPORTER_EXIT_OFFSET: [f64; 3] = [0.0, 0.2, 0.0];
pub const TRAIL_CELL: f64 = 1.0;
pub const TRAIL_FILL_M: f64 = 3.0;
pub const TRAIL_FALL_M: f64 = 1.0;
pub const TRAIL_LAND_FILL_M: f64 = 2.0 * TRAIL_FILL_M;
pub const TRAIL_DROPS_MAX: usize = 256;

/// A set of keys in insertion order (a JS `Set` of strings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeySet {
    order: Vec<String>,
    has: HashSet<String>,
}

impl KeySet {
    pub fn insert(&mut self, k: &str) -> bool {
        if self.has.contains(k) {
            return false;
        }
        self.has.insert(k.to_string());
        self.order.push(k.to_string());
        true
    }
    pub fn contains(&self, k: &str) -> bool {
        self.has.contains(k)
    }
    pub fn len(&self) -> usize {
        self.order.len()
    }
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.order.iter()
    }
    fn from_value(v: Option<&Value>) -> KeySet {
        let mut s = KeySet::default();
        for k in v.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            s.insert(k);
        }
        s
    }
    fn to_value(&self) -> Value {
        Value::Array(self.order.iter().map(|k| Value::String(k.clone())).collect())
    }
}

/// A user note marker.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub position: [f64; 3],
    pub note: String,
}

/// One end of a teleporter: its position and its yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortalEnd {
    pub pos: [f64; 3],
    pub yaw_deg: f64,
}

/// A teleporter connection, entrance and exit, offsets applied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Connection {
    pub entrance: PortalEnd,
    pub exit: PortalEnd,
}

/// A layout's discovery set aside under its own blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptLayout {
    pub block_names: Vec<Option<String>>,
    pub revealed: KeySet,
    pub entrance_discovered: bool,
    pub notes: Vec<(f64, Note)>,
    pub teleporters: Vec<(String, Connection)>,
    pub trail: Option<KeySet>,
    pub trail_all: bool,
    pub drops: Option<Vec<(String, [f64; 6])>>,
}

/// A dungeon's (or a building's) automap record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutomapRecord {
    pub revealed: KeySet,
    pub visited_this_run: KeySet,
    pub entrance_discovered: bool,
    /// Minutes of the game clock.
    pub last_visited: f64,
    /// The layout the discovery was recorded against, by block.
    pub block_names: Option<Vec<Option<String>>>,
    /// Notes by id, in ascending id order (the SortedList's).
    pub notes: Vec<(f64, Note)>,
    /// Connections by key, in insertion order.
    pub teleporters: Vec<(String, Connection)>,
    pub trail: Option<KeySet>,
    pub trail_all: bool,
    pub drops: Option<Vec<(String, [f64; 6])>>,
    pub layouts: Option<Vec<(String, KeptLayout)>>,
    trail_last: Option<[f64; 3]>,
    trail_fall: Option<f64>,
}

impl AutomapRecord {
    /// `newAutomapRecord()`: an empty record with an empty trail.
    pub fn new() -> AutomapRecord {
        AutomapRecord { trail: Some(KeySet::default()), ..Default::default() }
    }
}

/// `automapDungeonKey(regionIndex, name)`.
pub fn automap_dungeon_key(region_index: f64, name: &str) -> String {
    format!("{}/{name}", number_to_string(region_index))
}

/// The location fields `automapKeyOf` reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutomapLoc {
    pub name: Option<String>,
    pub region_index: Option<f64>,
    pub arena: bool,
    pub capital: bool,
    pub country: bool,
    pub map_id: Option<f64>,
}

fn uint32(v: f64) -> u32 {
    dfo_sheet::js::to_int32(v) as u32
}

/// `automapKeyOf(loc, name)`: DFU's (region, name); an Arena place by its map id alone; a lair past the Bay with its
/// map id after.
pub fn automap_key_of(loc: Option<&AutomapLoc>, name: Option<&str>) -> String {
    let region = loc.and_then(|l| l.region_index).unwrap_or(-1.0);
    let map_id = uint32(loc.and_then(|l| l.map_id).unwrap_or(0.0));
    if loc.is_some_and(|l| l.arena && !l.capital) {
        return automap_dungeon_key(region, &format!("arena#{map_id}"));
    }
    let name = name.map(str::to_string).or_else(|| loc.and_then(|l| l.name.clone())).unwrap_or_default();
    let suffix = if loc.is_some_and(|l| l.country) { format!("#{map_id}") } else { String::new() };
    format!("{}{suffix}", automap_dungeon_key(region, &name))
}

/// Which record a store call means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutomapTarget {
    Dungeon(String),
    Interior,
    /// A level with no map to keep (`detachedAutomapRecord`).
    Detached,
    /// The record the console's live pair still holds after the store let it go (the JS pair holds the object).
    Orphan,
}

/// The module's store: the dungeon records in insertion order, the one interior record, the live pair the console
/// reads, and the debug teleport toggle.
#[derive(Debug, Default)]
pub struct AutomapStore {
    dungeons: Vec<(String, AutomapRecord)>,
    interior: Option<AutomapRecord>,
    detached: Option<AutomapRecord>,
    orphan: Option<AutomapRecord>,
    live: Option<(AutomapTarget, Rc<AutomapModel>)>,
    inside: bool,
    live_key: Option<String>,
    debug_teleport: bool,
    /// The `Map/AutomapNumberOfDungeons` setting (0..100; 0 forgets each map on leaving).
    pub keep_dungeons: i64,
}

impl AutomapStore {
    pub fn new(keep_dungeons: i64) -> AutomapStore {
        AutomapStore { keep_dungeons, ..Default::default() }
    }

    fn index(&self, key: &str) -> Option<usize> {
        self.dungeons.iter().position(|(k, _)| k == key)
    }

    /// `getDungeonAutomap(key)`.
    pub fn get(&self, key: &str) -> Option<&AutomapRecord> {
        self.index(key).map(|i| &self.dungeons[i].1)
    }

    /// The dungeon keys in the store's order.
    pub fn keys(&self) -> Vec<&str> {
        self.dungeons.iter().map(|(k, _)| k.as_str()).collect()
    }

    /// The record a target names.
    pub fn record_mut(&mut self, t: &AutomapTarget) -> Option<&mut AutomapRecord> {
        match t {
            AutomapTarget::Dungeon(k) => {
                let i = self.index(k)?;
                Some(&mut self.dungeons[i].1)
            }
            AutomapTarget::Interior => self.interior.as_mut(),
            AutomapTarget::Detached => self.detached.as_mut(),
            AutomapTarget::Orphan => self.orphan.as_mut(),
        }
    }

    /// Before the store drops or replaces the record the live pair holds, the pair keeps it as the orphan.
    fn let_go(&mut self, gone: impl Fn(&AutomapTarget) -> bool) {
        let Some(t) = self.live.as_ref().map(|l| l.0.clone()).filter(|t| *t != AutomapTarget::Orphan && gone(t)) else {
            return;
        };
        if let Some(rec) = self.record_mut(&t).map(|r| r.clone()) {
            self.orphan = Some(rec);
            if let Some(l) = self.live.as_mut() {
                l.0 = AutomapTarget::Orphan;
            }
        }
    }

    /// `detachedAutomapRecord()`: a fresh record outside the store's dictionary.
    pub fn detach(&mut self) -> &mut AutomapRecord {
        self.let_go(|t| *t == AutomapTarget::Detached);
        self.detached.insert(AutomapRecord::new())
    }

    /// `enterDungeonAutomap(key, nowMinutes, {fromLoad})`: fetch or create; a real entry stamps, resets this run and
    /// prunes, a load does none of that.
    pub fn enter_dungeon(&mut self, key: &str, now_minutes: f64, from_load: bool) -> &mut AutomapRecord {
        if self.index(key).is_none() {
            self.dungeons.push((key.to_string(), AutomapRecord::new()));
        }
        self.inside = true;
        self.live_key = Some(key.to_string());
        if !from_load {
            if let Some(i) = self.index(key) {
                self.dungeons[i].1.last_visited = now_minutes;
                self.dungeons[i].1.visited_this_run = KeySet::default();
            }
            self.prune();
        }
        let i = self.index(key).unwrap_or(0);
        &mut self.dungeons[i].1
    }

    /// `exitDungeonAutomap(nowMinutes)`: stamp the exit time; at 0 dungeons kept, forget every map.
    pub fn exit_dungeon(&mut self, now_minutes: Option<f64>) {
        if let (Some(k), Some(now)) = (self.live_key.clone(), now_minutes.filter(|v| v.is_finite())) {
            if let Some(i) = self.index(&k) {
                self.dungeons[i].1.last_visited = now;
            }
        }
        let was_inside = self.inside;
        self.inside = false;
        self.live_key = None;
        self.live = None;
        if was_inside && self.keep_dungeons == 0 {
            self.dungeons.clear();
        }
    }

    /// `pruneAutomapStore()`: everything strictly older than the N-th newest goes; the live dungeon never.
    pub fn prune(&mut self) {
        let n = self.keep_dungeons.max(1) as usize;
        if self.dungeons.len() <= n {
            return;
        }
        let mut stamps: Vec<f64> = self.dungeons.iter().map(|(_, r)| r.last_visited).collect();
        stamps.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        let limit = stamps[n - 1];
        let live = self.live_key.clone();
        let gone: Vec<String> = self
            .dungeons
            .iter()
            .filter(|(k, r)| r.last_visited < limit && Some(k) != live.as_ref())
            .map(|(k, _)| k.clone())
            .collect();
        self.let_go(|t| matches!(t, AutomapTarget::Dungeon(k) if gone.contains(k)));
        self.dungeons.retain(|(k, _)| !gone.contains(k));
    }

    /// `automapIsPlayerInside()`: in a dungeon, or a building's map stands.
    pub fn is_player_inside(&self) -> bool {
        self.inside || self.interior.is_some()
    }

    /// `snapshotAutomap(nowMinutes)`: the save's envelope.
    pub fn snapshot(&mut self, now_minutes: Option<f64>) -> Value {
        if !self.is_player_inside() && self.keep_dungeons == 0 {
            self.let_go(|t| matches!(t, AutomapTarget::Dungeon(_)));
            self.dungeons.clear();
            return json!({});
        }
        if let (Some(k), Some(now)) = (self.live_key.clone(), now_minutes.filter(|v| v.is_finite())) {
            if let Some(i) = self.index(&k) {
                self.dungeons[i].1.last_visited = now;
                self.prune();
            }
        }
        let mut out = Map::new();
        for (key, rec) in &self.dungeons {
            out.insert(key.clone(), record_value(rec));
        }
        Value::Object(out)
    }

    /// `restoreAutomap(snap)`: the store becomes the save's; nobody stands in any of its dungeons yet. A save with
    /// no automap field leaves the store untouched.
    pub fn restore(&mut self, snap: Option<&Value>) {
        let Some(snap) = snap.filter(|v| !v.is_null() && JsTruthy::truthy(*v)) else { return };
        self.dungeons.clear();
        self.inside = false;
        self.live_key = None;
        self.live = None;
        let Some(obj) = snap.as_object() else { return };
        for (key, rec) in obj {
            if !rec.is_object() {
                continue;
            }
            let r = restored_record(rec);
            match self.index(key) {
                Some(i) => self.dungeons[i].1 = r,
                None => self.dungeons.push((key.clone(), r)),
            }
        }
    }

    /// `resetAutomapStore()`.
    pub fn reset(&mut self) {
        self.dungeons.clear();
        self.inside = false;
        self.live_key = None;
        self.live = None;
        self.interior = None;
    }

    /// `enterInteriorAutomap({dungeonEntranceDiscovered})`: a fresh record every visit; the beacon lit, then
    /// everything hidden, then lit again only by the town's dungeon record.
    pub fn enter_interior(&mut self, dungeon_entrance_discovered: bool) -> &mut AutomapRecord {
        self.let_go(|t| *t == AutomapTarget::Interior);
        let mut rec = AutomapRecord::default();
        setup_interior_entrance_beacon(&mut rec);
        hide_all(&mut rec);
        if dungeon_entrance_discovered {
            rec.entrance_discovered = true;
        }
        self.interior.insert(rec)
    }

    /// `exitInteriorAutomap()`.
    pub fn exit_interior(&mut self) {
        self.interior = None;
        self.live = None;
    }

    pub fn interior(&self) -> Option<&AutomapRecord> {
        self.interior.as_ref()
    }

    /// `bindAutomapLayout(rec, model)`, and the live pair the console reads latched.
    pub fn bind_layout(&mut self, target: AutomapTarget, model: Rc<AutomapModel>) -> bool {
        // a missing record latches nothing, as the JS returns before it does
        if self.record_mut(&target).is_none() {
            return false;
        }
        self.live = Some((target.clone(), model.clone()));
        self.record_mut(&target).is_some_and(|rec| bind_record_layout(rec, &model))
    }

    /// `automapInstance()` is set.
    pub fn has_instance(&self) -> bool {
        self.live.is_some()
    }

    /// `automapDebugTeleportMode()`.
    pub fn debug_teleport_mode(&self) -> bool {
        self.debug_teleport
    }

    /// The three console commands' answers (AutoMapConsoleCommands); none for another name.
    pub fn command(&mut self, name: &str) -> Option<&'static str> {
        const OUTSIDE: &str = "this command only has an effect when inside a dungeon";
        const NO_INSTANCE: &str = "Automap instance not found";
        match name {
            "map_revealall" | "map_hideall" => {
                if !self.is_player_inside() {
                    return Some(OUTSIDE);
                }
                let Some((target, model)) = self.live.clone() else { return Some(NO_INSTANCE) };
                let rec = self.record_mut(&target);
                if name == "map_revealall" {
                    if let Some(rec) = rec {
                        reveal_all(rec, &model);
                    }
                    Some("dungeon has been completely revealed on the automap")
                } else {
                    if let Some(rec) = rec {
                        hide_all(rec);
                    }
                    Some("hide complete on automap")
                }
            }
            "map_teleportmode" => {
                if self.live.is_none() {
                    return Some(NO_INSTANCE);
                }
                self.debug_teleport = !self.debug_teleport;
                Some(if self.debug_teleport {
                    "debug teleport mode has been enabled"
                } else {
                    "debug teleport mode has been disabled"
                })
            }
            _ => None,
        }
    }

    /// `liveDungeonAutomapKey()`.
    pub fn live_dungeon_key(&self) -> Option<&str> {
        if self.inside {
            self.live_key.as_deref()
        } else {
            None
        }
    }

    /// `mergePartyAutomap(key, rows)`: a mate's revealed rows for the dungeon I stand in, only rows the live level
    /// holds; how many were new. Never visited this run, never the trail.
    pub fn merge_party(&mut self, key: Option<&str>, rows: Option<&[Value]>) -> usize {
        let (Some(key), Some(rows)) = (key, rows) else { return 0 };
        if !self.inside || Some(key) != self.live_key.as_deref() {
            return 0;
        }
        let model = match &self.live {
            Some((AutomapTarget::Dungeon(k), m)) if k == key => Some(m.clone()),
            _ => None,
        };
        let Some(i) = self.index(key) else { return 0 };
        let rec = &mut self.dungeons[i].1;
        let mut added = 0;
        for k in rows.iter().filter_map(Value::as_str) {
            if rec.revealed.contains(k) || model.as_ref().is_some_and(|m| m.by_key(k).is_none()) {
                continue;
            }
            rec.revealed.insert(k);
            added += 1;
        }
        added
    }
}

/// A JSON value's truthiness.
trait JsTruthy {
    fn truthy(&self) -> bool;
}

impl JsTruthy for Value {
    fn truthy(&self) -> bool {
        dfo_sheet::jsval::JsNum::from_value(self).truthy()
    }
}

fn notes_value(notes: &[(f64, Note)]) -> Value {
    Value::Array(notes.iter().map(|(id, n)| json!([id, { "position": n.position, "note": n.note }])).collect())
}

fn end_value(e: &PortalEnd) -> Value {
    json!({ "pos": e.pos, "yawDeg": e.yaw_deg })
}

fn teleporters_value(t: &[(String, Connection)]) -> Value {
    Value::Array(
        t.iter().map(|(k, c)| json!([k, { "entrance": end_value(&c.entrance), "exit": end_value(&c.exit) }])).collect(),
    )
}

fn drops_value(d: &[(String, [f64; 6])]) -> Value {
    Value::Array(d.iter().map(|(_, v)| json!(v)).collect())
}

fn names_value(names: &[Option<String>]) -> Value {
    json!(names)
}

fn record_value(rec: &AutomapRecord) -> Value {
    let mut o = Map::new();
    o.insert("revealed".into(), rec.revealed.to_value());
    let visited: Vec<Value> =
        rec.visited_this_run.iter().filter(|k| rec.revealed.contains(k)).map(|k| Value::String(k.clone())).collect();
    o.insert("visitedThisRun".into(), Value::Array(visited));
    o.insert("entranceDiscovered".into(), Value::Bool(rec.entrance_discovered));
    o.insert("lastVisited".into(), json!(rec.last_visited));
    if let Some(b) = &rec.block_names {
        o.insert("blockNames".into(), names_value(b));
    }
    if let Some(t) = rec.trail.as_ref().filter(|t| !t.is_empty()) {
        o.insert("trail".into(), t.to_value());
    }
    if rec.trail_all {
        o.insert("trailAll".into(), Value::Bool(true));
    }
    if let Some(d) = rec.drops.as_ref().filter(|d| !d.is_empty()) {
        o.insert("drops".into(), drops_value(d));
    }
    o.insert("notes".into(), notes_value(&rec.notes));
    o.insert("teleporters".into(), teleporters_value(&rec.teleporters));
    if let Some(l) = rec.layouts.as_ref().filter(|l| !l.is_empty()) {
        o.insert("layouts".into(), Value::Array(l.iter().map(|(_, l)| layout_value(l)).collect()));
    }
    Value::Object(o)
}

fn layout_value(l: &KeptLayout) -> Value {
    let mut o = Map::new();
    o.insert("blockNames".into(), names_value(&l.block_names));
    o.insert("revealed".into(), l.revealed.to_value());
    o.insert("entranceDiscovered".into(), Value::Bool(l.entrance_discovered));
    o.insert("notes".into(), notes_value(&l.notes));
    o.insert("teleporters".into(), teleporters_value(&l.teleporters));
    if let Some(t) = l.trail.as_ref().filter(|t| !t.is_empty()) {
        o.insert("trail".into(), t.to_value());
    }
    if l.trail_all {
        o.insert("trailAll".into(), Value::Bool(true));
    }
    if let Some(d) = l.drops.as_ref().filter(|d| !d.is_empty()) {
        o.insert("drops".into(), drops_value(d));
    }
    Value::Object(o)
}

fn num(v: &Value) -> f64 {
    dfo_sheet::jsval::JsNum::from_value(v).num()
}

/// `sortedNoteMap(rows)`: `[id, {position, note}]` pairs, ids read as numbers, the non-finite dropped, ascending.
fn sorted_notes(rows: Option<&Value>) -> Vec<(f64, Note)> {
    let mut out: Vec<(f64, Note)> = Vec::new();
    for row in rows.and_then(Value::as_array).into_iter().flatten() {
        let id = row.get(0).map(num).unwrap_or(f64::NAN);
        if !id.is_finite() {
            continue;
        }
        let n = row.get(1);
        let pos = n.and_then(|n| n.get("position")).filter(|p| !p.is_null());
        let position = match pos {
            Some(p) => [0, 1, 2].map(|i| p.get(i).map(num).unwrap_or(f64::NAN)),
            None => [0.0; 3],
        };
        let note = match n.and_then(|n| n.get("note")) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(v) => dfo_sheet::jsval::value_to_js_string(v),
        };
        // a Map keeps an id once, at its first place, with its last value
        match out.iter_mut().find(|(k, _)| *k == id) {
            Some(e) => e.1 = Note { position, note },
            None => out.push((id, Note { position, note })),
        }
    }
    // stable, as Array.prototype.sort is
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn end_of(v: Option<&Value>) -> Option<PortalEnd> {
    let v = v?;
    let p = v.get("pos")?.as_array()?;
    Some(PortalEnd {
        pos: [0, 1, 2].map(|i| p.get(i).map(num).unwrap_or(f64::NAN)),
        yaw_deg: v.get("yawDeg").map(num).unwrap_or(f64::NAN),
    })
}

/// `new Map(rows)` over saved `[key, connection]` pairs (a pair the record cannot read is skipped).
fn teleporters_of(v: Option<&Value>) -> Vec<(String, Connection)> {
    let mut out: Vec<(String, Connection)> = Vec::new();
    for row in v.and_then(Value::as_array).into_iter().flatten() {
        let Some(k) = row.get(0).and_then(Value::as_str) else { continue };
        let c = row.get(1);
        let (Some(entrance), Some(exit)) =
            (end_of(c.and_then(|c| c.get("entrance"))), end_of(c.and_then(|c| c.get("exit"))))
        else {
            continue;
        };
        let conn = Connection { entrance, exit };
        match out.iter_mut().find(|(key, _)| key == k) {
            Some(e) => e.1 = conn,
            None => out.push((k.to_string(), conn)),
        }
    }
    out
}

fn drops_of(list: &[Value]) -> Vec<(String, [f64; 6])> {
    let mut drops = Vec::new();
    for d in list {
        let Some(a) = d.as_array().filter(|a| a.len() == 6) else { continue };
        let v: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
        if v.len() != 6 {
            continue;
        }
        trail_drop_into(&mut drops, [v[0], v[1], v[2]], [v[3], v[4], v[5]]);
    }
    drops
}

fn names_of(v: Option<&Value>) -> Option<Vec<Option<String>>> {
    v.and_then(Value::as_array).map(|a| a.iter().map(|n| n.as_str().map(str::to_string)).collect())
}

fn restored_record(rec: &Value) -> AutomapRecord {
    let entrance = match rec.get("entranceDiscovered") {
        None | Some(Value::Null) => false,
        Some(v) => v.truthy(),
    };
    let layouts = rec.get("layouts").and_then(Value::as_array).map(|ls| {
        let mut out: Vec<(String, KeptLayout)> = Vec::new();
        for l in ls {
            let Some(names) = names_of(l.get("blockNames")) else { continue };
            let sig = layout_sig(&names);
            let kept = KeptLayout {
                block_names: names,
                revealed: KeySet::from_value(l.get("revealed")),
                entrance_discovered: l.get("entranceDiscovered") == Some(&Value::Bool(true)),
                notes: sorted_notes(l.get("notes")),
                teleporters: teleporters_of(l.get("teleporters")),
                trail: l.get("trail").filter(|t| t.is_array()).map(|t| KeySet::from_value(Some(t))),
                trail_all: l.get("trailAll").is_some_and(|v| v.truthy()),
                drops: l.get("drops").and_then(Value::as_array).map(|d| drops_of(d)),
            };
            match out.iter_mut().find(|(s, _)| *s == sig) {
                Some(e) => e.1 = kept,
                None => out.push((sig, kept)),
            }
        }
        out
    });
    AutomapRecord {
        revealed: KeySet::from_value(rec.get("revealed")),
        visited_this_run: KeySet::from_value(rec.get("visitedThisRun")),
        entrance_discovered: entrance,
        last_visited: match rec.get("lastVisited") {
            None | Some(Value::Null) => 0.0,
            Some(v) => num(v),
        },
        block_names: names_of(rec.get("blockNames")),
        notes: sorted_notes(rec.get("notes")),
        teleporters: teleporters_of(rec.get("teleporters")),
        trail: rec.get("trail").filter(|t| t.is_array()).map(|t| KeySet::from_value(Some(t))),
        trail_all: rec.get("trailAll").is_some_and(|v| v.truthy()),
        drops: rec.get("drops").and_then(Value::as_array).map(|d| drops_of(d)),
        layouts,
        trail_last: None,
        trail_fall: None,
    }
}

/// `layoutSig(names)`: a layout's identity, its blocks' names in order.
pub fn layout_sig(names: &[Option<String>]) -> String {
    names.iter().map(|n| n.as_deref().unwrap_or("")).collect::<Vec<_>>().join("|")
}

fn keep_layout(rec: &mut AutomapRecord) {
    let Some(names) = rec.block_names.clone() else { return };
    let any = !rec.revealed.is_empty()
        || !rec.notes.is_empty()
        || !rec.teleporters.is_empty()
        || rec.trail.as_ref().is_some_and(|t| !t.is_empty())
        || rec.entrance_discovered;
    if !any {
        return;
    }
    let sig = layout_sig(&names);
    let kept = KeptLayout {
        block_names: names,
        revealed: rec.revealed.clone(),
        entrance_discovered: rec.entrance_discovered,
        notes: rec.notes.clone(),
        teleporters: rec.teleporters.clone(),
        trail: rec.trail.clone(),
        trail_all: rec.trail_all,
        drops: rec.drops.clone(),
    };
    let layouts = rec.layouts.get_or_insert_with(Vec::new);
    layouts.retain(|(s, _)| *s != sig);
    layouts.push((sig, kept));
    while layouts.len() > AUTOMAP_LAYOUTS_KEPT {
        layouts.remove(0);
    }
}

/// `bindAutomapLayout(rec, model)`: stamp the layout, or on a disagreement take back the layout's kept discovery or
/// drop it all. True when the record survived.
pub fn bind_record_layout(rec: &mut AutomapRecord, model: &AutomapModel) -> bool {
    if !model.restore_matches_layout(rec.block_names.as_deref()) {
        let sig = layout_sig(&model.block_names);
        let back = rec.layouts.as_mut().and_then(|ls| {
            let i = ls.iter().position(|(s, _)| *s == sig)?;
            Some(ls.remove(i).1)
        });
        keep_layout(rec);
        if let Some(b) = back {
            rec.block_names = Some(b.block_names);
            rec.revealed = b.revealed;
            rec.entrance_discovered = b.entrance_discovered;
            rec.notes = b.notes;
            rec.teleporters = b.teleporters;
            rec.trail = b.trail;
            rec.trail_all = b.trail_all;
            rec.drops = b.drops;
            rec.visited_this_run = KeySet::default();
            return true;
        }
        rec.revealed = KeySet::default();
        rec.visited_this_run = KeySet::default();
        rec.entrance_discovered = false;
        rec.notes.clear();
        rec.teleporters.clear();
        rec.trail = None;
        rec.trail_all = false;
        rec.drops = None;
        rec.block_names = Some(model.block_names.clone());
        return false;
    }
    rec.block_names = Some(model.block_names.clone());
    true
}

/// `setupInteriorEntranceBeacon(rec)`.
pub fn setup_interior_entrance_beacon(rec: &mut AutomapRecord) -> bool {
    rec.entrance_discovered = true;
    true
}

/// `revealAllAutomap(rec, model)`: every row revealed and visited, the entrance found, the whole sheet drawn.
pub fn reveal_all(rec: &mut AutomapRecord, model: &AutomapModel) -> bool {
    for row in &model.rows {
        rec.revealed.insert(&row.key);
        rec.visited_this_run.insert(&row.key);
    }
    rec.entrance_discovered = true;
    rec.trail_all = true;
    true
}

/// `hideAllAutomap(rec)`: nothing revealed, the beacon out, nothing walked; visited this run is left as it was.
pub fn hide_all(rec: &mut AutomapRecord) -> bool {
    rec.revealed = KeySet::default();
    rec.entrance_discovered = false;
    rec.trail = Some(KeySet::default());
    rec.trail_all = false;
    rec.drops = None;
    true
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Unity's Normalize: the zero vector for a zero input.
fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = hypot3(v[0], v[1], v[2]);
    if l > 1e-9 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The reveal scan's world: the collider, the model, and the two bucket tests (an action door's, a moved action
/// model's).
pub struct RevealCtx<'a> {
    pub collider: &'a mut dyn RayCollider,
    pub model: &'a AutomapModel,
    pub is_door_bucket: Option<&'a dyn Fn(&str) -> bool>,
    pub is_moved_bucket: Option<&'a dyn Fn(&str) -> bool>,
    pub rays: usize,
}

/// `scanWithRaycast`: three parallel rays that must resolve one model row, none stopped by a door or a moved model;
/// the row revealed and visited, and the first ray's distance back.
fn scan(
    start: [f64; 3],
    dir: [f64; 3],
    dist: f64,
    offset2: [f64; 3],
    ctx: &mut RevealCtx,
    rec: &mut AutomapRecord,
) -> Option<f64> {
    let offset3 = scale(cross(norm(dir), norm(offset2)), hypot3(offset2[0], offset2[1], offset2[2]));
    let mut key: Option<String> = None;
    let mut first = None;
    for o in [start, add(start, offset2), add(start, offset3)] {
        let hit = ctx.collider.raycast_hit(o, dir, dist);
        ctx.rays += 1;
        let hit = hit.filter(|h| h.dist.is_finite() && h.dist <= dist)?;
        if let Some(k) = hit.key.as_deref() {
            if ctx.is_door_bucket.is_some_and(|f| f(k)) || ctx.is_moved_bucket.is_some_and(|f| f(k)) {
                return None;
            }
        }
        let p = [o[0] + dir[0] * hit.dist, o[1] + dir[1] * hit.dist, o[2] + dir[2] * hit.dist];
        let row = ctx.model.resolve_at(p, AABB_TOLERANCE)?;
        match &key {
            None => key = Some(row.key.clone()),
            Some(k) if *k != row.key => return None,
            _ => {}
        }
        first.get_or_insert(hit.dist);
    }
    let key = key?;
    rec.revealed.insert(&key);
    rec.visited_this_run.insert(&key);
    first
}

fn camera_down_from(fwd: [f64; 3]) -> [f64; 3] {
    let mut right = norm(cross(fwd, [0.0, 1.0, 0.0]));
    if right == [0.0; 3] {
        right = [1.0, 0.0, 0.0];
    }
    let up = norm(cross(right, fwd));
    [-up[0], -up[1], -up[2]]
}

/// `automapRevealTick(rec, {eye, fwd, ...})`: the down scan, the view scan, and the floor march when the view scan
/// held. Answers the tick's ray count.
pub fn reveal_tick(rec: &mut AutomapRecord, eye: [f64; 3], fwd: [f64; 3], ctx: &mut RevealCtx) -> usize {
    ctx.rays = 0;
    let cam_down = camera_down_from(fwd);
    scan(eye, [0.0, -1.0, 0.0], RAYCAST_DISTANCE_DOWN, [-PROTECTION_RAYCAST_OFFSET, 0.0, 0.0], ctx, rec);
    let offset_view = scale(norm(cross(cam_down, fwd)), PROTECTION_RAYCAST_OFFSET);
    if let Some(view) = scan(eye, fwd, RAYCAST_DISTANCE_VIEW, offset_view, ctx, rec) {
        let offset_march = scale(norm(cross(cam_down, [0.0, -1.0, 0.0])), PROTECTION_RAYCAST_OFFSET);
        let mut step = FLOOR_MARCH_STEP;
        while step < view {
            let at = [eye[0] + fwd[0] * step, eye[1] + fwd[1] * step, eye[2] + fwd[2] * step];
            scan(at, [0.0, -1.0, 0.0], RAYCAST_DISTANCE_DOWN, offset_march, ctx, rec);
            step += FLOOR_MARCH_STEP;
        }
    }
    ctx.rays
}

/// `capsuleCentreFromEye(eye, eyeHeight, capsuleHeight)`.
pub fn capsule_centre_from_eye(eye: [f64; 3], eye_height: f64, capsule_height: f64) -> [f64; 3] {
    [eye[0], eye[1] - eye_height + capsule_height / 2.0, eye[2]]
}

/// `automapEntranceTick(rec, entrancePos, playerCentre, collider)`: a clear line of sight from the entrance to the
/// player's capsule within 100 reveals it.
pub fn entrance_tick(
    rec: &mut AutomapRecord,
    entrance: Option<[f64; 3]>,
    centre: [f64; 3],
    collider: &mut dyn RayCollider,
) {
    let Some(e) = entrance else { return };
    if rec.entrance_discovered {
        return;
    }
    let d = [centre[0] - e[0], centre[1] - e[1], centre[2] - e[2]];
    let dist = hypot3(d[0], d[1], d[2]);
    if dist > RAYCAST_DISTANCE_ENTRANCE || dist < 1e-3 {
        return;
    }
    let dir = [d[0] / dist, d[1] / dist, d[2] / dist];
    let hit = collider.raycast(e, dir, dist);
    if !hit.is_finite() || hit >= dist - CAPSULE_RADIUS {
        rec.entrance_discovered = true;
    }
}

/// `slicingPositionY(playerY, eyeHeight, biasY)`.
pub fn slicing_position_y(player_y: f64, eye_height: f64, bias_y: f64) -> f64 {
    player_y + eye_height + bias_y
}

/// `userNoteIdFromName(name)`.
pub fn user_note_id_from_name(name: Option<&str>) -> Option<f64> {
    let rest = name?.strip_prefix(USER_NOTE_MARKER_PREFIX)?;
    let id = string_to_number(rest);
    crate::party_js::is_integer(id).then_some(id)
}

/// `sortedListAddNext(map, value)`: DFU's AddNext loop over the ascending keys, stopping at the first gap.
pub fn sorted_list_add_next(notes: &mut Vec<(f64, Note)>, value: Note) -> f64 {
    let mut keys: Vec<f64> = notes.iter().map(|(k, _)| *k).collect();
    keys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let count = keys.len();
    let mut key = 0.0;
    let mut counter = 0;
    loop {
        if count == 0 {
            break;
        }
        let next = keys[counter];
        counter += 1;
        if key != next {
            break;
        }
        key = next + 1.0;
        if count == 1 || counter == count {
            break;
        }
        if key != keys[counter] {
            break;
        }
    }
    match notes.iter_mut().find(|(k, _)| *k == key) {
        Some(e) => e.1 = value,
        None => notes.push((key, value)),
    }
    notes.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    key
}

/// The picker's hit as the note verbs read it: the marker's name, the point and the normal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoteHit {
    pub name: Option<String>,
    pub point: Option<[f64; 3]>,
    pub normal: Option<[f64; 3]>,
}

/// What a note click did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoteAction {
    None,
    Edit(f64),
    /// A note added; `edit` whether its text box opens.
    Add {
        id: f64,
        edit: bool,
    },
}

/// `tryAddOrEditUserNote(rec, hit, {editOnCreation})`.
pub fn try_add_or_edit_user_note(rec: &mut AutomapRecord, hit: Option<&NoteHit>, edit_on_creation: bool) -> NoteAction {
    let Some(hit) = hit else { return NoteAction::None };
    if let Some(id) = user_note_id_from_name(hit.name.as_deref()) {
        return NoteAction::Edit(id);
    }
    let n = hit.normal.unwrap_or([0.0, 1.0, 0.0]);
    let p = hit.point.unwrap_or([0.0; 3]);
    let at = [0, 1, 2].map(|i| p[i] + n[i] * NOTE_SPAWN_NORMAL_OFFSET);
    for (_, m) in &rec.notes {
        let q = m.position;
        if hypot3(at[0] - q[0], at[1] - q[1], at[2] - q[2]) < NOTE_MIN_DISTANCE {
            return NoteAction::None;
        }
    }
    let id = sorted_list_add_next(&mut rec.notes, Note { position: at, note: String::new() });
    NoteAction::Add { id, edit: edit_on_creation }
}

/// `tryRemoveUserNote(rec, hit)`: true only when the hit was a marker.
pub fn try_remove_user_note(rec: &mut AutomapRecord, hit: Option<&NoteHit>) -> bool {
    let Some(id) = hit.and_then(|h| user_note_id_from_name(h.name.as_deref())) else { return false };
    rec.notes.retain(|(k, _)| *k != id);
    true
}

/// `setUserNote(rec, id, text)`: the text box's 50 (UTF-16 units) applied where the text arrives.
pub fn set_user_note(rec: &mut AutomapRecord, id: f64, text: &str) -> bool {
    let Some((_, m)) = rec.notes.iter_mut().find(|(k, _)| *k == id) else { return false };
    let units: Vec<u16> = text.encode_utf16().take(NOTE_MAX_CHARACTERS).collect();
    m.note = String::from_utf16_lossy(&units);
    true
}

/// `formatF1(v)`: .NET's "F1", half away from zero, the sign kept on a magnitude that rounds to zero.
pub fn format_f1(v: f64) -> String {
    if !v.is_finite() {
        return "NaN".into();
    }
    let mag = round(v.abs() * 10.0) / 10.0;
    let body = if mag >= 1e21 { number_to_string(mag) } else { format!("{mag:.1}") };
    format!("{}{body}", if v < 0.0 { "-" } else { "" })
}

/// Unity's `Vector3.ToString()`.
pub fn vector3_string(v: [f64; 3]) -> String {
    format!("({}, {}, {})", format_f1(v[0]), format_f1(v[1]), format_f1(v[2]))
}

/// Unity's `Quaternion.ToString()`.
pub fn quaternion_string(q: [f64; 4]) -> String {
    format!("({}, {}, {}, {})", format_f1(q[0]), format_f1(q[1]), format_f1(q[2]), format_f1(q[3]))
}

/// `yawQuaternion(yawDeg)`: `Quaternion.Euler(0, yaw, 0)`.
pub fn yaw_quaternion(yaw_deg: f64) -> [f64; 4] {
    let h = yaw_deg * std::f64::consts::PI / 360.0;
    [0.0, sin(h), 0.0, cos(h)]
}

/// `teleporterDictKey(entrance, exit)`: the entrance's position with the exit's rotation, as DFU names it.
pub fn teleporter_dict_key(entrance: &PortalEnd, exit: &PortalEnd) -> String {
    format!("position: {}, rotation: {}", vector3_string(entrance.pos), quaternion_string(yaw_quaternion(exit.yaw_deg)))
}

/// `teleporterConnection(entrance, exit)`: DFU's offsets applied, and its key.
pub fn teleporter_connection(entrance: &PortalEnd, exit: &PortalEnd) -> (String, Connection) {
    let conn = Connection {
        entrance: PortalEnd { pos: add(entrance.pos, TELEPORTER_ENTRANCE_OFFSET), yaw_deg: entrance.yaw_deg },
        exit: PortalEnd { pos: add(exit.pos, TELEPORTER_EXIT_OFFSET), yaw_deg: exit.yaw_deg },
    };
    (teleporter_dict_key(&conn.entrance, &conn.exit), conn)
}

/// `recordTeleporterConnection(rec, entrance, exit)`: the key, and whether it was new.
pub fn record_teleporter_connection(rec: &mut AutomapRecord, entrance: &PortalEnd, exit: &PortalEnd) -> (String, bool) {
    let (key, conn) = teleporter_connection(entrance, exit);
    if rec.teleporters.iter().any(|(k, _)| *k == key) {
        return (key, false);
    }
    rec.teleporters.push((key.clone(), conn));
    (key, true)
}

fn cell_key(x: f64, y: f64, z: f64) -> String {
    format!(
        "{},{},{}",
        number_to_string((x / TRAIL_CELL).floor()),
        number_to_string(round(y * 2.0) / 2.0),
        number_to_string((z / TRAIL_CELL).floor())
    )
}

fn trail_drop_into(drops: &mut Vec<(String, [f64; 6])>, from: [f64; 3], to: [f64; 3]) {
    let key = format!("{}>{}", cell_key(from[0], from[1], from[2]), cell_key(to[0], to[1], to[2]));
    if drops.iter().any(|(k, _)| *k == key) {
        return;
    }
    drops.push((key, [from[0], from[1], from[2], to[0], to[1], to[2]]));
    if drops.len() > TRAIL_DROPS_MAX {
        drops.remove(0);
    }
}

/// A one-way step of the way out: a teleporter's, or a drop's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayStep {
    pub entrance: [f64; 3],
    pub exit: [f64; 3],
}

/// `automapWaySteps(rec)`: the teleporters, then the drops.
pub fn way_steps(rec: &AutomapRecord) -> Vec<WayStep> {
    let mut out: Vec<WayStep> =
        rec.teleporters.iter().map(|(_, t)| WayStep { entrance: t.entrance.pos, exit: t.exit.pos }).collect();
    for (_, d) in rec.drops.iter().flatten() {
        out.push(WayStep { entrance: [d[0], d[1], d[2]], exit: [d[3], d[4], d[5]] });
    }
    out
}

fn trail_mark(trail: &mut KeySet, x: f64, y: f64, z: f64) -> bool {
    trail.insert(&cell_key(x, y, z))
}

/// `automapTrailTick(rec, eye, eyeHeight, fallFrom)`: one sample of the feet; a sample in the air is not stood in, and
/// a landing is filled from the last sample stood in unless it fell more than TRAIL_FALL_M (then it is a drop).
pub fn trail_tick(rec: &mut AutomapRecord, eye: [f64; 3], eye_height: f64, fall_from: Option<f64>) -> bool {
    let trail = rec.trail.get_or_insert_with(KeySet::default);
    let feet = [eye[0], eye[1] - eye_height, eye[2]];
    if let Some(f) = fall_from.filter(|v| v.is_finite()) {
        rec.trail_fall = Some(match rec.trail_fall {
            None => f,
            Some(was) => dfo_sheet::js::max(was, f),
        });
        return false;
    }
    let last = rec.trail_last.replace(feet);
    let fell = rec.trail_fall.take();
    let mut added = false;
    let d = match last {
        Some(l) => hypot(&[feet[0] - l[0], feet[1] - l[1], feet[2] - l[2]]),
        None => 0.0,
    };
    let drop = fell.is_some_and(|f| f - feet[1] > TRAIL_FALL_M);
    if let (true, Some(l)) = (drop, last) {
        trail_drop_into(rec.drops.get_or_insert_with(Vec::new), l, feet);
    }
    let reach = if fell.is_none() {
        TRAIL_FILL_M
    } else if drop {
        0.0
    } else {
        TRAIL_LAND_FILL_M
    };
    if let Some(l) = last.filter(|_| d > TRAIL_CELL && d <= reach) {
        let steps = (d / (TRAIL_CELL / 2.0)).ceil();
        let mut s = 1.0;
        while s < steps {
            let t = s / steps;
            if trail_mark(trail, l[0] + (feet[0] - l[0]) * t, l[1] + (feet[1] - l[1]) * t, l[2] + (feet[2] - l[2]) * t)
            {
                added = true;
            }
            s += 1.0;
        }
    }
    trail_mark(trail, feet[0], feet[1], feet[2]) || added
}

/// `automapTrailPoints(rec)`: the middle of each cell stood in, at the feet's height.
pub fn trail_points(rec: &AutomapRecord) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for k in rec.trail.iter().flat_map(|t| t.iter()) {
        let parts: Vec<f64> = k.split(',').map(string_to_number).collect();
        let (x, y, z) = (
            parts.first().copied().unwrap_or(f64::NAN),
            parts.get(1).copied().unwrap_or(f64::NAN),
            parts.get(2).copied().unwrap_or(f64::NAN),
        );
        if x.is_finite() && y.is_finite() && z.is_finite() {
            out.push([(x + 0.5) * TRAIL_CELL, y, (z + 0.5) * TRAIL_CELL]);
        }
    }
    out
}
