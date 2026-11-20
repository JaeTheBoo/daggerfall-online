//! A character's regard of the living world's residents (`src/systems/livingWorld/relations.js`, the people half,
//! and `src/systems/livingWorld/regardClock.js`'s day): what each resident thinks of them, how it eases back toward nought with the days
//! apart, and the standing it reads as. The save keeps the record; the People page and the talk window show it.
//!
//! CLIENT-DECIDES: the client writes regards into its own save (src/systems/livingWorld/relations.js `note`, `inherit`); no server checks
//! them. Ported as it is today.

use dfo_sheet::js::{max, min, round};
use dfo_sheet::jsval::JsNum;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::fmt;

/// The standings' bounds.
pub const FRIEND_AT: f64 = 40.0;
pub const ENEMY_AT: f64 = -40.0;
pub const HOSTILE_AT: f64 = -70.0;
pub const REGARD_MIN: f64 = -100.0;
pub const REGARD_MAX: f64 = 100.0;
/// How much regard eases back toward nought for each day apart.
pub const EASE_PER_DAY: f64 = 0.5;
/// The most residents kept: the faintest regard (then the longest unseen) leaves first.
pub const RELATIONS_MAX: usize = 600;
/// A regard's day starts at 04:00 of the character's own minutes.
pub const REGARD_DAY_START_MIN: f64 = 240.0;

/// What moves a regard, and by how much (`EVENTS`).
pub const EVENTS: [(&str, f64); 13] = [
    ("talk", 3.0),
    ("polite", 1.0),
    ("gift", 8.0),
    ("helped", 20.0),
    ("saved", 35.0),
    ("struck", -45.0),
    ("crime", -15.0),
    ("slain", -75.0),
    ("insulted", -6.0),
    ("poached", -4.0),
    ("compliment", 2.0),
    ("embrace", 3.0),
    ("kiss", 4.0),
];
/// Each courtship deed's day stamp on a record (`DEED_STAMPS`).
pub const DEED_STAMPS: [(&str, &str); 4] =
    [("compliment", "compl"), ("gift", "gift"), ("embrace", "hug"), ("kiss", "kiss")];
/// The once-a-day stamps a record keeps, in the snapshot's order.
pub const STAMPED: [&str; 7] = ["polite", "blunt", "poach", "compl", "gift", "hug", "kiss"];

/// `regardStanding(r)`: `friend`, `hostile`, `enemy` or `neutral`.
pub fn regard_standing(r: f64) -> &'static str {
    if r >= FRIEND_AT {
        "friend"
    } else if r <= HOSTILE_AT {
        "hostile"
    } else if r <= ENEMY_AT {
        "enemy"
    } else {
        "neutral"
    }
}

/// `regardDayOf(ownMinutes)`: the day a regard is counted in.
pub fn regard_day_of(own_minutes: f64) -> f64 {
    ((own_minutes - REGARD_DAY_START_MIN) / 1440.0).floor()
}

/// One resident's regard: `met`, `seen`, `talked` are day numbers; each stamp the day a once-a-day thing counted.
#[derive(Clone, Debug, PartialEq)]
pub struct Regard {
    pub r: f64,
    pub met: f64,
    pub seen: f64,
    pub talked: f64,
    /// `STAMPED`'s days, in its order (`None`: never counted).
    pub stamps: [Option<f64>; 7],
}

impl Regard {
    fn new(day: f64) -> Self {
        Regard { r: 0.0, met: day, seen: day, talked: -1.0, stamps: [None; 7] }
    }

    /// The regard as it stands on `day`, eased for the days unseen.
    pub fn eased(&self, day: f64) -> f64 {
        let ease = max(0.0, day - self.seen) * EASE_PER_DAY;
        if self.r > 0.0 {
            max(0.0, self.r - ease)
        } else {
            min(0.0, self.r + ease)
        }
    }

    fn stamp(&mut self, name: &str) -> Option<&mut Option<f64>> {
        STAMPED.iter().position(|s| *s == name).map(|i| &mut self.stamps[i])
    }
}

