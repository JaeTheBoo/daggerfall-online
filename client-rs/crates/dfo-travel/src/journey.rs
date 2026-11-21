//! A journey's minutes and fare as the client shows them (src/systems/travel/journeyAct.js `journeyTrip` and
//! `journeyRule`): the Temple of Akatosh's faster travel, a knight's free ships and inns, Immersive Travel's driver and
//! captain, the Travel Options scale and the online half (src/ui/travel/travelPopUp.js `scaleTripCost`, with
//! src/systems/shopStock.js `calculateTradePrice` and `essentialPrice`), and the travel window's gold check.
//!
//! The home decides the journey and takes the gold. The client runs the same rule to show the fare before it asks,
//! and offline, with no home, the page runs the rule itself.

use serde_json::Value;

use crate::js::{self, JsMath};
use crate::travel::{
    calculate_travel_time, calculate_trip_cost, journey_paid_text, FareOptions, JourneyWay, Pixel, TravelTime,
    TripCost, TripOptions, JOURNEY_MINUTES_MOST,
};
use crate::world::{world_pixel_ok, world_room};

// ---- the haggle and the online half ----

/// Online, the haggle reads a skill in 0..=100.
pub const ONLINE_HAGGLE_MAX: f64 = 100.0;
/// Online, an essential (a fare among them) costs this share of its price.
pub const ONLINE_ESSENTIALS_PRICE_SCALE: f64 = 0.5;

fn shl(x: f64, n: u32) -> f64 {
    f64::from(js::to_int32(x).wrapping_shl(n))
}
fn shr(x: f64, n: u32) -> f64 {
    f64::from(js::to_int32(x) >> n)
}

/// The price a shop of `quality` asks a buyer with this Mercantile and Personality for a piece of `cost`. Online
/// (`page_online`) the two skills are read inside 0..=100.
pub fn trade_buy_price(cost: f64, quality: f64, mercantile: f64, personality: f64, page_online: bool) -> f64 {
    let (m, p) = if page_online {
        (mercantile.js_max(0.0).js_min(ONLINE_HAGGLE_MAX), personality.js_max(0.0).js_min(ONLINE_HAGGLE_MAX))
    } else {
        (mercantile, personality)
    };
    let level = 5.0 * (quality - 10.0) + 50.0;
    let shop = (shl(level, 8) / 200.0).trunc() + 128.0;
    let dm = shr(shop * ((shl(100.0 - m, 8) / 200.0).trunc() + 128.0), 8);
    let dp = shl(shr(shop * ((shl(100.0 - p, 8) / 200.0).trunc() + 128.0), 8), 6);
    (((shr(192.0 * dm, 8) + shr(dp, 8)) * cost) / 256.0).floor()
}

/// An essential's price: `price` offline; online its rounded-up half, at least 1 (a free one stays free).
pub fn essential_price(price: f64, online: bool) -> f64 {
    if !online || price.is_nan() || price <= 0.0 {
        return price;
    }
    1.0_f64.js_max((price * ONLINE_ESSENTIALS_PRICE_SCALE).ceil())
}

/// Travel Options' two fare scales: the inn nights and the ship's passage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TravelScale {
    pub fast: f64,
    pub ship: f64,
}

/// The fare the window shows: each half scaled by its factor and haggled at quality 10 (a factor of 1 or less leaves
/// it as it is; no `scale` leaves the fare as Daggerfall bills it), then, `online`, each half halved. `mercantile`
/// and `personality` are the traveller's live values (0 and 50 with no traveller).
pub fn scale_trip_cost(
    c: TripCost,
    scale: Option<TravelScale>,
    mercantile: f64,
    personality: f64,
    online: bool,
    page_online: bool,
) -> TripCost {
    let scaled = match scale {
        Some(s) => {
            let (inns, ships) = (js::to_int32(s.fast), js::to_int32(s.ship));
            if inns <= 1 && ships <= 1 {
                c
            } else {
                let trade = |cost: f64| trade_buy_price(cost, 10.0, mercantile, personality, page_online);
                let mut pieces = c.pieces_cost;
                let mut ship = c.total_cost - c.pieces_cost;
                if inns > 1 {
                    pieces = trade(pieces * f64::from(inns));
                }
                if ships > 1 {
                    ship = trade(ship * f64::from(ships));
                }
                TripCost { pieces_cost: pieces, total_cost: pieces + ship }
            }
        }
        None => c,
    };
    if !online {
        return scaled;
    }
    let pieces = essential_price(scaled.pieces_cost, true);
    TripCost { pieces_cost: pieces, total_cost: pieces + essential_price(scaled.total_cost - scaled.pieces_cost, true) }
}

