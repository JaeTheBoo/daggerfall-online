//! The dungeon's action graph: src/world/actionSystem.js `ActionSystem` (DFU's DaggerfallAction and
//! DaggerfallActionDoor). Movers (a placed model's Move), acting flats, effects, relays and doors are registered under
//! their chain keys; a click, a blow, a walk or a lever's chain plays them; `update` steps their tweens. What the scene
//! hears (sounds, texts, a teleport, damage, a door's swing, the records a room shares) comes out as `ActEvent`s in
//! the JS order, drained with `take_events`.
//!
//! Already ported elsewhere and used here: the mover's meet with the body (dfo-motor `movers::Mover::stand`), the
//! lock laws (dfo-sysa `mysticism`, dfo-trades `lockpick::host`), a peer record's shape (dfo-wire `gs::up::act_record`),
//! the door's swing as drawn (dfo-hosts `doors`). The free functions of the file (lookAtLockText, actionContact,
//! sharedRecord, validActionRecord) sit in dfo-trades, dfo-rulesi and dfo-realm.
//!
//! Two departures, both on paths where the JS throws: a chain that loops back on itself recurses without end in the
//! JS (`receive` before `_play` changes a state); here the cascade stops at `CASCADE_MAX` deep. And an effect's or a
//! relay's record left mid-tween by a peer throws in the JS `update` (no translation); here it is not stepped.

use std::collections::HashMap;

use dfo_motor::collider::Collider;
use dfo_motor::jsmath::{max, min};
use dfo_motor::motor::PlayerMotor;
use dfo_motor::movers::{multiply, trs, widen, Mat4, Mover};
use serde_json::{json, Map, Value};

/// src/world/rdbLayout.js ACTION_FLAGS (the ones this graph reads).
pub mod flag {
    pub const NONE: u32 = 0x00;
    pub const CAST_SPELL: u32 = 0x09;
    pub const SHOW_TEXT: u32 = 0x0b;
    pub const SHOW_TEXT_WITH_INPUT: u32 = 0x0c;
    pub const TELEPORT: u32 = 0x0e;
    pub const LOCK_DOOR: u32 = 0x10;
    pub const UNLOCK_DOOR: u32 = 0x11;
    pub const OPEN_DOOR: u32 = 0x12;
    pub const CLOSE_DOOR: u32 = 0x14;
    pub const HURT21: u32 = 0x15;
    pub const HURT22: u32 = 0x16;
    pub const HURT25: u32 = 0x19;
    pub const POISON: u32 = 0x1a;
    pub const DRAIN_MAGICKA: u32 = 0x1c;
    pub const SET_GLOBAL_VAR: u32 = 0x1f;
    pub const DOOR_TEXT: u32 = 0x63;
}

/// src/world/rdbLayout.js TRIGGER_FLAGS.
pub mod trigger {
    pub const NONE: u32 = 0x00;
    pub const COLLISION01: u32 = 0x01;
    pub const DIRECT: u32 = 0x02;
    pub const COLLISION03: u32 = 0x03;
    pub const ATTACK: u32 = 0x05;
    pub const DIRECT6: u32 = 0x06;
    pub const MULTI_TRIGGER: u32 = 0x08;
    pub const COLLISION09: u32 = 0x09;
    pub const DOOR: u32 = 0x0a;
}

/// MOVE_ACTION_FLAGS: Translation, the six axes, Rotation.
pub fn is_move_flag(f: u32) -> bool {
    (0x01..=0x08).contains(&f)
}
/// EFFECT_ACTION_FLAGS.
pub fn is_effect_flag(f: u32) -> bool {
    (flag::HURT21..=flag::POISON).contains(&f) || f == flag::DRAIN_MAGICKA || f == flag::CAST_SPELL
}
/// DOOR_VERB_FLAGS.
pub fn is_door_verb(f: u32) -> bool {
    matches!(f, flag::LOCK_DOOR | flag::UNLOCK_DOOR | flag::OPEN_DOOR | flag::CLOSE_DOOR)
}

/// TRIGGER_GATE: the trigger types a TriggerFlag takes (ActionObject, the chain, always passes).
pub fn trigger_gate(t: u32) -> Option<&'static [&'static str]> {
    Some(match t {
        trigger::NONE => &[],
        trigger::COLLISION01 => &["WalkOn"],
        trigger::DIRECT | trigger::DIRECT6 => &["Direct"],
        trigger::COLLISION03 => &["WalkInto"],
        trigger::ATTACK => &["Attack"],
        trigger::MULTI_TRIGGER => &["Direct", "Attack", "WalkInto"],
        trigger::COLLISION09 => &["Direct", "WalkInto"],
        trigger::DOOR => &["Door"],
        _ => return None,
    })
}

/// PLAY_DEPTH_MAX: how far down a chain IsPlaying looks.
pub const PLAY_DEPTH_MAX: usize = 32;
/// How deep a cascade runs before it stops (the JS has no bound: a looped chain overflows its stack).
pub const CASCADE_MAX: usize = 256;
pub const DOOR_OPEN_ANGLE: f64 = -90.0;
pub const DOOR_OPEN_DURATION: f64 = 1.5;
pub const ACTION_LOCK_VALUE: f64 = 16.0;
pub const MAGIC_LOCK_THRESHOLD: f64 = 20.0;
/// src/systems/spellcast.js CASTSPELL_COOLDOWN_TICK.
pub const CASTSPELL_COOLDOWN_TICK: f64 = 45.454546;
pub const TYPE_11_TEXT_INDEX: f64 = 8600.0;
pub const TYPE_12_TEXT_INDEX: f64 = 5400.0;
pub const TYPE_99_TEXT_INDEX: f64 = 7700.0;
pub const CASTLE_DAGGERFALL_MAP_ID: f64 = 1291010263.0;
pub const CASTLE_DAGGERFALL_FOYER_DOOR_LOAD_IDS: [f64; 2] = [29331574.0, 29331622.0];
const EARLY_KEY_PREFIX: &str = "act:decor:";
const EARLY_MAX: usize = 64;

/// TYPE_12_ANSWERS: the riddles' answers by text id.
pub fn type_12_answers(text_id: f64) -> Option<&'static [&'static str]> {
    Some(match text_id as i64 {
        5404 => &["bow", "bow arrow", "crossbow", "bows", "crossbows"],
        5406 => &["one", "1"],
        5423 => &["benefactor", "the benefactor"],
        5424 => &["shut up", "shutup", "shaddup"],
        5464 => &["yes", "oK", "i agree", "y", "agreed", "done", "fine", "okay", "sure", "yep"],
        _ => return None,
    })
}

/// A tween's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum St {
    Start,
    Forward,
    End,
    Reverse,
}

impl St {
    pub fn name(self) -> &'static str {
        match self {
            St::Start => "start",
            St::Forward => "forward",
            St::End => "end",
            St::Reverse => "reverse",
        }
    }
    pub fn parse(s: &str) -> Option<St> {
        Some(match s {
            "start" => St::Start,
            "forward" => St::Forward,
            "end" => St::End,
            "reverse" => St::Reverse,
            _ => return None,
        })
    }
    fn playing(self) -> bool {
        matches!(self, St::Forward | St::Reverse)
    }
}

