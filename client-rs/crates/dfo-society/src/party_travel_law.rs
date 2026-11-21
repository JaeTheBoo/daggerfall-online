//! The party travel law (`src/systems/party/partyTravelLaw.js`): a member's journey to the leader, and the leader's
//! round that the gathered members vote on (`tv` on the leader's pose, `tr`/`td` on theirs), read against the shared
//! clock. The relay only carries the poses; this is what each client reads off them.

use crate::party_js::{atan2, hypot2};
use crate::party_rest_law::{
    member_present, stamp_of, Member, Party, PartyPose, PARTY_READY_TIMEOUT_MS, STAMP_SLACK_MS,
};
use dfo_sheet::js;

/// The trip toggles as the wire's `o` bits.
pub const TRIP_CAUTIOUS: i32 = 1;
pub const TRIP_INN: i32 = 2;
pub const TRIP_SHIP: i32 = 4;

/// The travel popup's toggles a trip is priced by, and whether the trip is a walk (Travel Options').
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TripOptions {
    pub speed_cautious: bool,
    pub sleep_mode_inn: bool,
    pub travel_ship: bool,
    pub player_controlled: bool,
}

/// `tripBits(opts)`.
pub fn trip_bits(o: &TripOptions) -> i32 {
    (if o.speed_cautious { TRIP_CAUTIOUS } else { 0 })
        | (if o.sleep_mode_inn { TRIP_INN } else { 0 })
        | (if o.travel_ship { TRIP_SHIP } else { 0 })
}

/// `tripOptionsOf(bits)`: anything but an integer reads as none set.
pub fn trip_options_of(bits: Option<f64>) -> TripOptions {
    let b = bits.filter(|&b| crate::party_js::is_integer(b)).map(js::to_int32).unwrap_or(0);
    TripOptions {
        speed_cautious: b & TRIP_CAUTIOUS != 0,
        sleep_mode_inn: b & TRIP_INN != 0,
        travel_ship: b & TRIP_SHIP != 0,
        player_controlled: false,
    }
}

/// How long a round that has set out stands on the leader's pose (ms).
pub const TRIP_FOLLOW_MS: f64 = 30_000.0;

/// The leader's round as it stands: `go` none while open.
#[derive(Clone, Debug, PartialEq)]
pub struct TripRound {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub o: Option<f64>,
    pub at: f64,
    pub go: Option<f64>,
}

/// `tripRoundOf(p, now, timeout)`.
pub fn trip_round_of(p: Option<&PartyPose>, now: f64, timeout: f64) -> Option<TripRound> {
    let tv = p?.tv.as_ref()?;
    let at = stamp_of(tv.at, now, STAMP_SLACK_MS);
    if at <= 0.0 {
        return None;
    }
    let go = if tv.go.is_none() { 0.0 } else { stamp_of(tv.go, now, STAMP_SLACK_MS) };
    if go > 0.0 && go >= at {
        return (now - go <= TRIP_FOLLOW_MS).then_some(TripRound { x: tv.x, y: tv.y, o: tv.o, at, go: Some(go) });
    }
    (now - at <= timeout).then_some(TripRound { x: tv.x, y: tv.y, o: tv.o, at, go: None })
}

/// `tripRoundOf` at the vote's own timeout.
pub fn trip_round(p: Option<&PartyPose>, now: f64) -> Option<TripRound> {
    trip_round_of(p, now, PARTY_READY_TIMEOUT_MS)
}

/// A gathered member's answer to a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TripAnswer {
    Ready,
    Declined,
    Waiting,
}

/// `tripAnswerOf(p, at)`: a vote for any other round is no answer to this one.
pub fn trip_answer_of(p: Option<&PartyPose>, at: f64) -> TripAnswer {
    let Some(p) = p else { return TripAnswer::Waiting };
    if !(at > 0.0) {
        return TripAnswer::Waiting;
    }
    if p.tr == Some(at) {
        TripAnswer::Ready
    } else if p.td == Some(at) {
        TripAnswer::Declined
    } else {
        TripAnswer::Waiting
    }
}

/// A round's tally by name, in seat order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TripTally {
    pub ready: Vec<String>,
    pub declined: Vec<String>,
    pub waiting: Vec<String>,
}

/// `tripTally(gathered, at)`: an offline seat is nobody here.
pub fn trip_tally(gathered: &[Member], at: f64) -> TripTally {
    let mut out = TripTally::default();
    for m in gathered {
        if !member_present(Some(m)) {
            continue;
        }
        let name = m.name_or("A party member").to_string();
        match trip_answer_of(m.p.as_ref(), at) {
            TripAnswer::Ready => out.ready.push(name),
            TripAnswer::Declined => out.declined.push(name),
            TripAnswer::Waiting => out.waiting.push(name),
        }
    }
    out
}

/// `tripSetsOut(tally)`: nobody gathered is still waiting.
pub fn trip_sets_out(tally: &TripTally) -> bool {
    tally.waiting.is_empty()
}

/// `tripCountText(tally)`.
pub fn trip_count_text(t: &TripTally) -> String {
    format!("{}/{} ready", t.ready.len() + 1, t.ready.len() + t.waiting.len() + 1)
}

