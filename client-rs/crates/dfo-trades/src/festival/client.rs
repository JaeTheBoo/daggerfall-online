//! The Witches' Festival as this page plays it (`src/systems/festival/festivalClient.js`): the account's cakes as the
//! service last said them, the finds a kill and a deed ask for, the Wyrd Sister's sales and the moves on a Hearth
//! Offering. The service decides; the page asks and shows.
//!
//! The JS runs its asks one after another on a promise chain; here every call is made in turn through the host's
//! [`FestivalDoors::call`], which answers the service's reply (`None` when the ask threw or never landed). A sale is
//! kept on the character's save until its answer lands, and asked again by the same id.

use std::collections::HashSet;

use dfo_items::{Item, ItemRules};
use dfo_society::guild_words::Words;
use serde_json::{json, Value};

use super::cake::{is_hearth_offering, restack_hearth_offerings, restack_soul_cakes};
use super::rest::{utc_day, AskRest};
use super::words::{cakes_found_text, festival_refusal_text, finds_full_text, is_festival_refusal};
use super::{
    account_ware, act_find_family, bowl_ware, festival_open, festival_wares_held, foe_find_source, is_find_source,
    never_pays, sale_rid_ok, ware_by_id, Ware, FIND_CAKES_PER_DAY,
};

/// The save vendor's name the pending sale is kept under.
pub const FESTIVAL_SAVE_VENDOR: &str = "WitchesFestival";
/// The refusals that say a sale never happened: the only answers that let a kept sale go.
pub const SALE_FINAL: [&str; 6] = ["ware", "rid", "owned", "cakes", "closed", "rate"];
/// The refusals that end a let-go's request id.
pub const DISCARD_FINAL: [&str; 4] = ["rid", "kind", "count", "guest"];

/// The stored session as the page reads it: its account and its kind (`guest` or a registered one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: Option<String>,
    pub kind: Option<String>,
}

/// The host's doors and the service's (`bindFestival`'s `doors` and `api`).
pub trait FestivalDoors {
    /// The world plays online.
    fn online(&self) -> bool;
    /// The shared clock, ms.
    fn now_ms(&self) -> f64;
    /// The stored session, or none signed out.
    fn session(&self) -> Option<Session>;
    /// The account the service's door asks for (`api.me()`).
    fn me(&self) -> Option<String>;
    /// The player's pack, or none without a player.
    fn items(&mut self) -> Option<&mut Vec<Item>>;
    /// A line on the screen.
    fn say(&mut self, line: String);
    /// The save asked for.
    fn saved(&mut self);
    /// One ask of the service: `mine`, `find(source)`, `buy(ware, rid)`, `discard(kind, n, rid)`, `set(at)`,
    /// `fill(at)`, `takeIn(at)`, `take(at)`, `town(mapId)`. `None`: it threw.
    fn call(&mut self, method: &str, args: Vec<Value>) -> Option<Value>;
    /// A sale's or a let-go's fresh request id (`saleRid()`).
    fn rid(&mut self) -> String;
    /// The pack's piece a Raiment piece or a card mints (`wareItem`), bound to its buyer.
    fn mint(&mut self, ware: &Ware) -> Option<Item>;
    /// A time of day in the player's language and zone.
    fn clock_text(&self, ms: f64) -> String;
    /// The account service's own words for a refusal the festival does not word.
    fn account_refusal_text(&self, code: &str) -> String;
}

/// `saleRid(rand)`: twelve hex digits.
pub fn sale_rid(rand: &mut dyn FnMut() -> f64) -> String {
    (0..12).map(|_| char::from_digit((rand() * 16.0).floor() as u32, 16).unwrap_or('0')).collect()
}

/// The account's festival as the service last said it; every count `None` until an answer says it.
#[derive(Clone, Debug, PartialEq)]
pub struct FestivalState {
    pub cakes: Option<f64>,
    pub bowls: Option<f64>,
    pub wares: Vec<String>,
    pub given: Option<f64>,
    pub taken: Option<f64>,
    pub offerings: Vec<Value>,
    pub open: Option<bool>,
    pub today: Option<f64>,
    pub today_day: Option<f64>,
    pub full_day: Option<f64>,
}
impl FestivalState {
    pub const UNHEARD: FestivalState = FestivalState {
        cakes: None,
        bowls: None,
        wares: Vec::new(),
        given: None,
        taken: None,
        offerings: Vec::new(),
        open: None,
        today: None,
        today_day: None,
        full_day: None,
    };
}