/// The travel window's gold check: coins and letters cover the whole fare, coins alone the inns. With no coin count
/// the whole stands in for it.
pub fn enough_gold(total_gold: f64, gold_pieces: Option<f64>, trip: &TripCost) -> bool {
    total_gold >= trip.total_cost && gold_pieces.unwrap_or(total_gold) >= trip.pieces_cost
}

// ---- the guilds ----

/// The ten knightly orders and their faction ids.
pub const ORDERS: [(&str, i64); 10] = [
    ("Horn", 411),
    ("Dragon", 368),
    ("Flame", 410),
    ("Hawk", 417),
    ("Owl", 413),
    ("Rose", 409),
    ("Wheel", 415),
    ("Candle", 408),
    ("Raven", 414),
    ("Scarab", 416),
];

/// A knight's order and rank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knight {
    pub faction_id: i64,
    /// The membership's rank; -1 where it has none.
    pub rank: f64,
}
impl Knight {
    /// A knight of the order named `order` (the part after `Order:`), or none for a name no order has.
    pub fn of(order: &str, rank: f64) -> Option<Knight> {
        ORDERS.iter().find(|(n, _)| *n == order).map(|&(_, faction_id)| Knight { faction_id, rank })
    }
}

/// The Temple of Akatosh's faster travel: each rank takes a further hundredth off the minutes.
pub fn guild_fast_travel(minutes: f64, akatosh_rank: Option<f64>) -> f64 {
    match akatosh_rank {
        Some(rank) => (((95.0 - rank) / 100.0) * minutes).trunc(),
        None => minutes,
    }
}

/// A knight's free ship passage, from rank 6.
pub fn free_ship_travel(k: &Knight) -> bool {
    k.rank >= 6.0
}

/// A knight's free inn rooms: from rank 4, or in the order's home region.
pub fn free_tavern_rooms(k: &Knight, region_index: Option<f64>, order_region: Option<f64>) -> bool {
    k.rank >= 4.0 || matches!((region_index, order_region), (Some(r), Some(o)) if r == o)
}

// ---- the traveller ----

/// What the rule reads of a traveller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traveller {
    /// The Temple of Akatosh membership's rank (0 where it has none), or none for no membership.
    pub akatosh_rank: Option<f64>,
    pub knight: Option<Knight>,
    /// The ship the traveller sails: -1 none, 0 small, 1 large (owned, else lent).
    pub ship: i64,
    pub has_horse: bool,
    pub has_cart: bool,
    pub has_dragon: bool,
    /// Live Mercantile and Personality, for the scaled fare's haggle.
    pub mercantile: f64,
    pub personality: f64,
}
impl Default for Traveller {
    fn default() -> Self {
        Traveller {
            akatosh_rank: None,
            knight: None,
            ship: -1,
            has_horse: false,
            has_cart: false,
            has_dragon: false,
            mercantile: 0.0,
            personality: 50.0,
        }
    }
}

/// Where each ship type is moored.
pub const SHIP_COORDS: [Pixel; 2] = [Pixel { x: 2, y: 2 }, Pixel { x: 5, y: 5 }];

