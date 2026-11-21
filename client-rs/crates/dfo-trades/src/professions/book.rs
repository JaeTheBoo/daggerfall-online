//! The page's book of professions acts (`src/net/profBook.js`): the character's tracks, Stores and day as the account
//! service last said them, the witnessed ground, and every act kept until the service answers it - a harvest, a
//! withdrawal, a deposit, a craft, a brew - asked again with its own request id, so a lost answer is never a second act.
//!
//! The book is a state machine: each call takes the host (the door to the service, the clock, the storage, the bag
//! and the pack) and runs to its end; the door answers in turn. The service decides every unit and point; the book
//! keeps what it said and asks again what it did not answer.

use serde_json::{json, Map, Value};

use dfo_travel::clock::turned_day_of;
use dfo_travel::js::{is_integer, is_safe_integer, num_str, round};

use super::ground::{
    carried_total, carried_usable, carried_workable, clamp_carried, extra_stored, fact_confirmed, int_of,
    parse_node_key, pixel_key, pixel_ok, tile_key, tile_of, tile_ok, unpack_tile, NodeKey, CARRIED_MAX, DEPOSIT_MAX,
    LOOSE_ORIGIN, WITNESS_TILES_ASK,
};
use super::law::{
    craft_limit_of, js_number, js_truthy, spec_trial_shown, track_of, CraftLimit, HARVEST_LATE_S, HIGH_HIDES_PER_DAY,
    STORES_MAX, WITHDRAW_MAX,
};
use super::works::{smelt_recipe, work_embers};

/// Where this device keeps the acts whose answers did not come.
pub const PROF_KEPT_KEY: &str = "prof1.kept";
/// A kept harvest is asked again for this long after its act (ms).
pub const PROF_QUEUE_MS: f64 = HARVEST_LATE_S * 1000.0;
pub const PROF_TRIES: usize = 3;
pub const PROF_RETRY_MS: [f64; 2] = [400.0, 1500.0];
pub const PROF_PUMP_MS: [f64; 4] = [2_000.0, 5_000.0, 15_000.0, 30_000.0];
pub const PUMP_IDLE_MAX_MS: f64 = 1_000.0;
pub const PROF_WRITS_CACHE_MS: f64 = 60_000.0;
pub const PROF_PIXELS_MAX: usize = 25;
pub const PROF_DUNGEONS_MAX: usize = 4;
pub const PROF_REFRESH_BACKOFF_MS: f64 = 30_000.0;
pub const PROF_GROUND_ASK_GAP_MS: f64 = 1000.0;
pub const PROF_STATE_READS: usize = 3;
pub const PROF_CLOSED_RECHECK_MS: f64 = 300_000.0;
pub const SEAT_REFUSALS: [&str; 2] = ["progress-seat", "trade-held"];
pub const PROF_SEAT_RETRY_MS: f64 = 5.0 * 60_000.0;
/// src/net/backoff.js `ASK_AGAIN_NOW`: the answers asked again within one press.
const ASK_AGAIN_NOW: [&str; 2] = ["offline", "server"];
const RETRY: [&str; 4] = ["offline", "server", "rate", "maintenance"];
const WAIT: [&str; 3] = ["no-session", "auth", "elsewhere"];
const SHUT: [&str; 2] = ["prof-closed", "prof-need-account"];
const DAY_MS: f64 = 86_400_000.0;
const WITHDRAW_BUSY_TEXT: &str = "The Stores are still counting your last withdrawal.";
const WITHDRAW_KEPT_TEXT: &str = "The Stores have your order and will send it when the counting-house answers.";

/// `mintProfRid`: `p` and fifteen base-36 digits from fifteen random bytes.
pub fn mint_prof_rid(bytes: &[u8; 15]) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    std::iter::once('p').chain(bytes.iter().map(|b| digits[(b % 36) as usize] as char)).collect()
}
fn day_of(ms: f64) -> f64 {
    (ms / DAY_MS).floor()
}

/// One input a station spends: its key and units.
#[derive(Clone, Debug, PartialEq)]
pub struct Need {
    pub key: String,
    pub n: f64,
}
/// What the book reads of a recipe (src/net/recipeLaw.js), for the crafts it asks.
#[derive(Clone, Debug, Default)]
pub struct RecipeView {
    pub profession: Option<String>,
    pub rank: f64,
    pub later: bool,
    pub spec: Option<String>,
    pub inputs: Vec<Need>,
    pub family: Option<String>,
    pub kind: Option<String>,
    pub product: Option<String>,
    pub gem: Option<String>,
    pub takes_heartwood: bool,
    pub takes_cracked: bool,
    pub counter_made: bool,
    pub temperable: bool,
}
/// The crafting laws the book asks (src/net/recipeLaw.js, src/net/chainLaw.js, src/net/alchemyLaw.js, src/net/masterLaw.js) - their own groups'.
pub trait BookLaws {
    /// `recipeById`.
    fn recipe(&self, id: &str) -> Option<RecipeView>;
    /// `chainPlan`: the works (id, count) that make a craft's missing inputs first, or None where no plan covers them.
    fn chain_plan(
        &self,
        inputs: &[Need],
        workable: &dyn Fn(&str) -> f64,
        track: &dyn Fn(&str) -> Value,
        room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>>;
    /// `brewSpends(potionById(potion), keys)`: None where the cauldron is no brew of it.
    fn brew_spends(&self, potion: &str, keys: &[Value]) -> Option<Vec<Need>> {
        let p = dfo_magic::alchemy::potion_by_id(potion);
        let keys: Vec<Option<&str>> = keys.iter().map(Value::as_str).collect();
        dfo_magic::alchemy::brew_spends(p, &keys)
            .map(|l| l.into_iter().map(|(key, n)| Need { key, n: f64::from(n) }).collect())
    }
    /// `MASTER_CATALYSTS`: a Master's work's catalysts.
    fn master_catalysts(&self) -> Vec<Need> {
        [("wood:heartwood", 2.0), ("gem:pearl", 3.0), ("essence:arcane", 10.0)]
            .iter()
            .map(|(k, n)| Need { key: (*k).into(), n: *n })
            .collect()
    }
    /// `masterDayOf`: the UTC day of an instant (s).
    fn master_day_of(&self, now_s: f64) -> f64 {
        (now_s / 86400.0).floor()
    }
}

/// The page's hands the book works through. Reads take `&self`; acts take `&mut self`.
pub trait ProfHost {
    /// The shared clock's wall time (ms).
    fn now(&self) -> f64;
    /// The character this device plays now.
    fn character(&self) -> Option<String>;
    /// The account the door's session holds (`door.account()`; a throw is None).
    fn account(&self) -> Option<String>;
    /// A fresh request id.
    fn rid(&mut self) -> String;
    /// A wait between two tries (ms).
    fn sleep(&mut self, ms: f64);
    /// One roll in 0..1, for the jittered waits.
    fn random(&mut self) -> f64;
    /// The storage's text under `key`: Err where the storage throws, Ok(None) for nothing (or no storage).
    fn storage_get(&self, key: &str) -> Result<Option<String>, StorageThrew>;
    /// Writes the storage: Err where it throws. A page with no storage drops the write.
    fn storage_set(&mut self, key: &str, text: &str) -> Result<(), StorageThrew>;
    /// One call of the account service's professions door by its JS name, its arguments as the JS passes them.
    /// None where the call threw.
    fn door(&mut self, method: &str, args: Vec<Value>) -> Option<Value>;
    /// src/net/accountClient.js `accountRefusalText`.
    fn refusal_text(&self, error: Option<&str>) -> String;
    /// The crafting laws.
    fn laws(&self) -> &dyn BookLaws;
    /// A station's fee asked back on the service's signed refusal of its work.
    fn station_refund(&mut self, _v: &str, _rs: &str) {}
    /// A station's fee paid (`{ ok, st, text }`), by the payer the act names (`pay`, or `at:<work>` a chain's).
    fn pay(&mut self, _tag: &str) -> Value {
        json!({ "ok": true, "st": null })
    }
    /// Whether a chain's work has a payer of its own (`payAt(work)`).
    fn has_pay_at(&self, _work: &str) -> bool {
        false
    }
    /// A withdrawal's items minted into the pack.
    fn mint_withdrawal(&mut self, _material: &Value, _qty: &Value) {}
    /// A craft's or brew's pieces minted, with the kept act.
    fn mint_craft(&mut self, _data: &Value, _kept: &Value) {}
    /// src/systems/madeWords.js `madeAnswered`: the service's word on what it made, for the pack watch.
    fn made_answered(&mut self, _data: &Value) {}
    /// src/systems/questlines/qlActs.js `noteAct`.
    fn note_act(&mut self, _kind: &str) {}

    // ---- the bag and the pack (a carrying book) ----
    fn carrying(&self) -> bool {
        false
    }
    fn carry_held(&self, _m: &str) -> f64 {
        0.0
    }
    /// `heldAll` where the hands have it.
    fn carry_held_all(&self, _m: &str) -> Option<f64> {
        None
    }
    fn carry_room(&self, _m: &str) -> f64 {
        0.0
    }
    /// `mint(key, n)`: `{ bag, pack, left }`.
    fn carry_mint(&mut self, _m: &str, n: f64) -> Value {
        json!({ "bag": 0, "pack": 0, "left": n })
    }
    /// `give(key, n)`: `{ bag, pack, over }`, or None for hands with no `give`.
    fn carry_give(&mut self, _m: &str, _n: f64) -> Option<Value> {
        None
    }
    /// `take(key, n, stamp, order, counter)`: the units taken and a token for its undo.
    fn carry_take(&mut self, _m: &str, _n: f64, _stamp: &str, _order: &str, _counter: bool) -> (f64, u64) {
        (0.0, 0)
    }
    fn carry_back(&mut self, _token: u64) {}
    /// Whether the hands stamp a deposit's take into the save.
    fn carry_tracked(&self) -> bool {
        false
    }
    fn carry_stamped(&self, _id: &str) -> bool {
        false
    }
    fn carry_unstamp(&mut self, _id: &str) {}
    /// `stamps()` where the hands have it.
    fn carry_stamps(&self) -> Option<Vec<Value>> {
        None
    }
    /// `flush()` where the hands have it: whether the checkpoint landed.
    fn carry_flush(&mut self) -> Option<bool> {
        None
    }
    /// The pack's Deadlands Embers, where the hands hold them.
    fn carry_embers(&self) -> Option<f64> {
        None
    }
    fn carry_embers_take(&mut self, _n: f64) -> (f64, u64) {
        (0.0, 0)
    }
    fn carry_embers_back(&mut self, _token: u64) {}
}

/// What the service said, as the book holds it.
#[derive(Clone, Debug)]
pub struct BookState {
    pub open: Option<bool>,
    pub day: Option<f64>,
    pub character: Value,
    pub account: Option<String>,
    pub read_at: f64,
    pub tracks: Map<String, Value>,
    pub today: Map<String, Value>,
    pub taken: Vec<Value>,
    pub stores: Map<String, Value>,
    pub carried: Map<String, Value>,
    pub silver: Map<String, Value>,
    pub writs_today: f64,
    pub writs_max: f64,
    pub caps: Value,
    /// What the service says the character has made (crafts, works, brews), or None from an older service.
    pub made: Option<[Vec<String>; 3]>,
    pub master_made: Option<bool>,
    pub master_last: Value,
    pub marks: Option<f64>,
    pub hunt_hides: f64,
    pub hunt_high: f64,
    pub hauls: f64,
    pub reread: bool,
    pub closed: Map<String, Value>,
    pub stations: bool,
}
impl Default for BookState {
    fn default() -> Self {
        BookState {
            open: None,
            day: None,
            character: Value::Null,
            account: None,
            read_at: f64::NEG_INFINITY,
            tracks: Map::new(),
            today: Map::new(),
            taken: Vec::new(),
            stores: Map::new(),
            carried: Map::new(),
            silver: Map::new(),
            writs_today: 0.0,
            writs_max: 3.0,
            caps: Value::Null,
            made: None,
            master_made: None,
            master_last: Value::Null,
            marks: None,
            hunt_hides: 0.0,
            hunt_high: 0.0,
            hauls: 0.0,
            reread: false,
            closed: Map::new(),
            stations: false,
        }
    }
}

/// A number as JSON writes it: a whole one without a point.
pub fn jnum(x: f64) -> Value {
    if is_safe_integer(x) {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
fn ok_of(r: &Value) -> bool {
    r.get("ok").is_some_and(js_truthy)
}
fn err_of(r: &Value) -> Option<&str> {
    r.get("error").and_then(Value::as_str)
}
/// `r?.error ?? fallback`.
fn error_or(r: &Value, fallback: &str) -> Value {
    match r.get("error") {
        Some(e) if !e.is_null() => e.clone(),
        _ => Value::from(fallback),
    }
}
fn kept_answer(r: &Value) -> bool {
    err_of(r).is_some_and(|e| RETRY.contains(&e) || WAIT.contains(&e))
}
fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x))
}
fn int_field(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_integer(*x))
}
fn data(r: &Value) -> &Value {
    r.get("data").unwrap_or(&Value::Null)
}
fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn fail(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}
fn elsewhere() -> Value {
    json!({ "ok": false, "error": "elsewhere", "elsewhere": true })
}
/// `{ ...r, more }`.
fn with(r: &Value, k: &str, v: Value) -> Value {
    let mut m = r.as_object().cloned().unwrap_or_default();
    m.insert(k.into(), v);
    Value::Object(m)
}
fn arr(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}
fn jittered(ms: f64, rand: f64) -> f64 {
    f64::max(0.0, round(ms * (0.5 + rand)))
}

/// The kept acts of one account and character.
#[derive(Clone, Debug, Default)]
struct Kept {
    harvests: Vec<Value>,
    withdrawals: Vec<Value>,
    crafts: Vec<Value>,
    deposits: Vec<Value>,
}
struct IdEntry {
    id: String,
    at: f64,
    st: Value,
}
struct WritHit {
    at: f64,
    data: Value,
    error: Value,
}

