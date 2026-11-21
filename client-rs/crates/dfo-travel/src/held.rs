//! The held clock (src/net/realm/heldClock.js): the minutes a home keeps for a character, which its night's sleep, its
//! loitering, its journeys and its training waits move. The home owns it; the client shows its waits and predicts the
//! next answer with these same rules.
//!
//! Only the clock's own fields are ported. The books a held record also carries (claims, quests, spoils, proofs, laws,
//! kept acts and the like) belong to the other rule crates, and `held_of` drops them.

use crate::js::JsMath;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::is_safe_integer;

/// Held minutes a real minute.
pub const HELD_MINUTES_PER_REAL_MINUTE: i64 = 12;
const SECONDS_PER_MINUTE: i64 = 60 / HELD_MINUTES_PER_REAL_MINUTE;
/// A night's sleep: the minutes it adds, and the real seconds before the next.
pub const HELD_NIGHT_MINUTES: i64 = 480;
pub const HELD_NIGHT_SECONDS: i64 = 600;
/// The minutes between two raises past (strictly more than this).
pub const HELD_RAISE_MINUTES: i64 = 360;
/// The minutes between two training sessions.
pub const HELD_TRAIN_MINUTES: i64 = 720;
/// The minutes a training session takes.
pub const HELD_SESSION_MINUTES: i64 = 180;
/// The most hours one loiter may ask.
pub const HELD_LOITER_HOURS_MOST: i64 = 12;
/// The real seconds an hour's loiter holds the next one off.
pub const HELD_LOITER_SECONDS_PER_HOUR: f64 = 1.25;

/// The last journey the home paid for, kept so a failed arrival can be given back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JourneyKept {
    /// The act's id: 16 lowercase hex digits.
    pub i: String,
    /// Gold paid from the purse beyond the pieces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c: Option<i64>,
    /// Gold paid in pieces (inns).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<i64>,
    /// The minutes the journey put on the clock.
    pub m: i64,
    /// The seat the journey left from.
    pub s: String,
    /// When it was paid.
    pub t: i64,
    /// Given back already.
    #[serde(default, skip_serializing_if = "std::ops::Not::not", with = "one_flag")]
    pub r: bool,
}

mod one_flag {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &bool, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(u8::from(*v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
        Ok(u8::deserialize(d)? == 1)
    }
}

/// A held clock: its minutes and real seconds, and the marks the gates measure from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub minutes: i64,
    pub seconds: i64,
    /// The minute of the last raise.
    pub raise: Option<i64>,
    /// The minute of the last training session.
    pub train: Option<i64>,
    /// The second of the last night's sleep.
    pub night: Option<i64>,
    /// The second of the last loiter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lo: Option<i64>,
    /// Training sessions taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
    /// The last journey paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jv: Option<JourneyKept>,
}

