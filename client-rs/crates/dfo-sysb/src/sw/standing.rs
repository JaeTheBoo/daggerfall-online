//! The character's standing with the law: src/systems/standing.js (banishment, pardons, the watch's stops, the fine,
//! the first offender's warning, penance and the bounty contract's points).
//!
//! The JS reads and writes the player's `legalRep` through src/systems/court.js; here the region's legal reputation is passed in
//! (`rep`, src/systems/court.js `legalRepOf`) and the points a rule moves are answered, for the host to apply with
//! `changeLegalRep` (and, for a fine, a sentence and a penance, `raisePeopleForAnswer` with the same points). The
//! sky's calendar (src/systems/skyCalendar.js) is `sky`: the sky's law when it is on, None when the calendar is the event clock.

use std::collections::BTreeMap;

use dfo_travel::clock::{event_of_sky, sky_of_event, SkyLaw};
use serde_json::{json, Map, Value};

use crate::js::{number_to_string, to_int32};

/// A standing under this is a known criminal in the region.
pub const KNOWN_CRIMINAL_BELOW: f64 = -10.0;
/// Two game hours between the watch's stops in one region.
pub const CHALLENGE_COOLDOWN_MINUTES: f64 = 120.0;
/// A game day's grace once the law has been answered.
pub const CHALLENGE_GRACE_MINUTES: f64 = 1440.0;
/// A banishment's term: thirty days of the calendar the player sees.
pub const BANISHMENT_MINUTES: f64 = 30.0 * 1440.0;
/// A thousandth of a game minute: the two clocks' round trip is exact to a few millionths.
const CALENDAR_EPSILON_MINUTES: f64 = 1e-3;
/// A temple's penance: five points of a region's law back toward zero.
pub const PENANCE_POINTS: f64 = 5.0;
/// The first penance's price in a region; the nth costs n times it.
pub const PENANCE_BASE_PRICE: f64 = 200.0;
/// The first pardon's price in a region; the nth costs n times it.
pub const PARDON_BASE_PRICE: f64 = 2500.0;
/// A bounty contract finished for a region's board: two points of its law.
pub const CONTRACT_LEGAL_GAIN: f64 = 2.0;
/// src/systems/court.js LEGAL_REP_MAX.
pub const LEGAL_REP_MAX: f64 = 100.0;
/// src/systems/encounters.js SEVERE_PUNISHMENT_BANISHED: DFU's banishment bit.
pub const SEVERE_PUNISHMENT_BANISHED: i32 = 1;
/// The court's Criminal Conspiracy penalty (src/systems/court.js tables, index CRIMES.Criminal_Conspiracy - 1): base, per point
/// of legal reputation, least, most.
const CONSPIRACY_PENALTY: (f64, f64, f64, f64) = (500.0, 5.0, 10.0, 1500.0);
/// The minor offences the watch warns a first offender for (CRIMES ids): a door tried, a trespass, vagrancy, a pocket
/// picked.
pub const WARNABLE_CRIMES: [f64; 4] = [1.0, 2.0, 8.0, 12.0];

/// `skyMinuteOfEvent`.
fn sky_minute(sky: Option<&SkyLaw>, event: f64) -> f64 {
    match sky {
        Some(l) if event.is_finite() => sky_of_event(l, event),
        _ => event,
    }
}

/// `eventMinuteOfSky`.
fn event_minute(sky: Option<&SkyLaw>, sky_minutes: f64) -> f64 {
    match sky {
        Some(l) if sky_minutes.is_finite() => event_of_sky(l, sky_minutes),
        _ => sky_minutes,
    }
}

/// `banishmentEnd`: the event minute the calendar reads thirty days on.
pub fn banishment_end(sky: Option<&SkyLaw>, world_now: f64) -> f64 {
    event_minute(sky, sky_minute(sky, world_now) + BANISHMENT_MINUTES)
}

/// A region's condition as the save keeps it (`player.regionConditions[i]`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RegionCondition {
    /// DFU's `SeverePunishmentFlags`.
    pub severe_punishment_flags: i32,
    /// The event minute the banishment ends, None for no term.
    pub banished_until: Option<f64>,
}

impl RegionCondition {
    /// The save's shape: `{ severePunishmentFlags, banishedUntil }`.
    pub fn to_json(&self) -> Value {
        json!({ "severePunishmentFlags": self.severe_punishment_flags, "banishedUntil": self.banished_until })
    }

    /// Read from the save (a missing flag is 0, a non-number term none).
    pub fn from_json(v: &Value) -> Self {
        RegionCondition {
            severe_punishment_flags: to_int32(v["severePunishmentFlags"].as_f64().unwrap_or(0.0)),
            banished_until: v["banishedUntil"].as_f64(),
        }
    }
}