/// A storage read or write that threw (a private window, a full quota).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageThrew;
/// A tile's word: its key, the day it holds, its pixels.
type GroundTile = (String, f64, Vec<(f64, f64)>);
/// A tile's pixels heard since its word: key, then (pixel key, x, y, day) each.
type GroundHeard = (String, Vec<(String, f64, f64, f64)>);
/// One station act's door call, from its id and its station word.
type StationCall<'a> = dyn Fn(&str, &Value) -> (&'static str, Vec<Value>) + 'a;
/// The book.
pub struct ProfBook {
    pub state: BookState,
    turn_ms: f64,
    memory: Option<Map<String, Value>>,
    wrote: u64,
    state_gen: u64,
    pixels: Map<String, Value>,
    dungeons: Map<String, Value>,
    ground_tiles: Vec<GroundTile>,
    ground_heard: Vec<GroundHeard>,
    ground_wait: f64,
    ground_gen: u64,
    writ_cache: Vec<(String, WritHit)>,
    writ_gen: u64,
    ids: Vec<(String, IdEntry)>,
    last_read: (f64, String, Value),
    pump_idle: (String, u64, f64),
    withdraw_busy: bool,
    craft_busy: bool,
    deposit_busy: bool,
    deposit_backs: Vec<(String, u64)>,
}

/// A chain work's report beside the craft it ran for.
fn refined_of(list: &[Value]) -> Value {
    Value::Array(list.to_vec())
}

impl ProfBook {
    /// `createProfBook`: `turn_ms` the page's moment past midnight its day turns at.
    pub fn new(turn_ms: f64) -> Self {
        ProfBook {
            state: BookState::default(),
            turn_ms,
            memory: None,
            wrote: 0,
            state_gen: 0,
            pixels: Map::new(),
            dungeons: Map::new(),
            ground_tiles: Vec::new(),
            ground_heard: Vec::new(),
            ground_wait: f64::NEG_INFINITY,
            ground_gen: 0,
            writ_cache: Vec::new(),
            writ_gen: 0,
            ids: Vec::new(),
            last_read: (f64::NEG_INFINITY, String::new(), Value::Null),
            pump_idle: (String::new(), u64::MAX, f64::NEG_INFINITY),
            withdraw_busy: false,
            craft_busy: false,
            deposit_busy: false,
            deposit_backs: Vec::new(),
        }
    }

    fn held_day(&self, h: &dyn ProfHost) -> f64 {
        turned_day_of(h.now(), self.turn_ms)
    }
    fn slot(h: &dyn ProfHost) -> String {
        format!("{}|{}", h.account().unwrap_or_default(), h.character().unwrap_or_default())
    }
    fn char_is(&self, h: &dyn ProfHost) -> bool {
        match (&self.state.character, h.character()) {
            (Value::String(a), Some(b)) => *a == b,
            (Value::Null, None) => true,
            _ => false,
        }
    }

    // ---- the kept acts ----