impl Traveller {
    /// The traveller sails a ship.
    pub fn sails_ship(&self) -> bool {
        self.ship != -1
    }
    /// The pixel of the ship the traveller sails.
    pub fn deck(&self) -> Option<Pixel> {
        usize::try_from(self.ship).ok().and_then(|i| SHIP_COORDS.get(i)).copied()
    }
    /// No passage is paid: an own ship, or a knight's free passage.
    pub fn ship_free(&self) -> bool {
        self.sails_ship() || self.knight.as_ref().is_some_and(free_ship_travel)
    }
    /// A knight's free inns, with the place's region (0 in the wild).
    pub fn inns_free(&self, region_index: f64, order_region: impl Fn(i64) -> Option<f64>) -> bool {
        self.knight.as_ref().is_some_and(|k| free_tavern_rooms(k, Some(region_index), order_region(k.faction_id)))
    }
}

// ---- Immersive Travel's driver and captain ----

/// Immersive Travel's daily fees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItFees {
    pub daily_carriage_fee: f64,
    pub daily_ship_cost: f64,
    pub daily_captain_fee: f64,
}

/// A carriage trip's fare: the inns, the driver by the day, and on a sea crossing the ship and her captain.
pub fn carriage_trip_cost(minutes: f64, ocean_pixels: f64, o: &FareOptions, fees: &ItFees) -> TripCost {
    let hours = ((f64::from(js::to_int32(minutes)) + 59.0) / 60.0).trunc();
    let ocean = f64::from(js::to_int32(ocean_pixels));
    let mut pieces = 0.0;
    if o.sleep_mode_inn && !o.free_tavern_rooms {
        pieces = (5.0 * ((hours - ocean) / 24.0).trunc()).max(0.0);
        pieces += 5.0;
    }
    let fee = f64::from(js::to_int32(fees.daily_carriage_fee));
    let mut total = pieces + fee * ((hours - ocean) / 24.0).trunc() + fee;
    if o.travel_ship {
        let sea_days = (ocean / 24.0).trunc() + 1.0;
        if !o.has_ship {
            total += f64::from(js::to_int32(fees.daily_ship_cost)) * sea_days;
        }
        total += f64::from(js::to_int32(fees.daily_captain_fee)) * sea_days;
    }
    TripCost { pieces_cost: pieces, total_cost: if total < 0.0 { 0.0 } else { total } }
}

/// A captain's voyage: 51 minutes a pixel of the longer axis, halved unless cautious.
pub fn seafarer_travel_time(start: Pixel, end: Pixel, speed_cautious: bool) -> TravelTime {
    let w = |v: i64| i64::from(js::to_int32(v as f64));
    let steps = (w(end.x) - w(start.x)).abs().max((w(end.y) - w(start.y)).abs());
    let minutes = i64::from(js::to_int32((51 * steps) as f64));
    TravelTime { minutes: if speed_cautious { minutes } else { minutes >> 1 }, ocean_pixels: 0 }
}

/// A captain's fare: the ship (unless the traveller's passage is free) and the captain, by the day plus one.
pub fn seafarer_trip_cost(minutes: f64, has_ship: bool, fees: &ItFees) -> TripCost {
    let days = ((((f64::from(js::to_int32(minutes)) + 59.0) / 60.0).trunc()) / 24.0).trunc() + 1.0;
    let mut total = 0.0;
    if !has_ship {
        total += f64::from(js::to_int32(fees.daily_ship_cost)) * days;
    }
    total += f64::from(js::to_int32(fees.daily_captain_fee)) * days;
    TripCost { pieces_cost: 0.0, total_cost: if total < 0.0 { 0.0 } else { total } }
}

// ---- the journey act ----

/// A map pixel as the act carries it: two integers inside the world's bound.
pub fn pixel_of(v: &Value) -> Option<Pixel> {
    let p = v.as_array().filter(|p| p.len() == 2)?;
    let n = |v: &Value| v.as_f64().filter(|&x| world_pixel_ok(x)).map(|x| x as i64);
    Some(Pixel { x: n(&p[0])?, y: n(&p[1])? })
}

