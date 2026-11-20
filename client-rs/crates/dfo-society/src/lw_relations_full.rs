//! The rest of a character's living-world record (`src/systems/livingWorld/relations.js` past the regards, and `src/systems/livingWorld/regardClock.js`): turns of
//! fate, hand deaths, marks, tales, the road's records, the saved shape, and regards in the character's own days.
//! The regards themselves are [`crate::regard::Relations`]'s.
//!
//! CLIENT-DECIDES: the client writes it all into its own save: a counter's gone wares and coin (src/systems/livingWorld/relations.js:395
//! `setWares`), crimes reported (:420 `report`) and the escort's pay (:447 `setEscort`).
//!
//! Full paths of the JS this module ports: `src/systems/livingWorld/regardClock.js`.

use crate::jstext::js_len;
use crate::regard::{regard_day_of, regard_standing, Entries, Regard, Relations, EASE_PER_DAY};
use dfo_sheet::js::{is_safe_integer, max, min, to_int32};
use dfo_sheet::jsval::JsNum;
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// The save's record's vendor.
pub const LIVING_WORLD_VENDOR: &str = "LivingWorld";
/// The kinds of a character's turns of fate, and the most kept of each.
pub const TURN_KINDS: [&str; 4] = ["spared", "fallen", "won", "lost"];
pub const TURNS_MAX: usize = 200;
/// How many of the last turns are kept with their versions.
pub const TURNS_RECENT: usize = 64;
/// The hand deaths, and the longest name one keeps.
pub const HAND_KINDS: [&str; 3] = ["slain", "died", "killed"];
pub const HAND_NAME_MAX: usize = 60;
/// The marks of what the living world laid in the character's world.
pub const MARK_KINDS: [&str; 3] = ["laid", "heard", "looted"];
/// The tales the towns tell of the character.
pub const TALE_KINDS: [&str; 3] = ["home", "routed", "held"];
/// The road's records: the most counters and reports kept.
pub const WARES_MAX: usize = 40;
pub const REPORTS_MAX: usize = 40;
/// src/systems/region/regionConditions.js `REGION_COUNT`: the map's regions.
pub const REGION_COUNT: f64 = 71.0;
/// src/systems/crimes.js `CRIMES`, None aside: a report's crime is one of these.
pub const CRIME_FIRST: f64 = 1.0;
pub const CRIME_LAST: f64 = 15.0;
/// src/systems/livingWorld/regardClock.js: the record's mark that its stamps are the character's own days, and the friends made said at most.
pub const REGARD_CLOCK: &str = "own";
pub const FRIENDS_SAID_MAX: usize = 6;

fn id_ok(id: &str) -> bool {
    (1..=40).contains(&js_len(id))
}

fn turn_ok(key: &str) -> bool {
    (1..=80).contains(&js_len(key))
}

fn crime_ok(c: f64) -> bool {
    c.fract() == 0.0 && (CRIME_FIRST..=CRIME_LAST).contains(&c)
}

fn report_ok(crime: f64, region: f64) -> bool {
    crime_ok(crime) && is_safe_integer(region) && region >= 0.0 && region < REGION_COUNT
}

fn place_ok(v: &Value) -> Option<f64> {
    v.as_f64().filter(|i| is_safe_integer(*i) && *i >= 0.0 && *i < 1000.0)
}

/// A name a record keeps: a string's first `HAND_NAME_MAX` UTF-16 units, else none.
fn name_ok(who: Option<&Value>) -> String {
    match who {
        Some(Value::String(s)) => {
            let units: Vec<u16> = s.encode_utf16().take(HAND_NAME_MAX).collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::new(),
    }
}

fn jsnum(v: Option<&Value>) -> f64 {
    v.map_or(f64::NAN, |v| JsNum::from_value(v).num())
}

fn n(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

/// A hand death or a tale: its minute, whether it was seen, the name it tells of.
#[derive(Clone, Debug, PartialEq)]
pub struct Hand {
    pub t: f64,
    pub seen: bool,
    pub who: String,
}

/// A caravan's counter as the character left it: the places gone from its shelf, the stacks partly taken (place,
/// what is left), the coin its purse paid out and the minute the character robbed it.
#[derive(Clone, Debug, PartialEq)]
pub struct Wares {
    pub gone: Vec<f64>,
    pub left: Vec<(f64, f64)>,
    pub coin: f64,
    pub robbed: Option<f64>,
}

/// A crime a witness carries to a town.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub crime: f64,
    pub region: f64,
    pub at: f64,
    pub who: String,
    pub witnesses: Vec<String>,
    pub trip: Option<String>,
}

/// The escort the character is hired on; `near` the last minute it was with the party.
#[derive(Clone, Debug, PartialEq)]
pub struct Escort {
    pub trip: String,
    pub t: f64,
    pub pay: f64,
    pub fights: f64,
    pub leader: String,
    pub to: f64,
    pub near: Option<f64>,
}

/// What a turn records beside its key: its minute, whether it was seen, the name it tells of.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnAt {
    pub t: f64,
    pub seen: bool,
    pub who: Option<String>,
}

