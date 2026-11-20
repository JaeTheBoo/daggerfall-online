//! The seats in the back on the world host (src/scenes/wagon/wagonRiders.js): both ends of the ride for one client -
//! a rider asking, sitting, following a journey and getting down; an owner hearing asks, seating and turning away.
//! The host's doors are [`RiderDeps`]; a journey's outcome comes back through [`WagonRiders::travel_done`].

use dfo_motor::jsmath::hypot;
use dfo_travel::wagon::valid_wagon_kind;
use serde_json::Value;

use super::seats::{
    companion_seats, get_down_point, ride_word, text, valid_ride_word, RideBook, RideWord, Seat, GET_DOWN_REACH,
    RIDE_ASK_REACH, RIDE_ASK_TTL_MS,
};
use crate::horse::law::V3;

pub const GO_LEAD_MS: f64 = 1200.0;
pub const GO_HOLD_MS: f64 = 30_000.0;
pub const ARRIVE_WAIT_MS: f64 = 15_000.0;
pub const RIDE_LOST_GRACE_MS: f64 = 2000.0;
pub const ROW_ASK: &str = "wagon:ride";
pub const ROW_DOWN: &str = "wagon:down";

/// Another player's wagon as the pool hears it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeerRide {
    /// Its kind's key; None while its model is not up.
    pub model: Option<String>,
    pub passengers: Vec<(String, usize)>,
    pub declined: Vec<String>,
    pub go: Option<[f64; 3]>,
    /// The town watch has it in hand.
    pub held: bool,
}
/// A plaque row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub id: &'static str,
    pub label: &'static str,
}

/// The host's doors.
pub trait RiderDeps {
    fn self_id(&self) -> Option<String>;
    /// A player's name; '' reads "Someone".
    fn name(&self, id: &str) -> String;
    fn now(&self) -> f64;
    fn say(&mut self, text: &str);
    fn changed(&mut self) {}
    fn peer_ride(&self, owner: &str) -> Option<PeerRide>;
    fn peer_seat(&self, owner: &str, seat: usize) -> Option<Seat>;
    fn my_seat_count(&self) -> usize;
    fn my_seats_known(&self) -> bool {
        true
    }
    fn my_seat(&self, k: usize) -> Option<Seat>;
    /// The seat as the wagon is drawn (its feet and its grow), or None.
    fn seat_drawn(&self, _owner: &str, _seat: usize) -> Option<(V3, f64)> {
        None
    }
    fn pin(&mut self, feet: V3, yaw: f64);
    fn unpin(&mut self, at: Option<V3>);
    fn feet(&self) -> Option<V3>;
    /// A scene point in the world's own frame; None where the host has no such frame.
    fn world(&self, _p: V3) -> Option<V3> {
        None
    }
    fn jump_pressed(&mut self) -> bool;
    fn traveling(&self) -> bool;
    fn can_travel(&self) -> bool;
    /// The party's journey to map pixel `to`, landing beside `owner`'s wagon; its end said by travel_done.
    fn travel(&mut self, to: [f64; 2], owner: &str, owner_name: &str, n: f64);
    fn prompt_render(&mut self) {}
    fn draw_at(&mut self, _feet: Option<V3>, _g: f64) {}
}

#[derive(Clone, Debug, PartialEq)]
struct Ride {
    owner: String,
    at: f64,
    seat: Option<usize>,
    go: Option<f64>,
    wait: f64,
    lost: Option<f64>,
    following: bool,
    followed: bool,
    pinned: Option<V3>,
}

/// One client's ride state.
#[derive(Clone, Debug, Default)]
pub struct WagonRiders {
    book: RideBook,
    ride: Option<Ride>,
    go_seq: f64,
    go: Option<[f64; 3]>,
    go_at: f64,
    declined_until: Vec<(String, f64)>,
    seat_words: Vec<(String, (String, usize))>,
}

fn name_of(d: &dyn RiderDeps, id: &str) -> String {
    let n = d.name(id);
    if n.is_empty() {
        "Someone".into()
    } else {
        n
    }
}
fn seats_of(model: Option<&str>) -> usize {
    model.and_then(valid_wagon_kind).map_or(0, |k| usize::from(k.seats))
}

impl WagonRiders {
    pub fn new() -> Self {
        Self::default()
    }

    // ---- as a rider ----