/// What an object is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Effect,
    Relay,
    Door,
    Action,
    MoveFlat,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Effect => "effect",
            Kind::Relay => "relay",
            Kind::Door => "door",
            Kind::Action => "action",
            Kind::MoveFlat => "moveFlat",
        }
    }
}

/// An RDB action record as the layout hands it (`action`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActRecord {
    pub action_flag: u32,
    pub trigger_flag: u32,
    pub index: f64,
    pub magnitude: f64,
    pub axis_raw: f64,
    pub is_flat: bool,
    /// Twentieths of a second.
    pub duration: f64,
    pub rotation: [f64; 3],
    pub translation: [f64; 3],
    pub next_object: Option<i64>,
}

/// A model's triangles (`cpu`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<f64>,
    pub indices: Vec<usize>,
}

/// A trigger box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// One registered object.
#[derive(Clone, Debug)]
pub struct ActObj {
    pub key: String,
    pub ns: String,
    pub position_key: Option<i64>,
    pub kind: Kind,
    pub mesh: Option<Mesh>,
    pub base: Mat4,
    pub matrix: Mat4,
    pub action_flag: u32,
    pub trigger_flag: u32,
    pub index: f64,
    pub magnitude: f64,
    pub axis_raw: f64,
    pub is_flat: bool,
    pub activation_count: f64,
    pub next_key: Option<i64>,
    pub state: St,
    pub t: f64,
    pub duration: f64,
    pub rotation: [f64; 3],
    pub translation: [f64; 3],
    pub move_state: St,
    pub move_t: f64,
    pub move_duration: f64,
    pub move_rotation: [f64; 3],
    pub move_translation: [f64; 3],
    pub starting_lock_value: f64,
    pub current_lock_value: f64,
    pub load_id: f64,
    pub failed_skill_level: f64,
    pub sealed: bool,
    pub special: bool,
    pub action_enabled: bool,
    pub cooldown: f64,
    pub origin: Option<[f64; 3]>,
    pub offset: [f64; 3],
    pub pos: [f64; 3],
    pub aabb: Option<Aabb>,
    pub base_aabb: Option<Aabb>,
}

impl ActObj {
    fn new(key: String, ns: &str, kind: Kind, a: Option<&ActRecord>) -> Self {
        let d = ActRecord::default();
        let a0 = a.unwrap_or(&d);
        ActObj {
            key,
            ns: ns.to_string(),
            position_key: None,
            kind,
            mesh: None,
            base: dfo_motor::movers::IDENTITY,
            matrix: dfo_motor::movers::IDENTITY,
            action_flag: a0.action_flag,
            trigger_flag: a0.trigger_flag,
            index: a0.index,
            magnitude: a0.magnitude,
            axis_raw: a0.axis_raw,
            is_flat: a0.is_flat,
            activation_count: 0.0,
            next_key: a.map_or(Some(-1), |a| a.next_object),
            state: St::Start,
            t: 0.0,
            duration: a0.duration / 20.0,
            rotation: a0.rotation,
            translation: a0.translation,
            move_state: St::Start,
            move_t: 0.0,
            move_duration: 0.0,
            move_rotation: [0.0; 3],
            move_translation: [0.0; 3],
            starting_lock_value: 0.0,
            current_lock_value: 0.0,
            load_id: 0.0,
            failed_skill_level: 0.0,
            sealed: false,
            special: false,
            action_enabled: false,
            cooldown: 0.0,
            origin: None,
            offset: [0.0; 3],
            pos: [0.0; 3],
            aabb: None,
            base_aabb: None,
        }
    }

    /// `isActionDoorObject`: a door that is not special.
    pub fn is_action_door(&self) -> bool {
        self.kind == Kind::Door && !self.special
    }

    /// The object as src/systems/dungeon/dungeonEcho.js reads it (dfo-realm `dungeon::echo`): kind, state, moveState
    /// (a door's), special.
    pub fn echo_view(&self) -> Value {
        let mut m = Map::new();
        m.insert("key".into(), self.key.clone().into());
        m.insert("kind".into(), self.kind.name().into());
        m.insert("state".into(), self.state.name().into());
        if self.kind == Kind::Door {
            m.insert("moveState".into(), self.move_state.name().into());
            m.insert("special".into(), self.special.into());
        }
        Value::Object(m)
    }
}

/// One save record (collectSaveData's, restoreSaveData's, a peer's).
#[derive(Clone, Debug, PartialEq)]
pub struct SaveRec {
    pub key: String,
    pub state: St,
    pub t: f64,
    pub lock: Option<f64>,
    pub failed_skill_level: Option<f64>,
    pub move_state: Option<St>,
    pub move_t: Option<f64>,
}

impl SaveRec {
    /// The record as JSON (the fields it carries).
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("key".into(), self.key.clone().into());
        m.insert("state".into(), self.state.name().into());
        m.insert("t".into(), json!(self.t));
        let mut put = |k: &str, v: Option<Value>| {
            if let Some(v) = v {
                m.insert(k.into(), v);
            }
        };
        put("lock", self.lock.map(|x| json!(x)));
        put("failedSkillLevel", self.failed_skill_level.map(|x| json!(x)));
        put("moveState", self.move_state.map(|s| s.name().into()));
        put("moveT", self.move_t.map(|x| json!(x)));
        Value::Object(m)
    }

    /// `validActionRecord`: one record off the wire, projected (the picker's latch dropped), or None.
    pub fn valid(r: &Value) -> Option<SaveRec> {
        if !dfo_wire::gs::up::act_record(r) {
            return None;
        }
        let n = |k: &str| r.get(k).filter(|v| !v.is_null()).and_then(Value::as_f64);
        let move_state = r.get("moveState").and_then(Value::as_str).and_then(St::parse);
        Some(SaveRec {
            key: r["key"].as_str()?.to_string(),
            state: St::parse(r["state"].as_str()?)?,
            t: n("t")?,
            lock: n("lock"),
            failed_skill_level: None,
            move_state,
            move_t: move_state.map(|_| n("moveT").unwrap_or(0.0)),
        })
    }

    /// `sharedRecord`: the picker's latch removed.
    pub fn shared(&self) -> SaveRec {
        SaveRec { failed_skill_level: None, ..self.clone() }
    }

    /// `withoutLock`.
    fn without_lock(&self) -> SaveRec {
        SaveRec { lock: None, ..self.clone() }
    }
}

/// A place off the layout's position index (`resolvePosition`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub pos: [f64; 3],
    pub yaw_deg: f64,
}

/// The three ambient reads of the Castle Daggerfall foyer doors' hack.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MagicDoors {
    pub player_teleported_into_dungeon: bool,
    pub is_player_inside_dungeon: bool,
    pub current_map_id: f64,
}

/// An armed Open or Lock (activate's `doorSpell`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSpell {
    pub open: bool,
    pub holder_level: f64,
    pub skeleton_key: bool,
}

