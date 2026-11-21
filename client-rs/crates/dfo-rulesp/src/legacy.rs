//! Project Legacy's host over the line's record: `src/scenes/legacyHost.js` `createLegacyHost`'s death at the door
//! (`onDeath`, `writeDeath`, `decideDeath`), a party's Resurrect held for the realm (`raise`, `askRaise`,
//! `raiseAnswered`, `takeBack`, `giveTollBack`, `pageGone`), the realm's tombstone (`entomb`), the reset's outcome
//! (`deathOutcome`), the Succession's choice (`succeed`, `play`), the birth (`takeBorn`, `onBorn`), the slow tick
//! (`tick`: the seat, the news heard, the estate, the dead's deeds `takeDeeds`, the death quest `remainsStep` and its
//! rest `layToRest`, the wedding `weddingStep`/`weddingNow`, children `childrenStep`, the elder said), an elder's
//! mantle (`passMantle`) and the talk's rows (`topicRows`, `answerTopic`, `answerDeed`).
//!
//! The record's own law is dfo-tail's `legacy` (src/systems/legacy/*.js, PORTED ELSEWHERE); this is the host's half
//! that strings it together. The realm's answers (`deps.tombstone`, `deps.raiseDeath`) are promises in the JS: here
//! they are asked through [`LegacyDeps`] and answered back by [`LegacyHost::tomb_answered`] and
//! [`LegacyHost::raise_answered`], in the order they were asked. The name banks are [`DfNameBanks`]: NameHelper's
//! (src/characters/nameHelper.js) on DFRandom's one stream.
//!
//! CLIENT-DECIDES: src/scenes/legacyHost.js:551 - the death's facts (its minute, place, purse and killer) are read
//! and written by the client, and the remains' heirloom roll (:764), a child's roll (:1329), the Succession's newborn
//! and siblings (:961) and the courtship's roll (:1286) are the client's dice.

use std::collections::{HashSet, VecDeque};

use dfo_items::dfrandom::DfRandom;
use dfo_items::ItemRules;
use dfo_tail::legacy::age::{age_of, is_elder, pay_toll, toll_line};
use dfo_tail::legacy::deeds::{
    deed_affection, deed_label, deed_question, deed_refusal, deed_regard, deed_tally, deeds_for, text as deed_text,
    GIFT_GOLD,
};
use dfo_tail::legacy::family::{
    add_child, current_of, estate_of, full_name_of, is_alive, line_surname_of, name_at_seat, read_family, record_death,
    roll_siblings, set_current, touch, write_player, Birth, NameBanks,
};
use dfo_tail::legacy::heirloom::{
    attune_heirloom, blessed_in, blessing_of, is_heirloom, is_remains_item, mark_heirloom, mint_remains_item,
    pick_heirloom,
};
use dfo_tail::legacy::host::{
    estate_due, fall_outcome, mark_estate_paid, remains_of, settle_pending, text, REZ_HOLD_MS,
};
use dfo_tail::legacy::household::{deeds_due, house_key_of, same_house, sync_houses};
use dfo_tail::legacy::influence::{hear_news, inherit_regards, inherit_standing, member_standing, note_news};
use dfo_tail::legacy::jsv::{self, g};
use dfo_tail::legacy::marriage::{
    betrothal_of, child_line, child_step, children_together, court, day_of, forget_courtship, propose,
    resident_in_house, split_name, spouse_of, text as marriage_text, topic_label, topic_question, topics_for,
    warm_courtship, wed, TOPIC_COURT, TOPIC_PROPOSE, TOPIC_WEDDING,
};
use dfo_tail::legacy::places::birth_search;
use dfo_tail::legacy::revived::{drop_revived, revived_of, stamp_revived};
use dfo_tail::legacy::store::{clear_birth, leave_birth, load_family, read_birth, store_family, stringify, Storage};
use dfo_tail::revenant::data::NAME_BANKS;
use dfo_tail::revenant::record::first_name;
use serde_json::{json, Value};

/// The model of a line whose members rise again for Arkay's toll.
pub const MODEL_ENDURING: &str = "enduring";
/// `REALM_ACT_TRANSIENT` (src/systems/realmSaves.js): a realm's refusal that only says it never heard the call.
pub const REALM_ACT_TRANSIENT: [&str; 3] = ["offline", "server", "rate"];

fn look_law(v: &Value) -> Value {
    dfo_wire::relay::law::core::valid_look(v)
}

/// NameHelper's banks (src/characters/nameHelper.js `firstName`, `surname`, `getNameBank`) on DFRandom's one stream:
/// the family's dice seed it for a birth and put it back after (family.js `withBankSeed`).
#[derive(Default)]
pub struct DfNameBanks {
    pub stream: DfRandom,
    was: Vec<u32>,
}

/// `getNameBank(raceKey)`: the bank a race draws from (an Argonian the Imperial's), a Breton's for any other.
pub fn name_bank_of(race: &str) -> usize {
    match race {
        "Redguard" => 1,
        "Nord" => 2,
        "DarkElf" => 3,
        "HighElf" => 4,
        "WoodElf" => 5,
        "Khajiit" => 6,
        "Argonian" => 7,
        _ => 0,
    }
}

fn draw(rng: &mut DfRandom, bank: usize, set: usize) -> String {
    let parts = NAME_BANKS.get(bank).and_then(|b| b.get(set)).copied().unwrap_or(&[]);
    if parts.is_empty() {
        return "undefined".into();
    }
    parts[rng.rand() as usize % parts.len()].to_string()
}

impl NameBanks for DfNameBanks {
    fn begin(&mut self, seed: f64) {
        self.was.push(self.stream.seed());
        self.stream.set_seed(dfo_items::js::to_uint32(seed));
    }
    fn first_name(&mut self, race: &str, female: bool) -> String {
        first_name(&mut self.stream, name_bank_of(race), female)
    }
    fn surname(&mut self, race: &str) -> String {
        match name_bank_of(race) {
            2 => draw(&mut self.stream, 2, 0) + &draw(&mut self.stream, 2, 1) + "sen",
            1 => String::new(),
            b => draw(&mut self.stream, b, 4) + &draw(&mut self.stream, b, 5),
        }
    }
    fn end(&mut self) {
        if let Some(w) = self.was.pop() {
            self.stream.set_seed(w);
        }
    }
}

/// The Living World's relations, as the talk's deeds read them (`deps.regards()`).
pub trait Relations {
    /// `today()`, where the relations keep their own day.
    fn today(&self) -> Option<f64>;
    fn regard(&self, id: &str, day: f64) -> f64;
    /// `note(id, kind, day, delta)`: the deed noted. Answers the regard after.
    fn note(&mut self, id: &str, kind: &str, day: f64, delta: f64) -> f64;
    /// `deedDay(id, kind)`: the day that deed was last done, or none.
    fn deed_day(&self, id: &str, kind: &str) -> Option<f64>;
    /// Whether the relations have an `inherit` door.
    fn inherits(&self) -> bool {
        false
    }
    /// `inherit(id, amount, day)`: a born member's share of the parent's regard.
    fn inherit(&mut self, _id: &str, _amount: f64, _day: f64) {}
}

/// What the host reads of the world and asks of it (`createLegacyHost(deps)`). A door the JS checks for (`deps.x?.()`)
/// answers its absent value by default.
pub trait LegacyDeps {
    fn on(&self) -> bool;
    fn online(&self) -> bool;
    /// `deps.now()`: the game's minute.
    fn now(&self) -> f64;
    /// `deps.own()`: the one played's own clock.
    fn own(&self) -> f64;
    /// `deps.wall()`: the wall clock, in milliseconds.
    fn wall(&self) -> f64;
    /// `Date.now()`: the clock a birth's handoff is stamped and read by.
    fn date_now(&self) -> f64;
    /// `deps.sky()`: the town's minute, where there is one.
    fn sky(&self) -> Option<f64>;
    /// `deps.here(o)`; `height` - the place keeps the height stood at.
    fn here(&mut self, height: bool) -> Value;
    /// `deps.town(here)`: the town at a place, or null.
    fn town(&mut self, here: &Value) -> Value;
    fn nearest_town(&mut self, here: &Value) -> Value;
    fn gold(&mut self) -> Value;
    fn killer(&mut self) -> Value;
    fn say(&mut self, line: String);
    fn boot(&mut self, search: String);
    fn search(&mut self) -> String;
    fn load_character(&mut self, cid: &str) -> bool;
    /// `deps.hasSave(cid)`, or none where there is no such door.
    fn has_save(&mut self, cid: &str) -> Option<bool>;
    fn save_now(&mut self) -> bool;
    fn in_fight(&mut self) -> bool;
    fn pay_estate(&mut self, gold: f64);
    fn give_items(&mut self, items: Vec<Value>);
    fn rng(&mut self) -> f64;
    /// The character played (`deps.entity`).
    fn entity(&mut self) -> &mut Value;
    fn storage(&mut self) -> &mut dyn Storage;
    fn tab(&mut self) -> &mut dyn Storage;
    /// `liveVampirism(entity) || liveLycanthropy(entity)`: a curse that pays Arkay no toll.
    fn ageless(&mut self) -> bool {
        false
    }
    /// Whether the realm's doors stand (`deps.tombstone`, `deps.raiseDeath`).
    fn realm(&self) -> bool {
        false
    }
    /// `deps.tombstone(why, o)`: asked; answered by [`LegacyHost::tomb_answered`].
    fn tombstone(&mut self, _why: &str, _keepalive: bool, _hold: bool) {}
    /// `deps.raiseDeath(at)`: asked; answered by [`LegacyHost::raise_answered`].
    fn raise_death(&mut self, _at: f64) {}
    fn regards(&mut self) -> Option<&mut dyn Relations> {
        None
    }
    fn regard_day(&mut self) -> f64 {
        0.0
    }
    /// `deps.heldHouses()` and `deps.heldHousesWhole()`: the houses the one played holds, where known.
    fn held_houses(&mut self) -> Option<(Vec<Value>, bool)> {
        None
    }
    /// `deps.carried()`: the one played's keeping, where it is not the entity's items.
    fn carried(&mut self) -> Option<&mut Vec<Value>> {
        None
    }
    /// `deps.inheritHouse(h, fallen)`: `given`, `waits`, `gone` or another answer; none where there is no such door.
    fn inherit_house(&mut self, _h: &Value, _fallen: &Value) -> Option<Option<String>> {
        None
    }
    fn at_place(&mut self, _place: &Value) -> bool {
        false
    }
    /// `deps.openRemains(r, items)`: whether the list was shown.
    fn open_remains(&mut self, _r: &Value) -> bool {
        false
    }
    fn at_rest(&mut self) -> bool {
        false
    }
    /// `deps.askRest(name, lay)`: whether the rest was asked; its yes is [`LegacyHost::lay_to_rest`] of `row` (the
    /// remains' id).
    fn ask_rest(&mut self, _name: &str, _row: &Value) -> bool {
        false
    }
    fn take_item(&mut self, _it: &Value) {}
    /// `deps.templeOf()`: the temple's map id where one stands here.
    fn temple_of(&mut self) -> Option<f64> {
        None
    }
    /// `deps.askWed(name, house, wed)`: whether it was asked; its answer is [`LegacyHost::wedding_now`].
    fn ask_wed(&mut self, _name: &str, _house: &Value) -> bool {
        false
    }
}

