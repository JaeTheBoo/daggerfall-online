//! A held seat as this client lives it (`src/systems/seatEdicts.js`): the seat town's shops priced for its holder's
//! members and on Market Day, the arrival's news, the Festive buff, Curfew's night watch and doubled crime, and the
//! Bounty's camps and dens. Each is the player's own client acting on its own play; what moves silver (the Bounty's
//! pay, an Orc Raid's influence) is asked of the service as an intent and its answer said.

use serde_json::Value;
use std::collections::HashMap;

use crate::seat_law::{
    bailiwick_of, bounty_claim_pixel, bounty_den_id, bounty_site_pixel, seat_arrival_news, seat_shop_factor,
    CURFEW_CRIME_FACTOR, CURFEW_GUARD_LEVELS, FESTIVE_ATTRIBUTES, FESTIVE_GAME_DAYS,
};

/// `FESTIVE_FOLD`: the entity fold the Festive buff rides.
pub const FESTIVE_FOLD: &str = "seat-festive";
/// `FESTIVE_TEXT`.
pub const FESTIVE_TEXT: &str = "The town is at Festival. You feel Festive.";
/// `ORC_CAMP_TEXT`.
pub const ORC_CAMP_TEXT: &str = "The Orc Raids: your guild gains 50 influence at its seat in the region.";
/// `BOUNTY_DEN_ASK_GAP_MS`: a den's claim is asked again no sooner than this.
pub const BOUNTY_DEN_ASK_GAP_MS: f64 = 10.0 * 60.0 * 1000.0;
const MINUTES_A_DAY: f64 = 1440.0;
/// `src/systems/gameDate.js` DAWN_HOUR, DUSK_HOUR.
const DAWN_HOUR: f64 = 6.0;
const DUSK_HOUR: f64 = 18.0;

/// `bountyPaidText`.
pub fn bounty_paid_text(n: f64) -> String {
    format!("The Bounty pays you {} silver for the camp.", crate::js::num_str(n))
}
/// `bountyDenPaidText` (English).
pub fn bounty_den_paid_text(n: f64) -> String {
    format!("The Bounty pays you {} silver for the den.", crate::js::num_str(n))
}
/// `lairDenOf`: the den a lair past the Bay is (its location's `country`: `{ dungeon, px, py }`), or None.
pub fn lair_den_of(country: Option<&Value>) -> Option<String> {
    let c = country?;
    if !dfo_items::js::truthy(c.get("dungeon")) {
        return None;
    }
    let n = |k: &str| c.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    bounty_den_id("lair", n("px"), n("py"))
}
/// `festiveMods`: +5 to every attribute (`keys` the stats' order).
pub fn festive_mods(keys: &[&str]) -> Vec<(String, f64)> {
    keys.iter().map(|k| (k.to_string(), FESTIVE_ATTRIBUTES)).collect()
}
/// `src/world/worldClock.js` isNight.
pub fn is_night(minute_of_day: f64) -> bool {
    let hour = (((minute_of_day % MINUTES_A_DAY) + MINUTES_A_DAY) % MINUTES_A_DAY / 60.0).floor();
    !(DAWN_HOUR..DUSK_HOUR).contains(&hour)
}

/// What the edicts read of the world: the seats dressed by the seats' book, where the player stands, the clocks.
pub trait EdictsHost {
    /// A town's seat, dressed (`seatAt`), or None.
    fn seat_at(&self, map_id: &Value) -> Option<Value>;
    /// The map id the player stands in.
    fn here(&self) -> Value;
    /// Every seat this client knows, dressed.
    fn seats(&self) -> Vec<Value>;
    /// The playing character's own guild.
    fn guild_id(&self) -> Option<String>;
    /// The game clock, minutes.
    fn minutes(&self) -> f64;
    /// A map pixel's region.
    fn region_at(&self, px: f64, py: f64) -> f64;
    /// The land's Tide in a region ('calm' with none told).
    fn tide_at(&self, _region: f64) -> String {
        "calm".into()
    }
    /// The real clock, ms.
    fn now_ms(&self) -> f64;
}

/// What a cleared camp or den asks of the service.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CampAsk {
    /// An Orc Raid's camp to count for the guild: `(site, region)` (`orcCamp`; its answer's `counted` says ORC_CAMP_TEXT).
    pub orc_camp: Option<(String, f64)>,
    /// The Bounty's claim: `(site, region, camp)` (`claim`; a paid answer says bounty_paid_text or
    /// bounty_den_paid_text as `camp`).
    pub claim: Option<(String, f64, bool)>,
}

/// `createSeatEdicts`' state: the Festive buff's end and each den's last ask.
#[derive(Debug, Clone, Default)]
pub struct SeatEdicts {
    festive_until: Option<f64>,
    den_asked: HashMap<String, f64>,
}