/// What the graph tells the scene, in the JS order (each is the JS seam named).
#[derive(Clone, Debug, PartialEq)]
pub enum ActEvent {
    /// damagePlayer(amount), with flashPlayerDamage.
    Damage(f64),
    /// drainMagicka(amount).
    Drain(f64),
    /// castSpell(index, origin).
    CastSpell { index: f64, origin: Option<[f64; 3]> },
    /// setGlobalVar(index, true).
    SetGlobalVar(f64),
    /// onTeleport(dest).
    Teleport(Place),
    /// onTeleportPortal(from, to).
    TeleportPortal(Place, Place),
    /// onLockedDoor(o).
    LockedDoor(String),
    /// onSealedDoor(o).
    SealedDoor(String),
    /// onActionSound(o).
    Sound(String),
    /// onPlayed(o, triggerType).
    Played(String, &'static str),
    /// onShowText(textId).
    ShowText(f64),
    /// onShowTextInput(textId, submit): answer it with `answer_text_input(key, ...)`.
    ShowTextInput { text_id: f64, key: String },
    /// onDoorText(textId).
    DoorText(f64),
    /// onTrespass().
    Trespass,
    /// onDoorState(o, opening).
    DoorState(String, bool),
    /// onDoorBash(o).
    DoorBash(String),
    /// onMakeEnemiesHostile().
    MakeEnemiesHostile,
    /// onLockpickTally().
    LockpickTally,
    /// onLockpickResult(o, success).
    LockpickResult(String, bool),
    /// onLockpickAttempt(o): the tumblers' host takes the lock.
    LockpickAttempt(String),
    /// onRelock(o).
    Relock(String),
    /// onFlatMoved(o): its `pos` and `aabb` as they moved to.
    FlatMoved { key: String, pos: [f64; 3], aabb: Option<Aabb> },
    /// onDoorSpell(o, kind, result): `(opened, closed)`, each None where the result has no such field.
    DoorSpell { key: String, open: bool, opened: Option<bool>, closed: Option<bool> },
    /// onChanged(records): the shared records an entry changed.
    Changed(Vec<SaveRec>),
}

/// The collider's buckets as the graph uses them (src/player/collider.js addMesh, removeBucket, restand).
pub trait Buckets {
    fn add_mesh(&mut self, key: &str, mesh: &Mesh, m: &Mat4);
    fn remove_bucket(&mut self, key: &str);
    fn restand(&mut self, key: &str, mesh: &Mesh, m: Option<&Mat4>);
    /// The motor's collider, where a body walks it (the mover's meet); None for a stand-in.
    fn motor(&mut self) -> Option<&mut Collider> {
        None
    }
}

impl Buckets for Collider {
    fn add_mesh(&mut self, key: &str, mesh: &Mesh, m: &Mat4) {
        Collider::add_mesh(self, key, &mesh.positions, &mesh.indices, &widen(m), None);
    }
    fn remove_bucket(&mut self, key: &str) {
        Collider::remove_bucket(self, key);
    }
    fn restand(&mut self, key: &str, mesh: &Mesh, m: Option<&Mat4>) {
        let m = m.map(widen);
        Collider::restand(self, key, &mesh.positions, &mesh.indices, m.as_ref());
    }
    fn motor(&mut self) -> Option<&mut Collider> {
        Some(self)
    }
}

/// `resolvePosition(ns, positionKey)`: a place off the layout's position index.
pub type ResolvePosition = Box<dyn Fn(&str, Option<i64>) -> Option<Place>>;

/// The scene's reads the graph makes (the constructor's options and seams).
pub struct Seams {
    pub player_level: f64,
    pub lockpick_skill: f64,
    pub rolls: Box<dyn FnMut() -> f64>,
    pub inside_dungeon_castle: bool,
    pub magic_doors: Option<MagicDoors>,
    pub resolve_position: Option<ResolvePosition>,
    /// onLockpickAttempt is set: a host plays the tumblers.
    pub lockpick_host: bool,
    /// onChanged is set: entries diff the shared records.
    pub on_changed: bool,
}

impl Default for Seams {
    fn default() -> Self {
        Seams {
            player_level: 1.0,
            lockpick_skill: 0.0,
            rolls: Box::new(|| 0.5),
            inside_dungeon_castle: false,
            magic_doors: None,
            resolve_position: None,
            lockpick_host: false,
            on_changed: false,
        }
    }
}

/// src/world/actionSystem.js `ActionSystem`.
pub struct ActionGraph {
    pub objects: Vec<ActObj>,
    index: HashMap<String, usize>,
    links: HashMap<String, String>,
    door_count: u64,
    early: Vec<SaveRec>,
    pub seams: Seams,
    events: Vec<ActEvent>,
    depth: usize,
    cascade: usize,
}

fn link_key(ns: &str, pos: i64) -> String {
    format!("{ns}:{pos}")
}

impl ActionGraph {
    pub fn new(seams: Seams) -> Self {
        ActionGraph {
            objects: Vec::new(),
            index: HashMap::new(),
            links: HashMap::new(),
            door_count: 0,
            early: Vec::new(),
            seams,
            events: Vec::new(),
            depth: 0,
            cascade: 0,
        }
    }

    /// The events since the last take.
    pub fn take_events(&mut self) -> Vec<ActEvent> {
        std::mem::take(&mut self.events)
    }

    /// The object under `key`.
    pub fn get(&self, key: &str) -> Option<&ActObj> {
        self.index.get(key).map(|&i| &self.objects[i])
    }

    /// The object under `key`, for the host's own marks (`sealed`).
    pub fn get_mut(&mut self, key: &str) -> Option<&mut ActObj> {
        self.index.get(key).map(|&i| &mut self.objects[i])
    }

    fn at(&self, key: &str) -> Option<usize> {
        self.index.get(key).copied()
    }

    fn emit(&mut self, e: ActEvent) {
        self.events.push(e);
    }

    /// `_changed`: an entry under the change seam - the outermost diffs the shared records.
    fn changed<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        if !self.seams.on_changed || self.depth > 0 {
            self.depth += 1;
            let r = f(self);
            self.depth -= 1;
            return r;
        }
        // compared as JSON text compares them (a NaN is null)
        let before: HashMap<String, Value> =
            self.collect_save_data().into_iter().map(|r| (r.key.clone(), r.shared().to_json())).collect();
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        let changed: Vec<SaveRec> = self
            .collect_save_data()
            .into_iter()
            .map(|r| r.shared())
            .filter(|r| before.get(&r.key) != Some(&r.to_json()))
            .collect();
        if !changed.is_empty() {
            self.emit(ActEvent::Changed(changed));
        }
        r
    }

    /// `applyRemote(records)`: another player's records landed as this scene hears its own. Answers how many landed.
    pub fn apply_remote(&mut self, c: &mut dyn Buckets, records: &Value) -> usize {
        let Some(list) = records.as_array() else {
            return 0;
        };
        let mut n = 0;
        for raw in list {
            let rec = SaveRec::valid(raw);
            let Some(i) = rec.as_ref().and_then(|r| self.at(&r.key)) else {
                if let Some(r) = rec {
                    self.keep_early(r.without_lock());
                }
                continue;
            };
            let rec = rec.unwrap_or_else(|| unreachable!());
            let o = &self.objects[i];
            let opening = o.kind == Kind::Door && o.state != St::Forward && rec.state == St::Forward;
            let played =
                rec.state != o.state || (o.kind == Kind::Door && rec.move_state.is_some_and(|m| m != o.move_state));
            let (key, index) = (o.key.clone(), o.index);
            self.restore_save_data(c, std::slice::from_ref(&rec), true, None);
            if opening {
                self.emit(ActEvent::DoorState(key.clone(), true));
            }
            if played && index > 0.0 {
                self.emit(ActEvent::Sound(key));
            }
            n += 1;
        }
        n
    }

