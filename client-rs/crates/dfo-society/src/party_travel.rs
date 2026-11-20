//! The party's journey as a session (`src/systems/party/partyTravel.js`): what the leader's round and a member's
//! answer keep between frames, over the travel law and the host's seams. One session per client holds both roles.
//!
//! CLIENT-DECIDES: the leader's client sets the party out once its own tally reads everyone ready
//! (partyTravel.js:333 `tripSetsOut`) and checks the fare itself (partyTravel.js:334 `canAfford`) before stamping
//! `go` (partyTravel.js:339). The relay should own the tally, the set-out and the fare.
//!
//! The host (the world scene) owns the picture, the fare, the prompt and the journey; it reaches the session through
//! [`TravelHost`]. A prompt answer and a journey's end come back to the session by `answer_prompt` and `travel_done`,
//! where the JS ran a callback and a promise.

use crate::party_js::hypot2;
use crate::party_rest_law::{member_present, Member, Party, TripVote, PARTY_READY_TIMEOUT_MS};
use crate::party_travel_law::{
    beside_target_of, fare_text, leader_journeyed, leader_offer_rows, leader_trip_of, text, trip_ask_rows, trip_bits,
    trip_count_text, trip_options_of, trip_round, trip_sets_out, trip_tally, FareCost, LeaderTrip, TripOptions,
    TripRound, TRIP_FOLLOW_MS,
};
use std::collections::{HashMap, HashSet};

/// The session's cadence (ms).
pub const PARTY_TRIP_TICK_MS: f64 = 250.0;
/// How long the leader waits for the pose that says "we set out" before setting out anyway (ms).
pub const PARTY_TRIP_GO_MS: f64 = 3000.0;
/// After a No at the travel map's own offer, the map opens without asking for this long (ms).
pub const LEADER_MAP_QUIET_MS: f64 = 60_000.0;
/// How long the leader's pixel must hold still before the unasked offer is made (ms).
pub const LEADER_SETTLE_MS: f64 = 5000.0;

/// A map pixel. A coordinate the pose did not carry is NaN, which equals nothing (the JS's `undefined`).
pub type Pixel = (f64, f64);

fn pix(x: Option<f64>, y: Option<f64>) -> Pixel {
    (x.unwrap_or(f64::NAN), y.unwrap_or(f64::NAN))
}

/// The social picture as the session reads it (net/social.js SocialState): my party, my account, the shared clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocialView {
    pub party: Option<Party>,
    pub acct: Option<String>,
    pub now: f64,
}

impl SocialView {
    /// Am I the leader.
    pub fn leads(&self) -> bool {
        self.party.as_ref().is_some_and(|p| Some(&p.leader) == self.acct.as_ref())
    }

    /// The leader's seat, as a member sees it: none while I lead or sit in no party.
    pub fn leader_row(&self) -> Option<&Member> {
        let party = self.party.as_ref()?;
        if Some(&party.leader) == self.acct.as_ref() {
            return None;
        }
        party.members.iter().find(|m| m.acct == party.leader)
    }
}

/// `followerSeatOf(party, me)`: my place among the members who are not the leader, in seat order.
pub fn follower_seat_of(party: Option<&Party>, me: Option<&str>) -> usize {
    let Some(party) = party else { return 0 };
    let mut seat = 0;
    for m in &party.members {
        if m.acct == party.leader {
            continue;
        }
        if Some(m.acct.as_str()) == me {
            return seat;
        }
        seat += 1;
    }
    0
}

/// A priced fare (the travel popup's, headless).
#[derive(Clone, Debug, PartialEq)]
pub struct Fare<C> {
    pub opts: TripOptions,
    pub computed: C,
    pub afford: bool,
    pub unwell: bool,
}

/// What a journey to the leader asks of its arrival: land beside them when their pose stands in the pixel's open
/// air.
#[derive(Clone, Debug, PartialEq)]
pub struct BesideAsk {
    pub lead_acct: String,
    pub to: Pixel,
    pub text: String,
    pub missed_text: String,
    pub seat: usize,
}

impl BesideAsk {
    /// `besideAt()`: the leader's feet as the picture says them at the arrival.
    pub fn beside_at(&self, party: Option<&Party>) -> Option<[f64; 3]> {
        let row = party?.members.iter().find(|m| m.acct == self.lead_acct)?;
        if !member_present(Some(row)) {
            return None;
        }
        beside_target_of(row.p.as_ref(), self.to.0, self.to.1)
    }
}

/// A fast travel's pick: the pixel, the place's name, and for a journey to the leader the beside ask.
#[derive(Clone, Debug, PartialEq)]
pub struct TravelPick {
    pub pixel: Pixel,
    pub name: String,
    pub beside: Option<BesideAsk>,
}