/// `PARTY_TRAVEL_TEXT`.
pub mod text {
    pub const NO_PARTY: &str = "You are not in a party.";
    pub const LEADING: &str = "You lead the party. The others travel to you.";
    pub const OFFLINE: &str = "Your party leader is not online.";
    pub const UNSEEN: &str = "Your party leader has not been seen yet.";
    pub const INSIDE: &str = "Step outside to travel to your party leader.";
    pub const HERE: &str = "You are already where your party leader is.";
    pub const CALLED: &str = "The leader called off the journey.";
    pub const OFF: &str = "The journey is off.";
    pub const LATE: &str = "The party was not ready in time. The journey is off.";
    pub const MOVED: &str = "Travel vote canceled. You moved too far from where it started.";
    pub const STAY: &str = "You stay behind.";
    pub const LOST: &str = "You were too far from the leader to travel with the party.";
    pub const BUSY: &str = "Close the open window first.";
}

/// Where a member's journey to the leader goes.
#[derive(Clone, Debug, PartialEq)]
pub struct LeaderTrip {
    pub x: Option<f64>,
    pub y: Option<f64>,
    /// "dungeon", "building", or none for the open air.
    pub inside: Option<&'static str>,
    pub loc: String,
    pub name: String,
    pub acct: String,
}

/// `leaderTripOf({party, me, leader, outdoors, here})`: the trip, or the refusal in words.
pub fn leader_trip_of(
    party: Option<&Party>,
    me: Option<&str>,
    leader: Option<&Member>,
    outdoors: bool,
    here: Option<(f64, f64)>,
) -> Result<LeaderTrip, &'static str> {
    let Some(party) = party else { return Err(text::NO_PARTY) };
    if me == Some(party.leader.as_str()) {
        return Err(text::LEADING);
    }
    let Some(leader) = leader.filter(|l| l.online != Some(false)) else { return Err(text::OFFLINE) };
    let Some(p) = leader.p.as_ref().filter(|_| member_present(Some(leader))) else { return Err(text::UNSEEN) };
    if !outdoors {
        return Err(text::INSIDE);
    }
    if let Some((hx, hy)) = here {
        if p.px == Some(hx) && p.py == Some(hy) {
            return Err(text::HERE);
        }
    }
    Ok(LeaderTrip {
        x: p.px,
        y: p.py,
        inside: match p.inside {
            Some(1.0) => Some("dungeon"),
            Some(2.0) => Some("building"),
            _ => None,
        },
        loc: p.loc.clone().unwrap_or_default(),
        name: leader.name_or("your leader").to_string(),
        acct: leader.acct.clone(),
    })
}

/// `worldCoordToMapPixel(x, z)` (src/formats/mapsFile.js): floored, Tamriel-wide.
pub fn world_coord_to_map_pixel(x: f64, z: f64) -> (f64, f64) {
    ((x / 32768.0).floor(), 499.0 - (z / 32768.0).floor())
}

/// `besideTargetOf(p, x, y)`: the leader's feet in natives when their pose stands in the open air of pixel (x, y)
/// and the feet fall in it.
pub fn beside_target_of(p: Option<&PartyPose>, x: f64, y: f64) -> Option<[f64; 3]> {
    let p = p?;
    if p.inside != Some(0.0) || p.px != Some(x) || p.py != Some(y) {
        return None;
    }
    let (wx, wy, wz) = (p.wx?, p.wy?, p.wz?);
    if !wx.is_finite() || !wy.is_finite() || !wz.is_finite() {
        return None;
    }
    let at = world_coord_to_map_pixel(wx, wz);
    (at == (x, y)).then_some([wx, wy, wz])
}

/// How far beside the leader a follower stands, the room the way to it needs, and how far its floor may sit from the
/// leader's (scene metres).
pub const BESIDE_STEP: f64 = 1.5;
pub const BESIDE_REACH: f64 = 0.5;
pub const BESIDE_LEVEL: f64 = 1.0;
const BESIDE_DIAG: f64 = BESIDE_STEP / std::f64::consts::SQRT_2;
/// The spots tried, in order: east and west, ahead and behind, then the four between.
pub const BESIDE_OFFSETS: [[f64; 2]; 8] = [
    [BESIDE_STEP, 0.0],
    [-BESIDE_STEP, 0.0],
    [0.0, BESIDE_STEP],
    [0.0, -BESIDE_STEP],
    [BESIDE_DIAG, BESIDE_DIAG],
    [-BESIDE_DIAG, -BESIDE_DIAG],
    [-BESIDE_DIAG, BESIDE_DIAG],
    [BESIDE_DIAG, -BESIDE_DIAG],
];

/// The host's collider for a landing beside the leader.
pub trait BesideProbe {
    /// Whether nothing stands in the way from `from` along `dir` for `dist`.
    fn clear(&mut self, from: [f64; 3], dir: [f64; 3], dist: f64) -> bool;
    /// The floor under a spot, or none.
    fn floor(&mut self, pos: [f64; 3]) -> Option<[f64; 3]>;
}