    fn register(&mut self, ns: &str, position_key: Option<i64>, o: ActObj) -> usize {
        let key = o.key.clone();
        let i = match self.at(&key) {
            Some(i) => {
                self.objects[i] = o;
                i
            }
            None => {
                self.objects.push(o);
                self.index.insert(key.clone(), self.objects.len() - 1);
                self.objects.len() - 1
            }
        };
        if let Some(p) = position_key.filter(|&p| p >= 0) {
            self.links.insert(link_key(ns, p), key);
        }
        i
    }

    fn next(&self, i: usize) -> Option<usize> {
        let o = &self.objects[i];
        let k = o.next_key.filter(|&k| k >= 0)?;
        self.object_at(&o.ns, k)
    }

    /// `objectAt(ns, positionKey)`: the chain's own key.
    pub fn object_at(&self, ns: &str, position_key: i64) -> Option<usize> {
        self.links.get(&link_key(ns, position_key)).and_then(|k| self.at(k))
    }

    /// `nextOf(o)`: the object's chain link.
    pub fn next_of(&self, key: &str) -> Option<&ActObj> {
        self.at(key).and_then(|i| self.next(i)).map(|j| &self.objects[j])
    }

    /// `chainTargets()`: every key some other object's chain reaches, in the order first reached.
    pub fn chain_targets(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for i in 0..self.objects.len() {
            if let Some(n) = self.next(i).filter(|&n| n != i) {
                let k = &self.objects[n].key;
                if !out.contains(k) {
                    out.push(k.clone());
                }
            }
        }
        out
    }

    /// `addEffect(ns, positionKey, action, origin)`.
    pub fn add_effect(&mut self, ns: &str, position_key: i64, a: &ActRecord, origin: Option<[f64; 3]>) -> String {
        let key = format!("act:{ns}:{position_key}");
        let mut o = ActObj::new(key.clone(), ns, Kind::Effect, Some(a));
        o.origin = origin;
        self.register(ns, Some(position_key), o);
        key
    }

    /// `addRelay(ns, positionKey, action, aabb, origin)`.
    pub fn add_relay(
        &mut self,
        ns: &str,
        position_key: i64,
        a: &ActRecord,
        aabb: Option<Aabb>,
        origin: Option<[f64; 3]>,
    ) -> String {
        let key = format!("act:{ns}:{position_key}");
        let mut o = ActObj::new(key.clone(), ns, Kind::Relay, Some(a));
        o.position_key = Some(position_key);
        o.aabb = aabb;
        o.origin = origin;
        self.register(ns, Some(position_key), o);
        key
    }