/// An online death held for a party's Resurrect (`held`).
#[derive(Clone, Debug)]
struct Held {
    id: u64,
    family_id: Value,
    person_id: Value,
    d: Value,
    until: f64,
    rise: Option<Value>,
    toll: Option<(f64, Option<Value>, bool)>,
    toll_was: i32,
    toll_paid: i32,
    remains: Value,
    sky: f64,
    kept: Option<(Value, Value)>,
    ask: bool,
    granted: Option<Value>,
    unheard: Value,
}

enum Waiter {
    Play { heir: Value, newborn: bool },
    Raise { h: Box<Held>, rez: Value },
}

struct Tomb {
    done: Option<bool>,
    waiters: Vec<Waiter>,
}

/// The host's own state over one page.
pub struct LegacyHost {
    pub family: Value,
    pub settings: Value,
    pub banks: DfNameBanks,
    pub rules: ItemRules,
    seen: Option<f64>,
    held: Option<Held>,
    held_ids: u64,
    outcome: Value,
    /// The record the outcome's persons are of: the JS outcome holds the persons themselves, so it reads them as they
    /// are now while the record is the same object (`family_gen`, moved whenever the record is replaced).
    outcome_gen: u64,
    family_gen: u64,
    past_gen: u64,
    death_seen: bool,
    past: Option<Value>,
    born: Option<(Value, bool)>,
    tomb: Option<usize>,
    tombs: Vec<Tomb>,
    tomb_calls: VecDeque<usize>,
    raise_calls: VecDeque<(Held, Value)>,
    unstored: bool,
    unstored_said: bool,
    elder_said: bool,
    opened_this_visit: HashSet<String>,
    rest_asked: HashSet<String>,
    remains_sig: String,
    opened_sig: Vec<(String, String)>,
    deeds_said: HashSet<String>,
    wedding_asked: bool,
    wed_ask: Option<(Value, String, Value)>,
}

fn key(v: Option<&Value>) -> String {
    jsv::s_raw(v)
}

impl LegacyHost {
    /// A page's host over the line as the store holds it (`family` the copy made from the store at its own rev; null
    /// for none). `settings` is `legacySettings()`.
    pub fn new(family: Value, settings: Value) -> Self {
        let seen = (!family.is_null()).then(|| jsv::n(g(Some(&family), "rev")));
        LegacyHost {
            family,
            settings,
            banks: DfNameBanks::default(),
            rules: ItemRules::default(),
            seen,
            held: None,
            held_ids: 0,
            outcome: Value::Null,
            outcome_gen: 0,
            family_gen: 0,
            past_gen: 0,
            death_seen: false,
            past: None,
            born: None,
            tomb: None,
            tombs: Vec::new(),
            tomb_calls: VecDeque::new(),
            raise_calls: VecDeque::new(),
            unstored: false,
            unstored_said: false,
            elder_said: false,
            opened_this_visit: HashSet::new(),
            rest_asked: HashSet::new(),
            remains_sig: String::new(),
            opened_sig: Vec::new(),
            deeds_said: HashSet::new(),
            wedding_asked: false,
            wed_ask: None,
        }
    }

    fn has_family(&self) -> bool {
        jsv::truthy(Some(&self.family))
    }
    fn current_ix(&self) -> Option<usize> {
        if !self.has_family() {
            return None;
        }
        jsv::person_ix(&self.family, g(Some(&self.family), "currentId"))
    }
    fn person(&self, ix: usize) -> &Value {
        &self.family["people"][ix]
    }
    fn person_mut(&mut self, ix: usize) -> &mut Value {
        jsv::person_mut(&mut self.family, ix)
    }
    fn ix_of(&self, id: Option<&Value>) -> Option<usize> {
        if !self.has_family() {
            return None;
        }
        jsv::person_ix(&self.family, id)
    }
    /// The past's person as the JS holds it: the record's own while the record is the same object, else as it last was.
    fn past_person(&self) -> Option<Value> {
        let p = self.past.as_ref()?;
        if self.past_gen != self.family_gen {
            return Some(p.clone());
        }
        Some(self.ix_of(g(Some(p), "id")).map(|i| self.person(i).clone()).unwrap_or_else(|| p.clone()))
    }
    fn retired(p: &Value) -> bool {
        !jsv::nullish(g(Some(p), "retired"))
    }
    fn chargen_done(d: &mut dyn LegacyDeps) -> bool {
        jsv::truthy(g(Some(d.entity()), "chargenDone"))
    }
    fn cid_of(d: &mut dyn LegacyDeps) -> Option<String> {
        let c = g(Some(d.entity()), "characterId");
        jsv::truthy(c).then(|| jsv::s_raw(c))
    }
    /// `playedHere(p)`: the character in the world is the one the record plays.
    fn played_here(p: &Value, d: &mut dyn LegacyDeps) -> bool {
        match Self::cid_of(d) {
            None => true,
            Some(c) => g(Some(p), "characterId").and_then(Value::as_str) == Some(c.as_str()),
        }
    }
    fn lived(&self, d: &mut dyn LegacyDeps) -> f64 {
        let Some(ix) = self.current_ix() else { return 0.0 };
        let born = g(Some(self.person(ix)), "bornOwn").filter(|v| !v.is_null()).map_or(0.0, |v| jsv::n(Some(v)));
        jsv::max(0.0, (d.own() - born).floor())
    }
    fn wall_now(d: &mut dyn LegacyDeps) -> f64 {
        d.wall()
    }
    fn touch(&mut self) {
        touch(&mut self.family);
    }

    /// `store()`: the line written to the device's store, never losing a fact it holds. Answers whether it wrote.
    fn store(&mut self, d: &mut dyn LegacyDeps) -> bool {
        if !self.has_family() {
            return true;
        }
        let law: &dyn Fn(&Value) -> Value = &look_law;
        let rev = store_family(d.storage(), &mut self.family, self.seen, law);
        let ok = rev.is_some();
        if let Some(r) = rev {
            self.seen = Some(r);
        }
        self.unstored = !ok;
        if !ok && !self.unstored_said {
            self.unstored_said = true;
            d.say(text::NOT_STORED.into());
        }
        if ok {
            self.unstored_said = false;
        }
        ok
    }

    /// `writeCurrent()`: the played character into their person and the lived minutes (never the past's).
    fn write_current(&mut self, d: &mut dyn LegacyDeps) {
        let Some(ix) = self.current_ix() else { return };
        let p = self.person(ix).clone();
        if self.past.is_some() || !Self::chargen_done(d) || !is_alive(Some(&p)) || Self::retired(&p) {
            return;
        }
        if !Self::played_here(&p, d) {
            return;
        }
        let lived = self.lived(d);
        let wall = Self::wall_now(d).floor();
        let entity = d.entity().clone();
        let p = self.person_mut(ix);
        write_player(p, Some(&entity));
        jsv::set(p, "lived", jsv::num(lived));
        let saved = jsv::max(jsv::n0(g(Some(p), "savedAt")) + 1.0, wall);
        jsv::set(p, "savedAt", jsv::num(saved));
        jsv::set(p, "standing", member_standing(&entity, None));
    }

    /// `syncHousesNow(p)`: the played member's held houses into the line's.
    fn sync_houses_now(&mut self, ix: usize, d: &mut dyn LegacyDeps) -> bool {
        let Some((held, whole)) = d.held_houses() else { return false };
        let pid = g(Some(self.person(ix)), "id").cloned().unwrap_or(Value::Null);
        let taken: Vec<String> =
            jsv::list(Some(self.person(ix)), "deedsTaken").iter().map(|v| jsv::s_raw(Some(v))).collect();
        sync_houses(&mut self.family, &pid, &held, &taken, whole)
    }

    /// `tellNews(kind, who, mapId, at)`.
    fn tell_news(&mut self, kind: &str, who: &str, map_id: Option<&Value>, at: f64) {
        if note_news(&mut self.family, kind, who, at, map_id.filter(|v| !v.is_null())) {
            self.touch();
        }
    }
    fn sky_or_now(d: &mut dyn LegacyDeps) -> f64 {
        d.sky().unwrap_or_else(|| d.now())
    }