/// A turn made, with the version it made.
#[derive(Clone, Debug, PartialEq)]
pub struct Recent {
    pub v: f64,
    pub kind: &'static str,
    pub key: String,
}

/// The places gone and the stacks partly taken, as a record or a host lists them.
fn gone_of(list: &[Value]) -> (Vec<f64>, Vec<(f64, f64)>) {
    let mut gone: Vec<f64> = Vec::new();
    for p in list.iter().filter_map(place_ok) {
        if !gone.contains(&p) {
            gone.push(p);
        }
    }
    let mut left: Vec<(f64, f64)> = Vec::new();
    for e in list.iter().filter_map(Value::as_array) {
        let (Some(p), Some(c)) = (e.first().and_then(place_ok), e.get(1).and_then(Value::as_f64)) else { continue };
        if !(is_safe_integer(c) && c >= 1.0 && c < 1e6) {
            continue;
        }
        match left.iter_mut().find(|x| x.0 == p) {
            Some(x) => x.1 = c,
            None => left.push((p, c)),
        }
    }
    (gone, left)
}

/// A kept list's newest `max` (the JS's `slice(-max)`).
fn last_of(list: &[Value], most: usize) -> &[Value] {
    &list[list.len().saturating_sub(most)..]
}

fn put<T>(list: &mut Vec<(String, T)>, key: String, v: T) {
    match list.iter_mut().find(|(k, _)| *k == key) {
        Some(e) => e.1 = v,
        None => list.push((key, v)),
    }
}

/// One character's record of the living world: the regards and everything beside them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelationsFull {
    pub people: Relations,
    turns: [Vec<String>; 4],
    hands: [Vec<(String, Hand)>; 3],
    marks: [Vec<String>; 3],
    tales: [Vec<(String, Hand)>; 3],
    turns_version: f64,
    recent: Vec<Recent>,
    wares: Vec<(String, Wares)>,
    reports: Vec<Report>,
    escort: Option<Escort>,
}

impl RelationsFull {
    /// `createRelations(record)` from a save's record JSON. Text that is not JSON gives nobody known and nothing kept.
    pub fn from_record_json(json: &str) -> RelationsFull {
        let mut rec: Value = serde_json::from_str(json).unwrap_or(Value::Null);
        // JS reads a list of people by its indices, as `Object.entries` does
        if let Some(Value::Array(list)) = rec.get("people") {
            let keyed: Map<String, Value> = list.iter().enumerate().map(|(i, e)| (i.to_string(), e.clone())).collect();
            rec["people"] = Value::Object(keyed);
            return RelationsFull::from_parts(Relations::from_record_json(&rec.to_string()), &rec);
        }
        RelationsFull::from_parts(Relations::from_record_json(json), &rec)
    }

    /// The record's regards (already read) and the rest of it.
    fn from_parts(people: Relations, rec: &Value) -> RelationsFull {
        let mut out = RelationsFull { people, ..RelationsFull::default() };
        if rec.get("v").and_then(Value::as_f64) != Some(1.0) {
            return out;
        }
        if let Some(road) = rec.get("road").filter(|r| r.is_object()) {
            out.read_road(road);
        }
        if let Some(turns) = rec.get("turns").filter(|t| t.is_object()) {
            out.read_turns(turns);
        }
        out
    }