/// A landing: where, and the yaw facing the leader (none on the leader's own spot).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub pos: [f64; 3],
    pub yaw: Option<f64>,
}

/// The ring index a seat starts at: `Number.isInteger(first) && first > 0 ? first % n : 0`.
pub fn ring_start(first: f64, n: usize) -> usize {
    if crate::party_js::is_integer(first) && first > 0.0 {
        // first % n is an integer in [0, n)
        (first % n as f64) as usize
    } else {
        0
    }
}

/// `besideLandingOf(at, probe, first, offsets)`: the first offset whose way is clear and whose floor is the leader's
/// level, facing the leader; else the leader's own spot on its floor; none when even that is another level.
pub fn beside_landing_of(
    at: [f64; 3],
    probe: &mut dyn BesideProbe,
    first: f64,
    offsets: &[[f64; 2]],
) -> Option<Landing> {
    let n = offsets.len();
    let start = if n == 0 { 0 } else { ring_start(first, n) };
    for i in 0..n {
        let [dx, dz] = offsets[(start + i) % n];
        let d = hypot2(dx, dz);
        if !(d > 0.0) || !probe.clear(at, [dx / d, 0.0, dz / d], d + BESIDE_REACH) {
            continue;
        }
        let Some(f) = probe.floor([at[0] + dx, at[1], at[2] + dz]) else { continue };
        if !((f[1] - at[1]).abs() <= BESIDE_LEVEL) {
            continue;
        }
        return Some(Landing { pos: f, yaw: Some(atan2(-dx, -dz)) });
    }
    let own = probe.floor(at)?;
    ((own[1] - at[1]).abs() <= BESIDE_LEVEL).then_some(Landing { pos: own, yaw: None })
}

/// `leaderJourneyed(was, now)`: the leader's pixel moved more than one in a step. Each is `(px, py)`.
pub fn leader_journeyed(was: Option<(f64, f64)>, now: Option<(f64, f64)>) -> bool {
    match (was, now) {
        (Some(w), Some(n)) => js::max((n.0 - w.0).abs(), (n.1 - w.1).abs()) > 1.0,
        _ => false,
    }
}

/// What a fare costs, as the travel popup priced it.
pub trait FareCost {
    fn total_cost(&self) -> Option<f64>;
    fn pieces_cost(&self) -> Option<f64>;
}

/// A fare's two numbers, for a caller with nothing richer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    pub total_cost: Option<f64>,
    pub pieces_cost: Option<f64>,
}

impl FareCost for Cost {
    fn total_cost(&self) -> Option<f64> {
        self.total_cost
    }
    fn pieces_cost(&self) -> Option<f64> {
        self.pieces_cost
    }
}

fn gold(v: Option<f64>) -> String {
    js::number_to_string(js::max(0.0, js::round(v.unwrap_or(0.0))))
}

/// `fareText(computed, afford, coinsShort)`.
pub fn fare_text(computed: Option<&dyn FareCost>, afford: bool, coins_short: bool) -> String {
    let total = js::max(0.0, js::round(computed.and_then(|c| c.total_cost()).unwrap_or(0.0)));
    if !afford && coins_short {
        return format!(
            "You cannot afford the journey ({} gold in coin for the inns).",
            gold(computed.and_then(|c| c.pieces_cost()))
        );
    }
    if !afford {
        return format!("You cannot afford the journey ({} gold).", js::number_to_string(total));
    }
    if total > 0.0 {
        format!("The journey costs {} gold.", js::number_to_string(total))
    } else {
        "The journey costs nothing.".to_string()
    }
}

/// `leaderOfferRows(trip, dest, fare, unwell)`.
pub fn leader_offer_rows(trip: &LeaderTrip, dest: Option<&str>, fare: &str, unwell: bool) -> Vec<String> {
    let dest = dest.filter(|d| !d.is_empty()).map(|d| format!(" at {d}")).unwrap_or_default();
    let mut rows = vec![format!("Travel to {}{}?", trip.name, dest)];
    match trip.inside {
        Some("dungeon") => rows.push(format!(
            "{} is inside {}. You will arrive at its door.",
            trip.name,
            if trip.loc.is_empty() { "a dungeon" } else { &trip.loc }
        )),
        Some("building") => rows.push(format!("{} is indoors. You will arrive outside.", trip.name)),
        _ => {}
    }
    rows.push(fare.to_string());
    if unwell {
        rows.push("You are diseased or poisoned.".to_string());
    }
    rows
}

/// `tripAskRows(leaderName, dest, fare, unwell)`.
pub fn trip_ask_rows(leader_name: Option<&str>, dest: Option<&str>, fare: &str, unwell: bool) -> Vec<String> {
    let leader = leader_name.filter(|n| !n.is_empty()).unwrap_or("The leader");
    let dest = dest.filter(|d| !d.is_empty()).unwrap_or("a new place");
    let mut rows = vec![format!("{leader} wants the party to travel to {dest}."), fare.to_string()];
    if unwell {
        rows.push("You are diseased or poisoned.".to_string());
    }
    rows.push("Travel with the party?".to_string());
    rows
}