/// A JSON object's entries in the order the JS walks them (`Object.entries`): array-index keys ascending first,
/// then the rest as written. serde_json's own map sorts its keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entries(pub Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Entries;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Entries, A::Error> {
                let mut out: Vec<(String, Value)> = Vec::new();
                while let Some((k, v)) = m.next_entry::<String, Value>()? {
                    match out.iter_mut().find(|(x, _)| *x == k) {
                        Some(e) => e.1 = v,
                        None => out.push((k, v)),
                    }
                }
                let index = |k: &str| k.parse::<u32>().ok().filter(|n| *n != u32::MAX && n.to_string() == k);
                out.sort_by_key(|(k, _)| index(k).map_or((1, 0), |n| (0, n)));
                Ok(Entries(out))
            }
        }
        d.deserialize_map(V)
    }
}

/// A save's record (`snapshot()`), as far as the regards read it.
#[derive(Debug, Default, Deserialize)]
struct RecordIn {
    #[serde(default)]
    v: Value,
    #[serde(default)]
    people: Option<Entries>,
}

/// One character's regards, in the order each resident was first met.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Relations {
    pub people: Vec<(String, Regard)>,
}

fn id_ok(id: &str) -> bool {
    (1..=40).contains(&crate::jstext::js_len(id))
}

fn clamp(v: f64) -> f64 {
    max(REGARD_MIN, min(REGARD_MAX, v))
}

impl Relations {
    /// `createRelations(record)` from a save's record JSON (the people only). A record the JS would not read, or
    /// text that is not JSON (or JSON serde refuses, such as a lone surrogate escape), gives nobody known; so does
    /// a `people` written as an array, which the JS would read by index.
    pub fn from_record_json(json: &str) -> Relations {
        let rec: RecordIn = serde_json::from_str(json).unwrap_or_default();
        let mut out = Relations::default();
        if rec.v.as_f64() != Some(1.0) {
            return out;
        }
        for (id, e) in rec.people.map(|p| p.0).unwrap_or_default() {
            let Some(e) = e.as_object().filter(|_| id_ok(&id)) else { continue };
            let n = |k: &str| e.get(k).map_or(f64::NAN, |v| JsNum::from_value(v).num());
            let r = n("r");
            if !r.is_finite() {
                continue;
            }
            let fin = |v: f64, d: f64| if v.is_finite() { v } else { d };
            let mut got = Regard {
                r: clamp(r),
                met: fin(n("met"), 0.0),
                seen: fin(n("seen"), 0.0),
                talked: fin(n("talked"), -1.0),
                stamps: [None; 7],
            };
            for (i, s) in STAMPED.iter().enumerate() {
                got.stamps[i] = Some(n(s)).filter(|d| d.is_finite());
            }
            match out.people.iter_mut().find(|(x, _)| *x == id) {
                Some(x) => x.1 = got,
                None => out.people.push((id, got)),
            }
        }
        out
    }

    fn get(&self, id: &str) -> Option<&Regard> {
        self.people.iter().find(|(x, _)| x == id).map(|(_, e)| e)
    }

    /// The regard of `id` on `day` (0 for a stranger).
    pub fn regard(&self, id: &str, day: f64) -> f64 {
        self.get(id).map_or(0.0, |e| e.eased(day))
    }

