//! The party arrival (`src/systems/party/partyArrival.js`): where a follower lands once the destination pixel is
//! built - beside the leader's feet when a spot there holds a body, else the place's own landing on dry, supported
//! ground - and the bounded wait for one. The collider and the streaming world are the host's.

use crate::party_js::{atan2, hypot2};
use crate::party_travel_law::{ring_start, BESIDE_LEVEL, BESIDE_OFFSETS, BESIDE_REACH};

/// src/player/motor.js `CAPSULE_HEIGHT`.
pub const CAPSULE_HEIGHT: f64 = 1.8;
pub const PARTY_ARRIVAL_WAIT_MS: f64 = 4000.0;
pub const PARTY_ARRIVAL_POLL_MS: f64 = 100.0;
pub const ARRIVAL_WAITING: &str = "Waiting for a safe party landing...";
pub const ARRIVAL_RETURNED: &str = "No safe landing found. You were sent back and not charged.";

/// What a capsule move answers (physics/collider.js `move`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapsuleMove {
    pub grounded: bool,
    pub hit_ceiling: bool,
    pub ground_key: Option<String>,
}

/// The host's collider, as the arrival asks it.
pub trait ArrivalCollider {
    /// The nearest hit's distance along `d` within `max` (Infinity or NaN for none).
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64;
    /// Move a capsule of `height` standing at `pos` (a Float32Array, moved in place) by the delta; `probe` asks for
    /// no side effects.
    fn move_capsule(&mut self, pos: &mut [f32; 3], dx: f64, dy: f64, dz: f64, height: f64, probe: bool) -> CapsuleMove;
}

/// A landing: the feet, the yaw facing the leader (none on their own spot or the place's), the ground's key.
#[derive(Clone, Debug, PartialEq)]
pub struct PartyLanding {
    pub pos: [f64; 3],
    pub yaw: Option<f64>,
    pub ground_key: Option<String>,
}

/// `supportedPartyPosition(collider, at, minimumY)`: a copy of the capsule dropped a level; none for an unresolved
/// body, a ceiling, a shove sideways, a level too far below, or under `minimum_y`.
pub fn supported_party_position(c: &mut dyn ArrivalCollider, at: [f64; 3], minimum_y: f64) -> Option<PartyLanding> {
    if !at.iter().all(|v| v.is_finite()) {
        return None;
    }
    let mut pos = [at[0] as f32, at[1] as f32, at[2] as f32];
    let hit = c.move_capsule(&mut pos, 0.0, -BESIDE_LEVEL, 0.0, CAPSULE_HEIGHT, true);
    let p = [pos[0] as f64, pos[1] as f64, pos[2] as f64];
    if !hit.grounded
        || hit.hit_ceiling
        || hypot2(p[0] - at[0], p[2] - at[2]) > 0.15
        || (p[1] - at[1]).abs() > BESIDE_LEVEL
        || p[1] < minimum_y
    {
        return None;
    }
    Some(PartyLanding { pos: p, yaw: None, ground_key: hit.ground_key })
}

/// `partyArrivalBeside(at, collider, seat, minimumY)`: the ring beside the leader at one, a half and twice the step,
/// from the seat's own spot; else the leader's own spot.
pub fn party_arrival_beside(
    at: [f64; 3],
    c: &mut dyn ArrivalCollider,
    seat: f64,
    minimum_y: f64,
) -> Option<PartyLanding> {
    if !at.iter().all(|v| v.is_finite()) {
        return None;
    }
    let n = BESIDE_OFFSETS.len();
    let start = ring_start(seat, n);
    for scale in [1.0, 0.5, 2.0] {
        for i in 0..n {
            let [ox, oz] = BESIDE_OFFSETS[(start + i) % n];
            let (dx, dz) = (ox * scale, oz * scale);
            let distance = hypot2(dx, dz);
            let blocked =
                c.raycast([at[0], at[1] + 1.0, at[2]], [dx / distance, 0.0, dz / distance], distance + BESIDE_REACH);
            if blocked.is_finite() && blocked < distance + BESIDE_REACH {
                continue;
            }
            if let Some(fit) = supported_party_position(c, [at[0] + dx, at[1], at[2] + dz], minimum_y) {
                return Some(PartyLanding { yaw: Some(atan2(-dx, -dz)), ..fit });
            }
        }
    }
    supported_party_position(c, at, minimum_y)
}

/// `besideLeaderLanding(feet, seat, state, collider, seaY)`: the leader's feet (natives) in this scene's frame - the
/// host's `localFromWorld(x, z)` as `local` and its vertical compensation - then a spot beside them, never below the
/// sea.
pub fn beside_leader_landing(
    feet: [f64; 3],
    seat: f64,
    local: (f64, f64),
    compensation_y: f64,
    c: &mut dyn ArrivalCollider,
    sea_y: f64,
) -> Option<PartyLanding> {
    party_arrival_beside([local.0, feet[1] + compensation_y, local.1], c, seat, sea_y - 0.1)
}