/// What no answer has said, shared.
static UNHEARD: FestivalState = FestivalState::UNHEARD;

/// The day's finds: found so far (none while unsaid), the day's most, all found, when the next day opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FindsToday {
    pub found: Option<f64>,
    pub max: f64,
    pub full: bool,
    pub reset_ms: f64,
}

/// A sale asked and not yet answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub rid: String,
    pub ware: String,
    pub account: String,
}

/// A let-go asked and not yet answered.
#[derive(Clone, Debug, PartialEq)]
struct Discard {
    kind: String,
    n: f64,
    rid: String,
    account: Option<String>,
}

/// An answer the window shows: `ok`, the line, and for an offering's move its data and code.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub ok: bool,
    pub text: String,
    pub data: Option<Value>,
    pub error: Option<String>,
}
impl Said {
    fn yes(data: Option<Value>) -> Said {
        Said { ok: true, text: String::new(), data, error: None }
    }
    fn no(text: String, error: Option<&str>) -> Said {
        Said { ok: false, text, data: None, error: error.map(str::to_string) }
    }
}

/// What the account holds and wears, as the service last said it (`adoptWardrobe`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wardrobe {
    pub title: Option<Value>,
    pub aura: Option<Value>,
    pub icon: Option<Value>,
    pub titles: Vec<String>,
    pub auras: Vec<String>,
    pub icons: Vec<String>,
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}
fn ok(r: Option<&Value>) -> bool {
    r.and_then(|r| r.get("ok")).is_some_and(truthy)
}
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn error_of(r: Option<&Value>) -> Option<&Value> {
    r.and_then(|r| r.get("error"))
}
/// `String(v)` for an array element joined by `Array.join`.
pub(crate) fn join_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => dfo_travel::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => a.iter().map(join_str).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// The festival's client over its doors: bound, or unbound (nothing asked, nothing found; the stored session is
/// still read, as the JS reads the device's storage).
pub struct FestivalClient<D: FestivalDoors> {
    pub doors: D,
    bound: bool,
    pub rules: ItemRules,
    state: FestivalState,
    state_of: Option<String>,
    version: u64,
    rest: AskRest,
    full_said: Option<String>,
    asked: HashSet<u64>,
    pending: Option<Pending>,
    discard: Option<Discard>,
    wardrobe: Option<Wardrobe>,
}

impl<D: FestivalDoors> FestivalClient<D> {
    pub fn new(rules: ItemRules, doors: D) -> Self {
        FestivalClient {
            doors,
            bound: false,
            rules,
            state: FestivalState::UNHEARD,
            state_of: None,
            version: 0,
            rest: AskRest::default(),
            full_said: None,
            asked: HashSet::new(),
            pending: None,
            discard: None,
            wardrobe: None,
        }
    }

    /// `bindFestival(doors)`: bound, the account's festival read at once.
    pub fn bind(&mut self, w: &dyn Words) {
        self.bound = true;
        self.rest.reset();
        self.refresh(w);
    }
    /// `bindFestival(null)`.
    pub fn unbind(&mut self) {
        self.bound = false;
        self.rest.reset();
    }
    pub fn bound(&self) -> bool {
        self.bound
    }