    fn read_road(&mut self, road: &Value) {
        for e in road.get("wares").and_then(Value::as_array).map_or(&[][..], |w| last_of(w, WARES_MAX)) {
            let e = e.as_array().map_or(&[][..], |a| &a[..]);
            let (Some(Value::String(id)), Some(Value::Array(gone))) = (e.first(), e.get(1)) else { continue };
            if !turn_ok(id) {
                continue;
            }
            let (g, left) = gone_of(gone);
            let coin = jsnum(e.get(2));
            let robbed =
                e.get(3).filter(|r| !r.is_null()).map(|r| JsNum::from_value(r).num()).filter(|r| r.is_finite());
            put(
                &mut self.wares,
                id.clone(),
                Wares { gone: g, left, coin: if coin.is_finite() { max(0.0, coin) } else { 0.0 }, robbed },
            );
        }
        for e in road.get("reports").and_then(Value::as_array).map_or(&[][..], |w| last_of(w, REPORTS_MAX)) {
            let e = e.as_array().map_or(&[][..], |a| &a[..]);
            let (Some(crime), Some(region)) = (e.first().and_then(Value::as_f64), e.get(1).and_then(Value::as_f64))
            else {
                continue;
            };
            let at = jsnum(e.get(2));
            let Some(Value::String(witnesses)) = e.get(4) else { continue };
            if !report_ok(crime, region) || !at.is_finite() {
                continue;
            }
            self.reports.push(Report {
                crime,
                region,
                at,
                who: name_ok(e.get(3)),
                witnesses: witnesses.split(',').filter(|w| id_ok(w)).map(String::from).collect(),
                trip: e.get(5).and_then(Value::as_str).filter(|t| turn_ok(t)).map(String::from),
            });
        }
        if let Some(e) = road.get("escort").and_then(Value::as_array) {
            let (t, pay) = (jsnum(e.get(1)), jsnum(e.get(2)));
            if let (Some(Value::String(trip)), Some(Value::String(leader))) = (e.first(), e.get(4)) {
                if turn_ok(trip) && t.is_finite() && pay.is_finite() && id_ok(leader) {
                    self.escort = Some(Escort {
                        trip: trip.clone(),
                        t,
                        pay: max(0.0, pay),
                        fights: max(0.0, f64::from(to_int32(jsnum(e.get(3))))),
                        leader: leader.clone(),
                        to: f64::from(to_int32(jsnum(e.get(5)))),
                        near: e
                            .get(6)
                            .filter(|r| !r.is_null())
                            .map(|r| JsNum::from_value(r).num())
                            .filter(|r| r.is_finite()),
                    });
                }
            }
        }
    }

    fn read_turns(&mut self, turns: &Value) {
        let list = |k: &str| turns.get(k).and_then(Value::as_array).map(|l| last_of(l, TURNS_MAX).to_vec());
        for (i, k) in TURN_KINDS.iter().enumerate() {
            for key in list(k).unwrap_or_default().iter().filter_map(Value::as_str).filter(|k| turn_ok(k)) {
                if !self.turns[i].iter().any(|x| x == key) {
                    self.turns[i].push(key.into());
                }
            }
        }
        for (i, k) in MARK_KINDS.iter().enumerate() {
            for key in list(k).unwrap_or_default().iter().filter_map(Value::as_str).filter(|k| turn_ok(k)) {
                if !self.marks[i].iter().any(|x| x == key) {
                    self.marks[i].push(key.into());
                }
            }
        }
        for (i, k) in TALE_KINDS.iter().enumerate() {
            for e in list(k).unwrap_or_default() {
                let e = e.as_array().cloned().unwrap_or_default();
                let Some(Value::String(key)) = e.first() else { continue };
                let t = jsnum(e.get(1));
                if turn_ok(key) && t.is_finite() {
                    put(&mut self.tales[i], key.clone(), Hand { t, seen: true, who: name_ok(e.get(2)) });
                }
            }
        }
        for (i, k) in HAND_KINDS.iter().enumerate() {
            for e in list(k).unwrap_or_default() {
                let e = e.as_array().cloned().unwrap_or_default();
                let Some(Value::String(key)) = e.first() else { continue };
                let t = jsnum(e.get(1));
                let seen = match e.get(2) {
                    None | Some(Value::Null) => false,
                    Some(Value::Bool(b)) => *b,
                    Some(Value::Number(x)) => x.as_f64().is_some_and(|x| x != 0.0),
                    Some(Value::String(s)) => !s.is_empty(),
                    Some(_) => true,
                };
                if turn_ok(key) && t.is_finite() {
                    put(&mut self.hands[i], key.clone(), Hand { t, seen, who: name_ok(e.get(3)) });
                }
            }
        }
    }