    fn parse_kept(raw: Option<&str>) -> Map<String, Value> {
        match serde_json::from_str::<Value>(raw.unwrap_or("null")) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        }
    }
    fn table(&self, h: &dyn ProfHost) -> Map<String, Value> {
        if let Some(m) = &self.memory {
            return m.clone();
        }
        match h.storage_get(PROF_KEPT_KEY) {
            Ok(raw) => Self::parse_kept(raw.as_deref()),
            Err(StorageThrew) => Map::new(),
        }
    }
    fn write_table(&mut self, h: &mut dyn ProfHost, t: Map<String, Value>) {
        let text = Value::Object(t.clone()).to_string();
        match h.storage_set(PROF_KEPT_KEY, &text) {
            Ok(()) => self.memory = None,
            Err(StorageThrew) => self.memory = Some(t),
        }
        self.wrote += 1;
    }
    fn kept_of(&self, h: &dyn ProfHost, key: &str) -> Kept {
        let t = self.table(h);
        let k = t.get(key);
        Kept {
            harvests: arr(k.and_then(|k| k.get("harvests"))),
            withdrawals: arr(k.and_then(|k| k.get("withdrawals"))),
            crafts: arr(k.and_then(|k| k.get("crafts"))),
            deposits: arr(k.and_then(|k| k.get("deposits"))),
        }
    }
    fn write_kept(&mut self, h: &mut dyn ProfHost, kept: &Kept, key: &str) {
        let mut t = self.table(h);
        if kept.harvests.is_empty() && kept.withdrawals.is_empty() && kept.crafts.is_empty() && kept.deposits.is_empty()
        {
            t.remove(key);
        } else {
            t.insert(
                key.into(),
                json!({ "harvests": kept.harvests, "withdrawals": kept.withdrawals, "crafts": kept.crafts, "deposits": kept.deposits }),
            );
        }
        self.write_table(h, t);
    }
    /// The nodes being counted: `node|kind` of every kept harvest.
    fn counting_has(&self, h: &dyn ProfHost, node_kind: &str) -> bool {
        self.kept_of(h, &Self::slot(h))
            .harvests
            .iter()
            .any(|x| format!("{}|{}", js_str_or_undef(x.get("node")), js_str_or_undef(x.get("kind"))) == node_kind)
    }

    /// `ask`: one ask, up to PROF_TRIES times with a wait between; the service's no is final at once.
    fn ask(
        &mut self,
        h: &mut dyn ProfHost,
        key: &str,
        f: &mut dyn FnMut(&mut Self, &mut dyn ProfHost) -> Option<Value>,
    ) -> Value {
        let mut r = Value::Null;
        for i in 0..PROF_TRIES {
            if i > 0 {
                let rand = h.random();
                h.sleep(jittered(PROF_RETRY_MS[(i - 1).min(PROF_RETRY_MS.len() - 1)], rand));
            }
            if key != Self::slot(h) {
                return elsewhere();
            }
            r = f(self, h).unwrap_or_else(|| fail("offline"));
            if ok_of(&r) || !err_of(&r).is_some_and(|e| ASK_AGAIN_NOW.contains(&e)) {
                return r;
            }
        }
        r
    }
    fn door_ask(&mut self, h: &mut dyn ProfHost, key: &str, method: &str, args: Vec<Value>) -> Value {
        self.ask(h, key, &mut |_, h| h.door(method, args.clone()))
    }
    fn shut_by(&mut self, h: &dyn ProfHost, r: &Value) {
        if err_of(r).is_some_and(|e| SHUT.contains(&e)) {
            self.state.open = Some(false);
            self.state.account = h.account();
        }
    }

    // ---- what the service said ----

    fn apply_track(&mut self, t: Option<&Value>) {
        if let Some(t) = t.filter(|t| t.get("profession").is_some_and(Value::is_string)) {
            self.state_gen += 1;
            let p = t["profession"].as_str().unwrap_or_default().to_string();
            self.state.tracks.insert(p, t.clone());
        }
    }
    fn apply_store(&mut self, s: Option<&Value>) {
        let Some(s) = s.filter(|s| s.get("material").is_some_and(Value::is_string)) else { return };
        self.state_gen += 1;
        let m = s["material"].as_str().unwrap_or_default().to_string();
        if let Some(n) = safe_int(s.get("silver")) {
            if n > 0.0 {
                self.state.silver.insert(m.clone(), jnum(n));
            } else {
                self.state.silver.remove(&m);
            }
        }
        let (own, bought, gold, loose) =
            (int_of(s.get("own")), int_of(s.get("bought")), int_of(s.get("gold")), int_of(s.get(LOOSE_ORIGIN)));
        if own + bought + gold + loose > 0.0 {
            let mut row = obj(vec![("material", Value::from(m.clone())), ("own", jnum(own)), ("bought", jnum(bought))]);
            if gold > 0.0 {
                row["gold"] = jnum(gold);
            }
            if loose > 0.0 {
                row[LOOSE_ORIGIN] = jnum(loose);
            }
            self.state.stores.insert(m, row);
        } else {
            self.state.stores.remove(&m);
        }
    }
    fn apply_carried_row(&mut self, c: Option<&Value>) {
        let Some(c) = c.filter(|c| c.get("material").is_some_and(Value::is_string)) else { return };
        self.state_gen += 1;
        let m = c["material"].as_str().unwrap_or_default().to_string();
        let (own, bought, gold) = (int_of(c.get("own")), int_of(c.get("bought")), int_of(c.get("gold")));
        if own + bought + gold > 0.0 {
            let mut row = obj(vec![("material", Value::from(m.clone())), ("own", jnum(own)), ("bought", jnum(bought))]);
            if gold > 0.0 {
                row["gold"] = jnum(gold);
            }
            self.state.carried.insert(m, row);
        } else {
            self.state.carried.remove(&m);
        }
    }
    fn apply_hauls(&mut self, n: Option<&Value>) {
        if let Some(n) = safe_int(n).filter(|n| *n >= 0.0) {
            self.state_gen += 1;
            self.state.hauls = n;
        }
    }
    fn apply_hunt(&mut self, hunt: Option<&Value>) {
        if let Some(x) = hunt.filter(|x| x.is_object() || x.is_array()) {
            self.state_gen += 1;
            self.state.hunt_hides = int_of(x.get("hides")).max(0.0);
            self.state.hunt_high = int_of(x.get("high")).max(0.0);
        }
    }
    fn apply(&mut self, h: &dyn ProfHost, d: &Value) {
        let was = self.state.character.clone();
        self.state.open = Some(true);
        self.state.reread = false;
        self.state.account = h.account();
        self.state.day = Some(safe_int(d.get("day")).unwrap_or_else(|| day_of(h.now())));
        self.state.character = match d.get("character") {
            Some(c) if !c.is_null() => c.clone(),
            _ => h.character().map_or(Value::Null, Value::from),
        };
        self.state.tracks = Map::new();
        for t in arr(d.get("tracks")) {
            self.apply_track(Some(&t));
        }
        self.state.today = d.get("today").and_then(Value::as_object).cloned().unwrap_or_default();
        self.state.taken = Vec::new();
        for t in arr(d.get("taken")) {
            if !self.state.taken.contains(&t) {
                self.state.taken.push(t);
            }
        }
        self.state.stores = Map::new();
        for s in arr(d.get("stores")) {
            self.apply_store(Some(&s));
        }
        self.state.carried = Map::new();
        for c in arr(d.get("carried")) {
            self.apply_carried_row(Some(&c));
        }
        self.state.silver = d
            .get("silver")
            .and_then(Value::as_object)
            .map(|m| {
                m.iter()
                    .filter(|(_, n)| safe_int(Some(n)).is_some_and(|n| n > 0.0))
                    .map(|(k, n)| (k.clone(), n.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(w) = d.get("writs").filter(|w| js_truthy(w)) {
            self.state.writs_today = int_of(w.get("today"));
            self.state.writs_max = int_of(w.get("max"));
        }
        self.state.caps = d.get("caps").cloned().unwrap_or(Value::Null);
        self.apply_hunt(d.get("hunt"));
        self.apply_hauls(d.get("hauls"));
        self.state.made = d.get("made").filter(|m| m.is_object() || m.is_array()).map(|m| {
            let ids = |k: &str| {
                let mut out: Vec<String> = Vec::new();
                for x in arr(m.get(k)).iter().filter_map(Value::as_str) {
                    if !out.iter().any(|y| y == x) {
                        out.push(x.into());
                    }
                }
                out
            };
            [ids("crafts"), ids("works"), ids("brews")]
        });
        self.state.stations = d.get("stations").and_then(Value::as_f64) == Some(1.0);
        let made = d.get("master").and_then(|m| m.get("made")).and_then(Value::as_bool);
        let last = if was == self.state.character { self.state.master_last.clone() } else { Value::Null };
        self.state.master_made = made;
        self.state.master_last = last;
    }
    fn note_made(&mut self, kind: usize, id: &Value) {
        if let (Some(made), Some(id)) = (self.state.made.as_mut(), id.as_str()) {
            self.state_gen += 1;
            if !made[kind].iter().any(|x| x == id) {
                made[kind].push(id.into());
            }
        }
    }
    fn station_back(h: &mut dyn ProfHost, st: &Value, r: &Value) {
        let rs = match r.get("rs") {
            Some(Value::String(s)) => Some(s.clone()),
            _ => data(r).get("rs").and_then(Value::as_str).map(String::from),
        };
        if let (Some(v), Some(rs)) = (st.get("v").and_then(Value::as_str), rs) {
            h.station_refund(v, &rs);
        }
    }

    fn hear_ground(&mut self, x: f64, y: f64, day: f64) {
        if !pixel_ok(x, y) {
            return;
        }
        let (tx, ty) = tile_of(x, y);
        let tk = tile_key(tx, ty);
        if let Some(t) = self.ground_tiles.iter_mut().find(|t| t.0 == tk) {
            if t.1 >= day && !t.2.contains(&(x, y)) {
                t.2.push((x, y));
                self.ground_gen += 1;
            }
        }
        let pk = format!("{},{}", num_str(x), num_str(y));
        let i = match self.ground_heard.iter().position(|e| e.0 == tk) {
            Some(i) => i,
            None => {
                self.ground_heard.push((tk, Vec::new()));
                self.ground_heard.len() - 1
            }
        };
        let list = &mut self.ground_heard[i].1;
        match list.iter_mut().find(|e| e.0 == pk) {
            Some(e) => *e = (pk, x, y, day),
            None => list.push((pk, x, y, day)),
        }
    }
    /// A harvest's answer is when its ground can move: its pixel's or dungeon's word marked stale.
    fn stale_ground(&mut self, node: &Value) {
        let n = node.as_str().and_then(parse_node_key);
        let key = match n {
            None | Some(NodeKey::Body { .. }) => return,
            Some(NodeKey::Dvein { dungeon, .. }) => (true, num_str(dungeon)),
            Some(NodeKey::Haul { x, y, .. } | NodeKey::Node { x, y, .. }) => {
                (false, format!("{},{}", num_str(x), num_str(y)))
            }
        };
        let map = if key.0 { &mut self.dungeons } else { &mut self.pixels };
        if let Some(Value::Object(g)) = map.get_mut(&key.1) {
            g.insert("stale".into(), Value::Bool(true));
        }
    }
    fn id_for(&mut self, h: &mut dyn ProfHost, key: &str, max_age_ms: f64) -> usize {
        let now = h.now();
        if let Some(i) = self.ids.iter().position(|e| e.0 == key) {
            if now - self.ids[i].1.at > max_age_ms {
                self.ids.remove(i);
            } else {
                return i;
            }
        }
        let id = h.rid();
        self.ids.push((key.into(), IdEntry { id, at: now, st: Value::Null }));
        self.ids.len() - 1
    }
    fn id_of(&self, key: &str) -> Option<&IdEntry> {
        self.ids.iter().find(|e| e.0 == key).map(|e| &e.1)
    }
    fn forget_id(&mut self, key: &str) {
        self.ids.retain(|e| e.0 != key);
    }

    // ---- the reads ----

    /// `refresh`: the character's professions, from the service.
    pub fn refresh(&mut self, h: &mut dyn ProfHost, force: bool) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let key = format!("{}|{c}", h.account().unwrap_or_default());
        if !force
            && self.last_read.1 == key
            && !ok_of(&self.last_read.2)
            && h.now() - self.last_read.0 < PROF_REFRESH_BACKOFF_MS
        {
            return self.last_read.2.clone();
        }
        let mut r = Value::Null;
        for _ in 0..PROF_STATE_READS {
            let gen = self.state_gen;
            r = self.door_ask(h, &key, "state", vec![Value::from(c.clone())]);
            if key != Self::slot(h) {
                return elsewhere();
            }
            if !ok_of(&r) || gen == self.state_gen {
                break;
            }
        }
        if ok_of(&r) {
            let d = data(&r).clone();
            self.apply(h, &d);
        } else {
            self.shut_by(h, &r);
        }
        self.state.read_at = h.now();
        self.last_read = (self.state.read_at, key, r.clone());
        r
    }
    /// `stale`: whether the state read is stale.
    pub fn stale(&self, h: &dyn ProfHost) -> bool {
        let now = h.now();
        if self.state.open == Some(false) {
            return h.account() != self.state.account || now - self.state.read_at >= PROF_CLOSED_RECHECK_MS;
        }
        if !self.char_is(h) || self.state.account != h.account() {
            return true;
        }
        if self.state.reread && now - self.state.read_at >= PROF_REFRESH_BACKOFF_MS {
            return true;
        }
        self.state.day.unwrap_or(0.0) < self.held_day(h) && now - self.state.read_at >= PROF_REFRESH_BACKOFF_MS
    }
    /// `closed`: whether a refusal closed `key` for today.
    pub fn closed(&self, h: &dyn ProfHost, key: &str) -> bool {
        self.state.closed.get(key).and_then(Value::as_f64) == Some(day_of(h.now()))
    }
    /// `track`: a track as the service said it, a paid change come due applied once.
    pub fn track(&mut self, h: &dyn ProfHost, profession: &str) -> Value {
        let p = track_of(profession).to_string();
        let Some(t) = self.state.tracks.get(&p).cloned() else {
            return json!({ "profession": p, "xp": 0, "rank": 0, "specs": { "50": null, "100": null }, "respec": null });
        };
        if let Some(r) = t.get("respec").filter(|r| js_truthy(r)) {
            let rank = r.get("rank").and_then(Value::as_f64).filter(|x| *x == 50.0 || *x == 100.0);
            let at = r.get("at").and_then(Value::as_f64).filter(|x| x.is_finite());
            if let (Some(rank), Some(at)) = (rank, at) {
                if h.now() >= at * 1000.0 {
                    let mut specs = t.get("specs").and_then(Value::as_object).cloned().unwrap_or_default();
                    specs.insert(num_str(rank), r.get("to").cloned().unwrap_or(Value::Null));
                    let mut due = t.as_object().cloned().unwrap_or_default();
                    due.insert("specs".into(), Value::Object(specs));
                    due.insert("respec".into(), Value::Null);
                    let due = Value::Object(due);
                    self.state.tracks.insert(p, due.clone());
                    return due;
                }
            }
        }
        t
    }
    /// `limit`: the crafter's limit over a craft's track.
    pub fn limit(&self, profession: &str) -> CraftLimit {
        craft_limit_of(self.state.tracks.values(), profession)
    }
    /// `store`: one material's count in the Stores.
    pub fn store(&self, material: &str) -> Value {
        self.state
            .stores
            .get(material)
            .cloned()
            .unwrap_or_else(|| json!({ "material": material, "own": 0, "bought": 0 }))
    }
    fn num(v: &Value, k: &str) -> f64 {
        js_number(v.get(k))
    }
    /// `storesHeld`: own and bought.
    pub fn stores_held(&self, m: &str) -> f64 {
        let s = self.store(m);
        Self::num(&s, "own") + Self::num(&s, "bought")
    }
    /// `storesWorkable`: own, bought and the loose units a station put in.
    pub fn stores_workable(&self, m: &str) -> f64 {
        let s = self.store(m);
        Self::num(&s, "own") + Self::num(&s, "bought") + int_of(s.get(LOOSE_ORIGIN))
    }
    /// `carried`: the service's carried count of a material.
    pub fn carried(&self, m: &str) -> Value {
        self.state.carried.get(m).cloned().unwrap_or_else(|| json!({ "material": m, "own": 0, "bought": 0 }))
    }
    fn held_all(h: &dyn ProfHost, m: &str) -> f64 {
        if h.carrying() {
            h.carry_held_all(m).unwrap_or_else(|| h.carry_held(m))
        } else {
            0.0
        }
    }
    /// `carriedUsable`.
    pub fn carried_usable(&self, h: &dyn ProfHost, m: &str) -> f64 {
        if h.carrying() {
            carried_usable(&self.carried(m), h.carry_held(m))
        } else {
            0.0
        }
    }
    /// `carriedWorkable`.
    pub fn carried_workable(&self, h: &dyn ProfHost, m: &str) -> f64 {
        if h.carrying() {
            carried_workable(&self.carried(m), Self::held_all(h, m))
        } else {
            0.0
        }
    }
    /// `held`: what a writ or the market may spend.
    pub fn held(&self, h: &dyn ProfHost, m: &str) -> f64 {
        self.stores_held(m) + self.carried_usable(h, m)
    }
    /// `walled`: what is held and no writ may spend.
    pub fn walled(&self, h: &dyn ProfHost, m: &str) -> f64 {
        let s = self.store(m);
        let pack = if h.carrying() { f64::max(0.0, Self::held_all(h, m) - self.carried_usable(h, m)) } else { 0.0 };
        int_of(s.get("gold")) + int_of(s.get(LOOSE_ORIGIN)) + pack
    }
    /// `workable`: what a station may work.
    pub fn workable(&self, h: &dyn ProfHost, m: &str) -> f64 {
        self.stores_workable(m) + self.carried_workable(h, m)
    }
    /// `embers`: the pack's Embers, or None where the book holds no pack.
    pub fn embers(&self, h: &dyn ProfHost) -> Option<f64> {
        if h.carrying() {
            h.carry_embers()
        } else {
            None
        }
    }
    /// `silver`: a cloth's silver count.
    pub fn silver(&self, m: &str) -> f64 {
        self.state.silver.get(m).and_then(Value::as_f64).unwrap_or(0.0)
    }
    /// `carryFull`: one more unit of a material has nowhere to go.
    pub fn carry_full(&self, h: &dyn ProfHost, m: &str) -> bool {
        if !h.carrying() || h.carry_room(m) < 1.0 {
            return true;
        }
        let c = clamp_carried(&self.carried(m), h.carry_held(m));
        c.own + c.bought + c.gold >= CARRIED_MAX
    }
    /// src/net/professionLaw.js `storesFullIn`: a material's Stores full as the service counts them, every origin alike; a
    /// carrying book's harvest goes to the bag or the pack, full by `carry_full`.
    pub fn stores_full(&self, h: &dyn ProfHost, m: &str) -> bool {
        if h.carrying() {
            return self.carry_full(h, m);
        }
        let s = self.store(m);
        let cap = self.state.caps.get("stores").filter(|v| !v.is_null()).map_or(STORES_MAX, |v| js_number(Some(v)));
        int_of(s.get("own")) + int_of(s.get("bought")) + int_of(s.get("gold")) >= cap
    }
    /// src/net/professionLaw.js `fullWordsIn`: a node's prompt when its goods have nowhere to go.
    pub fn full_words(h: &dyn ProfHost) -> &'static str {
        if h.carrying() {
            "No room in your bag or pack"
        } else {
            "Stores full"
        }
    }
    /// `applyStore`: a count another book heard.
    pub fn apply_store_heard(&mut self, h: &dyn ProfHost, s: &Value) {
        if self.state.open == Some(true) && self.char_is(h) {
            self.apply_store(Some(s));
        }
    }
    /// `applyCarried`.
    pub fn apply_carried_heard(&mut self, h: &dyn ProfHost, c: &Value) {
        if self.state.open == Some(true) && self.char_is(h) {
            self.apply_carried_row(Some(c));
        }
    }

    // ---- the pixels and the dungeons ----

    /// `pixel`: a streamed pixel's witnessed state today.
    pub fn pixel(&self, h: &dyn ProfHost, x: &Value, y: &Value) -> Option<Value> {
        let p = self.pixels.get(&pixel_key(x, y))?;
        (js_number(p.get("day")) >= self.held_day(h)).then(|| p.clone())
    }
    /// `pixelWanted`.
    pub fn pixel_wanted(&self, h: &dyn ProfHost, x: &Value, y: &Value) -> bool {
        self.pixel(h, x, y).is_none_or(|p| p.get("stale") == Some(&Value::Bool(true)))
    }
    /// `askPixels`: the pixels not yet known today, 25 at a time. Answers the pixels whose state is new.
    pub fn ask_pixels(&mut self, h: &mut dyn ProfHost, list: &[Value]) -> Vec<Value> {
        if self.state.open == Some(false) {
            return Vec::new();
        }
        let c = h.character();
        let day = day_of(h.now());
        let owner = Self::slot(h);
        let held = self.held_day(h);
        let want: Vec<Value> = list
            .iter()
            .filter(|xy| {
                let (x, y) = (xy.get(0).unwrap_or(&Value::Null), xy.get(1).unwrap_or(&Value::Null));
                let p = self.pixels.get(&pixel_key(x, y));
                !p.is_some_and(|p| js_number(p.get("day")) >= held)
                    || p.is_some_and(|p| p.get("stale") == Some(&Value::Bool(true)))
            })
            .take(PROF_PIXELS_MAX)
            .cloned()
            .collect();
        let Some(c) = c.filter(|_| !want.is_empty()) else { return Vec::new() };
        let r = self.door_ask(h, &owner, "pixels", vec![Value::from(c), Value::Array(want)]);
        if owner != Self::slot(h) {
            return Vec::new();
        }
        if !ok_of(&r) {
            self.shut_by(h, &r);
            return Vec::new();
        }
        let mut changed = Vec::new();
        for p in arr(data(&r).get("pixels")) {
            let (x, y) = (p.get("x").cloned().unwrap_or(Value::Null), p.get("y").cloned().unwrap_or(Value::Null));
            let k = pixel_key(&x, &y);
            let before = self.pixels.get(&k).cloned();
            let st = p.get("state").cloned().unwrap_or(Value::Null);
            let mut row = obj(vec![
                ("day", jnum(day)),
                ("state", st.clone()),
                ("climate", p.get("climate").cloned().unwrap_or(Value::Null)),
                ("region", p.get("region").cloned().unwrap_or(Value::Null)),
            ]);
            if p.get("jungle") == Some(&Value::Bool(true)) {
                row["jungle"] = Value::Bool(true);
            }
            self.pixels.insert(k, row);
            if fact_confirmed(&p) {
                if let (Some(px), Some(py)) = (x.as_f64(), y.as_f64()) {
                    self.hear_ground(px, py, day);
                }
            }
            let same = before.is_some_and(|b| {
                js_number(b.get("day")) == day && b.get("state").cloned().unwrap_or(Value::Null) == st
            });
            if !same {
                changed.push(p);
            }
        }
        changed
    }
    /// `dungeon`: a dungeon's witnessed state today.
    pub fn dungeon(&self, h: &dyn ProfHost, id: &Value) -> Option<Value> {
        let d = self.dungeons.get(&super::ground::js_string(id))?;
        (js_number(d.get("day")) >= self.held_day(h)).then(|| d.clone())
    }
    /// `dungeonWanted`.
    pub fn dungeon_wanted(&self, h: &dyn ProfHost, id: &Value) -> bool {
        self.dungeon(h, id).is_none_or(|d| d.get("stale") == Some(&Value::Bool(true)))
    }
    /// `askDungeon`: whether its state is new.
    pub fn ask_dungeon(&mut self, h: &mut dyn ProfHost, id: &Value) -> bool {
        if self.state.open == Some(false) || !self.dungeon_wanted(h, id) {
            return false;
        }
        let Some(c) = h.character() else { return false };
        let day = day_of(h.now());
        let owner = Self::slot(h);
        let r = self.door_ask(h, &owner, "pixels", vec![Value::from(c), json!([]), json!([id])]);
        if owner != Self::slot(h) {
            return false;
        }
        if !ok_of(&r) {
            self.shut_by(h, &r);
            return false;
        }
        let d = arr(data(&r).get("dungeons")).into_iter().find(|x| x.get("id") == Some(id));
        let field = |k: &str| d.as_ref().and_then(|d| d.get(k)).filter(|v| !v.is_null()).cloned();
        let st = field("state").unwrap_or_else(|| Value::from("none"));
        let k = super::ground::js_string(id);
        let before = self.dungeons.get(&k).cloned();
        self.dungeons.insert(
            k,
            obj(vec![
                ("day", jnum(day)),
                ("state", st.clone()),
                ("climate", field("climate").unwrap_or(Value::Null)),
                ("region", field("region").unwrap_or(Value::Null)),
            ]),
        );
        !before.is_some_and(|b| js_number(b.get("day")) == day && b.get("state") == Some(&st))
    }

    // ---- the witnessed ground ----

    /// `groundTile`: a tile's confirmed pixels today.
    pub fn ground_tile(&self, h: &dyn ProfHost, tx: f64, ty: f64) -> Option<(f64, Vec<(f64, f64)>)> {
        let k = tile_key(tx, ty);
        let t = self.ground_tiles.iter().find(|t| t.0 == k)?;
        (t.1 >= self.held_day(h)).then(|| (t.1, t.2.clone()))
    }
    /// `groundKey`.
    pub fn ground_key(&self, h: &dyn ProfHost) -> String {
        format!("{}:{}", num_str(self.held_day(h)), self.ground_gen)
    }
    /// `askGround`: the tiles of `list` not yet heard today. Answers whether tiles landed.
    pub fn ask_ground(&mut self, h: &mut dyn ProfHost, list: &[Value]) -> bool {
        let c = h.character();
        let Some(c) = c.filter(|_| self.state.open == Some(true) && h.now() >= self.ground_wait) else { return false };
        let mut want: Vec<(String, f64, f64)> = Vec::new();
        for t in list {
            if want.len() >= WITNESS_TILES_ASK {
                break;
            }
            let (Some(tx), Some(ty)) = (t.get(0).and_then(Value::as_f64), t.get(1).and_then(Value::as_f64)) else {
                continue;
            };
            if t.is_array() && tile_ok(tx, ty) && self.ground_tile(h, tx, ty).is_none() {
                let k = tile_key(tx, ty);
                match want.iter_mut().find(|w| w.0 == k) {
                    Some(w) => *w = (k, tx, ty),
                    None => want.push((k, tx, ty)),
                }
            }
        }
        if want.is_empty() {
            return false;
        }
        let owner = Self::slot(h);
        let tiles: Vec<Value> = want.iter().map(|w| json!([jnum(w.1), jnum(w.2)])).collect();
        let r = self.door_ask(h, &owner, "ground", vec![Value::from(c), Value::Array(tiles)]);
        if owner != Self::slot(h) {
            return false;
        }
        let day = safe_int(data(&r).get("day"));
        let laid = data(&r).get("laid") == Some(&Value::Bool(true));
        let Some(day) = day.filter(|d| ok_of(&r) && laid && *d >= self.held_day(h)) else {
            self.shut_by(h, &r);
            self.ground_wait = h.now() + PROF_REFRESH_BACKOFF_MS;
            return false;
        };
        let mut got: Vec<(String, Value)> = Vec::new();
        for t in arr(data(&r).get("tiles")).iter().filter(|t| t.is_array()) {
            let k = format!(
                "{},{}",
                super::ground::js_string(t.get(0).unwrap_or(&Value::Null)),
                super::ground::js_string(t.get(1).unwrap_or(&Value::Null))
            );
            let v = t.get(2).cloned().unwrap_or(Value::Null);
            match got.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1 = v,
                None => got.push((k, v)),
            }
        }
        for (k, tx, ty) in want {
            let mut pixels = got.iter().find(|g| g.0 == k).and_then(|g| unpack_tile(tx, ty, &g.1)).unwrap_or_default();
            if let Some(heard) = self.ground_heard.iter().find(|e| e.0 == k) {
                for (_, x, y, d) in &heard.1 {
                    if *d >= day && !pixels.contains(&(*x, *y)) {
                        pixels.push((*x, *y));
                    }
                }
            }
            match self.ground_tiles.iter_mut().find(|t| t.0 == k) {
                Some(t) => *t = (k, day, pixels),
                None => self.ground_tiles.push((k, day, pixels)),
            }
        }
        self.ground_gen += 1;
        self.ground_wait = h.now() + PROF_GROUND_ASK_GAP_MS;
        true
    }

    // ---- a harvest ----

    /// `taken`: the service's word that a node's kind is taken today.
    pub fn taken(&self, node: &str, kind: &str) -> bool {
        let k = Value::from(format!("{node}|{kind}"));
        self.state.taken.contains(&k)
    }
    /// `counting`: a kept harvest of it is on its way.
    pub fn counting(&self, h: &dyn ProfHost, node: &str, kind: &str) -> bool {
        self.counting_has(h, &format!("{node}|{kind}"))
    }
    /// `gone`: taken, or being counted.
    pub fn gone(&self, h: &dyn ProfHost, node: &str, kind: &str) -> bool {
        self.taken(node, kind) || self.counting(h, node, kind)
    }
    /// `harvest`: a node harvested (`{ node, kind, climate, region, act, at, ... }`, `material` the carried kind's) -
    /// kept with its own id, then asked.
    pub fn harvest(&mut self, h: &mut dyn ProfHost, req: &Value) -> Value {
        let key = Self::slot(h);
        let Some(c) = h.character() else { return fail("prof-character") };
        let mut m = req.as_object().cloned().unwrap_or_default();
        let named = m.remove("material");
        m.insert("character".into(), Value::from(c));
        m.insert("rid".into(), Value::from(h.rid()));
        m.insert("queuedAt".into(), jnum(h.now()));
        m.insert("tries".into(), jnum(0.0));
        m.insert("nextAt".into(), jnum(0.0));
        if h.carrying() {
            m.insert("carry".into(), Value::Bool(true));
            if let Some(n) = named.filter(Value::is_string) {
                m.insert("material".into(), n);
            }
        }
        let hv = Value::Object(m);
        let mut kept = self.kept_of(h, &key);
        kept.harvests.push(hv.clone());
        self.write_kept(h, &kept, &key);
        self.send(h, &hv, &key)
    }
    /// `pendingHarvests`.
    pub fn pending_harvests(&self, h: &dyn ProfHost) -> usize {
        self.kept_of(h, &Self::slot(h)).harvests.len()
    }
    /// `pump`: the kept harvests asked again, each at its own pace. None where nothing was due; else each that ended:
    /// the kept harvest, its answer (`lapsed` where its time ran out), and the rank before it.
    pub fn pump(&mut self, h: &mut dyn ProfHost) -> Option<Vec<(Value, Value, Option<f64>)>> {
        let key = Self::slot(h);
        let now = h.now();
        if self.pump_idle.0 == key && self.pump_idle.1 == self.wrote && now < self.pump_idle.2 {
            return None;
        }
        let all = self.kept_of(h, &key).harvests;
        let next_at = |x: &Value| match x.get("nextAt") {
            None | Some(Value::Null) => 0.0,
            v => js_number(v),
        };
        let due: Vec<Value> = all.iter().filter(|x| next_at(x) <= now).cloned().collect();
        if due.is_empty() {
            let next =
                all.iter()
                    .map(next_at)
                    .fold(f64::INFINITY, |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) });
            let until = if next.is_nan() { f64::NAN } else { (now + PUMP_IDLE_MAX_MS).min(next) };
            self.pump_idle = (key, self.wrote, until);
            return None;
        }
        let mut out = Vec::new();
        for hv in due {
            let now = h.now();
            let lapsed = now - js_number(hv.get("queuedAt")) > PROF_QUEUE_MS
                || day_of(js_number(hv.get("at")) * 1000.0) != day_of(now)
                || js_number(hv.get("at")).is_nan();
            let ranks: Vec<(String, Value)> = self
                .state
                .tracks
                .iter()
                .map(|(p, t)| (p.clone(), t.get("rank").cloned().unwrap_or(Value::Null)))
                .collect();
            let rank_before = |r: &Value| {
                let p = data(r).get("track").and_then(|t| t.get("profession")).and_then(Value::as_str);
                Some(p.and_then(|p| ranks.iter().find(|x| x.0 == p)).map_or(0.0, |x| match &x.1 {
                    Value::Null => 0.0,
                    v => js_number(Some(v)),
                }))
            };
            if lapsed {
                if hv.get("carry") == Some(&Value::Bool(true)) {
                    let r = self.send(h, &hv, &key);
                    if ok_of(&r) && !r.get("elsewhere").is_some_and(js_truthy) {
                        let rb = rank_before(&r);
                        out.push((hv, r, rb));
                        continue;
                    }
                    if r.get("kept").is_some_and(js_truthy)
                        || r.get("elsewhere").is_some_and(js_truthy)
                        || err_of(&r) == Some("elsewhere")
                    {
                        continue;
                    }
                    out.push((hv, fail("lapsed"), None));
                    continue;
                }
                let rid = hv.get("rid").cloned().unwrap_or(Value::Null);
                self.drop_harvest(h, &rid, &key);
                out.push((hv, fail("lapsed"), None));
                continue;
            }
            let r = self.send(h, &hv, &key);
            if !r.get("kept").is_some_and(js_truthy) && !r.get("elsewhere").is_some_and(js_truthy) {
                let rb = rank_before(&r);
                out.push((hv, r, rb));
            }
        }
        Some(out)
    }

    // ---- withdrawals and deposits ----

    /// `withdraw`: `qty` of `material` out of the Stores, minted into the pack once, on the service's answer.
    pub fn withdraw(&mut self, h: &mut dyn ProfHost, material: &Value, qty: &Value) -> Value {
        self.withdraw_with(h, material, qty, &mut |h, m, q| h.mint_withdrawal(m, q))
    }
    fn withdraw_with(
        &mut self,
        h: &mut dyn ProfHost,
        material: &Value,
        qty: &Value,
        mint: &mut dyn FnMut(&mut dyn ProfHost, &Value, &Value),
    ) -> Value {
        if self.withdraw_busy {
            return json!({ "ok": false, "busy": true, "text": WITHDRAW_BUSY_TEXT });
        }
        let key = Self::slot(h);
        let (Some(c), Some(_)) = (h.character(), h.account()) else {
            return json!({ "ok": false, "text": h.refusal_text(Some("no-session")) });
        };
        self.withdraw_busy = true;
        let mut w = obj(vec![
            ("rid", Value::from(h.rid())),
            ("material", material.clone()),
            ("qty", qty.clone()),
            ("character", Value::from(c)),
        ]);
        if h.carrying() {
            w["carry"] = Value::Bool(true);
        }
        let mut kept = self.kept_of(h, &key);
        kept.withdrawals.push(w.clone());
        self.write_kept(h, &kept, &key);
        let r = self.settle_one(h, &w, &key, mint);
        self.withdraw_busy = false;
        r
    }
    /// `settle`: the kept withdrawals asked again (and, with `mint_pieces`, the kept crafts).
    pub fn settle(&mut self, h: &mut dyn ProfHost, mint_pieces: bool) -> Vec<Value> {
        if self.withdraw_busy {
            return Vec::new();
        }
        let key = Self::slot(h);
        let mut out = Vec::new();
        self.settle_deposits(h);
        self.withdraw_busy = true;
        for w in self.kept_of(h, &key).withdrawals {
            out.push(self.settle_one(h, &w, &key, &mut |h, m, q| h.mint_withdrawal(m, q)));
        }
        self.withdraw_busy = false;
        if mint_pieces && !self.craft_busy && !self.kept_of(h, &key).crafts.is_empty() {
            self.craft_busy = true;
            for w in self.kept_of(h, &key).crafts {
                out.push(self.craft_one(h, &w, &key));
            }
            self.craft_busy = false;
        }
        out
    }
    /// `pendingWithdrawals`.
    pub fn pending_withdrawals(&self, h: &dyn ProfHost) -> usize {
        self.kept_of(h, &Self::slot(h)).withdrawals.len()
    }
    /// `deposit`: carried units into the Stores - a batch of one.
    pub fn deposit(&mut self, h: &mut dyn ProfHost, material: &str, qty: &Value, order: &str, counter: bool) -> Value {
        let one = json!({ "material": material, "qty": qty, "order": order, "counter": counter });
        self.deposit_many(h, &[one]).into_iter().next().unwrap_or(Value::Null)
    }
    /// `depositMany`: many put-ins under one save, one answer each, in order.
    pub fn deposit_many(&mut self, h: &mut dyn ProfHost, asks: &[Value]) -> Vec<Value> {
        let each = |e: &str| asks.iter().map(|_| fail(e)).collect::<Vec<_>>();
        if !h.carrying() {
            return each("bad-held");
        }
        let (Some(c), Some(_)) = (h.character(), h.account()) else { return each("no-session") };
        let qty_ok = |q: Option<&Value>| safe_int(q).is_some_and(|q| (1.0..=DEPOSIT_MAX).contains(&q));
        if self.deposit_busy {
            return asks.iter().map(|a| fail(if qty_ok(a.get("qty")) { "deposit-busy" } else { "bad-qty" })).collect();
        }
        self.deposit_busy = true;
        let key = Self::slot(h);
        let mut kept = self.kept_of(h, &key);
        let mut ds: Vec<Result<Value, &str>> = Vec::new();
        for a in asks {
            if !qty_ok(a.get("qty")) {
                ds.push(Err("bad-qty"));
                continue;
            }
            let qty = js_number(a.get("qty"));
            let material = a.get("material").cloned().unwrap_or(Value::Null);
            let order = match a.get("order") {
                None | Some(Value::Null) => Value::from("all"),
                Some(o) => o.clone(),
            };
            let counter = a.get("counter") == Some(&Value::Bool(true));
            let id = h.rid();
            let own = counter && order == "work";
            let m = material.as_str().unwrap_or_default().to_string();
            let (taken, token) = h.carry_take(&m, qty, &id, order.as_str().unwrap_or_default(), own);
            if taken < qty {
                h.carry_back(token);
                ds.push(Err("carried-short"));
                continue;
            }
            self.deposit_backs.push((id.clone(), token));
            let mut d = obj(vec![
                ("id", Value::from(id)),
                ("character", Value::from(c.clone())),
                ("material", material),
                ("qty", jnum(qty)),
                ("order", order),
            ]);
            if own {
                d["counter"] = Value::Bool(true);
            }
            kept.deposits.push(d.clone());
            ds.push(Ok(d));
        }
        let live: Vec<Value> = ds.iter().filter_map(|d| d.as_ref().ok().cloned()).collect();
        if live.is_empty() {
            self.deposit_busy = false;
            return ds.into_iter().map(|d| fail(d.err().unwrap_or("bad-qty"))).collect();
        }
        self.write_kept(h, &kept, &key);
        if h.carry_tracked() {
            if let Some(saved) = h.carry_flush() {
                if !saved {
                    let mut k0 = self.kept_of(h, &key);
                    let live_ids: Vec<&Value> = live.iter().filter_map(|d| d.get("id")).collect();
                    k0.deposits.retain(|x| !x.get("id").is_some_and(|i| live_ids.contains(&i)));
                    self.write_kept(h, &k0, &key);
                    for d in live.iter().rev() {
                        let id = d["id"].as_str().unwrap_or_default().to_string();
                        if let Some(i) = self.deposit_backs.iter().position(|b| b.0 == id) {
                            let (_, token) = self.deposit_backs.remove(i);
                            h.carry_back(token);
                        }
                        h.carry_unstamp(&id);
                    }
                    self.deposit_busy = false;
                    return ds
                        .into_iter()
                        .map(|d| fail(if d.is_ok() { "deposit-unsaved" } else { d.err().unwrap_or("") }))
                        .collect();
                }
            }
        }
        let mut out = Vec::new();
        let mut silent = false;
        for d in ds {
            match d {
                Err(e) => out.push(fail(e)),
                Ok(_) if silent => out.push(json!({ "ok": false, "error": "deposit-kept", "kept": true })),
                Ok(d) => {
                    let r = self.ask_deposit(h, &d, &key, true);
                    if r.get("kept") == Some(&Value::Bool(true)) {
                        silent = true;
                    }
                    out.push(r);
                }
            }
        }
        self.deposit_busy = false;
        out
    }
    /// `pendingDeposits`.
    pub fn pending_deposits(&self, h: &dyn ProfHost) -> usize {
        self.deposits_out(h, &Self::slot(h)).len()
    }
    fn stray_stamps(&self, h: &dyn ProfHost, key: &str) -> Vec<Value> {
        if !h.carry_tracked() {
            return Vec::new();
        }
        let Some(stamps) = h.carry_stamps() else { return Vec::new() };
        let live: Vec<Value> = self.kept_of(h, key).deposits.iter().filter_map(|d| d.get("id").cloned()).collect();
        stamps
            .into_iter()
            .filter(|t| {
                t.get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| !live.iter().any(|l| l == id) && !self.deposit_backs.iter().any(|b| b.0 == id))
            })
            .collect()
    }
    fn deposits_out(&self, h: &dyn ProfHost, key: &str) -> Vec<Value> {
        let mut out = self.kept_of(h, key).deposits;
        out.extend(self.stray_stamps(h, key));
        out
    }
    fn held_now(&self, h: &dyn ProfHost, m: &Value, own: Option<&Value>, counter: bool) -> f64 {
        let ms = m.as_str().unwrap_or_default();
        let key = Self::slot(h);
        let base = if h.carrying() {
            if counter {
                Self::held_all(h, ms)
            } else {
                h.carry_held(ms)
            }
        } else {
            0.0
        };
        let out: f64 = self
            .deposits_out(h, &key)
            .iter()
            .map(|d| if d.get("material") == Some(m) { int_of(d.get("qty")) } else { 0.0 })
            .sum();
        let held = base + out;
        let k = self.kept_of(h, &key);
        let not_self = |x: &Value| x.get("rid") != own;
        let pending = k.harvests.iter().any(|x| x.get("carry") == Some(&Value::Bool(true)) && not_self(x))
            || k.withdrawals
                .iter()
                .any(|x| x.get("carry") == Some(&Value::Bool(true)) && not_self(x) && x.get("material") == Some(m));
        if pending {
            held.max(self.seen_now(m))
        } else {
            held
        }
    }
    fn seen_now(&self, m: &Value) -> f64 {
        carried_total(m.as_str().and_then(|m| self.state.carried.get(m)))
    }
    fn deposit_back(&mut self, id: &str) -> Option<u64> {
        let i = self.deposit_backs.iter().position(|b| b.0 == id)?;
        Some(self.deposit_backs.remove(i).1)
    }
    fn ask_deposit(&mut self, h: &mut dyn ProfHost, d: &Value, key: &str, landed: bool) -> Value {
        let id = d.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        let tracked = h.carry_tracked();
        if tracked && !h.carry_stamped(&id) {
            let mut k0 = self.kept_of(h, key);
            k0.deposits.retain(|x| x.get("id") != d.get("id"));
            self.write_kept(h, &k0, key);
            self.deposit_back(&id);
            return fail("deposit-unsent");
        }
        if tracked && !landed {
            if let Some(saved) = h.carry_flush() {
                if !saved {
                    return json!({ "ok": false, "error": "deposit-kept", "kept": true });
                }
            }
        }
        let material = d.get("material").cloned().unwrap_or(Value::Null);
        let counter = d.get("counter") == Some(&Value::Bool(true));
        let fields = |k: &str| d.get(k).cloned().unwrap_or(Value::Null);
        let r = self.ask(h, key, &mut |b, h| {
            let held = b.held_now(h, &material, None, counter);
            let seen = b.seen_now(&material);
            let args = vec![
                fields("character"),
                material.clone(),
                fields("qty"),
                jnum(held),
                fields("order"),
                fields("id"),
                jnum(seen),
            ];
            h.door("deposit", args)
        });
        if kept_answer(&r) || err_of(&r) == Some("prof-rate") {
            return json!({ "ok": false, "error": error_or(&r, "offline"), "kept": true });
        }
        if key != Self::slot(h) {
            return json!({ "ok": false, "error": "elsewhere", "kept": true });
        }
        let mut kept = self.kept_of(h, key);
        let had = kept.deposits.iter().any(|x| x.get("id") == d.get("id"));
        kept.deposits.retain(|x| x.get("id") != d.get("id"));
        self.write_kept(h, &kept, key);
        let back = self.deposit_back(&id);
        let mine = if tracked { h.carry_stamped(&id) } else { had };
        if tracked {
            h.carry_unstamp(&id);
        }
        if mine && !r.is_null() && !ok_of(&r) {
            match back {
                Some(token) => h.carry_back(token),
                None => {
                    let m = material.as_str().unwrap_or_default().to_string();
                    let _ = h.carry_give(&m, js_number(d.get("qty")));
                }
            }
        }
        if ok_of(&r) {
            self.apply_store(data(&r).get("store"));
            self.apply_carried_row(data(&r).get("carried"));
            return r;
        }
        self.shut_by(h, &r);
        if matches!(err_of(&r), Some("carried-short" | "stores-full")) {
            self.state.reread = true;
        }
        if r.is_null() {
            fail("server")
        } else {
            r
        }
    }
    fn settle_deposits(&mut self, h: &mut dyn ProfHost) {
        let key = Self::slot(h);
        for d in self.kept_of(h, &key).deposits {
            self.ask_deposit(h, &d, &key, false);
        }
        let Some(c) = h.character() else { return };
        if key != Self::slot(h) {
            return;
        }
        for t in self.stray_stamps(h, &key) {
            let order = t.get("order").filter(|o| o.is_string()).cloned().unwrap_or_else(|| Value::from("all"));
            let d = obj(vec![
                ("id", t.get("id").cloned().unwrap_or(Value::Null)),
                ("character", Value::from(c.clone())),
                ("material", t.get("material").cloned().unwrap_or(Value::Null)),
                ("qty", t.get("qty").cloned().unwrap_or(Value::Null)),
                ("order", order),
            ]);
            self.ask_deposit(h, &d, &key, false);
            if key != Self::slot(h) {
                return;
            }
        }
    }
    fn settle_one(
        &mut self,
        h: &mut dyn ProfHost,
        w: &Value,
        key: &str,
        mint: &mut dyn FnMut(&mut dyn ProfHost, &Value, &Value),
    ) -> Value {
        let f = |k: &str| w.get(k).cloned().unwrap_or(Value::Null);
        let carried = w.get("carry") == Some(&Value::Bool(true));
        let r = self.ask(h, key, &mut |b, h| {
            let held = if !carried {
                Value::Null
            } else if h.carrying() {
                let m = f("material");
                json!({ "held": jnum(b.held_now(h, &m, w.get("rid"), false)), "seen": jnum(b.seen_now(&m)) })
            } else {
                json!({ "held": jnum(int_of(w.get("held"))) })
            };
            h.door("withdraw", vec![f("character"), f("material"), f("qty"), f("rid"), held])
        });
        if key != Self::slot(h) {
            return json!({ "ok": false, "kept": true, "text": "" });
        }
        let mut kept = self.kept_of(h, key);
        if ok_of(&r) {
            let had = kept.withdrawals.iter().any(|x| x.get("rid") == w.get("rid"));
            kept.withdrawals.retain(|x| x.get("rid") != w.get("rid"));
            self.write_kept(h, &kept, key);
            self.apply_store(data(&r).get("store"));
            self.apply_carried_row(data(&r).get("carried"));
            if !had {
                return json!({ "ok": true, "text": "", "material": f("material"), "qty": 0, "elsewhere": true });
            }
            h.made_answered(data(&r));
            let material = match data(&r).get("material") {
                Some(m) if !m.is_null() => m.clone(),
                _ => f("material"),
            };
            let qty = if safe_int(data(&r).get("qty")).is_some() { data(&r)["qty"].clone() } else { f("qty") };
            mint(h, &material, &qty);
            let said = match data(&r).get("qty") {
                Some(q) if !q.is_null() => q.clone(),
                _ => f("qty"),
            };
            return json!({ "ok": true, "text": "", "material": f("material"), "qty": said });
        }
        if kept_answer(&r) {
            return json!({ "ok": false, "kept": true, "text": WITHDRAW_KEPT_TEXT });
        }
        kept.withdrawals.retain(|x| x.get("rid") != w.get("rid"));
        self.write_kept(h, &kept, key);
        self.shut_by(h, &r);
        json!({ "ok": false, "text": h.refusal_text(err_of(&r)) })
    }

    /// `ensureInStores`: a station's, a craft's or a writ's shortfall put in the Stores first.
    pub fn ensure_in_stores(&mut self, h: &mut dyn ProfHost, inputs: Option<&[Need]>, work: bool) -> Value {
        let (true, Some(inputs)) = (h.carrying(), inputs) else { return json!({ "ok": true, "moved": 0 }) };
        let mut need: Vec<(String, f64)> = Vec::new();
        for i in inputs.iter().filter(|i| i.n > 0.0) {
            match need.iter_mut().find(|x| x.0 == i.key) {
                Some(x) => x.1 += i.n,
                None => need.push((i.key.clone(), i.n)),
            }
        }
        let in_stores = |b: &Self, k: &str| if work { b.stores_workable(k) } else { b.stores_held(k) };
        let key = Self::slot(h);
        for (k, n) in &need {
            let out = self.deposits_out(h, &key).iter().any(|d| d.get("material").and_then(Value::as_str) == Some(k));
            if out && in_stores(self, k) < *n {
                return json!({ "ok": false, "error": "deposit-kept", "material": k });
            }
        }
        for (k, n) in &need {
            let carried = if work { self.carried_workable(h, k) } else { self.carried_usable(h, k) };
            if n - in_stores(self, k) > carried {
                return json!({ "ok": false, "error": "materials-short", "material": k });
            }
        }
        let mut plan: Vec<Value> = Vec::new();
        for (k, n) in &need {
            let mut left = n - in_stores(self, k);
            while left > 0.0 {
                plan.push(json!({
                    "material": k,
                    "qty": jnum(left.min(DEPOSIT_MAX)),
                    "order": if work { "work" } else { "spend" },
                    "counter": work,
                }));
                left -= DEPOSIT_MAX;
            }
        }
        let answers = if plan.is_empty() { Vec::new() } else { self.deposit_many(h, &plan) };
        let mut moved = 0.0;
        for (i, r) in answers.iter().enumerate() {
            if ok_of(r) {
                moved += js_number(plan[i].get("qty"));
            }
        }
        let Some(i) = answers.iter().position(|r| !ok_of(r)) else {
            return json!({ "ok": true, "moved": jnum(moved) });
        };
        let r = &answers[i];
        let kept = r.get("kept") == Some(&Value::Bool(true));
        json!({
            "ok": false,
            "error": if kept { Value::from("deposit-kept") } else { error_or(r, "offline") },
            "material": plan[i]["material"],
            "kept": kept,
            "moved": jnum(moved),
        })
    }

    // ---- crafts, brews and the other station acts ----

    /// src/net/recipeLaw.js `recipeInputs`.
    pub fn recipe_inputs(r: &RecipeView, heartwood: bool, joiner: bool, cracked: bool) -> Vec<Need> {
        let mut inputs: Vec<Need> = r
            .inputs
            .iter()
            .map(|i| Need {
                key: i.key.clone(),
                n: if joiner && r.family.as_deref() == Some("furniture") && i.key.starts_with("plank:") {
                    (i.n / 2.0).ceil()
                } else {
                    i.n
                },
            })
            .collect();
        if heartwood && r.takes_heartwood {
            if let Some(p) = inputs.iter_mut().find(|i| i.key.starts_with("plank:")) {
                p.n -= 1.0;
            }
            inputs.retain(|i| i.n > 0.0);
            inputs.push(Need { key: "wood:heartwood".into(), n: 1.0 });
        }
        if cracked && r.takes_cracked {
            for i in inputs.iter_mut() {
                if Some(i.key.as_str()) == r.gem.as_deref() {
                    i.key = "gem:siege".into();
                }
            }
        }
        inputs
    }
    /// src/net/recipeLaw.js `recipeOpen`.
    pub fn recipe_open(r: &RecipeView, rank: f64, spec100: Option<&Value>) -> bool {
        !r.later
            && rank >= r.rank
            && r.spec.as_ref().is_none_or(|s| spec100.and_then(Value::as_str) == Some(s.as_str()))
    }
    fn pay(h: &mut dyn ProfHost, tag: Option<&str>) -> Value {
        match tag {
            Some(t) => h.pay(t),
            None => json!({ "ok": true, "st": null }),
        }
    }

    /// `craft`: a recipe made at its station - its chain's works first, its shortfall put in, the fee, then the craft
    /// kept and asked; its pieces minted on the answer, once.
    pub fn craft(&mut self, h: &mut dyn ProfHost, recipe: &str, o: &CraftOpts) -> Value {
        if self.craft_busy {
            return fail("prof-busy");
        }
        let key = Self::slot(h);
        let (Some(c), Some(_)) = (h.character(), h.account()) else { return fail("no-session") };
        self.craft_busy = true;
        let r = self.craft_inner(h, recipe, o, &key, c);
        self.craft_busy = false;
        r
    }
    fn craft_inner(&mut self, h: &mut dyn ProfHost, recipe: &str, o: &CraftOpts, key: &str, c: String) -> Value {
        let r0 = h.laws().recipe(recipe);
        let master: Option<Vec<Value>> = o.master.as_array().cloned();
        let inputs = match &r0 {
            None => Vec::new(),
            Some(r) if master.is_some() => Self::recipe_inputs(r, false, false, false),
            Some(r) => {
                let t = self.track(h, r.profession.as_deref().unwrap_or("smithing"));
                let joiner = t.get("specs").and_then(|s| s.get("50")).and_then(Value::as_str) == Some("joiner");
                Self::recipe_inputs(r, o.heartwood, joiner, o.cracked)
            }
        };
        let mut refined: Vec<Value> = Vec::new();
        if let Some(r) = &r0 {
            let t0 = self.track(h, r.profession.as_deref().unwrap_or("smithing"));
            let rank = t0.get("rank").and_then(Value::as_f64).unwrap_or(0.0);
            let spec100 = t0.get("specs").and_then(|s| s.get("100"));
            let needed = inputs.iter().any(|i| self.workable(h, &i.key) < i.n);
            if o.chain && Self::recipe_open(r, rank, spec100) && needed {
                let plan = {
                    let hh: &dyn ProfHost = h;
                    let tracks = self.state.tracks.clone();
                    let book = &*self;
                    hh.laws().chain_plan(&inputs, &|k| book.workable(hh, k), &|p| track_view(&tracks, p), &|k| {
                        stores_room(&book.store(k))
                    })
                };
                for (id, count) in plan.unwrap_or_default() {
                    let tag = if h.has_pay_at(&id) { Some(format!("at:{id}")) } else { None };
                    let s = self.smelt(h, &Value::from(id.clone()), count, false, true, tag.as_deref());
                    if !ok_of(&s) {
                        if matches!(err_of(&s), Some("stores-short" | "stores-gold" | "stores-full")) {
                            self.state.reread = true;
                        }
                        let mut out = obj(vec![
                            ("ok", Value::Bool(false)),
                            ("error", error_or(&s, "offline")),
                            ("material", s.get("material").cloned().unwrap_or(Value::Null)),
                            ("moved", s.get("moved").cloned().unwrap_or_else(|| jnum(0.0))),
                            ("refined", refined_of(&refined)),
                            ("stopped", Value::from(id)),
                        ]);
                        if s.get("elsewhere").is_some_and(js_truthy) {
                            out["elsewhere"] = Value::Bool(true);
                        }
                        return out;
                    }
                    let d = data(&s);
                    let n = |k: &str| {
                        let x = js_number(d.get(k));
                        if x.is_nan() {
                            0.0
                        } else {
                            x
                        }
                    };
                    refined.push(json!({
                        "id": id, "count": jnum(count), "xp": jnum(n("xp")), "made": jnum(n("own") + n("bought") + n("loose")),
                    }));
                }
            }
        }
        let ready = if r0.is_some() { self.ensure_in_stores(h, Some(&inputs), true) } else { json!({ "ok": true }) };
        let moved = |v: &Value| v.get("moved").map_or(0.0, |m| js_number(Some(m)));
        let with_refined = |mut v: Value, refined: &[Value]| {
            if !refined.is_empty() {
                v["refined"] = refined_of(refined);
            }
            v
        };
        if !ok_of(&ready) {
            let v = json!({ "ok": false, "error": error_or(&ready, "materials-short"), "material": ready.get("material"), "moved": jnum(moved(&ready)) });
            return with_refined(v, &refined);
        }
        let lines: Option<Vec<Value>> = master.map(|m| m.into_iter().filter(Value::is_string).collect());
        let (cats, both) = match &lines {
            None => (json!({ "ok": true }), json!({ "ok": true })),
            Some(_) => {
                let catalysts = h.laws().master_catalysts();
                let cats = self.ensure_in_stores(h, Some(&catalysts), false);
                let both = if ok_of(&cats) {
                    let share = |k: &str| inputs.iter().filter(|i| i.key == k).map(|i| i.n).sum::<f64>();
                    let list: Vec<Need> = catalysts
                        .iter()
                        .filter(|k| share(&k.key) > 0.0)
                        .map(|k| Need { key: k.key.clone(), n: k.n + share(&k.key) })
                        .collect();
                    self.ensure_in_stores(h, Some(&list), true)
                } else {
                    json!({ "ok": true })
                };
                (cats, both)
            }
        };
        let all_moved = moved(&ready) + moved(&cats) + moved(&both);
        let fell = if !ok_of(&cats) { &cats } else { &both };
        if !ok_of(fell) {
            let v = json!({ "ok": false, "error": error_or(fell, "materials-short"), "material": fell.get("material"), "moved": jnum(all_moved) });
            return with_refined(v, &refined);
        }
        let paid = Self::pay(h, o.pay.then_some("pay"));
        if !ok_of(&paid) {
            let v = json!({ "ok": false, "error": "station-fee", "text": paid.get("text"), "moved": jnum(all_moved) });
            return with_refined(v, &refined);
        }
        let mut w = obj(vec![
            ("rid", Value::from(h.rid())),
            ("recipe", Value::from(recipe)),
            ("clean", Value::Bool(o.clean)),
            ("name", if o.name.is_string() { o.name.clone() } else { Value::Null }),
            ("character", Value::from(c)),
            ("heartwood", Value::Bool(o.heartwood)),
        ]);
        if let Some(st) = paid.get("st").filter(|s| js_truthy(s)) {
            w["st"] = st.clone();
        }
        if let Some(l) = &lines {
            w["master"] = Value::Array(l.clone());
        }
        w["fee"] = jnum(safe_int(Some(&o.fee)).filter(|f| *f > 0.0).unwrap_or(0.0));
        if int_field(Some(&o.dye)).is_some() {
            w["dye"] = o.dye.clone();
        }
        if safe_int(Some(&o.seat)).is_some_and(|s| s >= 0.0) {
            w["seat"] = o.seat.clone();
        }
        if o.cracked {
            w["cracked"] = Value::Bool(true);
        }
        let mut kept = self.kept_of(h, key);
        kept.crafts.push(w.clone());
        self.write_kept(h, &kept, key);
        let res = self.craft_one(h, &w, key);
        with_refined(res, &refined)
    }
    /// `pendingCrafts`.
    pub fn pending_crafts(&self, h: &dyn ProfHost) -> usize {
        self.kept_of(h, &Self::slot(h)).crafts.len()
    }
    /// `brew`: one of DFU's potions brewed from the Stores, kept as a craft is.
    pub fn brew(
        &mut self,
        h: &mut dyn ProfHost,
        potion: &str,
        keys: &Value,
        fee: &Value,
        seat: &Value,
        pay: bool,
    ) -> Value {
        if self.craft_busy {
            return fail("prof-busy");
        }
        let key = Self::slot(h);
        let (Some(c), Some(_)) = (h.character(), h.account()) else { return fail("no-session") };
        self.craft_busy = true;
        let spends = h.laws().brew_spends(potion, &arr(Some(keys)));
        let ready = self.ensure_in_stores(h, spends.as_deref(), true);
        let out = if !ok_of(&ready) {
            json!({ "ok": false, "error": error_or(&ready, "materials-short"), "material": ready.get("material"), "moved": ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0)) })
        } else {
            let paid = Self::pay(h, pay.then_some("pay"));
            if !ok_of(&paid) {
                json!({ "ok": false, "error": "station-fee", "text": paid.get("text"), "moved": ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0)) })
            } else {
                let mut w = obj(vec![
                    ("rid", Value::from(h.rid())),
                    ("brew", Value::Bool(true)),
                    ("recipe", Value::from(potion)),
                    ("keys", Value::Array(arr(Some(keys)))),
                    ("character", Value::from(c)),
                    ("fee", jnum(safe_int(Some(fee)).filter(|f| *f > 0.0).unwrap_or(0.0))),
                ]);
                if safe_int(Some(seat)).is_some_and(|s| s > -1.0) {
                    w["seat"] = seat.clone();
                }
                if let Some(st) = paid.get("st").filter(|s| js_truthy(s)) {
                    w["st"] = st.clone();
                }
                let mut kept = self.kept_of(h, &key);
                kept.crafts.push(w.clone());
                self.write_kept(h, &kept, &key);
                self.craft_one(h, &w, &key)
            }
        };
        self.craft_busy = false;
        out
    }
    fn craft_one(&mut self, h: &mut dyn ProfHost, w: &Value, key: &str) -> Value {
        let st = w.get("st").filter(|s| s.is_object()).cloned().unwrap_or(Value::Null);
        let f = |k: &str| w.get(k).cloned().unwrap_or(Value::Null);
        let dye = if int_field(w.get("dye")).is_some() { f("dye") } else { Value::Null };
        let seat = if safe_int(w.get("seat")).is_some() { f("seat") } else { Value::Null };
        let (method, args) = if w.get("brew") == Some(&Value::Bool(true)) {
            ("brew", vec![f("character"), f("recipe"), f("keys"), f("rid"), seat, st.clone()])
        } else if w.get("master").is_some_and(Value::is_array) {
            ("master", vec![f("character"), f("recipe"), f("master"), f("name"), f("rid"), dye, st.clone()])
        } else {
            let t = |k: &str| Value::Bool(w.get(k) == Some(&Value::Bool(true)));
            (
                "craft",
                vec![
                    f("character"),
                    f("recipe"),
                    f("clean"),
                    f("name"),
                    f("rid"),
                    t("heartwood"),
                    dye,
                    seat,
                    t("cracked"),
                    st.clone(),
                ],
            )
        };
        let r = self.door_ask(h, key, method, args);
        if !kept_answer(&r) && key == Self::slot(h) {
            Self::station_back(h, &st, &r);
        }
        if key != Self::slot(h) {
            return json!({ "ok": false, "error": "elsewhere", "kept": true });
        }
        let mut kept = self.kept_of(h, key);
        let rid = w.get("rid");
        let brew = w.get("brew") == Some(&Value::Bool(true));
        if ok_of(&r) {
            let had = kept.crafts.iter().any(|x| x.get("rid") == rid);
            kept.crafts.retain(|x| x.get("rid") != rid);
            self.write_kept(h, &kept, key);
            for s in arr(data(&r).get("stores")) {
                self.apply_store(Some(&s));
            }
            self.apply_track(data(&r).get("track"));
            let view = w.get("recipe").and_then(Value::as_str).and_then(|id| h.laws().recipe(id));
            if brew {
                self.note_made(2, &f("recipe"));
            } else if w.get("master").is_some_and(Value::is_array) {
                let today = js_number(data(&r).get("day")) == h.laws().master_day_of(h.now() / 1000.0);
                self.state.master_made = Some(self.state.master_made == Some(true) || today);
                self.state.master_last = data(&r).clone();
            } else if !view.as_ref().is_some_and(|v| v.counter_made)
                || data(&r).get("firstPaid") == Some(&Value::Bool(true))
            {
                self.note_made(0, &f("recipe"));
            }
            let made = if brew { None } else { view.as_ref() };
            if brew || made.is_some_and(|m| m.kind.as_deref() == Some("dish") || m.product.as_deref() == Some("kit")) {
                self.writ_cache.clear();
                self.writ_gen += 1;
            }
            if had {
                h.made_answered(data(&r));
            }
            if !had {
                return json!({ "ok": true, "data": data(&r), "elsewhere": true });
            }
            h.mint_craft(data(&r), w);
            if !brew && view.as_ref().and_then(|v| v.kind.as_deref()) != Some("dish") {
                h.note_act("piece-crafted");
            }
            return json!({ "ok": true, "data": data(&r) });
        }
        if kept_answer(&r) {
            return json!({ "ok": false, "error": error_or(&r, "offline"), "kept": true });
        }
        kept.crafts.retain(|x| x.get("rid") != rid);
        self.write_kept(h, &kept, key);
        if err_of(&r) == Some("prof-master-day") {
            self.state.master_made = Some(true);
        }
        self.shut_by(h, &r);
        json!({ "ok": false, "error": error_or(&r, "server") })
    }

    /// The shape every id-kept station act shares (disenchant, temper, reforge): the fee once an id, one ask, the
    /// station's word asked back on a refusal, the id let go on a final answer.
    fn station_act(
        &mut self,
        h: &mut dyn ProfHost,
        key: &str,
        origin: &str,
        pay: bool,
        once: bool,
        call: &StationCall<'_>,
    ) -> Result<Value, Value> {
        let i = self.id_for(h, key, PROF_QUEUE_MS);
        if !js_truthy(&self.ids[i].1.st) {
            let paid = Self::pay(h, pay.then_some("pay"));
            if !ok_of(&paid) {
                return Err(json!({ "ok": false, "error": "station-fee", "text": paid.get("text") }));
            }
            self.ids[i].1.st = paid.get("st").cloned().unwrap_or(Value::Null);
        }
        let (id, st) = (self.ids[i].1.id.clone(), self.ids[i].1.st.clone());
        let (method, args) = call(&id, &st);
        let r = if once {
            if origin == Self::slot(h) {
                h.door(method, args).unwrap_or_else(|| fail("offline"))
            } else {
                elsewhere()
            }
        } else {
            let k = Self::slot(h);
            let o = origin.to_string();
            self.ask(h, &k, &mut |_, h| {
                if o == Self::slot(h) {
                    h.door(method, args.clone())
                } else {
                    Some(elsewhere())
                }
            })
        };
        Self::station_back(h, &st, &r);
        if !kept_answer(&r) && err_of(&r) != Some("elsewhere") {
            self.forget_id(key);
        }
        Ok(r)
    }
    /// `disenchant`: a crafted piece into Arcane Essence.
    pub fn disenchant(&mut self, h: &mut dyn ProfHost, provenance: &Value, realm: &Value, pay: bool) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let origin = Self::slot(h);
        let key = format!("disenchant|{origin}|{}", super::ground::js_string(provenance));
        let (p, re) = (provenance.clone(), realm.clone());
        let once = js_truthy(realm);
        let r = self.station_act(h, &key, &origin, pay, once, &|id, st| {
            ("disenchant", vec![Value::from(c.clone()), p.clone(), Value::from(id), re.clone(), st.clone()])
        });
        let r = match r {
            Ok(r) => r,
            Err(fee) => return fee,
        };
        if origin != Self::slot(h) {
            return with(&r, "elsewhere", Value::Bool(true));
        }
        if ok_of(&r) {
            self.apply_store(data(&r).get("store"));
            self.apply_track(data(&r).get("track"));
        } else {
            self.shut_by(h, &r);
        }
        r
    }
    /// `temper`: a piece a quality step better, half its main input from the Stores.
    pub fn temper(
        &mut self,
        h: &mut dyn ProfHost,
        recipe: &str,
        quality: &Value,
        provenance: &Value,
        pay: bool,
    ) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let origin = Self::slot(h);
        let prov = if provenance.is_null() { String::new() } else { super::ground::js_string(provenance) };
        let key = format!("temper|{origin}|{recipe}|{}|{prov}", super::ground::js_string(quality));
        self.id_for(h, &key, PROF_QUEUE_MS);
        let r0 = h.laws().recipe(recipe);
        let cost = r0
            .filter(|r| r.temperable)
            .and_then(|r| r.inputs.first().map(|i| Need { key: i.key.clone(), n: (i.n / 2.0).ceil() }));
        let ready = match cost {
            Some(c) => self.ensure_in_stores(h, Some(&[c]), true),
            None => json!({ "ok": true }),
        };
        if !ok_of(&ready) {
            self.forget_id(&key);
            return json!({ "ok": false, "error": error_or(&ready, "materials-short"), "material": ready.get("material"), "moved": ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0)) });
        }
        let (rc, q, p) = (Value::from(recipe), quality.clone(), provenance.clone());
        let moved = ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0));
        let r = self.station_act(h, &key, &origin, pay, false, &|id, st| {
            ("temper", vec![Value::from(c.clone()), rc.clone(), q.clone(), p.clone(), Value::from(id), st.clone()])
        });
        let r = match r {
            Ok(r) => r,
            Err(mut fee) => {
                fee["moved"] = moved;
                return fee;
            }
        };
        if origin != Self::slot(h) {
            return with(&r, "elsewhere", Value::Bool(true));
        }
        if ok_of(&r) {
            for s in arr(data(&r).get("stores")) {
                self.apply_store(Some(&s));
            }
            self.apply_track(data(&r).get("track"));
        } else {
            self.shut_by(h, &r);
        }
        r
    }
    /// `reforge`: an Enchanter's reforge with Essence.
    pub fn reforge(&mut self, h: &mut dyn ProfHost, tier: &Value, count: &Value, pay: bool) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let origin = Self::slot(h);
        let key = format!("reforge|{origin}|{}|{}", super::ground::js_string(tier), super::ground::js_string(count));
        let (t, n) = (tier.clone(), count.clone());
        let r = self.station_act(h, &key, &origin, pay, false, &|id, st| {
            ("reforge", vec![Value::from(c.clone()), t.clone(), Value::from(id), n.clone(), st.clone()])
        });
        let r = match r {
            Ok(r) => r,
            Err(fee) => return fee,
        };
        if origin != Self::slot(h) {
            return with(&r, "elsewhere", Value::Bool(true));
        }
        if ok_of(&r) {
            self.apply_store(data(&r).get("store"));
            self.apply_track(data(&r).get("track"));
        } else {
            self.shut_by(h, &r);
        }
        r
    }
    /// `stock`: a counter's good bought into the Stores for Marks.
    pub fn stock(&mut self, h: &mut dyn ProfHost, material: &Value, qty: &Value) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let owner = Self::slot(h);
        let key = format!("stock|{owner}|{}|{}", super::ground::js_string(material), super::ground::js_string(qty));
        let i = self.id_for(h, &key, PROF_QUEUE_MS);
        let id = self.ids[i].1.id.clone();
        let k = Self::slot(h);
        let r = self.door_ask(h, &k, "stock", vec![Value::from(c), material.clone(), qty.clone(), Value::from(id)]);
        if !kept_answer(&r) {
            self.forget_id(&key);
        }
        if owner != Self::slot(h) {
            return elsewhere();
        }
        if ok_of(&r) {
            self.apply_store(data(&r).get("store"));
            if let Some(b) = safe_int(data(&r).get("balance")) {
                self.state.marks = Some(b);
            }
        } else {
            self.shut_by(h, &r);
        }
        r
    }

    // ---- Court writs ----

    /// `forgetWrits`.
    pub fn forget_writs(&mut self) {
        self.writ_cache.clear();
        self.writ_gen += 1;
    }
    /// `writs`: a region's Court writs through a minute's cache. `{ data, error, stale }`.
    pub fn writs(&mut self, h: &mut dyn ProfHost, region: &Value, force: bool) -> Value {
        let c = h.character();
        let owner = Self::slot(h);
        let wk = format!("{owner}|{}", super::ground::js_string(region));
        let now = h.now();
        let hit = self.writ_cache.iter().find(|e| e.0 == wk).map(|e| (e.1.at, e.1.data.clone(), e.1.error.clone()));
        if let Some((at, d, e)) = &hit {
            if !force && now - at < PROF_WRITS_CACHE_MS {
                return json!({ "data": d, "error": e, "stale": false });
            }
        }
        let g = self.writ_gen;
        let r = match c {
            Some(c) => {
                let k = Self::slot(h);
                self.door_ask(h, &k, "writs", vec![Value::from(c), region.clone()])
            }
            None => fail("prof-character"),
        };
        if owner != Self::slot(h) {
            return json!({ "data": null, "error": "elsewhere", "stale": true });
        }
        if g != self.writ_gen {
            return self.writs(h, region, true);
        }
        let set = |b: &mut Self, at: f64, d: Value, e: Value| {
            let hit = WritHit { at, data: d, error: e };
            match b.writ_cache.iter_mut().find(|x| x.0 == wk) {
                Some(x) => x.1 = hit,
                None => b.writ_cache.push((wk.clone(), hit)),
            }
        };
        if ok_of(&r) {
            set(self, h.now(), data(&r).clone(), Value::Null);
            if let Some(t) = data(&r).get("today").filter(|t| js_truthy(t)) {
                self.state.writs_today = int_of(t.get("filled"));
                self.state.writs_max = int_of(t.get("max"));
            }
            return json!({ "data": data(&r), "error": null, "stale": false });
        }
        self.shut_by(h, &r);
        let e = error_or(&r, "offline");
        if let Some((_, d, _)) = hit.filter(|x| js_truthy(&x.1)) {
            return json!({ "data": d, "error": e, "stale": true });
        }
        set(self, h.now() - PROF_WRITS_CACHE_MS + PROF_REFRESH_BACKOFF_MS, Value::Null, e.clone());
        json!({ "data": null, "error": e, "stale": false })
    }
    /// `deliver`: a Court writ filled from the Stores (`card` the writ as the board showed it).
    pub fn deliver(&mut self, h: &mut dyn ProfHost, writ_id: &Value, region: &Value, card: &Value) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let owner = Self::slot(h);
        let key = format!("deliver|{owner}|{}", super::ground::js_string(writ_id));
        let i = self.id_for(h, &key, f64::INFINITY);
        let id = self.ids[i].1.id.clone();
        let wk = format!("{}|{}", Self::slot(h), super::ground::js_string(region));
        let listed = self.writ_cache.iter().find(|e| e.0 == wk).and_then(|e| {
            e.1.data
                .get("writs")
                .and_then(Value::as_array)
                .and_then(|l| l.iter().find(|x| x.get("id") == Some(writ_id)).cloned())
        });
        let card_ok =
            card.get("material").is_some_and(Value::is_string) && safe_int(card.get("qty")).is_some_and(|q| q > 0.0);
        let asked = listed.or_else(|| card_ok.then(|| card.clone()));
        let ready = match &asked {
            Some(a) => {
                let need = a
                    .get("material")
                    .and_then(Value::as_str)
                    .map(|k| Need { key: k.into(), n: js_number(a.get("qty")) });
                self.ensure_in_stores(h, Some(&need.into_iter().collect::<Vec<_>>()), false)
            }
            None => json!({ "ok": true }),
        };
        if !ok_of(&ready) {
            return json!({ "ok": false, "error": error_or(&ready, "materials-short"), "moved": ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0)) });
        }
        let k = Self::slot(h);
        let r = self.door_ask(h, &k, "deliver", vec![Value::from(c), writ_id.clone(), Value::from(id)]);
        if !kept_answer(&r) {
            self.forget_id(&key);
        }
        if owner != Self::slot(h) {
            return elsewhere();
        }
        let wk = format!("{}|{}", Self::slot(h), super::ground::js_string(region));
        if ok_of(&r) {
            self.apply_store(data(&r).get("store"));
            self.apply_track(data(&r).get("track"));
            let today = data(&r).get("today").filter(|t| js_truthy(t)).cloned();
            if let Some(t) = &today {
                self.state.writs_today = int_of(t.get("filled"));
                self.state.writs_max = int_of(t.get("max"));
            }
            if let Some(e) = self.writ_cache.iter_mut().find(|e| e.0 == wk).filter(|e| js_truthy(&e.1.data)) {
                let mut d = e.1.data.as_object().cloned().unwrap_or_default();
                let writs: Vec<Value> = arr(d.get("writs"))
                    .into_iter()
                    .map(|w| if w.get("id") == Some(writ_id) { with(&w, "state", Value::from("mine")) } else { w })
                    .collect();
                d.insert("writs".into(), Value::Array(writs));
                let t = match data(&r).get("today") {
                    Some(t) if !t.is_null() => t.clone(),
                    _ => d.get("today").cloned().unwrap_or(Value::Null),
                };
                d.insert("today".into(), t);
                e.1.data = Value::Object(d);
            }
        } else {
            self.shut_by(h, &r);
            if err_of(&r) == Some("writ-taken") {
                self.writ_cache.retain(|e| e.0 != wk);
            }
        }
        r
    }
    /// `craftDeliver`: a crafting writ filled.
    pub fn craft_deliver(&mut self, h: &mut dyn ProfHost, writ_id: &Value, pieces: &Value, realm: &Value) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let origin = Self::slot(h);
        let key = format!("craft|{origin}|{}", super::ground::js_string(writ_id));
        let i = self.id_for(h, &key, PROF_QUEUE_MS);
        let id = self.ids[i].1.id.clone();
        let r = if origin == Self::slot(h) {
            h.door("craftWrit", vec![Value::from(c), writ_id.clone(), Value::from(id), realm.clone(), pieces.clone()])
                .unwrap_or_else(|| fail("offline"))
        } else {
            elsewhere()
        };
        if !kept_answer(&r) && err_of(&r) != Some("elsewhere") {
            self.forget_id(&key);
        }
        if origin != Self::slot(h) {
            return with(&r, "elsewhere", Value::Bool(true));
        }
        if ok_of(&r) {
            self.apply_track(data(&r).get("track"));
            let prefix = format!("{}|", Self::slot(h));
            for e in self.writ_cache.iter_mut().filter(|e| e.0.starts_with(&prefix)) {
                let Some(crafts) = e.1.data.get("crafts").filter(|c| js_truthy(c)).cloned() else { continue };
                let writs: Vec<Value> = arr(crafts.get("writs"))
                    .into_iter()
                    .map(|w| if w.get("id") == Some(writ_id) { with(&w, "state", Value::from("mine")) } else { w })
                    .collect();
                let today = match data(&r).get("today") {
                    Some(t) if !t.is_null() => t.clone(),
                    _ => crafts.get("today").cloned().unwrap_or(Value::Null),
                };
                e.1.data["crafts"] = json!({ "writs": writs, "today": today });
            }
            self.writ_gen += 1;
        } else {
            self.shut_by(h, &r);
            if err_of(&r) == Some("seq") {
                self.state.reread = true;
                self.writ_gen += 1;
            }
        }
        r
    }

    // ---- a work at a station ----

    /// `smelt`: a work `count` times. `stay` keeps what it made in the Stores (a chain's); `pay` the payer's tag.
    pub fn smelt(
        &mut self,
        h: &mut dyn ProfHost,
        recipe: &Value,
        count: f64,
        clean: bool,
        stay: bool,
        pay: Option<&str>,
    ) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let owner = Self::slot(h);
        let key = format!(
            "{}|{owner}|{}|{}",
            if stay { "chain" } else { "smelt" },
            super::ground::js_string(recipe),
            num_str(count)
        );
        let i = self.id_for(h, &key, PROF_QUEUE_MS);
        let id = self.ids[i].1.id.clone();
        let work = recipe.as_str().and_then(smelt_recipe);
        let embers = work_embers(work, count);
        let pack = if h.carrying() { h.carry_embers() } else { None };
        if embers > 0.0 {
            if let Some(have) = pack.filter(|have| *have < embers) {
                return json!({ "ok": false, "error": "embers", "need": jnum(embers), "have": jnum(have) });
            }
        }
        let ready = match work {
            Some(w) => {
                let needs: Vec<Need> = w.inputs.iter().map(|i| Need { key: i.key.clone(), n: i.n * count }).collect();
                self.ensure_in_stores(h, Some(&needs), true)
            }
            None => json!({ "ok": true }),
        };
        let moved = || ready.get("moved").cloned().unwrap_or_else(|| jnum(0.0));
        if !ok_of(&ready) {
            return json!({ "ok": false, "error": error_or(&ready, "materials-short"), "material": ready.get("material"), "moved": moved() });
        }
        let took = if embers > 0.0 && pack.is_some() { Some(h.carry_embers_take(embers)) } else { None };
        if let Some((taken, token)) = took {
            if taken < embers {
                h.carry_embers_back(token);
                return json!({ "ok": false, "error": "embers", "need": jnum(embers), "have": jnum(h.carry_embers().unwrap_or(0.0)) });
            }
        }
        if !js_truthy(&self.ids[i].1.st) {
            let paid = Self::pay(h, pay);
            if !ok_of(&paid) {
                if let Some((_, token)) = took {
                    h.carry_embers_back(token);
                }
                return json!({ "ok": false, "error": "station-fee", "text": paid.get("text"), "moved": moved() });
            }
            let st = paid.get("st").cloned().unwrap_or(Value::Null);
            if let Some(e) = self.ids.iter_mut().find(|e| e.0 == key) {
                e.1.st = st;
            }
        }
        let st = self.id_of(&key).map_or(Value::Null, |e| e.st.clone());
        let args = vec![Value::from(c), recipe.clone(), jnum(count), Value::from(id), Value::Bool(clean), st.clone()];
        let k = Self::slot(h);
        let mut r = self.door_ask(h, &k, "smelt", args);
        if !ok_of(&r) {
            if let Some((_, token)) = took {
                h.carry_embers_back(token);
            }
        }
        Self::station_back(h, &st, &r);
        if !kept_answer(&r) {
            self.forget_id(&key);
        }
        if owner != Self::slot(h) {
            return elsewhere();
        }
        if ok_of(&r) {
            for s in arr(data(&r).get("stores")) {
                self.apply_store(Some(&s));
            }
            self.apply_track(data(&r).get("track"));
            self.note_made(1, recipe);
        } else {
            self.shut_by(h, &r);
        }
        if let (true, true, Some(w), false) = (ok_of(&r), h.carrying(), work, stay) {
            let d = data(&r);
            let n = |k: &str| {
                let x = js_number(d.get(k));
                if x.is_nan() {
                    0.0
                } else {
                    x
                }
            };
            let total = n("own") + n("bought") + n("loose");
            let put = self.carry_out(h, &w.out, total);
            if let Some(Value::Object(d)) = r.get_mut("data") {
                d.insert("put".into(), put);
            }
        }
        r
    }
    fn carry_out(&mut self, h: &mut dyn ProfHost, material: &str, n: f64) -> Value {
        let (mut bag, mut pack, mut stored, mut coming) = (0.0, 0.0, n, 0.0);
        let mut why: Value = Value::Null;
        let mut text: Option<Value> = None;
        let mut left = n;
        while left > 0.0 {
            let fit = left.min(h.carry_room(material).max(0.0)).min(WITHDRAW_MAX);
            if fit.is_nan() || fit <= 0.0 {
                why = Value::from("room");
                break;
            }
            let mut acc = (0.0, 0.0, 0.0);
            let r = self.withdraw_with(h, &Value::from(material), &jnum(fit), &mut |h, k, q| {
                let k = k.as_str().unwrap_or_default().to_string();
                let q = js_number(Some(q));
                let got = match h.carry_give(&k, q) {
                    Some(g) => g,
                    None => {
                        let m = h.carry_mint(&k, q);
                        json!({ "bag": m.get("bag"), "pack": m.get("pack"), "over": 0 })
                    }
                };
                acc.0 += js_number(got.get("bag"));
                acc.1 += js_number(got.get("pack")) + int_of(got.get("over"));
                acc.2 += q;
            });
            bag += acc.0;
            pack += acc.1;
            stored -= acc.2;
            if r.get("kept").is_some_and(js_truthy) {
                coming += fit;
                stored -= fit;
                why = Value::from("kept");
                break;
            }
            if !ok_of(&r) {
                let busy = r.get("busy").is_some_and(js_truthy);
                why = Value::from(if busy { "busy" } else { "refused" });
                if !busy {
                    if let Some(t) = r.get("text").filter(|t| t.as_str().is_some_and(|s| !s.is_empty())) {
                        text = Some(t.clone());
                    }
                }
                break;
            }
            left -= fit;
        }
        if stored.is_nan() || stored <= 0.0 {
            why = Value::Null;
            text = None;
        }
        let mut out =
            json!({ "bag": jnum(bag), "pack": jnum(pack), "stored": jnum(stored), "coming": jnum(coming), "why": why });
        if let Some(t) = text {
            out["text"] = t;
        }
        out
    }

    // ---- a specialisation ----

    /// `choose`: a choice at 50 or 100, asked with the choice this client sees standing. `shown_trial` what the page
    /// offered (free or paid), where it said.
    pub fn choose(
        &mut self,
        h: &mut dyn ProfHost,
        profession: &str,
        rank: f64,
        spec: &Value,
        shown_trial: Option<bool>,
    ) -> Value {
        let Some(c) = h.character() else { return fail("prof-character") };
        let tr = self.track(h, profession);
        let rk = num_str(rank);
        let from = tr.get("specs").and_then(|s| s.get(&rk)).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
        let trial = js_truthy(&from) && shown_trial.unwrap_or_else(|| spec_trial_shown(&tr, &rk, h.now() / 1000.0));
        let profession = track_of(profession).to_string();
        let owner = Self::slot(h);
        let from_s = if from.is_null() { String::new() } else { super::ground::js_string(&from) };
        let key = format!(
            "spec|{owner}|{profession}|{rk}|{}|{from_s}|{}",
            super::ground::js_string(spec),
            if trial { "t" } else { "" }
        );
        let i = self.id_for(h, &key, PROF_QUEUE_MS);
        let id = self.ids[i].1.id.clone();
        let args = vec![
            Value::from(c),
            Value::from(profession.clone()),
            jnum(rank),
            spec.clone(),
            from,
            Value::from(id),
            Value::Bool(trial),
        ];
        let k = Self::slot(h);
        let r = self.door_ask(h, &k, "spec", args);
        if !kept_answer(&r) {
            self.forget_id(&key);
        }
        if owner != Self::slot(h) {
            return elsewhere();
        }
        if ok_of(&r) {
            self.apply_track(data(&r).get("track"));
            let prefix = format!("spec|{owner}|{profession}|{rk}|");
            self.ids.retain(|e| e.0 == key || !e.0.starts_with(&prefix));
        } else {
            self.shut_by(h, &r);
            if matches!(err_of(&r), Some("prof-spec-stale" | "prof-spec-taken" | "prof-trial-over")) {
                self.refresh(h, true);
            }
        }
        r
    }

    // ---- a kept harvest's ask ----

    fn send(&mut self, h: &mut dyn ProfHost, hv: &Value, key: &str) -> Value {
        if key != Self::slot(h) {
            return json!({ "ok": false, "error": "elsewhere", "kept": true });
        }
        let f = |k: &str| hv.get(k).cloned().unwrap_or(Value::Null);
        let mut body = obj(vec![
            ("character", f("character")),
            ("node", f("node")),
            ("kind", f("kind")),
            ("climate", f("climate")),
            ("region", f("region")),
            ("act", f("act")),
            ("at", f("at")),
            ("rid", f("rid")),
        ]);
        if hv.get("jungle") == Some(&Value::Bool(true)) {
            body["jungle"] = Value::Bool(true);
        }
        if let Some(foe) = hv.get("foe") {
            body["foe"] = foe.clone();
        }
        if let Some(w) = hv.get("watch").filter(|w| w.is_string()) {
            body["watch"] = w.clone();
        }
        let carried = hv.get("carry") == Some(&Value::Bool(true));
        if carried {
            body["carry"] = Value::Bool(true);
            body["butcheryStores"] = Value::Bool(true);
            if let Value::Object(extra) = self.held_body(h, hv) {
                for (k, v) in extra {
                    body[k.as_str()] = v;
                }
            }
        }
        let r = h.door("harvest", vec![body]).unwrap_or_else(|| fail("offline"));
        let here = key == Self::slot(h);
        let rid = f("rid");
        if ok_of(&r) && !here && carried {
            return json!({ "ok": false, "error": "elsewhere", "kept": true, "elsewhere": true });
        }
        if ok_of(&r) && !here {
            self.drop_harvest(h, &rid, key);
            return json!({ "ok": true, "data": data(&r), "elsewhere": true });
        }
        if ok_of(&r) {
            let had = self.kept_of(h, key).harvests.iter().any(|x| x.get("rid") == Some(&rid));
            self.drop_harvest(h, &rid, key);
            let mut d = data(&r).clone();
            if d.get("carry") == Some(&Value::Bool(true)) {
                self.apply_carried_row(d.get("carried"));
                self.apply_carried_row(d.get("gemCarried"));
                self.apply_carried_row(d.get("extraCarried"));
                if had && h.carrying() {
                    h.made_answered(&d);
                    let put = Self::mint_harvest(h, &d);
                    d["put"] = put;
                }
            }
            let nk = Value::from(format!("{}|{}", js_str_or_undef(hv.get("node")), js_str_or_undef(hv.get("kind"))));
            if !self.state.taken.contains(&nk) {
                self.state.taken.push(nk);
            }
            self.stale_ground(&f("node"));
            self.apply_store(d.get("store"));
            self.apply_store(d.get("gemStore"));
            self.apply_store(d.get("extraStore"));
            self.apply_hunt(d.get("hunt"));
            self.apply_hauls(d.get("hauls"));
            self.apply_track(d.get("track"));
            if let (Some(p), Some(n)) = (d.get("track").and_then(|t| t.get("profession")), safe_int(d.get("today"))) {
                if d.get("track").is_some_and(js_truthy) {
                    self.state.today.insert(super::ground::js_string(p), jnum(n));
                }
            }
            return json!({ "ok": true, "data": d });
        }
        let seat_held =
            carried && err_of(&r).is_some_and(|e| SEAT_REFUSALS.contains(&e)) && int_of(hv.get("tries")) > 0.0;
        if kept_answer(&r) || matches!(err_of(&r), Some("prof-rate" | "progress-play")) || seat_held {
            let mut kept = self.kept_of(h, key);
            if let Some(k) = kept.harvests.iter_mut().find(|x| x.get("rid") == Some(&rid)) {
                let tries = int_of(k.get("tries")) + 1.0;
                let wait = if seat_held {
                    PROF_SEAT_RETRY_MS
                } else {
                    PROF_PUMP_MS[((tries - 1.0).max(0.0) as usize).min(PROF_PUMP_MS.len() - 1)]
                };
                k["tries"] = jnum(tries);
                k["nextAt"] = jnum(h.now() + wait);
                self.write_kept(h, &kept, key);
            }
            return json!({ "ok": false, "error": error_or(&r, "offline"), "kept": true });
        }
        self.drop_harvest(h, &rid, key);
        if !here {
            return json!({ "ok": false, "error": error_or(&r, "server"), "elsewhere": true });
        }
        self.shut_by(h, &r);
        if err_of(&r) == Some("node-taken") {
            let nk = Value::from(format!("{}|{}", js_str_or_undef(hv.get("node")), js_str_or_undef(hv.get("kind"))));
            if !self.state.taken.contains(&nk) {
                self.state.taken.push(nk);
            }
        }
        if matches!(err_of(&r), Some("stores-full" | "carried-full")) {
            self.state.reread = true;
        }
        if err_of(&r) == Some("prof-deep-cap") {
            self.state.closed.insert("deep".into(), jnum(day_of(h.now())));
        }
        self.stale_ground(&f("node"));
        if err_of(&r) == Some("prof-hunt-high") {
            let caps = self
                .state
                .caps
                .get("highHides")
                .filter(|v| !v.is_null())
                .map_or(HIGH_HIDES_PER_DAY, |v| js_number(Some(v)));
            self.state.hunt_high = self.state.hunt_high.max(caps);
        }
        json!({ "ok": false, "error": error_or(&r, "server") })
    }
    fn held_body(&self, h: &dyn ProfHost, hv: &Value) -> Value {
        match hv.get("material").filter(|m| m.is_string()) {
            Some(m) if h.carrying() => json!({
                "held": jnum(self.held_now(h, m, hv.get("rid"), false)),
                "heldKey": m,
                "seen": jnum(self.seen_now(m)),
            }),
            _ => match safe_int(hv.get("held")) {
                Some(n) => json!({ "held": jnum(n) }),
                None => json!({}),
            },
        }
    }
    fn mint_harvest(h: &mut dyn ProfHost, d: &Value) -> Value {
        let (mut bag, mut pack, mut over, mut left) = (0.0, 0.0, 0.0, 0.0);
        let mut lost: Vec<Value> = Vec::new();
        let mut add = |h: &mut dyn ProfHost, k: Option<&Value>, n: f64| {
            let Some(k) = k.and_then(Value::as_str) else { return };
            if n.is_nan() || n <= 0.0 {
                return;
            }
            let got = h.carry_give(k, n).unwrap_or_else(|| h.carry_mint(k, n));
            let g = |f: &str| int_of(got.get(f));
            let l = f64::max(0.0, n - g("bag") - g("pack") - g("over"));
            bag += g("bag");
            pack += g("pack");
            over += g("over");
            if l > 0.0 {
                left += l;
                lost.push(json!({ "key": k, "n": jnum(l) }));
            }
        };
        let or0 = |x: f64| if x.is_nan() { 0.0 } else { x };
        add(h, d.get("material"), or0(js_number(d.get("qty"))));
        if d.get("gem").is_some_and(js_truthy) {
            add(h, d.get("gem"), 1.0);
        }
        if d.get("extra").is_some_and(js_truthy) && !extra_stored(d) {
            let q = js_number(d.get("extraQty"));
            add(h, d.get("extra"), if q.is_nan() || q == 0.0 { 1.0 } else { q });
        }
        json!({ "bag": jnum(bag), "pack": jnum(pack), "over": jnum(over), "left": jnum(left), "lost": lost })
    }
    fn drop_harvest(&mut self, h: &mut dyn ProfHost, rid: &Value, key: &str) {
        let mut kept = self.kept_of(h, key);
        kept.harvests.retain(|x| x.get("rid") != Some(rid));
        self.write_kept(h, &kept, key);
    }

    /// The state as the conformance fixture writes it (Maps as objects, Sets as arrays).
    pub fn state_json(&self) -> Value {
        let s = &self.state;
        json!({
            "open": s.open,
            "day": s.day.map(jnum),
            "character": s.character,
            "account": s.account,
            "readAt": if s.read_at.is_finite() { jnum(s.read_at) } else { Value::Null },
            "tracks": s.tracks,
            "today": s.today,
            "taken": s.taken,
            "stores": s.stores,
            "carried": s.carried,
            "silver": s.silver,
            "writs": { "today": jnum(s.writs_today), "max": jnum(s.writs_max) },
            "caps": s.caps,
            "made": s.made.as_ref().map(|m| json!({ "crafts": m[0], "works": m[1], "brews": m[2] })),
            "master": { "made": s.master_made, "last": s.master_last },
            "marks": s.marks.map(jnum),
            "hunt": { "hides": jnum(s.hunt_hides), "high": jnum(s.hunt_high) },
            "hauls": jnum(s.hauls),
            "reread": s.reread,
            "closed": s.closed,
            "stations": s.stations,
        })
    }
}

