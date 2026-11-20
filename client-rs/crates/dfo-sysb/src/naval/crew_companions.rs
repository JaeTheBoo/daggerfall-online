//! A ship's hands ashore with the player (src/systems/naval/crewCompanions.js): the party, who rests aboard after a
//! knock, the picker's rows, and where they stand behind the leader. The packs are the host's items as JSON; the
//! JS's item codec is the host's too.

use dfo_motor::jsmath::{cos, sin};
use serde_json::{json, Value};

pub const COMPANION_MAX: usize = 2;
/// The player's side holds this many companions of every kind (src/systems/companionSlots.js `COMPANION_SLOTS`).
pub const COMPANION_SLOTS: f64 = 3.0;
pub const PACK_DEFAULT_STRENGTH: f64 = 50.0;
/// A knocked-out companion rests aboard this many of the world's minutes.
pub const REST_MIN: f64 = 480.0;
/// Why a hand will not come ashore (`COMPANION_WHY`).
pub const WHY_FULL: &str = "two ashore already";
pub const WHY_RESTING: &str = "resting aboard";
pub const WHY_UNCREWED: &str = "no crew";
pub const WHY_SLOTS: &str = "no room at your side";
/// The picker's words (`COMPANION_TEXT`).
pub const TEXT_TAKE: &str = "Take ashore";
pub const TEXT_BACK: &str = "Send back aboard";
pub const TEXT_ASHORE: &str = "ashore";
pub const TEXT_RESTING: &str = "resting";

/// His pack's capacity (kg, `packCapacityKg`): his live body's ceiling (`entity_max`, dfo-sheet's
/// `entity_max_encumbrance`) where his strength reads, else an average person's.
pub fn pack_capacity_kg(strength: f64, entity_max: f64) -> f64 {
    if strength > 0.0 {
        entity_max
    } else {
        dfo_sheet::derived::max_encumbrance(PACK_DEFAULT_STRENGTH)
    }
}

/// A companion ashore.
#[derive(Debug, Clone, PartialEq)]
pub struct Companion {
    pub boat: f64,
    pub name: String,
    pub role: String,
    pub mobile: f64,
    pub female: bool,
    pub health: Option<f64>,
    pub max_health: Option<f64>,
    pub items: Vec<Value>,
}

/// A hand resting aboard till `until` (the world's minute).
#[derive(Debug, Clone, PartialEq)]
pub struct Resting {
    pub boat: f64,
    pub name: String,
    pub until: f64,
}

/// A hand of the roster, as the party takes him.
#[derive(Debug, Clone, PartialEq)]
pub struct HandIn {
    pub name: String,
    pub role: String,
    pub mobile: f64,
    pub female: bool,
}

fn is_name(s: &str) -> bool {
    let n = crate::js::utf16_len(s);
    n > 0 && n <= 80
}
fn is_boat(b: f64) -> bool {
    b.is_finite() && b.fract() == 0.0 && b.abs() <= 9_007_199_254_740_991.0 && b > 0.0
}

/// The party ashore (`createCompanions`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Companions {
    pub party: Vec<Companion>,
    pub resting: Vec<Resting>,
}

impl Companions {
    /// The party a save kept (`createCompanions(record)`): every row read through its door.
    pub fn restore(record: &Value) -> Self {
        let mut s = Self::default();
        if !record.is_object() {
            return s;
        }
        let str_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        for c in record.get("party").and_then(Value::as_array).into_iter().flatten() {
            let boat = c.get("boat").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let Some(name) = str_of(c, "name") else { continue };
            if s.party.len() >= COMPANION_MAX || !is_boat(boat) || !is_name(&name) || s.find(boat, &name).is_some() {
                continue;
            }
            let pos = |k: &str| {
                let v = c.get(k).filter(|v| !v.is_null())?;
                let x = crate::js::to_number(Some(v));
                (x.is_finite() && x > 0.0).then_some(x)
            };
            let mobile = c.get("mobile").and_then(Value::as_f64).filter(|m| m.fract() == 0.0 && m.is_finite());
            s.party.push(Companion {
                boat,
                role: str_of(c, "role").filter(|r| is_name(r)).unwrap_or_else(|| "Deckhand".into()),
                name,
                mobile: mobile.unwrap_or(0.0),
                female: c.get("gender").and_then(Value::as_str) == Some("female"),
                health: pos("health"),
                max_health: pos("maxHealth"),
                items: c.get("items").and_then(Value::as_array).cloned().unwrap_or_default(),
            });
        }
        for r in record.get("resting").and_then(Value::as_array).into_iter().flatten() {
            let boat = r.get("boat").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let until = r.get("until").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let Some(name) = str_of(r, "name") else { continue };
            if !is_boat(boat) || !is_name(&name) || !until.is_finite() || s.rest_of(boat, &name).is_some() {
                continue;
            }
            if s.find(boat, &name).is_some() {
                continue;
            }
            s.resting.push(Resting { boat, name, until });
        }
        s
    }