    /// The regard of `id` on `day` (0 for a stranger).
    pub fn regard(&self, id: &str, day: f64) -> f64 {
        self.people.regard(id, day)
    }
    pub fn standing(&self, id: &str, day: f64) -> &'static str {
        self.people.standing(id, day)
    }
    pub fn known(&self, id: &str) -> bool {
        self.people.known(id)
    }
    pub fn deed_day(&self, id: &str, kind: &str) -> Option<f64> {
        self.people.deed_day(id, kind)
    }
    pub fn note(&mut self, id: &str, kind: &str, day: f64, amount: Option<f64>) -> f64 {
        self.people.note(id, kind, day, amount)
    }
    pub fn inherit(&mut self, id: &str, amount: f64, day: f64) -> f64 {
        self.people.inherit(id, amount, day)
    }
    pub fn seen(&mut self, id: &str, day: f64) {
        self.people.seen(id, day)
    }
    /// Everyone known, in the order first met.
    pub fn entries(&self) -> &[(String, Regard)] {
        &self.people.people
    }
    pub fn size(&self) -> usize {
        self.people.people.len()
    }

    fn noted(&mut self, kind: &'static str, key: &str) {
        self.turns_version += 1.0;
        self.recent.push(Recent { v: self.turns_version, kind, key: key.into() });
        if self.recent.len() > TURNS_RECENT {
            self.recent.remove(0);
        }
    }

    /// `turn(kind, key, at)`: a turn of fate, a hand death, a mark or a tale this character made. Answers whether it
    /// was new.
    pub fn turn(&mut self, kind: &str, key: &str, at: Option<&TurnAt>) -> bool {
        let kept_hand = |at: Option<&TurnAt>, seen: Option<bool>| {
            at.filter(|a| a.t.is_finite()).map(|a| Hand {
                t: a.t,
                seen: seen.unwrap_or(a.seen),
                who: name_ok(a.who.as_ref().map(|w| Value::String(w.clone())).as_ref()),
            })
        };
        if let Some(i) = TALE_KINDS.iter().position(|k| *k == kind) {
            let Some(h) = kept_hand(at, Some(true)) else { return false };
            if !turn_ok(key) || self.tales[i].iter().any(|(k, _)| k == key) {
                return false;
            }
            self.tales[i].push((key.into(), h));
            if self.tales[i].len() > TURNS_MAX {
                self.tales[i].remove(0);
            }
            self.noted(TALE_KINDS[i], key);
            return true;
        }
        if let Some(i) = HAND_KINDS.iter().position(|k| *k == kind) {
            let Some(h) = kept_hand(at, None) else { return false };
            if !turn_ok(key) || self.hands[i].iter().any(|(k, _)| k == key) {
                return false;
            }
            self.hands[i].push((key.into(), h));
            if self.hands[i].len() > TURNS_MAX {
                self.hands[i].remove(0);
            }
            self.noted(HAND_KINDS[i], key);
            return true;
        }
        let (set, name) = if let Some(i) = TURN_KINDS.iter().position(|k| *k == kind) {
            (&mut self.turns[i], TURN_KINDS[i])
        } else if let Some(i) = MARK_KINDS.iter().position(|k| *k == kind) {
            (&mut self.marks[i], MARK_KINDS[i])
        } else {
            return false;
        };
        if !turn_ok(key) || set.iter().any(|k| k == key) {
            return false;
        }
        set.push(key.into());
        if set.len() > TURNS_MAX {
            set.remove(0);
        }
        self.noted(name, key);
        true
    }

    /// The keys of a turn's or a mark's kind, oldest first.
    pub fn turn_keys(&self, kind: &str) -> &[String] {
        if let Some(i) = TURN_KINDS.iter().position(|k| *k == kind) {
            &self.turns[i]
        } else if let Some(i) = MARK_KINDS.iter().position(|k| *k == kind) {
            &self.marks[i]
        } else {
            &[]
        }
    }

    /// A hand death's or a tale's kind, oldest first.
    pub fn hand_list(&self, kind: &str) -> &[(String, Hand)] {
        if let Some(i) = HAND_KINDS.iter().position(|k| *k == kind) {
            &self.hands[i]
        } else if let Some(i) = TALE_KINDS.iter().position(|k| *k == kind) {
            &self.tales[i]
        } else {
            &[]
        }
    }

    /// `turnsVersion()`: bumped at each new turn.
    pub fn turns_version(&self) -> f64 {
        self.turns_version
    }

    /// `turnsSince(v)`: the turns made since version `v` (oldest first), or none when more were made than are kept.
    pub fn turns_since(&self, v: f64) -> Option<Vec<Recent>> {
        if v >= self.turns_version {
            return Some(Vec::new());
        }
        match self.recent.first() {
            Some(r) if r.v <= v + 1.0 => Some(self.recent.iter().filter(|r| r.v > v).cloned().collect()),
            _ => None,
        }
    }

    /// `wares(tripId)`: a caravan's counter as this character left it.
    pub fn wares(&self, trip_id: &str) -> Option<&Wares> {
        self.wares.iter().find(|(k, _)| k == trip_id).map(|(_, w)| w)
    }

    /// `setWares(tripId, gone, coin, robbed)`: the counter left so (`gone` the places, and `[place, count]` for a
    /// stack partly taken). Past `WARES_MAX`, a counter not robbed leaves first while the robbed are half or fewer.
    pub fn set_wares(&mut self, trip_id: &str, gone: &[Value], coin: f64, robbed: Option<f64>) {
        if !turn_ok(trip_id) {
            return;
        }
        self.wares.retain(|(k, _)| k != trip_id);
        let (g, left) = gone_of(gone);
        let coin = if coin.is_nan() || coin == 0.0 { 0.0 } else { coin };
        self.wares.push((
            trip_id.into(),
            Wares { gone: g, left, coin: max(0.0, coin), robbed: robbed.filter(|r| r.is_finite()) },
        ));
        while self.wares.len() > WARES_MAX {
            let robbed_ids: Vec<usize> = (0..self.wares.len()).filter(|&i| self.wares[i].1.robbed.is_some()).collect();
            let out = if robbed_ids.len() > WARES_MAX / 2 {
                robbed_ids.first().copied()
            } else {
                self.wares.iter().position(|(_, w)| w.robbed.is_none())
            };
            self.wares.remove(out.unwrap_or(0));
        }
    }

    /// `reports()`: the crimes witnesses are carrying.
    pub fn reports(&self) -> &[Report] {
        &self.reports
    }

    /// `report(r, isVoid)`: a crime a witness carries. Past `REPORTS_MAX` a void one (the host's word) leaves first,
    /// else the oldest.
    pub fn report(&mut self, r: Report, is_void: Option<&dyn Fn(&Report) -> bool>) -> bool {
        if !report_ok(r.crime, r.region) || !r.at.is_finite() {
            return false;
        }
        let who = name_ok(Some(&Value::String(r.who.clone())));
        let witnesses = r.witnesses.into_iter().filter(|w| id_ok(w)).collect();
        let trip = r.trip.filter(|t| turn_ok(t));
        self.reports.push(Report { crime: r.crime, region: r.region, at: r.at, who, witnesses, trip });
        while self.reports.len() > REPORTS_MAX {
            let i = is_void.and_then(|f| self.reports.iter().position(f)).unwrap_or(0);
            self.reports.remove(i);
        }
        true
    }

    /// `dropReport(r)`: a report charged or void (the first equal to it).
    pub fn drop_report(&mut self, r: &Report) {
        if let Some(i) = self.reports.iter().position(|x| x == r) {
            self.reports.remove(i);
        }
    }

    /// `escort()`.
    pub fn escort(&self) -> Option<&Escort> {
        self.escort.as_ref()
    }

    /// `setEscort(c)`: hired on, or done (none).
    pub fn set_escort(&mut self, c: Option<Escort>) {
        let or0 = |x: f64| if x.is_nan() { 0.0 } else { x };
        self.escort = c.filter(|c| turn_ok(&c.trip) && id_ok(&c.leader)).map(|c| Escort {
            trip: c.trip,
            t: or0(c.t),
            pay: max(0.0, or0(c.pay)),
            fights: max(0.0, f64::from(to_int32(c.fights))),
            leader: c.leader,
            to: f64::from(to_int32(c.to)),
            near: c.near.filter(|x| x.is_finite()),
        });
    }

    /// `snapshot()`: the save's record.
    pub fn snapshot(&self) -> Value {
        let mut people = Map::new();
        for (id, m) in self.people.snapshot_people() {
            people.insert(id, Value::Object(m));
        }
        let mut out = Map::new();
        out.insert("v".into(), json!(1));
        out.insert("people".into(), Value::Object(people));
        let hand_out = |l: &[(String, Hand)], seen: bool| -> Value {
            Value::Array(
                l.iter()
                    .map(|(k, h)| {
                        if seen {
                            json!([k, n(h.t), if h.seen { 1 } else { 0 }, h.who])
                        } else {
                            json!([k, n(h.t), h.who])
                        }
                    })
                    .collect(),
            )
        };
        let mut turns = Map::new();
        let any = self.turns.iter().any(|t| !t.is_empty())
            || self.hands.iter().any(|t| !t.is_empty())
            || self.marks.iter().any(|t| !t.is_empty())
            || self.tales.iter().any(|t| !t.is_empty());
        if any {
            for (i, k) in TURN_KINDS.iter().enumerate() {
                turns.insert((*k).into(), json!(self.turns[i]));
            }
            for (i, k) in HAND_KINDS.iter().enumerate() {
                if !self.hands[i].is_empty() {
                    turns.insert((*k).into(), hand_out(&self.hands[i], true));
                }
            }
            for (i, k) in MARK_KINDS.iter().enumerate() {
                if !self.marks[i].is_empty() {
                    turns.insert((*k).into(), json!(self.marks[i]));
                }
            }
            for (i, k) in TALE_KINDS.iter().enumerate() {
                if !self.tales[i].is_empty() {
                    turns.insert((*k).into(), hand_out(&self.tales[i], false));
                }
            }
            out.insert("turns".into(), Value::Object(turns));
        }
        let mut road = Map::new();
        if !self.wares.is_empty() {
            let wares = self
                .wares
                .iter()
                .map(|(id, w)| {
                    let mut gone: Vec<f64> = w.gone.clone();
                    dfo_js::sort_by(&mut gone, |a, b| (crate::town_js::order(a - b)) as i8 as f64);
                    let mut left = w.left.clone();
                    dfo_js::sort_by(&mut left, |a, b| (crate::town_js::order(a.0 - b.0)) as i8 as f64);
                    let g: Vec<Value> =
                        gone.into_iter().map(n).chain(left.into_iter().map(|(p, c)| json!([n(p), n(c)]))).collect();
                    match w.robbed {
                        Some(r) => json!([id, g, n(w.coin), n(r)]),
                        None => json!([id, g, n(w.coin)]),
                    }
                })
                .collect();
            road.insert("wares".into(), Value::Array(wares));
        }
        if !self.reports.is_empty() {
            let reports = self
                .reports
                .iter()
                .map(|r| {
                    let base = vec![n(r.crime), n(r.region), n(r.at), json!(r.who), json!(r.witnesses.join(","))];
                    let mut v = base;
                    if let Some(t) = &r.trip {
                        v.push(json!(t));
                    }
                    Value::Array(v)
                })
                .collect();
            road.insert("reports".into(), Value::Array(reports));
        }
        if let Some(e) = &self.escort {
            let mut v = vec![json!(e.trip), n(e.t), n(e.pay), n(e.fights), json!(e.leader), n(e.to)];
            if let Some(near) = e.near {
                v.push(n(near));
            }
            road.insert("escort".into(), Value::Array(v));
        }
        if !road.is_empty() {
            out.insert("road".into(), Value::Object(road));
        }
        Value::Object(out)
    }
}