/// The journey act as the rule reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JourneyAct {
    pub to: Pixel,
    /// The page's origin (`o`), when it is a lawful pixel.
    pub origin: Option<Pixel>,
    pub speed_cautious: bool,
    pub sleep_mode_inn: bool,
    pub travel_ship: bool,
    pub way: JourneyWay,
    /// A wagon rider the home vouched for (`rp`).
    pub rider_paid: bool,
}
impl JourneyAct {
    /// The act's fields as src/systems/travel/journeyAct.js reads them; none where `to` is no lawful pixel.
    pub fn from_json(a: &Value) -> Option<JourneyAct> {
        let one = |k: &str| a.get(k).and_then(Value::as_f64) == Some(1.0);
        let way = match a.get("w").and_then(Value::as_f64) {
            Some(1.0) => JourneyWay::Carriage,
            Some(2.0) => JourneyWay::Seafarer,
            Some(3.0) => JourneyWay::Rider,
            _ => JourneyWay::Fast,
        };
        Some(JourneyAct {
            to: pixel_of(a.get("to")?)?,
            origin: a.get("o").and_then(pixel_of),
            speed_cautious: one("sp"),
            sleep_mode_inn: one("inn"),
            travel_ship: one("ship"),
            way,
            rider_paid: one("rp"),
        })
    }
}

/// What the rule reads of the world: a pixel's climate, the region of the place on a pixel (none in the wild), a
/// knightly order's home region, and the sea's tide at a journey's end (1 where none is set).
pub struct JourneyGround<'a> {
    pub climate_at: &'a dyn Fn(i64, i64) -> i64,
    pub place_region_at: &'a dyn Fn(i64, i64) -> Option<f64>,
    pub order_region: &'a dyn Fn(i64) -> Option<f64>,
    pub sea_tide: &'a dyn Fn(Pixel) -> f64,
}

/// The fare's settings: the room's Travel Options scale, Immersive Travel's fees, and whether the page is online
/// (which bounds the scaled fare's haggle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JourneyFares {
    pub scale: TravelScale,
    pub it: ItFees,
    pub page_online: bool,
}

/// A journey's minutes and fare: the inns' coin apart from the whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trip {
    pub minutes: f64,
    pub pieces_cost: f64,
    pub total_cost: f64,
}

/// The trip of act `a` from `from`: Daggerfall's fast travel with the online fare, or Immersive Travel's driver's or
/// captain's. A rider the home vouched for rides free.
pub fn journey_trip(t: &Traveller, a: &JourneyAct, from: Pixel, g: &JourneyGround, fares: &JourneyFares) -> Trip {
    let has_ship = t.ship_free();
    let free = t.inns_free((g.place_region_at)(from.x, from.y).unwrap_or(0.0), g.order_region);
    let sea = (g.sea_tide)(a.to);
    let climate = |x, y| (g.climate_at)(x, y);
    let fare = FareOptions {
        sleep_mode_inn: a.sleep_mode_inn,
        has_ship,
        travel_ship: a.travel_ship,
        free_tavern_rooms: free,
        has_dragon: false,
    };
    if matches!(a.way, JourneyWay::Carriage | JourneyWay::Seafarer) {
        let (minutes, cost) = if a.way == JourneyWay::Seafarer {
            let time = seafarer_travel_time(from, a.to, a.speed_cautious);
            let minutes = guild_fast_travel(time.minutes as f64, t.akatosh_rank);
            (minutes, seafarer_trip_cost(minutes, has_ship, &fares.it))
        } else {
            let o = TripOptions {
                speed_cautious: a.speed_cautious,
                sleep_mode_inn: a.sleep_mode_inn,
                travel_ship: a.travel_ship,
                has_horse: t.has_horse,
                has_cart: t.has_cart,
                has_dragon: false,
            };
            let time = calculate_travel_time(from, a.to, &o, sea, climate);
            let minutes = guild_fast_travel(time.minutes as f64, t.akatosh_rank);
            (minutes, carriage_trip_cost(minutes, time.ocean_pixels as f64, &fare, &fares.it))
        };
        return Trip { minutes, pieces_cost: cost.pieces_cost, total_cost: cost.total_cost };
    }
    let o = TripOptions {
        speed_cautious: a.speed_cautious,
        sleep_mode_inn: a.sleep_mode_inn,
        travel_ship: a.travel_ship,
        has_horse: t.has_horse,
        has_cart: t.has_cart,
        has_dragon: t.has_dragon,
    };
    let time = calculate_travel_time(from, a.to, &o, sea, climate);
    let minutes = guild_fast_travel(time.minutes as f64, t.akatosh_rank);
    if a.way == JourneyWay::Rider && a.rider_paid {
        return Trip { minutes, pieces_cost: 0.0, total_cost: 0.0 };
    }
    let c = calculate_trip_cost(minutes, time.ocean_pixels as f64, &FareOptions { has_dragon: t.has_dragon, ..fare });
    let c = scale_trip_cost(c, Some(fares.scale), t.mercantile, t.personality, true, fares.page_online);
    Trip { minutes, pieces_cost: c.pieces_cost, total_cost: c.total_cost }
}

