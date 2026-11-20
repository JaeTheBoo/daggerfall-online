//! The Hollow host's rules (`src/scenes/superDungeon/sdHost.js`): the hub's records heard and the lines they owe, said once the
//! Hollow's place is known; the fade's readout; the cast-out latch; the find's send at the door; the last hour's line.
//! Finding the Hollow's site over the map files (hollowOf) is the host's: it answers a [`HollowRead`].

use std::collections::VecDeque;

use dfo_events::gate::law::countdown_text;
use dfo_events::super_dungeon::law::{sd_fade_line, sd_fell_line, sd_found_line, SD_FOUND_NEAR_M, SD_FOUND_RESEND_MS};
use dfo_events::super_dungeon::omen::{sd_hour_line, sd_marks_line, SD_HOUR_LEFT_MS};
use serde_json::Value;

use crate::js::{is_safe_integer, jsmath, strict_eq, to_number, truthy};

/// The owed lines wait this long for the Hollow's place before they are said with the region's name (ms).
pub const SD_LINE_WAIT_MS: f64 = 30_000.0;
/// A cast-out is asked again this long on while the player still stands there (ms).
pub const SD_CAST_OUT_AGAIN_MS: f64 = 2000.0;

/// `sdFadeReadout(left, { hour })`.
pub fn sd_fade_readout(left: f64, hour: bool) -> String {
    format!("{} in {}.", if hour { "The Hour closes" } else { "The Abyss Dungeon fades" }, countdown_text(left))
}

/// What the host's hollowOf answers for a record.
#[derive(Clone, Debug, PartialEq)]
pub enum HollowRead {
    /// The scan is not ready yet: the place is not known.
    Pending,
    /// The world offers no Hollow for the slot.
    None,
    /// The Hollow: its location's name and the city it rises by.
    Found { name: String, near: String },
}

/// The kind of an owed line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwedKind {
    Found,
    Fell,
    Fade,
}

/// A line owed: its kind, the record it is about and when it was heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Owed {
    pub kind: OwedKind,
    pub rec: Value,
    pub at: f64,
}

fn s_of(v: &Value) -> f64 {
    to_number(v.get("s"))
}
fn ph_is(v: &Value, ph: &str) -> bool {
    v.get("ph").and_then(Value::as_str) == Some(ph)
}
fn present(v: &Value, k: &str) -> bool {
    v.get(k).is_some_and(|x| !x.is_null())
}

/// The hub's record as heard (`heard`) and the lines it owes (`sayOwed`).
#[derive(Clone, Debug, Default)]
pub struct SdHeard {
    rec: Option<Value>,
    heard_any: bool,
    owed: VecDeque<Owed>,
}

impl SdHeard {
    /// The record as last heard (None before the hub's first word).
    pub fn record(&self) -> Option<&Value> {
        self.rec.as_ref()
    }

    /// The lines still owed.
    pub fn owed(&self) -> impl Iterator<Item = &Owed> {
        self.owed.iter()
    }

    /// `heard(w)`: a record kept when it is this slot's or a later one's; after the welcome's, a move owes its line.
    pub fn heard(&mut self, w: &Value, now: f64) {
        let s = w.get("s").and_then(Value::as_f64);
        let Some(s) = s.filter(|s| is_safe_integer(*s) && *s >= 1.0) else { return };
        if self.rec.as_ref().is_some_and(|r| s < s_of(r)) {
            return;
        }
        let was = self.rec.take();
        let mut rec = w.clone();
        if let Value::Object(m) = &mut rec {
            m.shift_remove("k");
        }
        self.rec = Some(rec.clone());
        let first = !self.heard_any;
        self.heard_any = true;
        if first {
            return;
        }
        let same = was.as_ref().filter(|w| strict_eq(w.get("s"), rec.get("s")));
        if ph_is(&rec, "found") && !same.is_some_and(|w| ph_is(w, "found") || ph_is(w, "fell")) {
            self.owed.push_back(Owed { kind: OwedKind::Found, rec: rec.clone(), at: now });
        }
        if ph_is(&rec, "fell") && !same.is_some_and(|w| ph_is(w, "fell")) {
            self.owed.push_back(Owed { kind: OwedKind::Fell, rec: rec.clone(), at: now });
        }
        if ph_is(&rec, "gone")
            && !present(&rec, "fellAt")
            && present(&rec, "foundAt")
            && same.is_some_and(|w| !ph_is(w, "gone"))
        {
            self.owed.push_back(Owed { kind: OwedKind::Fade, rec, at: now });
        }
    }