/// The host's seams (scenes/world.js). Queries are asked in the JS's order; the side effects are `say`, `mid`,
/// `prompt`, `close_prompt`, `travel`, `open_map` and `pose_dirty`.
pub trait TravelHost {
    /// The travel popup's priced fare, whatever the host keeps of it.
    type Computed: Clone + FareCost;
    fn social(&mut self) -> Option<SocialView>;
    /// The other members gathered with me (present and near).
    fn gathered(&mut self) -> Vec<Member>;
    /// Whether I stand gathered with the leader's seat.
    fn near_leader(&mut self, row: Option<&Member>) -> bool;
    fn here(&mut self) -> Pixel;
    fn outdoors(&mut self) -> bool;
    fn alive(&mut self) -> bool;
    /// A window holds this host's slot.
    fn busy(&mut self) -> bool;
    /// A journey, a load, a teleport or a Travel Options walk is moving me.
    fn moving(&mut self) -> bool;
    /// A journey, a load or a teleport alone.
    fn journeying(&mut self) -> bool;
    /// The map door's refusal in words (never empty), or none.
    fn refusal(&mut self) -> Option<String>;
    fn fare(&mut self, to: Pixel, opts: &TripOptions) -> Fare<Self::Computed>;
    fn can_afford(&mut self, computed: &Self::Computed) -> bool;
    fn my_toggles(&mut self) -> TripOptions;
    /// Where I stand, (x, z) in metres in a frame no origin shift moves.
    fn feet(&mut self) -> (f64, f64);
    /// The gather radius (m).
    fn radius(&mut self) -> f64;
    fn place_name(&mut self, to: Pixel, fallback: Option<&str>) -> String;
    /// A Yes/No box shown; answers its handle (never 0).
    fn prompt(&mut self, rows: Vec<String>) -> u64;
    /// Taken down unanswered.
    fn close_prompt(&mut self, handle: u64);
    fn say(&mut self, text: &str);
    /// The HUD's centred label, for `seconds` (the host's default without).
    fn mid(&mut self, text: &str, seconds: Option<f64>);
    /// The Social panel stands open on its Party tab.
    fn tab_open(&mut self) -> bool;
    /// The map's fast travel; the host answers `travel_done(ticket, went)` when it ends.
    fn travel(&mut self, ticket: u64, pick: &TravelPick, opts: &TripOptions, computed: &Self::Computed);
    fn open_map(&mut self);
    /// A monotonic clock (ms).
    fn clock(&mut self) -> f64;
    /// The hub carries the round's fields.
    fn relay_ok(&mut self) -> bool;
    fn pose_dirty(&mut self);
}

/// The leader's round.
#[derive(Clone, Debug)]
pub struct Trip<C> {
    id: u64,
    pub at: f64,
    pub x: f64,
    pub y: f64,
    pub o: i32,
    pub name: String,
    pub pick: TravelPick,
    pub opts: TripOptions,
    pub computed: C,
    pub origin: (f64, f64),
    pub go: Option<f64>,
    pub go_sent: bool,
    pub started: bool,
    pub arrived: bool,
    heard: HashSet<String>,
    pub count: String,
}

/// The journey a member follows once the leader set out.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    pub at: f64,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub o: Option<f64>,
    pub acct: String,
    pub name: Option<String>,
    pub since: f64,
    pub from: (Option<f64>, Option<f64>),
}

/// What the standing box asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PromptFor {
    Leader,
    Round(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PromptArm {
    Leader { from_map: bool },
    Round { at: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum TravelArm {
    Journey { bound: u64 },
    Leader { trip: u64 },
}

/// A door's answer (`respondTo`): the line, and whether the act said it already.
#[derive(Clone, Debug, PartialEq)]
pub struct Respond {
    pub line: String,
    pub said: bool,
}

/// The leader's round as the Party tab shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct LeaderRound {
    pub dest: String,
    pub count: String,
    pub set: bool,
}

/// The leader's open round as a member's tab shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct MemberRound {
    pub dest: String,
    pub ready: bool,
    pub staying: bool,
    pub gathered: bool,
}

/// What the Party tab's journey shows (`status()`).
#[derive(Clone, Debug, PartialEq)]
pub enum TravelStatus {
    LeaderRound(LeaderRound),
    LeaderIdle { outdoors: bool, hub: bool, gathered: bool, held: bool },
    Member { leader: String, round: Option<MemberRound>, following: bool, away: bool, outdoors: bool },
}

/// My party pose's share (`poseFields()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TravelPose {
    pub tv: Option<TripVote>,
    pub tr: Option<f64>,
    pub td: Option<f64>,
}