/// A record's people as the JS walks them: an object's entries, or an array's by index.
#[derive(Deserialize)]
#[serde(untagged)]
enum PeopleIn {
    Map(Entries),
    List(Vec<Value>),
    Other(serde::de::IgnoredAny),
}

#[derive(Deserialize)]
struct ClockIn {
    #[serde(default)]
    v: Value,
    #[serde(default)]
    clock: Value,
    #[serde(default)]
    people: Option<PeopleIn>,
}

/// `skyStampedIs` and `rebased`: a record from before the own clock, online (or offline with a stamp ahead of
/// today), has its people rebased to today: a friendship as written, a grudge as the sky had eased it by `sky_day`.
/// Answers the record's people as JSON for the regards to read, or none to read the record as it is.
fn rebased_people(json: &str, day: f64, online: bool, sky_day: &dyn Fn() -> f64) -> Option<String> {
    let rec: ClockIn = serde_json::from_str(json).ok()?;
    if rec.v.as_f64() != Some(1.0) || rec.clock.as_str() == Some(REGARD_CLOCK) {
        return None;
    }
    let entries: Vec<(String, Value)> = match rec.people? {
        PeopleIn::Map(e) => e.0,
        PeopleIn::List(l) => l.into_iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
        PeopleIn::Other(_) => return None,
    };
    let ahead = |e: &Value, k: &str| jsnum(e.get(k)) > day;
    if !online && !entries.iter().any(|(_, e)| ahead(e, "seen") || ahead(e, "met") || ahead(e, "talked")) {
        return None;
    }
    let sky = sky_day();
    let mut body = Vec::new();
    for (id, e) in entries {
        if !(e.is_object() || e.is_array()) {
            continue;
        }
        let r = jsnum(e.get("r"));
        let seen = jsnum(e.get("seen"));
        let eased = if r < 0.0 && seen.is_finite() { min(0.0, r + max(0.0, sky - seen) * EASE_PER_DAY) } else { r };
        if !eased.is_finite() {
            continue;
        }
        let key = serde_json::to_string(&id).ok()?;
        body.push(format!("{key}:{}", json!({"r": n(eased), "met": n(day), "seen": n(day), "talked": -1})));
    }
    Some(format!("{{\"v\":1,\"people\":{{{}}}}}", body.join(",")))
}