    /// "Ask to ride" (or "Get down") pressed on `owner`'s wagon; false when the row is not ours.
    pub fn press(&mut self, d: &mut dyn RiderDeps, owner: &str, id: &str, distance: f64) -> bool {
        if id == ROW_DOWN {
            if self.ride.as_ref().is_some_and(|r| r.owner == owner) {
                self.get_down(d, Some(text::GOT_OFF));
            }
            return true;
        }
        if id != ROW_ASK {
            return false;
        }
        if !(distance <= RIDE_ASK_REACH) {
            d.say(text::TOO_FAR);
            return true;
        }
        if self.ride.as_ref().is_some_and(|r| r.seat.is_some()) {
            self.get_down(d, Some(text::GOT_OFF));
        }
        let r = d.peer_ride(owner);
        let seats = seats_of(r.as_ref().and_then(|r| r.model.as_deref()));
        let Some(r) = r.filter(|_| seats > 0) else {
            d.say(text::NO_SEATS);
            return true;
        };
        if r.passengers.len() >= seats {
            d.say(text::FULL);
            return true;
        }
        self.ride = Some(Ride {
            owner: owner.into(),
            at: d.now(),
            seat: None,
            go: r.go.map(|g| g[2]),
            wait: 0.0,
            lost: None,
            following: false,
            followed: false,
            pinned: None,
        });
        d.changed();
        let n = name_of(d, owner);
        d.say(&text::asking(&n));
        true
    }
    /// Down from the wagon, beside it, `said` when seated - or just no longer asking.
    pub fn get_down(&mut self, d: &mut dyn RiderDeps, said: Option<&str>) {
        let was = self.ride.take();
        d.draw_at(None, 1.0);
        if was.is_some() {
            d.changed();
        }
        let Some(was) = was else { return };
        let Some(seat) = was.seat else { return };
        let at = d.peer_seat(&was.owner, seat);
        let body = d.feet();
        let near = at.filter(|a| body.is_none_or(|b| hypot(&[b[0] - a.feet[0], b[2] - a.feet[2]]) <= GET_DOWN_REACH));
        d.unpin(near.map(|a| get_down_point(&a)));
        if let Some(t) = said.filter(|t| !t.is_empty()) {
            d.say(t);
        }
    }
    /// Out of the ride where I stand: no seat held, no step beside the wagon, no line.
    pub fn leave(&mut self, d: &mut dyn RiderDeps) {
        let was = self.ride.take();
        d.draw_at(None, 1.0);
        if was.is_some() {
            d.changed();
        }
    }
    /// The plaque's rows over another player's wagon (`kind` its key, `kept` the cell's kept word).
    pub fn acts(&self, owner: &str, kind: Option<&str>, kept: bool) -> Vec<Row> {
        if kept || seats_of(kind) == 0 {
            return Vec::new();
        }
        if self.ride.as_ref().is_some_and(|r| r.owner == owner && r.seat.is_some()) {
            return vec![Row { id: ROW_DOWN, label: text::GET_OFF }];
        }
        vec![Row { id: ROW_ASK, label: text::ASK }]
    }

    // ---- as an owner ----

    /// Another player's `wr` (None: they said none).
    pub fn hear(&mut self, d: &mut dyn RiderDeps, rider: &str, raw: Option<&Value>) {
        let word = raw.filter(|v| !v.is_null()).and_then(valid_ride_word);
        match &word {
            Some(RideWord::Seated(o, k)) => match self.seat_words.iter_mut().find(|e| e.0 == rider) {
                Some(e) => e.1 = (o.clone(), *k),
                None => self.seat_words.push((rider.into(), (o.clone(), *k))),
            },
            _ => self.seat_words.retain(|e| e.0 != rider),
        }
        let me = d.self_id();
        match self.book.hear(rider, word.as_ref(), me.as_deref(), d.now()) {
            Some(super::seats::Heard::Left) => {
                let n = name_of(d, rider);
                d.say(&text::left(&n));
            }
            Some(super::seats::Heard::Asked) => d.prompt_render(),
            None => {}
        }
    }
    /// A rider gone from the room.
    pub fn forget(&mut self, rider: &str) {
        self.book.drop_rider(rider);
        self.seat_words.retain(|e| e.0 != rider);
    }
    /// The room's players now: a rider of mine who left it gets down with them.
    pub fn sweep(&mut self, d: &mut dyn RiderDeps, alive: &[String]) {
        let has = |r: &str| alive.iter().any(|a| a == r);
        let journey = self.go.is_some() && d.now() - self.go_at < GO_HOLD_MS;
        if !journey {
            for (rider, _) in self.book.passengers() {
                if !has(&rider) {
                    self.book.drop_rider(&rider);
                    let n = name_of(d, &rider);
                    d.say(&text::left(&n));
                }
            }
        }
        for (rider, _) in self.book.asks() {
            if !has(&rider) {
                self.book.drop_rider(&rider);
            }
        }
        self.seat_words.retain(|e| has(&e.0));
    }
    pub fn accept(&mut self, d: &mut dyn RiderDeps, rider: &str) {
        let n = name_of(d, rider);
        if !self.book.asks().iter().any(|a| a.0 == rider) {
            d.say(&text::lapsed(&n));
            return;
        }
        if !self.book.accept(rider, d.my_seat_count()) {
            d.say(text::FULL);
            return;
        }
        d.say(&text::seated(&n));
    }
    pub fn decline(&mut self, d: &mut dyn RiderDeps, rider: &str) {
        let now = d.now();
        self.book.decline(rider, now);
        match self.declined_until.iter_mut().find(|e| e.0 == rider) {
            Some(e) => e.1 = now + 4000.0,
            None => self.declined_until.push((rider.into(), now + 4000.0)),
        }
    }
    /// The asks standing, oldest first.
    pub fn asks(&self) -> Vec<(String, f64)> {
        self.book.asks()
    }
    /// A fast travel of mine to map pixel `to`: true when riders sit in my wagon and were told.
    pub fn announce(&mut self, d: &dyn RiderDeps, to: [f64; 2]) -> bool {
        if self.book.passengers().is_empty() {
            return false;
        }
        self.go_seq += 1.0;
        let i = |x: f64| f64::from(dfo_travel::js::to_int32(x));
        self.go = Some([i(to[0]), i(to[1]), self.go_seq]);
        self.go_at = d.now();
        true
    }
    /// A fast travel of mine my wagon does not go on: my riders' seats given up first.
    pub fn release(&mut self) -> bool {
        if self.book.passengers().is_empty() {
            return false;
        }
        self.book.fit(0);
        true
    }