    /// The shared clock (unbound, the JS reads the device's; this reads the doors' still).
    fn now(&self) -> f64 {
        self.doors.now_ms()
    }
    fn online(&self) -> bool {
        self.bound && self.doors.online()
    }
    /// `festivalAccount()`: the service door's account, else the stored session's.
    pub fn account(&self) -> Option<String> {
        let me = if self.bound { self.doors.me() } else { None };
        me.or_else(|| self.doors.session().and_then(|s| s.id))
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    /// `festivalState()`: as last heard, for this account only.
    pub fn state(&self) -> &FestivalState {
        if self.state_of == self.account() {
            &self.state
        } else {
            &UNHEARD
        }
    }
    pub fn pending(&self) -> Option<&Pending> {
        self.pending.as_ref()
    }
    pub fn wardrobe(&self) -> Option<&Wardrobe> {
        self.wardrobe.as_ref()
    }

    /// `festivalShut()`: `offline`, `guest`, `closed`, or none when this page plays the festival now.
    pub fn shut(&self) -> Option<&'static str> {
        if !self.online() {
            return Some("offline");
        }
        let d = &self.doors;
        match d.session() {
            None => return Some("guest"),
            Some(s) if s.kind.as_deref() == Some("guest") => return Some("guest"),
            _ => {}
        }
        let now = d.now_ms();
        if !festival_open(now) || self.rest.shut(now, self.account().as_deref()) {
            return Some("closed");
        }
        None
    }
    /// `festivalLive()`.
    pub fn live(&self) -> bool {
        self.shut().is_none()
    }
    fn resting(&self) -> bool {
        self.rest.resting(self.now(), self.account().as_deref())
    }

    fn refusal_text(&self, w: &dyn Words, code: Option<&str>) -> String {
        match code {
            Some(c) if !is_festival_refusal(c) => self.doors.account_refusal_text(c),
            _ => festival_refusal_text(w, code),
        }
    }

    fn find_day(&self) -> f64 {
        utc_day(self.now() / 1000.0)
    }

    /// Lay an answer's counts on the state and the pack.
    fn learn(&mut self, d: Option<&Value>) {
        let Some(d) = d.filter(|d| d.is_object()) else { return };
        let who = self.account();
        if who != self.state_of {
            self.state = FestivalState::UNHEARD;
            self.state_of = who;
        }
        let mut moved = false;
        if self.discard.as_ref().is_some_and(|x| safe_int(d.get(&x.kind)).is_some()) {
            self.discard = None;
        }
        if let Some(c) = safe_int(d.get("cakes")).filter(|c| *c >= 0.0) {
            self.state.cakes = Some(c);
            if let Some(items) = self.doors.items().filter(|_| self.bound) {
                restack_soul_cakes(&self.rules, items, c);
            }
            moved = true;
        }
        if let Some(b) = safe_int(d.get("bowls")).filter(|b| *b >= 0.0) {
            self.state.bowls = Some(b);
            if let Some(items) = self.doors.items().filter(|_| self.bound) {
                restack_hearth_offerings(&self.rules, items, b);
            }
            moved = true;
        }
        if let Some(a) = d.get("wares").and_then(Value::as_array) {
            self.state.wares = festival_wares_held(&a.iter().map(join_str).collect::<Vec<_>>().join(" "));
            moved = true;
        }
        if let Some(g) = safe_int(d.get("given")) {
            self.state.given = Some(g);
            moved = true;
        }
        if let Some(t) = safe_int(d.get("taken")) {
            self.state.taken = Some(t);
            moved = true;
        }
        if let Some(o) = d.get("offerings").and_then(Value::as_array) {
            self.state.offerings = o.clone();
            moved = true;
        }
        if let Some(o) = d.get("open").and_then(Value::as_bool) {
            self.state.open = Some(o);
            moved = true;
        }
        if let Some(t) = safe_int(d.get("today")).filter(|t| *t >= 0.0) {
            self.state.today = Some(t);
            self.state.today_day = Some(self.find_day());
            moved = true;
        }
        if d.get("capped") == Some(&Value::Bool(true)) || d.get("error").and_then(Value::as_str) == Some("capped") {
            self.state.full_day = Some(self.find_day());
            moved = true;
        }
        if moved {
            self.version += 1;
        }
    }

    /// `festivalFindsToday()`: the day's finds as the service counts them.
    pub fn finds_today(&self) -> FindsToday {
        let s = self.state();
        let day = self.find_day();
        let found = s.today.map(|t| if s.today_day == Some(day) { t } else { 0.0 });
        FindsToday {
            found,
            max: FIND_CAKES_PER_DAY,
            full: s.full_day == Some(day) || found.unwrap_or(0.0) >= FIND_CAKES_PER_DAY,
            reset_ms: (day + 1.0) * 86_400_000.0,
        }
    }