fn count(v: &Value) -> Option<i64> {
    let n = v.as_f64()?;
    (is_safe_integer(n) && n >= 0.0).then_some(n as i64)
}
/// A mark: null (or absent), or a count no greater than `most`. `Err` for anything else.
fn mark(v: Option<&Value>, most: i64) -> Result<Option<i64>, ()> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(x) => match count(x) {
            Some(n) if n <= most => Ok(Some(n)),
            _ => Err(()),
        },
    }
}
fn is_act_id(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?;
    (s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then(|| s.to_string())
}
/// Gold paid: absent, or a whole number past 0. `Err` for anything else.
fn paid(v: Option<&Value>) -> Result<Option<i64>, ()> {
    match v {
        None => Ok(None),
        Some(x) => match x.as_f64() {
            Some(n) if is_safe_integer(n) && n > 0.0 => Ok(Some(n as i64)),
            _ => Err(()),
        },
    }
}

/// A kept journey read off the wire, or `None` when any part is wrong.
pub fn journey_kept_of(v: &Value) -> Option<JourneyKept> {
    let o = v.as_object()?;
    let i = is_act_id(o.get("i"))?;
    let c = paid(o.get("c")).ok()?;
    let p = paid(o.get("p")).ok()?;
    let m = count(o.get("m")?)?;
    let s = o.get("s")?.as_str()?;
    let len = s.encode_utf16().count();
    if len == 0 || len > 64 {
        return None;
    }
    let t = count(o.get("t")?)?;
    let r = match o.get("r") {
        None => false,
        Some(x) if x.as_f64() == Some(1.0) => true,
        _ => return None,
    };
    Some(JourneyKept { i, c, p, m, s: s.to_string(), t, r })
}

/// A fresh clock.
pub fn new_held() -> Held {
    Held::default()
}

/// A held clock read off the wire: `None` for anything that is not one.
pub fn held_of(v: &Value) -> Option<Held> {
    let o = v.as_object()?;
    let minutes = count(o.get("minutes")?)?;
    let seconds = count(o.get("seconds")?)?;
    let raise = mark(o.get("raise"), minutes).ok()?;
    let train = mark(o.get("train"), minutes).ok()?;
    let night = mark(o.get("night"), seconds).ok()?;
    let lo = o.get("lo").and_then(count).filter(|&n| n <= seconds);
    let ts = o.get("ts").and_then(count).filter(|&n| n > 0);
    let jv = o.get("jv").and_then(journey_kept_of);
    Some(Held { minutes, seconds, raise, train, night, lo, ts, jv })
}

/// The clock `s` real seconds on (a whole number past 0; anything else leaves it).
pub fn held_ticked(held: &Held, s: f64) -> Held {
    if !(is_safe_integer(s) && s > 0.0) {
        return held.clone();
    }
    let seconds = held.seconds + s as i64;
    let minutes = held.minutes + seconds.div_euclid(SECONDS_PER_MINUTE) - held.seconds.div_euclid(SECONDS_PER_MINUTE);
    Held { seconds, minutes, ..held.clone() }
}

/// May the character sleep a night now?
pub fn night_held_open(held: &Held) -> bool {
    held.night.is_none_or(|n| held.seconds - n >= HELD_NIGHT_SECONDS)
}
/// The clock after a night's sleep.
pub fn held_night(held: &Held) -> Held {
    Held { night: Some(held.seconds), minutes: held.minutes + HELD_NIGHT_MINUTES, ..held.clone() }
}
/// The clock after a training session.
pub fn held_trained(held: &Held) -> Held {
    Held {
        train: Some(held.minutes),
        minutes: held.minutes + HELD_SESSION_MINUTES,
        ts: Some(held.ts.unwrap_or(0) + 1),
        ..held.clone()
    }
}
/// The clock after a raise.
pub fn held_raised(held: &Held) -> Held {
    Held { raise: Some(held.minutes), ..held.clone() }
}

/// Is a loiter's ask well formed: `h` hours in 1..12, and `q` a whole number when given.
pub fn loiter_frame_ok(m: &Value) -> bool {
    let Some(o) = m.as_object() else { return false };
    let h_ok = o
        .get("h")
        .and_then(Value::as_f64)
        .is_some_and(|h| is_safe_integer(h) && h >= 1.0 && h <= HELD_LOITER_HOURS_MOST as f64);
    let q_ok = o.get("q").is_none_or(|q| q.as_f64().is_some_and(is_safe_integer));
    h_ok && q_ok
}
/// May the character loiter `hours` now?
pub fn loiter_held_open(held: &Held, hours: f64) -> bool {
    held.lo.is_none_or(|lo| {
        // Math.js_max(0, NaN) is NaN in the JS, which keeps the gate shut.
        let wait = (hours * HELD_LOITER_SECONDS_PER_HOUR).floor() - 1.0;
        !wait.is_nan() && (held.seconds - lo) as f64 >= wait.js_max(0.0)
    })
}
/// The clock after loitering `hours` (whole hours).
pub fn held_loitered(held: &Held, hours: f64) -> Held {
    let n = whole_or_zero(hours).saturating_mul(60);
    Held { minutes: held.minutes.saturating_add(n), lo: Some(held.seconds), ..held.clone() }
}

fn whole_or_zero(x: f64) -> i64 {
    let f = x.floor();
    if f.is_nan() || f <= 0.0 {
        0
    } else {
        f as i64
    }
}

/// The clock after a journey of `minutes`: the gates' marks move with it, so a journey never opens a gate.
pub fn held_journeyed(held: &Held, minutes: f64) -> Held {
    let n = whole_or_zero(minutes);
    Held {
        minutes: held.minutes.saturating_add(n),
        raise: held.raise.map(|m| m.saturating_add(n)),
        train: held.train.map(|m| m.saturating_add(n)),
        ..held.clone()
    }
}

/// The clock keeping a paid journey (`gold_c`, `gold_p`: the purse's and the pieces' changes, 0 or below). A bad id or
/// seat keeps no journey, and drops the last.
pub fn held_journey_kept(held: &Held, i: &str, gold_c: f64, gold_p: f64, minutes: f64, seat: &str, now: f64) -> Held {
    let c = -gold_c;
    let p = -gold_p;
    let mut o = serde_json::Map::new();
    o.insert("i".into(), Value::from(i));
    if c > 0.0 {
        o.insert("c".into(), Value::from(c));
    }
    if p > 0.0 {
        o.insert("p".into(), Value::from(p));
    }
    o.insert("m".into(), Value::from(whole_or_zero(minutes)));
    o.insert("s".into(), Value::from(seat));
    o.insert("t".into(), Value::from(now));
    Held { jv: journey_kept_of(&Value::Object(o)), ..held.clone() }
}

/// The clock giving a journey's minutes back (once its fare is given back).
pub fn held_journey_back(held: &Held) -> Held {
    let Some(j) = &held.jv else { return held.clone() };
    let off = |m: Option<i64>| m.map(|m| (m - j.m).max(0));
    Held {
        minutes: (held.minutes - j.m).max(0),
        raise: off(held.raise),
        train: off(held.train),
        jv: Some(JourneyKept { r: true, ..j.clone() }),
        ..held.clone()
    }
}

/// The gates an act can wait on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Raise,
    Train,
}
/// The gate an act's kind waits on: `raise`, `train`, and `lesson` (a training gate).
pub fn gate_of(kind: &str) -> Option<Gate> {
    match kind {
        "raise" => Some(Gate::Raise),
        "train" | "lesson" => Some(Gate::Train),
        _ => None,
    }
}
/// Is the act's gate open?
pub fn held_gate_open(held: &Held, kind: &str) -> bool {
    match gate_of(kind) {
        Some(Gate::Raise) => held.raise.is_none_or(|r| held.minutes - r > HELD_RAISE_MINUTES),
        Some(Gate::Train) => held.train.is_none_or(|t| held.minutes - t >= HELD_TRAIN_MINUTES),
        None => true,
    }
}
/// The clock after the act.
pub fn held_acted(held: &Held, kind: &str) -> Held {
    match gate_of(kind) {
        Some(Gate::Raise) => held_raised(held),
        Some(Gate::Train) => held_trained(held),
        None => held.clone(),
    }
}

/// The real seconds each gate still waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldWaits {
    pub night: i64,
    pub raise: i64,
    pub train: i64,
}
pub fn held_waits(held: &Held) -> HeldWaits {
    let minutes_wait = |need: i64| {
        if need > 0 {
            need * SECONDS_PER_MINUTE - held.seconds % SECONDS_PER_MINUTE
        } else {
            0
        }
    };
    HeldWaits {
        night: held.night.map_or(0, |n| (HELD_NIGHT_SECONDS - (held.seconds - n)).max(0)),
        raise: held.raise.map_or(0, |r| minutes_wait(HELD_RAISE_MINUTES + 1 - (held.minutes - r))),
        train: held.train.map_or(0, |t| minutes_wait(HELD_TRAIN_MINUTES - (held.minutes - t))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn huge_journeys_do_not_overflow() {
        let h = Held { minutes: 5, raise: Some(1), ..Held::default() };
        assert_eq!(held_journeyed(&h, 1e19).minutes, i64::MAX);
        assert_eq!(held_loitered(&h, f64::INFINITY).minutes, i64::MAX);
        assert!(!loiter_held_open(&Held { seconds: 100, lo: Some(0), ..Held::default() }, f64::NAN));
    }
}