    /// One frame, after the pool stepped: my riders kept to my seats, my ride kept to its seat.
    pub fn frame(&mut self, d: &mut dyn RiderDeps) {
        let now = d.now();
        if d.my_seats_known() {
            self.book.fit(d.my_seat_count());
        }
        if self.go.is_some() && now - self.go_at > GO_HOLD_MS {
            self.go = None;
        }
        self.book.lapse(now);
        self.declined_until.retain(|e| e.1 > now);
        d.prompt_render();
        if self.ride.as_ref().is_none_or(|r| r.seat.is_none()) {
            d.draw_at(None, 1.0);
        }
        let Some(mut ride) = self.ride.take() else { return };
        if ride.following {
            if d.traveling() {
                ride.wait = now + ARRIVE_WAIT_MS;
                ride.followed = true;
            } else if ride.followed {
                ride.following = false;
                ride.followed = false;
            }
        }
        if ride.seat.is_some() && !d.traveling() && d.jump_pressed() {
            self.ride = Some(ride);
            self.get_down(d, Some(text::GOT_OFF));
            return;
        }
        let r = d.peer_ride(&ride.owner).filter(|r| r.model.is_some());
        let Some(r) = r else {
            ride.pinned = None;
            d.draw_at(None, 1.0);
            let lost = *ride.lost.get_or_insert(now);
            let (seated, wait, at) = (ride.seat.is_some(), ride.wait, ride.at);
            self.ride = Some(ride);
            if seated {
                if !d.traveling() && !(wait > now) && now - lost >= RIDE_LOST_GRACE_MS {
                    self.get_down(d, Some(text::OWNER_GONE));
                }
            } else if now - at > RIDE_ASK_TTL_MS {
                self.lapse_ask(d, false);
            }
            return;
        };
        ride.lost = None;
        if r.held && ride.seat.is_some() {
            self.ride = Some(ride);
            self.get_down(d, Some(text::LIFTED));
            return;
        }
        let seats = seats_of(r.model.as_deref());
        let me = d.self_id();
        let mine = r.passengers.iter().find(|e| Some(&e.0) == me.as_ref() && e.1 < seats).map(|e| e.1);
        match (ride.seat, mine) {
            (None, _) if me.as_ref().is_some_and(|m| r.declined.contains(m)) => {
                self.ride = Some(ride);
                self.lapse_ask(d, true);
                return;
            }
            (None, None) => {
                let at = ride.at;
                self.ride = Some(ride);
                if now - at > RIDE_ASK_TTL_MS {
                    self.lapse_ask(d, false);
                }
                return;
            }
            (None, Some(k)) => {
                ride.seat = Some(k);
                d.changed();
                let n = name_of(d, &ride.owner);
                d.say(&text::accepted(&n));
            }
            (Some(_), None) => {
                self.ride = Some(ride);
                self.get_down(d, Some(text::GOT_OFF));
                return;
            }
            (Some(_), Some(k)) => ride.seat = Some(k),
        }
        if let Some(go) = r.go.filter(|g| Some(g[2]) != ride.go) {
            ride.go = Some(go[2]);
            let owner = ride.owner.clone();
            let n = name_of(d, &owner);
            if !d.can_travel() {
                self.ride = Some(ride);
                self.get_down(d, Some(&text::left_behind(&n)));
                return;
            }
            ride.wait = now + ARRIVE_WAIT_MS;
            ride.following = true;
            ride.followed = false;
            ride.pinned = None;
            self.ride = Some(ride);
            d.draw_at(None, 1.0);
            d.travel([go[0], go[1]], &owner, &n, go[2]);
            return;
        }
        let (owner, seat) = (ride.owner.clone(), ride.seat.unwrap_or(0));
        let at = d.peer_seat(&owner, seat);
        let here = d.feet().and_then(|b| d.world(b));
        if let (Some(h), Some(p)) = (here, ride.pinned) {
            if hypot(&[h[0] - p[0], h[2] - p[2]]) > GET_DOWN_REACH {
                self.ride = Some(ride);
                self.leave(d);
                return;
            }
        }
        if let Some(a) = at {
            d.pin(a.feet, a.yaw);
        }
        ride.pinned = at.and_then(|a| d.world(a.feet));
        self.ride = Some(ride);
        let drawn = d.seat_drawn(&owner, seat);
        let g = drawn.map_or(1.0, |x| x.1);
        d.draw_at(drawn.filter(|x| x.1 > 1.0).map(|x| x.0), g);
    }
    /// An ask the owner turned down (`declined`) or never answered: dropped, and said.
    fn lapse_ask(&mut self, d: &mut dyn RiderDeps, declined: bool) {
        let Some(o) = self.ride.take().map(|r| r.owner) else { return };
        d.changed();
        let n = name_of(d, &o);
        d.say(&if declined { text::declined(&n) } else { text::no_answer(&n) });
    }
    /// The journey `n` to `owner`'s far end ended; one that did not go stands me down where I am, told.
    pub fn travel_done(&mut self, d: &mut dyn RiderDeps, owner: &str, n: f64, ok: bool) {
        if ok {
            return;
        }
        if let Some(r) = self.ride.as_mut().filter(|r| r.owner == owner && r.go == Some(n)) {
            r.wait = 0.0;
            let name = name_of(d, owner);
            self.get_down(d, Some(&text::left_behind(&name)));
        }
    }

