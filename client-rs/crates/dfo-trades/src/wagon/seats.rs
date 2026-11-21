//! The seats in the back (src/systems/wagon/wagonSeats.js): who may ask, the words a rider and an owner say, and the
//! owner's book of riders over a clock handed in.

use std::collections::{HashMap, HashSet};

use dfo_motor::jsmath::{cos, sin};
use dfo_travel::js;
use serde_json::Value;

use crate::horse::law::V3;

pub const RIDE_ASK_TTL_MS: f64 = 30_000.0;
pub const RIDE_REASK_MS: f64 = 15_000.0;
pub const RIDE_ASK_REACH: f64 = 6.0;
pub const MAX_SEATS: usize = 4;
pub const GET_DOWN_STEP: f64 = 1.6;
pub const GET_DOWN_REACH: f64 = 6.0;

/// A seat: where its rider's feet are and which way they face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub feet: V3,
    pub yaw: f64,
}
/// Where a rider gets down from `seat`: over the side behind them, clear of the wagon's box.
pub fn get_down_point(seat: &Seat) -> V3 {
    [seat.feet[0] - sin(seat.yaw) * GET_DOWN_STEP, seat.feet[1], seat.feet[2] - cos(seat.yaw) * GET_DOWN_STEP]
}
/// A peer id as the wire carries one: `^[A-Za-z0-9_-]{1,64}$`.
pub fn valid_peer_id(v: &Value) -> bool {
    v.as_str().is_some_and(peer_id_ok)
}
pub fn peer_id_ok(s: &str) -> bool {
    (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The rows' and the prompts' words.
pub mod text {
    pub const ASK: &str = "Ask to ride";
    pub const GET_OFF: &str = "Get down";
    pub const FULL: &str = "There is no seat free in the back.";
    pub const NO_SEATS: &str = "There is no room to ride in the back of this wagon.";
    pub const GOT_OFF: &str = "You climb down from the wagon.";
    pub const OWNER_GONE: &str = "The wagon you rode in is gone; you climb down.";
    pub const LIFTED: &str = "The town watch lifts the wagon out from under you!";
    pub const TOO_FAR: &str = "You are too far away...";
    pub fn asking(owner: &str) -> String {
        format!("You ask {owner} for a seat in the back.")
    }
    pub fn asked(rider: &str) -> String {
        format!("{rider} asks to ride in the back of your wagon.")
    }
    pub fn accepted(owner: &str) -> String {
        format!("{owner} waves you up into the back of the wagon.")
    }
    pub fn declined(owner: &str) -> String {
        format!("{owner} has no room for you.")
    }
    pub fn no_answer(owner: &str) -> String {
        format!("{owner} did not answer.")
    }
    pub fn seated(rider: &str) -> String {
        format!("{rider} climbs into the back of your wagon.")
    }
    pub fn left(rider: &str) -> String {
        format!("{rider} climbs down from your wagon.")
    }
    pub fn left_behind(owner: &str) -> String {
        format!("You could not go with {owner}; you climb down.")
    }
    pub fn lapsed(rider: &str) -> String {
        format!("{rider} is no longer asking to ride.")
    }
}

/// A rider's word (`wr`): asking an owner, or seated in an owner's seat.
#[derive(Clone, Debug, PartialEq)]
pub enum RideWord {
    Ask(String),
    Seated(String, usize),
}
fn seat_index(v: &Value) -> Option<usize> {
    v.as_f64().filter(|&x| js::is_integer(x) && x >= 0.0 && x < MAX_SEATS as f64).map(|x| x as usize)
}
/// A rider's word through the door, or None.
pub fn valid_ride_word(raw: &Value) -> Option<RideWord> {
    let o = raw.as_object()?;
    if let Some(a) = o.get("a") {
        return a.as_str().filter(|s| peer_id_ok(s)).map(|s| RideWord::Ask(s.into()));
    }
    let s = o.get("s")?.as_array()?;
    if s.len() != 2 || !valid_peer_id(&s[0]) {
        return None;
    }
    Some(RideWord::Seated(s[0].as_str()?.into(), seat_index(&s[1])?))
}
/// A rider's word as their frame says it.
pub fn ride_word(owner: &str, seat: Option<usize>) -> Value {
    match seat {
        Some(k) => serde_json::json!({ "s": [owner, k] }),
        None => serde_json::json!({ "a": owner }),
    }
}
/// An owner's passengers (`hv.ps`) through the door: at most MAX_SEATS, each seat and rider once; `[]` when absent
/// (`None` for the raw), None when it is not one.
pub fn valid_passengers(raw: Option<&Value>) -> Option<Vec<(String, usize)>> {
    let Some(raw) = raw else { return Some(Vec::new()) };
    let a = raw.as_array()?;
    if a.len() > MAX_SEATS {
        return None;
    }
    let (mut seats, mut riders, mut out) = (HashSet::new(), HashSet::new(), Vec::new());
    for e in a {
        let e = e.as_array().filter(|e| e.len() == 2)?;
        let id = e[0].as_str().filter(|s| peer_id_ok(s))?;
        let k = seat_index(&e[1])?;
        if !seats.insert(k) || !riders.insert(id) {
            return None;
        }
        out.push((id.to_string(), k));
    }
    Some(out)
}
/// The lowest seat of `n` no player holds; None when none is free.
pub fn free_wagon_seat(n: usize, taken: &[usize]) -> Option<usize> {
    (0..n).find(|k| !taken.contains(k))
}
/// Each companion's seat, in order: the seats no player holds; a companion past them walks (None).
pub fn companion_seats(n: usize, player_seats: &[usize], count: usize, riding: bool) -> Vec<Option<usize>> {
    let free: Vec<usize> = if riding { (0..n).filter(|k| !player_seats.contains(k)).collect() } else { Vec::new() };
    (0..count).map(|i| free.get(i).copied()).collect()
}

/// What a rider's word changed in the book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    Asked,
    Left,
}
/// The owner's book of riders, over `now` handed in. Maps keep insertion order as the JS's do.
#[derive(Clone, Debug, Default)]
pub struct RideBook {
    asks: Vec<(String, f64)>,
    seated: Vec<(String, usize)>,
    declined: HashMap<String, f64>,
}
impl RideBook {
    fn seat_at(&self, r: &str) -> Option<usize> {
        self.seated.iter().position(|e| e.0 == r)
    }
    fn ask_at(&self, r: &str) -> Option<usize> {
        self.asks.iter().position(|e| e.0 == r)
    }
    pub fn hear(&mut self, rider: &str, word: Option<&RideWord>, me: Option<&str>, now: f64) -> Option<Heard> {
        if !peer_id_ok(rider) {
            return None;
        }
        let asking = matches!(word, Some(RideWord::Ask(o)) if Some(o.as_str()) == me);
        let sitting = matches!(word, Some(RideWord::Seated(o, _)) if Some(o.as_str()) == me);
        if let Some(i) = self.seat_at(rider) {
            if !sitting && !asking {
                self.seated.remove(i);
                return Some(Heard::Left);
            }
        }
        let held = self.declined.get(rider).copied().unwrap_or(0.0) > now;
        if asking && self.seat_at(rider).is_none() && self.ask_at(rider).is_none() && !held {
            self.asks.push((rider.into(), now));
            return Some(Heard::Asked);
        }
        if !asking {
            if let Some(i) = self.ask_at(rider) {
                self.asks.remove(i);
            }
        }
        None
    }
    pub fn accept(&mut self, rider: &str, n: usize) -> bool {
        let Some(i) = self.ask_at(rider) else { return false };
        self.asks.remove(i);
        let taken: Vec<usize> = self.seated.iter().map(|e| e.1).collect();
        let Some(k) = free_wagon_seat(n, &taken) else { return false };
        match self.seat_at(rider) {
            Some(j) => self.seated[j].1 = k,
            None => self.seated.push((rider.into(), k)),
        }
        true
    }
    pub fn decline(&mut self, rider: &str, now: f64) {
        if let Some(i) = self.ask_at(rider) {
            self.asks.remove(i);
        }
        self.declined.insert(rider.into(), now + RIDE_REASK_MS);
    }
    pub fn drop_rider(&mut self, rider: &str) {
        self.asks.retain(|e| e.0 != rider);
        self.seated.retain(|e| e.0 != rider);
    }
    pub fn fit(&mut self, n: usize) {
        self.seated.retain(|e| e.1 < n);
        if n == 0 {
            self.asks.clear();
        }
    }
    pub fn lapse(&mut self, now: f64) -> Vec<String> {
        let (gone, kept): (Vec<_>, Vec<_>) = self.asks.drain(..).partition(|e| now - e.1 > RIDE_ASK_TTL_MS);
        self.asks = kept;
        gone.into_iter().map(|e| e.0).collect()
    }
    /// The asks standing, oldest first.
    pub fn asks(&self) -> Vec<(String, f64)> {
        let mut a = self.asks.clone();
        dfo_js::sort_by(&mut a, |x, y| x.1 - y.1);
        a
    }
    /// Who sits where, by seat.
    pub fn passengers(&self) -> Vec<(String, usize)> {
        let mut p = self.seated.clone();
        p.sort_by_key(|e| e.1);
        p
    }
    pub fn seat_of(&self, rider: &str) -> Option<usize> {
        self.seat_at(rider).map(|i| self.seated[i].1)
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