    /// The day's finds spent, said once a UTC day for an account.
    fn say_day_full(&mut self, w: &dyn Words) {
        let today = self.finds_today();
        if !today.full {
            return;
        }
        let who = self.account().unwrap_or_else(|| "null".into());
        let key = format!("{who}:{}", dfo_travel::js::num_str(self.find_day()));
        if self.full_said.as_deref() == Some(key.as_str()) {
            return;
        }
        self.full_said = Some(key);
        let time = self.doors.clock_text(today.reset_ms);
        self.doors.say(finds_full_text(w, today.max, &time));
    }

    fn call(&mut self, method: &str, args: Vec<Value>) -> Option<Value> {
        if !self.bound {
            return None;
        }
        self.doors.call(method, args)
    }

    fn read_festival(&mut self) -> bool {
        if !self.online() {
            return false;
        }
        let r = self.call("mine", vec![]);
        if !ok(r.as_ref()) {
            return false;
        }
        let data = r.as_ref().and_then(|r| r.get("data"));
        self.learn(data);
        let (now, who) = (self.now(), self.account());
        self.rest.heard(now, who.as_deref(), data.and_then(|d| d.get("open")));
        true
    }

    /// `refreshFestival()`: the account's festival read, and a pending sale's answer after it.
    pub fn refresh(&mut self, _w: &dyn Words) -> bool {
        if !self.read_festival() {
            return false;
        }
        self.resume_sale();
        true
    }

    /// `askFind(source)`: one find, its cakes landing in the pack. Answers the cakes found.
    pub fn ask_find(&mut self, w: &dyn Words, source: &str) -> f64 {
        if !is_find_source(source) || !self.live() || self.resting() {
            return 0.0;
        }
        if self.finds_today().full {
            self.say_day_full(w);
            return 0.0;
        }
        let open = self.state().open.map(Value::Bool);
        if self.rest.due(open.as_ref()) && !self.read_festival() {
            let (now, who) = (self.now(), self.account());
            self.rest.unheard(now, who.as_deref());
            return 0.0;
        }
        if self.state().open == Some(false) {
            return 0.0;
        }
        let r = self.call("find", vec![json!(source)]);
        let good = ok(r.as_ref());
        if !good {
            let (now, who) = (self.now(), self.account());
            self.rest.refused(now, who.as_deref(), error_of(r.as_ref()));
        }
        let d = if good { r.as_ref().and_then(|r| r.get("data")) } else { r.as_ref() };
        let found = if good { safe_int(d.and_then(|d| d.get("found"))).unwrap_or(0.0) } else { 0.0 };
        let d = d.cloned();
        self.learn(d.as_ref());
        if found > 0.0 {
            self.doors.say(cakes_found_text(w, found));
        }
        self.say_day_full(w);
        found
    }
    /// A quest of mine done: a find, as the world's events give.
    pub fn quest_ended(&mut self, w: &dyn Words, success: bool) {
        if success {
            self.ask_find(w, "world");
        }
    }
    /// A bounty of mine paid.
    pub fn bounty_paid(&mut self, w: &dyn Words) -> f64 {
        self.ask_find(w, "world")
    }
    /// A kill my blow made (`entity` the body, `id` its identity): one find by the foe's kind, once a body.
    pub fn player_kill(&mut self, w: &dyn Words, id: u64, entity: &Value) {
        if !entity.is_object() || never_pays(entity) || self.asked.contains(&id) {
            return;
        }
        let Some(source) = foe_find_source(entity) else { return };
        self.asked.insert(id);
        self.ask_find(w, source);
    }
    /// The acts one turn says: one deed, one find a family.
    pub fn hear_acts(&mut self, w: &dyn Words, kinds: &[&str]) {
        let mut turn: Vec<&str> = Vec::new();
        for k in kinds {
            let Some(g) = act_find_family(k) else { continue };
            if turn.contains(&g) {
                continue;
            }
            turn.push(g);
            self.ask_find(w, g);
        }
    }