/// `createPartyTravel(host)`'s state.
#[derive(Debug)]
pub struct PartyTravel<C> {
    trip: Option<Trip<C>>,
    vote: Option<f64>,
    decline: Option<f64>,
    asked: Option<f64>,
    told: Option<f64>,
    near: Option<f64>,
    near_from: Option<(f64, f64)>,
    follow: Option<Follow>,
    follow_refused: Option<String>,
    stay: Option<(Option<f64>, Option<f64>)>,
    bound: Option<(Pixel, u64)>,
    prompt: Option<u64>,
    prompt_for: Option<PromptFor>,
    arms: HashMap<u64, PromptArm>,
    journeys: HashMap<u64, TravelArm>,
    leader_seen: Option<(String, Option<f64>, Option<f64>)>,
    offer_due: bool,
    settled_at: f64,
    map_quiet_until: f64,
    map_pending: bool,
    company: bool,
    tick_at: f64,
    next_id: u64,
}

impl<C> Default for PartyTravel<C> {
    fn default() -> Self {
        PartyTravel {
            trip: None,
            vote: None,
            decline: None,
            asked: None,
            told: None,
            near: None,
            near_from: None,
            follow: None,
            follow_refused: None,
            stay: None,
            bound: None,
            prompt: None,
            prompt_for: None,
            arms: HashMap::new(),
            journeys: HashMap::new(),
            leader_seen: None,
            offer_due: false,
            settled_at: f64::NEG_INFINITY,
            map_quiet_until: f64::NEG_INFINITY,
            map_pending: false,
            company: false,
            tick_at: f64::NEG_INFINITY,
            next_id: 0,
        }
    }
}

fn round_of(lead: Option<&Member>, now: f64) -> Option<TripRound> {
    let lead = lead.filter(|l| member_present(Some(l)))?;
    trip_round(lead.p.as_ref(), now)
}

fn or_name<'a>(name: Option<&'a str>, fallback: &'a str) -> &'a str {
    name.filter(|n| !n.is_empty()).unwrap_or(fallback)
}

impl<C: Clone + FareCost> PartyTravel<C> {
    pub fn new() -> Self {
        Self::default()
    }

    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn social<H: TravelHost<Computed = C>>(host: &mut H) -> SocialView {
        host.social().unwrap_or_default()
    }

    fn wait_label<H: TravelHost<Computed = C>>(host: &mut H, count: &str, at: f64, now: f64) {
        let secs = dfo_sheet::js::max(1.0, (PARTY_READY_TIMEOUT_MS - (now - at)) / 1000.0);
        host.mid(&format!("Waiting for the party to ready up ({count})."), Some(secs));
    }