/// `characterRelations(record, own, online, sky)`: one character's record with every regard counted in their own
/// days (`own` their minutes, read at each call); an old sky-stamped record rebased once (`sky` the sky's minutes,
/// read once).
pub struct CharacterRelations {
    pub rel: RelationsFull,
    own: Box<dyn Fn() -> f64>,
    made: Vec<String>,
}

impl CharacterRelations {
    pub fn new(
        record_json: &str,
        own: Box<dyn Fn() -> f64>,
        online: bool,
        sky: &dyn Fn() -> f64,
    ) -> CharacterRelations {
        let day = regard_day_of(own());
        let rec: Value = serde_json::from_str(record_json).unwrap_or(Value::Null);
        let people = match rebased_people(record_json, day, online, &|| regard_day_of(sky())) {
            Some(p) => Relations::from_record_json(&p),
            None => RelationsFull::from_record_json(record_json).people,
        };
        CharacterRelations { rel: RelationsFull::from_parts(people, &rec), own, made: Vec::new() }
    }

    /// The regard's day now.
    pub fn today(&self) -> f64 {
        regard_day_of((self.own)())
    }

    fn is_friend(&self, id: &str) -> bool {
        regard_standing(self.rel.regard(id, self.today())) == "friend"
    }

    pub fn regard(&self, id: &str) -> f64 {
        self.rel.regard(id, self.today())
    }