    fn set_outcome(&mut self, out: Value) {
        self.outcome = out;
        self.outcome_gen = self.family_gen;
    }
    /// The record replaced by another copy: the kept outcome's persons stay as they last were.
    fn replace_family(&mut self, f: Value) {
        self.outcome = self.live_outcome();
        self.past = self.past_person();
        self.family = f;
        self.family_gen += 1;
    }
    /// The kept outcome as the JS reads it now: its fallen and its choices the persons they are in the record now.
    fn live_outcome(&self) -> Value {
        let mut out = self.outcome.clone();
        if self.outcome_gen != self.family_gen || !self.has_family() {
            return out;
        }
        let now = |v: &mut Value| {
            if let Some(i) = jsv::person_ix(&self.family, g(Some(v), "id")) {
                *v = self.family["people"][i].clone();
            }
        };
        if let Some(f) = out.get_mut("fallen") {
            now(f);
        }
        if let Some(Value::Array(cs)) = out.get_mut("choices") {
            cs.iter_mut().for_each(now);
        }
        out
    }

    /// `fallOutcome()`.
    fn fall_outcome(&self) -> Value {
        if !self.has_family() {
            return Value::Null;
        }
        fall_outcome(&self.family, Some(&self.settings))
    }

    // ---- the death ----

    /// `onDeath()`: the death at the door, read and written now. Answers the outcome, or null.
    pub fn on_death(&mut self, d: &mut dyn LegacyDeps) -> Value {
        if self.death_seen {
            return self.live_outcome();
        }
        self.death_seen = true;
        self.outcome = Value::Null;
        let Some(ix) = self.current_ix() else { return Value::Null };
        let p = self.person(ix).clone();
        if !d.on()
            || self.past.is_some()
            || jsv::truthy(g(Some(&self.family), "pending"))
            || !is_alive(Some(&p))
            || Self::retired(&p)
            || !Self::chargen_done(d)
        {
            return Value::Null;
        }
        self.write_current(d);
        let place = d.here(true);
        let gold = d.gold();
        let by = d.killer();
        let mut at = d.now();
        for r in revived_of(Some(self.person(ix))) {
            at = jsv::max(at, r + 1.0);
        }
        let mut dd = json!({ "at": jsv::num(at), "place": place, "gold": gold, "by": by, "cause": "fell" });
        let until = Self::wall_now(d) + REZ_HOLD_MS;
        self.held_ids += 1;
        let mut h = Held {
            id: self.held_ids,
            family_id: g(Some(&self.family), "id").cloned().unwrap_or(Value::Null),
            person_id: g(Some(self.person(ix)), "id").cloned().unwrap_or(Value::Null),
            d: Value::Null,
            until,
            rise: None,
            toll: None,
            toll_was: 0,
            toll_paid: 0,
            remains: Value::Null,
            sky: 0.0,
            kept: None,
            ask: false,
            granted: None,
            unheard: Value::Null,
        };
        if jsv::str_of(g(Some(&self.family), "model")) == Some(MODEL_ENDURING) {
            let cursed = d.ageless();
            let p = self.person(ix);
            let share = jsv::n(g(Some(&self.settings), "tollShare"));
            let lived = g(Some(p), "lived").cloned();
            let mut copy = p.clone();
            let paid = pay_toll(&mut copy, share, lived.as_ref(), cursed);
            if !jsv::truthy(g(Some(&paid), "final")) {
                let line = toll_line(&jsv::s(g(Some(p), "given")), &paid);
                h.rise = Some(json!({ "kind": "rise", "line": line }));
                h.toll = Some((share, lived, cursed));
            } else {
                jsv::set(&mut dd, "cause", json!("years"));
            }
        }
        if h.rise.is_none() {
            self.sync_houses_now(ix, d);
            let items = jsv::list(Some(d.entity()), "items").to_vec();
            let chance = jsv::n(g(Some(&self.settings), "heirloomChance"));
            let p = self.person(ix).clone();
            let mut rng = || d.rng();
            h.remains = remains_of(&self.rules, &self.family, &p, &dd, chance, &items, &mut rng);
            h.sky = Self::sky_or_now(d);
        }
        h.d = dd;
        let online = d.online();
        self.write_death(&mut h, online, d);
        if online {
            self.held = Some(h);
        }
        self.live_outcome()
    }

    /// `writeDeath(h, { hold })`: the death written, online as offline.
    fn write_death(&mut self, h: &mut Held, hold: bool, d: &mut dyn LegacyDeps) {
        let Some(ix) = self.ix_of(Some(&h.person_id)) else { return };
        if let Some(rise) = h.rise.clone() {
            let (share, lived, ageless) = h.toll.clone().unwrap_or((0.0, None, false));
            h.toll_was = jsv::i(g(Some(self.person(ix)), "toll"));
            pay_toll(self.person_mut(ix), share, lived.as_ref(), ageless);
            h.toll_paid = jsv::i(g(Some(self.person(ix)), "toll"));
            self.touch();
            self.store(d);
            self.set_outcome(rise);
            return;
        }
        let p = self.person(ix).clone();
        let nn = |k: &str| g(Some(&p), k).cloned().unwrap_or(Value::Null);
        h.kept = Some((nn("look"), nn("heard")));
        let dv = |k: &str| g(Some(&h.d), k).cloned().unwrap_or(Value::Null);
        record_death(
            &mut self.family,
            Some(&h.person_id),
            dv("at"),
            &jsv::s(Some(&dv("cause"))),
            dv("place"),
            dv("by"),
        );
        let who = full_name_of(&jsv::s(g(Some(&p), "given")), &jsv::s(g(Some(&p), "surname")));
        if !hold {
            self.tell_news("died", &who, g(g(Some(&h.d), "place"), "mapId"), h.sky);
        }
        let remains = jsv::ensure(&mut self.family, "remains", json!([]));
        if let Some(a) = remains.as_array_mut() {
            a.push(h.remains.clone());
        }
        let pending = json!({
            "fallenId": h.person_id,
            "at": dv("at"),
            "estate": jsv::num(estate_of(g(Some(&h.d), "gold"))),
            "bequest": [],
        });
        jsv::set(&mut self.family, "pending", pending);
        self.touch();
        self.store(d);
        self.entomb(false, hold, d);
        let out = self.fall_outcome();
        self.set_outcome(out);
    }

    /// `decideDeath({ keepalive })`: the hold's window closed, the death standing for good.
    fn decide_death(&mut self, keepalive: bool, d: &mut dyn LegacyDeps) -> Value {
        let Some(h) = self.held.take() else { return self.outcome.clone() };
        if h.rise.is_some() || h.ask {
            return self.outcome.clone();
        }
        let same = self.has_family() && jsv::strict_eq(g(Some(&self.family), "id"), Some(&h.family_id));
        let ix = if same { self.ix_of(Some(&h.person_id)) } else { None };
        if let Some(ix) = ix {
            let p = self.person(ix).clone();
            let died = g(Some(&p), "died");
            if jsv::truthy(died) && jsv::n(g(died, "at")) == jsv::n(g(Some(&h.d), "at")) {
                let who = full_name_of(&jsv::s(g(Some(&p), "given")), &jsv::s(g(Some(&p), "surname")));
                self.tell_news("died", &who, g(g(Some(&h.d), "place"), "mapId"), h.sky);
                self.touch();
                self.store(d);
                self.entomb(keepalive, false, d);
            }
        }
        self.outcome.clone()
    }

    fn held_over(&self, d: &mut dyn LegacyDeps) -> bool {
        self.held.as_ref().is_some_and(|h| !h.ask && h.granted.is_none() && Self::wall_now(d) >= h.until)
    }

    /// `raisable()`: may a party's Resurrect raise the one played?
    pub fn raisable(&self, d: &mut dyn LegacyDeps) -> bool {
        if self.held.is_some() {
            return !self.held_over(d);
        }
        let pend = g(Some(&self.family), "pending");
        let fallen =
            if jsv::truthy(pend) { self.ix_of(g(pend, "fallenId")).map(|i| self.person(i).clone()) } else { None };
        !fallen.is_some_and(|f| jsv::truthy(g(Some(&f), "died")) && Self::played_here(&f, d))
    }

    /// `raise(rez)`: a party's Resurrect asked. True: rise.
    pub fn raise(&mut self, rez: &Value, d: &mut dyn LegacyDeps) -> bool {
        let Some(h) = self.held.clone() else { return self.raisable(d) };
        if h.granted.is_some() {
            self.held = None;
            self.death_seen = false;
            self.outcome = Value::Null;
            return true;
        }
        if h.ask {
            return false;
        }
        if self.held_over(d) {
            self.decide_death(false, d);
            return false;
        }
        if h.rise.is_some() {
            self.give_toll_back(&h, d);
            self.held = None;
            self.death_seen = false;
            self.outcome = Value::Null;
            return true;
        }
        let at = g(Some(rez), "at");
        if !jsv::nullish(at) && jsv::strict_eq(Some(&h.unheard), at) {
            return false;
        }
        self.ask_raise(rez.clone(), d);
        false
    }

    /// `raised()`: the call the realm let raise the one played, while the body has not yet risen.
    pub fn raised(&self) -> Option<Value> {
        self.held.as_ref().and_then(|h| h.granted.clone())
    }