    // ---- what the host reads ----

    pub fn seated(&self) -> bool {
        self.ride.as_ref().is_some_and(|r| r.seat.is_some())
    }
    /// My `wr`, for my foes frame.
    pub fn word(&self) -> Option<Value> {
        self.ride.as_ref().map(|r| ride_word(&r.owner, r.seat))
    }
    pub fn passengers(&self) -> Vec<(String, usize)> {
        self.book.passengers()
    }
    pub fn go(&self) -> Option<[f64; 3]> {
        self.go
    }
    pub fn declined(&self) -> Vec<String> {
        self.declined_until.iter().map(|e| e.0.clone()).collect()
    }
    pub fn player_seats(&self) -> Vec<usize> {
        self.book.passengers().iter().map(|e| e.1).collect()
    }
    /// The seat index the `i`th of my companions rides in, while my wagon goes with me.
    pub fn companion_seat_index(&self, n: usize, i: usize, riding: bool) -> Option<usize> {
        companion_seats(n, &self.player_seats(), i + 1, riding).get(i).copied().flatten()
    }
    pub fn companion_seat(&self, d: &dyn RiderDeps, i: usize, riding: bool) -> Option<Seat> {
        self.companion_seat_index(d.my_seat_count(), i, riding).and_then(|k| d.my_seat(k))
    }
    pub fn seated_in(&self) -> Option<(String, usize)> {
        self.ride.as_ref().and_then(|r| r.seat.map(|s| (r.owner.clone(), s)))
    }
    /// The players I ride with: my passengers, or, seated in another's wagon, its owner and those whose own word
    /// seats them in it.
    pub fn riding_with_me(&self) -> Vec<String> {
        let mut out: Vec<String> = self.book.passengers().into_iter().map(|e| e.0).collect();
        if let Some(r) = self.ride.as_ref().filter(|r| r.seat.is_some()) {
            out.push(r.owner.clone());
            out.extend(self.seat_words.iter().filter(|e| e.1 .0 == r.owner).map(|e| e.0.clone()));
        }
        out
    }
    /// Whether `peer`'s own word seats them in `seat` of `owner`'s wagon ('' mine).
    pub fn sits_in(&self, me: Option<&str>, peer: &str, owner: &str, seat: usize) -> bool {
        let owner = if owner.is_empty() { me } else { Some(owner) };
        self.seat_words.iter().find(|e| e.0 == peer).is_some_and(|e| Some(e.1 .0.as_str()) == owner && e.1 .1 == seat)
    }
    pub fn clear(&mut self, d: &mut dyn RiderDeps) {
        self.book.clear();
        self.ride = None;
        self.go = None;
        self.declined_until.clear();
        self.seat_words.clear();
        d.draw_at(None, 1.0);
    }
}