    // ═══ THE SALES ═══

    /// The save's record (`getSaveData`).
    pub fn save_data(&self) -> Value {
        json!({ "pending": self.pending.as_ref().map(|p| json!({"rid": p.rid, "ware": p.ware, "account": p.account})) })
    }
    /// A save restored (`restoreSaveData`): its pending sale, when it is one.
    pub fn restore_save_data(&mut self, r: &Value) {
        let p = r.get("pending");
        let s = |k: &str| p.and_then(|p| p.get(k)).and_then(Value::as_str);
        self.pending = match (s("rid"), s("ware"), s("account")) {
            (Some(rid), Some(ware), Some(account))
                if sale_rid_ok(rid) && ware_by_id(ware).is_some() && !account.is_empty() =>
            {
                Some(Pending { rid: rid.into(), ware: ware.into(), account: account.into() })
            }
            _ => None,
        };
    }

    fn land_sale(&mut self, sale: &Pending, d: Option<&Value>) {
        if self.pending.as_ref() != Some(sale) {
            self.learn(d);
            return;
        }
        self.pending = None;
        let w = d.and_then(|d| d.get("ware")).and_then(Value::as_str).and_then(ware_by_id);
        if let Some(w) = w.filter(|w| !account_ware(Some(w)) && !bowl_ware(Some(w))) {
            if let Some(item) = self.doors.mint(&w) {
                if let Some(items) = self.doors.items() {
                    self.rules.add_item(items, item, false);
                }
            }
        }
        self.learn(d);
        self.doors.saved();
    }

    fn ask_sale(&mut self, sale: Pending) -> Option<Value> {
        let r = self.call("buy", vec![json!(sale.ware), json!(sale.rid)]);
        if ok(r.as_ref()) {
            let data = r.as_ref().and_then(|r| r.get("data")).cloned();
            self.land_sale(&sale, data.as_ref());
        } else if r.is_some() && error_of(r.as_ref()).and_then(Value::as_str).is_some_and(|e| SALE_FINAL.contains(&e)) {
            if self.pending.as_ref() == Some(&sale) {
                self.pending = None;
                self.doors.saved();
            }
            self.learn(r.as_ref());
        }
        r
    }

    fn resume_sale(&mut self) {
        let Some(p) = self.pending.clone() else { return };
        if !self.bound || self.doors.me().as_deref() != Some(p.account.as_str()) {
            return;
        }
        self.ask_sale(p);
    }

    /// `buyWare(id)`: the sale asked by a fresh id, kept on the save until answered.
    pub fn buy_ware(&mut self, w: &dyn Words, ware_id: &str) -> Said {
        let Some(ware) = ware_by_id(ware_id) else {
            return Said::no(festival_refusal_text(w, Some("ware")), None);
        };
        if let Some(shut) = self.shut() {
            return Said::no(festival_refusal_text(w, Some(shut)), None);
        }
        if self.pending.is_some() {
            self.resume_sale();
        }
        if self.pending.is_some() {
            return Said::no(festival_refusal_text(w, Some("offline")), None);
        }
        let doors = &mut self.doors;
        let sale = Pending { rid: doors.rid(), ware: ware.id, account: doors.me().unwrap_or_default() };
        self.pending = Some(sale.clone());
        doors.saved();
        let r = self.ask_sale(sale);
        if ok(r.as_ref()) {
            return Said::yes(None);
        }
        let e = error_of(r.as_ref()).and_then(Value::as_str).filter(|e| SALE_FINAL.contains(e));
        let text = match (r.as_ref(), e) {
            (Some(_), Some(e)) => self.refusal_text(w, Some(e)),
            _ => festival_refusal_text(w, Some("offline")),
        };
        Said::no(text, None)
    }

    // ═══ THE WARDROBE ═══