    /// `askRaise(h, rez)`: the realm asked once the tombstone in flight has answered.
    fn ask_raise(&mut self, rez: Value, d: &mut dyn LegacyDeps) {
        let Some(h) = self.held.as_mut() else { return };
        h.ask = true;
        let h = h.clone();
        match self.tomb.filter(|&t| self.tombs[t].done.is_none()) {
            Some(t) => self.tombs[t].waiters.push(Waiter::Raise { h: Box::new(h), rez }),
            None => self.raise_now(h, rez, d),
        }
    }
    fn raise_now(&mut self, h: Held, rez: Value, d: &mut dyn LegacyDeps) {
        if d.realm() {
            d.raise_death(jsv::n(g(Some(&h.d), "at")));
            self.raise_calls.push_back((h, rez));
        } else {
            self.raise_answer(h, rez, &json!({ "ok": true }), d);
        }
    }

    /// The realm's answer to the first Resurrect still asked: `None` where its call failed.
    pub fn raise_answered(&mut self, r: Option<&Value>, d: &mut dyn LegacyDeps) {
        let Some((h, rez)) = self.raise_calls.pop_front() else { return };
        let off = json!({ "ok": false, "error": "offline" });
        let r = r.filter(|v| !v.is_null()).unwrap_or(&off).clone();
        self.raise_answer(h, rez, &r, d);
    }

    /// `raiseAnswered(h, rez, r)`.
    fn raise_answer(&mut self, h: Held, rez: Value, r: &Value, d: &mut dyn LegacyDeps) {
        let is_held = self.held.as_ref().is_some_and(|x| x.id == h.id);
        if is_held {
            if let Some(x) = self.held.as_mut() {
                x.ask = false;
            }
        }
        if jsv::truthy(g(Some(r), "ok")) {
            self.take_back(&h, d);
            if let Some(x) = self.held.as_mut().filter(|x| x.id == h.id) {
                x.granted = Some(if rez.is_null() { json!({ "acct": null, "name": null, "at": null }) } else { rez });
            }
            return;
        }
        if !is_held {
            return;
        }
        let err = jsv::str_of(g(Some(r), "error"));
        if err.is_some_and(|e| REALM_ACT_TRANSIENT.contains(&e)) {
            if let Some(x) = self.held.as_mut() {
                x.unheard = g(Some(&rez), "at").cloned().unwrap_or(Value::Null);
            }
            d.say(text::RAISE_UNHEARD.into());
            return;
        }
        d.say(text::RAISE_REFUSED.into());
        self.decide_death(false, d);
    }

    /// `takeBack(h)`: the death taken back, the realm's yes in hand.
    fn take_back(&mut self, h: &Held, d: &mut dyn LegacyDeps) {
        let same = self.has_family() && jsv::strict_eq(g(Some(&self.family), "id"), Some(&h.family_id));
        let Some(ix) = (if same { self.ix_of(Some(&h.person_id)) } else { None }) else { return };
        stamp_revived(self.person_mut(ix), jsv::n(g(Some(&h.d), "at")));
        drop_revived(&mut self.family);
        let pid = h.person_id.clone();
        if let (Some((look, heard)), Some(ix)) = (&h.kept, self.ix_of(Some(&pid))) {
            let p = self.person_mut(ix);
            if jsv::truthy(Some(look)) && !jsv::truthy(g(Some(p), "look")) {
                jsv::set(p, "look", look.clone());
            }
            if jsv::truthy(Some(heard)) && !jsv::truthy(g(Some(p), "heard")) {
                jsv::set(p, "heard", heard.clone());
            }
        }
        let alive = self.ix_of(Some(&pid)).is_some_and(|i| is_alive(Some(self.person(i))));
        if alive && self.past.as_ref().is_some_and(|p| jsv::strict_eq(g(Some(p), "id"), Some(&pid))) {
            self.past = None;
        }
        self.touch();
        self.store(d);
    }

    /// `giveTollBack(h)`: an Enduring member raised inside the window - the years the door took given back.
    fn give_toll_back(&mut self, h: &Held, d: &mut dyn LegacyDeps) {
        let same = self.has_family() && jsv::strict_eq(g(Some(&self.family), "id"), Some(&h.family_id));
        let Some(ix) = (if same { self.ix_of(Some(&h.person_id)) } else { None }) else { return };
        if jsv::i(g(Some(self.person(ix)), "toll")) != h.toll_paid {
            return;
        }
        jsv::set(self.person_mut(ix), "toll", json!(h.toll_was));
        self.touch();
        self.store(d);
    }

    /// `pageGone()`: the page going over a held death.
    pub fn page_gone(&mut self, d: &mut dyn LegacyDeps) {
        if self.held.is_some() {
            self.decide_death(true, d);
        }
    }

    /// `entomb({ keepalive, hold })`: online, the realm's tombstone asked. Answers whether it was.
    fn entomb(&mut self, keepalive: bool, hold: bool, d: &mut dyn LegacyDeps) -> bool {
        if !d.online() || !d.realm() {
            return false;
        }
        let pend = g(Some(&self.family), "pending");
        let fallen = self.ix_of(g(pend, "fallenId")).map(|i| self.person(i));
        let retired = fallen.is_some_and(|f| !jsv::truthy(g(Some(f), "died")) && Self::retired(f));
        d.tombstone(if retired { "retired" } else { "fell" }, keepalive, hold);
        self.tombs.push(Tomb { done: None, waiters: Vec::new() });
        let t = self.tombs.len() - 1;
        self.tomb_calls.push_back(t);
        self.tomb = Some(t);
        true
    }

    /// The realm's answer to the first tombstone still asked: `Some(true)` it stands, else it was refused or never
    /// heard.
    pub fn tomb_answered(&mut self, ok: bool, d: &mut dyn LegacyDeps) {
        let Some(t) = self.tomb_calls.pop_front() else { return };
        self.tombs[t].done = Some(ok);
        if !ok {
            self.tomb = None;
            d.say(text::UN_TOMBED.into());
        }
        let waiters = std::mem::take(&mut self.tombs[t].waiters);
        let (plays, raises): (Vec<Waiter>, Vec<Waiter>) =
            waiters.into_iter().partition(|w| matches!(w, Waiter::Play { .. }));
        for w in plays.into_iter().chain(raises) {
            match w {
                Waiter::Play { heir, newborn } => {
                    if ok {
                        if let Some(ix) = self.ix_of(Some(&heir)) {
                            self.play(ix, None, newborn, d);
                        }
                    }
                }
                Waiter::Raise { h, rez } => self.raise_now(*h, rez, d),
            }
        }
    }

    /// `deathOutcome()`: the death's outcome at the death screen's reset.
    pub fn death_outcome(&mut self, d: &mut dyn LegacyDeps) -> Value {
        if !self.death_seen {
            self.on_death(d);
        }
        if self.held.as_ref().is_some_and(|h| h.ask || h.granted.is_some()) {
            self.death_seen = false;
            self.outcome = Value::Null;
            return json!({ "kind": "none" });
        }
        if self.held.is_some() {
            self.decide_death(false, d);
        }
        self.death_seen = false;
        let mut out = self.live_outcome();
        self.outcome = Value::Null;
        if out.is_null() && jsv::truthy(g(Some(&self.family), "pending")) && self.past.is_none() {
            out = self.fall_outcome();
        }
        if out.is_null() {
            out = json!({ "kind": "none" });
        }
        out
    }

    /// `willRise()`.
    pub fn will_rise(&self) -> bool {
        jsv::str_of(g(Some(&self.outcome), "kind")) == Some("rise")
    }

    // ---- the Succession and the birth ----

    /// `succeed(choice)`: the Succession's choice - `{ personId }` or `{ newborn: true }`. Answers whether the boot
    /// was asked.
    pub fn succeed(&mut self, choice: &Value, d: &mut dyn LegacyDeps) -> bool {
        if !self.has_family() {
            return false;
        }
        if d.online() && jsv::truthy(g(Some(&self.family), "pending")) && self.tomb.is_none() {
            self.entomb(false, false, d);
        }
        let pend = g(Some(&self.family), "pending");
        let fallen_id =
            g(pend, "fallenId").filter(|v| !v.is_null()).or_else(|| g(Some(&self.family), "currentId")).cloned();
        let mut lore = None;
        let newborn = jsv::truthy(g(Some(choice), "newborn"));
        let heir = if newborn {
            let now = jsv::num(d.now());
            let settings = self.settings.clone();
            let mut rng = || d.rng();
            let mut b = Birth { rng: &mut rng, banks: &mut self.banks, at: now, settings: Some(&settings) };
            let (ix, changed, from) = add_child(&mut self.family, fallen_id.as_ref(), &mut b);
            let p = &self.family["people"][ix];
            if changed {
                lore = Some(text::lore(&jsv::s(g(Some(p), "given")), &from, &jsv::s(g(Some(p), "surname"))));
            }
            let id = g(Some(p), "id").cloned();
            roll_siblings(&mut self.family, id.as_ref(), &mut b);
            ix
        } else {
            let Some(ix) = self.ix_of(g(Some(choice), "personId")) else { return false };
            let p = self.person(ix);
            if !is_alive(Some(p)) || jsv::str_of(g(Some(p), "kind")) != Some("member") || Self::retired(p) {
                return false;
            }
            ix
        };
        jsv::set(self.person_mut(heir), "minor", json!(false));
        let hid = g(Some(self.person(heir)), "id").cloned().unwrap_or(Value::Null);
        set_current(&mut self.family, &hid);
        self.touch();
        self.store(d);
        if let Some(l) = lore {
            d.say(l);
        }
        if let Some(t) = self.tomb.take() {
            if self.tombs[t].done.is_none() {
                self.tombs[t].waiters.push(Waiter::Play { heir: hid, newborn });
            } else if self.tombs[t].done == Some(true) {
                self.play(heir, None, newborn, d);
            }
            return true;
        }
        self.play(heir, None, newborn, d)
    }