    /// `addDoor(cpu, baseMatrix, { ns, positionKey, action, startingLockValue, loadID })`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_door(
        &mut self,
        c: &mut dyn Buckets,
        mesh: Mesh,
        base: Mat4,
        ns: &str,
        position_key: Option<i64>,
        a: Option<&ActRecord>,
        starting_lock_value: f64,
        load_id: f64,
    ) -> String {
        let key = match position_key {
            Some(p) => format!("act:{ns}:{p}"),
            None => {
                self.door_count += 1;
                format!("door:{}", self.door_count - 1)
            }
        };
        let mut o = ActObj::new(key.clone(), ns, Kind::Door, a);
        o.duration = DOOR_OPEN_DURATION;
        o.rotation = [0.0, DOOR_OPEN_ANGLE, 0.0];
        o.translation = [0.0; 3];
        o.move_duration = a.map_or(0.0, |a| a.duration / 20.0);
        o.move_rotation = a.map_or([0.0; 3], |a| a.rotation);
        o.move_translation = a.map_or([0.0; 3], |a| a.translation);
        o.is_flat = false;
        o.starting_lock_value = starting_lock_value;
        o.current_lock_value = starting_lock_value;
        o.load_id = load_id;
        o.base = base;
        o.matrix = base;
        c.add_mesh(&key, &mesh, &base);
        o.mesh = Some(mesh);
        self.register(ns, None, o);
        if let Some(p) = position_key {
            self.links.insert(link_key(ns, p), key.clone());
        }
        if let Some(pos) = self.early.iter().position(|r| r.key == key) {
            let early = self.early.remove(pos);
            self.restore_save_data(c, &[early], false, None);
        }
        key
    }

    /// `_keepEarly(rec)`.
    fn keep_early(&mut self, rec: SaveRec) {
        if !rec.key.starts_with(EARLY_KEY_PREFIX) {
            return;
        }
        if let Some(i) = self.early.iter().position(|r| r.key == rec.key) {
            self.early[i] = rec;
            return;
        }
        if self.early.len() >= EARLY_MAX {
            self.early.remove(0);
        }
        self.early.push(rec);
    }

    /// `removeDoor(key)`.
    pub fn remove_door(&mut self, c: &mut dyn Buckets, key: &str) -> bool {
        let Some(i) = self.at(key).filter(|&i| self.objects[i].kind == Kind::Door) else {
            return false;
        };
        self.objects.remove(i);
        self.index = self.objects.iter().enumerate().map(|(j, o)| (o.key.clone(), j)).collect();
        self.early.retain(|r| r.key != key);
        self.links.retain(|_, v| v != key);
        c.remove_bucket(key);
        true
    }

    /// `addSpecialDoor(ns, positionKey, cpu, baseMatrix, action)`.
    pub fn add_special_door(
        &mut self,
        c: &mut dyn Buckets,
        ns: &str,
        position_key: i64,
        mesh: Mesh,
        base: Mat4,
        a: &ActRecord,
    ) -> String {
        let key = self.add_door(c, mesh, base, ns, Some(position_key), Some(a), 0.0, 0.0);
        if let Some(o) = self.get_mut(&key) {
            o.special = true;
        }
        key
    }

    /// `addAction(ns, positionKey, cpu, baseMatrix, action)`: a mover.
    pub fn add_action(
        &mut self,
        c: &mut dyn Buckets,
        ns: &str,
        position_key: i64,
        mesh: Mesh,
        base: Mat4,
        a: &ActRecord,
    ) -> String {
        let key = format!("act:{ns}:{position_key}");
        let mut o = ActObj::new(key.clone(), ns, Kind::Action, Some(a));
        o.base = base;
        o.matrix = base;
        c.add_mesh(&key, &mesh, &base);
        o.mesh = Some(mesh);
        self.register(ns, Some(position_key), o);
        key
    }

    /// `addMoveFlat(ns, positionKey, action, origin, aabb)`: a Move-flag acting flat.
    pub fn add_move_flat(
        &mut self,
        ns: &str,
        position_key: i64,
        a: &ActRecord,
        origin: [f64; 3],
        aabb: Option<Aabb>,
    ) -> String {
        let key = format!("act:{ns}:{position_key}");
        let mut o = ActObj::new(key.clone(), ns, Kind::MoveFlat, Some(a));
        o.position_key = Some(position_key);
        o.is_flat = true;
        o.origin = Some(origin);
        o.pos = origin;
        o.aabb = aabb;
        o.base_aabb = aabb;
        self.register(ns, Some(position_key), o);
        key
    }

    /// `_applyFlat(o)`: the live offset off the origin, and the trigger box with it.
    fn apply_flat(&mut self, i: usize) {
        let o = &mut self.objects[i];
        let p = o.t;
        for k in 0..3 {
            o.offset[k] = o.translation[k] * p;
            o.pos[k] = o.origin.unwrap_or([0.0; 3])[k] + o.offset[k];
            if let (Some(b), Some(base)) = (o.aabb.as_mut(), o.base_aabb) {
                b.min[k] = base.min[k] + o.offset[k];
                b.max[k] = base.max[k] + o.offset[k];
            }
        }
        let e = ActEvent::FlatMoved { key: o.key.clone(), pos: o.pos, aabb: o.aabb };
        self.emit(e);
    }

    /// `_isPlaying(o)`: this record's own tween (a door's Move, not its swing), or anything down its chain.
    pub fn is_playing(&self, key: &str) -> bool {
        self.at(key).is_some_and(|i| self.playing(i, 0))
    }

    fn playing(&self, i: usize, depth: usize) -> bool {
        let o = &self.objects[i];
        let s = if o.kind == Kind::Door { o.move_state } else { o.state };
        if s.playing() {
            return true;
        }
        if depth > PLAY_DEPTH_MAX {
            return false;
        }
        self.next(i).is_some_and(|n| self.playing(n, depth + 1))
    }

    /// `receive(o, triggerType)`: the IsPlaying gate, the foyer doors' hack, the trigger gate, then Play.
    pub fn receive(&mut self, c: &mut dyn Buckets, key: &str, trigger_type: &'static str) {
        self.changed(|s| s.receive_in(c, key, trigger_type));
    }

    fn receive_in(&mut self, c: &mut dyn Buckets, key: &str, trigger_type: &'static str) {
        let Some(i) = self.at(key) else { return };
        if self.playing(i, 0) {
            return;
        }
        self.magic_doors_hack(c, i);
        let Some(i) = self.at(key) else { return };
        if trigger_type != "ActionObject" {
            let ok = trigger_gate(self.objects[i].trigger_flag).is_some_and(|g| g.contains(&trigger_type));
            if !ok {
                return;
            }
        }
        self.objects[i].activation_count += 1.0;
        self.emit(ActEvent::Played(key.to_string(), trigger_type));
        self.play(c, i, false);
    }

    /// `_castleDaggerfallMagicDoorsSpecialOpenHack(o)`.
    fn magic_doors_hack(&mut self, c: &mut dyn Buckets, i: usize) {
        let Some(ctx) = self.seams.magic_doors else { return };
        if !ctx.player_teleported_into_dungeon || !ctx.is_player_inside_dungeon {
            return;
        }
        if ctx.current_map_id != CASTLE_DAGGERFALL_MAP_ID {
            return;
        }
        let o = &self.objects[i];
        if !CASTLE_DAGGERFALL_FOYER_DOOR_LOAD_IDS.contains(&o.load_id) || !o.is_action_door() {
            return;
        }
        if !(o.current_lock_value > 0.0 && o.state == St::Start) {
            return;
        }
        let key = o.key.clone();
        self.objects[i].current_lock_value = 0.0;
        self.toggle_door(c, &key, false);
    }

    /// `_play(o, selfToggle)`.
    fn play(&mut self, c: &mut dyn Buckets, i: usize, self_toggle: bool) {
        let key = self.objects[i].key.clone();
        if self.objects[i].action_flag != flag::SHOW_TEXT_WITH_INPUT && self.cascade < CASCADE_MAX {
            if let Some(n) = self.next(i) {
                let nk = self.objects[n].key.clone();
                self.cascade += 1;
                self.receive(c, &nk, "ActionObject");
                self.cascade -= 1;
            }
        }
        // the cascade may have taken a door out: the object is found again by its key
        let Some(i) = self.at(&key) else { return };
        if self.objects[i].index > 0.0 {
            self.emit(ActEvent::Sound(key.clone()));
        }
        match self.objects[i].kind {
            Kind::Effect => return self.run_effect(i),
            Kind::Relay => return self.run_relay(c, i),
            Kind::Door => return self.dispatch_door(c, i, self_toggle),
            _ => {}
        }
        let o = &mut self.objects[i];
        if o.duration <= 0.0 {
            o.state = if matches!(o.state, St::Start | St::Reverse) { St::End } else { St::Start };
            o.t = if o.state == St::End { 1.0 } else { 0.0 };
            if o.kind == Kind::MoveFlat {
                return self.apply_flat(i);
            }
            self.apply_matrix(i);
            if self.objects[i].kind == Kind::Action {
                self.stand_bucket(c, i, true);
            }
            return;
        }
        if o.state == St::Start {
            o.state = St::Forward;
        } else if o.state == St::End {
            o.state = St::Reverse;
        }
    }

    /// `standBucket(collider, o, m)`: the bucket at the live matrix, or taken away.
    fn stand_bucket(&self, c: &mut dyn Buckets, i: usize, solid: bool) {
        let o = &self.objects[i];
        let mesh = o.mesh.clone().unwrap_or_default();
        c.restand(&o.key, &mesh, solid.then_some(&o.matrix));
    }

    /// `_runEffect(o)`. CLIENT-DECIDES: src/world/actionSystem.js:662 - the trap's damage roll (Hurt21) and the
    /// spell's cooldown are the client's.
    fn run_effect(&mut self, i: usize) {
        let lvl = max(1.0, self.seams.player_level);
        let f = self.objects[i].action_flag;
        if f == flag::HURT21 {
            let o = &self.objects[i];
            if o.activation_count % 20.0 != 0.0 {
                return;
            }
            let (a, b) = (max(1.0, o.magnitude), max(1.0, o.index));
            let span = max(0.0, b - a);
            let dmg = (a + ((self.seams.rolls)() * span).floor()) * lvl;
            self.emit(ActEvent::Damage(dmg));
        } else if (flag::HURT22..=flag::HURT25).contains(&f) {
            let o = &self.objects[i];
            let dmg = (if o.is_flat { o.magnitude } else { o.axis_raw }) * lvl;
            self.emit(ActEvent::Damage(dmg));
        } else if f == flag::CAST_SPELL {
            let o = &mut self.objects[i];
            o.cooldown -= CASTSPELL_COOLDOWN_TICK;
            if o.cooldown <= 0.0 {
                let (index, origin) = (o.index, o.origin);
                o.cooldown = 1000.0;
                self.emit(ActEvent::CastSpell { index, origin });
            }
        } else if f == flag::DRAIN_MAGICKA {
            let o = &self.objects[i];
            let drain = max(1.0, if o.is_flat { o.magnitude } else { o.axis_raw });
            self.emit(ActEvent::Drain(drain));
        }
    }

    /// `_runRelay(o)`: Teleport, the text actions, SetGlobalVar, DoorText; every other flag is its cascade alone.
    fn run_relay(&mut self, c: &mut dyn Buckets, i: usize) {
        let _ = c;
        let o = &self.objects[i];
        let (f, ns, key) = (o.action_flag, o.ns.clone(), o.key.clone());
        if f == flag::TELEPORT {
            let resolve = |k: Option<i64>| self.seams.resolve_position.as_ref().and_then(|r| r(&ns, k));
            let Some(dest) = resolve(o.next_key) else { return };
            let from = resolve(o.position_key).or(o.origin.map(|pos| Place { pos, yaw_deg: 0.0 }));
            if let Some(from) = from {
                self.emit(ActEvent::TeleportPortal(from, dest));
            }
            self.emit(ActEvent::Teleport(dest));
        } else if f == flag::SHOW_TEXT {
            let id = TYPE_11_TEXT_INDEX + o.index;
            self.emit(ActEvent::ShowText(id));
        } else if f == flag::SHOW_TEXT_WITH_INPUT {
            let text_id = TYPE_12_TEXT_INDEX + o.index;
            self.emit(ActEvent::ShowTextInput { text_id, key });
        } else if f == flag::SET_GLOBAL_VAR {
            let ix = o.axis_raw;
            self.emit(ActEvent::SetGlobalVar(ix));
        } else if f == flag::DOOR_TEXT {
            self.run_door_text(i);
        }
    }

    /// The answer to a riddle a ShowTextInput asked (its `submit`): a match fires the asker's chain.
    pub fn answer_text_input(&mut self, c: &mut dyn Buckets, key: &str, input: &str) {
        let Some(i) = self.at(key) else { return };
        let Some(answers) = type_12_answers(TYPE_12_TEXT_INDEX + self.objects[i].index) else { return };
        let given = input.to_lowercase();
        if answers.iter().any(|a| a.to_lowercase() == given) {
            if let Some(n) = self.next(i) {
                let nk = self.objects[n].key.clone();
                self.receive(c, &nk, "ActionObject");
            }
        }
    }

    /// `_runDoorText(o)`.
    fn run_door_text(&mut self, i: usize) {
        let o = &mut self.objects[i];
        let raw = TYPE_99_TEXT_INDEX + o.index;
        let text_id = if (7701.0..=7704.0).contains(&raw) && raw.fract() == 0.0 { 7705.0 } else { raw };
        if [7700.0, 7706.0, 7711.0, 7712.0, 7715.0, 7717.0, 7719.0].contains(&raw) {
            o.action_enabled = true;
        }
        if o.activation_count == 1.0 && text_id != TYPE_99_TEXT_INDEX && !o.action_enabled {
            self.emit(ActEvent::DoorText(text_id));
        } else if o.axis_raw > 5.0 {
            self.emit(ActEvent::Trespass);
        }
    }

    /// `_dispatchDoor(o, selfToggle)`: Play's delegate table on a door.
    fn dispatch_door(&mut self, c: &mut dyn Buckets, i: usize, self_toggle: bool) {
        let f = self.objects[i].action_flag;
        if is_move_flag(f) {
            return self.door_move(c, i);
        }
        if is_door_verb(f) {
            if !self_toggle {
                self.door_verb(c, i);
            }
            return;
        }
        if is_effect_flag(f) {
            return self.run_effect(i);
        }
        self.run_relay(c, i);
    }

    /// `_doorMove(o)`: the record's own Move on a door.
    fn door_move(&mut self, c: &mut dyn Buckets, i: usize) {
        let o = &mut self.objects[i];
        if o.move_duration <= 0.0 {
            match o.move_state {
                St::Start => {
                    o.move_state = St::End;
                    o.move_t = 1.0;
                }
                St::End => {
                    o.move_state = St::Start;
                    o.move_t = 0.0;
                }
                _ => return,
            }
            self.apply_matrix(i);
            self.settle_door_bucket(c, i);
            return;
        }
        if o.move_state == St::Start {
            o.move_state = St::Forward;
        } else if o.move_state == St::End {
            o.move_state = St::Reverse;
        }
    }

    /// `toggleDoor(o, byPlayer)`: no-op while moving; otherwise Open or Close.
    pub fn toggle_door(&mut self, c: &mut dyn Buckets, key: &str, by_player: bool) -> bool {
        self.changed(|s| {
            let Some(i) = s.at(key) else { return false };
            match s.objects[i].state {
                St::Forward | St::Reverse => false,
                St::End => s.close_door(c, i, by_player),
                St::Start => s.open_door(c, i, by_player),
            }
        })
    }

    /// `_openDoor(o, false, byPlayer)`.
    fn open_door(&mut self, c: &mut dyn Buckets, i: usize, by_player: bool) -> bool {
        let key = self.objects[i].key.clone();
        let o = &self.objects[i];
        if o.sealed {
            if by_player {
                self.emit(ActEvent::SealedDoor(key));
            }
            return false;
        }
        if o.action_flag == flag::DOOR_TEXT
            && o.index > 0.0
            && matches!(o.trigger_flag, trigger::DOOR | trigger::DIRECT | trigger::MULTI_TRIGGER)
            && o.activation_count == 0.0
            && by_player
        {
            self.exec_own_action(c, i);
            let Some(i) = self.at(&key) else { return false };
            if !self.objects[i].action_enabled {
                return false;
            }
        }
        let Some(i) = self.at(&key) else { return false };
        if self.objects[i].current_lock_value > 0.0 {
            if by_player {
                self.emit(ActEvent::LockedDoor(key));
            }
            return false;
        }
        if by_player {
            self.exec_own_action(c, i);
        }
        let Some(i) = self.at(&key) else { return false };
        c.remove_bucket(&key);
        self.emit(ActEvent::DoorState(key, true));
        let o = &mut self.objects[i];
        o.state = St::Forward;
        o.current_lock_value = 0.0;
        true
    }

    /// `_closeDoor(o, byPlayer)`.
    fn close_door(&mut self, c: &mut dyn Buckets, i: usize, by_player: bool) -> bool {
        if self.objects[i].state == St::Start {
            return false;
        }
        self.objects[i].state = St::Reverse;
        if by_player {
            self.exec_own_action(c, i);
        }
        true
    }

    /// `_doorVerb(o)`: LockDoor, UnlockDoor, OpenDoor, CloseDoor on the door the record sits on.
    fn door_verb(&mut self, c: &mut dyn Buckets, i: usize) {
        let key = self.objects[i].key.clone();
        match self.objects[i].action_flag {
            flag::OPEN_DOOR => {
                if self.objects[i].state == St::End {
                    return;
                }
                self.objects[i].current_lock_value = 0.0;
                self.toggle_door(c, &key, false);
            }
            flag::CLOSE_DOOR => {
                if self.objects[i].state != St::End {
                    return;
                }
                self.toggle_door(c, &key, false);
                let Some(i) = self.at(&key) else { return };
                let o = &mut self.objects[i];
                o.current_lock_value = o.starting_lock_value;
                if o.current_lock_value > 0.0 {
                    self.emit(ActEvent::Relock(key));
                }
            }
            flag::LOCK_DOOR => {
                if self.objects[i].current_lock_value <= 0.0 {
                    self.objects[i].current_lock_value = ACTION_LOCK_VALUE;
                    self.emit(ActEvent::Relock(key));
                }
            }
            flag::UNLOCK_DOOR => self.objects[i].current_lock_value = 0.0,
            _ => {}
        }
    }

    /// `_execOwnAction(o)`: a door's own record on its toggle (the Door trigger type).
    fn exec_own_action(&mut self, c: &mut dyn Buckets, i: usize) {
        let o = &self.objects[i];
        if o.action_flag == flag::NONE && o.next_key == Some(-1) {
            return;
        }
        if self.playing(i, 0) {
            return;
        }
        if !trigger_gate(o.trigger_flag).is_some_and(|g| g.contains(&"Door")) {
            return;
        }
        self.objects[i].activation_count += 1.0;
        self.play(c, i, true);
    }

    /// `attemptBash(o, roll01, { byPlayer })`; `roll01` None takes the next of the rolls (the JS default).
    /// CLIENT-DECIDES: src/world/actionSystem.js:1321 - the d100 under 20 - lock that bursts a door.
    pub fn attempt_bash(&mut self, c: &mut dyn Buckets, key: &str, roll01: Option<f64>, by_player: bool) -> bool {
        let roll01 = roll01.unwrap_or_else(|| (self.seams.rolls)());
        self.changed(|s| {
            let Some(i) = s.at(key) else { return false };
            let o = &s.objects[i];
            if o.kind != Kind::Door || o.special {
                return false;
            }
            s.emit(ActEvent::DoorBash(key.to_string()));
            if by_player && s.seams.inside_dungeon_castle {
                s.emit(ActEvent::MakeEnemiesHostile);
            }
            let o = &s.objects[i];
            if o.state == St::End {
                s.toggle_door(c, key, true);
                return true;
            }
            if o.sealed || o.current_lock_value >= MAGIC_LOCK_THRESHOLD {
                return false;
            }
            let chance = 20.0 - o.current_lock_value;
            if (roll01 * 100.0).floor() < chance {
                s.objects[i].current_lock_value = 0.0;
                s.toggle_door(c, key, true);
                return true;
            }
            false
        })
    }

    /// `activate(key, { steal, doorSpell })`: the player's click - the door's toggle (or pick, or an armed spell),
    /// then the Direct Receive.
    pub fn activate(&mut self, c: &mut dyn Buckets, key: &str, steal: bool, door_spell: Option<DoorSpell>) -> bool {
        self.changed(|s| {
            let Some(i) = s.at(key) else { return false };
            let o = &s.objects[i];
            if o.kind == Kind::Door && o.sealed {
                s.emit(ActEvent::SealedDoor(key.to_string()));
                return true;
            }
            if let Some(sp) = door_spell.filter(|_| o.is_action_door()) {
                let mut door = dfo_sysa::mysticism::Door {
                    current_lock_value: o.current_lock_value,
                    state: o.state.name().to_string(),
                };
                let (opened, closed) = if sp.open {
                    let r = dfo_sysa::mysticism::trigger_open(&mut door, sp.holder_level, sp.skeleton_key);
                    (Some(r.opened), None)
                } else {
                    let (_locked, closed, _alert) = dfo_sysa::mysticism::trigger_lock(&mut door, sp.holder_level);
                    (None, Some(closed))
                };
                s.objects[i].current_lock_value = door.current_lock_value;
                if opened == Some(true) {
                    s.toggle_door(c, key, true);
                }
                if closed == Some(true) {
                    s.toggle_door(c, key, true);
                }
                s.emit(ActEvent::DoorSpell { key: key.to_string(), open: sp.open, opened, closed });
                s.receive(c, key, "Direct");
                return true;
            }
            if o.is_action_door() {
                if steal && o.current_lock_value > 0.0 && o.state != St::End {
                    s.attempt_lockpicking(c, key);
                } else {
                    s.toggle_door(c, key, true);
                }
            }
            s.receive(c, key, "Direct");
            true
        })
    }

    /// `attemptLockpicking(o)`. CLIENT-DECIDES: src/world/actionSystem.js:1404 - the pick's d100 against
    /// interiorLockpickingChance, where no tumblers' host takes it.
    pub fn attempt_lockpicking(&mut self, c: &mut dyn Buckets, key: &str) -> bool {
        self.changed(|s| {
            let Some(i) = s.at(key) else { return false };
            let o = &s.objects[i];
            if o.state.playing() {
                return false;
            }
            if s.seams.lockpick_host && o.current_lock_value < MAGIC_LOCK_THRESHOLD {
                s.emit(ActEvent::LockpickAttempt(key.to_string()));
                return false;
            }
            let skill = s.seams.lockpick_skill;
            if o.failed_skill_level == skill {
                return false;
            }
            if o.current_lock_value >= MAGIC_LOCK_THRESHOLD {
                s.emit(ActEvent::LockpickResult(key.to_string(), false));
                return false;
            }
            let lock = o.current_lock_value;
            s.emit(ActEvent::LockpickTally);
            let chance = dfo_trades::lockpick::host::interior_lockpicking_chance(s.seams.player_level, lock, skill);
            let roll = (s.seams.rolls)();
            if !dfo_combat::damage::dice100(chance, roll) {
                s.emit(ActEvent::LockpickResult(key.to_string(), false));
                s.objects[i].failed_skill_level = skill;
                return false;
            }
            s.emit(ActEvent::LockpickResult(key.to_string(), true));
            s.objects[i].current_lock_value = 0.0;
            s.toggle_door(c, key, true);
            true
        })
    }

    /// `lockpicked(o)`: the lock a host's tumblers opened.
    pub fn lockpicked(&mut self, c: &mut dyn Buckets, key: &str) -> bool {
        self.changed(|s| {
            let Some(i) = s.at(key) else { return false };
            let o = &s.objects[i];
            if o.state.playing() || o.current_lock_value <= 0.0 {
                return false;
            }
            s.objects[i].current_lock_value = 0.0;
            s.toggle_door(c, key, true);
            true
        })
    }

    /// `collectSaveData()`: one record per object (a door's with its lock, latch and Move), then the early ones.
    pub fn collect_save_data(&self) -> Vec<SaveRec> {
        let mut out: Vec<SaveRec> = self
            .objects
            .iter()
            .map(|o| {
                let door = o.kind == Kind::Door;
                SaveRec {
                    key: o.key.clone(),
                    state: o.state,
                    t: o.t,
                    lock: door.then_some(o.current_lock_value),
                    failed_skill_level: door.then_some(o.failed_skill_level),
                    move_state: door.then_some(o.move_state),
                    move_t: door.then_some(o.move_t),
                }
            })
            .collect();
        out.extend(self.early.iter().cloned());
        out
    }

    /// `restoreSaveData(list, { remote, level })`.
    pub fn restore_save_data(&mut self, c: &mut dyn Buckets, list: &[SaveRec], remote: bool, level: Option<f64>) {
        for sa in list {
            let Some(i) = self.at(&sa.key) else {
                self.keep_early(if remote { sa.without_lock() } else { sa.clone() });
                continue;
            };
            let o = &mut self.objects[i];
            if o.sealed {
                continue;
            }
            o.state = sa.state;
            o.t = sa.t;
            if o.kind == Kind::Door {
                if let Some(lock) = sa.lock.filter(|&l| lock_lands(o, l, remote, level)) {
                    o.current_lock_value = lock;
                }
                if let Some(f) = sa.failed_skill_level {
                    o.failed_skill_level = f;
                }
                if let Some(ms) = sa.move_state {
                    o.move_state = ms;
                    o.move_t = sa.move_t.unwrap_or(0.0);
                }
            }
            self.sync_restored(c, i);
        }
    }

    /// `syncRestored(o)`: the restored pose and its bucket.
    fn sync_restored(&mut self, c: &mut dyn Buckets, i: usize) {
        let o = &mut self.objects[i];
        if o.kind == Kind::MoveFlat {
            if o.state == St::Start {
                o.t = 0.0;
            } else if o.state == St::End {
                o.t = 1.0;
            }
            return self.apply_flat(i);
        }
        if o.kind != Kind::Door && o.kind != Kind::Action {
            return;
        }
        if o.kind == Kind::Door {
            if o.state == St::Start {
                o.t = 0.0;
            }
            if o.move_state == St::Start {
                o.move_t = 0.0;
            } else if o.move_state == St::End {
                o.move_t = 1.0;
            }
        }
        self.apply_matrix(i);
        let o = &self.objects[i];
        let solid = o.kind != Kind::Door || o.state == St::Start;
        self.stand_bucket(c, i, solid);
    }

    /// `withDoorsShut(fn)`: `f`'s answer with every door solid at its base, then each bucket as its swing has it.
    pub fn with_doors_shut<T>(&mut self, c: &mut dyn Buckets, f: impl FnOnce(&mut dyn Buckets) -> T) -> T {
        let doors: Vec<usize> = (0..self.objects.len()).filter(|&i| self.objects[i].kind == Kind::Door).collect();
        for &i in &doors {
            let o = &self.objects[i];
            c.remove_bucket(&o.key);
            c.add_mesh(&o.key, o.mesh.as_ref().unwrap_or(&Mesh::default()), &o.base);
        }
        let r = f(c);
        for &i in &doors {
            self.settle_door_bucket(c, i);
        }
        r
    }

    /// `_settleDoorBucket(o)`: solid at the live matrix only while the hinge is fully shut.
    fn settle_door_bucket(&self, c: &mut dyn Buckets, i: usize) {
        let o = &self.objects[i];
        c.remove_bucket(&o.key);
        if o.state == St::Start {
            c.add_mesh(&o.key, o.mesh.as_ref().unwrap_or(&Mesh::default()), &o.matrix);
        }
    }

    /// `_applyMatrix(o)`: world translation before the placement, self rotation after; a door's Move rides it.
    fn apply_matrix(&mut self, i: usize) {
        let o = &mut self.objects[i];
        let (p, tr, ro) = (o.t, o.translation, o.rotation);
        let translate = trs(tr[0] * p, tr[1] * p, tr[2] * p, 0.0, 0.0, 0.0);
        let rotate = trs(0.0, 0.0, 0.0, ro[0] * p, ro[1] * p, ro[2] * p);
        let mut m = multiply(&translate, &multiply(&o.base, &rotate));
        if o.kind == Kind::Door && o.move_t != 0.0 && !o.move_t.is_nan() {
            let (q, mt, mr) = (o.move_t, o.move_translation, o.move_rotation);
            let t2 = trs(mt[0] * q, mt[1] * q, mt[2] * q, 0.0, 0.0, 0.0);
            let r2 = trs(0.0, 0.0, 0.0, mr[0] * q, mr[1] * q, mr[2] * q);
            m = multiply(&t2, &multiply(&m, &r2));
        }
        o.matrix = m;
    }

    /// `update(dt, body)`: the frame's tweens; a mover meets the body where `c` is the motor's collider.
    pub fn update(&mut self, c: &mut dyn Buckets, dt: f64, mut body: Option<&mut PlayerMotor>) {
        for i in 0..self.objects.len() {
            let kind = self.objects[i].kind;
            if kind == Kind::Door {
                self.tick_door(c, i, dt);
                continue;
            }
            // an effect or a relay never tweens (a peer's record may say it does; the JS throws there)
            if matches!(kind, Kind::Effect | Kind::Relay) || !self.objects[i].state.playing() {
                continue;
            }
            let o = &mut self.objects[i];
            let dir = if o.state == St::Forward { 1.0 } else { -1.0 };
            let (t0, m0) = (o.t, o.matrix);
            o.t = max(0.0, min(1.0, o.t + if o.duration > 0.0 { (dir * dt) / o.duration } else { dir }));
            if kind == Kind::MoveFlat {
                self.apply_flat(i);
                let o = &mut self.objects[i];
                if if o.state == St::Forward { o.t >= 1.0 } else { o.t <= 0.0 } {
                    o.state = if o.state == St::Forward { St::End } else { St::Start };
                }
                continue;
            }
            self.apply_matrix(i);
            self.stand_mover(c, i, t0, m0, body.as_deref_mut());
            let o = &mut self.objects[i];
            if if o.state == St::Forward { o.t >= 1.0 } else { o.t <= 0.0 } {
                o.state = if o.state == St::Forward { St::End } else { St::Start };
            }
        }
    }

    /// `_standMover(o, t0, m0, body)`: dfo-motor's Mover::stand over this object.
    fn stand_mover(&mut self, c: &mut dyn Buckets, i: usize, t0: f64, m0: Mat4, body: Option<&mut PlayerMotor>) {
        let (Some(body), Some(col)) = (body, c.motor()) else {
            return self.stand_bucket(c, i, true);
        };
        let o = &self.objects[i];
        let mesh = o.mesh.clone().unwrap_or_default();
        let mut mv = Mover {
            key: o.key.clone(),
            positions: mesh.positions,
            indices: mesh.indices,
            base: o.base,
            translation: o.translation,
            rotation: o.rotation,
            t: o.t,
            matrix: o.matrix,
        };
        mv.stand(col, t0, m0, Some(body));
        let o = &mut self.objects[i];
        o.t = mv.t;
        o.matrix = mv.matrix;
    }

    /// `_tickDoor(o, dt)`: the swing and the record's Move, each live or not.
    fn tick_door(&mut self, c: &mut dyn Buckets, i: usize, dt: f64) {
        let o = &mut self.objects[i];
        let swinging = o.state.playing();
        let moving = o.move_state.playing();
        if !swinging && !moving {
            return;
        }
        if swinging {
            let dir = if o.state == St::Forward { 1.0 } else { -1.0 };
            o.t = max(0.0, min(1.0, o.t + (dir * dt) / o.duration));
        }
        if moving {
            let dir = if o.move_state == St::Forward { 1.0 } else { -1.0 };
            o.move_t = max(0.0, min(1.0, o.move_t + (dir * dt) / o.move_duration));
        }
        self.apply_matrix(i);
        let o = &mut self.objects[i];
        if swinging && (if o.state == St::Forward { o.t >= 1.0 } else { o.t <= 0.0 }) {
            let closing = o.state == St::Reverse;
            o.state = if o.state == St::Forward { St::End } else { St::Start };
            if closing {
                let key = o.key.clone();
                self.emit(ActEvent::DoorState(key, false));
            }
        }
        let o = &mut self.objects[i];
        if moving && (if o.move_state == St::Forward { o.move_t >= 1.0 } else { o.move_t <= 0.0 }) {
            o.move_state = if o.move_state == St::Forward { St::End } else { St::Start };
        }
        if self.objects[i].state == St::Start {
            self.settle_door_bucket(c, i);
        }
    }
}

/// `lockCeiling(o)`: the hardest lock the door's own data gives it.
pub fn lock_ceiling(o: &ActObj) -> f64 {
    let start = f64::from(dfo_js::to_int32(o.starting_lock_value));
    max(start, if o.action_flag == flag::LOCK_DOOR { ACTION_LOCK_VALUE } else { 0.0 })
}

/// `lockLands(o, lock, remote, level)`.
fn lock_lands(o: &ActObj, lock: f64, remote: bool, level: Option<f64>) -> bool {
    if lock <= lock_ceiling(o) {
        return true;
    }
    if remote {
        return false;
    }
    !(level.is_some_and(f64::is_finite) && lock > level.unwrap_or(0.0))
}