    /// `sayOwed(t)`: each owed line said once its Hollow's place is known, the world offers none, or SD_LINE_WAIT_MS
    /// has run; `region_name` the region's name (a province's Hollow says its province instead).
    pub fn say_owed(
        &mut self,
        t: f64,
        hollow_of: &mut dyn FnMut(&Value) -> HollowRead,
        region_name: &dyn Fn(f64) -> String,
        province: &str,
    ) -> Vec<String> {
        let mut out = Vec::new();
        while let Some(o) = self.owed.front() {
            let h = hollow_of(&o.rec);
            if h == HollowRead::Pending && t - o.at < SD_LINE_WAIT_MS {
                break;
            }
            let Some(o) = self.owed.pop_front() else { break };
            let (name, near) = match &h {
                HollowRead::Found { name, near } => (name.as_str(), near.as_str()),
                _ => ("", ""),
            };
            let region = if province.is_empty() { region_name(to_number(o.rec.get("r"))) } else { String::new() };
            let said = if name.is_empty() { "an Abyss Dungeon" } else { name };
            let text = |k: &str| o.rec.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("Someone");
            match o.kind {
                OwedKind::Found => {
                    out.push(sd_found_line(text("fb"), near, &region, province));
                    let m = sd_marks_line(name, s_of(&o.rec));
                    if !m.is_empty() {
                        out.push(m);
                    }
                }
                OwedKind::Fell => {
                    let n = o.rec.get("n").filter(|v| !v.is_null()).map_or(1.0, |v| to_number(Some(v)));
                    out.push(sd_fell_line(text("top"), n, said));
                }
                OwedKind::Fade => out.push(sd_fade_line(said)),
            }
        }
        out
    }
}

/// The cast-out latch: once a stay, asked again only SD_CAST_OUT_AGAIN_MS on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastOutLatch {
    s: f64,
    at: f64,
}

impl Default for CastOutLatch {
    fn default() -> Self {
        Self { s: 0.0, at: f64::NEG_INFINITY }
    }
}

impl CastOutLatch {
    /// `again(s)`: whether slot `s`'s cast-out may be asked at `t`.
    pub fn again(&self, s: f64, t: f64) -> bool {
        self.s != s || t - self.at >= SD_CAST_OUT_AGAIN_MS
    }
    /// The cast-out acted (castOut answered other than false): latched.
    pub fn acted(&mut self, s: f64, t: f64) {
        self.s = s;
        self.at = t;
    }
    /// The stay is over: the player stands nowhere it could cast them out of.
    pub fn stay_over(&mut self) {
        self.s = 0.0;
    }
}

/// The find's send at the door (the host checks the phase is risen and the stood slot is the record's): the player within SD_FOUND_NEAR_M of the door, once a slot
/// and again every SD_FOUND_RESEND_MS. Answers the pixel off the stood key (`px,py`) to send, or None.
pub fn sd_found_send(
    t: f64,
    stood_key: &str,
    sent: (f64, f64),
    stood_s: f64,
    door: Option<[f64; 3]>,
    feet: Option<[f64; 3]>,
) -> Option<(f64, f64)> {
    if sent.0 == stood_s && t - sent.1 < SD_FOUND_RESEND_MS {
        return None;
    }
    let (d, f) = (door?, feet?);
    if jsmath::hypot2(f[0] - d[0], f[2] - d[2]) > SD_FOUND_NEAR_M {
        return None;
    }
    let mut parts = stood_key.split(',').map(crate::js::string_to_number);
    Some((parts.next().unwrap_or(f64::NAN), parts.next().unwrap_or(f64::NAN)))
}

/// The last hour's line is due: a found Hollow not yet said for its slot, inside its last hour.
pub fn sd_hour_due(phase: &str, rec: Option<&Value>, said_s: f64, t: f64) -> bool {
    let Some(r) = rec else { return false };
    let until = r.get("until").and_then(Value::as_f64).filter(|u| u.is_finite());
    phase == "found" && said_s != s_of(r) && until.is_some_and(|u| u > t && u - t <= SD_HOUR_LEFT_MS)
}

/// The last hour's line (`sdHourLine`), with the Hollow's name and city where known.
pub fn sd_hour_text(h: &HollowRead, region: &str, province: &str) -> String {
    match h {
        HollowRead::Found { name, near } => {
            sd_hour_line(name, near, if province.is_empty() { region } else { "" }, province)
        }
        _ => sd_hour_line("", "", if province.is_empty() { region } else { "" }, province),
    }
}

/// `isHollow(loc)`: a Hollow of any slot.
pub fn is_hollow(loc: Option<&Value>) -> bool {
    loc.is_some_and(|l| {
        truthy(l.get("superTier")) && l.get("sdSlot").and_then(Value::as_f64).is_some_and(is_safe_integer)
    })
}