    /// `play(p, at, { newborn })`: into the world as the person - their newest save, or their birth.
    fn play(&mut self, ix: usize, at: Option<Value>, newborn: bool, d: &mut dyn LegacyDeps) -> bool {
        let cid = g(Some(self.person(ix)), "characterId").filter(|c| jsv::truthy(Some(c))).map(|c| jsv::s_raw(Some(c)));
        if let Some(c) = &cid {
            if d.load_character(c) {
                return true;
            }
            if d.has_save(c) == Some(false) {
                jsv::set(self.person_mut(ix), "characterId", Value::Null);
                self.touch();
                self.store(d);
            }
        }
        let seat = g(Some(&self.family), "seat").filter(|s| !s.is_null()).cloned();
        let place = match at.or(seat) {
            Some(p) => p,
            None => {
                let here = d.here(false);
                let t = d.nearest_town(&here);
                if t.is_null() {
                    json!({ "region": "Daggerfall", "loc": "Daggerfall" })
                } else {
                    t
                }
            }
        };
        let pid = g(Some(self.person(ix)), "id").cloned().unwrap_or(Value::Null);
        let mut birth = json!({ "familyId": g(Some(&self.family), "id"), "personId": pid });
        for k in ["region", "loc"] {
            if let Some(v) = g(Some(&place), k) {
                jsv::set(&mut birth, k, v.clone());
            }
        }
        jsv::set(&mut birth, "estate", json!(0));
        if newborn {
            jsv::set(&mut birth, "newborn", json!(true));
        }
        let now = d.date_now();
        leave_birth(d.tab(), &birth, now);
        let search = d.search();
        d.boot(birth_search(&search, &pid, Some(&place)));
        true
    }

    /// `takeBorn(personId)`: the waiting birth read - its family is the new game's. Answers whether one waits.
    pub fn take_born(&mut self, person_id: &Value, d: &mut dyn LegacyDeps) -> bool {
        let now = d.date_now();
        let b = read_birth(d.tab(), person_id, now);
        if b.is_null() {
            return false;
        }
        let law: &dyn Fn(&Value) -> Value = &look_law;
        let mut f = load_family(d.storage(), &jsv::s_raw(g(Some(&b), "familyId")), law);
        let Some(ix) = (if f.is_null() { None } else { jsv::person_ix(&f, g(Some(&b), "personId")) }) else {
            return false;
        };
        if !is_alive(Some(&f["people"][ix])) {
            return false;
        }
        let cid =
            g(Some(&f["people"][ix]), "characterId").filter(|c| jsv::truthy(Some(c))).map(|c| jsv::s_raw(Some(c)));
        if let Some(c) = cid {
            if d.has_save(&c) != Some(false) {
                return false;
            }
        }
        jsv::set(jsv::person_mut(&mut f, ix), "characterId", Value::Null);
        let pid = g(Some(&f["people"][ix]), "id").cloned().unwrap_or(Value::Null);
        set_current(&mut f, &pid);
        self.born = Some((pid, g(Some(&b), "newborn") == Some(&Value::Bool(true))));
        self.seen = Some(jsv::n(g(Some(&f), "rev")));
        self.replace_family(f);
        true
    }

    /// `placeHere()`: the town the one played stands in, or a place the house holds a home of its own.
    fn place_here(&self, d: &mut dyn LegacyDeps) -> Value {
        let h = d.here(false);
        let t = d.town(&h);
        if jsv::truthy(Some(&t)) {
            return t;
        }
        let hh = Some(&h);
        if !jsv::truthy(hh)
            || jsv::str_of(g(hh, "mode")) == Some("dungeon")
            || !jsv::truthy(g(hh, "region"))
            || !jsv::truthy(g(hh, "loc"))
            || jsv::nullish(g(hh, "mapId"))
        {
            return Value::Null;
        }
        let id = jsv::u(g(hh, "mapId"));
        if jsv::list(Some(&self.family), "houses").iter().any(|x| jsv::u(g(Some(x), "mapId")) == id) {
            json!({ "region": jsv::s(g(hh, "region")), "loc": jsv::s(g(hh, "loc")), "mapId": id })
        } else {
            Value::Null
        }
    }

    /// `onBorn()`: after the born member's chargen, their first day pays and the game is saved there. Answers whether
    /// the birth stands, or none when no birth waited.
    pub fn on_born(&mut self, d: &mut dyn LegacyDeps) -> Option<bool> {
        let (pid, newborn) = self.born.take()?;
        let ix = self.ix_of(Some(&pid))?;
        let seen = self.seen;
        let was = self.family.clone();
        let pend = g(Some(&self.family), "pending");
        if jsv::truthy(pend) && !jsv::strict_eq(g(pend, "fallenId"), Some(&pid)) {
            settle_pending(&mut self.family, ix);
        }
        let entity = d.entity().clone();
        let own = d.own().floor();
        let p = self.person_mut(ix);
        write_player(p, Some(&entity));
        jsv::set(p, "bornOwn", jsv::num(own));
        jsv::set(p, "lived", json!(0));
        let parents = jsv::list(Some(self.person(ix)), "parents").to_vec();
        let standing = parents
            .iter()
            .filter_map(|id| self.ix_of(Some(id)))
            .map(|i| self.person(i))
            .find(|q| jsv::truthy(g(Some(q), "standing")))
            .and_then(|q| g(Some(q), "standing").cloned());
        inherit_standing(d.entity(), standing.as_ref());
        let day = d.regard_day();
        if let Some(rel) = d.regards().filter(|r| r.inherits()) {
            let mut inherit = |id: &str, n: f64| rel.inherit(id, n, day);
            inherit_regards(Some(&mut inherit), standing.as_ref());
        }
        self.touch();
        let here = d.here(false);
        let p = self.person(ix).clone();
        let who = full_name_of(&jsv::s(g(Some(&p), "given")), &jsv::s(g(Some(&p), "surname")));
        if newborn {
            let at = Self::sky_or_now(d);
            self.tell_news("born", &who, g(Some(&here), "mapId"), at);
        }
        let ph = self.place_here(d);
        let loc = g(Some(&ph), "loc")
            .filter(|v| !v.is_null())
            .or_else(|| g(g(Some(&self.family), "seat"), "loc").filter(|v| !v.is_null()))
            .map(|v| jsv::s(Some(v)))
            .unwrap_or_default();
        d.say(text::born(&who, if loc.is_empty() { "the Bay" } else { &loc }));
        self.pay_estate_of(ix, false, d);
        let given = jsv::s(g(Some(&p), "given"));
        if d.save_now() {
            self.store(d);
            clear_birth(d.tab());
            return Some(true);
        }
        let law: &dyn Fn(&Value) -> Value = &look_law;
        self.replace_family(read_family(Some(&was), law));
        self.seen = seen;
        d.say(text::not_born(&given));
        Some(false)
    }

    /// `payEstateOf(p, { write })`: the estate's gold and an elder's bequest paid on the member's days.
    fn pay_estate_of(&mut self, ix: usize, write: bool, d: &mut dyn LegacyDeps) {
        let (due, pieces) = estate_due(self.person(ix));
        if due == 0.0 && pieces.is_empty() {
            return;
        }
        mark_estate_paid(self.person_mut(ix));
        self.touch();
        if due != 0.0 {
            d.pay_estate(due);
            d.say(text::estate(due));
        }
        if !pieces.is_empty() {
            let words: Vec<String> = pieces
                .iter()
                .map(|it| {
                    let w = g(g(Some(it), "heirloom"), "base")
                        .filter(|v| !v.is_null())
                        .or_else(|| g(Some(it), "name").filter(|v| !v.is_null()));
                    w.map_or_else(|| "an heirloom".to_string(), |v| jsv::s(Some(v)))
                })
                .collect();
            d.give_items(pieces);
            for w in words {
                d.say(text::bequest(&w));
            }
        }
        if write {
            self.store(d);
        }
    }

    // ---- the slow tick ----

    /// `tick()`: the host's slow tick. Answers what the host must show (`{ past, fall }`, `{ fall }`), or null.
    pub fn tick(&mut self, d: &mut dyn LegacyDeps) -> Value {
        let health = jsv::n0(g(Some(d.entity()), "health"));
        if self.held.as_ref().is_some_and(|h| !h.ask) && (self.held_over(d) || health > 0.0) {
            self.decide_death(false, d);
        }
        if self.death_seen && health > 0.0 {
            self.death_seen = false;
            self.outcome = Value::Null;
        }
        if !self.has_family() || !d.on() {
            return Value::Null;
        }
        if self.unstored {
            self.store(d);
        }
        if self.held.is_some() {
            return Value::Null;
        }
        if let Some(past) = self.past_person() {
            let fall = if jsv::truthy(g(Some(&self.family), "pending")) { self.fall_outcome() } else { Value::Null };
            return json!({ "past": past, "fall": fall });
        }
        if jsv::truthy(g(Some(&self.family), "pending")) {
            return if Self::chargen_done(d) && self.born.is_none() {
                json!({ "fall": self.fall_outcome() })
            } else {
                Value::Null
            };
        }
        if !Self::chargen_done(d) {
            return Value::Null;
        }
        let Some(ix) = self.current_ix() else { return Value::Null };
        let p = self.person(ix).clone();
        if !is_alive(Some(&p)) || !Self::played_here(&p, d) {
            return Value::Null;
        }
        self.seat_step(d);
        let at = Self::sky_or_now(d);
        let fam = self.family.clone();
        if hear_news(&fam, self.person_mut(ix), at) {
            self.store(d);
        }
        self.pay_estate_of(ix, true, d);
        self.take_deeds(ix, d);
        self.remains_step(d);
        self.wedding_step(ix, d);
        self.children_step(ix, d);
        let lived = json!(self.lived(d));
        let p = &self.person(ix).clone();
        if jsv::str_of(g(Some(&self.family), "model")) == Some(MODEL_ENDURING)
            && !self.elder_said
            && is_elder(Some(p), Some(&lived))
        {
            self.elder_said = true;
            let line = text::elder(&jsv::s(g(Some(p), "given")), age_of(Some(p), Some(&lived)));
            d.say(line);
        }
        Value::Null
    }