    fn leader_trip<H: TravelHost<Computed = C>>(host: &mut H, s: &SocialView) -> Result<LeaderTrip, &'static str> {
        let outdoors = host.outdoors();
        let here = host.here();
        leader_trip_of(s.party.as_ref(), s.acct.as_deref(), s.leader_row(), outdoors, Some(here))
    }

    fn show_prompt<H: TravelHost<Computed = C>>(
        &mut self,
        host: &mut H,
        rows: Vec<String>,
        about: PromptFor,
        arm: PromptArm,
    ) {
        self.close_prompt(host);
        let handle = host.prompt(rows);
        self.arms.insert(handle, arm);
        self.prompt = Some(handle);
        self.prompt_for = Some(about);
    }

    fn close_prompt<H: TravelHost<Computed = C>>(&mut self, host: &mut H) {
        let h = self.prompt.take();
        self.prompt_for = None;
        if let Some(h) = h.filter(|&h| h != 0) {
            self.arms.remove(&h);
            host.close_prompt(h);
        }
    }

    /// A box the host showed was answered (its Yes or its No).
    pub fn answer_prompt<H: TravelHost<Computed = C>>(&mut self, host: &mut H, handle: u64, yes: bool) {
        let Some(arm) = self.arms.remove(&handle) else { return };
        if self.prompt == Some(handle) {
            self.prompt = None;
            self.prompt_for = None;
        }
        match arm {
            PromptArm::Leader { from_map } => {
                if yes {
                    let s = Self::social(host);
                    match Self::leader_trip(host, &s) {
                        Err(r) => host.say(r),
                        Ok(now) => {
                            let to = pix(now.x, now.y);
                            let opts = host.my_toggles();
                            self.journey(host, &s, to, &opts, &now.acct, Some(&now.name), &now.loc);
                        }
                    }
                } else if from_map {
                    self.map_quiet_until = host.clock() + LEADER_MAP_QUIET_MS;
                    self.map_pending = true;
                }
            }
            PromptArm::Round { at } => {
                let s = Self::social(host);
                self.answer(host, &s, at, yes);
            }
        }
    }

    /// A journey the session started has ended: `went` whether it arrived.
    pub fn travel_done<H: TravelHost<Computed = C>>(&mut self, host: &mut H, ticket: u64, went: bool) {
        match self.journeys.remove(&ticket) {
            Some(TravelArm::Journey { bound }) => {
                if !went && self.bound.is_some_and(|(_, b)| b == bound) {
                    self.bound = None;
                }
            }
            Some(TravelArm::Leader { trip }) => {
                let mine = self.trip.as_ref().is_some_and(|t| t.id == trip);
                if went {
                    if let Some(t) = self.trip.as_mut().filter(|_| mine) {
                        t.arrived = true;
                    }
                    return;
                }
                if mine {
                    self.trip = None;
                }
                host.say(text::OFF);
            }
            None => {}
        }
    }

    /// A member's journey to the leader (`journey`): the door's refusals and the gold gate first, in words; true when
    /// it set out.
    #[allow(clippy::too_many_arguments)]
    fn journey<H: TravelHost<Computed = C>>(
        &mut self,
        host: &mut H,
        s: &SocialView,
        to: Pixel,
        opts: &TripOptions,
        lead_acct: &str,
        lead_name: Option<&str>,
        fallback: &str,
    ) -> bool {
        if let Some(r) = host.refusal() {
            host.say(&r);
            return false;
        }
        let fare = host.fare(to, opts);
        if !fare.afford {
            host.say(&fare_text(Some(&fare.computed), false, false));
            return false;
        }
        let name = host.place_name(to, Some(fallback));
        let leader = or_name(lead_name, "your leader");
        let pick = TravelPick {
            pixel: to,
            name: name.clone(),
            beside: Some(BesideAsk {
                lead_acct: lead_acct.to_string(),
                to,
                text: format!("You join {leader} at {name}."),
                missed_text: format!("There was no room beside {leader}. You arrive at {name}."),
                seat: follower_seat_of(s.party.as_ref(), s.acct.as_deref()),
            }),
        };
        let bound = self.id();
        self.bound = Some((to, bound));
        let ticket = self.id();
        self.journeys.insert(ticket, TravelArm::Journey { bound });
        host.travel(ticket, &pick, &fare.opts, &fare.computed);
        true
    }

    /// The offer to travel to the leader: none when asked, else the refusal in words.
    fn offer_leader<H: TravelHost<Computed = C>>(
        &mut self,
        host: &mut H,
        s: &SocialView,
        from_map: bool,
    ) -> Option<String> {
        let trip0 = match Self::leader_trip(host, s) {
            Ok(t) => t,
            Err(r) => return Some(r.to_string()),
        };
        if host.busy() {
            return Some(text::BUSY.to_string());
        }
        if let Some(r) = host.refusal() {
            return Some(r);
        }
        let toggles = host.my_toggles();
        let to = pix(trip0.x, trip0.y);
        let fare = host.fare(to, &toggles);
        if !fare.afford {
            return Some(fare_text(Some(&fare.computed), false, false));
        }
        self.offer_due = false;
        self.leader_seen = Some((trip0.acct.clone(), trip0.x, trip0.y));
        let dest = host.place_name(to, Some(&trip0.loc));
        let rows = leader_offer_rows(&trip0, Some(&dest), &fare_text(Some(&fare.computed), true, false), fare.unwell);
        self.show_prompt(host, rows, PromptFor::Leader, PromptArm::Leader { from_map });
        None
    }

    /// The leader's Begin with the party gathered: a proposal, not a departure. True when a round opened.
    pub fn propose<H: TravelHost<Computed = C>>(
        &mut self,
        host: &mut H,
        pick: Option<&TravelPick>,
        opts: &TripOptions,
        computed: &C,
    ) -> bool {
        let Some(s) = host.social() else { return false };
        if s.party.is_none() || !s.leads() || !host.relay_ok() {
            return false;
        }
        let Some(pick) = pick else { return false };
        if opts.player_controlled {
            return false;
        }
        if self.trip.as_ref().is_some_and(|t| t.go.is_some()) {
            return false;
        }
        let here = host.here();
        if pick.pixel == here {
            return false;
        }
        let gathered = host.gathered();
        if gathered.is_empty() {
            return false;
        }
        let at = dfo_sheet::js::round(s.now);
        let name = if pick.name.is_empty() { host.place_name(pick.pixel, None) } else { pick.name.clone() };
        let origin = host.feet();
        let count = trip_count_text(&trip_tally(&gathered, at));
        let id = self.id();
        self.trip = Some(Trip {
            id,
            at,
            x: pick.pixel.0,
            y: pick.pixel.1,
            o: trip_bits(opts),
            name: name.clone(),
            pick: pick.clone(),
            opts: *opts,
            computed: computed.clone(),
            origin,
            go: None,
            go_sent: false,
            started: false,
            arrived: false,
            heard: HashSet::new(),
            count: count.clone(),
        });
        host.say(&format!("You ask the party to travel to {name}. ({count})"));
        Self::wait_label(host, &count, at, s.now);
        host.pose_dirty();
        true
    }

    fn cancel<H: TravelHost<Computed = C>>(&mut self, host: &mut H, line: &str) {
        let Some(t) = self.trip.take() else { return };
        host.say(line);
        if t.go.is_none() {
            host.mid(line, None);
        }
    }

    fn off_with(why: &str) -> String {
        if why == text::OFF {
            why.to_string()
        } else {
            format!("{why} {}", text::OFF)
        }
    }

    fn leader_tick<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView) {
        if self.trip.is_none() {
            return;
        }
        if !s.leads() {
            self.trip = None;
            return;
        }
        let now = s.now;
        let Some(t) = self.trip.as_ref() else { return };
        if t.go.is_none() {
            if !host.outdoors() || !host.alive() {
                self.cancel(host, text::OFF);
                return;
            }
            let f = host.feet();
            if hypot2(f.0 - t.origin.0, f.1 - t.origin.1) > host.radius() {
                self.cancel(host, text::MOVED);
                return;
            }
            if now - t.at > PARTY_READY_TIMEOUT_MS {
                self.cancel(host, text::LATE);
                return;
            }
            let tally = trip_tally(&host.gathered(), t.at);
            let count = trip_count_text(&tally);
            let Some(t) = self.trip.as_mut() else { return };
            if count != t.count {
                t.count = count.clone();
                Self::wait_label(host, &count, t.at, now);
            }
            for n in &tally.ready {
                if t.heard.insert(format!("r:{n}")) {
                    host.say(&format!("{n} is ready to travel. ({count})"));
                }
            }
            for n in &tally.declined {
                if t.heard.insert(format!("d:{n}")) {
                    host.say(&format!("{n} stays behind."));
                }
            }
            if !trip_sets_out(&tally) || host.busy() {
                return;
            }
            let refusal = match host.refusal() {
                Some(r) => Some(r),
                None if host.can_afford(&t.computed) => None,
                None => Some(fare_text(Some(&t.computed), false, false)),
            };
            if let Some(r) = refusal {
                self.cancel(host, &Self::off_with(&r));
                return;
            }
            t.go = Some(dfo_sheet::js::max(t.at, dfo_sheet::js::round(now)));
            host.pose_dirty();
            let line = if tally.ready.is_empty() {
                format!("No one else is coming. You set out for {} alone.", t.name)
            } else {
                format!("The party sets out for {}.", t.name)
            };
            host.say(&line);
            host.mid(&line, None);
            return;
        }
        let go = t.go.unwrap_or(0.0);
        if !t.started {
            if !t.go_sent && now - go < PARTY_TRIP_GO_MS {
                return;
            }
            let why = if !host.outdoors() || !host.alive() { Some(text::OFF.to_string()) } else { host.refusal() };
            if let Some(why) = why {
                self.trip = None;
                host.pose_dirty();
                host.say(&Self::off_with(&why));
                return;
            }
            let ticket = self.id();
            let Some(t) = self.trip.as_mut() else { return };
            t.started = true;
            self.journeys.insert(ticket, TravelArm::Leader { trip: t.id });
            host.travel(ticket, &t.pick, &t.opts, &t.computed);
            return;
        }
        if t.arrived && now - go > TRIP_FOLLOW_MS {
            self.trip = None;
        }
    }

    /// My answer to the leader's round `at`; the line it said.
    fn answer<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView, at: f64, yes: bool) -> String {
        let round = round_of(s.leader_row(), s.now);
        let Some(round) = round.filter(|r| r.at == at && r.go.is_none()) else {
            host.say(text::OFF);
            return text::OFF.to_string();
        };
        let dest = host.place_name(pix(round.x, round.y), None);
        let mut why = None;
        if yes {
            why = host.refusal();
            if why.is_none() {
                let fare = host.fare(pix(round.x, round.y), &trip_options_of(round.o));
                if !fare.afford {
                    why = Some(fare_text(Some(&fare.computed), false, false));
                }
            }
        }
        let line = if yes && why.is_none() {
            self.vote = Some(at);
            self.decline = None;
            self.stay = None;
            format!("You are ready to travel to {dest}.")
        } else {
            self.decline = Some(at);
            self.vote = None;
            self.stay = Some((round.x, round.y));
            match why {
                Some(w) => format!("{w} {}", text::STAY),
                None => text::STAY.to_string(),
            }
        };
        host.say(&line);
        host.pose_dirty();
        line
    }

    fn member_tick<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView) {
        let lead = s.leader_row();
        if self.follow.is_some() {
            self.follow_tick(host, s, lead);
            return;
        }
        let round = round_of(lead, s.now);
        if let Some(PromptFor::Round(at)) = self.prompt_for {
            if round.as_ref().map(|r| r.at) != Some(at) {
                self.close_prompt(host);
                host.say(text::CALLED);
            }
        }
        let (Some(round), Some(lead)) = (round, lead) else {
            if self.vote.is_some() {
                host.say(text::CALLED);
            }
            self.vote = None;
            self.decline = None;
            self.near = None;
            return;
        };
        if self.vote.is_some_and(|v| v != round.at) {
            self.vote = None;
        }
        if self.decline.is_some_and(|v| v != round.at) {
            self.decline = None;
        }
        let to = pix(round.x, round.y);
        let dest = host.place_name(to, None);
        if round.go.is_none() {
            let f = host.feet();
            if host.near_leader(Some(lead)) {
                self.near = Some(round.at);
                self.near_from = Some(f);
            } else if self.near != Some(round.at) {
                self.near = None;
            } else {
                let far = match self.near_from {
                    None => true,
                    Some(nf) => hypot2(f.0 - nf.0, f.1 - nf.1) > host.radius(),
                };
                if far {
                    self.near = None;
                }
            }
            let at = Some(round.at);
            if self.near.is_none() || self.asked == at || self.vote == at || self.decline == at || !host.alive() {
                return;
            }
            if host.tab_open() {
                return;
            }
            if host.busy() {
                if self.told != at {
                    self.told = at;
                    host.say(&format!(
                        "{} wants the party to travel to {dest}. Type /travel to come along.",
                        lead.name_or("The leader")
                    ));
                }
                return;
            }
            self.asked = at;
            let fare = host.fare(to, &trip_options_of(round.o));
            let rows = trip_ask_rows(
                lead.name.as_deref(),
                Some(&dest),
                &fare_text(Some(&fare.computed), fare.afford, false),
                fare.unwell,
            );
            self.show_prompt(host, rows, PromptFor::Round(round.at), PromptArm::Round { at: round.at });
            return;
        }
        if self.prompt_for == Some(PromptFor::Round(round.at)) {
            self.close_prompt(host);
            host.say(&format!("The party set out for {dest} without you."));
        }
        if self.vote != Some(round.at) {
            return;
        }
        self.vote = None;
        host.pose_dirty();
        if self.near != Some(round.at) {
            host.say(text::LOST);
            return;
        }
        let p = lead.p.as_ref();
        self.follow = Some(Follow {
            at: round.at,
            x: round.x,
            y: round.y,
            o: round.o,
            acct: lead.acct.clone(),
            name: lead.name.clone(),
            since: host.clock(),
            from: (p.and_then(|p| p.px), p.and_then(|p| p.py)),
        });
        self.follow_refused = None;
        host.say(&format!("The party sets out for {dest}. You follow {}.", lead.name_or("the leader")));
    }

    fn follow_tick<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView, lead: Option<&Member>) {
        let Some(f) = self.follow.clone() else { return };
        let p = lead.filter(|l| l.acct == f.acct && member_present(Some(l))).and_then(|l| l.p.as_ref());
        let there = p.is_some_and(|p| p.px == f.x && p.py == f.y);
        let at_departure = p.is_some_and(|p| p.px == f.from.0 && p.py == f.from.1);
        let round_left = p.is_some_and(|p| p.tv.as_ref().and_then(|tv| tv.at) != Some(f.at));
        if round_left && at_departure && !there {
            self.follow = None;
            host.say(&format!("{} did not set out. {}", or_name(f.name.as_deref(), "The leader"), text::OFF));
            return;
        }
        let waited = host.clock() - f.since;
        if host.busy() {
            if waited >= 2.0 * TRIP_FOLLOW_MS {
                self.leave_behind(host, &f);
            }
            return;
        }
        let beside = match (f.x, f.y) {
            (Some(x), Some(y)) => beside_target_of(p, x, y).is_some(),
            _ => false,
        };
        let arrived = beside || (there && p.is_some_and(|p| p.inside != Some(0.0)));
        let seat_quiet = p.is_none() && waited >= TRIP_FOLLOW_MS;
        if !arrived && !round_left && !seat_quiet {
            return;
        }
        let refusal = host.refusal();
        let waits_out = refusal.as_deref().is_some_and(|r| r != text::OFF);
        if waits_out && waited >= 2.0 * TRIP_FOLLOW_MS {
            self.leave_behind(host, &f);
            return;
        }
        if waits_out {
            if refusal != self.follow_refused {
                let r = refusal.as_deref().unwrap_or_default();
                host.say(&format!("{r} You will follow {} once you can.", or_name(f.name.as_deref(), "the leader")));
            }
            self.follow_refused = refusal;
            return;
        }
        self.follow = None;
        let to = match p {
            Some(p) if !(arrived || !round_left) => pix(p.px, p.py),
            _ => pix(f.x, f.y),
        };
        self.journey(host, s, to, &trip_options_of(f.o), &f.acct, f.name.as_deref(), "");
    }

    fn leave_behind<H: TravelHost<Computed = C>>(&mut self, host: &mut H, f: &Follow) {
        self.follow = None;
        self.offer_due = false;
        host.say(&format!(
            "The party went on without you. Travel to {} from the Party tab, or type /leader.",
            or_name(f.name.as_deref(), "your leader")
        ));
    }

    fn watch<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView) {
        let Some(lead) = s.leader_row().filter(|l| member_present(Some(l))) else { return };
        let Some(p) = lead.p.as_ref() else { return };
        let now = host.clock();
        match self.leader_seen.as_mut() {
            Some(seen) if seen.0 == lead.acct => {
                if p.px != seen.1 || p.py != seen.2 {
                    let was = (seen.1.unwrap_or(f64::NAN), seen.2.unwrap_or(f64::NAN));
                    if leader_journeyed(Some(was), Some(pix(p.px, p.py))) {
                        self.offer_due = true;
                    }
                    seen.1 = p.px;
                    seen.2 = p.py;
                    self.settled_at = now;
                }
            }
            _ => {
                self.leader_seen = Some((lead.acct.clone(), p.px, p.py));
                self.offer_due = true;
                self.settled_at = now;
            }
        }
        if !self.offer_due || now - self.settled_at < LEADER_SETTLE_MS || self.follow.is_some() || host.moving() {
            return;
        }
        self.offer_due = false;
        let here = host.here();
        if self.bound.is_some_and(|(b, _)| b == here) {
            self.bound = None;
        }
        let at = pix(p.px, p.py);
        if at == here {
            return;
        }
        if self.stay.is_some_and(|st| st.0 == p.px && st.1 == p.py) {
            return;
        }
        if self.bound.is_some_and(|(b, _)| b == at) {
            return;
        }
        if host.busy() || self.offer_leader(host, s, false).is_some() {
            let place = host.place_name(at, p.loc.as_deref());
            host.say(&format!(
                "{} is at {place}. Travel to them from the Party tab, or type /leader.",
                lead.name_or("Your leader")
            ));
        }
    }

    fn respond_to<H: TravelHost<Computed = C>>(&mut self, host: &mut H, s: &SocialView, yes: Option<bool>) -> Respond {
        let lead = s.leader_row();
        let round = round_of(lead, s.now).filter(|r| r.go.is_none());
        let (Some(round), Some(lead)) = (round, lead) else {
            return Respond {
                line: "There is no journey to get ready for. /leader travels to your leader.".into(),
                said: false,
            };
        };
        if self.near != Some(round.at) && !host.near_leader(Some(lead)) {
            return Respond {
                line: format!("Gather with {} to travel with the party.", lead.name_or("the leader")),
                said: false,
            };
        }
        if self.prompt_for == Some(PromptFor::Round(round.at)) {
            self.close_prompt(host);
        }
        self.asked = Some(round.at);
        let yes = yes.unwrap_or(self.vote != Some(round.at));
        Respond { line: self.answer(host, s, round.at, yes), said: true }
    }

    /// Out of the party: every round, answer, box and journey of it goes.
    pub fn reset<H: TravelHost<Computed = C>>(&mut self, host: &mut H) {
        if self.prompt.is_some() {
            self.close_prompt(host);
        }
        if self.follow.is_some() {
            host.say(text::OFF);
        }
        self.trip = None;
        self.vote = None;
        self.decline = None;
        self.near = None;
        self.near_from = None;
        self.follow = None;
        self.stay = None;
        self.bound = None;
        self.leader_seen = None;
        self.offer_due = false;
    }

    /// Every frame, throttled to PARTY_TRIP_TICK_MS.
    pub fn tick<H: TravelHost<Computed = C>>(&mut self, host: &mut H) {
        if self.map_pending && !host.busy() {
            self.map_pending = false;
            host.open_map();
        }
        let Some(s) = host.social() else { return };
        let now = host.clock();
        if now - self.tick_at < PARTY_TRIP_TICK_MS {
            return;
        }
        self.tick_at = now;
        if s.party.is_none() {
            self.reset(host);
            return;
        }
        self.leader_tick(host, &s);
        if s.leads() {
            self.company = !host.gathered().is_empty();
        }
        self.member_tick(host, &s);
        self.watch(host, &s);
    }

    /// The travel map's own offer: true when the offer took the press.
    pub fn map_offer<H: TravelHost<Computed = C>>(&mut self, host: &mut H) -> bool {
        let Some(s) = host.social() else { return false };
        if s.party.is_none() || s.leads() || host.clock() < self.map_quiet_until {
            return false;
        }
        self.offer_leader(host, &s, true).is_none()
    }

    /// The chat's `/leader` and `/travel`: the line to say, or none when the act said its own.
    pub fn command<H: TravelHost<Computed = C>>(&mut self, host: &mut H, name: &str) -> Option<String> {
        let s = host.social().unwrap_or_default();
        if s.party.is_none() {
            return Some(text::NO_PARTY.into());
        }
        if name == "leader" {
            return self.offer_leader(host, &s, false);
        }
        if s.leads() {
            if self.trip.as_ref().is_some_and(|t| t.go.is_none()) {
                self.trip = None;
                host.pose_dirty();
                host.mid("You call off the journey.", None);
                return Some("You call off the journey.".into());
            }
            return Some(
                "Choose a destination on the travel map. The party gathered with you is asked to come along.".into(),
            );
        }
        let r = self.respond_to(host, &s, None);
        (!r.said).then_some(r.line)
    }

    /// The Party tab's Ready (`yes`) and Stay behind: the line for the tab's note; none for the leader.
    pub fn respond<H: TravelHost<Computed = C>>(&mut self, host: &mut H, yes: bool) -> Option<String> {
        let s = host.social().unwrap_or_default();
        if s.party.is_none() {
            return Some(text::NO_PARTY.into());
        }
        if s.leads() {
            return None;
        }
        Some(self.respond_to(host, &s, Some(yes)).line)
    }

    /// What the Party tab's journey shows; none outside a party. A reading: it asks and moves nothing.
    pub fn status<H: TravelHost<Computed = C>>(&mut self, host: &mut H) -> Option<TravelStatus> {
        let s = host.social()?;
        s.party.as_ref()?;
        if s.leads() {
            if let Some(t) = self.trip.as_ref().filter(|t| !t.arrived) {
                return Some(TravelStatus::LeaderRound(LeaderRound {
                    dest: t.name.clone(),
                    count: t.count.clone(),
                    set: t.go.is_some(),
                }));
            }
            return Some(TravelStatus::LeaderIdle {
                outdoors: host.outdoors(),
                hub: host.relay_ok(),
                gathered: self.company,
                held: self.trip.is_some(),
            });
        }
        let lead = s.leader_row();
        let name = lead.map(|l| l.name_or("your leader")).unwrap_or("your leader").to_string();
        let open = round_of(lead, s.now).filter(|r| r.go.is_none());
        let p = lead.filter(|l| member_present(Some(l))).and_then(|l| l.p.as_ref());
        let here = host.here();
        let round = match open {
            Some(r) => Some(MemberRound {
                dest: host.place_name(pix(r.x, r.y), None),
                ready: self.vote == Some(r.at),
                staying: self.decline == Some(r.at),
                gathered: self.near == Some(r.at),
            }),
            None => None,
        };
        let away = match p {
            Some(p) => !host.journeying() && leader_journeyed(Some(here), Some(pix(p.px, p.py))),
            None => false,
        };
        Some(TravelStatus::Member {
            leader: name,
            round,
            following: self.follow.is_some(),
            away,
            outdoors: host.outdoors(),
        })
    }

    /// The travel map, where a leader chooses the party's destination.
    pub fn open_map<H: TravelHost<Computed = C>>(&mut self, host: &mut H) {
        host.open_map();
    }

    /// My party pose's share: the round I lead, my answer to the leader's.
    pub fn pose_fields(&self, s: Option<&SocialView>) -> TravelPose {
        let leads = s.is_some_and(|s| s.leads());
        TravelPose {
            tv: self.trip.as_ref().filter(|_| leads).map(|t| TripVote {
                x: Some(t.x),
                y: Some(t.y),
                o: Some(t.o as f64),
                at: Some(t.at),
                go: t.go,
            }),
            tr: self.vote,
            td: self.decline,
        }
    }

    /// A pose left for the hub: once one saying "we set out" has, the leader's own journey may begin.
    pub fn sent(&mut self, tv: Option<&TripVote>) {
        if let Some(t) = self.trip.as_mut() {
            if tv.is_some_and(|tv| tv.go.is_some()) {
                t.go_sent = true;
            }
        }
    }

    pub fn trip(&self) -> Option<&Trip<C>> {
        self.trip.as_ref()
    }
    pub fn vote(&self) -> Option<f64> {
        self.vote
    }
    pub fn decline(&self) -> Option<f64> {
        self.decline
    }
    pub fn follow(&self) -> Option<&Follow> {
        self.follow.as_ref()
    }
    pub fn near(&self) -> Option<f64> {
        self.near
    }
    pub fn asked(&self) -> Option<f64> {
        self.asked
    }
    pub fn prompt_for(&self) -> Option<PromptFor> {
        self.prompt_for
    }
    pub fn map_pending(&self) -> bool {
        self.map_pending
    }
    pub fn stay(&self) -> Option<(Option<f64>, Option<f64>)> {
        self.stay
    }
}