/// One attempt's outcome in the bounded wait (`waitForPartyArrival`).
#[derive(Clone, Debug, PartialEq)]
pub enum ArrivalStep<L> {
    Landed(L),
    /// Ask again after `PARTY_ARRIVAL_POLL_MS`; `first` the first miss, where the wait is said.
    Wait {
        first: bool,
    },
    /// No supported party arrival (the JS's PartyArrivalUnavailable).
    Unavailable,
}

/// The bounded retries: `attempts + 1` asks at most, the last when the clock passes the wait.
#[derive(Clone, Debug)]
pub struct ArrivalWait {
    start: f64,
    i: u32,
    attempts: u32,
    done: bool,
}

impl ArrivalWait {
    /// The wait begins at `now`.
    pub fn new(now: f64) -> ArrivalWait {
        ArrivalWait {
            start: now,
            i: 0,
            attempts: (PARTY_ARRIVAL_WAIT_MS / PARTY_ARRIVAL_POLL_MS).ceil() as u32,
            done: false,
        }
    }

    /// One attempt: `probe(last)` returns a landing, or none to be asked again.
    pub fn step<L>(&mut self, now: f64, probe: impl FnOnce(bool) -> Option<L>) -> ArrivalStep<L> {
        if self.done || self.i > self.attempts {
            self.done = true;
            return ArrivalStep::Unavailable;
        }
        let last = self.i == self.attempts || now - self.start >= PARTY_ARRIVAL_WAIT_MS;
        if let Some(l) = probe(last) {
            self.done = true;
            return ArrivalStep::Landed(l);
        }
        if last {
            self.done = true;
            return ArrivalStep::Unavailable;
        }
        let first = self.i == 0;
        self.i += 1;
        ArrivalStep::Wait { first }
    }
}

/// The arrival's seams (`PartyArrivalSeams`) and the pick's `besideAt`.
pub trait ArrivalSeams {
    /// A spot beside the leader's feet, or none.
    fn beside_landing(&mut self, feet: [f64; 3], seat: f64) -> Option<PartyLanding>;
    /// The place's own landing `at`, if it holds a body on dry ground.
    fn supported_landing(&mut self, at: [f64; 3]) -> Option<PartyLanding>;
    /// Bring peer hulls and their colliders up to this moment.
    fn sync(&mut self);
    /// The leader's feet as their pose says them now (the pick's `besideAt`).
    fn beside_at(&mut self) -> Option<[f64; 3]>;
}

/// A landing chosen, and the beside landing when it was one.
#[derive(Clone, Debug, PartialEq)]
pub struct Landed {
    pub landing: PartyLanding,
    pub beside: Option<PartyLanding>,
}

/// `createPartyArrival(seams).land(pick, fallback)` as a polled wait: call `step` until it lands or gives up, waiting
/// PARTY_ARRIVAL_POLL_MS between; the wait's line is said on the first miss.
#[derive(Clone, Debug)]
pub struct PartyArrival {
    wait: ArrivalWait,
    seat: f64,
    fallback: [f64; 3],
}

impl PartyArrival {
    pub fn new(now: f64, seat: f64, fallback: [f64; 3]) -> PartyArrival {
        PartyArrival { wait: ArrivalWait::new(now), seat, fallback }
    }

    /// One attempt. `waiting` hears ARRIVAL_WAITING once.
    pub fn step(
        &mut self,
        now: f64,
        seams: &mut dyn ArrivalSeams,
        waiting: &mut dyn FnMut(&str),
    ) -> ArrivalStep<Landed> {
        let (seat, fallback) = (self.seat, self.fallback);
        let out = self.wait.step(now, |last| {
            seams.sync();
            let target = seams.beside_at();
            let beside = target.and_then(|t| seams.beside_landing(t, seat));
            if let Some(b) = beside {
                return Some(Landed { landing: b.clone(), beside: Some(b) });
            }
            if target.is_some() && !last {
                return None;
            }
            seams.supported_landing(fallback).map(|landing| Landed { landing, beside: None })
        });
        if let ArrivalStep::Wait { first: true } = out {
            waiting(ARRIVAL_WAITING);
        }
        out
    }
}

/// `arrivalLine(pick, partyArrival, beside, ordinaryLine)`: the pick's beside line, its "no room" line for a party
/// arrival that took the place's landing, else the ordinary line.
pub fn arrival_line<'a>(
    beside_text: Option<&'a str>,
    beside_missed_text: Option<&'a str>,
    party_arrival: bool,
    beside: bool,
    ordinary: &'a str,
) -> &'a str {
    if let Some(t) = beside_text.filter(|t| beside && !t.is_empty()) {
        return t;
    }
    if let Some(t) = beside_missed_text.filter(|t| party_arrival && !t.is_empty()) {
        return t;
    }
    ordinary
}