    /// The tick's seat: noted at the first town the house stands in, the house named for it, its map id learned.
    fn seat_step(&mut self, d: &mut dyn LegacyDeps) {
        let sur = |f: &Value| g(Some(f), "surname").cloned();
        if !jsv::truthy(g(Some(&self.family), "seat")) {
            let here = d.here(false);
            let t = d.town(&here);
            if jsv::truthy(Some(&t)) {
                jsv::set(&mut self.family, "seat", t.clone());
                let named = name_at_seat(&mut self.family);
                self.touch();
                self.store(d);
                d.say(text::seat(&jsv::s(g(Some(&t), "loc"))));
                if named {
                    d.say(text::named(sur(&self.family).as_ref()));
                }
            }
        } else if name_at_seat(&mut self.family) {
            self.touch();
            self.store(d);
            d.say(text::named(sur(&self.family).as_ref()));
        } else if jsv::nullish(g(g(Some(&self.family), "seat"), "mapId")) {
            let here = d.here(false);
            let t = d.town(&here);
            let seat = g(Some(&self.family), "seat").cloned().unwrap_or(Value::Null);
            if !jsv::nullish(g(Some(&t), "mapId"))
                && jsv::strict_eq(g(Some(&t), "loc"), g(Some(&seat), "loc"))
                && jsv::strict_eq(g(Some(&t), "region"), g(Some(&seat), "region"))
            {
                let m = g(Some(&t), "mapId").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.family.get_mut("seat") {
                    jsv::set(s, "mapId", m);
                }
                self.touch();
                self.store(d);
            }
        }
    }

    /// `takeDeeds(p)`: the dead's deeds taken up by the one who carries the line.
    fn take_deeds(&mut self, ix: usize, d: &mut dyn LegacyDeps) {
        let mut changed = false;
        for h in deeds_due(&self.family, Some(self.person(ix))) {
            let fallen = self.ix_of(g(Some(&h), "by")).map(|i| self.person(i).clone()).unwrap_or(Value::Null);
            let key = house_key_of(Some(&h));
            let Some(r) = d.inherit_house(&h, &fallen) else { return };
            let given = jsv::s(g(Some(&fallen), "given"));
            let loc = jsv::s(g(Some(&h), "location"));
            match r.as_deref() {
                Some("given") => {
                    let p = self.person_mut(ix);
                    if let Some(a) = jsv::ensure(p, "deedsTaken", json!([])).as_array_mut() {
                        a.push(json!(key));
                    }
                    changed = true;
                    d.say(text::deed(&loc, &given));
                }
                Some("gone") => {
                    if let Some(Value::Array(a)) = self.family.get_mut("houses") {
                        a.retain(|x| !same_house(Some(x), Some(&h)));
                    } else {
                        jsv::set(&mut self.family, "houses", json!([]));
                    }
                    changed = true;
                }
                Some("waits") if !self.deeds_said.contains(&key) => {
                    self.deeds_said.insert(key);
                    d.say(text::deed_waits(&loc, &given));
                }
                _ => {}
            }
        }
        if changed {
            self.touch();
            self.store(d);
        }
    }

    // ---- the death quest ----

    fn carried_now(d: &mut dyn LegacyDeps) -> Vec<Value> {
        match d.carried() {
            Some(c) => c.clone(),
            None => jsv::list(Some(d.entity()), "items").to_vec(),
        }
    }
    fn bones_of(&self, r: &Value) -> impl Fn(&Value) -> bool {
        let line = g(Some(&self.family), "id").cloned();
        let of = g(Some(r), "of").cloned();
        move |it: &Value| {
            is_remains_item(Some(it))
                && jsv::strict_eq(g(g(Some(it), "legacyRemains"), "line"), line.as_ref())
                && jsv::strict_eq(g(g(Some(it), "legacyRemains"), "of"), of.as_ref())
        }
    }
    fn mint_bones(&self, r: &Value) -> Value {
        let line = g(Some(&self.family), "id").cloned().unwrap_or(Value::Null);
        let of = g(Some(r), "of").cloned().unwrap_or(Value::Null);
        let name = g(Some(r), "name").cloned().unwrap_or(Value::Null);
        mint_remains_item(&self.rules, &line, &of, &name)
    }
    fn remains_rows(&mut self) -> &mut Vec<Value> {
        let r = jsv::ensure(&mut self.family, "remains", json!([]));
        if !r.is_array() {
            *r = json!([]);
        }
        r.as_array_mut().expect("an array")
    }

    /// `openRemains()`: the rows the one played may seek (a lapsed claim lies again). Answers their indices.
    fn open_remains(&mut self, d: &mut dyn LegacyDeps) -> Vec<usize> {
        let me = self.current_ix().and_then(|i| g(Some(self.person(i)), "id").cloned());
        let carried = Self::carried_now(d);
        let rows = jsv::list(Some(&self.family), "remains").to_vec();
        let mut lapsed = false;
        let mut open = Vec::new();
        for (i, r) in rows.iter().enumerate() {
            let state = jsv::str_of(g(Some(r), "state"));
            if state != Some("lying") && state != Some("taken") {
                continue;
            }
            let by = g(Some(r), "by").filter(|v| !v.is_null());
            if let Some(by) = by {
                let byp = self.ix_of(Some(by)).map(|i| self.person(i));
                let gone = !byp.is_some_and(|p| is_alive(Some(p)) && !Self::retired(p));
                if !jsv::strict_eq(Some(by), me.as_ref()) && gone {
                    let bones = self.bones_of(r);
                    let lies = jsv::list(Some(r), "items").iter().any(&bones) || carried.iter().any(&bones);
                    let fresh = (!lies).then(|| self.mint_bones(r));
                    let row = &mut self.remains_rows()[i];
                    jsv::set(row, "by", Value::Null);
                    jsv::set(row, "state", json!("lying"));
                    if let (Some(b), Some(Value::Array(items))) = (fresh, row.get_mut("items")) {
                        items.insert(0, b);
                    }
                    let items = g(Some(row), "items").cloned().unwrap_or(json!([]));
                    jsv::set(row, "first", items);
                    lapsed = true;
                }
            }
            let row = &self.family["remains"][i];
            let by = g(Some(row), "by");
            if jsv::nullish(by) || jsv::strict_eq(by, me.as_ref()) {
                open.push(i);
            }
        }
        if lapsed {
            self.touch();
            self.store(d);
        }
        open
    }

    /// `claimTouched()`: a list changed since it was opened is the one played's claim.
    fn claim_touched(&mut self) {
        let Some(me) = self.current_ix().and_then(|i| g(Some(self.person(i)), "id").cloned()) else { return };
        let n = jsv::list(Some(&self.family), "remains").len();
        for i in 0..n {
            let r = &self.family["remains"][i];
            let id = key(g(Some(r), "id"));
            if !jsv::nullish(g(Some(r), "by")) {
                continue;
            }
            let Some(pos) = self.opened_sig.iter().position(|(k, _)| *k == id) else { continue };
            if stringify(g(Some(r), "items").unwrap_or(&Value::Null)) == self.opened_sig[pos].1 {
                continue;
            }
            jsv::set(&mut self.remains_rows()[i], "by", me.clone());
            self.opened_sig.remove(pos);
            self.touch();
        }
    }

    /// `readyList(r)`: a list made ready to be taken from - noted as it stands while nobody's.
    fn ready_list(&mut self, i: usize) {
        let r = &self.family["remains"][i];
        let id = key(g(Some(r), "id"));
        if jsv::nullish(g(Some(r), "by")) && !self.opened_sig.iter().any(|(k, _)| *k == id) {
            let sig = stringify(g(Some(r), "items").unwrap_or(&Value::Null));
            self.opened_sig.push((id, sig));
        }
    }