    pub fn standing(&self, id: &str) -> &'static str {
        self.rel.standing(id, self.today())
    }

    /// `note(id, kind, _day, amount)`: a friend made by it waits to be said.
    pub fn note(&mut self, id: &str, kind: &str, amount: Option<f64>) -> f64 {
        let was = self.is_friend(id);
        let r = self.rel.note(id, kind, self.today(), amount);
        if !was && self.is_friend(id) && !self.made.iter().any(|m| m == id) && self.made.len() < FRIENDS_SAID_MAX {
            self.made.push(id.into());
        }
        r
    }

    pub fn inherit(&mut self, id: &str, amount: f64) -> f64 {
        let day = self.today();
        self.rel.inherit(id, amount, day)
    }

    pub fn seen(&mut self, id: &str) {
        let day = self.today();
        self.rel.seen(id, day)
    }

    /// The record, marked as counted on the own clock.
    pub fn snapshot(&self) -> Value {
        let mut s = self.rel.snapshot();
        if let Some(m) = s.as_object_mut() {
            m.insert("clock".into(), json!(REGARD_CLOCK));
        }
        s
    }

    /// `friendsMade()`: the friends made since the last read, still friends now.
    pub fn friends_made(&mut self) -> Vec<String> {
        let made = std::mem::take(&mut self.made);
        made.into_iter().filter(|id| self.is_friend(id)).collect()
    }
}