    fn find(&self, boat: f64, name: &str) -> Option<&Companion> {
        self.party.iter().find(|p| p.boat == boat && p.name == name)
    }
    fn rest_of(&self, boat: f64, name: &str) -> Option<&Resting> {
        self.resting.iter().find(|r| r.boat == boat && r.name == name)
    }
    /// `isAshore(boat, name)`.
    pub fn is_ashore(&self, boat: f64, name: &str) -> bool {
        self.find(boat, name).is_some()
    }
    /// `of(boat, name)`.
    pub fn of(&self, boat: f64, name: &str) -> Option<&Companion> {
        self.find(boat, name)
    }
    /// Why a hand will not come ashore now (`why`), or `None`: he may. `with_you` is `companionsWithYou()`.
    pub fn why(&self, boat: f64, name: &str, now: f64, crewed: bool, with_you: f64) -> Option<&'static str> {
        if !crewed {
            return Some(WHY_UNCREWED);
        }
        if self.rest_of(boat, name).is_some_and(|r| now < r.until) {
            return Some(WHY_RESTING);
        }
        let here = self.find(boat, name).is_some();
        if self.party.len() >= COMPANION_MAX && !here {
            return Some(WHY_FULL);
        }
        if !here && with_you >= COMPANION_SLOTS {
            return Some(WHY_SLOTS);
        }
        None
    }
    /// A hand ashore with the player (`take`): the companion, or `None`.
    pub fn take(&mut self, boat: f64, hand: &HandIn, now: f64, with_you: f64) -> Option<&Companion> {
        if !is_boat(boat)
            || !is_name(&hand.name)
            || self.find(boat, &hand.name).is_some()
            || self.why(boat, &hand.name, now, true, with_you).is_some()
        {
            return None;
        }
        self.resting.retain(|r| !(r.boat == boat && r.name == hand.name));
        self.party.push(Companion {
            boat,
            name: hand.name.clone(),
            role: hand.role.clone(),
            mobile: hand.mobile,
            female: hand.female,
            health: None,
            max_health: None,
            items: vec![],
        });
        self.party.last()
    }
    /// A companion sent back aboard (`sendBack`): whether he was ashore.
    pub fn send_back(&mut self, boat: f64, name: &str) -> bool {
        let n = self.party.len();
        self.party.retain(|p| !(p.boat == boat && p.name == name));
        self.party.len() < n
    }
    /// A companion knocked out, to rest till `now + REST_MIN` (`knock`).
    pub fn knock(&mut self, boat: f64, name: &str, now: f64) -> bool {
        if !self.send_back(boat, name) {
            return false;
        }
        self.resting.retain(|r| !(r.boat == boat && r.name == name));
        self.resting.push(Resting { boat, name: name.into(), until: now + REST_MIN });
        true
    }
    /// The rested fit again by `now` (`wake`).
    pub fn wake(&mut self, now: f64) -> Vec<Resting> {
        let woke: Vec<Resting> = self.resting.iter().filter(|r| now >= r.until).cloned().collect();
        if !woke.is_empty() {
            self.resting.retain(|r| now < r.until);
        }
        woke
    }
    /// A companion's health as the place he stands in says it (`hurt`).
    pub fn hurt(&mut self, boat: f64, name: &str, health: f64, max_health: f64) {
        let Some(c) = self.party.iter_mut().find(|p| p.boat == boat && p.name == name) else { return };
        if !health.is_finite() || !max_health.is_finite() || max_health <= 0.0 {
            return;
        }
        c.max_health = Some(max_health);
        c.health = if health >= max_health { None } else { Some(health.max(1.0)) };
    }
    /// The hands no longer anyone's out of the party and the rest (`prune`): the companions dropped.
    pub fn prune(&mut self, lives: &dyn Fn(f64, &str) -> bool) -> Vec<Companion> {
        let gone: Vec<Companion> = self.party.iter().filter(|p| !lives(p.boat, &p.name)).cloned().collect();
        if !gone.is_empty() {
            self.party.retain(|p| lives(p.boat, &p.name));
        }
        self.resting.retain(|r| lives(r.boat, &r.name));
        gone
    }
    /// The names of a boat's hands ashore (`awayOf`).
    pub fn away_of(&self, boat: f64) -> Vec<&str> {
        self.party.iter().filter(|p| p.boat == boat).map(|p| p.name.as_str()).collect()
    }
    /// A companion's pack (`packOf`).
    pub fn pack_of(&mut self, boat: f64, name: &str) -> Option<&mut Vec<Value>> {
        self.party.iter_mut().find(|p| p.boat == boat && p.name == name).map(|c| &mut c.items)
    }
    /// His pack given up (`takePack`): its things, his list emptied.
    pub fn take_pack(&mut self, boat: f64, name: &str) -> Vec<Value> {
        self.pack_of(boat, name).map(std::mem::take).unwrap_or_default()
    }
    /// The party as the save keeps it (`snapshot`).
    pub fn snapshot(&self) -> Value {
        json!({
            "party": self.party.iter().map(|p| json!({
                "boat": p.boat, "name": p.name, "role": p.role, "mobile": p.mobile,
                "gender": if p.female { "female" } else { "male" }, "health": p.health, "maxHealth": p.max_health,
                "items": p.items,
            })).collect::<Vec<_>>(),
            "resting": self.resting.iter().map(|r| json!({ "boat": r.boat, "name": r.name, "until": r.until })).collect::<Vec<_>>(),
        })
    }
}