    /// `remainsStep()`: the death quest's step - where the bones say it stands.
    fn remains_step(&mut self, d: &mut dyn LegacyDeps) {
        let me = self.current_ix().and_then(|i| g(Some(self.person(i)), "id").cloned()).unwrap_or(Value::Null);
        for i in self.open_remains(d) {
            let carried = Self::carried_now(d);
            let r = self.family["remains"][i].clone();
            let bones = self.bones_of(&r);
            let in_list = jsv::list(Some(&r), "items").iter().any(&bones);
            let kept = carried.iter().any(&bones);
            let state = jsv::s(g(Some(&r), "state"));
            let name = jsv::s(g(Some(&r), "name"));
            if state == "lying" && !in_list && kept {
                let row = &mut self.remains_rows()[i];
                jsv::set(row, "state", json!("taken"));
                jsv::set(row, "by", me.clone());
                self.touch();
                self.store(d);
                d.say(text::remains_taken(&name));
            } else if !in_list && !kept {
                let b = self.mint_bones(&r);
                let row = &mut self.remains_rows()[i];
                if let Some(Value::Array(items)) = row.get_mut("items") {
                    items.insert(0, b);
                }
                jsv::set(row, "state", json!("lying"));
                self.touch();
                self.store(d);
                if state == "taken" {
                    d.say(text::remains_returned(&name));
                }
            } else if state == "taken" && in_list && !kept {
                jsv::set(&mut self.remains_rows()[i], "state", json!("lying"));
                self.touch();
                self.store(d);
                d.say(text::remains_returned(&name));
            }
            let r = self.family["remains"][i].clone();
            let id = key(g(Some(&r), "id"));
            match jsv::str_of(g(Some(&r), "state")) {
                Some("lying") => {
                    let place = g(Some(&r), "place").cloned().unwrap_or(Value::Null);
                    if !d.at_place(&place) {
                        self.opened_this_visit.remove(&id);
                        continue;
                    }
                    if self.opened_this_visit.contains(&id) || d.in_fight() {
                        continue;
                    }
                    self.ready_list(i);
                    if d.open_remains(&r) {
                        self.opened_this_visit.insert(id);
                        if !jsv::truthy(g(Some(&r), "found")) {
                            jsv::set(&mut self.remains_rows()[i], "found", json!(true));
                            d.say(text::remains_found(&name));
                            self.touch();
                            self.store(d);
                        }
                    }
                }
                Some("taken") if !self.rest_asked.contains(&id) && d.at_rest() && d.ask_rest(&name, &r["id"]) => {
                    self.rest_asked.insert(id);
                }
                _ => {}
            }
        }
        if !d.at_rest() {
            self.rest_asked.clear();
        }
        self.claim_touched();
        let sig: Vec<Value> = jsv::list(Some(&self.family), "remains")
            .iter()
            .map(|r| json!([g(Some(r), "id"), jsv::list(Some(r), "items").len(), g(Some(r), "state")]))
            .collect();
        let sig = stringify(&Value::Array(sig));
        if sig != self.remains_sig {
            if !self.remains_sig.is_empty() {
                self.touch();
                self.store(d);
            }
            self.remains_sig = sig;
        }
    }

    /// `layToRest(r)`: the rest asked for the row `id` answered yes - the bones given up, the heirloom attuned, the
    /// blessing on the one who laid them. Answers whether they were laid.
    pub fn lay_to_rest(&mut self, id: &Value, d: &mut dyn LegacyDeps) -> bool {
        let Some(i) =
            jsv::list(Some(&self.family), "remains").iter().position(|r| jsv::strict_eq(g(Some(r), "id"), Some(id)))
        else {
            return false;
        };
        let r = self.family["remains"][i].clone();
        let carried = Self::carried_now(d);
        let bones = self.bones_of(&r);
        let Some(b) = carried.iter().find(|it| bones(it)).cloned() else { return false };
        if jsv::str_of(g(Some(&r), "state")) != Some("taken") {
            return false;
        }
        d.take_item(&b);
        let name = g(Some(&r), "name").cloned().unwrap_or(Value::Null);
        if let Some(fi) = self.ix_of(g(Some(&r), "of")) {
            let bl = blessing_of(self.person(fi), &name);
            let skill = g(Some(&bl), "skill").cloned().unwrap_or(Value::Null);
            let before = blessed_in(Some(d.entity()), &skill);
            if let Some(a) = jsv::ensure(d.entity(), "legacyBlessings", json!([])).as_array_mut() {
                a.push(bl);
            }
            let after = blessed_in(Some(d.entity()), &skill);
            let word = dfo_sheet::skills::SKILL_NAMES_EN.get(jsv::i(Some(&skill)) as usize).copied().unwrap_or("skill");
            d.say(text::rested(&jsv::s(Some(&name)), word, Some(after - before)));
        }
        let line = g(Some(&self.family), "id").cloned();
        let of = g(Some(&r), "of").cloned();
        let is_ours = |it: &Value| {
            is_heirloom(Some(it))
                && jsv::strict_eq(g(g(Some(it), "heirloom"), "line"), line.as_ref())
                && jsv::strict_eq(g(g(Some(it), "heirloom"), "of"), of.as_ref())
        };
        let attuned = match d.carried() {
            Some(c) => c.iter_mut().find(|it| is_ours(it)).map(|it| {
                attune_heirloom(it);
                it.clone()
            }),
            None => d.entity().get_mut("items").and_then(Value::as_array_mut).and_then(|c| {
                c.iter_mut().find(|it| is_ours(it)).map(|it| {
                    attune_heirloom(it);
                    it.clone()
                })
            }),
        };
        if let Some(h) = attuned {
            let hl = g(Some(&h), "heirloom");
            d.say(text::attuned(&jsv::s(g(hl, "base")), jsv::n(g(hl, "gen"))));
        }
        let now = d.now();
        let row = &mut self.remains_rows()[i];
        jsv::set(row, "state", json!("rested"));
        jsv::set(row, "restedAt", jsv::num(now));
        jsv::set(row, "items", json!([]));
        jsv::del(row, "first");
        let here = d.here(false);
        let at = Self::sky_or_now(d);
        self.tell_news("rested", &jsv::s(Some(&name)), g(Some(&here), "mapId"), at);
        self.touch();
        self.store(d);
        true
    }

    // ---- courting, the wedding, children ----

    fn own_day(d: &mut dyn LegacyDeps) -> f64 {
        day_of(Some(&json!(d.own())))
    }

    /// `weddingStep(p)`: the wedding asked at the temple of the betrothed's town, once a visit.
    fn wedding_step(&mut self, ix: usize, d: &mut dyn LegacyDeps) {
        let b = betrothal_of(self.person(ix));
        let Some(temple) = d.temple_of() else {
            self.wedding_asked = false;
            return;
        };
        let Some((rid, c)) = b else { return };
        if self.wedding_asked || dfo_items::js::to_uint32(temple) != jsv::u(g(Some(&c), "mapId")) {
            return;
        }
        let house = g(Some(&self.family), "surname").cloned().unwrap_or(Value::Null);
        if d.ask_wed(&jsv::s(g(Some(&c), "name")), &house) {
            self.wedding_asked = true;
            let pid = g(Some(self.person(ix)), "id").cloned().unwrap_or(Value::Null);
            self.wed_ask = Some((pid, rid, c));
        }
    }

    /// `weddingNow(p, rid, c, takeName)`: the wedding asked answered. Answers the spouse's index, or none.
    pub fn wedding_now(&mut self, take_name: bool, d: &mut dyn LegacyDeps) -> Option<usize> {
        let (pid, rid, c) = self.wed_ask.clone()?;
        let ix = self.ix_of(Some(&pid))?;
        if spouse_of(&self.family, ix).is_some() || betrothal_of(self.person(ix)).is_none() {
            return None;
        }
        let name = jsv::s(g(Some(&c), "name"));
        if resident_in_house(&self.family, Some(&json!(rid))) {
            forget_courtship(self.person_mut(ix), &rid);
            self.touch();
            self.store(d);
            d.say(text::wed_elsewhere(&split_name(Some(&json!(name))).0));
            return None;
        }
        let nn = |k: &str| g(Some(&c), k).cloned().unwrap_or(Value::Null);
        let res = json!({ "id": rid, "name": name, "sex": nn("sex"), "race": nn("race"), "face": nn("face"), "mapId": nn("mapId") });
        let now = jsv::num(d.now());
        let s = wed(&mut self.family, ix, &res, now, take_name)?;
        let day = Self::own_day(d);
        jsv::set(self.person_mut(ix), "childDay", jsv::num(day));
        let sp = self.person(s).clone();
        let who = full_name_of(&jsv::s(g(Some(&sp), "given")), &jsv::s(g(Some(&sp), "surname")));
        let at = Self::sky_or_now(d);
        self.tell_news("wed", &who, g(Some(&c), "mapId"), at);
        self.touch();
        self.store(d);
        let house = g(Some(&self.family), "surname").cloned();
        d.say(marriage_text::wed(&who, house.as_ref()));
        Some(s)
    }

    /// `childrenStep(p)`: children on the one played's own clock, while the spouse lives.
    fn children_step(&mut self, ix: usize, d: &mut dyn LegacyDeps) {
        let rev = g(Some(&self.family), "rev").cloned();
        let day = Self::own_day(d);
        let now = jsv::num(d.now());
        let settings = self.settings.clone();
        let kid = {
            let mut rng = || d.rng();
            let mut b = Birth { rng: &mut rng, banks: &mut self.banks, at: now, settings: Some(&settings) };
            child_step(&mut self.family, ix, day, &mut b)
        };
        if let Some(k) = kid {
            let kid = self.person(k).clone();
            let sp = spouse_of(&self.family, ix).map(|s| self.person(s).clone()).unwrap_or(Value::Null);
            d.say(child_line(&kid, &sp));
            let line = line_surname_of(Some(&self.family), Some(self.person(ix)));
            let ks = jsv::s(g(Some(&kid), "surname"));
            let kg = jsv::s(g(Some(&kid), "given"));
            if !line.is_empty() && jsv::truthy(g(Some(&kid), "surname")) && ks != line {
                d.say(text::lore(&kg, &line, &ks));
            }
            let at = Self::sky_or_now(d);
            self.tell_news("born", &full_name_of(&kg, &ks), g(Some(&sp), "mapId"), at);
        }
        if g(Some(&self.family), "rev") != rev.as_ref() {
            self.store(d);
        }
    }

    // ---- the elder's mantle ----

    /// `mantleRefusal()`: why the played elder may not pass the mantle now, or none.
    pub fn mantle_refusal(&self, d: &mut dyn LegacyDeps) -> Option<String> {
        let p = self.current_ix().map(|i| self.person(i));
        let Some(p) = p.filter(|_| self.past.is_none() && d.on()) else {
            return Some("Only an Enduring house passes its mantle.".into());
        };
        if jsv::str_of(g(Some(&self.family), "model")) != Some(MODEL_ENDURING) {
            return Some("Only an Enduring house passes its mantle.".into());
        }
        if jsv::truthy(g(Some(&self.family), "pending")) {
            return Some(text::PENDING.into());
        }
        let lived = json!(self.lived(d));
        if !is_elder(Some(p), Some(&lived)) {
            return Some(format!("{} is not yet an elder of the house.", jsv::s(g(Some(p), "given"))));
        }
        if d.in_fight() {
            return Some(text::FIGHT.into());
        }
        None
    }