/// `banish`: banish the character from a region for the calendar's thirty days. False with no region condition.
pub fn banish(rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> bool {
    let Some(r) = rc else { return false };
    r.severe_punishment_flags |= SEVERE_PUNISHMENT_BANISHED;
    r.banished_until = world_now.is_finite().then(|| banishment_end(sky, world_now));
    true
}

/// `liftBanishment`.
pub fn lift_banishment(rc: Option<&mut RegionCondition>) {
    if let Some(r) = rc {
        r.severe_punishment_flags &= !SEVERE_PUNISHMENT_BANISHED;
        r.banished_until = None;
    }
}

/// `isBanished`: banished now (the world's minutes). A term run out is lifted on the first read past it; a
/// banishment with no term is given its thirty days from the first read.
pub fn is_banished(rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> bool {
    let Some(r) = rc else { return false };
    if r.severe_punishment_flags & SEVERE_PUNISHMENT_BANISHED == 0 {
        return false;
    }
    if !world_now.is_finite() {
        return true;
    }
    let until = match r.banished_until.filter(|u| u.is_finite()) {
        Some(u) => u,
        None => {
            let u = banishment_end(sky, world_now);
            r.banished_until = Some(u);
            u
        }
    };
    if world_now >= until {
        lift_banishment(Some(r));
        return false;
    }
    true
}

/// `banishmentLeft`: the world's minutes a banishment has left, 0 for none, NaN while the clock is not known.
pub fn banishment_left(mut rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> f64 {
    if !is_banished(rc.as_deref_mut(), world_now, sky) {
        return 0.0;
    }
    if !world_now.is_finite() {
        return f64::NAN;
    }
    rc.and_then(|r| r.banished_until).map_or(f64::NAN, |u| u - world_now)
}

/// `banishmentDaysLeft`: the calendar's days left, rounded up (at least 1), 0 for none, NaN while not known.
pub fn banishment_days_left(rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> f64 {
    let left = banishment_left(rc, world_now, sky);
    if !left.is_finite() || left <= 0.0 {
        return left;
    }
    let span = sky_minute(sky, world_now + left) - sky_minute(sky, world_now);
    crate::js::max(1.0, ((span - CALENDAR_EPSILON_MINUTES) / 1440.0).ceil())
}

/// `knownCriminal`: a standing under the watch's line, or a banishment standing.
pub fn known_criminal(rep: f64, rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> bool {
    rep < KNOWN_CRIMINAL_BELOW || is_banished(rc, world_now, sky)
}

/// `challengeFine`: the watch's fine on the spot, the court's Criminal Conspiracy penalty at this standing in coin,
/// double for a banished one.
pub fn challenge_fine(rep: f64, rc: Option<&mut RegionCondition>, world_now: f64, sky: Option<&SkyLaw>) -> f64 {
    let (base, per, least, most) = CONSPIRACY_PENALTY;
    let rep = crate::js::min(0.0, rep);
    let amount = crate::js::min(most, crate::js::max(least, base - per * rep));
    let fine = 40.0 * (amount / 40.0).trunc();
    if is_banished(rc, world_now, sky) {
        fine * 2.0
    } else {
        fine
    }
}

/// `penanceHelps`: the region's law has something for a penance to mend.
pub fn penance_helps(rep: f64) -> bool {
    rep < 0.0
}

/// `rewardContract`: the points a bounty contract gives, up to the band's top.
pub fn reward_contract(rep: f64) -> f64 {
    crate::js::max(0.0, crate::js::min(CONTRACT_LEGAL_GAIN, LEGAL_REP_MAX - rep))
}

/// The points an answer to the law mends toward the watch's line (never past it, nor past `most`).
fn mend_to_line(rep: f64, most: f64) -> f64 {
    if rep < KNOWN_CRIMINAL_BELOW {
        crate::js::min(crate::js::min(PENANCE_POINTS, KNOWN_CRIMINAL_BELOW - rep), most)
    } else {
        0.0
    }
}

/// A region's map key, as a JS object keys a number.
fn key(region: f64) -> String {
    number_to_string(region)
}

/// The character's standing book (`player.standing`): the watch's clocks and the prices paid, per region key.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Standing {
    /// The minute of the watch's last stop.
    pub challenge_at: BTreeMap<String, f64>,
    /// The minute a grace ends.
    pub grace_until: BTreeMap<String, f64>,
    /// Penances done.
    pub penance: BTreeMap<String, f64>,
    /// Pardons bought.
    pub pardons: BTreeMap<String, f64>,
    /// The minute the watch warned the character.
    pub warned: BTreeMap<String, f64>,
}

fn map_json(m: &BTreeMap<String, f64>) -> Value {
    Value::Object(m.iter().map(|(k, v)| (k.clone(), crate::js::number(*v))).collect::<Map<_, _>>())
}

fn map_of(v: &Value) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                if let Some(n) = x.as_f64().filter(|n| n.is_finite()) {
                    out.insert(k.clone(), n);
                }
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                if let Some(n) = x.as_f64().filter(|n| n.is_finite()) {
                    out.insert(i.to_string(), n);
                }
            }
        }
        _ => {}
    }
    out
}

impl Standing {
    /// `snapshotStanding`: the save's copy, five plain maps.
    pub fn snapshot(&self) -> Value {
        json!({
            "challengeAt": map_json(&self.challenge_at),
            "graceUntil": map_json(&self.grace_until),
            "penance": map_json(&self.penance),
            "pardons": map_json(&self.pardons),
            "warned": map_json(&self.warned),
        })
    }