/// `${v}` of a field that may be missing (`undefined`).
fn js_str_or_undef(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), super::ground::js_string)
}
/// src/net/chainLaw.js `storesRoom`: what one material's Stores can still take, every origin counted.
pub fn stores_room(s: &Value) -> f64 {
    let f = |k: &str| match s.get(k) {
        None | Some(Value::Null) => 0.0,
        v => int_of(v),
    };
    f64::max(0.0, STORES_MAX - f("own") - f("bought") - f("gold") - f(LOOSE_ORIGIN))
}
fn track_view(tracks: &Map<String, Value>, p: &str) -> Value {
    let p = track_of(p);
    tracks.get(p).cloned().unwrap_or_else(
        || json!({ "profession": p, "xp": 0, "rank": 0, "specs": { "50": null, "100": null }, "respec": null }),
    )
}

/// A craft's options (`book.craft`'s second argument).
#[derive(Clone, Debug)]
pub struct CraftOpts {
    pub clean: bool,
    pub name: Value,
    pub heartwood: bool,
    pub fee: Value,
    pub dye: Value,
    pub seat: Value,
    pub cracked: bool,
    pub chain: bool,
    /// A Master's work's chosen lines, or null.
    pub master: Value,
    /// Whether the station asks a fee (`pay`).
    pub pay: bool,
}
impl Default for CraftOpts {
    fn default() -> Self {
        CraftOpts {
            clean: false,
            name: Value::Null,
            heartwood: false,
            fee: Value::from(0),
            dye: Value::Null,
            seat: Value::Null,
            cracked: false,
            chain: true,
            master: Value::Null,
            pay: false,
        }
    }
}