    /// `passMantle()`: an Enduring elder retires and hands their heirloom down. Answers `{ ok, why }` or
    /// `{ ok, outcome }`.
    pub fn pass_mantle(&mut self, d: &mut dyn LegacyDeps) -> Value {
        if let Some(why) = self.mantle_refusal(d) {
            return json!({ "ok": false, "why": why });
        }
        let Some(ix) = self.current_ix() else { return json!({ "ok": false, "why": "none" }) };
        self.write_current(d);
        let at = jsv::num(d.now());
        let items = jsv::list(Some(d.entity()), "items").to_vec();
        let p = self.person(ix).clone();
        let name = json!(full_name_of(&jsv::s(g(Some(&p), "given")), &jsv::s(g(Some(&p), "surname"))));
        let line = g(Some(&self.family), "id").cloned().unwrap_or(Value::Null);
        let house = g(Some(&self.family), "surname").cloned().unwrap_or(Value::Null);
        let pid = g(Some(&p), "id").cloned().unwrap_or(Value::Null);
        let bequest: Vec<Value> = pick_heirloom(&self.rules, &items)
            .map(|piece| mark_heirloom(&self.rules, piece, &line, &house, &pid, &name))
            .into_iter()
            .collect();
        jsv::set(self.person_mut(ix), "retired", at.clone());
        jsv::set(&mut self.family, "pending", json!({ "fallenId": pid, "at": at, "estate": 0, "bequest": bequest }));
        self.touch();
        if !d.save_now() {
            jsv::set(self.person_mut(ix), "retired", Value::Null);
            jsv::set(&mut self.family, "pending", Value::Null);
            self.touch();
            return json!({ "ok": false, "why": text::NOT_SAVED });
        }
        self.store(d);
        self.entomb(false, false, d);
        self.past = Some(json!({ "id": pid }));
        self.past_gen = self.family_gen;
        json!({ "ok": true, "outcome": self.fall_outcome() })
    }

    // ---- the talk ----

    /// `topicRows(res, ctx)`'s rows for a Living World resident: each row's topic (`court`, ..., or `deed:<kind>`).
    pub fn topic_rows(&self, res: &Value, regard: f64, d: &mut dyn LegacyDeps) -> Vec<String> {
        let Some(ix) = self.current_ix() else { return Vec::new() };
        if self.past.is_some() || !d.on() || !Self::played_here(self.person(ix), d) || !jsv::truthy(g(Some(res), "id"))
        {
            return Vec::new();
        }
        let mut rows: Vec<String> = topics_for(&self.family, Some(ix), res, jsv::i(Some(&json!(regard))) as f64)
            .iter()
            .map(|t| t.to_string())
            .collect();
        if d.regards().is_some() {
            rows.extend(deeds_for(&self.family, Some(ix), res).iter().map(|k| format!("deed:{k}")));
        }
        rows
    }

    /// A row's label.
    pub fn row_label(topic: &str) -> String {
        match topic.strip_prefix("deed:") {
            Some(k) => deed_label(k),
            None => topic_label(topic).to_string(),
        }
    }

    /// A row's question in the talk's tone.
    pub fn row_question(topic: &str, tone: Option<&Value>) -> String {
        match topic.strip_prefix("deed:") {
            Some(k) => deed_question(k, tone).to_string(),
            None => topic_question(topic, tone).to_string(),
        }
    }

    /// A row answered: `answerTopic` or, for a deed, `answerDeed` (`heard` the talk's tone, heard as it lands).
    #[allow(clippy::too_many_arguments)]
    pub fn answer_row(
        &mut self,
        topic: &str,
        res: &Value,
        taste: f64,
        ctx: &Value,
        heard: &mut dyn FnMut(),
        d: &mut dyn LegacyDeps,
    ) -> String {
        match topic.strip_prefix("deed:") {
            Some(k) => self.answer_deed(k, res, taste, heard, d),
            None => self.answer_topic(topic, res, taste, ctx, d),
        }
    }

    /// `answerDeed(kind, res, taste, heard)`: a deed done - refused, once a day, a gift's gold taken; the regard noted
    /// and a courtship warmed.
    pub fn answer_deed(
        &mut self,
        kind: &str,
        res: &Value,
        taste: f64,
        heard: &mut dyn FnMut(),
        d: &mut dyn LegacyDeps,
    ) -> String {
        let me = self.current_ix();
        let rday = d.regard_day();
        let Some(rel) = d.regards() else { return String::new() };
        let day = rel.today().unwrap_or(rday);
        let Some(ix) = me else { return String::new() };
        let rid = key(g(Some(res), "id"));
        let was = rel.regard(&rid, day);
        let first = split_name(g(Some(res), "name")).0;
        let spouse = spouse_of(&self.family, ix)
            .is_some_and(|s| jsv::strict_eq(g(Some(self.person(s)), "residentId"), g(Some(res), "id")));
        let courtship =
            if spouse { None } else { g(g(Some(self.person(ix)), "courting"), &rid).filter(|v| !v.is_null()).cloned() };
        if let Some(why) = deed_refusal(kind, was, courtship.as_ref(), spouse) {
            return if why == "friend" { deed_text::not_friend(&first) } else { deed_text::not_courting(&first) };
        }
        if rel.deed_day(&rid, kind) == Some(day) {
            return deed_text::again(&first);
        }
        let gift = kind == "gift";
        let purse = dfo_rulesd::systems::act_place::total_gold_amount(d.entity());
        if gift && purse.partial_cmp(&GIFT_GOLD).is_none_or(|o| o == std::cmp::Ordering::Less) {
            return deed_text::poor(&first);
        }
        heard();
        if gift {
            dfo_rulesd::systems::act_place::deduct_gold(d.entity(), GIFT_GOLD);
        }
        let Some(rel) = d.regards() else { return String::new() };
        let after = rel.note(&rid, kind, day, deed_regard(kind, taste));
        let warmable = courtship.as_ref().is_some_and(|c| {
            jsv::truthy(Some(c))
                && !jsv::truthy(g(Some(c), "betrothed"))
                && !dfo_tail::legacy::marriage::deed_done_on(Some(c), kind, day)
        });
        let warm = if warmable {
            let n = jsv::num(deed_affection(kind, taste));
            warm_courtship(self.person_mut(ix), &rid, Some(&n), Some(kind), Some(&jsv::num(day)))
        } else {
            Value::Null
        };
        if jsv::truthy(g(Some(&warm), "warmed")) {
            self.touch();
            self.store(d);
        }
        let line = if kind == "compliment" && taste < 0.0 {
            deed_text::flat(&first)
        } else {
            match kind {
                "compliment" => deed_text::compliment(&first),
                "gift" => deed_text::gift(&first),
                "embrace" => deed_text::embrace(&first),
                _ => deed_text::kiss(&first),
            }
        };
        let aff = (!warm.is_null()).then(|| jsv::n(g(Some(&warm), "affection")));
        let warmed = g(Some(&warm), "warmed").filter(|v| !v.is_null()).map_or(0.0, |v| jsv::n(Some(v)));
        format!("{line} {}", deed_tally(after, after - was, aff, warmed))
    }

    /// `answerTopic(t, res, taste, ctx)`: the courtship, the proposal, the wedding's word, the family.
    pub fn answer_topic(&mut self, t: &str, res: &Value, taste: f64, ctx: &Value, d: &mut dyn LegacyDeps) -> String {
        let Some(ix) = self.current_ix() else { return String::new() };
        let first = split_name(g(Some(res), "name")).0;
        let rid = key(g(Some(res), "id"));
        if t == TOPIC_COURT {
            let day = Self::own_day(d);
            let roll = d.rng();
            let nn = |k: &str| g(Some(ctx), k).cloned().unwrap_or(Value::Null);
            let mut o = json!({ "day": jsv::num(day), "townName": nn("townName"), "taste": jsv::num(taste), "roll": jsv::num(roll) });
            for k in ["personality", "etiquette"] {
                if let Some(v) = g(Some(ctx), k).filter(|v| !v.is_null()) {
                    jsv::set(&mut o, k, v.clone());
                }
            }
            let r = court(self.person_mut(ix), res, &o);
            let again = jsv::truthy(g(Some(&r), "again"));
            if !again {
                self.touch();
                self.store(d);
            }
            return if again {
                marriage_text::again(&first)
            } else if jsv::truthy(g(Some(&r), "cooled")) {
                marriage_text::cooled(&first)
            } else {
                marriage_text::courted(&first, jsv::n(g(Some(&r), "affection")))
            };
        }
        let town = |h: &Self| jsv::s(g(g(g(Some(h.person(ix)), "courting"), &rid), "town").filter(|v| !v.is_null()));
        if t == TOPIC_PROPOSE {
            if !propose(self.person_mut(ix), &rid) {
                return marriage_text::again(&first);
            }
            self.touch();
            self.store(d);
            return marriage_text::accepted(&first, &town(self));
        }
        if t == TOPIC_WEDDING {
            return marriage_text::wedding(&town(self));
        }
        let n =
            spouse_of(&self.family, ix).map_or(0, |s| children_together(&self.family, self.person(ix), self.person(s)));
        marriage_text::family(n)
    }

    /// `current()`: the one played's person, or none.
    pub fn current(&self) -> Option<&Value> {
        if !self.has_family() {
            return None;
        }
        current_of(&self.family)
    }
}