    /// `restoreStanding`: the save's copy read back, finite numbers only.
    pub fn restore(snap: &Value) -> Self {
        Standing {
            challenge_at: map_of(&snap["challengeAt"]),
            grace_until: map_of(&snap["graceUntil"]),
            penance: map_of(&snap["penance"]),
            pardons: map_of(&snap["pardons"]),
            warned: map_of(&snap["warned"]),
        }
    }

    /// `pardonPrice`.
    pub fn pardon_price(&self, region: f64) -> f64 {
        PARDON_BASE_PRICE * (self.pardons.get(&key(region)).copied().unwrap_or(0.0) + 1.0)
    }

    /// `grantPardon`: the banishment lifted, the price's step taken, and the grace. The caller takes the gold.
    pub fn grant_pardon(&mut self, rc: Option<&mut RegionCondition>, region: f64, own_now: f64) {
        lift_banishment(rc);
        *self.pardons.entry(key(region)).or_insert(0.0) += 1.0;
        self.grant_grace(region, own_now);
    }

    /// `challengeDue`: a known criminal, no stop in the last two game hours, no grace standing.
    pub fn challenge_due(
        &self,
        rep: f64,
        rc: Option<&mut RegionCondition>,
        region: f64,
        own_now: f64,
        world_now: f64,
        sky: Option<&SkyLaw>,
    ) -> bool {
        if !known_criminal(rep, rc, world_now, sky) {
            return false;
        }
        let at = self.challenge_at.get(&key(region)).copied().unwrap_or(f64::NEG_INFINITY);
        if own_now < at + CHALLENGE_COOLDOWN_MINUTES {
            return false;
        }
        own_now >= self.grace_until.get(&key(region)).copied().unwrap_or(f64::NEG_INFINITY)
    }

    /// `noteChallenge`.
    pub fn note_challenge(&mut self, region: f64, own_now: f64) {
        self.challenge_at.insert(key(region), own_now);
    }

    /// `grantGrace`.
    pub fn grant_grace(&mut self, region: f64, own_now: f64) {
        self.grace_until.insert(key(region), own_now + CHALLENGE_GRACE_MINUTES);
    }

    /// `patrolHalts`: a road patrol's knight draws: a known criminal and no grace standing.
    pub fn patrol_halts(
        &self,
        rep: f64,
        rc: Option<&mut RegionCondition>,
        region: f64,
        own_now: f64,
        world_now: f64,
        sky: Option<&SkyLaw>,
    ) -> bool {
        known_criminal(rep, rc, world_now, sky)
            && own_now >= self.grace_until.get(&key(region)).copied().unwrap_or(f64::NEG_INFINITY)
    }

    /// `settleChallenge`: a fine paid mends the name by a penance's step toward the line. Answers the points.
    pub fn settle_challenge(&self, rep: f64) -> f64 {
        mend_to_line(rep, f64::INFINITY)
    }

    /// `sentenceMends`: a sentence answered mends the name as the fine does, never past the name the prisoner came in
    /// with (`from`), and nothing inside the last grace (`own_now`). Answers the points.
    pub fn sentence_mends(&self, rep: f64, region: f64, from: Option<f64>, own_now: Option<f64>) -> f64 {
        if let Some(now) = own_now {
            if now < self.grace_until.get(&key(region)).copied().unwrap_or(f64::NEG_INFINITY) {
                return 0.0;
            }
        }
        mend_to_line(rep, from.map_or(f64::INFINITY, |f| crate::js::max(0.0, KNOWN_CRIMINAL_BELOW - f)))
    }

    /// `warningDue`: the watch warns rather than arrests: a minor offence, the first warned here, no known criminal.
    #[allow(clippy::too_many_arguments)]
    pub fn warning_due(
        &self,
        rep: f64,
        rc: Option<&mut RegionCondition>,
        region: f64,
        crime: f64,
        world_now: f64,
        sky: Option<&SkyLaw>,
    ) -> bool {
        if !WARNABLE_CRIMES.contains(&crime) || known_criminal(rep, rc, world_now, sky) {
            return false;
        }
        !self.warned.get(&key(region)).is_some_and(|w| w.is_finite())
    }

    /// `noteWarning`.
    pub fn note_warning(&mut self, region: f64, own_now: f64) {
        self.warned.insert(key(region), own_now);
    }

    /// `penancePrice`.
    pub fn penance_price(&self, region: f64) -> f64 {
        PENANCE_BASE_PRICE * (self.penance.get(&key(region)).copied().unwrap_or(0.0) + 1.0)
    }

    /// `doPenance`: up to five points back toward zero and the price's step. The caller takes the gold. Answers the
    /// points.
    pub fn do_penance(&mut self, rep: f64, region: f64) -> f64 {
        let points = if rep < 0.0 { crate::js::min(PENANCE_POINTS, -rep) } else { 0.0 };
        *self.penance.entry(key(region)).or_insert(0.0) += 1.0;
        points
    }
}