    /// `adoptWardrobe(w)`: the wardrobe the service answered.
    pub fn adopt_wardrobe(&mut self, w: &Value) {
        if !w.is_object() {
            return;
        }
        let one = |k: &str| w.get(k).filter(|v| !v.is_null()).cloned();
        let list = |k: &str| {
            w.get(k)
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |l| l.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        };
        self.wardrobe = Some(Wardrobe {
            title: one("title"),
            aura: one("aura"),
            icon: one("icon"),
            titles: list("titles"),
            auras: list("auras"),
            icons: list("icons"),
        });
        self.version += 1;
    }

    // ═══ THE HEARTH OFFERINGS ═══

    /// `offeringMove(move, at)`: `set`, `fill`, `takeIn` or `take` through the service. A take-in goes on whatever the
    /// festival's state.
    pub fn offering_move(&mut self, w: &dyn Words, mv: &str, at: &Value) -> Said {
        if !self.online() {
            return Said::no(festival_refusal_text(w, Some("offline")), Some("offline"));
        }
        let shut = if mv == "takeIn" { None } else { self.shut() };
        if let Some(s) = shut {
            return Said::no(festival_refusal_text(w, Some(s)), Some(s));
        }
        if mv == "set" {
            let has = self.doors.items().is_some_and(|l| l.iter().any(is_hearth_offering));
            if !has {
                return Said::no(festival_refusal_text(w, Some("item")), Some("item"));
            }
        }
        let r = self.call(mv, vec![at.clone()]);
        if !ok(r.as_ref()) {
            self.learn(r.as_ref());
            let err = error_of(r.as_ref());
            let code = if mv == "take" && err.and_then(Value::as_str) == Some("none") {
                "gone".to_string()
            } else {
                match err {
                    None | Some(Value::Null) => "offline".to_string(),
                    Some(v) => join_str(v),
                }
            };
            let text = self.refusal_text(w, Some(&code));
            return Said { ok: false, text, data: None, error: Some(code) };
        }
        let data = r.as_ref().and_then(|r| r.get("data")).cloned();
        self.learn(data.as_ref());
        if mv != "take" {
            self.refresh(w);
        }
        self.doors.saved();
        Said::yes(data)
    }

    /// `discardFaces(kind, n)`: let go `n` of the account's Soul Cakes or Hearth Offerings (`cakes`, `bowls`). The
    /// same ask reuses its id, so a lost answer never takes twice.
    pub fn discard_faces(&mut self, w: &dyn Words, kind: &str, n: f64) -> Said {
        if !self.online() {
            return Said::no(festival_refusal_text(w, Some("offline")), None);
        }
        if self.shut() == Some("guest") {
            return Said::no(festival_refusal_text(w, Some("guest")), None);
        }
        let me = self.doors.me();
        let ask = match &self.discard {
            Some(d) if d.kind == kind && d.n == n && d.account == me => d.clone(),
            _ => {
                let rid = self.doors.rid();
                let d = Discard { kind: kind.into(), n, rid, account: me };
                self.discard = Some(d.clone());
                d
            }
        };
        let r = self.call("discard", vec![json!(kind), dfo_items::js::number(n), json!(ask.rid)]);
        let final_err = error_of(r.as_ref()).and_then(Value::as_str).is_some_and(|e| DISCARD_FINAL.contains(&e));
        if (ok(r.as_ref()) || final_err) && self.discard.as_ref() == Some(&ask) {
            self.discard = None;
        }
        if !ok(r.as_ref()) {
            self.learn(r.as_ref());
            let code = match error_of(r.as_ref()) {
                None | Some(Value::Null) => "offline".to_string(),
                Some(v) => join_str(v),
            };
            return Said::no(self.refusal_text(w, Some(&code)), None);
        }
        let data = r.as_ref().and_then(|r| r.get("data")).cloned();
        self.learn(data.as_ref());
        self.doors.saved();
        Said::yes(None)
    }

    /// `townOfferings(mapId)`: a town's offerings as the service says them, or none.
    pub fn town_offerings(&mut self, map_id: &Value) -> Option<Value> {
        if !self.online() {
            return None;
        }
        let r = self.call("town", vec![map_id.clone()]);
        if ok(r.as_ref()) {
            r.and_then(|r| r.get("data").cloned())
        } else {
            None
        }
    }
}