impl SeatEdicts {
    pub fn new() -> Self {
        Self::default()
    }
    /// The Charter a town's shops, watch and news answer to - a holding's its region's.
    fn charter_at(host: &dyn EdictsHost, map_id: &Value) -> Option<Value> {
        let s = host.seat_at(map_id)?;
        Some(s.get("charterSeat").filter(|c| !c.is_null()).cloned().unwrap_or(s))
    }
    fn edict_at(host: &dyn EdictsHost, map_id: &Value) -> Option<String> {
        Self::charter_at(host, map_id)?.get("holder")?.get("edict")?.as_str().map(str::to_string)
    }
    fn curfew(host: &dyn EdictsHost) -> bool {
        Self::edict_at(host, &host.here()).as_deref() == Some("curfew")
    }
    /// Whether the Bounty rules the bailiwick a pixel of `region` lies in.
    fn bounty_rules(host: &dyn EdictsHost, region: f64, pixel: [f64; 2]) -> bool {
        let seats = host.seats();
        let b = bailiwick_of(&seats, region, Some(pixel));
        b.and_then(|s| s.get("holder")).and_then(|h| h.get("edict")).and_then(Value::as_str) == Some("bounty")
    }
    /// `shopFactor`: what a seat town's shop asks this player (`town_map_id` its building's town).
    pub fn shop_factor(&self, host: &dyn EdictsHost, town_map_id: &Value) -> f64 {
        let seat = Self::charter_at(host, town_map_id);
        seat_shop_factor(seat.as_ref(), host.guild_id().as_deref())
    }
    /// `arrived`: the town's news said after its line, and a Festival's buff taken for a game day. Answers the lines
    /// to say (each for 5 s) and whether the Festive buff began.
    pub fn arrived(&mut self, host: &dyn EdictsHost, town: Option<&Value>) -> (Vec<String>, bool) {
        let seat = town.map(|t| t.get("charterSeat").filter(|c| !c.is_null()).unwrap_or(t));
        let mut said = Vec::new();
        if let Some(news) = seat_arrival_news(seat) {
            said.push(news);
        }
        let festival =
            seat.and_then(|s| s.get("holder")).and_then(|h| h.get("edict")).and_then(Value::as_str) == Some("festival");
        if festival {
            self.festive_until = Some(host.minutes() + FESTIVE_GAME_DAYS * MINUTES_A_DAY);
            said.push(FESTIVE_TEXT.into());
        }
        (said, festival)
    }
    /// `festive`: whether the Festive buff holds now.
    pub fn festive(&self, host: &dyn EdictsHost) -> bool {
        self.festive_until.is_some_and(|u| host.minutes() < u)
    }
    /// `guardLevelBonus`: the levels a watchman stands stronger, at night in a Curfew town.
    pub fn guard_level_bonus(&self, host: &dyn EdictsHost, minute_of_day: f64) -> f64 {
        let m = ((minute_of_day % MINUTES_A_DAY) + MINUTES_A_DAY) % MINUTES_A_DAY;
        if Self::curfew(host) && is_night(m) {
            CURFEW_GUARD_LEVELS
        } else {
            0.0
        }
    }
    /// `crimeFactor`: a crime's cost in a Curfew town, as a multiple of its legal reputation.
    pub fn crime_factor(&self, host: &dyn EdictsHost) -> f64 {
        if Self::curfew(host) {
            CURFEW_CRIME_FACTOR
        } else {
            1.0
        }
    }
    /// `bountyAt`: a camp at map pixel (`px`, `py`) lies in a Bounty seat's bailiwick - its loot doubled.
    pub fn bounty_at(&self, host: &dyn EdictsHost, px: f64, py: f64) -> bool {
        Self::bounty_rules(host, host.region_at(px, py), [px, py])
    }
    /// `orcsAt`: an Orc Raid is the Tide at map pixel (`px`, `py`) - its camps doubled.
    pub fn orcs_at(&self, host: &dyn EdictsHost, px: f64, py: f64) -> bool {
        host.tide_at(host.region_at(px, py)) == "orcs"
    }
    /// `campCleared`: a camp (or a den past the Bay) cleared by this player - what to ask the service. A den is asked
    /// once in BOUNTY_DEN_ASK_GAP_MS.
    pub fn camp_cleared(&mut self, host: &dyn EdictsHost, site: &str) -> CampAsk {
        let mut ask = CampAsk::default();
        let Some(pixel) = bounty_claim_pixel(site) else { return ask };
        let region = host.region_at(pixel[0], pixel[1]);
        let camp = bounty_site_pixel(site).is_some();
        if camp && host.tide_at(region) == "orcs" {
            ask.orc_camp = Some((site.to_string(), region));
        }
        if !Self::bounty_rules(host, region, pixel) {
            return ask;
        }
        if !camp {
            let now = host.now_ms();
            if self.den_asked.get(site).is_some_and(|was| now - was < BOUNTY_DEN_ASK_GAP_MS) {
                return ask;
            }
            self.den_asked.insert(site.to_string(), now);
        }
        ask.claim = Some((site.to_string(), region, camp));
        ask
    }
    /// `denCleared`: a den past the Bay cleared (a hideout routed, a lair's foe struck down) - claimed as a camp is.
    pub fn den_cleared(&mut self, host: &dyn EdictsHost, kind: &str, px: f64, py: f64) -> CampAsk {
        match bounty_den_id(kind, px, py) {
            Some(site) => self.camp_cleared(host, &site),
            None => CampAsk::default(),
        }
    }
}

/// The words a Bounty claim's answer says: the silver paid for a camp or a den, or None for none paid.
pub fn claim_paid_text(camp: bool, paid: f64) -> Option<String> {
    (paid > 0.0).then(|| if camp { bounty_paid_text(paid) } else { bounty_den_paid_text(paid) })
}