/// One row of the companions picker (`companionRows`).
#[derive(Debug, Clone, PartialEq)]
pub struct PickRow {
    pub id: String,
    pub label: String,
    pub back: bool,
    pub disabled: bool,
    pub why: Option<String>,
}

/// The companions picker a boat of mine offers (`companionRows`): `(name, role)` each hand.
pub fn companion_rows(
    boat: f64,
    crewed: bool,
    hands: &[(String, String)],
    now: f64,
    c: &Companions,
    with_you: f64,
) -> Vec<PickRow> {
    hands
        .iter()
        .map(|(name, role)| {
            let called = format!("{name}, {role}");
            let row = |label: String, back: bool, why: Option<String>| PickRow {
                id: name.clone(),
                label,
                back,
                disabled: why.is_some(),
                why,
            };
            if c.is_ashore(boat, name) {
                return row(format!("{TEXT_BACK}: {called}"), true, None);
            }
            match c.why(boat, name, now, crewed, with_you) {
                Some(WHY_RESTING) => {
                    let until = c.rest_of(boat, name).map_or(now, |r| r.until);
                    let hours = crate::js::max(((until - now) / 60.0).ceil(), 1.0);
                    let n = crate::js::number_to_string(hours);
                    row(
                        called,
                        false,
                        Some(format!("{TEXT_RESTING}, {n} {}", if hours == 1.0 { "hour" } else { "hours" })),
                    )
                }
                Some(why) => row(called, false, Some(why.into())),
                None => row(format!("{TEXT_TAKE}: {called}"), false, None),
            }
        })
        .collect()
}

/// Where the party stands behind a leader facing `yaw` (`companionSlot`): `[dx, dz]`.
pub fn companion_slot(yaw: f64, i: f64, n: f64) -> [f64; 2] {
    let back = 1.8;
    let side = if n > 1.0 { (if i == 0.0 { -1.0 } else { 1.0 }) * 1.1 } else { 0.0 };
    let (fx, fz) = (sin(yaw), cos(yaw));
    [-fx * back + fz * side, -fz * back - fx * side]
}