    /// `friend`, `neutral`, `enemy` or `hostile`.
    pub fn standing(&self, id: &str, day: f64) -> &'static str {
        regard_standing(self.regard(id, day))
    }

    /// Whether the player has met `id`.
    pub fn known(&self, id: &str) -> bool {
        self.get(id).is_some()
    }

    /// The day a courtship deed (a `DEED_STAMPS` key) last counted with `id`.
    pub fn deed_day(&self, id: &str, kind: &str) -> Option<f64> {
        let (_, stamp) = DEED_STAMPS.iter().find(|(k, _)| *k == kind)?;
        let i = STAMPED.iter().position(|s| s == stamp)?;
        self.get(id)?.stamps[i]
    }

    /// Writes `e` for `id` (a new resident at the end), then keeps the most `RELATIONS_MAX`.
    fn put(&mut self, id: &str, e: Regard, day: f64) {
        match self.people.iter_mut().find(|(x, _)| x == id) {
            Some(x) => x.1 = e,
            None => self.people.push((id.to_string(), e)),
        }
        self.trim(day, id);
    }

    /// Past `RELATIONS_MAX` the faintest regard as it stands on `day` goes first (the longest unseen of equals),
    /// never `keep`.
    fn trim(&mut self, day: f64, keep: &str) {
        if self.people.len() <= RELATIONS_MAX {
            return;
        }
        let mut order: Vec<(String, f64, f64)> = self
            .people
            .iter()
            .filter(|(id, _)| id != keep)
            .map(|(id, e)| (id.clone(), e.eased(day).abs(), e.seen))
            .collect();
        dfo_js::sort_by(&mut order, |a, b| {
            let d = a.1 - b.1;
            if d == 0.0 || d.is_nan() {
                a.2 - b.2
            } else {
                d
            }
        });
        for (id, _, _) in order {
            if self.people.len() <= RELATIONS_MAX {
                break;
            }
            self.people.retain(|(x, _)| *x != id);
        }
    }

    /// `note(id, kind, day, amount)`: something happened with `id` on `day`; `kind` an `EVENTS` key, or `amount`
    /// given. A talk, each tone of word, a find poached and each deed count once a day. Answers the new regard.
    pub fn note(&mut self, id: &str, kind: &str, day: f64, amount: Option<f64>) -> f64 {
        if !id_ok(id) {
            return 0.0;
        }
        let mut e = self.get(id).cloned().unwrap_or_else(|| Regard::new(day));
        let now = e.eased(day);
        let mut delta = amount
            .filter(|a| a.is_finite())
            .unwrap_or_else(|| EVENTS.iter().find(|(k, _)| *k == kind).map_or(0.0, |(_, v)| *v));
        if kind == "talk" {
            if e.talked == day {
                delta = 0.0;
            } else {
                e.talked = day;
            }
        }
        let tone = match kind {
            "polite" => Some("polite"),
            "insulted" => Some("blunt"),
            "poached" => Some("poach"),
            _ => DEED_STAMPS.iter().find(|(k, _)| *k == kind).map(|(_, s)| *s),
        };
        if let Some(slot) = tone.and_then(|t| e.stamp(t)) {
            if *slot == Some(day) {
                delta = 0.0;
            } else {
                *slot = Some(day);
            }
        }
        e.r = clamp(now + delta);
        e.seen = day;
        let r = e.r;
        self.put(id, e, day);
        r
    }

    /// `inherit(id, amount, day)`: a regard handed down, added to what stands on `day`. Answers the new regard.
    pub fn inherit(&mut self, id: &str, amount: f64, day: f64) -> f64 {
        if !id_ok(id) || !amount.is_finite() || amount == 0.0 {
            return 0.0;
        }
        let mut e = self.get(id).cloned().unwrap_or_else(|| Regard::new(day));
        e.r = clamp(e.eased(day) + amount);
        e.seen = day;
        let r = e.r;
        self.put(id, e, day);
        r
    }

    /// `seen(id, day)`: the regard stops easing from today.
    pub fn seen(&mut self, id: &str, day: f64) {
        if let Some((_, e)) = self.people.iter_mut().find(|(x, _)| x == id) {
            e.r = e.eased(day);
            e.seen = day;
        }
    }

    /// `snapshot().people`: each regard as the save writes it, `r` to a tenth, a stamp only once counted.
    pub fn snapshot_people(&self) -> Vec<(String, Map<String, Value>)> {
        self.people
            .iter()
            .map(|(id, e)| {
                let mut m = Map::new();
                m.insert("r".into(), num(round(e.r * 10.0) / 10.0));
                m.insert("met".into(), num(e.met));
                m.insert("seen".into(), num(e.seen));
                m.insert("talked".into(), num(e.talked));
                for (i, s) in STAMPED.iter().enumerate() {
                    if let Some(d) = e.stamps[i] {
                        m.insert((*s).into(), num(d));
                    }
                }
                (id.clone(), m)
            })
            .collect()
    }
}

/// A number as JSON writes it (a non-finite one as `null`, as `JSON.stringify` does).
fn num(n: f64) -> Value {
    serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
}
