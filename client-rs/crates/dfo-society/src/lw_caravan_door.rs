//! The caravan's door (`src/systems/livingWorld/caravanDoor.js`): what a party on the road offers the player, and
//! what a deed against it costs. A merchant's, a carter's or a pedlar's trip keeps a counter on the road; a party
//! whose armed are all down while its leader stands yields; a merchant offers the road to an escort and pays it at
//! the town.
//!
//! CLIENT-DECIDES: the counter's purse (`purseOf`, src/systems/livingWorld/caravanDoor.js:66; `counterOf`, :57), the hold-up (`yields`,
//! :96) and the escort's pay (`escortPay`, :120) are decided on the client; the realm's road law checks a payout.

use crate::lw_census::Resident;
use crate::lw_trips::{members_at, party_at, Trip, NATIVE_PER_M, NATIVE_PIXEL, WALK_FROM_H, WALK_TO_H};
use crate::town_js::hypot;
use crate::town_tables::building;
use dfo_sheet::js::{max, min, round, to_int32};

/// The coin a counter's purse holds a quality.
pub const PURSE_PER_QUALITY: f64 = 300.0;
/// A friend's counter takes this off its prices.
pub const FRIEND_DISCOUNT: f64 = 0.1;
/// A merchant offers the road this many minutes before setting out, and on the way out.
pub const ESCORT_OFFER_MIN: f64 = 18.0 * 60.0;
/// The escort's pay: a day's base, a level's more, and each foe of a fight won.
pub const ESCORT_GOLD_DAY: f64 = 60.0;
pub const ESCORT_GOLD_LEVEL: f64 = 15.0;
pub const ESCORT_FIGHT: f64 = 100.0;
/// The escort broken: this far behind (m) this long (minutes).
pub const ESCORT_KEEP_M: f64 = 300.0;
pub const ESCORT_LOST_MIN: f64 = 60.0;
/// The clock since the escort was last with the party is read back this often (minutes).
pub const ESCORT_SAMPLE_MIN: f64 = 5.0;
/// A ware's place on its counter's first roll, carried on the item.
pub const WARE_KEY: &str = "_lwWare";

/// `COUNTERS`: the kinds of trip that keep a counter on the road, and its kind of shop.
pub fn counter_kind(kind: &str) -> Option<f64> {
    match kind {
        "merchant" | "carter" => Some(building::GENERAL_STORE),
        "pedlar" => Some(building::PAWN_SHOP),
        _ => None,
    }
}

/// `CARAVAN_QUALITY(trip)`: a counter's quality by its town's size.
pub fn caravan_quality(trip: &Trip) -> f64 {
    max(1.0, min(20.0, 6.0 + (f64::from(trip.from.block_count()) / 4.0).floor()))
}

/// `purseOf(quality)`.
pub fn purse_of(quality: f64) -> f64 {
    PURSE_PER_QUALITY * max(1.0, quality)
}

/// A trip's counter on the road.
#[derive(Clone, Debug, PartialEq)]
pub struct Counter {
    pub building_type: f64,
    pub quality: f64,
    pub name: String,
    pub purse: f64,
}

/// `counterOf(trip)`: the counter a trip keeps on the road, or none.
pub fn counter_of(trip: &Trip) -> Option<Counter> {
    let building_type = counter_kind(&trip.kind)?;
    let quality = caravan_quality(trip);
    let name = if trip.kind == "merchant" {
        format!("{}'s caravan", trip.leader.name)
    } else {
        format!("{}'s pack", trip.leader.name)
    };
    Some(Counter { building_type, quality, name, purse: purse_of(quality) })
}

/// `keepsCounter(trip, res, t)`: the trip's leader on the road, not fighting, and standing.
pub fn keeps_counter(trip: &Trip, res: &Resident, t: f64) -> bool {
    if counter_of(trip).is_none() || res.id != trip.leader.id {
        return false;
    }
    let at = party_at(trip, t);
    if (at.phase != "out" && at.phase != "back") || at.fight == Some(true) {
        return false;
    }
    members_at(trip, t).iter().any(|m| m.id == res.id)
}

/// `reportAt(trip, t)`: the minute a witness next reaches a town with a deed done at `t`.
pub fn report_at(trip: &Trip, t: f64) -> f64 {
    if t < trip.out_t1 && !trip.turned && trip.wild.is_none() {
        trip.out_t1
    } else {
        trip.back_t1
    }
}

/// `yields(trip, t, down)`: the party's armed the road left are all down by the host's word, and its leader stands.
pub fn yields(trip: &Trip, t: f64, down: &dyn Fn(&Resident) -> bool) -> bool {
    let left: Vec<&Resident> =
        trip.party.iter().filter(|m| !trip.fallen.iter().any(|f| f.res.id == m.id && f.t <= t && !f.hand)).collect();
    if !left.iter().any(|m| m.cls.is_some()) {
        return false;
    }
    let standing: Vec<&&Resident> = left.iter().filter(|m| !down(m)).collect();
    !standing.iter().any(|m| m.cls.is_some()) && standing.iter().any(|m| m.id == trip.leader.id)
}

/// `escortOffer(trip, t)`: a merchant's trip the player may hire on to at minute `t`.
pub fn escort_offer(trip: &Trip, t: f64) -> bool {
    trip.kind == "merchant" && trip.sea.is_none() && t >= trip.out_t0 - ESCORT_OFFER_MIN && t < trip.out_t1
}

/// `escortPay(trip, level, foes, from)`: the walk out's days at the level's rate (the share still ahead when hired
/// on the way), and each foe of the fights won.
pub fn escort_pay(trip: &Trip, level: f64, foes: f64, from: f64) -> f64 {
    let len = max(0.0, trip.way.len - trip.trim0 - trip.trim1);
    let walk = len / max(1e-9, trip.pace);
    let days = max(1.0, (walk / ((WALK_TO_H - WALK_FROM_H) * 60.0)).ceil());
    let ahead = if from > trip.out_t0 {
        match party_at(trip, from).s {
            Some(s) => min(1.0, max(0.0, trip.way.len - trip.trim1 - s) / max(1e-9, len)),
            None => 1.0,
        }
    } else {
        1.0
    };
    round(days * (ESCORT_GOLD_DAY + ESCORT_GOLD_LEVEL * max(1.0, f64::from(to_int32(level)))) * ahead)
        + ESCORT_FIGHT * max(0.0, f64::from(to_int32(foes)))
}

/// `escortNear(trip, here, since, t)`: the last minute to `t` the escort (standing at `here`, native) was with the
/// party.
pub fn escort_near(trip: &Trip, here: Option<(f64, f64)>, since: f64, t: f64) -> f64 {
    let Some((hx, hz)) = here else { return since };
    if !t.is_finite() || !since.is_finite() {
        return since;
    }
    let near = |m: f64| {
        let at = party_at(trip, m);
        if let Some(inn) = &at.inn {
            if Some((hx / NATIVE_PIXEL).floor()) == inn.px && Some(499.0 - (hz / NATIVE_PIXEL).floor()) == inn.py {
                return true;
            }
        }
        match (at.x, at.z) {
            (Some(x), Some(z)) => hypot(hx - x, hz - z) / NATIVE_PER_M <= ESCORT_KEEP_M,
            _ => false,
        }
    };
    let mut last = since;
    let mut m = since;
    loop {
        if m - last > ESCORT_LOST_MIN {
            return last;
        }
        if near(m) {
            last = max(last, m);
        }
        if m >= t {
            return last;
        }
        m = min(t, m + ESCORT_SAMPLE_MIN);
    }
}