/// Where the act stands, as the home reads its seat.
#[derive(Clone, Debug, PartialEq)]
pub enum ActPlace {
    /// The seat could not be read.
    Unread,
    /// No seat: the page's own run.
    Own,
    /// A town, a building or a dungeon, and its pixel.
    Site(Option<Pixel>),
    /// A world cell, by its room.
    World(String),
}

/// Where act `a` sets out from, or none. A site is its own pixel; a world cell holds the page's origin, or, on a
/// ship's deck, the pixel where the ship was boarded.
pub fn journey_from(t: &Traveller, a: &JourneyAct, place: &ActPlace, board: Option<Pixel>) -> Option<Pixel> {
    let room = |p: Pixel| world_room(p.x as f64, p.y as f64);
    match place {
        ActPlace::Unread => None,
        ActPlace::Own => a.origin,
        ActPlace::Site(p) => *p,
        ActPlace::World(r) => {
            let o = a.origin?;
            if room(o) == *r {
                return Some(o);
            }
            let deck = t.deck()?;
            (room(deck) == *r && board == Some(o)).then_some(o)
        }
    }
}

/// The answer the page asks again on: its origin trails the home's road cell.
pub const SEAT_TRAILS: &str = "again";
/// The refusal where no lawful origin answers.
pub const SEAT_TEXT: &str = "You must be there to do that.";
/// The refusal where the purse cannot pay.
pub const GOLD_TEXT: &str = "You cannot afford this journey.";

/// The rule's answer: refused with a line, or the fare paid (coins for the inns, then the rest) and the minutes
/// the held clock takes.
#[derive(Clone, Debug, PartialEq)]
pub enum JourneyAnswer {
    No(String),
    Paid { text: String, minutes: f64, pieces: f64, rest: f64 },
}

/// The traveller's purse: coins, and letters of credit by value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Purse {
    pub gold_pieces: f64,
    pub credit: f64,
}

/// The journey act's rule: the trip from the seat, refused where no lawful origin answers (`ground` none: no world
/// to read) or the purse cannot pay it.
pub fn journey_rule(
    t: &Traveller,
    a: &JourneyAct,
    place: &ActPlace,
    board: Option<Pixel>,
    ground: Option<&JourneyGround>,
    fares: &JourneyFares,
    purse: Purse,
) -> JourneyAnswer {
    let from = journey_from(t, a, place, board);
    let (Some(from), Some(g)) = (from, ground) else {
        let trails = from.is_none() && matches!(place, ActPlace::World(_)) && a.origin.is_some();
        return JourneyAnswer::No(if trails { SEAT_TRAILS } else { SEAT_TEXT }.into());
    };
    let trip = journey_trip(t, a, from, g, fares);
    if !(purse.gold_pieces + purse.credit >= trip.total_cost && purse.gold_pieces >= trip.pieces_cost) {
        return JourneyAnswer::No(GOLD_TEXT.into());
    }
    JourneyAnswer::Paid {
        text: journey_paid_text(trip.total_cost),
        minutes: 0.0_f64.js_max((JOURNEY_MINUTES_MOST as f64).js_min(trip.minutes.floor())),
        pieces: trip.pieces_cost,
        rest: trip.total_cost - trip.pieces_cost,
    }
}
